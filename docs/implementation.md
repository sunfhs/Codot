# Codot · 额度读取与刷新

[使用指南](README.md) · [面板图解](design.md) · [版本记录](../CHANGELOG.md)

## 从账号到进度条

以 5 小时窗口为例，服务返回已用 21% 时，选择「剩余」会显示 79%。切换显示方向只需计算一次 `100 − 已用百分比`。重置时间来自服务，切换方向、排序、改名或固定服务都不会重新计算额度周期。

| 2.0 预览中的来源 | 请求路径 | 更新条件 |
| --- | --- | --- |
| GPT | macOS 通过本机 Codex 的 `app-server` 请求 `account/rateLimits/read`。Windows 使用本机登录向账号用量服务发起查询。 | 以服务返回的时间窗口为准。没有周额度时，不用其他周期填补。 |
| Claude Code | 通过本机 Claude Code 授权查询 Anthropic 用量。Mac 通过钥匙串读取授权。 | 在线自动查询至少间隔 5 分钟。限流时按服务要求等待，手动刷新也受限制。 |
| Claude 桌面快照 | 读取桌面客户端已经记录的用量。Mac 只选当前活动组织的最近一条匹配记录。 | 快照时间由桌面客户端决定。打开官方用量页可让客户端更新记录。 |
| Antigravity | 核对语言服务签名、进程路径和监听端口，通过本机回环连接查询正在运行的客户端。 | 自动读取至少间隔 60 秒。客户端关闭后无法独立刷新。 |

### Claude 授权过期时

授权检查和额度查询分别调度。Mac 2.0.5 检测到授权到期后，尝试在空终端中以安全模式启动已验签的官方 CLI，不向它输入提示词。Windows 2.0.3 使用已验签的 CLI 查询登录状态。授权更新由官方客户端负责。

命令成功退出无法证明已续期。要判断是否恢复，先确认有效期已经延长，再看 **Claude Code** 来源的采样时间是否推进。网络、授权撤销和客户端版本变化都可能影响结果。

Mac 有可用快照时会标注来源和时间，满 10 分钟标为非实时，满 24 小时隐藏。桌面账号可能与 CLI 账号不同，两者的用量不会相加。若 macOS 提示授权，请核对请求方和钥匙串条目。需要恢复登录时，在官方客户端完成。

### Antigravity 为什么有四行？

| 分组 | 5 小时 | 每周 |
| --- | --- | --- |
| Gemini | `gemini-5h` | `gemini-weekly` |
| Claude/GPT | `3p-5h` | `3p-weekly` |

这两组都属于 Antigravity。分组名称无法证明某个具体模型可用，请以客户端模型选择器为准。Codot 按服务返回的剩余比例计算进度，缺少重置时间时显示横线。固定 Antigravity 后，常驻位置显示 Gemini。

## 2.0 分支源码索引

| 功能 | Windows 2.0.3 · `windows/codot-2.0.3` | macOS 2.0.5 · `macos/codot-2` |
| --- | --- | --- |
| 程序入口 | `src/main.rs` | `macos/Sources/Codot/main.swift` |
| Claude | `src/claude_auth.rs`、`src/poller.rs` | `macos/Sources/Codot/Services.swift`、`ClaudeDesktop.swift` |
| Antigravity | `src/anti_local.rs` | `macos/Sources/Codot/Antigravity.swift` |
| 展开面板 | `src/window/flyout.rs` | `macos/Sources/Codot/Panel.swift` |

[Windows 分支说明](windows-2.zh-CN.md) · [Mac 分支说明](macos-2.zh-CN.md)

## 主分支源码索引

以下链接对应 `main` 上的 Windows 2.0.0-beta.11 和 Mac 1.1.0，均早于首页截图中的实现。

| 环节 | Windows · Rust / Win32 | macOS · Swift / AppKit |
| --- | --- | --- |
| 数据读取 | [账号用量](../src/poller.rs) · [本机 Antigravity](../src/anti_local.rs) | [Codex 账号请求与本地回退](../macos/Sources/CodexVisual/main.swift) |
| 刷新与重试 | [按服务调度](../src/provider_poll.rs) · [重置窗口](../src/quota_refresh.rs) · [限流](../src/retry_after.rs) | [定时器与窗口状态](../macos/Sources/CodexVisual/main.swift) |
| 原生界面 | [任务栏](../src/window.rs) · [展开面板](../src/window/flyout.rs) | [菜单栏状态项](../macos/Sources/CodexVisual/main.swift) |
| 构建 | [Cargo 清单](../Cargo.toml) | [Swift 包](../macos/Package.swift) |

## 数据边界

每台电脑使用自己的登录状态。Codot 不在设备之间同步凭据，不向模型发送测试消息。在线用量查询需要联网，检查更新会连接 GitHub。分享问题前请遮挡账号、个人路径和凭据信息。
