# Codot · 额度读取与刷新

[使用指南](README.md) · [面板图解](design.md) · [版本记录](../CHANGELOG.md)

## 从账号到进度条

以 5 小时窗口为例，服务返回已用 21% 时，选择「剩余」会显示 79%。切换显示方向只需计算一次 `100 − 已用百分比`。重置时间来自服务，切换方向、排序、改名或固定服务都不会重新计算额度周期。

| 2.0 数据来源 | 请求路径 | 更新条件 |
| --- | --- | --- |
| GPT | macOS 通过本机 Codex 的 `app-server` 请求 `account/rateLimits/read`。Windows 使用本机登录向账号用量服务发起查询。 | 以服务返回的时间窗口为准。没有周额度时，不用其他周期填补。 |
| Claude Code | 通过本机 Claude Code 授权查询 Anthropic 用量。Mac 通过钥匙串读取授权。 | 在线自动查询至少间隔 5 分钟。限流时按服务要求等待，手动刷新也受限制。 |
| Claude 桌面快照 | 读取桌面客户端已经记录的用量。Mac 只选当前活动组织的最近一条匹配记录。 | 快照时间由桌面客户端决定。打开官方用量页可让客户端更新记录。 |
| Antigravity | 核对语言服务签名、进程路径和监听端口，通过本机回环连接查询正在运行的客户端。 | 自动读取至少间隔 60 秒。客户端关闭后无法独立刷新。 |

### Claude 授权过期时

Mac 2.0.6 在钥匙串拒绝读取或授权到期时，尝试通过已验签的 Claude Code 安全模式读取内置 `/usage`。识别到官方命令说明才会提交该命令，遇到登录、信任或设置提示时不会代为确认。成功时来源显示 **Claude Code /usage**，时间来自官方页面。查询失败时仍可显示带时间戳的桌面快照。Windows 2.0.3 的授权逻辑保持不变。

首次使用这条备用路径时，请用 Claude Code 在空目录 `~/Library/Application Support/Codot/Usage` 完成首次设置，自行决定是否信任此目录。请保持目录为空。CLI 界面变化可能导致解析失败。用量读取成功只说明本次采样有效，不能证明下次授权一定会自动续期。

Mac 有可用快照时会标注来源和时间，满 10 分钟标为非实时，满 24 小时隐藏。桌面账号可能与 CLI 账号不同，两者的用量不会相加。若 macOS 提示授权，请核对请求方和钥匙串条目。需要恢复登录时，在官方客户端完成。

### Antigravity 为什么有四行？

| 分组 | 5 小时 | 每周 |
| --- | --- | --- |
| Gemini | `gemini-5h` | `gemini-weekly` |
| Claude/GPT | `3p-5h` | `3p-weekly` |

这两组都属于 Antigravity。分组名称无法证明某个具体模型可用，请以客户端模型选择器为准。Codot 按服务返回的剩余比例计算进度，缺少重置时间时显示横线。固定 Antigravity 后，常驻位置显示 Gemini。

## 源码索引

| 环节 | Windows 2.0.3 · Rust / Win32 | macOS 2.0.6 · Swift / AppKit |
| --- | --- | --- |
| 入口 | [main.rs](../src/main.rs) | [main.swift](../macos/Sources/Codot/main.swift) |
| 额度与授权 | [账号读取](../src/poller.rs) · [Claude 授权](../src/claude_auth.rs) | [服务与调度](../macos/Sources/Codot/Services.swift) · [桌面快照](../macos/Sources/Codot/ClaudeDesktop.swift) |
| Antigravity | [本机服务](../src/anti_local.rs) | [本机服务](../macos/Sources/Codot/Antigravity.swift) |
| 界面 | [任务栏](../src/window.rs) · [展开面板](../src/window/flyout.rs) | [面板与排序](../macos/Sources/Codot/Panel.swift) |
| 打包 | [package.ps1](../scripts/package.ps1) | [package.sh](../macos/scripts/package.sh) |

## 数据边界

每台电脑使用自己的登录状态。Codot 不在设备之间同步凭据，不向模型发送测试消息。在线用量查询需要联网，检查更新会连接 GitHub。分享问题前请遮挡账号、个人路径和凭据信息。
