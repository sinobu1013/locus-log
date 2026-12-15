# LocusLog ロードマップ・進捗管理

| 項目 | 内容 |
| :--- | :--- |
| **文書番号** | `00_roadmap_and_progress` |
| **版数** | `v0.1.8` |
| **対象システム** | **LocusLog**（リポジトリ名：`locus-log`） |
| **上位・関連仕様** | [01_requirements.md](01_requirements.md)（`v0.2.1`）、[02_db_and_data_format.md](02_db_and_data_format.md)（`v0.2.1`）、[03_security_backup.md](03_security_backup.md)（`v0.2.1`）、[04_analytics_math.md](04_analytics_math.md)（`v0.2.1`）、[screens/01_ui_architecture.md](screens/01_ui_architecture.md)（`v0.1.1`）、[06_coding_guidelines.md](06_coding_guidelines.md)（`v0.1.2`） |
| **対応TBD** | `TBD-07`（各リリースバージョンごとの機能スコープと受け入れ基準） |
| **ステータス** | 確定事項（Fixed）と未確定事項（TBD）を分離して策定（運用中の進捗管理台帳） |

### 改訂履歴

| 版数 | 概要 |
| :---: | :--- |
| `v0.1` | 初版作成（現在地サマリー、`v0.0.x`〜`v1.0.0`＋将来別フェーズの段階ロードマップ＆受け入れ基準〔`TBD-07` 確定〕、コーディング前共通実装規約＆検証戦略、フェーズ別タスク進捗チェックリスト、全5設計書横断 TBD 台帳全41件の一元化） |
| `v0.1.1` | 仕様書 Tier S 改訂（`01` v0.2.1 / `02` v0.2 / `03` v0.2 / `04` v0.2 / `screens/01` v0.1.1）の完了を反映（関連仕様の版数最新化、第1章現在地サマリーおよび第4章 Phase 1 チェックリスト完了更新、次アクションを「リポジトリ衛生整備 ＆ `v0.0.x` 4大技術スパイク」へ明確化） |
| `v0.1.2` | 開発・コーディング規約 [06_coding_guidelines.md](06_coding_guidelines.md)（`v0.1`）の新規策定および `toc.yml` 追加を反映（関連仕様追記、第1章現在地サマリー更新、第2章 `v0.0.x` 衛生整備スコープ最新化、第3章 `3.5` 3層自動ドキュメント生成方針追記、第4章 Phase 0 / Phase 1 進捗チェックリスト更新） |
| `v0.1.3` | Phase 1 リポジトリ衛生整備①〜⑤の完了および AI 参照ハブ `AGENTS.md` の新規作成を反映（初期バージョン `0.0.1` 化、`[profile.release]` の `panic = "unwind"` 化、`.gitignore` 補強・`.gitattributes`・`.editorconfig` 整備、厳格 CSP / `devCsp`・Capabilities 最小権限化、Biome 2.6・TypeDoc 0.28 導入および 3層自動ドキュメント生成コマンド整備。第1.3節・第4章 Phase 1・第5章参照版数を更新） |
| `v0.1.4` | Phase 1 技術スパイク #1（Windows 11 + VS2022 MSVC での SQLCipher 4 静的リンクビルド検証・`SEC-TBD-01` 確定）の完了および [03_security_backup.md](03_security_backup.md)（`v0.2.1`）改訂を反映（`rusqlite 0.44` `bundled-sqlcipher-vendored-openssl` + `serialize` 採用確定、外部 DLL 依存ゼロ実証、`.llbak` ディスクレス平文化方式を `ATTACH ':memory:' KEY ''` + `sqlcipher_export()` + `serialize()` へ確定。第1.3節・第2.1節・第4章 Phase 1・第5章 TBD 台帳を更新し、次アクションを技術スパイク #2 へ更新） |
| `v0.1.5` | Phase 1 技術スパイク #2（`tauri-specta` 型自動生成＋カスタムプロトコル `locusmedia` 配信・WebView2 `Range` 実機検証）の完了および [06_coding_guidelines.md](06_coding_guidelines.md)（`v0.1.1`）改訂を反映（`tauri-specta = "=2.0.0-rc.30"` ＋ `specta = "=2.0.0-rc.29"` ＋ `specta-typescript = "0.0.16"` 採用確定、`LOCUSLOG_UPDATE_IPC=1` ＋統合テストによるドリフト検知、IPC DTO `snake_case`／TS 関数名 `camelCase` 統一、WebView2 上での PNG/SVG/PDF 配信・`Range` `206`/`416`・パストラバーサル `400`・厳格 CSP/CORS エラーゼロ実証。第1.3節・第2.1節・第3.2節・第4章 Phase 1 を更新し、次アクションを技術スパイク #3 へ更新） |
| `v0.1.6` | Phase 1 技術スパイク #3（React 19 + Vite 8 上での Apache ECharts 6 / MapLibre GL JS v6 ＋ 同梱 N03 ポリゴン動作確認）の完了および [04_analytics_math.md](04_analytics_math.md)（`v0.2.1`）改訂を反映（`echarts 6.1.0`〔外部ラッパー不採用・素の React Hook + `ResizeObserver`〕、`maplibre-gl 6.22.0`〔Vite `?worker&url` 同一オリジン Worker で `worker-src 'self'` 完結・`blob:` 不要、`canvasContextAttributes: { preserveDrawingBuffer: true }`〕、同梱 N03 47都道府県軽量 GeoJSON〔約 153.5 KB〕、静止画取得 `getDataURL()` / `toDataURL()` および WebView2 上での完全オフライン・国土地理院・OpenFreeMap 切替・CSP/CORS エラーゼロ実証。第1.3節・第2.1節・第4章 Phase 1・第5章参照版数を更新し、次アクションを技術スパイク #4 へ更新） |
| `v0.1.7` | Phase 1 技術スパイク #4（HTML / PDF カスタマイズ出力方式 PoC）の完了および [06_coding_guidelines.md](06_coding_guidelines.md)（`v0.1.2`）改訂を反映（Rust 単一自己完結 HTML 生成＋専用ワンタイム・インメモリプロトコル `locusprint`〔1回 GET 即消費・RAII 破棄・CORS 非付与・`script-src 'none'` 厳格ヘッダ、`tauri.conf.json` / `capabilities/default.json` 緩和不要〕＋非表示 WebView2 `ICoreWebView2_16::PrintToPdfStream` 最優先〔`ICoreWebView2_7::PrintToPdf` フォールバック、`PdfRenderer` trait 抽象化、`webview2-com 0.39` / `windows 0.62` 既存依存一致・外部 DLL 増ゼロ〕、ECharts 白地オフスクリーン描画〔`pixelRatio: 2`〕、2.83 MiB 超過 HTML → 360 KB PDF 実機実証、プライバシー項目 1バイト非漏洩・日本語ベクターテキスト選択可・出典クレジット自動刻印を確定。第1.3節・第2.1節・第3.2節・第4章 Phase 1・第5章参照版数を更新し、次アクションを共通実装基盤の骨格作成＆`DB-TBD-03` 確定へ更新） |
| `v0.1.8` | Phase 1 共通実装基盤の骨格作成および `DB-TBD-03`（自治体コード表方式）確定・[02_db_and_data_format.md](02_db_and_data_format.md)（`v0.2.1`）改訂を反映（Rust/React 最小骨格、`AppError`/`AppErrorDto` 2層分離・`ErrorCode` `snake_case` 統一、`AppPaths`〔`dev`/`release`＋keyring 分離・世代付き `db_file()` ガード〕、`JsonlLogger`〔日次＋サイズ上限＋世代保持＋機微情報サニタイズ〕、`AppState`、3本柱テスト共通ハーネス `tests/common/mod.rs`、`thiserror 2`/`jiff 1`/dev `tempfile 3`〔`Cargo.lock` 既存版流用〕、および `DB-TBD-03` 静的 JSON 同梱＋非削除論理廃止 `successor_codes`＋`scripts/import_municipalities.ps1` を完了・実機 `dev/logs/` JSONL 出力確認済。第1.3節・第2.1節・第3章・第4章 Phase 1・第5章 TBD 台帳を更新し、次アクションを UI プロトタイプ細部検証〔`UI-TBD-01`/`UI-TBD-03`〕へ更新） |

---

## 1. はじめに（目的・運用ルール・現在地サマリー）

### 1.1 本文書の目的

本文書は、LocusLog の基本・詳細設計（`01`〜`05`）から実装・継続運用へ円滑に移行するため、以下4つの役割を1冊に集約するマスター台帳です。

1. **`TBD-07` の確定**：[01_requirements.md](01_requirements.md) 第7章で保留していた各リリースバージョンごとの機能スコープと受け入れ基準（完了条件）を正式に定義する。
2. **コーディング前の共通実装規約・検証戦略の固定**：実装着手後に変更コストが高くなるディレクトリ責務境界・Rust ⇔ TypeScript 型契約・統一エラー契約・自動テストの3本柱をあらかじめ合意・固定する。
3. **日々の進捗管理チェックリスト**：仕様改訂・技術スパイク・実装タスクの完了状況を `- [x]` / `- [ ]` 形式で追跡する。
4. **全設計書横断 TBD 台帳の一元管理**：既存5設計書に分散している全41件の TBD を漏れなく一覧化し、解決済・検証予定・未確定保持のステータスを一貫追跡する。

### 1.2 運用ルールおよび他設計書との整合規約

- **生きた進捗管理台帳としての逐一更新**：今後の設計書改訂、技術スパイク完了、実装マイルストーン到達のたびに、本文書の「現在地サマリー（`1.3`）」「フェーズ別タスク進捗チェックリスト（第4章）」「全設計書横断 TBD 台帳（第5章）」「改訂履歴」を逐一更新します。
- **確定事項（Fixed）と未確定事項（TBD）の厳格分離**：本文書で確定するのは段階リリース計画（`TBD-07`）と共通実装の器（第3章の原則枠）までとし、各設計書が未確定として保持している TBD や `v0.0.x` スパイクで検証予定の技術選定は勝手に決め打ちしません。
- **既存設計書内の暫定バージョン表記との読み替え規約**：
  - [02_db_and_data_format.md](02_db_and_data_format.md)〜[04_analytics_math.md](04_analytics_math.md) および [screens/01_ui_architecture.md](screens/01_ui_architecture.md) の初版は `TBD-07` 確定前に策定されたため、一部項目（SQLCipher・`.llbak`・多層地図・統計ラボ・Wrapped・レイアウト編集等）に暫定的に「初期（`v0.1.0`）」と表記されています。
  - 各機能の投入バージョンについては**本文書第2章の段階リリース計画を正本（Single Source of Truth）**として扱い、設計書内の暫定 `v0.1.0` 表記と異なる場合は本文書第2章の投入バージョンへ読み替えます（Tier S の構造ギャップは `v0.0.x` 仕様改訂にて解消済）。

### 1.3 現在地サマリー

| フェーズ・領域 | 対象成果物・スコープ | ステータス | 備考 |
| :--- | :--- | :---: | :--- |
| **基本・詳細設計（`01`〜`05` 全5本）** | `01_requirements`（`v0.2.1`）、`02_db_and_data_format`（`v0.2.1`）、`03_security_backup`（`v0.2.1`）、`04_analytics_math`（`v0.2.1`）、`screens/01_ui_architecture`（`v0.1.1`） | **完了** | 主要アーキテクチャ・DDL・セキュリティ・解析・UI骨格を策定済（`02` へ `DB-TBD-03`、`03` へ `SEC-TBD-01`、`04` へ技術スパイク #3 実機結果を反映済） |
| **ロードマップ＆進捗管理（本文書）** | `00_roadmap_and_progress.md`（`v0.1.8`）、`toc.yml` 整理 | **完了** | `TBD-07` 確定。以降は作業進捗に合わせて継続更新 |
| **開発・コーディング規約（`06`）** | `06_coding_guidelines.md`（`v0.1.2`）、`toc.yml` 追加 | **完了** | `rustfmt`/`clippy`/Biome、3層自動ドキュメント生成（DocFX・`cargo doc`・TypeDoc）、安全境界・命名・Git 規約を策定済（`v0.1.1` で `tauri-specta` 運用・IPC 命名規則、`v0.1.2` で `locusprint`・`PdfRenderer` 境界規約を反映済） |
| **仕様書 Tier S 改訂（構造ギャップ解消）** | `01`（`v0.2.1`）・`02`（`v0.2`）・`03`（`v0.2`）・`04`（`v0.2`）・`screens/01`（`v0.1.1`）の整合改訂 | **完了** | 全設計書間の Tier S 構造ギャップ解消および表記最新化を完了 |
| **`v0.0.x` 衛生整備＆4大技術スパイク** | リポジトリ衛生整備（Biome・`.editorconfig`・3層ドキュメント生成基盤・`AGENTS.md` 含む）、4大技術スパイク（SQLCipher・型生成/カスタムプロトコル・ECharts/MapLibre・HTML/PDF）、共通実装基盤構築、UIプロトタイプ細部検証 | **進行中（衛生整備・4大スパイク・共通実装基盤完了・次は UI 細部検証）** | 衛生整備①〜⑤、4大技術スパイク、および共通実装基盤の骨格作成＆`DB-TBD-03` 確定まで完了（実機 `npm run tauri dev` で `dev/logs/` JSONL 出力確認済、自動テスト 26 件合格・警告 0）。破壊的変更許容。次は UI プロトタイプ細部検証（`UI-TBD-01` カラーパレット実値・タイポグラフィ、`UI-TBD-03` 最小ウィンドウ幅・折り返し閾値）へ進行 |
| **`v0.1.0`〜`v1.0.0` 実装** | MVP（データ本採用）→ セキュリティ → ダッシュボード＆地図 → 出力・Wrapped・補完 → 高度拡張＆配布準備 | **未着手** | `v0.1.0` 以降は実データ継続利用＆Forward-only 移行保証 |

---

## 2. バージョン別ロードマップ＆受け入れ基準（`TBD-07` 確定）

初回 `v0.1.0` へ全機能を一括投入する過積載（BDUF リスク）を避け、すでに設計済みの **Forward-only マイグレーション**・**暗号化 ON/OFF 安全切替（`sqlcipher_export()`）**・**プラガブル Analyzer / Widget Registry 契約** を最大限に活かした段階リリース構成を採用します。

### マイルストーン全体俯瞰図

```mermaid
flowchart LR
    V00["v0.0.x<br/>仕様整合・衛生整備<br/>4大技術スパイク"]
    V01["v0.1.0 (MVP)<br/>データ本採用ライン<br/>CRUD・検索・概要KPI"]
    V02["v0.2.0<br/>SQLCipher暗号化<br/>鍵管理・.llbak完備"]
    V03["v0.3.0<br/>多層地図探索<br/>統計・相関ラボ"]
    V04["v0.4.0<br/>HTML/PDF出力<br/>Wrapped・天気・EXIF"]
    V10["v0.5.0 - v1.0.0<br/>高度拡張ウィジェット<br/>配布準備"]
    FUT["将来別フェーズ<br/>PWA+GDrive同期<br/>しおり疎結合連携"]

    V00 --> V01 --> V02 --> V03 --> V04 --> V10
    V10 -. "ロードマップ外枠" .-> FUT
```

### バージョン一覧サマリー

| バージョン | 位置づけ・ゴール | 実データ互換性 | 主な到達マイルストーン |
| :---: | :--- | :---: | :--- |
| **`v0.0.x`** | 技術スパイク・仕様整合・実装準備 | 破壊的変更許容 | Tier S 仕様改訂、リポジトリ衛生整備、4大技術スパイク完了 |
| **`v0.1.0`** | **データ本採用ライン（MVP）** | **本採用開始**（以降継続保証） | スキーマ凍結、イベント/マスタ CRUD、全文検索、ゴミ箱、概要 KPI（Simple）、標準 JSON I/O |
| **`v0.2.0`** | セキュリティ＆完全バックアップ | 上位互換保証 | SQLCipher ON/OFF 切替、2層エンベロープ＆リカバリーキー、ロック＆下書き退避、`.llbak` 3層運用 |
| **`v0.3.0`** | 理系ダッシュボード＆多層地図 | 上位互換保証 | 多層地図（経県値 235点＋N03オフライン）、統計・相関ラボ（ガードレール＆KaTeX）、Phase 1 レイアウト編集 |
| **`v0.4.0`** | HTML/PDF 出力・Wrapped・外部自動補完 | 上位互換保証 | HTML/PDF カスタマイズ出力、期間サマリー（Wrapped）、Open-Meteo 補完、EXIF 非破壊補正 UI、OSS ライセンス一覧 |
| **`v0.5.0`〜`v1.0.0`** | 高度拡張＆配布準備 | 上位互換保証 | deck.gl・Shannon $H'$・予測シミュレータ・偏差値レーダー、任意拡張 TBD 段階導入、配布パッケージ化 |
| **将来別フェーズ** | ロードマップ外枠（独立計画） | 疎結合連携 | Web アプリ（PWA＋Google Drive 同期）、旅行計画（しおり）機能の疎結合連携 |

---

### 2.1 `v0.0.x`（技術スパイク・仕様整合・破壊的変更許容）

| 観点 | 内容 |
| :--- | :--- |
| **位置づけ・ゴール** | 実装開始前に「設計書間の微細な不整合」と「Windows 11 + Tauri v2 + React 19 環境における最大級の技術リスク」をすべて潰し、迷わず `v0.1.0` の本実装へ進める状態を整えるフェーズ。破壊的変更を許容する。 |
| **主な機能スコープ** | **① 仕様書 Tier S 改訂＋`01` 表記整理**<br>・`02`〜`04` の設計書間ギャップ解消：`events` の気象スナップショット列追加、`events.total_cost_jpy` および金額丸め規約の明記、ゴミ箱内マスタの集計扱い統一、`vault.json` の `active_db_file` 単一コミット化、平文標準 JSON/ZIP 出力の再認証追加（重要3操作 → 4操作化）、`search_fts` への 1〜2文字 `LIKE` 統一、`region_overrides` → `region_baselines` 整理、相関ランキング表の多重比較補正（FDR $q$ 値）明記 等<br>・`01_requirements.md` 第1.2節の「（予定）」表記整理、および `02`〜`04`・`screens/01` 内の暫定 `v0.1.0` 表記と本ロードマップの整合注記<br>**② リポジトリ衛生整備**<br>・`package.json` / `src-tauri/Cargo.toml` / `src-tauri/tauri.conf.json` の初期バージョンを `0.1.0` → `0.0.1` へ変更<br>・`Cargo.toml` の `[profile.release]` を `panic = "abort"` → `panic = "unwind"` 化（ロック解除・異常終了時の `ZeroizeOnDrop` 確実実行と安全な後始末のため）<br>・`.gitignore` へ `*.llbak` / `vault.json` / `docs/api-ts/` を追加、`.gitattributes`・`.editorconfig` を整備（UTF-8・LF 統一）<br>・`tauri.conf.json` の CSP 最小権限設定、Tauri Capabilities の最小権限設定、`identifier`（`com.sinobu1013.locus-log`）確認<br>・`06_coding_guidelines.md` 準拠の品質・ドキュメント整備（Biome 導入・設定、3層自動ドキュメント生成コマンド〔DocFX・`cargo doc`・TypeDoc〕の整備）<br>**③ 4大技術スパイクの実機検証**<br>1. **SQLCipher 静的リンクビルド検証（`SEC-TBD-01`・完了）**：Windows 11 + VS2022 MSVC 環境で `rusqlite 0.44`（`features = ["bundled-sqlcipher-vendored-openssl", "serialize"]`、SQLCipher 4.21.0 + OpenSSL 3.6.3 静的リンク）を実機検証し採用確定（外部 DLL 依存ゼロ、ディスクレス平文化は `ATTACH ':memory:' KEY ''` + `sqlcipher_export()` + `serialize()` を確定）<br>2. **型自動生成＆カスタムプロトコル配信検証（完了）**：`tauri-specta`（`=2.0.0-rc.30` ＋ `specta = "=2.0.0-rc.29"` ＋ `specta-typescript = "0.0.16"`）を採用確定し、`src/ipc/bindings.ts` 自動生成（`// @ts-nocheck` 不要・TS `~6.0.3` 厳格通過）・ドリフト検知テストを構築。併せて非同期カスタムプロトコル `locusmedia`（`http://locusmedia.localhost/<media_id>`）と最小 CSP/CORS により、WebView2 実機で PNG/SVG/PDF 配信・`Range` `206`/`416`・パストラバーサル `400`・CSP/CORS エラーゼロを実証<br>3. **可視化ライブラリ動作確認（完了）**：React 19 + Vite 8 + TypeScript 6.0 環境で `echarts 6.1.0`（外部ラッパー不採用・素の React Hook ＋ `ResizeObserver`、点クリック `event_id` 連携、`chart.getDataURL()` PNG 書き出し）および `maplibre-gl 6.22.0`（Vite `?worker&url` による同一オリジン Worker 配信で `worker-src 'self'` 完結・`blob:` 不要、`canvasContextAttributes: { preserveDrawingBuffer: true }` ＋ `toDataURL()` キャプチャ）を採用確定。同梱 N03 47都道府県軽量 GeoJSON（`public/geo/japan_prefectures_n03.geojson`・約 153.5 KB）による完全オフライン 6段階経県値コロプレス＋ピン描画・出典自動刻印、国土地理院／OpenFreeMap 背景切替、および厳格 CSP での CSP/CORS エラーゼロを WebView2 実機で実証<br>4. **HTML / PDF カスタマイズ出力方式 PoC（完了）**：Rust 単一自己完結 HTML 生成 ＋ 専用ワンタイム・インメモリプロトコル `locusprint`（1回 GET 即消費・RAII 破棄・CORS 非付与・`script-src 'none'` 厳格ヘッダ、`tauri.conf.json` / `capabilities/default.json` 緩和不要）＋ 非表示 WebView2 `ICoreWebView2_16::PrintToPdfStream` 最優先（`ICoreWebView2_7::PrintToPdf` フォールバック、`PdfRenderer` trait 抽象化、`webview2-com 0.39` / `windows 0.62` 既存依存完全一致・外部 DLL 増ゼロ）を採用確定。ECharts 白地オフスクリーン描画（`pixelRatio: 2`・画面ダーク表示チラつきゼロ）、2MB 超過 HTML（実測 2.83 MiB → 360 KB PDF 正常生成）対応、プライバシー項目（座標マスク・金額非表示・プライベートメモ非表示）の 1 バイト非漏洩、日本語ベクターテキスト選択可・改ページ時の表ヘッダ自動繰り返し＆カード分断なし・出典クレジット自動刻印を WebView2 実機および Rust 統合テストで実証（※本実装 `v0.4.0` 向け軽微メモ：ECharts `grid.top` 余白確保、MapLibre 白地印刷用ライトスタイル検討、最終ページフッター収まり調整）<br>**④ 実装の器（第3章）の骨格立ち上げ＆`DB-TBD-03` 確定（完了）**：Rust/React 最小ディレクトリ骨格、`AppError`/`AppErrorDto` 2層分離・`ErrorCode` `snake_case` 統一、`AppPaths`（`dev`/`release`＋keyring 分離・世代付き `db_file()` ガード）、`JsonlLogger`（日次＋サイズ上限＋世代保持＋機微情報サニタイズ）、`AppState`、3本柱テスト受け皿（`tests/common/mod.rs`）、および `DB-TBD-03`（静的 JSON 同梱＋非削除論理廃止 `successor_codes`＋`scripts/import_municipalities.ps1`）を実装・実機検証済 |
| **受け入れ基準（完了条件）** | - `01`〜`04`（および必要に応じた `screens/01`）の Tier S 改訂と `06_coding_guidelines.md` 策定が完了し、DocFX ビルドおよび PDF 一括出力がエラーなく通ること<br>- リポジトリ衛生整備のチェック項目がすべて完了し、`cargo fmt --check`・`cargo clippy --all-targets`・`cargo check`・Biome チェック・`npm run build` がクリーンに通ること<br>- 4大技術スパイクすべてについて検証結果と採用方式が記録され、`SEC-TBD-01` 等のブロッカーが解消されていること |

---

### 2.2 `v0.1.0`（データ本採用ライン・MVP：ここから実データ投入開始）

| 観点 | 内容 |
| :--- | :--- |
| **位置づけ・ゴール** | [01_requirements.md](01_requirements.md) 第6.4節で定めた **データ本採用ライン**。開発者本人が日常のお出かけ・旅行の実データ投入を安心して開始でき、以降のバージョンへ無破壊で引き継げる最小完結プロダクト（MVP）を完成させる。 |
| **主な機能スコープ** | **① DB 基盤・運用安全性**<br>・初期スキーマ凍結（`0001_initial_schema.sql`：全テーブル `STRICT`＋部分一意インデックス＋FTS5）<br>・Forward-only マイグレーション管理（`schema_migrations`）＋適用前自動 `VACUUM INTO` スナップショット（`snapshots/`）<br>・`dev` / `release` のデータ・設定・ログ完全物理分離、単一ライター直列化、`logs/` 構造化 JSONL 出力＆ローテーション<br>**② イベント CRUD ＆入力体験骨格**<br>・2段階入力（左サイドバー上部 `＋ クイック記録（Inbox）` モーダル → イベント作成／編集画面で `completed` 昇格）<br>・総合満足度＋2軸主観スコアグリッド（Valence × Energy・未入力クリア対応・`mood_label` 候補チップ）<br>・拡張モジュールの非破壊トグル UI（チップバー＋データ保持中インジケータ、タイムライン・費用・持ち物・お土産・天気/服装/ニュース・歩数/距離・メディア）<br>・5段階曖昧日時（`year`/`season`/`month`/`date`/`datetime`）＆ IANA タイムゾーン＆ UTC 自動算出<br>・費用総額／明細切替（`manual` 未内訳動的算出・超過警告 / `sum_expenses` 同期）<br>・基本メディア添付（`storage_mode = 'managed'`、相対パス強制、BLAKE3 重複排除、分離サムネイル生成、`MediaStore` trait＋Tauri カスタムプロトコル配信による React への実パス非公開、EXIF 読取）<br>**③ マスタ管理**<br>・場所マスタ（1:N 分離・直打ちハイブリッド・`privacy_radius_m`・再訪履歴表示）<br>・人物マスタ（オーナー1名保証 `is_owner = 1`・生年月日から当時年齢自動算出・高機微情報非保持）<br>・カテゴリ＆タグ管理（最低限の初期プリセット含む、`is_system` 保護）<br>**④ 検索・ゴミ箱・閲覧・標準入出力**<br>・日本語全文検索（3文字以上 FTS5 `trigram` ＋ 1〜2文字 `LIKE` ハイブリッド、Rust トランザクション内 `rebuild_event_fts`、`rebuild_all_fts`）＋複合条件絞り込み<br>・ゴミ箱（起動時30日自動スイープ・参照中 `places`/`persons` の自動削除保護・手動完全削除時の影響件数警告＆`*_raw` 書き戻し、`is_owner = 1` 削除不可）<br>・① 概要 KPI ビュー（Simple 層：累積サマリー KPI、非減点・月次アクティビティヒートマップ、カテゴリ構成＆費目内訳）<br>・イベント詳細ハイブリッド遷移（右スライドドロワー＋独立ページ）、ダーク既定テーマ＆ライト/OS追従切替<br>・標準 JSON エクスポート／インポート（フラット正規化正本・SemVer Envelope・ラウンドトリップ対応） |
| **受け入れ基準（完了条件）** | - 実際の旅行・お出かけデータを複数件投入し、Inbox 仮保存 → 詳細補完 → 検索 → ゴミ箱移動／復元 → 概要 KPI 反映の一連のワークフローが破綻なく動作すること<br>- `dev` ビルドと `release` ビルドで DB・メディア・設定・ログの保存先が完全に分離されていることを検証済であること<br>- 標準 JSON エクスポート → 空 DB へのインポートで主要レコード・参照関係・FTS 検索が完全復元されること<br>- 曖昧日時・TZ・DST 境界テストおよびマイグレーション事前 `VACUUM INTO` 自動退避テストがすべて合格すること<br>- これ以降の DB スキーマ変更はすべて Forward-only マイグレーションのみで実施する運用へ切り替えること |

---

### 2.3 `v0.2.0`（セキュリティ＆完全バックアップ）

| 観点 | 内容 |
| :--- | :--- |
| **位置づけ・ゴール** | `v0.1.0` で蓄積を始めた実データに対し、端末盗難・覗き見・ストレージ故障・PC 買い替えから確実に守る保存時暗号化・鍵管理・完全バックアップ／リストア基盤を導入する。平文 DB（`v0.1.0`）からの無破壊・安全な暗号化有効化を実現する。 |
| **主な機能スコープ** | **① 保存時暗号化と鍵階層**<br>・SQLCipher 4 暗号化 ON/OFF 安全切替（`sqlcipher_export()` 別ファイル変換＋`integrity_check`・件数照合＋`vault.json` の `active_db_file` 単一コミット方式）<br>・2層エンベロープ鍵階層（Argon2id ＋ `XChaCha20-Poly1305` ＋ HKDF-SHA256 用途別サブ鍵分岐）<br>・Crockford Base32 リカバリーキー（誤読文字自動正規化・チェックサム事前検証）＆白地印刷シート出力・保管確認完了まで確定ボタン非活性ガード<br>・`zeroize` による Rust 側メモリ鍵・`PRAGMA key` 文字列の確実消去、ログへの鍵・SQL 非出力徹底<br>**② 認証 UX・ロック・再認証ガード**<br>・起動3パターン（暗号化 OFF / 暗号化 ON 標準 / 暗号化 ON ＋ OS 鍵ストア連携）<br>・OS 鍵ストア連携（Windows Credential Manager / `keyring`、初期既定 OFF、`dev`・`release` サービス名分離）<br>・手動ロック／無操作オートロック（初期既定 OFF）＋ロック発動時の Rust インメモリ下書き退避＆React DOM 完全破棄・再解錠後自動復帰・ロック中終了確認ダイアログ<br>・連続誤入力時の軽い段階的待機（5回目以降、自動データ消去・永久ロック不採用）<br>・**重要4操作の再認証ダイアログ**（OS 鍵ストア ON 時もマスターパスフレーズ再入力必須：①暗号化 OFF 化、②マスターパスフレーズ変更、③リカバリーキー再発行、④平文標準 JSON / ZIP 出力）※`v0.0.x` Tier S 改訂反映事項<br>**③ バックアップ 3層運用＆安全リストア**<br>・`.llbak` 暗号化バックアップ（無圧縮コンテナ＋自己記述ヘッダ＋ストリーミング `XChaCha20-Poly1305`＋`vault.json` 非依存の独立鍵導出＋`manifest.json`）<br>・3層世代管理（L1 `snapshots/` 5世代自動ローテーション / L2 `backups/db/` 日次自動・10世代 / L3 外部退避 `.llbak` ワンクリック作成）<br>・ステージング方式の安全リストア5ステップ（AEAD・BLAKE3 全件検証・`integrity_check`・未来版スキーマ安全拒否・プレビュー最終承認・`pre_restore` 退避・原子的差し替え・`rebuild_all_fts`・欠損 `thumbs/` 再生成） |
| **受け入れ基準（完了条件）** | - `v0.1.0` の平文実データ DB から暗号化 ON → パスフレーズ変更 → リカバリーキー再発行 → リカバリーキー解錠 → 暗号化 OFF の往復切替でレコード欠損・破損ゼロであること<br>- ロック発動時に編集中フォームがディスク・WebView ストレージへ平文出力されず、解錠後に復帰し、ロック中終了時に確認ダイアログが出ること<br>- 重要4操作すべてで OS 鍵ストア連携 ON 時もマスターパスフレーズ再認証が強制されること<br>- `.llbak` からの正常リストア（別環境含む）に加え、破損チャンク・改ざんファイル・誤パスフレーズ・未来版スキーマの各異常系テストで本番データが無傷維持・自動ロールバックされること |

---

### 2.4 `v0.3.0`（理系ダッシュボード＆多層地図）

| 観点 | 内容 |
| :--- | :--- |
| **位置づけ・ゴール** | LocusLog 最大の差別化価値である「理系が眺めて楽しい高密度ダッシュボード」と「統計的誠実性を担保した解析・空間探索体験」を完成させる。 |
| **主な機能スコープ** | **① 解析エンジン共通基盤**<br>・Rust 解析エンジン集約（共通 Query Builder、`AnalyticsFilter`、統一封筒型 `AnalyticsEnvelope<T>`、書込時 `revision` 自動無効化インメモリキャッシュ、曖昧日時粒度別自動除外＆`NULL` ペアワイズ除外、3段階統計ガードレール `insufficient`/`low_sample`/`standard`）<br>・React Widget Registry 基盤＋`Simple / Lab` 密度トグル永続化<br>**② ② 多層地図探索ビュー**<br>・経県値コロプレス地図（6段階 0〜5点 × 47都道府県＝235点満点、3系統 `max` 動的算出＋手動ベースライン管理）<br>・アプリ同梱 N03 都道府県ポリゴンによる完全オフラインフォールバック＋背景タイルプロバイダ切替（OpenFreeMap / 国土地理院タイル）<br>・訪問スポットピン＆クラスタ（`places.privacy_radius_m` プライバシーマスク自動適用）、訪問密度ヒートマップ（Lab）、地図右下への出典クレジット自動刻印<br>**③ ③ 統計・相関ラボ**<br>・Simple 層：定番分析プリセット集（費用×満足度、天気×気分、同行者別比較 等）<br>・Lab 層：交絡因子・層別コントロールバー、目的変数指定型・相関ランキング表（Pearson $r$ / Spearman $\rho$ / $r^2$ / 両側 $p$ 値 / FDR $q$ 値 / $N$ / 信頼性バッジ）、2変数ドリルダウン散布図＋単回帰直線・95%信頼帯・残差プロット（点クリックでイベント詳細右ドロワーへドリルダウン）、群間比較ラボ（箱ひげ図＋ジッター散布＋Welch $t$ / Mann-Whitney $U$ / Kruskal-Wallis ＋効果量 Hedges' $g$・Cliff's $\delta$）<br>・全統計カード共通の `?` アイコンによる **KaTeX 5ブロック解説**（定義式＋実測代入式）<br>**④ ① 概要 KPI（Lab 層）・単体ミニ計器・Phase 1 レイアウト編集**<br>・概要 KPI Lab 層：分布サマリー計器盤（中央値・$IQR$・$s$・Tukey 外れ値＋ミニ箱ひげ）、時系列トレンド＆SMA / EWMA、2軸感情マップ（4象限散布図＋重心＋ドリルダウン）<br>・単体イベント振り返りミニ計器（費用内訳ドーナツ、タイムライン所要時間バー、2軸スコア位置バッジ）<br>・Phase 1 レイアウト編集モード（プリセット切替・カード ON/OFF・スロット並び替え・`supported_widths` 範囲内の離散3段階幅 `1列`/`2列`/`全幅`、`<AppDataRoot>/{dev,release}/dashboard_layout.json` 保存） |
| **受け入れ基準（完了条件）** | - 統計ゴールデンテスト（記述統計・Pearson / Spearman タイ補正・回帰/95%信頼帯・Welch $t$ / Mann-Whitney $U$ / Kruskal-Wallis / 効果量 / FDR $q$ 値）が Python（SciPy）参照値と許容誤差内で全件一致すること<br>- 標本数 $N < 3$・分散 0・$3 \le N < 15$・$N \ge 15$ および粗粒度曖昧日時／欠損値混在時に、3段階ガードレールと除外内訳が正しく表示されること<br>- 完全オフライン状態でも同梱 N03 ポリゴンによる経県値コロプレスと訪問スポットピンがエラーなく描画され、プライバシーマスク半径内の座標が保護され、出典クレジットが刻印されること<br>- 散布図・2軸感情マップのデータ点クリックから右スライドドロワーが開き、背後のズーム・フィルタ状態が維持されること |

---

### 2.5 `v0.4.0`（HTML/PDF 出力・Wrapped・外部自動補完）

| 観点 | 内容 |
| :--- | :--- |
| **位置づけ・ゴール** | 蓄積・分析した記録を「美しい成果物として保存・共有する体験（HTML/PDF・Wrapped）」と「記録の手間を減らす外部自動補完・EXIF 非破壊補正・法令/ライセンス遵守機構」を完成させる。 |
| **主な機能スコープ** | **① HTML / PDF カスタマイズ出力**<br>・発火元（イベント一覧・イベント詳細・ダッシュボード）の検索条件／`AnalyticsFilter` 自動継承＆対象件数プレビュー<br>・プリセット切替（シンプル版／詳細版等）＋項目単位 ON/OFF（費用・感想・タイムライン・持ち物・お土産・写真・グラフ/地図等）<br>・共有プライバシー制御：`places.privacy_radius_m` 座標マスク（既定 ON）、金額非表示トグル、プライベートメモ非表示トグル<br>・画面と同一の Rust 解析エンジン共用による数値・除外件数の完全一致、白地基準スタイル、地図・気象出典クレジットの自動刻印<br>**② ④ 期間サマリー（Wrapped）ビュー**<br>・Simple 層：年・季節・任意期間のハイライト（総件数・総費用・総距離・ベスト評価トップ3・新規開拓都道府県・頻出同行者）<br>・Lab 層：前年比統計サマリー表、カテゴリ別分布比較、季節バイオリズム曲線、同一フィルタからの HTML/PDF レポート出力連携<br>**③ 外部自動補完・EXIF 非破壊補正・OSS ライセンス一覧**<br>・Open-Meteo 過去天気自動補完（緯度経度粗丸め送信・`weather_cache` ローカルキャッシュ・CC BY 4.0 出典明記・イベント気象スナップショット反映・API 抽象化）<br>・メディアビューア（ライトボックス）での EXIF 原本非破壊補正 UI（撮影日時・TZ・緯度経度の補正および原本値クリア、`COALESCE` 参照徹底）<br>・ビルド時自動収集による npm / Cargo の OSS LICENSE・NOTICE 一覧画面（設定〔メンテナンス＆OSSライセンス〕） |
| **受け入れ基準（完了条件）** | - 同一の `AnalyticsFilter` を適用した画面表示と HTML / PDF 出力物との間で、件数・除外件数・統計値が完全一致すること<br>- プライバシーマスク ON・金額非表示 ON・メモ非表示 ON の設定で出力した HTML / PDF 内に、マスク対象座標・金額・対象メモが一切含まれず、白地スタイルおよび出典クレジットが刻印されていること<br>- Open-Meteo 取得結果がローカルキャッシュに保存され、2回目以降はオフラインで参照でき、外部リクエスト時に座標が粗丸めされること<br>- 写真の撮影日時・座標を補正してもディスク上の原本ファイル（BLAKE3 ハッシュ）および DB の `exif_*` 列が 1 バイトも変更されないこと |

---

### 2.6 `v0.5.0`〜`v1.0.0`（高度拡張＆配布準備）

| 観点 | 内容 |
| :--- | :--- |
| **位置づけ・ゴール** | 理系コックピットの高度ウィジェット群をプラガブル契約に沿って段階増設し、任意拡張 TBD の採否・実装および PC 単体配布パッケージ整備を経て `v1.0.0` 安定版へ到達する。 |
| **主な機能スコープ** | **① 段階追加ウィジェット（`04` 第7章規定）**<br>・② 多層地図：deck.gl スポット間移動アーク／簡易軌跡<br>・① 概要 KPI：訪問多様性・開拓度メーター（Shannon エントロピー $H'$・新規率／再訪率）<br>・③ 統計・相関ラボ：ブートストラップ信頼区間シミュレータ（$B = 1000 \sim 5000$）、モンテカルロ将来予測（P10/P50/P90 ファンチャート）＆What-If パラメータスライダー<br>・単体ミニ計器：同カテゴリ偏差値比較レーダー（$z$ スコア・パーセンタイル）<br>**② 任意拡張の段階導入（TBD の採否判断と実装）**<br>・解析・UI 高度拡張：`ANL-TBD-01`（Uber H3 六角形 Fog of War・時空間軌跡）、`ANL-TBD-02`（Elo / Bradley-Terry ペアワイズ比較）、`ANL-TBD-03`（安全 AST カスタム数式 DSL）、`ANL-TBD-04`（重回帰・PCA・マルコフ連鎖）、`ANL-TBD-05` / `UI-TBD-05`（Phase 2 自由 2D グリッド・複数タブ）<br>・セキュリティ・運用拡張：`SEC-TBD-02`（ローカルメディア暗号化 案C→案B 移行）、`SEC-TBD-03`（Windows Hello 連携要否）、`SEC-TBD-04`（L3 増分・自動退避拡張）、`DB-TBD-01` / `DB-TBD-02` / `DB-TBD-04` / `UI-TBD-02` / `UI-TBD-04` / `UI-TBD-06` 等<br>**③ 配布・公開準備（`TBD-08`）**<br>・公開用 OSS ライセンス種別の確定、PC 単体完結インストーラ／ポータブル配布形式（外部 DLL 不要）のビルド・検証、家族等への配布向け初期ガイド整備 |
| **受け入れ基準（完了条件）** | - 追加した全ウィジェットが「Rust Analyzer ＋ Widget Registry ＋ KaTeX 5ブロック解説」の3点セット規約に準拠し、既存カードや `dashboard_layout.json` を破壊せず導入できること<br>- `v0.1.0` 以降に作成した実データ DB を最新 `v1.0.0` へ一発マイグレーションでき、全自動テスト（統計ゴールデン・マイグレーション/リストア異常系・日時境界）が合格すること<br>- クリーンな Windows 11 環境へ追加ランタイム・外部 DLL 導入なしでインストールおよび起動・バックアップ復元が完了できること |

---

### 2.7 将来別フェーズ（ロードマップ外枠）

以下は PC アプリ（母艦）の `v1.0.0` ロードマップ外枠として独立管理し、現行設計では疎結合に備える前提（UUIDv7・標準 JSON 正本・記録専用 DB 境界）のみを維持します。

1. **Web アプリ（簡易版：PWA ＋ Google Drive 同期）**
   - 構成：静的ホスティング（GitHub Pages / Cloudflare Pages 等・ランニングコスト0円）＋フロントエンド完結 PWA（`@sqlite.org/sqlite-wasm` OPFS）＋ Google Drive API（`appDataFolder`）
   - 関連 TBD：`DB-TBD-07`（Delta Log / HLC 同期プロトコル）、`SEC-TBD-06`（クライアント完結 E2EE 鍵共有・同期暗号化）
2. **旅行計画（しおり）機能の疎結合連携（`TBD-11`）**
   - 方針：現行の記録専用 DB へ予定カラムを混在させず、共通マスタ（`places` / `persons`）参照および変換インターフェース経由での取り込み（初期状態 `inbox`）によって疎結合連携する。
   - 関連 TBD：`TBD-11`（機能要否・統合/別アプリ構成・予実比較）、`DB-TBD-09`（ネスト型外部変換 IF アダプタ）

---

## 3. 実装の器・共通技術規約＆検証戦略（コーディング前固定枠）

コーディング着手後の手戻りを抑えるため、変更コストの高い共通実装ルールを以下に固定します。具体的なクレート選定や設定実値などの未確定事項は、`v0.0.x` 技術スパイクで検証のうえ確定します。なお、日々のフォーマッタ・Linter・コメント/Doc 記述・安全厳守ルール・命名規則・Git 運用の詳細は [06_coding_guidelines.md](06_coding_guidelines.md)（`v0.1.2`）に定めます。

### 3.1 ディレクトリ構成方針

[02_db_and_data_format.md](02_db_and_data_format.md)〜[screens/01_ui_architecture.md](screens/01_ui_architecture.md) で規定した厳格な MVVM 境界（Rust：DB・暗号化・メディア・統計計算集約／React：表示とインタラクション専念）を、ディレクトリ構造で物理的に表現します。

#### Rust 側（`src-tauri/src/`）
```text
src-tauri/src/
├── main.rs / lib.rs     # エントリポイント、Tauri ビルダー・カスタムプロトコル・State 登録
├── error.rs             # 統一構造化エラー（AppError / ErrorCode）
├── state.rs             # アプリ状態（単一ライター、解錠状態、解析キャッシュ revision、退避下書き）
├── logging.rs           # logs/ 構造化 JSONL ロガー（ローテーション・機微情報フィルタ）
├── db/                  # rusqlite 接続・PRAGMA 順序・マイグレーション・DAO・FTS 同期
├── crypto/              # vault.json、Argon2id、XChaCha20-Poly1305、HKDF、リカバリーキー、keyring
├── media/               # MediaStore trait、BLAKE3、サムネイル、EXIF 読取、カスタムプロトコル配信
├── analytics/           # Query Builder、AnalyticsFilter、Analyzer 群、統計ガードレール、キャッシュ
├── backup/              # .llbak ストリーミング生成・5ステップ安全リストア・L1/L2 世代管理・標準JSON I/O
├── external/            # Open-Meteo 等の外部連携抽象化アダプタ・静的地域コード表参照
└── commands/            # Tauri Command 境界（薄層：入力検証 → ドメイン呼出 → DTO/AppError 返却）
```

#### React 側（`src/`）
```text
src/
├── main.tsx / App.tsx   # ルート、解錠画面 ⇔ メインシェル排他切替（ロック時完全アンマウント）
├── features/            # 画面機能別（unlock / overview / map / lab / wrapped / events / masters / trash / settings / export）
├── widgets/             # Widget Registry 定義・各可視化カードコンポーネント・KaTeX 5ブロック解説 UI
├── components/          # 汎用 UI 部品（モーダル、ドロワー、2軸スコアグリッド、曖昧日時入力、動的フォーム枠等）
├── ipc/                 # Rust からの自動生成型定義＆型付き invoke ラッパー（手動 DTO 二重定義禁止）
└── styles/              # CSS Variables セマンティックデザイントークン（Dark / Light / Print 白地基準）
```

- **境界ルール（Fixed）**：
  - `src/` 配下では直接 SQL 実行、統計計算ロジック実装、ローカル実ファイルパス直参照、WebView ストレージへの下書き平文保存を行わない。
  - `commands/` は業務ロジックを抱え込まず、各ドメインモジュール（`db/`・`crypto/`・`analytics/` 等）へ委譲する薄層とする。
- **共通実装基盤の確定構成（`v0.0.x` 骨格立ち上げ完了）**：
  - **パス分離（`state.rs`）**：`BuildEnv`（`dev` / `release`）および `AppPaths` により `<AppDataRoot>/{dev,release}/` 配下の全サブディレクトリと OS 鍵ストアサービス名を物理分離。将来の `vault.json` `"active_db_file"` 世代切替に備え、不正パス文字を拒否する `AppPaths::db_file(&self, file_name)` を整備。
  - **構造化ロガー（`logging.rs`）**：`JsonlLogger` により UTC ISO 8601 ミリ秒 JSONL（1行1JSON）・日次＋サイズ上限連番ローテーション＋世代保持・機微情報サニタイズ（`PRAGMA key`・生鍵リテラル・生 SQL・リカバリーキー形状・感想メモ系キー抑止）を自己完結実装。
  - **アプリ状態骨格（`state.rs`）**：`AppState` へ `AppPaths`・`JsonlLogger`・単一ライター枠（`DbWriteSlot`）・解錠状態枠（`VaultLockState`）・解析キャッシュ `revision` 枠（`AtomicU64`＋`AnalyticsCacheSlot`）・退避下書き枠（`StashedDraft`・手動 `Debug` マスク）を集約し、最小薄層コマンド `commands::system::get_runtime_status`（実パス非露出）で IPC 疎通を確認済。
  - **採用クレート（`Cargo.lock` 既存版流用）**：`thiserror = "2"`（MIT / Apache-2.0）、`jiff = "1"`（Unlicense / MIT、UTC 時刻および `v0.1.0` IANA TZ/DST 共用）、`[dev-dependencies] tempfile = "3"`（MIT / Apache-2.0）。

### 3.2 型契約（Rust ⇔ TypeScript）およびカスタムプロトコル配信基盤

- **基本方針（Fixed）**：Rust 側の DTO 構造体・列挙型を単一の真実源（Single Source of Truth）とし、TypeScript の型定義および Tauri `invoke` 呼び出しラッパーを自動生成することで、フロントエンド／バックエンド間の DTO 手動二重管理を完全に排除する。
- **採用ツール確定（`v0.0.x` スパイク #2 完了）**：
  - **正式採用**：**`tauri-specta = "=2.0.0-rc.30"` ＋ `specta = "=2.0.0-rc.29"` ＋ `specta-typescript = "0.0.16"`**（すべて MIT ライセンス。Tauri `2.13+` のネイティブコマンドメタデータ対応により `#[specta::specta]` 付与不要・素の `#[tauri::command]` のみで完結。rc 版のため `=` 厳密ピン留めで運用）。
  - **標準設定**：`ErrorHandlingMode::Result`（`{ status: "ok"; data: T } | { status: "error"; error: E }` 判別共用体）、`dangerously_cast_bigints_to_number()`（JSON の安全整数 53bit 範囲内の `u64` 等を TS `number` として出力）、DTO フィールド `snake_case` 統一・TS コマンド関数名 `camelCase`（[06_coding_guidelines.md](06_coding_guidelines.md) 4.3節・5.3節）。`// @ts-nocheck` なしで TypeScript `~6.0.3` 厳格設定を通過確認済。
- **差分ドリフト検知運用**：
  - 自動生成ファイルは `src/ipc/bindings.ts` へ出力し手動編集を全面禁止する。
  - 更新時は `LOCUSLOG_UPDATE_IPC=1` を付与して統合テスト（`src-tauri/tests/spike_ipc_and_protocol.rs` 等）で再生成し、通常の `cargo test`（環境変数なし）で Rust 定義との完全一致を検証して差分ドリフトを自動検知する。
- **カスタムプロトコル配信検証結果（`v0.0.x` スパイク #2 完了）**：
  - スキーム名 **`locusmedia`**（Windows WebView2：`http://locusmedia.localhost/<media_id>`）を非同期ハンドラ（`register_asynchronous_uri_scheme_protocol`）＋ `MediaStore` trait 境界で実装し、`src-tauri/tauri.conf.json` の厳格 `csp` / `devCsp`（`img-src` / `connect-src` / `frame-src` への最小追加、`object-src 'none'` 維持）と厳格 Origin 限定 CORS・`Cache-Control: private, no-store`・`X-Content-Type-Options: nosniff` を適用。
  - 統合テストおよび WebView2 実機（`npm run tauri dev`）にて、PNG/SVG 表示・PDF `<iframe>` プレビュー・HTTP `Range`（`206 Partial Content` / 不正 Range `416`）・パストラバーサル拒否（`400`）・CSP/CORS エラーゼロをすべて実証済。
- **印刷専用カスタムプロトコル＆PDF 出力境界（`v0.0.x` スパイク #4 完了）**：
  - `locusmedia` とはオリジンを分離したワンタイム・インメモリプロトコル **`locusprint`**（1回 `GET` 即消費・RAII 破棄・CORS 非付与・`script-src 'none'` 厳格ヘッダ）と `PdfRenderer` trait 境界を採用確定し、`tauri.conf.json` / `capabilities/default.json` を一切緩和せずに 2MB 超過 HTML（実測 2.83 MiB）の WebView2 サイレント PDF 化（`ICoreWebView2_16::PrintToPdfStream` 最優先＋`ICoreWebView2_7::PrintToPdf` フォールバック）を実証済。

### 3.3 統一エラー契約

- **構造化 `AppError` / `AppErrorDto` 2層分離（Fixed・`v0.0.x` 実装済）**：Rust 内部ドメイン層で `thiserror` ベースの構造化エラー型 `AppError`（`Display` にも `detail` を露出しない）を用い、Tauri Command 境界では `AppState::report_command_error` により `detail` を `logs/` JSONL へ記録したうえで、`code`・`message_key`・任意 `params` のみを保持する IPC 返却専用 `AppErrorDto`（`detail` フィールド自体を排除）へ変換する。`ErrorCode` は `#[serde(rename_all = "snake_case")]` で統一し、`tauri-specta` 経由で TypeScript へ自動出力する。

| フィールド | 役割 | フロントエンド／ログでの扱い |
| :--- | :--- | :--- |
| **`code`**（`ErrorCode` enum） | 機械判定可能な安定したエラー分類（例：`ValidationFailed`, `AuthInvalidPassphrase`, `AuthRateLimited`, `DbLocked`, `MigrationFailed`, `BackupCorrupted`, `UnsupportedFutureSchema`, `MediaIntegrityMismatch`, `NotFound`, `Internal` 等） | UI 側での分岐表示（再認証プロンプト、未来版スキーマ拒否案内、入力エラー表示等）の唯一の判定基準とする。 |
| **`message_key`**（＋任意パラメータ） | ユーザー向けメッセージの識別キーおよび表示用補助値（例：影響件数、待機秒数） | React 側で日本語の分かりやすい案内文へマッピング表示する。内部実装の詳細やスタックトレースをそのまま露出しない。 |
| **`detail`**（内部診断情報） | Rust 側ログ出力用の詳細情報 | **`logs/` 構造化 JSONL へのみ記録**し、原則として React 側レスポンスへ含めない（または開発ビルド限定）。**マスターパスフレーズ・暗号鍵・`PRAGMA key`・生 SQL 文・感想本文は一切含めない**。 |

### 3.4 テスト・検証戦略（3本柱）

個人ライフログの長期的データ保全と統計的誠実性を担保するため、通常の単体テストに加えて以下3種類の自動検証を中核テスト基盤として整備します。

1. **統計ゴールデンテスト（`v0.3.0`〜必須）**
   - 対象：Rust 解析エンジンが算出する全統計量（標本平均・中央値・$IQR$・不偏標準偏差・歪度/尖度・Tukey 外れ値・SMA/EWMA・Pearson $r$・Spearman $\rho$〔同順位タイ補正含む〕・決定係数 $r^2$・両側 $p$ 値・FDR $q$ 値・95%信頼区間/信頼帯・単回帰・Welch $t$・Mann-Whitney $U$・Kruskal-Wallis・Hedges' $g$・Cliff's $\delta$・Haversine 距離・Shannon $H'$）。
   - 検証方式：固定データセット（正常系・外れ値混在・同順位多数・小標本・分散 0・欠損混在）に対する Python（`SciPy` / `NumPy` / `statsmodels`）等の参照出力をゴールデン JSON フィクスチャとして保持し、Rust 実装の出力と許容誤差（例：$10^{-9}$〜$10^{-6}$）以内で自動突合する。
2. **マイグレーション＆リストア異常系テスト（`v0.1.0`〜段階拡充）**
   - マイグレーション系：過去バージョン（`v0.1.0` 初期スキーマ以降）の DB フィクスチャから最新スキーマへの連続移行、`VACUUM INTO` スナップショット事前生成確認、意図的エラー注入時のトランザクションロールバック確認。
   - セキュリティ＆リストア系（`v0.2.0`〜）：平文 ⇔ 暗号化切替の途中失敗ロールバック、ヘッダ改ざん・チャンク入替・途中打ち切り（トランケーション）・BLAKE3 不一致・誤パスフレーズ・未来版スキーマの各異常 `.llbak` に対する安全拒否と本番無傷検証。
3. **曖昧日時・TZ・DST 境界テスト（`v0.1.0`〜必須）**
   - 対象：5段階精度（`year` / `season` / `month` / `date` / `datetime`）の `*_local` → `*_utc` 算出と、粒度別集計フィルタでの自動除外判定。
   - 境界ケース：海外タイムゾーンのサマータイム（DST）開始日（存在しない壁時計時刻）・終了日（重複する壁時計時刻）、現地深夜0時跨ぎ（UTC との日付ズレ有無）、閏年（2月29日および冬季節末日）、年・季節・月・日・日時混在時のソート順および `excluded_breakdown.precision_excluded` 件数の一致検証。
4. **共通テスト受け皿基盤（`v0.0.x` 整備済）**
   - `src-tauri/tests/common/mod.rs`（`tempfile` による一時 `AppDataRoot` 自動生成・RAII 破棄を行う `TestWorkspace`、JSONL 検証ヘルパー、フィクスチャパス解決）および `src-tauri/tests/fixtures/` を整備済。
   - 3本柱テストの配置ファイル規約：`tests/analytics_golden.rs`（柱①）、`tests/migration_and_restore.rs`（柱②）、`tests/datetime_tz_dst.rs`（柱③）。

### 3.5 自動ドキュメント生成方針（3層体制）

仕様書とソースコードの乖離を防ぎつつランニングコスト完全0円を維持するため、ドキュメントは以下の **3層体制**（完全無料 OSS）で自動生成・運用します（Doc コメント必須対象・日本語統一・`TODO` タグ規約の詳細は [06_coding_guidelines.md](06_coding_guidelines.md) 第3章を参照）。

| 層 | 役割 | 生成ツール | 入力ソース | 出力先（Git 除外） |
| :---: | :--- | :--- | :--- | :--- |
| **第1層** | 仕様・設計書（What / Why の正本） | **DocFX** | `docs/specs/`（`00`〜`06`・`screens/`） | `docs/_site/`（HTML・`LocusLog_Specs.pdf`） |
| **第2層** | Rust API リファレンス | **`cargo doc`（`rustdoc`）** | `src-tauri/src/`（`//!`・`///`） | `src-tauri/target/doc/`（`cargo doc --no-deps --document-private-items`） |
| **第3層** | TypeScript API リファレンス | **TypeDoc**（Apache-2.0） | `src/`（TSDoc / JSDoc `/** ... */`） | `docs/api-ts/` 等（`.gitignore` 除外） |

---

## 4. フェーズ別タスク進捗チェックリスト（逐一更新用）

### Phase 0：仕様書・開発規約策定（完了済）
- [x] `01_requirements.md`（`v0.2`）策定
- [x] `02_db_and_data_format.md`（`v0.1.1`）策定
- [x] `03_security_backup.md`（`v0.1.1`）策定
- [x] `04_analytics_math.md`（`v0.1`）策定
- [x] `screens/01_ui_architecture.md`（`v0.1`）策定
- [x] `00_roadmap_and_progress.md`（`v0.1`）策定（`TBD-07` 確定）および `docs/specs/toc.yml` 整理
- [x] `06_coding_guidelines.md`（`v0.1`）策定（フォーマッタ/Linter・3層自動ドキュメント生成・安全境界・命名・Git 規約）および `docs/specs/toc.yml` 更新（`v0.0.0` ベースライン完了）

### Phase 1：`v0.0.x` 仕様改訂・環境整備・技術スパイク
- [x] 仕様書 Tier S 整合改訂（`02` `v0.2`：`events` 気象スナップショット列、`events.total_cost_jpy`・`gifts.cost_jpy`・金額丸め規約、日時整合性 `CHECK`、`search_fts` への `LIKE` 統一、ゴミ箱復元衝突ルール、`region_overrides` → `region_baselines` 統一、`DB-TBD-10` 追記）
- [x] 仕様書 Tier S 整合改訂（`03` `v0.2`：`vault.json` の `active_db_file` 単一コミット化、重要4操作化〔平文標準 JSON/ZIP 出力追加〕、リカバリーキー `BLAKE3` 10bit チェックサム確定、`.llbak` インメモリ優先方針、案C限界＆`panic = "unwind"`・CSP/Capabilities 保護要件追記）
- [x] 仕様書 Tier S 整合改訂（`04` `v0.2`：ゴミ箱保護中マスタの集計参照許容＆`region_baselines` 統一、`02` v0.2 追加列参照整合、小標本信頼帯クリップ、相関ランキング FDR $q$ 値＆既定 $|\rho|$ ソート、移動距離3系統優先順位、制覇予測モデル仮定・ロバスト比較レーダー）
- [x] `01_requirements.md`（`v0.2.1`）表記整理（第1.2節「（予定）」解消・ドキュメント体系最新化）および `screens/01_ui_architecture.md`（`v0.1.1`）連動整合改訂
- [x] リポジトリ衛生整備①：初期バージョンを `0.1.0` → `0.0.1` へ変更（`package.json` / `Cargo.toml` / `tauri.conf.json`）
- [x] リポジトリ衛生整備②：`Cargo.toml` の `[profile.release]` を `panic = "unwind"` 化
- [x] リポジトリ衛生整備③：`.gitignore` へ `*.llbak` / `vault.json` / `docs/api-ts/` 追加、`.gitattributes`・`.editorconfig` 整備（UTF-8・LF 統一、`.ps1` は UTF-8 BOM 維持）
- [x] リポジトリ衛生整備④：`tauri.conf.json` の CSP / `devCsp` 最小権限設定、Tauri Capabilities 最小権限設定（`opener:default` 削減）、`identifier` 確認
- [x] リポジトリ衛生整備⑤：Biome（Format + Lint）導入・3層自動ドキュメント生成（DocFX / `cargo doc` / TypeDoc）コマンド整備・`AGENTS.md` 作成
- [x] 技術スパイク #1：Windows 11 + VS2022 MSVC での SQLCipher 静的リンクビルド検証（`SEC-TBD-01` 確定：`rusqlite 0.44` `bundled-sqlcipher-vendored-openssl` + `serialize` 採用・外部 DLL ゼロ実証・`ATTACH ':memory:' KEY ''` + `sqlcipher_export()` + `serialize()` 確定）
- [x] 技術スパイク #2：`tauri-specta` 型自動生成 ＋ Tauri カスタムプロトコル配信検証（`tauri-specta = "=2.0.0-rc.30"` 採用確定・ドリフト検知テスト構築・`locusmedia` WebView2 実機での PNG/SVG/PDF・`Range` `206`/`416`・パストラバーサル `400`・CSP/CORS エラーゼロ実証）
- [x] 技術スパイク #3：React 19 + Vite 8 上での Apache ECharts / MapLibre GL JS（同梱 N03 ポリゴン描画）動作確認（`echarts 6.1.0` 素の React Hook ＋ `ResizeObserver`、`maplibre-gl 6.22.0` Vite `?worker&url` 同一オリジン Worker〔`worker-src 'self'`・`blob:` 不要〕、同梱 N03 47都道府県 GeoJSON 約 153.5 KB、静止画取得 `getDataURL()` / `preserveDrawingBuffer` + `toDataURL()`、完全オフライン・国土地理院・OpenFreeMap 切替および WebView2 上での CSP/CORS エラーゼロ実証）
- [x] 技術スパイク #4：HTML / PDF カスタマイズ出力方式の PoC・方式選定（ローカル完結・0円：Rust 単一自己完結 HTML＋専用ワンタイム・インメモリプロトコル `locusprint`〔`tauri.conf.json` / `capabilities/default.json` 緩和不要〕＋非表示 WebView2 `ICoreWebView2_16::PrintToPdfStream` 最優先／`ICoreWebView2_7::PrintToPdf` フォールバック・`PdfRenderer` 境界・外部 DLL 増ゼロ、ECharts 白地オフスクリーン描画、2.83 MiB 超過 HTML → 360 KB PDF 実機確認、プライバシー 1 バイト非漏洩・日本語テキスト選択可・出典自動刻印実証）
- [x] 共通実装基盤の骨格作成（ディレクトリ構成、`AppError`/`AppErrorDto`、`AppPaths`〔`db_file()` 世代対応含む〕、`logs/` JSONL ロガー、`AppState`、3本柱テスト受け皿、`DB-TBD-03` 自治体コード表方式確定、実機 `dev/logs/` JSONL 出力確認済）
- [ ] **【次アクション・最優先】** UI プロトタイプ細部検証（`UI-TBD-01` カラーパレット実値・タイポグラフィ、`UI-TBD-03` 最小ウィンドウ幅・折り返し閾値）

### Phase 2：`v0.1.0` MVP（データ本採用ライン）
- [ ] 初期スキーマ凍結（`0001_initial_schema.sql`）、Forward-only マイグレータ、適用前自動 `VACUUM INTO` スナップショット
- [ ] `dev` / `release` データ・設定・ログ完全物理分離および単一ライター直列化
- [ ] 曖昧日時（5段階精度）・IANA TZ・UTC 自動算出エンジン＋TZ/DST 境界テスト実装
- [ ] メインシェル骨格（左サイドバー・上部コンテキストバー・ダーク既定テーマ＋ライト/OS追従切替）
- [ ] イベント CRUD（クイック記録 Inbox モーダル、作成／編集画面、2軸主観スコアグリッド、拡張モジュール非破壊トグル UI、費用 `manual`/`sum_expenses`）
- [ ] DB 外メディア基本管理（`managed` コピー、相対パス強制、BLAKE3 重複排除、分離サムネイル、EXIF 読取、`MediaStore`＋カスタムプロトコル配信）
- [ ] 場所マスタ・人物マスタ（オーナー1名保証・当時年齢自動算出）・カテゴリ＆タグ管理（最低限の初期プリセット含む）
- [ ] 日本語全文検索（FTS5 `trigram` ＋ 1〜2文字 `LIKE`、`rebuild_event_fts` / `rebuild_all_fts`）＆複合絞り込み
- [ ] ゴミ箱（起動時30日自動スイープ、参照中マスタ自動削除保護、手動完全削除警告＆`*_raw` 書き戻し、`is_owner = 1` 保護）
- [ ] ① 概要 KPI ビュー（Simple 層）およびイベント詳細ハイブリッド遷移（右ドロワー＋独立ページ）
- [ ] 標準 JSON エクスポート／インポート（フラット正規化正本・SemVer・ラウンドトリップ検証）
- [ ] `v0.1.0` 受け入れ基準チェック完了・リリース（データ本採用開始）

### Phase 3：`v0.2.0` セキュリティ＆完全バックアップ
- [ ] 2層エンベロープ鍵基盤（`vault.json`、`active_db_file` 単一コミット、Argon2id、`XChaCha20-Poly1305`、HKDF-SHA256、`zeroize`）
- [ ] Crockford Base32 リカバリーキー生成・チェックサム検証・白地印刷シート出力・保管確認必須 UI
- [ ] SQLCipher 4 暗号化 ON/OFF 安全切替プロトコル実装（`sqlcipher_export()`・検証・原子的切替・異常時自動ロールバック）
- [ ] 起動3パターン、Windows Credential Manager（`keyring`・`dev`/`release` サービス名分離）、重要4操作の再認証ダイアログ
- [ ] 手動ロック・無操作オートロック（既定 OFF）・ロック時 Rust インメモリ下書き退避＆React DOM 完全破棄・終了確認ダイアログ
- [ ] `.llbak` ストリーミング暗号化バックアップ生成（無圧縮・独立鍵導出・`manifest.json`）および L1（5世代）/ L2（10世代）/ L3 世代管理
- [ ] ステージング方式の安全リストア5ステップ（プレビュー承認・未来版拒否・異常時自動ロールバック・`rebuild_all_fts`・欠損 `thumbs/` 再生成）
- [ ] 異常系リストア＆暗号化切替ロールバック自動テスト完備・`v0.2.0` リリース

### Phase 4：`v0.3.0` 理系ダッシュボード＆多層地図
- [ ] Rust 解析エンジン共通基盤（Query Builder、`AnalyticsFilter`、`AnalyticsEnvelope<T>`、`revision` インメモリキャッシュ、3段階統計ガードレール）
- [ ] React Widget Registry 基盤、`Simple / Lab` 密度トグル、KaTeX 5ブロック解説ドロワー／モーダル
- [ ] ② 多層地図探索ビュー（経県値コロプレス 235点、同梱 N03 オフラインフォールバック、タイルプロバイダ切替、スポットピン＆クラスタ、`privacy_radius_m` マスク、訪問密度ヒートマップ、出典クレジット自動刻印）
- [ ] ③ 統計・相関ラボ（Simple プリセット集、交絡因子層別バー、目的変数指定型相関ランキング〔$r$/$\rho$/$r^2$/$p$/FDR $q$/$N$〕、2変数散布図ドリルダウン＆回帰診断、群間比較ラボ〔Welch $t$ / Mann-Whitney $U$ / Kruskal-Wallis / 効果量〕）
- [ ] ① 概要 KPI Lab 層（分布サマリー計器盤・SMA/EWMA・2軸感情マップ）および単体イベント振り返りミニ計器
- [ ] Phase 1 レイアウト編集モード（`dashboard_layout.json` 保存、プリセット・ON/OFF・並び替え・離散3段階幅）
- [ ] 統計ゴールデンテスト（Python/SciPy 参照値突合）全件合格・`v0.3.0` リリース

### Phase 5：`v0.4.0` HTML/PDF 出力・Wrapped・外部自動補完
- [ ] HTML / PDF カスタマイズ出力モーダル＆生成パイプライン（フィルタ継承、項目 ON/OFF、座標マスク・金額/メモ非表示、Rust 解析エンジン共用、白地基準＆出典自動刻印）
- [ ] ④ 期間サマリー（Wrapped）ビュー（Simple ハイライト＋Lab 前年比・カテゴリ分布・季節バイオリズム曲線＋出力連携）
- [ ] Open-Meteo 過去天気自動補完＆ローカルキャッシュ（座標粗丸め送信・CC BY 4.0 出典明記・イベント気象スナップショット連携）
- [ ] メディアビューア（ライトボックス）での EXIF 原本非破壊補正 UI（撮影日時・TZ・座標の補正＆原本リセット）
- [ ] ビルド時自動収集 OSS ライセンス一覧（npm / Cargo LICENSE・NOTICE）閲覧画面
- [ ] `v0.4.0` 受け入れ基準チェック完了・リリース

### Phase 6：`v0.5.0`〜`v1.0.0` 高度拡張＆配布準備
- [ ] 段階追加ウィジェット実装（deck.gl 移動アーク、訪問多様性 Shannon $H'$、ブートストラップ信頼区間、モンテカルロ将来予測＆What-If スライダー、同カテゴリ偏差値レーダー）
- [ ] 任意拡張 TBD の採否判定・段階実装（`ANL-TBD-01`〜`05`、`SEC-TBD-02`〜`05`、`DB-TBD-01`/`02`/`04`/`06`/`10`、`UI-TBD-02`/`04`/`05`/`06` 等）
- [ ] 配布準備（`TBD-08`：OSS ライセンス確定、外部 DLL 不要の PC 単体パッケージビルド検証、クリーン環境での導入・移行テスト）
- [ ] `v1.0.0` 安定版リリース

---

## 5. 全設計書横断 TBD 台帳（全41件 一元追跡表）

既存5設計書に定義されている全41件の TBD を発生元文書ごとに漏れなく集約し、最新ステータスを一元追跡します。各 TBD の概要は発生元設計書の実際の記載に厳密一致させています。

### 5.1 文書別ステータス集計サマリー

| 発生元文書 | 版数 | TBD ID 範囲 | 合計 | 解決済 | 検証予定 | 未確定保持 |
| :--- | :---: | :--- | :---: | :---: | :---: | :---: |
| [01_requirements.md](01_requirements.md) | `v0.2.1` | `TBD-01`〜`TBD-12` | 12 | 6 | 0 | 6 |
| [02_db_and_data_format.md](02_db_and_data_format.md) | `v0.2.1` | `DB-TBD-01`〜`DB-TBD-10` | 10 | 3 | 0 | 7 |
| [03_security_backup.md](03_security_backup.md) | `v0.2.1` | `SEC-TBD-01`〜`SEC-TBD-07` | 7 | 2 | 0 | 5 |
| [04_analytics_math.md](04_analytics_math.md) | `v0.2.1` | `ANL-TBD-01`〜`ANL-TBD-06` | 6 | 1 | 0 | 5 |
| [screens/01_ui_architecture.md](screens/01_ui_architecture.md) | `v0.1.1` | `UI-TBD-01`〜`UI-TBD-06` | 6 | 0 | 2 | 4 |
| **合計** | － | **全41件** | **41** | **12** | **2** | **27** |

### 5.2 全41件 一元追跡表

#### ① `01_requirements.md` 由来（`TBD-01`〜`TBD-12`：12件）

| ID | 発生元文書 | 概要 | 現在のステータス | 解決先・予定バージョン |
| :---: | :--- | :--- | :---: | :--- |
| **TBD-01** | `01_requirements.md` | 具体的なDBテーブル構造、ER図、カラム定義、JSON拡張枠の境界、曖昧な日時の具体的な精度表現・ソート規約、タイムゾーン保持形式、ゴミ箱の保持期間・完全削除運用 | **解決済** | `02_db_and_data_format.md`（`v0.2.1`）<br>※細部は `DB-TBD-01`, `02`, `04`, `10` へ引き継ぎ（`DB-TBD-03` 解決済） |
| **TBD-02** | `01_requirements.md` | 他アプリ移植およびWeb連携用の標準JSONスキーマ詳細 | **解決済** | `02_db_and_data_format.md`（`v0.2.1`）<br>※PWA同期・外部変換IF等は `DB-TBD-07`, `09` / `SEC-TBD-05`, `06` へ引き継ぎ |
| **TBD-03** | `01_requirements.md` | 暗号化アルゴリズム・鍵導出・リカバリーキー・暗号化ON/OFF切替・バックアップ世代管理の詳細仕様 | **解決済** | `03_security_backup.md`（`v0.2.1`）<br>※実機検証（`SEC-TBD-01`）解決済、拡張は `SEC-TBD-02`〜`06` へ引き継ぎ |
| **TBD-04** | `01_requirements.md` | ダッシュボードに実装する具体的なグラフ種類、使用する数式・統計解析モデル、採用する可視化ライブラリ（ECharts / MapLibre / deck.gl 等）、高度表現（六角形Fog of War、軌跡アニメーション、カテゴリ内ペアワイズ比較ランキング、ユーザー定義カスタム数式指標） | **解決済** | `04_analytics_math.md`（`v0.2.1`）<br>※高度表現・拡張は `ANL-TBD-01`〜`05` へ引き継ぎ |
| **TBD-05** | `01_requirements.md` | 各画面の詳細UIレイアウト・ワイヤーフレーム・画面遷移・カラーテーマ、2軸主観スコアグリッド・拡張モジュールトグルの具体的な操作UI、インアプリ統計解説の詳細UI | **解決済** | `screens/01_ui_architecture.md`（`v0.1.1`）<br>※細部デザイン等は `UI-TBD-01`〜`06` へ引き継ぎ |
| **TBD-06** | `01_requirements.md` | 天気データ取得APIの詳細（Open-Meteoの直近数日フォールバック等）、当時のニュース取り込み手順（AIコピペ連携等）、オフライン地図データの採用方式、写真EXIFの時空間クラスタリング（ST-DBSCAN等）によるイベント自動グルーピング、国土数値情報N03等を用いた市区町村レベルのオフライン逆ジオコーディング | **未確定保持** | 外部連携／個別仕様（`v0.4.0`〜`v1.0.0`・将来拡張）<br>※Open-Meteo/N03基本方針は `04` で整理済、`DB-TBD-03`, `06`, `09` 連携 |
| **TBD-07** | `01_requirements.md` | 各リリースバージョン（`v0.0.x` / `v0.1.0` / `v0.2.0` / `v0.3.0` / `v1.0.0`）ごとの正確な機能スコープと受け入れ基準 | **解決済** | `00_roadmap_and_progress.md`（本文書 `v0.1.8` 第2章） |
| **TBD-08** | `01_requirements.md` | 公開・配布時のオープンソースライセンス種別および配布パッケージ形式 | **未確定保持** | 配布・リリース計画フェーズ（`v0.5.0`〜`v1.0.0`、`SEC-TBD-01` 連携） |
| **TBD-09** | `01_requirements.md` | 高度なパーソナルCRM機能（人物同士の有向関係グラフ、貸借・割り勘管理、連絡リマインダ等） | **未確定保持** | 将来拡張／個別設計（`v0.5.0`〜`v1.0.0` 以降） |
| **TBD-10** | `01_requirements.md` | 場所マスタ高度機能・カタログUX（類似名称・近傍座標からの重複スポット自動検知、ジャンル別図鑑ビュー、Wishlist〔行きたい〕から訪問済みへの自動解除UX） | **未確定保持** | 後続設計（`02` / `screens/`、`v0.5.0`〜`v1.0.0` 以降、`DB-TBD-10` 連携） |
| **TBD-11** | `01_requirements.md` | 将来の旅行計画（しおり）機能（機能自体の要否・構成〔統合か別アプリか〕、計画→記録の変換インターフェース詳細、予実比較機能〔予算・時間〕） | **未確定保持** | 将来別フェーズ（ロードマップ外枠、`DB-TBD-09` 連携） |
| **TBD-12** | `01_requirements.md` | DB外汎用メディアの拡張保管・対応形式（外部フォルダ直接参照モード〔ファイル移動時のコンテンツハッシュ自動修復含む〕の詳細実装、写真以外の添付ファイル〔PDF等〕プレビュー機能、大容量動画ファイルの対応是非・保管方式） | **未確定保持** | 後続設計（`02` / `03`、`v0.5.0`〜`v1.0.0` 以降、`DB-TBD-10` / `SEC-TBD-02` 連携） |

#### ② `02_db_and_data_format.md` 由来（`DB-TBD-01`〜`DB-TBD-10`：10件）

| ID | 発生元文書 | 概要 | 現在のステータス | 解決先・予定バージョン |
| :---: | :--- | :--- | :---: | :--- |
| **DB-TBD-01** | `02_db_and_data_format.md` | `'season'` 精度の「冬」基準月（初期既定12月 `12-01`）をアプリ設定で1月／12月切替可能にする仕様（設定変更時の `start_at_utc` / `end_at_utc` 一括再計算フロー含む） | **未確定保持** | 機能詳細設計／設定仕様（`v0.5.0`〜`v1.0.0`） |
| **DB-TBD-02** | `02_db_and_data_format.md` | ゴミ箱の自動完全削除日数（既定30日）を設定画面から変更・OFF可能にする仕様 | **未確定保持** | 運用詳細設計（`v0.5.0`〜`v1.0.0`）<br>※配置枠のみ `screens/01` で定義済、`UI-TBD-06` 連携 |
| **DB-TBD-03** | `02_db_and_data_format.md` | 都道府県・市区町村コード表（全国約1,900自治体・約150KB）の保持形態（SQLite読取専用テーブル vs 静的JSONアセット）と自治体合併時の更新ポリシー | **解決済** | `02_db_and_data_format.md`（`v0.2.1` 第5.6節・第7章）および `src-tauri/src/external/region_codes.rs` / `src-tauri/assets/region_codes/` / `scripts/import_municipalities.ps1`（静的 JSON 同梱＋非削除論理廃止 `successor_codes`） |
| **DB-TBD-04** | `02_db_and_data_format.md` | カテゴリ別 `default_modules` および `custom_attrs` / `place_specs` の初期キー定義プリセット一覧 | **未確定保持** | UI・ドメイン詳細設計（`v0.1.0` 最低限プリセット／完全版は段階拡充、`UI-TBD-06` 連携） |
| **DB-TBD-05** | `02_db_and_data_format.md` | 将来の高速集計・統計解析向け仮想生成カラム（`GENERATED ALWAYS AS (...) VIRTUAL`）および追加インデックスの対象選定 | **解決済** | `04_analytics_math.md`（`v0.2.1` 第2.4節：初期は増設せず、100ms超／JSONキー昇格時に非破壊追加） |
| **DB-TBD-06** | `02_db_and_data_format.md` | 将来の大容量GPS生軌跡（`gps_points` / `gps_tracks`）およびイベント間関連リンク（`event_links`）テーブルの詳細DDL | **未確定保持** | 将来拡張設計（`v0.5.0`〜`v1.0.0` 以降、`ANL-TBD-01` 連携） |
| **DB-TBD-07** | `02_db_and_data_format.md` | 将来の PWA（`@sqlite.org/sqlite-wasm` OPFS）＋ Google Drive `appDataFolder` における追記型差分ログ（Delta Log / HLC）同期プロトコル詳細 | **未確定保持** | 将来別フェーズ（Webアプリ／PWA設計、`SEC-TBD-06` 連携） |
| **DB-TBD-08** | `02_db_and_data_format.md` | SQLCipher 暗号化設定・鍵導出・鍵管理・ZIPバンドル暗号化・バックアップ世代管理の詳細 | **解決済** | `03_security_backup.md`（`v0.2.1` 第2・4・6章） |
| **DB-TBD-09** | `02_db_and_data_format.md` | 外部取り込み用ネスト型変換IFの詳細（将来の旅行計画・しおり連携およびAIコピペ取り込み連携） | **未確定保持** | 外部連携／しおり設計フェーズ（将来別フェーズ、`TBD-06` / `TBD-11` 連携） |
| **DB-TBD-10** | `02_db_and_data_format.md` | 外部フォルダ直接参照モード（`storage_mode = 'external'`）時の移動ファイル自動修復ロジック（BLAKE3照合）、大容量動画ファイルの対応是非、場所マスタの Wishlist（行きたい）フラグ仕様 | **未確定保持** | 後続設計（`v0.5.0`〜`v1.0.0` 以降、`TBD-10` / `TBD-12` 連携） |

#### ③ `03_security_backup.md` 由来（`SEC-TBD-01`〜`SEC-TBD-07`：7件）

| ID | 発生元文書 | 概要 | 現在のステータス | 解決先・予定バージョン |
| :---: | :--- | :--- | :---: | :--- |
| **SEC-TBD-01** | `03_security_backup.md` | Windows 11 + VS2022 MSVC 環境での SQLCipher 静的リンク実機ビルド検証（`bundled-sqlcipher-vendored-openssl` 第一候補 vs ローカル OpenSSL 等） | **解決済** | `03_security_backup.md`（`v0.2.1` 第4.2節・第6.2節）および `src-tauri/tests/spike_sqlcipher.rs`（`v0.0.x` 技術スパイク #1 完了） |
| **SEC-TBD-02** | `03_security_backup.md` | DB外メディアのローカル暗号化本実装（案C → 案B移行時の暗号化ファイル形式、一括変換マイグレータ、変換中進捗・中断再開UI） | **未確定保持** | 案B移行フェーズ（`v0.5.0`〜`v1.0.0`） |
| **SEC-TBD-03** | `03_security_backup.md` | Windows Hello（生体認証・PIN）連携の要否および WinRT API 実装詳細 | **未確定保持** | 認証UX拡張フェーズ（`v0.5.0`〜`v1.0.0`） |
| **SEC-TBD-04** | `03_security_backup.md` | L3 外部退避の拡張（大容量メディアの増分・重複排除ミラー方式、自動スケジュール実行詳細、クラウド同期フォルダ連携の競合回避） | **未確定保持** | バックアップ拡張フェーズ（`v0.5.0`〜`v1.0.0`） |
| **SEC-TBD-05** | `03_security_backup.md` | 移植用標準 JSON / ZIP エクスポート（`02` 第6章準拠）への任意暗号化オプション要否 | **未確定保持** | エクスポート詳細設計（`v0.5.0`〜`v1.0.0`） |
| **SEC-TBD-06** | `03_security_backup.md` | 将来 PWA（Google Drive `appDataFolder` 同期）との E2EE 鍵共有・同期データ暗号化プロトコル詳細（`DB-TBD-07` 連携） | **未確定保持** | 将来別フェーズ（Webアプリ／PWA設計） |
| **SEC-TBD-07** | `03_security_backup.md` | 解錠・初回暗号化セットアップ・リカバリーシート印刷・バックアップ／リストア各画面の詳細UI、およびロック時編集中下書き退避UX | **解決済** | `screens/01_ui_architecture.md`（`v0.1.1` 第3章・第6章） |

#### ④ `04_analytics_math.md` 由来（`ANL-TBD-01`〜`ANL-TBD-06`：6件）

| ID | 発生元文書 | 概要 | 現在のステータス | 解決先・予定バージョン |
| :---: | :--- | :--- | :---: | :--- |
| **ANL-TBD-01** | `04_analytics_math.md` | 六角形 Fog of War（Uber H3）＆時空間軌跡アニメーション（解像度階層切替、プライバシーマスク連動、大容量 GPS 軌跡 `DB-TBD-06` との連携仕様） | **未確定保持** | 地図高度表現フェーズ（`v0.5.0`〜`v1.0.0`） |
| **ANL-TBD-02** | `04_analytics_math.md` | カテゴリ内ペアワイズ比較ランキング（Elo / Bradley-Terry の推定モデル選定、勝敗履歴テーブルの追加マイグレーション、比較出題アルゴリズム） | **未確定保持** | 統計ラボ拡張フェーズ（`v0.5.0`〜`v1.0.0`） |
| **ANL-TBD-03** | `04_analytics_math.md` | ユーザー定義カスタム数式 DSL（安全 AST 評価器、許可演算子・関数ホワイトリスト、`NULL` 伝播・ゼロ除算規則、定義の保存先と移植性） | **未確定保持** | 数式拡張フェーズ（`v0.5.0`〜`v1.0.0`） |
| **ANL-TBD-04** | `04_analytics_math.md` | 高度多変量・行動遷移モデル（重回帰分析・多重共線性 VIF 警告・主成分分析 PCA・行動パターン間のマルコフ連鎖サンキー図 等） | **未確定保持** | 統計ラボ高度化フェーズ（`v0.5.0`〜`v1.0.0`） |
| **ANL-TBD-05** | `04_analytics_math.md` | UI レイアウト自由度 Phase 2（自由 2D グリッド配置、複数カスタムダッシュボードタブの作成・複製・エクスポート仕様） | **未確定保持** | UIカスタマイズ拡張フェーズ（`v0.5.0`〜`v1.0.0`、`UI-TBD-05` 連携） |
| **ANL-TBD-06** | `04_analytics_math.md` | 各ウィジェットの詳細視覚デザイン、インアプリ統計解説ポップアップ／ドロワー UI、Simple × Lab 密度トグル操作 UI、ダークモード計器盤カラー設計 | **解決済** | `screens/01_ui_architecture.md`（`v0.1.1` 第2・5・6章）<br>※細部カラー実値等は `UI-TBD-01` へ引き継ぎ |

#### ⑤ `screens/01_ui_architecture.md` 由来（`UI-TBD-01`〜`UI-TBD-06`：6件）

| ID | 発生元文書 | 概要 | 現在のステータス | 解決先・予定バージョン |
| :---: | :--- | :--- | :---: | :--- |
| **UI-TBD-01** | `screens/01_ui_architecture.md` | 各画面・フォーム・ウィジェットの細部配置、視覚装飾、タイポグラフィ、ダーク／ライト各テーマのカラーパレット実値 | **検証予定** | `v0.0.x` プロトタイプ／Figma 反復調整〜`v0.1.0` |
| **UI-TBD-02** | `screens/01_ui_architecture.md` | キーボードショートカット体系（クイック記録・検索・手動ロック・ビュー切替等）およびコマンドパレット要否 | **未確定保持** | `v0.0.x`〜実装設計フェーズ（`v0.1.0`〜段階整備） |
| **UI-TBD-03** | `screens/01_ui_architecture.md` | 最小ウィンドウサイズおよび狭幅時のレスポンシブ折り返し詳細（左サイドバー自動格納閾値、3列グリッドの2列／1列フォールバック条件等） | **検証予定** | `v0.0.x` プロトタイプ検証〜`v0.1.0` |
| **UI-TBD-04** | `screens/01_ui_architecture.md` | 実績・ゲーム性バッジ（副産物設計）の具体デザイン、解除条件一覧、解除通知表現 | **未確定保持** | 機能拡充フェーズ（`v0.5.0`〜`v1.0.0`） |
| **UI-TBD-05** | `screens/01_ui_architecture.md` | UI レイアウト自由度 Phase 2（自由 2D グリッド配置、複数カスタムダッシュボードタブの作成・複製・管理 UI） | **未確定保持** | UIカスタマイズ拡張フェーズ（`v0.5.0`〜`v1.0.0`、`ANL-TBD-05` 連携） |
| **UI-TBD-06** | `screens/01_ui_architecture.md` | 動的フォーム向け `custom_attrs` / `place_specs`・`default_modules` の具体プリセット UI、およびゴミ箱自動完全削除日数の設定 UI（変更・OFF 切替） | **未確定保持** | ドメイン・運用詳細設計フェーズ（`v0.1.0`〜`v1.0.0`、`DB-TBD-02` / `DB-TBD-04` 連携） |
