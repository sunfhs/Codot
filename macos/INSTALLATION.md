# Codot · Mac 安装、更新与卸载

[Mac 功能与构建](README.md) · [下载页](https://github.com/sunfhs/Codot/releases/tag/v2.0.3) · [使用指南](../docs/README.md)

## Mac 2.0.5

macOS 13 或以上。在「关于本机」确认芯片，下载 [Apple 芯片版](https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.5-macos-arm64.zip) 或 [Intel 版](https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.5-macos-x64.zip)。在下载目录运行 `shasum -a 256 文件名.zip`，对照发布页同名校验文件。应用采用临时签名，未经 Apple 公证。

退出旧版，解压后双击 `Install Codot.command`。安装到 `/Applications/Codot.app` 后会随登录启动。单击菜单栏里的额度选择服务。若要移除，点击「卸载 Codot」并确认。程序会核对应用和启动项归属，保留偏好及服务登录信息。

[从源码构建](../CONTRIBUTING.md)

## 旧版 v1.1.0

打开「 → 关于本机」，确认系统为 macOS 13 或更新版本，并查看芯片或处理器。

| 机型 | 下载 |
| --- | --- |
| Apple 芯片 | [macOS arm64](https://github.com/sunfhs/Codot/releases/download/v1.1.0/codex-usage-compact-v1.1.0-macos-arm64.zip) |
| Intel 处理器 | [macOS x64](https://github.com/sunfhs/Codot/releases/download/v1.1.0/codex-usage-compact-v1.1.0-macos-x64.zip) |

### 安装前

旧版使用 `CodexVisual.app` 这个文件名。[安装器](https://github.com/sunfhs/Codot/blob/v1.1.0/macos/scripts/install.command) 会把 `~/Applications` 和 `/Applications` 下的同名应用移到 `~/Applications/CodexVisual-backups/`。如果已有独立的同名应用，或已在使用 2.0，请勿直接运行旧安装器。

1. 登录本机 Codex。下载 ZIP 和同名的 `.sha256` 文件，在下载目录用 `shasum -a 256 文件名.zip` 核对摘要。
2. 解压，双击 `Install.command`。程序采用临时签名，未经 Apple 公证。如果系统拦截启动，可查看[旧版源码](https://github.com/sunfhs/Codot/tree/v1.1.0/macos)。
3. 安装到 `~/Applications/CodexVisual.app` 后会自动启动。安装脚本设置登录启动、60 秒刷新和进度条模式。重新安装也会写入这两项显示偏好。

### 如果看不到读数

检查菜单栏剩余空间和系统溢出区域。重新打开应用可查看控制窗口。确认 Codex 已登录，查看数据来源和更新时间。缺失、过期或仅有历史记录时，菜单栏可能显示 `--`。

### 停用或移除旧版

退出应用，在「系统设置 → 通用 → 登录项与扩展」中检查启动项。旧版登录项位于 `~/Library/LaunchAgents/com.orangeshushu.CodexVisual.plist`。只在确认其 `ProgramArguments` 指向本次安装，且应用确实属于此版本后，才将对应启动项和应用移入废纸篓。保留其他同名应用、偏好和备份。重新登录后生效。
