<p align="center"><img src=".github/codex-usage-icon.png" width="76" alt="Codot"></p>
<h1 align="center">Codot</h1>
<p align="center"><strong>メニューバーやタスクバーで、利用枠の残りとリセット時刻を確認できます。</strong></p>
<p align="center">
  <a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.ja.md">日本語</a>
  &nbsp; · &nbsp; <a href="https://github.com/sunfhs/Codot/releases/tag/v2.0.3">2.0 をダウンロード</a>
</p>
<p align="center">
  <a href="https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.3-windows-x64.zip">Windows x64 · 2.0.3</a> &nbsp; · &nbsp; <a href="https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.5-macos-arm64.zip">Mac Apple Silicon · 2.0.5</a> &nbsp; · &nbsp; <a href="https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.5-macos-x64.zip">Mac Intel · 2.0.5</a>
</p>

<p align="center">
  <a href="docs/images/codot-macos.png"><img src="docs/images/codot-macos.png" width="34%" alt="macOS · 残り"></a>
  <a href="docs/images/codot-windows.png"><img src="docs/images/codot-windows.png" width="63%" alt="Windows · 使用済み"></a>
</p>
<p align="center"><strong>Codot 2.0</strong><br>macOS · 残り &nbsp; · &nbsp; Windows · 使用済み</p>

GPT の 5 時間枠に注目してください。左の Mac では **残り 79%**、右の Windows では **使用済み 21%** と表示しています。画像をクリックすると拡大できます。

**[Fork・ビルド・カスタマイズ](CONTRIBUTING.md)** · [Windows](src/) · [macOS](macos/Sources/Codot/) · [SHA-256](https://github.com/sunfhs/Codot/releases/tag/v2.0.3)

[ガイド（中国語）](docs/README.md) · [Windows](docs/windows.md) · [Mac](macos/INSTALLATION.md) · [画面の見方](docs/design.md) · [仕組み](docs/implementation.md) · [変更履歴](CHANGELOG.md)

## 2.0 の使い方

1. **サービスを選ぶ。** この端末で Codex や Claude Code にログインし、Codot の「サービス」で表示したい項目を有効にします。Antigravity の利用枠を確認するには、アプリを起動したままにしてください。
2. **常に表示する項目を選ぶ。** メニューバーまたはタスクバーの利用枠をクリックし、サービス横のピンを押します。左のハンドルをドラッグすると並べ替えられます。表示名を変えてもアカウントは切り替わりません。
3. **表示を切り替える。** 外観の設定で残りと使用済みを切り替え、幅も調整できます。設定は Windows では右クリック、Mac ではメニューバーから開きます。日本語、中国語、英語に対応しています。

**時刻の見方**　`5h` は 5 時間枠、`7d` は週間枠です。各行の右端には次のリセット時刻を端末の現地時間で表示します。サービスごとに下段に表示される時刻はデータの取得時刻です。`—` は値を取得できなかったことを示し、`0%` とは区別しています。

## 利用状況の取得方法

| サービス | 取得元 | 表示内容 |
| --- | --- | --- |
| GPT | 端末でログイン中の Codex。Mac はローカルの `codex app-server`、Windows はアカウントの利用状況を参照します。 | アカウントから取得できた期間を表示します。アカウント切り替え後は取得元と時刻をご確認ください。 |
| Claude | Claude Code のオンライン情報を優先し、利用できる場合は Claude デスクトップ版の記録も使います。 | 自動照会は最短 5 分間隔です。記録には元の取得時刻を表示し、リセット時刻は推測しません。 |
| Antigravity | 言語サーバーの署名、プロセス、待受ポートを確認し、端末内のループバック接続で照会します。 | Gemini と Claude/GPT は Antigravity 内の別々の利用枠です。単独契約の利用枠とは別です。固定表示には Gemini を使います。 |

利用枠の確認のためにモデルへプロンプトを送信することはありません。オンライン照会では各サービスに接続し、レート制限中は再試行を待ちます。ログイン情報を端末間で同期することはありません。

<details>
<summary><strong>表示が更新されないとき</strong></summary>

- **Claude が過去の記録を表示している場合**　取得時刻を確認し、Claude デスクトップ版の使用状況を開きます。Mac では「今すぐ更新」からキーチェーンへのアクセスを許可できます。認証が取り消された場合は Claude Code に再ログインしてください。
- **Antigravity が横線の場合**　公式アプリを起動して次の更新を待ちます。時刻だけが空欄の場合は、アプリがリセット時刻を返していません。
- **割合が逆に見える場合**　残りと使用済みのどちらを表示しているか、モデルのグループとアカウントを確認し、同時刻の値を比べてください。

</details>

## 2.0 をダウンロード

旧版を終了し、ZIP をすべて展開してください。Windows では `install.cmd` でインストールするとログイン時に自動起動します。ポータブル版は `Codot.exe` を直接実行します。Mac では `Install Codot.command` を開きます。

| 対応環境 | ダウンロード | インストール |
| --- | --- | --- |
| Windows 10/11 x64 | [Windows 版をダウンロード](https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.3-windows-x64.zip) | 展開後 `install.cmd` をダブルクリック |
| Apple Silicon Mac、macOS 13以降 | [Mac · Apple Silicon 版](https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.5-macos-arm64.zip) | 展開後 `Install Codot.command` をダブルクリック |
| Intel Mac、macOS 13以降 | [Mac · Intel 版](https://github.com/sunfhs/Codot/releases/download/v2.0.3/Codot-v2.0.5-macos-x64.zip) | 展開後 `Install Codot.command` をダブルクリック |

Windows 版は未署名、Mac 版はアドホック署名で未公証です。インストール前に ZIP の SHA-256 を確認してください。 [Release · SHA-256](https://github.com/sunfhs/Codot/releases/tag/v2.0.3)

## 実装とビルド

各 OS のアプリが期間ごとの割合、リセット時刻、取得元、取得時刻をまとめて表示します。残りと使用済みの切り替えでは再照会しません。

- **Windows · Rust / Win32**　[利用状況の取得](src/poller.rs) → [サービス別の更新管理](src/provider_poll.rs) → [タスクバーとパネル](src/window.rs)。[Windows の使い方（中国語）](docs/windows-beta.zh-CN.md)
- **macOS · Swift / AppKit**　[Mac のコード](macos/Sources/Codot/main.swift) で `account/rateLimits/read` を呼び出し、期間ごとにデータを整理してメニューバーに描画します。[ビルドスクリプト](macos/scripts/build_app.sh)

<details>
<summary>2.0 をローカルでビルドする</summary>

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

## クレジットとライセンス

[sunfhs](https://github.com/sunfhs) が管理する個人プロジェクトです。OpenAI、Anthropic、Google との提携関係はありません。[MIT ライセンス](LICENSE) は Windows 部分に適用されます。Mac のソースと画像の権利は原作者に帰属します。詳しくは NOTICE をご覧ください。

[upstream-ray/codex-usage-monitor](https://github.com/upstream-ray/codex-usage-monitor) · [orangeshushu/CodexVisual](https://github.com/orangeshushu/CodexVisual) · [NOTICE](NOTICE.md)
