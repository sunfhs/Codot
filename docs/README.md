# Codot · 使用指南

[中文](../README.zh-CN.md) · [English](../README.md) · [日本語](../README.ja.md) · [版本记录](../CHANGELOG.md)

## 下载 Codot 2.0

| 平台 | 安装包 | 操作 |
| --- | --- | --- |
| Windows 10/11 x64 | [Windows 2.0.3](https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.3-windows-x64.zip) | [安装与便携模式](windows.md) |
| macOS 13+ · Apple 芯片 | [Mac 2.0.6 arm64](https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.6-macos-arm64.zip) | [安装与卸载](../macos/INSTALLATION.md) |
| macOS 13+ · Intel | [Mac 2.0.6 x64](https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.6-macos-x64.zip) | [安装与卸载](../macos/INSTALLATION.md) |

Mac 用户可在「关于本机」查看芯片。请下载对应的 ZIP 和[校验文件](https://github.com/sunfhs/Codot/releases/tag/v2.0.3)。GitHub 自动生成的 Source code 压缩包用于自行编译。

## 使用与修改

- [面板图解](design.md) · [额度、授权和刷新机制](implementation.md)
- [Windows 操作说明](windows-beta.zh-CN.md) · [Mac 操作说明](../macos/README.md)
- [二次开发指南](../CONTRIBUTING.md) · [版本清单](versions.json) · [历史交接记录](HANDOFF.zh-CN.md)

如果仍然只有两行，请检查「服务」中是否已启用其他服务，以及是否还在运行旧版。1.x 的旧安装包只支持 Codex。安装 2.0 前请退出旧程序，避免两个版本同时自启。

## 读数和官方页面不一致怎么办？

先确认账号和服务，再核对「剩余」与「已用」。重置时间指额度窗口何时重置，采样时间指上次取得数据的时刻。Antigravity 面板内的 Claude/GPT 和独立 Claude、GPT 订阅分开计量。

## 反馈问题

在 [Issues](https://github.com/sunfhs/Codot/issues) 中注明系统、版本、安装来源、服务、数据来源和采样时间。请先遮挡邮箱、账号标识、个人路径和对话。不要提交登录文件、请求头、令牌或完整日志。

[发布说明](release-notes.md) · [作者、上游项目与许可范围](../NOTICE.md)
