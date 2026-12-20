> 历史开发记录。当前构建和发布方式见[二次开发指南](../CONTRIBUTING.md)。

# Codot 私库交接 · Windows → macOS

> 本文是 2.0 开发前的历史记录。当前版本和分支请看[使用指南](README.md)与[版本记录](../CHANGELOG.md)。

2026-12-19（东京时间） · 仓库 [sunfhs/Codot-private](https://github.com/sunfhs/Codot-private) · 从 main 开始

## 1. 给 Mac 新会话的任务

> 只在 sunfhs/Codot-private 开发。先读 docs/HANDOFF.zh-CN.md、docs/versions.json 和 docs/windows-beta.zh-CN.md。核对远端与本地未提交改动，先在 Mac 原生编译和测试 macos/ 的 1.1.0 基线，再从 main 开开发分支，升级现有 Swift/AppKit 菜单栏应用。保留原菜单栏外观，参照 Windows beta.11 实现 GPT、Claude、Antigravity 多服务，支持排序、常驻、改名、缩放、剩余/已用和后台恢复。先跑脱敏样例，再验证真实只读数据。不做 Muse、手机端或账号同步，不调用模型测试，不截图监控，不复制任何登录凭据。无需重复设计评审。若发现 Windows 共用逻辑问题，用独立提交处理，明确区分编译、实机、模拟和未验证的结论。不要发布 Release、推送公开仓库或覆盖已有安装。按照用户最新指示决定是否推送私库。

**先决定目的。** 只想重新编译旧 Mac 版，做完第 3 节即可。要在 Mac 上用新版功能，继续第 4 至 8 节。Windows Rust 与 Mac Swift 是两个实现，重新编译 Swift 不会自动获得 Windows 的新增功能。

## 2. 当前交付和版本边界

| 对象 | 真实状态 | 依据 |
|---|---|---|
| Windows | 2.0.0-beta.11，工作站已安装；97 项自动测试通过，3 项依赖本机环境的测试默认跳过 | Cargo.toml、Cargo.lock、src/、tests/read_only.rs |
| macOS | 1.1.0，内部构建号 110，最低 13.0，Swift tools 6.0 | macos/Resources/Info.plist、macos/Package.swift |
| 公开仓库 | 交接时 main 为 7791e1e，即 beta.7；公开下载仍指向旧版 | 不向该仓库推送私库开发内容 |
| 私库 | main 含交接文档和安装版本修正；v2.0.0-beta.11 是本机运行版的源码快照 | [版本清单](versions.json) 记录私库提交、来源提交、原始源码包和 Windows 可执行文件的 SHA-256 |

私库使用独立的线性快照历史。标签覆盖 v1.0.0、v1.1.0 和 v2.0.0-beta.1 至 v2.0.0-beta.11。beta.6、beta.7 取自公开 Git 提交，其余 beta 从本机源码包恢复，文本换行按基线规范化。恢复提交的日期是导入日期。清单的 commit 指向私库，source_commit 是本机导入前的来源标识，恢复提交不保证在公开 GitHub 可见。源码包哈希只适用于当时的原始 zip，GitHub 自动生成的 zip 会不同。没有把编译产物、凭据或用户设置提交到源码仓库。

每个快照的发布工作流均存作 docs/reference/release.yml.txt，不自动执行。旧流程可能同时发布两端，跨端版本不齐时不要启用。历史标签里的旧原型与 Muse 说明仅供追溯。主线功能以 beta.11 与本文件为准。

| Windows 标签后缀 | 关键变化 |
|---|---|
| beta.1 | 初版原生面板、排序和常驻 |
| beta.2 | 桌面文字读取和交互调整 |
| beta.3 | 快照合并、缓存与过期处理 |
| beta.4 | Claude Code 用量优先于桌面快照 |
| beta.5 | 本机 Antigravity、缩放、改名；曾包含 Muse |
| beta.6 | 删除 Muse，兼容旧设置 |
| beta.7 | 已用、剩余切换 |
| beta.8 | 高对比深色底板及可读性修正 |
| beta.9 | 首版静默续期，实测单凭 JSON 状态成功不足以判定续期 |
| beta.10 | 文本模式状态检查、CLI 版本选择和诊断记录 |
| beta.11 | 续期独立于用量轮询，增加前后到期时间证据 |

## 3. Mac 端首次接手和重编译

Mac 需要有此私库读取权限的 GitHub 登录、Git、Swift 6 工具链、macOS SDK 和 jq。以下从一个没有同名目录的工作目录开始。已有克隆时先检查 git status 和 git remote -v，确认是私库再拉取，保留未提交工作。

```bash
gh auth status
gh repo clone sunfhs/Codot-private
cd Codot-private
git remote -v
git fetch origin --tags
git status -sb
git rev-parse --short HEAD
git switch -c macos/codot-2 origin/main
xcode-select -p
swift --version
command -v jq
cd macos
plutil -lint Resources/Info.plist
bash scripts/build_app.sh
bash scripts/test_quota_reader.sh
bash scripts/test_menubar.sh
codesign --verify --deep --strict --verbose=2 build/CodexVisual.app
/usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' build/CodexVisual.app/Contents/Info.plist
/usr/libexec/PlistBuddy -c 'Print :CFBundleVersion' build/CodexVisual.app/Contents/Info.plist
```

逐条确认成功。没有 gh 时也可使用已配置权限的 Git HTTPS 或 SSH 克隆。脚本会重建 macos/build/CodexVisual.app，默认临时签名；不覆盖 /Applications。测试脚本依赖临时样例和编译产物，每次改代码先重建，避免测试旧二进制。test_menubar.sh 从 main.swift 截取启动入口前的定义，拆文件时要同步更新测试编译方式。

确认旧实例已退出后执行 `open build/CodexVisual.app`。新旧版共用 com.orangeshushu.CodexVisual 和 UserDefaults，避免同时运行。先记录原设置，再测试迁移。不要直接运行 install.command。实测通过后可在 macos 运行 `bash scripts/package.sh`。它读取 Info.plist，按当前架构打包和生成校验文件，不是通用双架构包。未签开发者证书或未公证时明确注明。首次复编保留 1.1.0 / 110，完成 Mac 新功能后单独升版本与构建号，更新文档和测试。不要把 Windows 的 beta 字符串直接填进苹果的数字版本字段。

## 4. 从哪些文件改起

| 功能 | Windows 参考 | macOS 入口与建议 |
|---|---|---|
| 读取与解析 | src/poller.rs、src/models.rs | macos/Sources/CodexVisual/main.swift 的 QuotaWindow、QuotaSnapshot、QuotaReader.readLatest；保留原 Codex 读取，按服务拆出协议和适配器 |
| 任务调度 | src/provider_poll.rs、src/quota_refresh.rs、src/retry_after.rs | AppDelegate.finishRefresh、刷新定时器；后台任务按服务合并，主线程只提交视图状态 |
| 常驻、排序、别名 | src/panel_state.rs、src/window.rs | UserDefaults、MenuBarDisplayMode；新增稳定键和版本，旧位置、语言、刷新偏好可继续读取 |
| 视图 | src/window/flyout.rs、src/quota_text.rs | AppDelegate.statusItem、QuotaProgressView、QuotaWindowView、QuotaOverviewView、update、updateWindow |
| 认证和恢复 | src/claude_auth.rs、src/desktop.rs、src/anti_local.rs | 重新核实 macOS 客户端能力、签名、授权与本地通信，不移植 Win32 路径、UIA 或证书代码 |

先跑通默认 GPT 单服务，接入可注入的模拟数据源，再联调多服务。现有 QuotaWindow 使用整数已用百分比及必填 resetAt。新模型要能区分缺数据、真零、无重置时间和不支持的周期，保留小数精度，旧缓存解码失败时安全降级。不要为重用 Rust 引入跨语言绑定或重做整个菜单栏。

## 5. 服务读取与安全边界

**GPT / Codex**。Windows 用本机现有登录查询 wham/usage。Mac 已有 CodexAppServerExchange，启动 codex app-server --stdio，走 account/rateLimits/read。保留现有解析 rateLimitsByLimitId 与旧 rateLimits 的能力，以及会话记录、只读 SQLite 和缓存回退。测试优先用 CODEX_VISUAL_ACCOUNT_RESPONSE_FILE，隔离缓存目录。查清来源与新鲜度，尤其防止换号后显示旧记录。GPT 主号只是别名，不按名字猜身份，不跨设备同步副号。

**Claude**。Windows 先查本机 Claude Code 登录对应的用量接口，桌面快照仅作补充。解析 limits 和 five_hour / seven_day，模型专用额度单列。桌面版已登录不能证明 Claude Code 也已登录。Mac 先验证官方客户端可用的只读途径及用户授权，检查凭据存储方式和可用 CLI。不要推断 Windows 的非公开用量接口在 Mac 上必定可用。若需要额外权限，明确说明目的。无法安全读取时显示原因，不在后台反复弹窗。

**Antigravity**。Windows 只从正在运行的本机客户端读取 Gemini 周额度，校验语言服务进程与回环端口归属，用本地 CSRF 信息，禁止代理和重定向。客户端使用自签证书，现有放宽仅限已核验的本机服务，不能推广到通用网络客户端。Mac 需独立核实对应进程、签名和受支持的通信方式。不要遍历端口、借云端 OAuth 或把 HTTP 401 解释为没订阅。暂时没有可靠数据源时停用并说明原因。不要为了凑齐界面填模拟额度。

**共同限制**。不得以 claude -p、codex exec、agy -p 或推理接口探测额度。不做截图、OCR、Computer Use 常驻监控，不复制其他设备的凭据，不把令牌、请求头、响应体、账号标识或本地日志写进仓库。只对明确启用的服务工作。凭据失效或账号变化清除对应旧数据，迟到的旧请求按代次丢弃。后台读取仍有网络成本和限流风险。

## 6. Claude 续期的已知事实与排障

2026-12-19，东京时间。beta.9 到 11:06 仍未续期，命令返回成功但接口 401。14:21 使用本机签名版本 2.1.352 的 auth status --text 后，过期时间延长到 22:21:20，真实接口 200，5h、7d 均可读。版本与参数同时变化，不能断言根因。**这是一次手动触发的实测，beta.11 全自动续期尚待验证。** 22:30 的一次检查安排在 Windows 工作站，Mac 不要重复触发或抢先登录。晚于此时接手请先查看后续记录，不要沿用过期结论。

- Windows 在启用 Claude 后通过现有 5 秒定时器检查到期时间，另有轮询前检查。未到期不启动 CLI。只运行经签名校验的内置 CLI，命令超时 30 秒，失败退避 5、15、60 分钟。更新由 CLI 负责，Codot 不写凭据、不主动兑换刷新令牌。
- 查看本机 %APPDATA%\CodexUsage\claude-renewal.json 的 attempt_unix（秒）、before_expiry_ms / after_expiry_ms（毫秒）、cli_version、command_ok 和 expiry_advanced。只保存最后一次尝试。续期成功应同时满足到期时间延长、采样时间推进、未使用历史快照且后续额度读取有效。其他客户端可能同时续期，证据不足就写明。
- 缺 5h 重置时间可能是窗口未开始，不发模型请求激活窗口。401/403 先查授权，429 按 Retry-After 延后，缺省或零提示再退避。新认证不会解除服务端限流。撤销授权需要本人登录。
- Mac 不硬编码 Windows 的临时版本优先级。先确认候选命令行为，再验证一次自然到期。若官方客户端不能静默恢复，明确标记限制和手动恢复路径。

## 7. 功能验收清单

1. 保留原 NSStatusItem 的数字、双行进度条和重置时间布局。切换常驻不挤动相邻图标。仅周额度单行居中，更多额度在面板查看。缩放参考 Windows 50% 到 100%、每 5% 一档，按 Mac 菜单栏可读性实测。
2. 单击展开或收起，外部点击与 Esc 收起。拖动排序和常驻互不影响，提供键盘或菜单上移下移。改名可取消、清空恢复默认。常驻断线显示缺数，不能悄悄改成 GPT。重启保留设置。
3. 默认剩余，允许切换已用。条长、文字和提示同步，低额度提醒始终按剩余判断。测试已用 0、0.4、30、99.6、100；只有真实满额或耗尽才呈现 100% 或 0%。缺失用 —，不填 100%。测试单周、缺重置时间、额外模型与未知周期。
4. 三服务并行时一个失败不阻塞其余。切换常驻、排序、缩放和切换方向不触发额外请求。单服务在途请求合并。缓存注明时间，跨重置点逐项清空。测试更换账号、退出登录、休眠唤醒、断网恢复、限流期间手动刷新和 CLI 缺失。
5. 在 Mac 检查深浅色、Retina、刘海屏可用宽度、跨屏、日中英、菜单焦点和反复开关后的 CPU/内存。区分模拟、真实查询、自然续期和长期运行。记录系统、架构、Swift 版本、提交、失败用例和待办，不记录账号信息。

## 8. 双端协作与回退

- Mac 克隆后的 origin 应为 sunfhs/Codot-private。Windows 原工作区中 private 指向私库，origin 仍指向公开仓库。提交前检查 git remote -v、git diff --cached --stat。两台设备只从私库 main 同步，经用户授权推送对应私库分支。不要使用 git push --mirror 或覆盖远端。Windows 原工作区有同名旧标签，私库标签映射保存在 refs/private-tags/；查私版历史建议全新克隆私库。
- Mac 能修改 Windows 源码和样例，Windows GDI、WinTrust、UIA 及真实任务栏仍需 Windows 构建实测。Windows 能审查 Swift，不能替代 macOS 的 AppKit 编译、签名和实机测试。跨平台改动分提交，交接时写明改动、测试结果、复现步骤、回退点。
- Windows 用 Rust 和匹配目标的原生链接器，在根目录运行 `cargo test --locked` 和 `cargo build --release --locked`。本机使用 x86_64-pc-windows-gnu。常规测试不含真实账号检查，勿整批执行 ignored 测试。产物 target/release/codex-usage.exe。先退出旧实例再替换，保留 %APPDATA%\CodexUsage\settings-v2.json。用 scripts/package.ps1 打包。私库 main 修正安装版本传参，历史标签未回改。
- Windows 版本源是 Cargo.toml，配套 Cargo.lock、build.rs 的 PE 字符串和分发脚本。PE 数值字段丢弃预发布后缀，排障使用完整版本、提交和哈希。现有更新器仍按 Cargo 的公开项目地址查 Release，Mac 的旧更新入口也不指向私库。私有测试版以手动构建为准，不把私库访问令牌塞进客户端。
- 需要回退时先保留未提交工作，在单独克隆中从指定标签建立分支再编译。保留上一可用应用与本机设置，不把缓存或凭据带到另一台机器。Mac 可先回退到本次交接的 macos 目录，旧版设置键保持兼容。
- 下一轮交付应更新 [版本清单](versions.json) 与测试记录。当前私库没有自动发布，Git 标签也不代表已签名、已公证或 GitHub Release。
