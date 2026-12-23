import type { RemoteTarget } from "./types";
export function targetDraft(t?: RemoteTarget | null) {
  return {
    mode: t?.mode ?? ("static" as RemoteTarget["mode"] | "static"),
    ports: t?.candidatePorts.join(", ") ?? "",
    intervalSeconds: t?.intervalSeconds ?? 5,
    timeoutSeconds: t?.timeoutSeconds ?? 3,
    failureThreshold: t?.failureThreshold ?? 2,
    successThreshold: t?.successThreshold ?? 1,
    path: t?.path ?? "/health",
    host: t?.host ?? "",
    expectedStatus: t?.expectedStatus ?? 200,
    command: t?.command ?? "",
    staleSeconds: t?.staleSeconds ?? 0,
    verifyTcp: t?.verifyTcp ?? false,
  };
}
export type Draft = ReturnType<typeof targetDraft>;
export function readTarget(d: Draft, confirmed: boolean): RemoteTarget | null {
  if (d.mode === "static") return null;
  const { ports, mode, ...rest } = d;
  return {
    ...rest,
    mode,
    candidatePorts: [
      ...new Set(
        ports.split(",").map((v) => (/^\d+$/.test(v.trim()) ? Number(v) : 0)),
      ),
    ],
    command: mode === "remote_command" ? d.command : "",
    confirmed,
  };
}
export function targetError(t: RemoteTarget | null): string {
  if (!t) return "";
  const valid = (n: number, max: number, min = 1) =>
    Number.isInteger(n) && n >= min && n <= max;
  if (
    t.candidatePorts.length > 16 ||
    t.candidatePorts.some((p) => !valid(p, 65535))
  )
    return "Enter 1–16 comma-separated ports (1–65535).";
  if (!valid(t.intervalSeconds, 3600) || !valid(t.timeoutSeconds, 60))
    return "Interval must be 1–3600 s and timeout 1–60 s.";
  if (
    t.mode !== "remote_command" &&
    (!valid(t.failureThreshold, 65535) || !valid(t.successThreshold, 65535))
  )
    return "Thresholds must be positive integers (up to 65535).";
  if (
    t.mode === "remote_command" &&
    (!t.command.trim() || !valid(t.staleSeconds, 3600, 0))
  )
    return "Enter a command and a stale limit of 0–3600 s.";
  if (
    t.mode === "http_probe" &&
    (!/^\/[!-~]*$/.test(t.path) ||
      !/^[-a-zA-Z0-9._:[\]]*$/.test(t.host) ||
      !valid(t.expectedStatus, 599, 100))
  )
    return "Check the path, Host and HTTP status.";
  if (t.mode !== "tcp_probe" && !t.confirmed)
    return "Review and confirm before saving.";
  return "";
}
