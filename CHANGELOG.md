# Codot · Changelog

[Downloads](https://github.com/sunfhs/Codot/releases) · [中文说明](docs/README.md) · [English](README.md) · [日本語](README.ja.md)

## 2.0 preview · Unreleased

The [side-by-side screenshots](docs/design.md) show macOS 2.0.5 and Windows 2.0.3. Neither build is included in the public v1.1.0 downloads.

- Pin one service and click to see GPT, Claude and Antigravity together. Rename or reorder services independently of the pinned item.
- Switch between used and remaining quota. Compare local reset dates with the timestamp of each reading.
- See separate Gemini and Claude/GPT limits within Antigravity when the running client reports them.
- macOS 2.0.5 can show a timestamped Claude Desktop snapshot while Claude Code access is unavailable. Windows 2.0.3 shows per-service sample times and the oldest reading in the flyout.

## Private branches

| Platform | Branch | Source snapshot |
| --- | --- | --- |
| [macOS 2.0.5](docs/macos-2.zh-CN.md) | `macos/codot-2` | 862e42ba777c76b31a87d28302e555aa5317eca9 |
| [Windows 2.0.3](docs/windows-2.zh-CN.md) | `windows/codot-2.0.3` | 81624a4f1d4fa35ae82bd576957312f81e789486 |

The default branch retains [Windows beta.11](docs/windows-beta.zh-CN.md) and [macOS 1.1.0](macos/README.md). See the [baseline version manifest](docs/versions.json) for earlier builds.

## [1.1.0](https://github.com/sunfhs/Codot/releases/tag/v1.1.0) · Windows and macOS

- Merge the macOS menu-bar app into macos/ while keeping the Windows taskbar app.
- Add Japanese to macOS menus, messages, locale detection and saved preferences.
- Keep remaining percentages and local reset timestamps consistent in Chinese, Japanese and English on Windows.
- Add complete Chinese, Japanese and English project documentation.
- Build Windows x64, macOS Apple Silicon and macOS Intel downloads in one release.
- Add macOS login-start installation with backups; point Mac update checks to this project.

## [1.0.0](https://github.com/sunfhs/Codot/releases/tag/v1.0.0) · Windows

首次发布 Codex Usage Compact，基于 upstream-ray/codex-usage-monitor v1.10.0。

- 任务栏组件宽高缩小为原始版本的 1/2，按任务栏高度垂直居中。
- 黑色背景像素改为完全透明。
- 隐藏中间的 GPT/OpenAI 图案。
- 中文恢复时间仅保留时间/日期，移除“重置”后缀。
- 默认简体中文、细连续进度条、大字选项、每 60 秒刷新。
- 安装后默认开机后台启动。
- 更新来源指向本仓库，避免更新回上游未定制外观。
- 提供完整源码、设计过程截图、安装器和便携 ZIP 打包脚本。
