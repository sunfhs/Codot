# Codot 2.0 · Windows 2.0.3 & macOS 2.0.6

[English](https://github.com/sunfhs/Codot/blob/main/README.md) · [简体中文](https://github.com/sunfhs/Codot/blob/main/README.zh-CN.md) · [日本語](https://github.com/sunfhs/Codot/blob/main/README.ja.md) · [Fork & build](https://github.com/sunfhs/Codot/blob/main/CONTRIBUTING.md)

| Download · 下载 · ダウンロード | Install · 安装 · インストール |
| --- | --- |
| [Windows 10/11 x64 · 2.0.3](https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.3-windows-x64.zip) | `install.cmd` · Portable / 便携版 / ポータブル版 `Codot.exe` |
| [Mac · Apple Silicon · 2.0.6](https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.6-macos-arm64.zip) | macOS 13+ · `Install Codot.command` |
| [Mac · Intel · 2.0.6](https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.6-macos-x64.zip) | macOS 13+ · `Install Codot.command` |

[macOS 2.0.6 source](https://github.com/sunfhs/Codot/tree/macos-v2.0.6) · [Windows 2.0.3 source](https://github.com/sunfhs/Codot/tree/v2.0.3)

## 中文

Mac 版在钥匙串不可读或授权过期时会尝试 Claude Code 的 `/usage`。

单击任务栏或菜单栏查看 GPT、Claude 和 Antigravity 的额度。可以固定、排序、改名和切换剩余或已用。面板同时显示采样来源、时间和可用的重置时间。Antigravity 的 Gemini 和 Claude/GPT 分组各自显示。

退出旧版，核对 ZIP 对应的 SHA-256 后完整解压。Windows 程序未签名，Mac 使用临时签名，未经 Apple 公证。Intel 版在 Apple 芯片 Mac 上交叉编译，未在 Intel 真机运行。Claude 快照可能滞后，Antigravity 需要本机客户端运行。源码与构建说明均已公开。

## English

On Mac, Codot tries Claude Code’s `/usage` when Keychain access fails or authorization expires.

Click to view GPT, Claude and Antigravity usage. Pin, reorder or rename services, switch between used and remaining, and check the source and time of each reading. Antigravity groups appear separately.

Quit earlier versions, verify the ZIP with its SHA-256 file and extract all files. Windows binaries are unsigned. Mac builds are ad-hoc signed and not notarized. Intel was cross-compiled and has not been run on Intel hardware. Claude Desktop snapshots can lag. Antigravity requires its local client to be running.

## 日本語

Mac 版はキーチェーンにアクセスできない場合や認証期限が切れた場合、Claude Code の `/usage` を試します。

タスクバーやメニューバーで GPT、Claude、Antigravity の利用枠を確認できます。固定、並べ替え、名前変更、残りと使用済みの切り替えに対応し、取得元と時刻も表示します。

旧版を終了し、SHA-256 を確認して ZIP を展開してください。Windows 版は未署名、Mac 版はアドホック署名で未公証です。Intel 版はクロスコンパイル済みで実機未検証です。Claude の記録には遅れが生じる場合があります。Antigravity は起動したままにしてください。
