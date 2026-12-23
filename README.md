<p align="center">
  <img src="assets/banner.png" alt="TunnelFlow · SSH 隧道与动态端口转发" width="100%">
</p>

<p align="center">
  <a href="#安装">安装</a> ·
  <a href="#批量添加">批量添加</a> ·
  <a href="#动态远程目标">动态远程目标</a> ·
  <a href="#命令行">命令行</a> ·
  <a href="#服务端与网页管理">服务端与网页管理</a> ·
  <a href="CHANGELOG.md">更新记录</a>
</p>

# TunnelFlow

TunnelFlow 是一款开源的 SSH 本地端口转发工具。把数据库、缓存和内部服务的连接配置保存下来，就能从菜单栏或系统托盘开关隧道，也可以把同一环境的隧道编成一组，一次连接或断开。

- **一次配置多个端口**。粘贴端口列表，共用一套 SSH 登录信息，再逐行调整名称和地址。
- **远端切换，本地地址不变**。服务从 `8000` 切到 `8001` 时，客户端仍然连接 `127.0.0.1:38000`。
- **桌面与服务器都能用**。桌面端支持 macOS、Windows 和 Linux。没有图形界面的服务器可以通过浏览器或命令行管理。

![TunnelFlow 中文连接页，按生产环境和测试环境分组查看隧道、连接数、流量与延迟](assets/readme/connections.png)

> 截图来自当前版本的中文界面，使用示例数据。项目由 SlowSlicing 维护，从 1.0.0 开始独立编号。配置和凭据独立存储，已有配置可通过备份导入。

## 安装

先查看 [GitHub 发布页](https://github.com/slowslicing/tunnel-flow/releases)。如果没有适合当前平台的安装包，可以[从源码构建](#从源码构建)。

| 系统 | 安装方式 |
| --- | --- |
| macOS | 打开 `.dmg`，将 TunnelFlow 拖入“应用程序”。 |
| Windows | 运行 `.exe` 安装程序，按提示完成安装。 |
| Linux | 为 `.AppImage` 添加执行权限后运行，或用系统包管理器安装 `.deb`、`.rpm`。 |

当前项目尚未配置自动更新签名公钥，**自动更新未启用**。使用未签名的安装包时，请先核对下载来源。macOS 首次打开若被拦截，确认来源可信后，可在“系统设置 → 隐私与安全性”中查看打开选项。

仓库也提供 [桌面端安装脚本](docs/install.sh)、[Windows 安装脚本](docs/install.ps1) 和 [卸载脚本](docs/uninstall.sh)。安装脚本依赖发布页中对应平台的安装包。

## 第一条隧道

假设你能通过 SSH 登录 `bastion.example.com`，要访问的 PostgreSQL 只在这台服务器的 `127.0.0.1:5432` 上监听。

1. 打开“连接 → 添加”，将名称填为 `prod-db`。
2. 填入 SSH 主机、端口和用户名，选择密码、私钥文件或机密变量进行认证。
3. 本地地址填 `127.0.0.1`，本地端口填 `35432`。远端地址填 `127.0.0.1`，远端端口填 `5432`，目标模式选择“固定端口”。
4. 保存并打开隧道开关。连接成功后，在数据库客户端填写 `127.0.0.1:35432`。

**远端地址由 SSH 服务器访问。** 如果数据库位于另一台内网机器上，就把远端地址改成 SSH 服务器能访问的主机名，例如 `db.internal`。使用固定端口时，还可以从隧道的「…」菜单复制对应的 `ssh -N -L` 命令。

## 批量添加

在“连接 → 批量添加”中选择**表格**或**文本**。窄屏下入口在“更多操作”中。批量添加仅支持固定端口，SSH 登录信息、认证方式、分组和标签对整批生效。

只知道端口时，可以直接粘贴多组 `本地端口:远端端口`。两端地址默认都是 `127.0.0.1`。

```text
38000:8000 38001:8001 33000:3000 35432:5432
36379:6379 38080:8080 38848:8848 39848:9848
```

如果每条映射有独立名称或地址，按 **名称、本地地址、本地端口、远端地址、远端端口** 的顺序填写，每行一条，无需表头。支持逗号、制表符或空格分隔，也可以从电子表格直接粘贴五列。

```text
订单接口,127.0.0.1,48000,127.0.0.1,8000
业务数据库,127.0.0.1,45432,127.0.0.1,5432
会话缓存,127.0.0.1,46379,127.0.0.1,6379
管理后台,127.0.0.1,43000,127.0.0.1,3000
```

切换到表格即可核对结果。点击行尾的复制按钮，会在下方插入副本并选中本地端口。修改冲突的端口后再保存。如果中途写入失败，已经保存的隧道会保留，剩余行可以直接重试。

<p align="center">
  <img src="assets/readme/batch.png" alt="批量添加四条固定端口映射，可逐行复制或删除" width="780">
</p>

> “监听所有本地 IPv4 地址”默认关闭。勾选后，整批映射使用 `0.0.0.0`，其他设备可能通过这台机器访问转发端口。只在本机使用时保留 `127.0.0.1` 即可。

## 动态远程目标

在单条隧道的“端口转发 → 目标模式”中配置候选端口。下图中，远端 `8000` 已不可用，新的连接会转到 `8001`，本地仍使用 `38000`。

![订单接口的当前目标、候选端口健康状态和最近切换时间](assets/readme/target.png)

| 模式 | 如何选择目标 | 适合的场景 |
| --- | --- | --- |
| 固定 | 始终使用指定端口 | 数据库或缓存端口长期不变 |
| TCP 探测 | 检查能否通过 SSH 打开目标端口 | 旧进程停止监听后切换 |
| HTTP 探测 | 检查指定路径是否返回预期状态码 | 服务提供健康检查接口 |
| 远程命令 | 读取已确认命令返回的候选端口 | 新旧版本同时健康，需要跟随实际部署状态 |

探测模式会保留当前健康目标。**切换只影响新建连接**，已建立的连接继续使用原来的通道。两个版本同时健康时，单靠探测无法判断哪个版本已经上线。

远程命令使用当前 SSH 身份执行，桌面端和已登录的网页管理员均可确认和测试。应用无法保证命令只读，命令文本也会写入配置和备份。请勿在命令中放入密码或令牌。

详细配置、切换阈值和命令行示例见[动态远程目标使用指南](docs/dynamic-target-guide.md)。

## 日常使用

- **菜单栏与托盘**。图标显示已连接的隧道数，连接过程中显示动画。打开菜单可以切换单条隧道，或全部连接、全部断开。
- **分组与标签**。拖动隧道可调整顺序或移动到其他分组，也可以用「… → 移至分组」。按标签筛选后更容易找到目标服务。
- **命令面板**。点击侧栏的搜索按钮或按 `⌘K` 打开，输入服务名或操作名即可搜索。
- **连接恢复**。在设置中调整自动重连次数和间隔，在隧道的“高级”页设置保活参数。连接异常时可查看活动日志。
- **语言与外观**。在“设置 → 外观”中选择自动、简体中文或英语。自动模式跟随系统或浏览器语言，手动选择保存在当前设备上。

<p align="center">
  <img src="assets/icon-concepts/secure/tray-preview.png" alt="TunnelFlow 在浅色和深色状态栏中的空闲、连接中和数字角标图标" width="400">
</p>

<details>
<summary>查看命令面板和语言设置</summary>

![在命令面板搜索隧道和操作](assets/readme/palette.png)

![在外观设置中选择自动、简体中文或英语](assets/readme/settings.png)

</details>

## 凭据与备份

首次连接时，TunnelFlow 会记录 SSH 主机密钥，并以只读方式检查 `~/.ssh/known_hosts`。如果主机密钥发生变化，应用会拒绝连接并停止自动重试。请先通过可信渠道核对新指纹，再决定是否信任。

| 数据 | 保存与迁移方式 |
| --- | --- |
| SSH 密码和机密变量 | 优先使用系统钥匙串。钥匙串不可用时会回退到权限受限的本地**明文文件**。备份不包含这些值，迁移后需要重新填写。 |
| 密钥文件 | 备份保留文件路径，不包含私钥内容。换设备后请检查路径和文件权限。 |
| 普通变量 | 可在 SSH 用户名中写入 `{{DB_USER}}`。变量修改后，已连接的隧道在下次连接时应用新值。 |
| 机密变量的授权范围 | 只向获准的 SSH 服务器发送。网页端首次授权新服务器时需要重新输入变量值。 |

在“设置 → 备份与恢复”中导出或导入 JSON 配置。**合并**保留现有隧道并添加新隧道，**替换**会先移除现有隧道。使用替换前建议先导出一份备份。

## 命令行

macOS 和 Linux 可用 `tunnel-flow` 控制正在运行的桌面应用。首次启动时，应用会尝试把命令安装到 `~/.local/bin` 等可写目录，也可以在设置中管理安装位置。

```bash
tunnel-flow list
tunnel-flow connect prod-db
tunnel-flow status prod-db --json
tunnel-flow disconnect prod-db
```

命令可以使用隧道编号或完整名称。名称匹配不区分大小写，遇到重名时请改用编号。下表中的 `<目标>` 表示其中一种。

| 命令 | 用途 |
| --- | --- |
| `tunnel-flow list`、`tunnel-flow status <目标>` | 查看列表、状态、端点和流量 |
| `tunnel-flow connect <目标>`、`tunnel-flow disconnect <目标>` | 连接或断开单条隧道 |
| `tunnel-flow connect-all`、`tunnel-flow disconnect-all` | 连接或断开全部隧道 |
| `tunnel-flow add <名称>`、`tunnel-flow edit <目标>`、`tunnel-flow remove <目标>` | 新增、编辑或删除配置。编辑已连接的隧道会先断开它 |
| `tunnel-flow refresh <目标>` | 请求刷新动态目标，稍后用 `status` 查看结果 |
| `tunnel-flow set-password <目标>`、`tunnel-flow clear-password <目标>` | 设置或清除密码 |
| `tunnel-flow trust-host-key <目标>`、`tunnel-flow forget-host-key <目标>` | 核对后信任新主机密钥，或清除已记录的密钥 |
| `tunnel-flow install-cli`、`tunnel-flow uninstall-cli` | 安装或移除命令链接，无需启动桌面应用 |
| `tunnel-flow version`、`tunnel-flow --version`、`tunnel-flow help` | 查看运行版本、本地程序版本或帮助 |

用密钥文件添加一条隧道时，请把示例主机和密钥路径换成自己的配置。

```bash
tunnel-flow add reports --ssh deploy@bastion.example.com \
  --identity "$HOME/.ssh/id_ed25519" \
  --forward 127.0.0.1:35433:db.internal:5432
```

多个隧道共用同一账号时，可以先创建变量。下例中的机密值由终端交互读取。

```bash
tunnel-flow var set DB_USER deploy
tunnel-flow var set DB_PASS --secret
tunnel-flow add shared-db --ssh '{{DB_USER}}@bastion.example.com' \
  --forward 35434:db.internal:5432 --password-var DB_PASS
tunnel-flow var list
```

<details>
<summary>脚本参数、退出码和本地通信</summary>

参数放在子命令之后。使用 `--json` 输出结构化结果，`--timeout` 指定等待秒数（默认 30，范围 1 至 300），`--no-wait` 跳过等待。连接时使用 `--force` 会先断开再重新连接。密码可通过交互提示或 `--password-stdin` 提供。

| 退出码 | 含义 |
| --- | --- |
| 0 | 操作成功。查询状态时表示查询成功，连接状态见返回内容 |
| 1 | 内部错误或读写失败 |
| 2 | 参数或用法错误 |
| 3 | 桌面应用或服务未运行 |
| 4 | 未找到目标、名称不唯一或通信协议版本不匹配 |
| 5 | 连接等操作以错误结束 |
| 6 | 等待超时 |

命令通过配置目录下的 `cli/cli.sock` 与运行中的应用通信。路径过长时，可为双方设置相同的 `TUNNEL_FLOW_SOCKET`，客户端也可以使用 `--socket` 指定路径。

</details>

## 服务端与网页管理

Linux 和 macOS 可运行独立的 `tunnel-flow-cli`，无需桌面环境。服务端使用自己的配置目录，桌面端和服务端之间可以通过备份迁移隧道。

从[发布页](https://github.com/slowslicing/tunnel-flow/releases)获取服务端程序，或按下文构建。仓库提供[服务端安装脚本](docs/cli/install.sh)与[卸载脚本](docs/cli/uninstall.sh)。

```bash
tunnel-flow-cli web set-password
tunnel-flow-cli service install --web
tunnel-flow-cli service status
```

浏览器打开 [本机管理页](http://127.0.0.1:1855)，使用刚设置的管理员密码登录。密码至少 10 个字符，重设后原有会话失效。也可以运行 `tunnel-flow-cli daemon --web` 在前台启动，按 `Ctrl+C` 退出。

管理页默认只监听服务器的回环地址，未内置 TLS。要从自己的电脑访问远程服务器上的管理页，可以先在本机建立 SSH 转发，再打开同一个本机管理地址。

```bash
ssh -N -L 1855:127.0.0.1:1855 user@server.example.com
```

<details>
<summary>后台服务、反向代理与配置路径</summary>

- Linux 使用 systemd，macOS 使用 launchd。运行 `tunnel-flow-cli service uninstall` 可移除后台服务。Linux 用户服务如需在退出登录后继续运行，可按安装提示启用用户驻留。
- 网页管理支持 `--bind` 指定监听地址。对外提供服务时，请在前面部署 HTTPS 反向代理并转发 WebSocket。通过 `--public-host` 指定域名，仅在可信代理后使用 `--trust-proxy`。
- Linux 配置目录为 `~/.config/com.slowslicing.tunnelflow.cli`，macOS 为 `~/Library/Application Support/com.slowslicing.tunnelflow.cli`。可通过 `TUNNEL_FLOW_CONFIG_DIR` 覆盖。
- Linux 日志使用 `journalctl --user -u tunnel-flow-cli -f` 查看，macOS 日志位于 `~/Library/Logs/tunnel-flow-cli.log`。
- 无钥匙串的 Linux 服务端使用 `tunnel_flow_secrets.json` 保存密码，文件权限为 `0600`。建议使用 SSH 密钥文件，目前不支持带口令的私钥。

</details>

## 从源码构建

桌面端基于 Rust、Tauri 2 和 Svelte 5，SSH 引擎使用 `russh`。请安装稳定版 Rust、Node.js 和 pnpm。仓库的构建流程使用 Node.js 22 和 pnpm 11。

```bash
git clone https://github.com/slowslicing/tunnel-flow.git
cd tunnel-flow
pnpm install --frozen-lockfile
```

在 Debian 或 Ubuntu 上构建桌面端时，还需要安装系统依赖。

```bash
sudo apt-get install -y libwebkit2gtk-4.1-dev libgtk-3-dev librsvg2-dev \
  libayatana-appindicator3-dev libssl-dev libxdo-dev build-essential curl wget file
```

### 桌面端

```bash
# 启动开发环境
pnpm tauri dev

# 构建当前平台安装包
pnpm tauri build

# 仅构建未签名的 macOS 应用
pnpm tauri build --bundles app --no-sign
```

### 服务端

网页资源会在编译时嵌入程序。先在仓库根目录执行 `pnpm build:web`，再进入 `src-tauri` 目录，按平台选择一条构建命令。

```bash
# Linux
cargo build --release --no-default-features --features server --bin tunnel-flow-cli

# macOS
cargo build --release --no-default-features --features server,keychain --bin tunnel-flow-cli
```

### 测试

在仓库根目录运行以下命令。

```bash
pnpm check
pnpm lint
pnpm test
pnpm build:web
cargo test --locked --manifest-path src-tauri/Cargo.toml --all-features
```

## 许可与致谢

TunnelFlow 基于上游 2.5.0 版本开发，遵循 [MIT 许可证](LICENSE)，保留原作者的版权声明。

Copyright © 2026 Kalfian

桌面端和网页版可在设置底部查看许可全文，服务端可运行 `tunnel-flow-cli --license`。
