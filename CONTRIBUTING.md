# Fork & build Codot · 二次开发

The `main` branch contains both native clients. Fork [sunfhs/Codot](https://github.com/sunfhs/Codot/fork) to work on your own version, or clone the repository to build it locally. Both clients run independently. No Codot server or project API key is required.

两个平台的源码都在 `main`。想保留自己的修改，可以先 [Fork 仓库](https://github.com/sunfhs/Codot/fork)，再克隆自己的副本。只想本地编译，直接运行下面的命令即可。

```sh
git clone https://github.com/sunfhs/Codot.git
cd Codot
git switch -c my-codot
```

## Windows · Rust + Win32

Windows x64 · Rust stable (MSVC) · Visual Studio C++ Build Tools · PowerShell

```powershell
cargo test --locked
cargo build --release --locked
.\scripts\package.ps1
```

Run `target\release\Codot.exe` for a portable build. The ZIP and checksum are in `dist\`. Use the installer only if you want to install the app and start it at login.

## macOS · Swift + AppKit

macOS 13+ · Xcode Command Line Tools with Swift 6 · jq

```sh
cd macos
bash scripts/build_app.sh
bash scripts/test_quota_reader.sh
bash scripts/test_menubar.sh --names
bash scripts/package.sh
```

The build and ZIP are in `macos/build/`. Build on the target architecture. The default signature is ad hoc. A new local build may need fresh Keychain authorization. Never commit signing keys.

## Where to start · 从哪里改

| Change | Windows | macOS |
| --- | --- | --- |
| Panel layout · 面板 | [flyout.rs](src/window/flyout.rs) | [Panel.swift](macos/Sources/Codot/Panel.swift) |
| Menu bar or taskbar · 常驻显示 | [window.rs](src/window.rs) | [main.swift](macos/Sources/Codot/main.swift) |
| Usage and polling · 读取与刷新 | [poller.rs](src/poller.rs) · [provider_poll.rs](src/provider_poll.rs) | [Services.swift](macos/Sources/Codot/Services.swift) |
| Antigravity | [anti_local.rs](src/anti_local.rs) | [Antigravity.swift](macos/Sources/Codot/Antigravity.swift) |
| Install and package · 安装与打包 | [scripts](scripts/) | [macos/scripts](macos/scripts/) |

The original development snapshots are preserved on `windows/codot-2.0.3` and `macos/codot-2`. Use `main` for the integrated build and the release tag `v2.0.3` for the Windows 2.0.3 / macOS 2.0.5 source tree. Historical notes may describe older filenames, configurations and branches.

## Sharing changes · 分享改动

- Keep account logins local. Use synthetic usage samples for tests. Do not include access tokens, login files, personal paths or unredacted logs in a pull request.
- If you distribute a separate app, give it its own app identifier, settings paths, startup entries and update feed so that it cannot overwrite another installation.
- You are welcome to fork and modify sunfhs’s contributions. The [MIT license](LICENSE) applies to the Windows component. The original Mac snapshot included no license granting blanket redistribution rights. Review [NOTICE](NOTICE.md) and obtain any permissions required for upstream code, icons and trademarks before redistributing a derivative.

可以 Fork 并修改 sunfhs 自己贡献的代码。Windows 组件沿用 MIT 许可。Mac 上游源码、图标和第三方商标的权利归各自权利人，发布衍生版本前请核对[许可范围](NOTICE.md)。提交改动时请注明平台、复现步骤和验证结果，移除账号信息。
