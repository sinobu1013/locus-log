# LocusLog

旅行・映画・デート・イベント・ちょっとしたお出かけまで、幅広い「お出かけ・出来事の軌跡」を詳細に記録し、**理系が眺めて楽しいダッシュボード（グラフ・表・地図・数式解析）**で振り返るための個人用ライフログ／旅行データベースアプリケーションです。

> [!NOTE]
> **現在のステータス：`v0.0.0`（設計・開発規約 策定完了）**
> 基本・詳細設計書（`00`〜`05`）および開発・コーディング規約（`06`）の策定が完了しています。アプリケーション本体は Tauri v2 の初期骨格段階であり、次は **`v0.0.x`（リポジトリ衛生整備 ＆ 4大技術スパイク）** に着手予定です。
> 最新の進捗・タスク一覧は [ロードマップ・進捗管理](docs/specs/00_roadmap_and_progress.md) を参照してください。

---

## コンセプトと主な特徴

- **ランニングコスト完全 0 円・ローカル完結**
  - 常駐サーバーや有料 API に依存せず、ローカルデスクトップアプリ（Tauri v2 + SQLite）だけで完結する構成です。データ主権を手元に保ちます。
- **詳細さと手軽さ・継続性の両立**
  - **2段階入力（Inbox 方式）**：外出先や帰宅直後は最小情報で仮保存し、後から落ち着いて詳細を補完できます。
  - **ほぼ全項目任意 ＆ 非破壊モジュールトグル**：記録の規模に応じてタイムライン・費用・持ち物・お土産・天気・歩数・メディア等をイベント単位で ON/OFF（OFF にしてもデータは保持）。
  - **5段階の曖昧日時 ＆ 非減点型モチベーション**：過去の曖昧な記憶（年・季節・月・日・日時）に対応し、懲罰的ストリークではなく累積件数・月次ヒートマップ等の積み上げ表示を採用します。
- **理系が眺めて楽しいダッシュボード（4ビュー × 2層 UX）**
  - **4ビュー構成**：① 概要 KPI ／ ② 多層地図探索（6段階「経県値」235点満点・オフライン N03 ポリゴン対応） ／ ③ 統計・相関ラボ ／ ④ 期間サマリー（Wrapped）
  - **Simple × Lab 2層 UX**：軽快な日常閲覧と高密度な統計・相関分析を切り替え可能。
  - **統計的誠実性**：標本数・分散に応じた3段階統計ガードレール、Pearson $r$ / Spearman $\rho$・決定係数 $r^2$・$p$ 値・FDR $q$ 値の併記、KaTeX による5ブロック数式解説を備えます。
- **堅牢なセキュリティ・長期データ保全・移植性**
  - **保存時暗号化 ＆ 鍵管理**：SQLCipher 4（ON/OFF 安全切替）、2層エンベロープ鍵階層（Argon2id + XChaCha20-Poly1305 + HKDF）、Crockford Base32 リカバリーキー。
  - **多層バックアップ ＆ 安全リストア**：`.llbak` 暗号化バックアップ、3層世代管理、ステージング検証付きリストア、ゴミ箱による誤削除防止、`dev` / `release` の完全物理分離。
  - **ベンダーロックイン回避**：オープンな標準 JSON によるエクスポート／インポートと、カスタマイズ可能な HTML / PDF 出力（自宅周辺等のプライバシーマスク半径対応）。

---

## アーキテクチャと技術スタック

フロントエンド（表示・インタラクション専念）とバックエンド（DB・暗号化・メディア・統計計算集約）を厳格に分離した **MVVM アーキテクチャ** を採用します。

```mermaid
flowchart LR
    UI["React + TypeScript<br/>UI / 可視化（表示専念）"]
    CORE["Rust / Tauri v2<br/>DB・暗号化・メディア・統計解析集約"]
    DB[("ローカル SQLite / SQLCipher<br/>記録専用 DB")]
    MEDIA["DB外汎用メディア<br/>写真・PDF等（カスタムプロトコル配信）"]
    IO["暗号化バックアップ (.llbak)<br/>標準 JSON / HTML・PDF 出力"]

    UI <-->|型付き IPC| CORE
    CORE <--> DB
    CORE <--> MEDIA
    CORE <--> IO
```

| 領域 | 採用技術（括弧内は設計上の採用予定・検証対象） |
| :--- | :--- |
| **アプリ基盤** | Tauri v2（Windows 11 主対象） |
| **フロントエンド** | React 19, TypeScript, Vite 8 |
| **バックエンド** | Rust（Edition 2024） |
| **データベース / 検索** | （SQLite / SQLCipher 4, FTS5 `trigram` + `LIKE` ハイブリッド） |
| **可視化 / 地図 / 数式** | （Apache ECharts, MapLibre GL JS, KaTeX, deck.gl） |
| **品質管理 / 静的解析** | `rustfmt`, `clippy`, `tsc`（Biome を `v0.0.x` で導入予定） |
| **ドキュメント生成** | DocFX 2.81.0（`cargo doc`, TypeDoc を含めた3層体制） |

---

## ロードマップ

`v0.1.0` を **データ本採用ライン（MVP）** と定義し、以降は Forward-only マイグレーションによる実データの継続利用を保証します。各バージョンの詳細なスコープ・受け入れ基準は [00_roadmap_and_progress.md](docs/specs/00_roadmap_and_progress.md) を参照してください。

| バージョン | 位置づけ・主なマイルストーン | ステータス |
| :---: | :--- | :---: |
| **`v0.0.0`** | 基本・詳細設計書（`00`〜`05`）および開発・コーディング規約（`06`）策定 | **完了** |
| **`v0.0.x`** | リポジトリ衛生整備、4大技術スパイク（SQLCipher・型生成・可視化・PDF出力） | **次アクション** |
| **`v0.1.0`** | **MVP（データ本採用ライン）**：イベント/マスタ CRUD、全文検索、ゴミ箱、概要 KPI、標準 JSON I/O | 未着手 |
| **`v0.2.0`** | セキュリティ＆バックアップ：SQLCipher ON/OFF 切替、鍵管理・ロック、`.llbak` 3層運用 | 未着手 |
| **`v0.3.0`** | 理系ダッシュボード＆多層地図：経県値地図、統計・相関ラボ、KaTeX 解説、レイアウト編集 | 未着手 |
| **`v0.4.0`** | 出力＆自動補完：HTML/PDF カスタマイズ出力、Wrapped、Open-Meteo 補完、EXIF 非破壊補正 | 未着手 |
| **`v0.5.0`〜`v1.0.0`** | 高度拡張（deck.gl・シミュレーション等）および PC 単体配布パッケージ整備 | 未着手 |
| **将来別フェーズ** | Web アプリ簡易版（PWA + Google Drive 同期）、旅行計画（しおり）機能の疎結合連携 | ロードマップ外枠 |

---

## 設計ドキュメント

仕様書・規約は `docs/specs/` 配下で一元管理しています（ポータル：[docs/index.md](docs/index.md)）。

| No. | ドキュメント | 概要 |
| :-: | :--- | :--- |
| 00 | [ロードマップ・進捗管理](docs/specs/00_roadmap_and_progress.md) | 現在地サマリー、段階リリース計画＆受け入れ基準、共通実装規約、進捗チェックリスト、横断 TBD 台帳 |
| 01 | [要件定義書](docs/specs/01_requirements.md) | コンセプト、2アプリ構成、記録データ方針、主要機能・非機能要件、未確定事項（TBD） |
| 02 | [DB・データフォーマット設計書](docs/specs/02_db_and_data_format.md) | 全19テーブル DDL・ER 図、曖昧日時・経県値・論理削除・FTS5、JSON 拡張枠、標準 JSON スキーマ |
| 03 | [セキュリティ・バックアップ設計書](docs/specs/03_security_backup.md) | 脅威モデル、2層エンベロープ鍵階層、リカバリーキー、SQLCipher ON/OFF 切替、`.llbak` 運用・安全リストア |
| 04 | [解析・可視化・数式設計書](docs/specs/04_analytics_math.md) | 解析アーキテクチャ、Simple × Lab、統計ガードレール、採用 OSS ライブラリ、4階層数式モデル・ウィジェットカタログ |
| 05 | [UIアーキテクチャ・画面骨格設計書](docs/specs/screens/01_ui_architecture.md) | ナビゲーション骨格、認証・ロック時下書き退避遷移、入力体験骨格、テーマ・レイアウト編集、必須モーダル契約 |
| 06 | [開発・コーディング規約](docs/specs/06_coding_guidelines.md) | `rustfmt`/`clippy`/Biome、日本語 Doc コメント＆3層自動ドキュメント生成、MVVM・安全境界、命名・Git 運用 |

### ドキュメントのビルド・プレビュー（DocFX）

仕様書は **Markdown + Mermaid + DocFX（.NET 8 / DocFX 2.81.0）** でビルドできます。

```powershell
# HTML サイトおよび仕様書一式の 1冊 PDF（docs/_site/specs/LocusLog_Specs.pdf）を生成
.\docs\make_pdf.ps1

# ローカル Web サーバーでプレビュー（既定: http://localhost:8080）
.\docs\make_pdf.ps1 -Serve
```

---

## リポジトリ構成

```text
locus-log/
├── docs/              # 設計ドキュメント（DocFX 設定・specs/・ビルドスクリプト）
├── src/               # フロントエンド（React + TypeScript + Vite）
├── src-tauri/         # バックエンド（Rust + Tauri v2）
├── public/            # 静的アセット
└── package.json
```

> 実装時の詳細なモジュール分割方針は [00_roadmap_and_progress.md（第3.1節）](docs/specs/00_roadmap_and_progress.md) および [06_coding_guidelines.md](docs/specs/06_coding_guidelines.md) を参照してください。

---

## 開発環境のセットアップ

### 前提環境（Windows 11）

- **Node.js**（npm）
- **Rust toolchain**（`rustup` / `cargo`）
- **Visual Studio Build Tools**（C++ によるデスクトップ開発）および **WebView2**（Tauri v2 ビルド要件）
- **（ドキュメントビルド用）.NET 8 SDK** および **DocFX 2.81.0**
  ```powershell
  dotnet tool install -g docfx --version 2.81.0
  ```

### アプリの起動・ビルド

```powershell
# 依存パッケージのインストール
npm install

# デスクトップアプリの開発モード起動（Vite + Tauri）
npm run tauri dev

# フロントエンドのみの型チェック＆ビルド確認
npm run build

# リリースビルド
npm run tauri build
```

### 推奨 IDE セットアップ

- [VS Code](https://code.visualstudio.com/) + [Tauri](https://marketplace.visualstudio.com/items?itemName=tauri-apps.tauri-vscode) + [rust-analyzer](https://marketplace.visualstudio.com/items?itemName=rust-lang.rust-analyzer)

---

## 開発ルール・ライセンス

- **開発・コーディング規約**：静的チェック、コメント規約、安全境界（MVVM・パニック保護・機微情報非出力）、Conventional Commits 運用は [06_coding_guidelines.md](docs/specs/06_coding_guidelines.md) に定めます。
- **ライセンス**：未確定（配布・公開準備フェーズにて `TBD-08` として確定予定）。
