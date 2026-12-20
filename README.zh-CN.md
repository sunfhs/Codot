<p align="center"><img src=".github/codex-usage-icon.png" width="76" alt="Codot"></p>
<h1 align="center">Codot</h1>
<p align="center"><strong>在 Mac 菜单栏和 Windows 任务栏看额度，还能用多少、何时重置，一眼就知道。</strong></p>
<p align="center">
  <a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a>
  &nbsp; · &nbsp; <a href="https://github.com/sunfhs/Codot/releases/tag/v2.0.3">下载 2.0</a>
</p>
<p align="center">
  <a href="https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.3-windows-x64.zip">Windows x64 · 2.0.3</a> &nbsp; · &nbsp; <a href="https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.5-macos-arm64.zip">Mac Apple Silicon · 2.0.5</a> &nbsp; · &nbsp; <a href="https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.5-macos-x64.zip">Mac Intel · 2.0.5</a>
</p>

<p align="center">
  <a href="docs/images/codot-macos.png"><img src="docs/images/codot-macos.png" width="34%" alt="macOS 显示剩余"></a>
  <a href="docs/images/codot-windows.png"><img src="docs/images/codot-windows.png" width="63%" alt="Windows 显示已用"></a>
</p>
<p align="center"><strong>Codot 2.0</strong><br>macOS 显示剩余 &nbsp; · &nbsp; Windows 显示已用</p>

截图里，GPT 的 5 小时额度在 Mac 上显示 **剩余 79%**，在 Windows 上显示 **已用 21%**。两张图采用了不同的显示方式。点开图片可查看原图。

**[Fork、构建与二次开发](CONTRIBUTING.md)** · [Windows](src/) · [macOS](macos/Sources/Codot/) · [SHA-256](https://github.com/sunfhs/Codot/releases/tag/v2.0.3)

[使用指南](docs/README.md) · [Windows 安装与卸载](docs/windows.md) · [Mac 安装与卸载](macos/INSTALLATION.md) · [面板图解](docs/design.md) · [实现路径](docs/implementation.md) · [版本记录](CHANGELOG.md)

## 使用 2.0 面板

1. **选择服务。** 在本机登录 Codex 或 Claude Code。要查看 Antigravity，请保持它在运行。在 Codot 的「服务」里启用需要的项目。
2. **固定常用项。** 单击菜单栏或任务栏里的额度，点图钉切换常驻服务。拖动左侧手柄调整顺序。改名只改显示文字，账号不变。
3. **切换读数。** 在「外观」里选择剩余或已用，按需调整宽度。Windows 右键打开设置，Mac 直接点菜单栏。界面支持中文、英语和日语。

**读图时先看时间。** `5h` 和 `7d` 分别是 5 小时和每周额度。每行右侧是服务返回的重置时间，按电脑当地时间显示。服务名下方的时间表示这次数据采自何时。`—` 表示缺少数据，和 `0%` 含义不同。

## 额度从哪里来

| 服务 | 读取方式 | 读数说明 |
| --- | --- | --- |
| GPT | 使用本机 Codex 登录。Mac 向本地 `codex app-server` 请求额度，Windows 查询账号用量。 | 只显示账号提供的周期。更换账号时请核对来源和时间。 |
| Claude | 优先使用 Claude Code 查询在线用量。可用时回退到 Claude 桌面快照。 | 在线查询至少间隔 5 分钟。快照保留原始时间，不补算重置时间。 |
| Antigravity | 核验本机语言服务的签名、进程与监听端口，再通过本机回环连接读取。 | Gemini 和 Claude/GPT 各有一组额度。后者属于 Antigravity，和上方的独立订阅分开。常驻项显示 Gemini。 |

Codot 不发送聊天提示来测额度。在线查询会访问对应服务，遇到限流会等待。两台电脑各自读取本机账号，不同步登录凭据。

<details>
<summary><strong>读数没更新时怎么办？</strong></summary>

- **Claude 显示快照。** 先看采样时间，打开 Claude 桌面版的用量页可更新记录。Mac 上点「立即刷新」可请求钥匙串访问。授权撤销后请在 Claude Code 重新登录。
- **Antigravity 显示横线。** 确认官方客户端正在运行，等下一轮读取。若只有时间一栏为空，说明服务暂未提供重置时间。
- **额度与预期相反。** 核对「剩余 / 已用」、服务分组和账号，再比较同一时间的官方读数。

</details>

## 下载 2.0

先退出旧版并完整解压 ZIP。Windows 双击 `install.cmd` 安装并随登录启动，或直接运行 `Codot.exe` 使用便携版。Mac 双击 `Install Codot.command`。

| 平台 | 下载包 | 安装 |
| --- | --- | --- |
| Windows 10/11 x64 | [下载 Windows 版](https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.3-windows-x64.zip) | 解压后双击 `install.cmd` |
| Mac（Apple Silicon）macOS 13+ | [下载 Mac · Apple Silicon 版](https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.5-macos-arm64.zip) | 解压后双击 `Install Codot.command` |
| Mac（Intel）macOS 13+ | [下载 Mac · Intel 版](https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.5-macos-x64.zip) | 解压后双击 `Install Codot.command` |

Windows 程序未签名，Mac 使用临时签名且未经 Apple 公证。安装前请用对应的 SHA-256 文件核对下载包。 [Release · SHA-256](https://github.com/sunfhs/Codot/releases/tag/v2.0.3)

## 实现路径与本地构建

两端各自读取额度，再将每个周期的百分比、重置时间、来源和采样时间交给原生界面。切换剩余与已用只改变显示，不触发新查询。

- **Windows · Rust / Win32**　[读取额度](src/poller.rs) → [调度服务](src/provider_poll.rs) → [任务栏和展开面板](src/window.rs)。[Windows 使用说明](docs/windows-beta.zh-CN.md)
- **macOS · Swift / AppKit**　[Mac 入口](macos/Sources/Codot/main.swift) 通过 `account/rateLimits/read` 读取额度，解析时间窗口并绘制菜单栏。[构建脚本](macos/scripts/build_app.sh)

<details>
<summary>从源码构建 2.0</summary>

**Windows** · Rust stable + Visual Studio C++ Build Tools

```powershell
cargo test --release --locked
cargo build --release --locked
.\scripts\package.ps1
```

**macOS** · Xcode Command Line Tools + Swift 6

```sh
cd macos
bash scripts/build_app.sh
bash scripts/test_quota_reader.sh
bash scripts/test_menubar.sh --names
bash scripts/package.sh
```

</details>

## 来源与许可

[sunfhs](https://github.com/sunfhs) 独立维护，与 OpenAI、Anthropic 和 Google 无隶属关系。[MIT 许可](LICENSE) 适用于 Windows 组件。Mac 源码与图形保留原作者权利，具体范围见 NOTICE。

[upstream-ray/codex-usage-monitor](https://github.com/upstream-ray/codex-usage-monitor) · [orangeshushu/CodexVisual](https://github.com/orangeshushu/CodexVisual) · [NOTICE](NOTICE.md)
