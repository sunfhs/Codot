# Codot · Windows

[使用指南](README.md) · [Windows 操作说明](windows-beta.zh-CN.md) · [2.0 面板](design.md) · [Mac](../macos/README.md)

## Windows 2.0.3

[下载 Windows x64 ZIP](https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.3-windows-x64.zip) · [SHA-256](https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.3-windows-x64.zip.sha256)

先退出旧版。在 PowerShell 运行 `Get-FileHash .\Codot-v2.0.3-windows-x64.zip -Algorithm SHA256`，与校验文件对照。完整解压，双击 `install.cmd` 安装，或直接运行 `Codot.exe` 使用便携版。安装版默认随登录启动。程序未签名。

单击任务栏展开，右键设置服务和显示方向。在「设置 → 应用 → 已安装的应用」选择 **Codot** 卸载。卸载器会核对文件归属，默认保留设置。便携版退出后只需移走本次解压的文件。

[二次开发与构建](../CONTRIBUTING.md)

## 旧版 v1.1.0 安装与启动

适用于 Windows 10/11 x64。这个安装包显示 Codex 的两行剩余额度。安装器和 Windows 设置里仍使用旧名称 `Codex Usage Compact`。

![v1.1.0 任务栏里的 Codex 额度](images/half-size-centered.png)

1. 在本机登录 Codex，退出正在运行的旧版。
2. 检查 `%LOCALAPPDATA%\Programs\CodexUsage`。如果这里已经安装了其他程序，请勿覆盖。旧安装器与上游程序可能使用同一路径。
3. 下载 [Windows x64 ZIP](https://github.com/sunfhs/Codot/releases/download/v1.1.0/codex-usage-compact-v1.1.0-windows-x64.zip) 和同名 [SHA-256 文件](https://github.com/sunfhs/Codot/releases/download/v1.1.0/codex-usage-compact-v1.1.0-windows-x64.zip.sha256)。在下载目录用 PowerShell 计算摘要，核对一致后再解压。

```powershell
Get-FileHash .\codex-usage-compact-v1.1.0-windows-x64.zip -Algorithm SHA256
```

4. 解压整个 ZIP，双击 `install.cmd`。安装器校验程序文件、创建快捷方式并设置登录后启动。程序未签名。

## 怎么读任务栏

- 上排是 5 小时额度，下排是周额度。百分比表示剩余量，右侧的时间或日期按系统时区显示。
- 默认每 60 秒刷新。缺少对应时间窗口时显示 `--`。带 `*` 的数据来自上次成功采样。
- 在 v1.1.0 中，悬停可查看更新时间，右键可调整语言、刷新频率和外观。拖动左侧细线可移动组件。2.0改为单击展开。

## 卸载前先确认归属

在系统「设置 → 应用 → 已安装的应用」中查找 `Codex Usage Compact`，核对安装目录和快捷方式指向的程序。旧卸载器默认保留 `%APPDATA%\CodexUsage` 中的设置。

> **旧卸载器的限制**　v1.0.0 和 v1.1.0 的 [卸载脚本](https://github.com/sunfhs/Codot/blob/v1.1.0/scripts/uninstall.ps1) 会删除整个安装目录，并移除名为 `ClaudeCodeUsageMonitor` 的登录启动项。若目录内有其他程序或该启动项属于独立应用，请勿运行此卸载器。不要用它清理 2.0。
