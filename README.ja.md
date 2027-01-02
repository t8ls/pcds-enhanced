# The Planet Crafter · 専用サーバー – PCDS Enhanced

[![PCDS Enhanced 0.9.2.6 Beta 6](packaging/windows/launcher-beta6.png)](https://github.com/t8ls/pcds-enhanced/releases/latest)

**[PCDS Enhanced 0.9.2.6 Beta 6](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.2-beta.6)** · [プロジェクトサイト](https://t8ls.github.io/pcds-enhanced/ja/) · [最新版](https://github.com/t8ls/pcds-enhanced/releases/latest) · [問題を報告](https://github.com/t8ls/pcds-enhanced/issues/new)

[English](README.md) · [Deutsch](README.de.md) · [Français](README.fr.md) · [Español](README.es.md) · [Português (Brasil)](README.pt-BR.md) · [Polski](README.pl.md) · [Русский](README.ru.md) · [Italiano](README.it.md) · [Türkçe](README.tr.md) · **日本語** · [한국어](README.ko.md) · [简体中文](README.zh-CN.md) · [繁體中文](README.zh-TW.md)

[Windows x64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-windows-x64.zip) · [Linux x86_64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-linux-x86_64.zip) · [チェックサム](https://github.com/t8ls/pcds-enhanced/releases/latest/download/SHA256SUMS)

**0.9.2.6 Beta 6** · HTTP と TLS のライブラリを更新しました。ゲームの仕組みとセーブ形式に変更はありません。

ドローンステーションから誰でも全惑星のドローンを呼び戻せます。`!pcds drones` でレベル別の機数を確認できます。未割り当ての仕事は優先度の高い要求に振り替えられます。テレポーターの新しい順序はリストを開き直すと表示されます。

[Docker Compose](docs/COMPOSE.md) · Windows Launcher → サーバー設定 → 自動クラフターの範囲（倍率） (1–10). 初期値は1倍です。2倍にすると自動クラフターと孵化器T2は40 m、発射台T2は30 mまで届きます。ゲーム内の円の大きさは変わりません。

Windows または Linux で The Planet Crafter のワールドを共有できます。サーバーを起動しておけば、あなたがオフラインでもフレンドは Steam から参加できます。

**The Planet Crafter 2.210 · Steam ビルド 27444506 · PCDS 0.9.2-beta.6**

**Magnetaris**

Windows 版と Linux 版で、Magnetaris の再起動した設備がアルミニウムと氷を65秒、食料を80秒で生産します。磁気ツールの照射中に物体が動くようになりました。落雷ダメージとプラズマの回収も修正しました。 [設備ガイド](docs/MAGNETARIS.md)

## 13 言語 · The Planet Crafter 2.210

ランチャーはゲームのインターフェースと同じ 13 言語に対応しています。初期設定は英語です。サーバーの稼働中でも画面上部から言語を切り替えられます。開いているタブや未保存の変更はそのまま残ります。

`Languages` フォルダーに UTF-8 の JSON ファイルを追加し、言語リストを開き直します。未翻訳の項目は英語で表示されます。サーバーログや Windows のダイアログの言語は変わりません。 [ガイド (EN)](packaging/windows/MUI-WORLDS.md)

### ワールド → ワールドの詳細管理

サーバーを停止すると、チェックポイントの作成、バックアップの復元、チェックポイントから別のワールドを作成する操作ができます。

> セーブデータの移行は実験的な機能です。別途バックアップを取り、テスト用のコピーだけを使ってください。Prime で 2 人分のデータをゲームに移してサーバーに戻したテストでは、両者の所持品は残りましたが、ゲームがホスト ID を 0 にリセットし、サーバーがもう一方のプレイヤーをホストにしました。

## 協力プレイの改善点

Prime、Skeo、Toxicity での藻の成長、動物の表示、配置したローバーが乗り込むまで宙に浮く問題を修正しました。機械への転送時にフィルターが適用され、モジュールの接続時に撤去されたドアや窓の素材が戻ります。進行条件は惑星ごとに判定されます。

## セットアップ

対応するバージョンの Steam 版を各自で用意してください。ゲームファイルと Valve のライブラリは同梱されていません。更新前にゲームを保存し、サーバーを停止してデータフォルダーをバックアップしてください。

### [Windows x64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-windows-x64.zip)

1. .NET Framework 4.8 と Visual C++ x64 ランタイムをインストールし、書き込み可能な新しいフォルダーに ZIP を展開して `PCDS-Launcher.exe` を開きます。
2. Steam のゲームフォルダーと、それとは別のデータフォルダーを選びます。フォルダーの設定を読み込んで適用し、テスト用ワールドを起動します。招待コードは参加者にだけ伝え、ランチャーは開いたままにしてください。

**サーバー設定 → フォルダーの設定を読み込む → 適用 → 概要 → 起動**

ランチャーの案内に従って Steamworks ローダーを指定してください。管理はローカル接続に限られます。Windows 版は外部の WASM プラグインと稼働中の更新に対応していません。

[ガイド (DE)](packaging/windows/START-HERE.de.txt) · [Windows (EN)](packaging/windows/README.md)

<details>
<summary>Windows · サーバー設定 / 概要</summary>

![サーバー設定](https://t8ls.github.io/pcds-enhanced/launcher-ja-1.png)

![概要](https://t8ls.github.io/pcds-enhanced/launcher-ja-0.png)

</details>

### [Linux x86_64 ZIP](https://github.com/t8ls/pcds-enhanced/releases/latest/download/pcds-enhanced-linux-x86_64.zip)

glibc 2.35 以降が必要です。新しいディレクトリに ZIP を展開し、一般ユーザーで `bash pcds-setup.sh` を実行します。必要に応じてシステムサービスとして設定できます。

[ガイド (EN)](INSTALL.md) · [ガイド (DE)](INSTALL.de.md)

## よくある質問

**参加者に MOD は必要ですか？**

同じバージョンの通常の Steam 版で参加できます。Windows では Steam の招待を使います。IP アドレスによる直接接続には対応していません。

**既存のセーブデータを使えますか？**

JSON のコピーを別のデータフォルダーにインポートします。ゲームのセーブフォルダーをサーバーと共有しないでください。

**全員が退出したら一時停止できますか？**

プレイヤー不在時に一時停止 · この設定を有効にするとワールド内の時間が止まります。サーバーには引き続き接続できます。

## [問題を報告](https://github.com/t8ls/pcds-enhanced/issues/new)

OS、バージョン、惑星、再現手順を記載してください。招待コードや個人情報を含むパスは伏せてください。

[GitHub #9](https://github.com/t8ls/pcds-enhanced/issues/9) · [The Planet Crafter 2.208 · Steam 27285103 · Linux Preview 2](https://github.com/t8ls/pcds-enhanced/releases/tag/v0.9.0-preview.2)

## ライセンス

perara と PCDS の貢献者による成果を基にした非公式のコミュニティプロジェクトです。Miju Games および Valve とは関係ありません。

[PCDS](https://github.com/perara/planet-crafter-dedicated-server) · [ライセンス](LICENSE) · [第三者ライセンスに関する表記](THIRD_PARTY_LICENSES) · [PCDS (EN)](README.upstream.md) · [VM (EN)](docs/platforms-and-development.md) · [Beta (EN)](packaging/beta/RELEASE-CHECKLIST.md)
