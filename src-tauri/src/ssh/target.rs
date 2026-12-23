//! 每次 SSH 认证独享一份解析状态。已打开的通道不订阅目标变化。
use crate::{
    error::AppError,
    ssh::client::Session,
    state::{models::ForwardConfig, AppState},
};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    sync::{Arc, Mutex, Weak},
    time::Duration,
};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    sync::Notify,
    time::{timeout, Instant},
};
use tokio_util::sync::CancellationToken;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum Mode {
    TcpProbe,
    HttpProbe,
    RemoteCommand,
}

#[derive(Clone, Debug, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Target {
    pub mode: Mode,
    pub candidate_ports: Vec<u16>,
    #[serde(default = "default_interval_seconds")]
    pub interval_seconds: u64,
    #[serde(default = "default_timeout_seconds")]
    pub timeout_seconds: u64,
    #[serde(default = "default_failure_threshold")]
    pub failure_threshold: u16,
    #[serde(default = "default_success_threshold")]
    pub success_threshold: u16,
    #[serde(default = "default_path")]
    pub path: String,
    #[serde(default)]
    pub host: String,
    #[serde(default = "default_expected_status")]
    pub expected_status: u16,
    #[serde(default)]
    pub command: String,
    #[serde(default)]
    pub confirmed: bool,
    #[serde(default)]
    pub stale_seconds: u64,
    #[serde(default)]
    pub verify_tcp: bool,
}
impl Default for Target {
    fn default() -> Self {
        Self {
            mode: Mode::TcpProbe,
            candidate_ports: vec![],
            interval_seconds: 5,
            timeout_seconds: 3,
            failure_threshold: 2,
            success_threshold: 1,
            path: "/health".into(),
            host: String::new(),
            expected_status: 200,
            command: String::new(),
            confirmed: false,
            stale_seconds: 0,
            verify_tcp: false,
        }
    }
}
fn invalid(msg: &str) -> AppError {
    AppError::InvalidInput(msg.to_owned())
}
impl Target {
    pub fn validate(&mut self, remote: &str, require_review: bool) -> Result<(), AppError> {
        let mut seen = std::collections::HashSet::new();
        self.candidate_ports.retain(|p| seen.insert(*p));
        if self.candidate_ports.is_empty()
            || self.candidate_ports.len() > 16
            || self.candidate_ports.contains(&0)
        {
            return Err(invalid("Choose 1–16 candidate ports (1–65535)"));
        }
        if remote.trim().is_empty()
            || !(1..=3600).contains(&self.interval_seconds)
            || !(1..=60).contains(&self.timeout_seconds)
        {
            return Err(invalid(
                "Remote host required, interval 1–3600 s, timeout 1–60 s",
            ));
        }
        if self.mode != Mode::RemoteCommand
            && (self.failure_threshold == 0 || self.success_threshold == 0)
        {
            return Err(invalid("Thresholds must be positive"));
        }
        if self.mode == Mode::HttpProbe {
            let host = if self.host.is_empty() {
                remote
            } else {
                &self.host
            };
            if !self.path.starts_with('/')
                || self.path.len() > 2048
                || !self.path.bytes().all(|b| b.is_ascii_graphic())
                || host.len() > 255
                || !host
                    .bytes()
                    .all(|b| b.is_ascii_alphanumeric() || b".-_:[]".contains(&b))
                || !(100..=599).contains(&self.expected_status)
            {
                return Err(invalid("Invalid HTTP path, Host or expected status"));
            }
        }
        if self.mode == Mode::RemoteCommand
            && (self.command.trim().is_empty()
                || self.command.len() > 4096
                || self.command.contains('\0')
                || self.stale_seconds > 3600)
        {
            return Err(invalid(
                "Command required (up to 4096 bytes), stale limit 0–3600 s",
            ));
        }
        if self.mode != Mode::RemoteCommand {
            self.command.clear();
            self.stale_seconds = 0;
            self.verify_tcp = false;
        }
        if require_review && self.mode != Mode::TcpProbe && !self.confirmed {
            return Err(invalid(
                "Review and confirm the command or HTTP check before connecting",
            ));
        }
        Ok(())
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Candidate {
    port: u16,
    healthy: Option<bool>,
    successes: u16,
    failures: u16,
}
#[derive(Clone, Debug, Default, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct Snapshot {
    pub port: Option<u16>,
    pub available: bool,
    pub candidates: Vec<Candidate>,
    pub checked: Option<String>,
    pub switched: Option<String>,
    pub history: Vec<String>,
    pub message: Option<String>,
}
fn now() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}
impl Snapshot {
    fn select(&mut self, p: u16) {
        if let Some(old) = self.port.filter(|old| *old != p) {
            let at = now();
            self.switched = Some(at.clone());
            self.history.insert(0, format!("{at}  {old} → {p}"));
            self.history.truncate(20);
        }
        self.port = Some(p);
        self.available = true;
    }
    fn probes(&mut self, t: &Target, results: &[bool]) {
        for (c, &ok) in self.candidates.iter_mut().zip(results) {
            c.healthy = Some(ok);
            if ok {
                c.failures = 0;
                c.successes = c.successes.saturating_add(1)
            } else {
                c.successes = 0;
                c.failures = c.failures.saturating_add(1)
            }
        }
        let ready = |c: &&Candidate| c.successes >= t.success_threshold;
        let current = self.candidates.iter().find(|c| Some(c.port) == self.port);
        let keep = current.is_some_and(|c| c.failures < t.failure_threshold);
        let next = if keep {
            current.filter(ready)
        } else {
            self.candidates.iter().find(ready)
        };
        self.available = false;
        if let Some(c) = next {
            self.select(c.port)
        }
        self.message = if !self.available {
            Some("No eligible target. Waiting for a healthy port or switch threshold.".into())
        } else if results.iter().filter(|ok| **ok).count() > 1 {
            Some("Multiple healthy ports. Health does not identify the deployed version.".into())
        } else {
            None
        };
    }
}

#[derive(Default)]
pub struct Registry(Mutex<HashMap<String, Weak<Live>>>);
pub struct Live {
    session: Weak<Session>,
    cancel: CancellationToken,
    refresh: Notify,
    status: Mutex<(Snapshot, Option<Instant>)>,
    remote: String,
}
impl Registry {
    pub fn get(&self, id: &str) -> Option<Arc<Live>> {
        self.0
            .lock()
            .ok()?
            .get(id)?
            .upgrade()
            .filter(|l| !l.cancel.is_cancelled())
    }
    pub fn snapshot(&self, id: &str) -> Option<Snapshot> {
        self.get(id)?.snapshot()
    }
    pub fn refresh(&self, id: &str) -> Result<(), AppError> {
        let live = self.get(id).ok_or_else(|| invalid("SSH is disconnected"))?;
        if !live.snapshot().is_some_and(|s| !s.candidates.is_empty()) {
            return Err(invalid("Static targets do not require a refresh"));
        }
        live.refresh.notify_one();
        Ok(())
    }
}
pub struct Attempt<'a> {
    registry: &'a Registry,
    id: &'a str,
    pub live: Arc<Live>,
}
impl Drop for Attempt<'_> {
    fn drop(&mut self) {
        self.live.cancel.cancel();
        if let Ok(mut map) = self.registry.0.lock() {
            if map
                .get(self.id)
                .is_some_and(|w| w.ptr_eq(&Arc::downgrade(&self.live)))
            {
                map.remove(self.id);
            }
        }
    }
}
impl<'a> Attempt<'a> {
    pub fn new(
        state: &'a AppState,
        cfg: &'a ForwardConfig,
        session: &Arc<Session>,
        cancel: &CancellationToken,
    ) -> Self {
        let mut status = Snapshot::default();
        if let Some(t) = &cfg.remote_target {
            status.candidates = t
                .candidate_ports
                .iter()
                .map(|&port| Candidate {
                    port,
                    ..Default::default()
                })
                .collect()
        }
        let live = Arc::new(Live {
            session: Arc::downgrade(session),
            cancel: cancel.child_token(),
            refresh: Notify::new(),
            status: Mutex::new((status, None)),
            remote: cfg.remote_host.clone(),
        });
        let registry = &state.targets;
        if let Ok(mut map) = registry.0.lock() {
            map.insert(cfg.id.clone(), Arc::downgrade(&live));
        }
        Self {
            registry,
            id: &cfg.id,
            live,
        }
    }
}
impl Live {
    fn snapshot(&self) -> Option<Snapshot> {
        let guard = self.status.lock().ok()?;
        let mut s = guard.0.clone();
        if guard.1.is_some_and(|d| Instant::now() >= d) {
            s.available = false;
            s.message = Some("Last valid target expired".into())
        }
        Some(s)
    }
    pub fn route(&self) -> Option<u16> {
        let guard = self.status.lock().ok()?;
        if self.cancel.is_cancelled()
            || !guard.0.available
            || guard.1.is_some_and(|d| Instant::now() >= d)
        {
            None
        } else {
            guard.0.port
        }
    }
    pub async fn run(&self, session: &Arc<Session>, cfg: &ForwardConfig) {
        let Some(t) = &cfg.remote_target else {
            return std::future::pending().await;
        };
        let mut last_good = None;
        loop {
            let Some(mut s) = self.snapshot() else { return };
            let old = s.port;
            if t.mode == Mode::RemoteCommand {
                s.message = None;
                for c in &mut s.candidates {
                    c.healthy = None
                }
                match resolve(session, t).await {
                    Ok(port) => {
                        let ok = !t.verify_tcp || probe(session, &self.remote, port, t).await;
                        if t.verify_tcp {
                            if let Some(c) = s.candidates.iter_mut().find(|c| c.port == port) {
                                c.healthy = Some(ok)
                            }
                        }
                        s.select(port);
                        if ok {
                            last_good = Some(Instant::now())
                        } else {
                            last_good = None;
                            s.available = false;
                            s.message = Some("Selected port unreachable".into())
                        }
                    }
                    Err(msg) => {
                        s.available = t.stale_seconds > 0
                            && last_good.is_some_and(|at: Instant| {
                                at.elapsed() < Duration::from_secs(t.stale_seconds)
                            });
                        s.message = Some(msg.into())
                    }
                }
            } else {
                // 每个候选独立超时，最多 16 个通道，整轮完成后才允许下一轮。
                let mut jobs = tokio::task::JoinSet::new();
                let mut results = vec![false; t.candidate_ports.len()];
                for (i, &p) in t.candidate_ports.iter().enumerate() {
                    let session = session.clone();
                    let remote = self.remote.clone();
                    let t = t.clone();
                    jobs.spawn(async move { (i, probe(&session, &remote, p, &t).await) });
                }
                while let Some(r) = jobs.join_next().await {
                    if let Ok((i, ok)) = r {
                        results[i] = ok
                    }
                }
                s.probes(t, &results);
            }
            if session.is_closed() || self.cancel.is_cancelled() {
                return;
            }
            s.checked = Some(now());
            if s.port != old {
                tracing::info!(tunnel=%cfg.id,port=?s.port,"resolved remote port")
            }
            let deadline = if s.message.is_some() && s.available {
                last_good.map(|at| at + Duration::from_secs(t.stale_seconds))
            } else {
                None
            };
            if let Ok(mut guard) = self.status.lock() {
                if s.message != guard.0.message {
                    if let Some(reason) = &s.message {
                        tracing::warn!(tunnel=%cfg.id,%reason,"remote target status");
                    }
                }
                *guard = (s, deadline)
            }
            tokio::select! {
                _ = self.refresh.notified() => {},
                _ = tokio::time::sleep(Duration::from_secs(t.interval_seconds)) => {},
            }
        }
    }
}

async fn probe(session: &Session, remote: &str, port: u16, t: &Target) -> bool {
    let check = async {
        let channel = session
            .channel_open_direct_tcpip(remote.to_owned(), port.into(), "127.0.0.1", 0)
            .await
            .ok()?;
        if t.mode != Mode::HttpProbe {
            let _ = channel.close().await;
            return Some(true);
        }
        let mut stream = channel.into_stream();
        let host = if t.host.is_empty() { remote } else { &t.host };
        let request = format!(
            "GET {} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\n\r\n",
            t.path, host
        );
        stream.write_all(request.as_bytes()).await.ok()?;
        let mut line = Vec::new();
        while line.len() < 1024 {
            let b = stream.read_u8().await.ok()?;
            if b == b'\n' {
                let mut parts = std::str::from_utf8(&line).ok()?.split_ascii_whitespace();
                return Some(
                    matches!(parts.next(), Some("HTTP/1.1" | "HTTP/1.0"))
                        && parts.next()? == t.expected_status.to_string(),
                );
            }
            line.push(b);
        }
        None
    };
    matches!(
        timeout(Duration::from_secs(t.timeout_seconds), check).await,
        Ok(Some(true))
    )
}

async fn resolve(session: &Session, t: &Target) -> Result<u16, &'static str> {
    use russh::ChannelMsg;
    let deadline = Instant::now() + Duration::from_secs(t.timeout_seconds);
    let mut ch = tokio::time::timeout_at(deadline, session.channel_open_session())
        .await
        .map_err(|_| "Command timed out")?
        .map_err(|_| "SSH exec unavailable")?;
    let read = async {
        ch.exec(true, t.command.as_bytes())
            .await
            .map_err(|_| "Exec rejected")?;
        let mut buf = Vec::new();
        let mut size = 0;
        let mut code = None;
        while let Some(msg) = ch.wait().await {
            match msg {
                ChannelMsg::Data { data } => {
                    size += data.len();
                    if size > 4096 {
                        return Err("Output exceeds 4 KiB");
                    }
                    buf.extend_from_slice(&data)
                }
                ChannelMsg::ExtendedData { data, .. } => {
                    size += data.len();
                    if size > 4096 {
                        return Err("Output exceeds 4 KiB");
                    }
                }
                ChannelMsg::ExitStatus { exit_status } => code = Some(exit_status),
                ChannelMsg::ExitSignal { .. } | ChannelMsg::Failure => {
                    return Err("Command failed")
                }
                ChannelMsg::Close => break,
                _ => {}
            }
        }
        if code != Some(0) {
            return Err("Command did not exit successfully");
        }
        let text = std::str::from_utf8(&buf)
            .map_err(|_| "Invalid output")?
            .trim();
        text.bytes()
            .all(|b| b.is_ascii_digit())
            .then(|| text.parse::<u16>().ok())
            .flatten()
            .filter(|p| t.candidate_ports.contains(p))
            .ok_or("Expected one configured decimal port")
    };
    let result = tokio::time::timeout_at(deadline, read).await;
    // ChannelStream 在释放时发送关闭请求，包括超时和输出超限的分支。
    drop(ch.into_stream());
    result.map_err(|_| "Command timed out")?
}
pub async fn test(state: &AppState, id: &str, mut target: Target) -> Result<u16, AppError> {
    let live = state
        .targets
        .get(id)
        .ok_or_else(|| invalid("Connect this tunnel first"))?;
    target.validate(&live.remote, true)?;
    if target.mode != Mode::RemoteCommand {
        return Err(invalid("Command mode required"));
    }
    let session = live
        .session
        .upgrade()
        .ok_or_else(|| invalid("SSH is disconnected"))?;
    tokio::select! {
        _ = live.cancel.cancelled() => Err(invalid("SSH disconnected")),
        result = resolve(&session, &target) => result.map_err(invalid),
    }
}

fn default_interval_seconds() -> u64 {
    5
}

fn default_timeout_seconds() -> u64 {
    3
}

fn default_failure_threshold() -> u16 {
    2
}

fn default_success_threshold() -> u16 {
    1
}

fn default_expected_status() -> u16 {
    200
}

fn default_path() -> String {
    "/health".into()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn dynamic_validation_and_order() {
        let mut t = Target {
            candidate_ports: vec![8001, 8000, 8001],
            success_threshold: 2,
            ..Default::default()
        };
        t.validate("localhost", true).unwrap();
        assert_eq!(t.candidate_ports, vec![8001, 8000]);
        let mut s = Snapshot {
            candidates: t
                .candidate_ports
                .iter()
                .map(|&port| Candidate {
                    port,
                    ..Default::default()
                })
                .collect(),
            ..Default::default()
        };
        s.probes(&t, &[true, true]);
        assert!(!s.available);
        s.probes(&t, &[true, true]);
        assert_eq!(s.port, Some(8001));
        assert!(s.message.is_some());
        for ports in [vec![], vec![0], (1..=17).collect()] {
            let mut bad = t.clone();
            bad.candidate_ports = ports;
            assert!(bad.validate("localhost", true).is_err());
        }
        t.mode = Mode::HttpProbe;
        assert!(t.validate("localhost", true).is_err());
        t.confirmed = true;
        t.host = "x\r\nInjected: header".into();
        assert!(t.validate("localhost", true).is_err());
        t.host.clear();
        t.path = "/health\n".into();
        assert!(t.validate("localhost", true).is_err());
    }
}
