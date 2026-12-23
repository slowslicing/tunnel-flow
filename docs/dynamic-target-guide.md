# TunnelFlow 1.0.0 动态远程目标使用指南

## 选择目标

本地运维客户端始终连接 `127.0.0.1:38000`。在隧道编辑页的端口转发区域（Port Forwarding）选择目标模式（Target mode）。远程主机从 SSH 服务器的网络环境访问。如果服务就在 SSH 服务器本机，可以填 `127.0.0.1`。只有列入候选列表的端口才会被探测。

| 模式 | 选择依据 | 使用条件 |
|---|---|---|
| 固定（Static） | 固定远程端口 | 原有配置默认使用此模式 |
| TCP 探测（TCP Probe） | SSH 服务器允许并成功打开到该端口的通道 | 旧服务停止监听后才需要切换 |
| HTTP 探测（HTTP Probe） | 指定路径返回预期状态码 | 确认该接口允许无副作用的明文 HTTP GET，不需要认证 |
| 远程命令（Remote Command） | 已审核的命令返回正式生效端口 | 两套服务可能长期同时运行，需要准确跟随上线状态 |

**蓝绿服务同时健康时，探测无法判定哪一个正式上线。** 如果必须跟随部署结果，请先确认 SSH 用户能读取可信的部署状态，再选择远程命令。应用不会自行猜测服务器的文件位置，也不要求修改部署流程。

## 配置与切换

1. 填好现有 SSH 登录信息，保留原有主机密钥验证。将本地地址设为 `127.0.0.1`、本地端口设为 `38000`，填写固定远程主机。
2. 在动态模式下填写候选端口，例如 `8000, 8001`。允许 1 至 16 个不同端口，范围为 1 至 65535，按首次出现的顺序去重。
3. 默认每轮结束后等待 5 秒，单项超时 3 秒。刷新间隔可设 1 至 3600 秒，超时 1 至 60 秒。每轮并发检查候选端口，上一轮结束后才开始下一轮。同一轮内重复手动刷新会合并。
4. HTTP 模式默认请求 `GET /health`，期望状态码 `200`。请求头（`Host`）留空时使用远程主机。请核对实际路径、请求头和状态码，勾选确认。不会跟随重定向或记录响应正文。
5. 连接后展开隧道卡片上的目标状态，查看 SSH 状态、当前或上次端口、候选健康情况、最近检查和切换时间、错误原因以及本次会话最近 20 次切换。点击立即刷新（Refresh now）触发下一轮检查。

首次选择按配置顺序，默认连续成功 1 次即可使用。当前端口健康时继续使用。首次失败后暂停接收新连接，连续失败 2 次后才切到达标的备用端口。阈值均可调整。全部不可用时继续检查。SSH 断开后旧结果失效，重连后从头解析。

切换只影响新建 TCP 连接。已有的长连接、HTTP 连接复用、事件流和 WebSocket 继续使用原通道。如需立即切换，客户端应主动新建连接。保存对已连接隧道的编辑仍会按原有规则断开隧道。

## 审核远程命令

命令在已登录的 SSH 身份下执行。桌面端和已登录的网页管理员均可审核和测试，只有受信任的人员才应持有网页管理权限。**软件无法强制命令只读。** 命令文本以明文写入配置和备份，也可能出现在命令行历史中，请勿填写密码、令牌或其他秘密。

- 先连接一条使用相同 SSH 身份的隧道，编辑这条隧道，选择远程命令并填写候选端口。审核命令后勾选确认，点击测试（Run test on connected tunnel）。测试使用这条隧道的现有会话，只显示解析出的端口或错误，不保存配置、不切换目标。首次新增时可以先保存静态隧道并连接，再编辑测试。
- 命令须正常退出（退出码 `0`），标准输出去掉首尾空白后只能是一个候选端口的十进制数字。标准输出和错误输出合计最多 4 KiB。应用不记录输出。超时后关闭通道，远程命令自身也应能及时退出。
- 可选检查所选端口的 TCP 可达性。不可达时拒绝新连接，绝不自动改投其他候选。
- 命令解析失败时默认拒绝新连接，仅展示上次有效端口。若允许短时沿用旧端口，可设 1 至 3600 秒，期限从上次成功开始计算，过期立即拒绝新连接。此选项可能将运维流量发给旧环境。
- 从备份导入后，命令和 HTTP 检查都必须重新审核、确认并保存，才能连接。端口探测不要求额外授权。

## 命令行示例

下例假设桌面端已运行。请替换 SSH 登录地址和密钥路径，并确认候选端口。独立服务版使用 `tunnel-flow-cli` 和自己的配置目录。

```sh
tunnel-flow add ops --ssh user@bastion.example.com \
  --identity "$HOME/.ssh/id_ed25519" \
  --forward 127.0.0.1:38000:127.0.0.1:8000 \
  --target-json '{"mode":"tcp_probe","candidatePorts":[8000,8001]}'
tunnel-flow connect ops
tunnel-flow refresh ops
tunnel-flow status ops --json
```

刷新是异步操作。查看状态时可用最近检查时间（`checked`）确认新一轮已完成。改回固定端口可运行 `tunnel-flow edit ops --target-json static --forward 127.0.0.1:38000:127.0.0.1:8000`。

## 配置与接口

沿用项目的 JSON 格式。省略远程目标（`remoteTarget`）或填 `null` 表示固定模式。命令行的转发参数（`--forward`）仍需保留末尾的兼容端口（`remotePort`），动态解析失败不会回退到该值。目标参数（`--target-json`）对应整个远程目标对象，编辑时完整替换。

| 配置项 | 字段 |
|---|---|
| 模式及候选端口 | `mode` 取 `tcp_probe`、`http_probe` 或 `remote_command`，`candidatePorts` 为整数数组 |
| 间隔与超时 | `intervalSeconds`、`timeoutSeconds` |
| 探测阈值 | `failureThreshold`、`successThreshold` |
| HTTP 检查 | `path`、`host`、`expectedStatus` |
| 命令、可达性与过期时间 | `command`、`verifyTcp`、`staleSeconds` |
| 确认 | 仅在实际审核后设置 `confirmed: true` |

桌面与网页共用查询（`target_status`）、刷新（`refresh_target`）和测试（`test_target`）接口。前两者接受隧道编号（`id`），测试另需已审核的目标对象（`input`）。固定转发命令无法表达动态策略，因此动态隧道不提供复制固定 SSH 命令的功能。

## 构建与验证

在仓库根目录执行以下命令。网页资源要在构建独立服务前生成。

```sh
pnpm install --frozen-lockfile
pnpm check
pnpm lint
pnpm test
pnpm build:web
cargo test --manifest-path src-tauri/Cargo.toml --locked --all-features
pnpm tauri build --bundles app --no-sign
cargo build --manifest-path src-tauri/Cargo.toml --locked --no-default-features --features server,keychain --bin tunnel-flow-cli
```

本机测试使用回环地址、系统分配的空闲端口、进程内 SSH 服务和模拟后端，避免占用固定业务端口。模拟 SSH 服务只返回测试数据，不调用真实远程命令。具体需求见[动态远程目标（二次开发需求）](tunnel-flow-dynamic-target.md)。
