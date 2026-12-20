# Codot · macOS

[中文](../README.zh-CN.md) · [English](../README.md) · [日本語](../README.ja.md) · [安装与卸载](INSTALLATION.md)

## 菜单栏与展开面板

**公开版 v1.1.0** 在菜单栏常驻两行 Codex 额度。上排显示 5 小时剩余额度和重置时间，下排显示周剩余额度和重置日期。单击可调整语言、刷新间隔和显示样式。

![公开版 Mac 菜单栏](../docs/images/macos-menu-bar.png)

**2.0.5 预览** 可以在「服务」中选择 GPT、Claude 和 Antigravity，用图钉切换常驻服务。点服务名称旁的手柄拖动排序。菜单栏空间不足时，可以减小宽度或切换到进度条。

<a href="../docs/images/codot-macos.png"><img src="../docs/images/codot-macos.png" width="330" alt="Codot 2.0.5 在 Mac 上显示三个服务的剩余额度"></a>

[面板操作](../docs/design.md) · [为什么 Claude 有时显示快照](../docs/implementation.md)

## 构建 2.0.5

在仓库根目录切换到 Mac 分支，完成打包后从 `macos/build/` 中解压 ZIP，运行 `Install Codot.command`。已安装旧版时请先退出。

```sh
git switch macos/codot-2
cd macos
bash scripts/build_app.sh
bash scripts/package.sh
```

[Mac 2.0.5 版本说明](../docs/macos-2.zh-CN.md)

## 编译主分支的 1.1.0

需要 macOS 13 或更高版本，以及带 Swift 6 的 Xcode Command Line Tools。在仓库根目录执行以下命令。主分支沿用 1.x 的程序名，构建产物为 `macos/build/CodexVisual.app`，与上方预览有差异。

```sh
cd macos
bash scripts/build_app.sh
bash scripts/test_quota_reader.sh
bash scripts/test_menubar.sh
```

[Swift 入口](Sources/CodexVisual/main.swift) · [构建脚本](scripts/build_app.sh) · [安装脚本](scripts/install.command) · [上游原始说明](README.upstream.md) · [许可范围](../NOTICE.md)
