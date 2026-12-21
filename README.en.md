<p align="center"><img src=".github/codex-usage-icon.png" width="76" alt="Codot"></p>
<h1 align="center">Codot</h1>
<p align="center"><strong>See how much quota you have left and when it resets, right in your menu bar or taskbar.</strong></p>
<p align="center">
  <a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a>
  &nbsp; · &nbsp; <a href="https://github.com/sunfhs/Codot/releases/tag/v2.0.3">Download 2.0</a>
</p>
<p align="center">
  <a href="https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.3-windows-x64.zip">Windows x64 · 2.0.3</a> &nbsp; · &nbsp; <a href="https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.6-macos-arm64.zip">Mac Apple Silicon · 2.0.6</a> &nbsp; · &nbsp; <a href="https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.6-macos-x64.zip">Mac Intel · 2.0.6</a>
</p>

<p align="center">
  <a href="docs/images/codot-macos.png"><img src="docs/images/codot-macos.png" width="34%" alt="macOS · Remaining"></a>
  <a href="docs/images/codot-windows.png"><img src="docs/images/codot-windows.png" width="63%" alt="Windows · Used"></a>
</p>
<p align="center"><strong>Codot 2.0</strong><br>macOS · Remaining &nbsp; · &nbsp; Windows · Used</p>

The two screenshots show the same five-hour GPT allowance from opposite ends. On the left, **79% remains**. On the right, **21% has been used**. Click either image for the full-size view.

**[Fork, build and modify Codot](CONTRIBUTING.md)** · [Windows](src/) · [macOS](macos/Sources/Codot/) · [SHA-256](https://github.com/sunfhs/Codot/releases/tag/v2.0.3)

[Documentation (中文)](docs/README.md) · [Windows (中文)](docs/windows.md) · [Mac (中文)](macos/INSTALLATION.md) · [Panel guide (中文)](docs/design.md) · [Implementation (中文)](docs/implementation.md) · [Changelog](CHANGELOG.md)

## Using the 2.0 panel

1. **Choose your services.** Sign in to Codex or Claude Code on this computer. Keep Antigravity running to see its limits. Enable the services you want under **Services**.
2. **Pin a favorite.** Click the quota in your menu bar or taskbar, then select the pin beside a service. Drag the handle to reorder the list. Renaming a service changes only its label.
3. **Choose a view.** Under **Appearance**, switch between remaining and used quota or adjust the width. Right-click on Windows or click the Mac menu bar item for settings. The interface supports English, Chinese and Japanese.

**Reading the times.** `5h` and `7d` are the five-hour and weekly limits. The time on the right is the next reset in your local time zone. The timestamp below a service tells you when Codot obtained that reading. A dash means the value is unavailable. An explicit `0%` is a measured value.

## How Codot reads usage

| Service | Data source | What the panel shows |
| --- | --- | --- |
| GPT | Your local Codex sign-in. macOS asks the local `codex app-server` for limits. Windows queries account usage. | The windows returned for your account. Check the source and time after switching accounts. |
| Claude | Claude Code online usage first, with a Claude Desktop snapshot when available. | Automatic online requests are at least five minutes apart. Snapshots keep their original timestamp. Codot never guesses a reset time. |
| Antigravity | A loopback connection to the running client after checking the language server signature, process and listening port. | Gemini and Claude/GPT have separate groups inside Antigravity. The second group is distinct from your standalone subscriptions. Pinning shows Gemini. |

Codot does not send model prompts to measure usage. Online checks contact the relevant provider and back off when rate-limited. Each computer uses its own sign-ins. Codot does not sync credentials between devices.

<details>
<summary><strong>Why hasn’t a reading changed?</strong></summary>

- **Claude shows a snapshot.** Check its timestamp. Open Usage in Claude Desktop to update the record. On Mac, Refresh Now can request Keychain access. If access was revoked, sign in again through Claude Code.
- **Antigravity shows dashes.** Check that the client is running and wait for the next poll. If only the time is missing, the client has not supplied a reset time.
- **A percentage looks backwards.** Check remaining versus used, the model group and the account. Compare readings taken at the same time.

</details>

## Download 2.0

Quit the previous version. Extract the entire ZIP. On Windows, run `install.cmd` for startup at login or open `Codot.exe` for portable use. On Mac, run `Install Codot.command`.

| Platform | Package | Installation |
| --- | --- | --- |
| Windows 10/11 x64 | [Download for Windows](https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.3-windows-x64.zip) | Extract and double-click `install.cmd` |
| Apple Silicon Mac, macOS 13+ | [Download for Apple Silicon Mac](https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.6-macos-arm64.zip) | Extract and double-click `Install Codot.command` |
| Intel Mac, macOS 13+ | [Download for Intel Mac](https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.6-macos-x64.zip) | Extract and double-click `Install Codot.command` |

Windows binaries are unsigned. Mac builds are ad-hoc signed and not notarized. Check the SHA-256 file for your ZIP before installation. [Release · SHA-256](https://github.com/sunfhs/Codot/releases/tag/v2.0.3)

## Implementation and builds

Each native app pairs the percentage for a quota window with its reset time, source and sample time. Switching between used and remaining changes the display without making another request.

- **Windows · Rust / Win32**　[Account reader](src/poller.rs) → [per-service scheduling](src/provider_poll.rs) → [taskbar and flyout](src/window.rs). [Windows guide (Chinese)](docs/windows-beta.zh-CN.md)
- **macOS · Swift / AppKit**　The [Mac implementation](macos/Sources/Codot/main.swift) calls `account/rateLimits/read`, identifies the quota windows and draws the menu bar item. [Build script](macos/scripts/build_app.sh)

<details>
<summary>Build 2.0 locally</summary>

**Windows** · Rust stable + Visual Studio C++ Build Tools

```powershell
cargo test --release --locked
cargo build --release --locked
.\scripts\package.ps1
```

**macOS** · Xcode Command Line Tools + Swift 6

```sh
cd macos
bash scripts/build_app.sh
bash scripts/test_quota_reader.sh
bash scripts/test_menubar.sh --names
bash scripts/package.sh
```

</details>

## Credits and licensing

An independent project maintained by [sunfhs](https://github.com/sunfhs), unaffiliated with OpenAI, Anthropic or Google. The [MIT license](LICENSE) covers the Windows component. The original authors retain their rights to the Mac code and artwork. See NOTICE for the scope of each license.

[upstream-ray/codex-usage-monitor](https://github.com/upstream-ray/codex-usage-monitor) · [orangeshushu/CodexVisual](https://github.com/orangeshushu/CodexVisual) · [NOTICE](NOTICE.md)
