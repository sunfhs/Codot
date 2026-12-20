# Codot v1.1.0 · Windows & macOS

[English](https://github.com/sunfhs/Codot/blob/main/README.md) · [简体中文](https://github.com/sunfhs/Codot/blob/main/README.zh-CN.md) · [日本語](https://github.com/sunfhs/Codot/blob/main/README.ja.md) · [Changelog](https://github.com/sunfhs/Codot/blob/main/CHANGELOG.md)

**Codex only · 仅支持 Codex · Codex 専用**

The multi-service screenshots on the project page show a separate 2.0 preview.

| Platform · 平台 · 環境 | ZIP | Run after extraction · 解压后运行 · 展開後に実行 |
| --- | --- | --- |
| Windows 10/11 x64 | [Windows x64](https://github.com/sunfhs/Codot/releases/download/v1.1.0/codex-usage-compact-v1.1.0-windows-x64.zip) | `install.cmd` |
| macOS 13+ · Apple Silicon | [Mac arm64](https://github.com/sunfhs/Codot/releases/download/v1.1.0/codex-usage-compact-v1.1.0-macos-arm64.zip) | `Install.command` |
| macOS 13+ · Intel | [Mac x64](https://github.com/sunfhs/Codot/releases/download/v1.1.0/codex-usage-compact-v1.1.0-macos-x64.zip) | `Install.command` |

## English

Sign in to Codex on this computer. The taskbar or menu bar shows the remaining five-hour and weekly allowances with local reset times. This release starts at login and supports English, Chinese and Japanese. The Claude and Antigravity panels shown in the preview are not included.

Verify the ZIP against its matching SHA-256 file. Windows binaries are unsigned. Mac apps are ad-hoc signed and not notarized. Check for existing apps before installing. The Mac installer moves existing copies named `CodexVisual.app`. The Windows uninstaller removes the shared `CodexUsage` installation directory and a startup entry named `ClaudeCodeUsageMonitor`. Avoid these scripts if they would affect another app.

## 简体中文

先在本机登录 Codex。任务栏或菜单栏显示 5 小时和每周剩余额度，以及本地重置时间。安装后随登录启动，支持中英日三种语言。首页预览中的 Claude 和 Antigravity 面板不包含在此版本中。

请核对 ZIP 和对应的 SHA-256 校验文件。Windows 程序未签名，Mac 程序使用临时签名，未经 Apple 公证。Mac 安装器会移动同名的 `CodexVisual.app`。Windows 卸载器会删除共享的 `CodexUsage` 安装目录和 `ClaudeCodeUsageMonitor` 启动项。若会影响独立应用，请勿运行相关脚本。

[Windows 安装与卸载](https://github.com/sunfhs/Codot/blob/main/docs/windows.md) · [Mac 安装与卸载](https://github.com/sunfhs/Codot/blob/main/macos/INSTALLATION.md)

## 日本語

この端末で Codex にログインしてください。タスクバーまたはメニューバーに 5 時間枠と週間枠の残り、現地時間でのリセット時刻が表示されます。ログイン時に自動起動し、日本語、中国語、英語に対応します。プレビューの Claude と Antigravity は含まれません。

ZIP の SHA-256 を確認してください。Windows 版は未署名、Mac 版はアドホック署名で未公証です。Mac のインストーラーは既存の `CodexVisual.app` を移動します。Windows のアンインストーラーは共有の `CodexUsage` インストール先と `ClaudeCodeUsageMonitor` の自動起動項目を削除します。別のアプリに影響する場合は該当するスクリプトを実行しないでください。
