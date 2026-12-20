# Codot · 使用指南

[中文](../README.zh-CN.md) · [English](../README.md) · [日本語](../README.ja.md) · [版本记录](../CHANGELOG.md)

| 你正在看什么 | 可以用哪些功能 | 下一步 |
| --- | --- | --- |
| [v1.1.0 安装包](https://github.com/sunfhs/Codot/releases/tag/v1.1.0) | Windows 和 Mac 上的 Codex 双行读数 | [Windows 安装与卸载](windows.md) · [Mac 安装与卸载](../macos/INSTALLATION.md) |
| 本仓库的 `main` | Windows 2.0.0-beta.11 和 Mac 1.1.0 | [Windows 测试版](windows-beta.zh-CN.md) · [Mac 构建](../macos/README.md) |
| 首页的 2.0 预览 | Mac 2.0.5 和 Windows 2.0.3 的多服务面板 | [面板操作](design.md) · [读取与刷新机制](implementation.md) |

## 如何找到截图中的 2.0？

在 GitHub 文件列表上方的分支菜单里选择对应分支。两个版本各自独立构建，切换前请保存本地改动。

| 平台 | 分支 | 构建入口 |
| --- | --- | --- |
| macOS 2.0.5 | `macos/codot-2` | 在 `macos/` 下运行 `bash scripts/build_app.sh` 和 `bash scripts/package.sh` |
| Windows 2.0.3 | `windows/codot-2.0.3` | 在仓库根目录运行 `cargo build --release --locked` |

[Windows 2.0.3 使用说明](windows-2.zh-CN.md) · [Mac 2.0.5 版本说明](macos-2.zh-CN.md) · [历史交接记录](HANDOFF.zh-CN.md) · [主分支版本清单](versions.json)

## 公开版 v1.1.0 该下载哪个文件？

Windows 10/11 x64 选文件名以 `windows-x64.zip` 结尾的安装包。Mac 打开苹果菜单里的「关于本机」，看到 Apple 芯片选 `macos-arm64.zip`，看到 Intel 处理器选 `macos-x64.zip`。GitHub 自动生成的 Source code 压缩包用于自行编译。

## 为什么我安装后只有两行？

v1.1.0 默认显示 Codex 的 5 小时和每周剩余额度。首页的三服务面板来自 2.0 预览版，公开下载中还没有这两个平台的预览安装包。

## 读数和官方页面不一致怎么办？

先确认账号和服务，再核对「剩余」与「已用」。重置时间指额度窗口何时重置，采样时间指上次取得数据的时刻。Antigravity 面板内的 Claude/GPT 和独立 Claude、GPT 订阅分开计量。

## 反馈问题

向团队反馈时请注明系统、版本、安装来源、服务、数据来源和采样时间。请先遮挡邮箱、账号标识、个人路径和对话。不要提交登录文件、请求头、令牌或完整日志。

[发布说明](release-notes.md) · [作者、上游项目与许可范围](../NOTICE.md)
