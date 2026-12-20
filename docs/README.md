# Codot · 使用指南

[中文](../README.zh-CN.md) · [English](../README.md) · [日本語](../README.ja.md) · [版本记录](../CHANGELOG.md)

| 你正在看什么 | 可以用哪些功能 | 下一步 |
| --- | --- | --- |
| [v1.1.0 安装包](https://github.com/sunfhs/Codot/releases/tag/v1.1.0) | Windows 和 Mac 上的 Codex 双行读数 | [Windows 安装与卸载](windows.md) · [Mac 安装与卸载](../macos/INSTALLATION.md) |
| 公开仓库的源码 | Windows 2.0.0-beta.7 和 Mac 1.x，两个平台的功能有差异 | [Windows 测试版](windows-beta.zh-CN.md) · [Mac 构建](../macos/README.md) |
| 首页的 2.0 预览 | Mac 2.0.5 和 Windows 2.0.3 的多服务面板 | [面板操作](design.md) · [读取与刷新机制](implementation.md) |

## 我该下载哪个文件？

Windows 10/11 x64 选文件名以 `windows-x64.zip` 结尾的安装包。Mac 打开苹果菜单里的「关于本机」，看到 Apple 芯片选 `macos-arm64.zip`，看到 Intel 处理器选 `macos-x64.zip`。GitHub 自动生成的 Source code 压缩包用于自行编译。

## 为什么我安装后只有两行？

v1.1.0 默认显示 Codex 的 5 小时和每周剩余额度。首页的三服务面板来自 2.0 预览版，公开下载中还没有这两个平台的预览安装包。

## 读数和官方页面不一致怎么办？

先确认账号和服务，再核对「剩余」与「已用」。重置时间指额度窗口何时重置，采样时间指上次取得数据的时刻。Antigravity 面板内的 Claude/GPT 和独立 Claude、GPT 订阅分开计量。

## 反馈问题

在 [Issues](https://github.com/sunfhs/Codot/issues) 中注明系统、版本、安装来源、服务、数据来源和采样时间。请先遮挡邮箱、账号标识、个人路径和对话。不要提交登录文件、请求头、令牌或完整日志。

[发布说明](release-notes.md) · [作者、上游项目与许可范围](../NOTICE.md)
