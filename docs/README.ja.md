<div align="center">

# Huzfapi

**AI ルーティングゲートウェイ + Agent クライアント設定管理で、モデル API とローカル設定を統合**

[English](./README.en.md) | [简体中文](./README.zh-CN.md) | [繁體中文](./README.zh-Hant.md) | **日本語** | [한국어](./README.ko.md) | [Português (BR)](./README.pt-BR.md)

[![license](https://img.shields.io/badge/license-AGPL--3.0-green)](../LICENSE)
[![release](https://img.shields.io/github/v/release/Mr-huzhifei/Huzfapi?include_prereleases)](https://github.com/Mr-huzhifei/Huzfapi/releases/latest)
[![Docker](https://img.shields.io/badge/Docker-Compose-2496ED)](./install.ja.md#docker)
[![デプロイテスト](https://github.com/Mr-huzhifei/Huzfapi/actions/workflows/deploy-smoke.yml/badge.svg?branch=main)](https://github.com/Mr-huzhifei/Huzfapi/actions/workflows/deploy-smoke.yml?query=branch%3Amain)
[![stars](https://img.shields.io/github/stars/Mr-huzhifei/Huzfapi?style=flat&color=yellow)](https://github.com/Mr-huzhifei/Huzfapi/stargazers)
[![platform](https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux%20%7C%20Docker-blue)](https://github.com/Mr-huzhifei/Huzfapi/releases/latest)

[🚀 クイックスタート](#-クイックスタート) • [📦 インストールとデプロイ](./install.ja.md) • [✨ 主な機能](#-主な機能) • [💬 コミュニティとサポート](#-コミュニティとサポート) • [📸 操作ガイド＆画面プレビュー](#-操作ガイド画面プレビュー) • [🔧 開発とビルド](#-開発とビルド) • [📜 使用に関する告知](#-使用に関する告知)

</div>

---

Huzfapi は **AI ルーティングゲートウェイと Agent クライアント設定管理**のプロジェクトです。カスタム AI プロバイダーを統一 API に接続し、アカウントのルーティング、モデルマッピング、ゲートウェイキー、リクエストレポートを集中管理します。ローカル Agent クライアントの接続プロファイルのインポート、切り替え、書き込みプレビューにも対応します。

## 🚀 クイックスタート

**Linux のワンコマンド導入**

AMD64 または ARM64 のサーバーで、root 権限の Bash から**いずれか 1 つ**を実行します。すべての方法で `curl` が必要です。宝塔と Docker では Git と Docker Compose も必要です。

| 導入方法 | インストールコマンド |
| --- | --- |
| **宝塔パネル** | `bash <(curl -fLs https://raw.githubusercontent.com/Mr-huzhifei/Huzfapi/main/install.sh)` |
| **Linux（systemd）** | `bash <(curl -fLs https://raw.githubusercontent.com/Mr-huzhifei/Huzfapi/main/install-linux.sh)` |
| **Docker に直接接続** | `bash <(curl -fLs https://raw.githubusercontent.com/Mr-huzhifei/Huzfapi/main/install-docker.sh)` |
| **Docker + Caddy（HTTPS）** | `bash <(curl -fLs https://raw.githubusercontent.com/Mr-huzhifei/Huzfapi/main/install-proxy.sh) --domain api.example.com` |

Caddy を使う場合は、`api.example.com` をサーバーに向けたドメインに置き換え、ポート 80 と 443 を空けてください。宝塔の Nginx を使用中の場合は 1 行目を選びます。

初回に表示される管理者パスワードを保存し、ログイン後すぐに変更してください。直接接続する場合は `http://サーバーIP:3065/`、Caddy の場合は `https://自分のドメイン/` を開きます。

| その他の環境 | ダウンロードとアクセス |
| --- | --- |
| **デスクトップ** | [Windows、macOS、Linux 版をダウンロード](https://github.com/Mr-huzhifei/Huzfapi/releases/latest) |
| **Windows Server** | [`huzfapi-server-windows-amd64.zip`](https://github.com/Mr-huzhifei/Huzfapi/releases/latest/download/huzfapi-server-windows-amd64.zip) |
| **モバイル** | 管理画面の URL の末尾に `/m` を付けて、スマートフォンのブラウザーで開きます。 |

**[インストール、更新、トラブルシューティングのガイド](./install.ja.md) →**

## ✨ 主な機能

- 🔌 **統一モデル API** — OpenAI Chat / Responses / Images、Anthropic Messages と統一モデル一覧。Raccoon、Loomy、ModelScope、WorkBuddy、豆包工作 が画像生成を提供し、Raccoon、Loomy、ModelScope、WorkBuddy は参照画像の編集にも対応。生成と編集は AI アシスタントのツールからも利用可能
- 🧭 **AI ルーティング** — モデルマッピング、アカウント優先度、負荷分散、セッション固定、フェイルオーバー
- 🤖 **Agent クライアント設定管理** — 複数の接続設定、既存設定のインポート、書き込みプレビュー、サービス切り替え
- 🧩 **プラグイン拡張** — 追加プロバイダー、定期タスク、利用量収集は独立したプラグインとして必要に応じてインストール・更新でき、地域と利用枠を分離します。ローカル認証情報の読み取りや自動化タスクなどの機密操作には明示的な許可が必要です
- 🧰 **Web ツール模擬機能** — ゲートウェイ内蔵の共通アダプター層により、対応する Web モデルで標準プロトコル互換のツール呼び出しと結果返却を提供します。既定で有効で、必要に応じてオフにできます
- 🛡️ **外向きプロキシ** — アカウントと更新タスクの出口をプロキシプールから選択
- 🔑 **ゲートウェイのセキュリティ** — 権限別キー、パネルログインの人間確認、キー未設定時のモデルリクエスト拒否
- 📊 **リクエストレポート** — リクエスト数、成功率、トークン使用量、キャッシュヒット率、365 日ヒートマップ
- ⏰ **バックグラウンド管理** — モデル一覧、認証情報、ソフトウェア更新を管理。毎日のチェックインは各プロバイダー自身の受付開始時刻に実行（Qoder 10:01、ZCode 19:01、その他はスケジュール時刻に従う）し、未チェックインのアカウントだけを対象にした追いかけ実行も行います。追加プロバイダーの固有タスクはプラグインが提供
- 🖥️ **3 つの実行形態** — Windows / macOS / Linux デスクトップ、Windows / Linux ヘッドレスサーバー、Docker（amd64 / arm64）。Node ランタイム不要、6 言語 UI

## ❤️ スポンサー

本プロジェクトを支援するスポンサーの北辰 API、IPWO、ProxyLane に感謝します。

<table>
<tr>
<td width="180" align="center"><a href="https://beichenapi.com/register?aff=QWJJYF7PT8SY"><img src="../desktop-tauri/ui/assets/providers/beichen.png" alt="Beichen API" width="64" /><br /><strong>北辰 API</strong></a></td>
<td><strong>1 つの API で複数の主要モデルを利用。</strong><br />北辰は OpenAI 互換の AI API 中継サービスを提供し、ストリーミング応答と長時間推論モデルの接続に対応しています。Huzfapi の「アカウント追加 → API テンプレート」の先頭カードを選ぶと接続先が入力されるので、自分の API Key を設定してください。<br /><br /><a href="https://beichenapi.com/register?aff=QWJJYF7PT8SY"><strong>登録 / API Key を取得 ↗</strong></a></td>
</tr>
<tr>
<td width="180" align="center"><a href="https://www.ipwo.net/?code=LQW28BAYK"><img src="../desktop-tauri/ui/assets/sponsors/ipwo.png" alt="IPWO" width="140" /><br /><strong>IPWO 住宅用 IP</strong></a></td>
<td><strong>動的・静的・無制限の住宅用プロキシを用途に合わせて選択。</strong><br />IPWO は複数地域の住宅用 IP を提供し、国・都市単位の指定と HTTP(S) / SOCKS5 に対応しています。取得したプロキシアドレスを Huzfapi の「ネットワークプロキシ」に追加すると、アカウントやサービスの通信経路に利用できます。<br /><br /><a href="https://www.ipwo.net/?code=LQW28BAYK"><strong>プランを見る / 住宅用 IP を取得 ↗</strong></a></td>
</tr>
<tr>
<td width="180" align="center"><a href="https://proxylane.dev/zh-cn/isp-proxies"><picture><source media="(prefers-color-scheme: dark)" srcset="../assets/proxylane-logo-for-dark-bg.png" /><img src="../assets/proxylane-logo-for-light-bg.png" alt="ProxyLane" width="140" /></picture><br /><strong>ProxyLane 静的住宅用 IP</strong></a></td>
<td><strong>AI アカウント専用のネイティブ静的住宅用 ISP プロキシ。</strong><br />実在の家庭向けブロードバンド事業者の IP を採用し、Scamalytics の不正スコアが低く、1 IP ごとに専有・通信量無制限で $3.90 から利用できます。Huzfapi の「ネットワークプロキシ」ページでアカウントごとに出口を 1 つ割り当ててください。<br /><br /><a href="https://proxylane.dev/zh-cn/isp-proxies"><strong>プランを見る / 静的住宅用 IP を取得 ↗</strong></a></td>
</tr>
</table>

## 💬 コミュニティとサポート

- **💖 支援**: Huzfapi がお役に立ったら、[作者にコーヒーをおごる](./SPONSOR.md)のも歓迎です。支援は任意で、機能の解放などはありません。
- **🤝 スポンサー / ビジネス**: スポンサーになりたい、またはここに製品を掲載したい場合は [539899265@qq.com](mailto:539899265@qq.com) までメールでご連絡ください。

## 📸 操作ガイド＆画面プレビュー

> 下の 6 ステップの注釈付きガイドに沿って、プラグイン導入からローカル AI クライアント接続まで完了できます。スクリーンショットは GitHub のライト / ダークテーマに自動追従します。完全なガイドはアプリ内「ドキュメント」 でも閲覧できます。

### 1. プラグインをインストール

左メニューの **Plugins** を開き、カテゴリ別に閲覧・検索して **Install** をクリックします：

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../desktop-tauri/ui/assets/docs/en/plugins-catalog-dark.webp" />
  <img src="../desktop-tauri/ui/assets/docs/en/plugins-catalog-light.webp" alt="プラグイン一覧：カテゴリ切替・検索・ワンクリックインストール" />
</picture>

### 2. アカウントを追加・管理

**Add account** からプラグイン提供サービスへログインするか、内蔵 API テンプレート / カスタムプロバイダーを追加します：

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../desktop-tauri/ui/assets/docs/en/accounts-add-dark.webp" />
  <img src="../desktop-tauri/ui/assets/docs/en/accounts-add-light.webp" alt="アカウント追加：プラグイン・API テンプレート・カスタムプロバイダー切替" />
</picture>

マルチアカウントプールで個別プロキシの紐付け、有効/無効切替、レート制限クールダウンや残高をまとめて管理します：

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../desktop-tauri/ui/assets/docs/en/accounts-list-dark.webp" />
  <img src="../desktop-tauri/ui/assets/docs/en/accounts-list-light.webp" alt="アカウント管理：プロキシ設定・クールダウン・有効期限・残高確認" />
</picture>

### 3. モデルを取得・設定

プロバイダーごとに絞り込み、最新モデル一覧の同期、公開オン/オフ、エイリアスマッピングを設定します：

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../desktop-tauri/ui/assets/docs/en/models-list-dark.webp" />
  <img src="../desktop-tauri/ui/assets/docs/en/models-list-light.webp" alt="モデル管理：プロバイダー絞り込み・モデル取得・公開切替・エイリアス設定" />
</picture>

### 4. ルーティングとモデルグループ

仮想モデルグループを作成し、ドラッグでプロバイダー優先順位やスティッキーセッションを設定、**Request Replay** で 429 フェイルオーバー履歴を確認できます：

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../desktop-tauri/ui/assets/docs/en/routing-config-dark.webp" />
  <img src="../desktop-tauri/ui/assets/docs/en/routing-config-light.webp" alt="ルーティング設定：仮想モデルグループ・優先順位ドラッグ・スティッキーセッション" />
</picture>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../desktop-tauri/ui/assets/docs/en/routing-replay-dark.webp" />
  <img src="../desktop-tauri/ui/assets/docs/en/routing-replay-light.webp" alt="リクエストリプレイ：一致ルール・429 切替履歴・最終担当アカウントの確認" />
</picture>

### 5. ゲートウェイ API キーを作成

クライアントや用途ごとにキーを発行し、許可プロバイダー/モデル・同時実行数・トークン / 回数上限を設定します：

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../desktop-tauri/ui/assets/docs/en/keys-create-dark.webp" />
  <img src="../desktop-tauri/ui/assets/docs/en/keys-create-light.webp" alt="ゲートウェイ API キー設定：利用範囲・同時実行数・使用量上限" />
</picture>

### 6. Agent クライアントをワンクリック接続

検出されたローカルクライアント（Claude Code、Codex、OpenCode、VS Code Copilot など）を選択し、キーとモデルを選んで差分プレビュー後に適用します：

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../desktop-tauri/ui/assets/docs/en/clients-agent-dark.webp" />
  <img src="../desktop-tauri/ui/assets/docs/en/clients-agent-light.webp" alt="Agent 設定：自動検出されたローカルクライアントへのキー紐付けと差分適用" />
</picture>

### レポート

概要: リクエスト数 / 成功率 / トークン量 / トップモデルとアカウント・プロバイダー別ランキング、用量ドーナツと 365 日のアクティビティヒートマップ:

![レポート概要: 統計カード、トップアカウント / プロバイダー、モデル別・プロバイダー別ドーナツ](../assets/screenshots/report-overview.png)

トレンド: 24 時間の**キャッシュヒット率**（折れ線）と**トークン消費**（面）を二軸で重ね、下部に日別トークン棒グラフ:

![レポートトレンド: キャッシュヒット率とトークン消費の二軸トレンド、日別トークン棒グラフ](../assets/screenshots/report-trends.png)

## 🔧 開発とビルド

### 動作環境

- Rust >= 1.77 と Tauri 2 ツールチェーン（デスクトップアプリ本体のコンパイル用。Windows では WebView2 ランタイムも必要）
- Node.js >= 18.17（`npm run tauri:*` とフロントエンドのビルドスクリプトの実行のみ。デスクトップアプリは実行時に Node へ依存しません）
- 対象プラットフォーム: Windows / macOS / Linux のデスクトップ（各プラットフォームの bundle: Windows NSIS、macOS app+dmg、Linux deb+AppImage）と Docker のサーバー

### よく使うスクリプト

```bash
npm run tauri:install      # デスクトップの依存関係をインストール（npm --prefix desktop-tauri install と同等）
npm run tauri:dev          # 開発モードでデスクトップアプリを起動（ホットリロード付き）
npm run tauri:build        # デスクトップのインストーラーをビルド

npm run build:icon         # アイコンのソース画像を生成（アイコン設計を変えた後に実行し、続けて tauri icon を実行）
```

パッケージ成果物は `target/release/bundle/nsis/Huzfapi_<バージョン>_x64-setup.exe`（`src-tauri/.cargo/config.toml` が cargo の `target-dir` をプロジェクトルートの `target/` に指定しています）。

macOS の `.dmg` は **macOS 上でしかビルドできません**（`npm --prefix desktop-tauri run build -- --target universal-apple-darwin`）。Windows からのクロスコンパイルは不可のため、公式成果物は CI の `build` ワークフロー（`macos-latest` で 2 ターゲットを統合）が生成します。Linux デスクトップのパッケージは同じワークフローの `linux-desktop` job が生成し（deb + AppImage）、Docker イメージとコンテナ内更新に使うサーバーパッケージは `linux-server` job が生成します。後者は Dockerfile のコンパイル経路を再利用するため、パッケージ内の実行ファイルはイメージと同一ツールチェーンの成果物になります。

## 📜 使用に関する告知

### 認証情報とデータの安全性

認証情報はローカルデータベースで暗号化されますが、エクスポート、バックアップ、鍵ファイルには機密データが含まれる可能性があります。公開リポジトリやクラウドにアップロードしたり、他者と共有したりしないでください。

### 無保証

本プロジェクトは「現状のまま」提供され、可用性、安定性、安全性、特定目的への適合性を保証しません。商標とサービスの権利は各所有者に帰属します。完全な条件は [LICENSE](../LICENSE) を参照してください。

## 📄 ライセンス

プラグインと同じ [GNU Affero General Public License v3.0（AGPL-3.0）](../LICENSE) を採用しています。商用利用を含む使用・改変・配布が可能です。著作権とライセンス表示を保持し、該当するソース提供義務を履行してください。改変版をネットワーク経由で提供する場合、その利用者に当該版の対応するソースを提供する必要があります。

## ⭐ Star History

<a href="https://star-history.com/#Mr-huzhifei/Huzfapi&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=Mr-huzhifei/Huzfapi&type=Date&theme=dark" />
    <source media="(prefers-color-scheme: light)" srcset="https://api.star-history.com/svg?repos=Mr-huzhifei/Huzfapi&type=Date" />
    <img alt="Star History Chart" src="https://api.star-history.com/svg?repos=Mr-huzhifei/Huzfapi&type=Date" />
  </picture>
</a>

<div align="center">

**[最新版をダウンロード](https://github.com/Mr-huzhifei/Huzfapi/releases/latest)** • **[問題を報告](https://github.com/Mr-huzhifei/Huzfapi/issues)**

このプロジェクトが役に立ったら、⭐️ Star をもらえるとうれしいです！

</div>
