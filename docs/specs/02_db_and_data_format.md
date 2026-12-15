# LocusLog DB・データフォーマット設計書

| 項目 | 内容 |
| :--- | :--- |
| **文書番号** | `02_db_and_data_format` |
| **版数** | `v0.2.1` |
| **対象システム** | **LocusLog**（リポジトリ名：`locus-log`） |
| **上位仕様** | [01_requirements.md](01_requirements.md)（`v0.2.1`） |
| **対応TBD** | `TBD-01`（DB詳細設計）、`TBD-02`（標準JSONスキーマ） |
| **ステータス** | 確定事項（Fixed）と未確定事項（`DB-TBD`）を分離して策定 |

### 改訂履歴

| 版数 | 概要 |
| :---: | :--- |
| `v0.1` | 初版作成（DB基盤・SQLite規約、ドメインモデル・曖昧日時・経県値、論理削除・DB外メディア・FTS5検索、全19テーブル詳細＆DDL案、標準JSONスキーマ契約、`DB-TBD-01`〜`10`整理） |
| `v0.1.1` | 軽微修正（`media_assets` のパス `CHECK` 制約へバックスラッシュ禁止を追加し Windows パス対策を補強、ER図①のレイアウト調整による PDF 見切れ解消） |
| `v0.2` | 設計書間レビューに伴う構造ギャップ解消（`events` へ代表気象スナップショット5列追加と `weather_cache` 役割分離、`events.total_cost_jpy`・`gifts.cost_jpy` 追加および金額 `REAL` 丸め誤差防止規約、`events`/`timeline_items` の日時整合性 `CHECK` 制約追加、1〜2文字 `LIKE` フォールバックの `search_fts` 集約列統一、ゴミ箱復元時の部分一意インデックス衝突解決ルール明文化、`region_overrides` → `region_baselines` 一括改名、`DB-TBD-10` へ `external_roots` 設計メモ追記） |
| `v0.2.1` | `DB-TBD-03`（都道府県・市区町村コード表の保持形態・合併ポリシー）を確定（静的 JSON アセット Rust `include_str!` 同梱＋`OnceLock` ローダー、`src-tauri/assets/region_codes/{countries,prefectures,municipalities}.json`、非削除・論理廃止 `is_abolished`/`valid_from`/`valid_to`/`successor_codes: Vec<String>`＋DFS 循環検知、JIS X 0401 全47都道府県同梱＋総務省 6 桁モジュラス 11 チェックディジット検証 5 桁取込スクリプト `scripts/import_municipalities.ps1` を第3.8節・第5.2節・第5.6節・第7章へ反映） |

---

## 1. はじめに（文書の位置づけ・設計スコープ・前提）

### 1.1 本文書の目的と上位仕様との対応

本文書は、[01_requirements.md](01_requirements.md)（`v0.2.1`）を上位仕様とし、第7章で保留していた以下の2項目を実装可能な粒度まで詳細化する設計書です。

| 上位TBD | 対象スコープ | 本文書での記載章 |
| :---: | :--- | :--- |
| **TBD-01** | SQLite 運用規約、ER図、全テーブル構造・カラム定義・制約・インデックス・DDL案、JSON拡張枠の境界、曖昧日時・タイムゾーン規約、経県値算出規約、論理削除・ゴミ箱運用、DB外メディア・FTS5検索 | 第2章〜第5章 |
| **TBD-02** | 他アプリ移植・将来PWA連携・旅行計画（しおり）疎結合連携を支える標準JSONスキーマ契約、SemVer互換規約、メディア付きアーカイブ構造 | 第6章 |

### 1.2 他詳細設計書との責務境界

| 設計書 | 本文書との境界・委譲事項 |
| :--- | :--- |
| `03_security_backup.md`（`TBD-03`） | SQLCipher の暗号化パラメータ・鍵導出・リカバリーキー・暗号化ON/OFF切替、バックアップ世代管理、ZIPアーカイブ暗号化の詳細は `03` へ委譲する。本文書は SQLCipher と完全互換なデータ型（標準 `TEXT` JSON 等）とアーカイブ論理構造を規定する。 |
| `04_analytics_math.md`（`TBD-04`） | 統計解析の数式モデル、可視化ライブラリ選定、および高速集計向けの仮想生成カラム＋追加インデックス設計（`DB-TBD-05`）は `04` にて策定する。 |
| `screens/` 配下（`TBD-05`） | 各画面のUIレイアウト、2軸主観スコアグリッド、拡張モジュールトグルUI、ゴミ箱削除警告ダイアログの視覚デザインは `screens/` にて策定する。 |

### 1.3 設計前提の継承

上位仕様の以下4つの前提を、データ層およびファイル構成レベルで構造的に保証します。

1. **ランニングコスト完全0円**：ローカル完結の SQLite とファイルシステムを中核とし、有償クラウドDB・常駐サーバー・有料外部APIを一切前提としない。
2. **開発／本番データの完全分離**：`dev` ビルドと `release` ビルドで、DB・メディア・スナップショット・ログの保存先ルートディレクトリを強制分離する。
3. **`v0.1.0` データ本採用ライン**：`v0.0.x` では破壊的スキーマ変更を許容するが、`v0.1.0` 以降はマイグレーション管理（`schema_migrations`）と事前自動スナップショット（`VACUUM INTO`）により、実データの継続利用と上位互換移行を保証する。
4. **記録専用DBの厳格境界**：旅行計画（しおり）用の未確定予定カラムは一切混在させず、事実記録に特化した明快なデータモデルを維持する。

### 1.4 確定事項（Fixed）と未確定事項（TBD）の扱い

- **第2章〜第6章（Fixed）**：現時点で合意済みの確定仕様として扱い、初期実装（`v0.1.0`）の直接の実装基準とする。
- **第7章（`DB-TBD-01`〜`DB-TBD-10`）**：意図的に保留した設計論点であり、推測で固定化せず、該当フェーズ・後続設計書にて意思決定を行う。

---

## 2. DB基盤・アクセスアーキテクチャ・SQLite運用規約

### 2.1 DBアクセス層の方針

LocusLog（PCアプリ）では、フロントエンドからDBへの直接SQL発行を禁止し、**Rust バックエンド側で `rusqlite` を直接制御する構成**を採用します。

| 項目 | 決定仕様 | 採用理由・設計意図 |
| :--- | :--- | :--- |
| **SQLite ドライバ** | Rust `rusqlite` 直結（`bundled` / SQLCipher対応構成） | 暗号化（SQLCipher）、`VACUUM INTO` スナップショット、単一ライター直列化、FTS5同期トランザクション、BLAKE3ファイル整合性処理を Rust 側で原子的に制御するため。 |
| **フロントエンド境界** | Tauri Command 経由で **型付き DTO** のみを送受信 | UI（React + TypeScript）をSQL詳細・テーブル構造から分離し、バリデーション・UTC自動算出・FTS再構築・構造化ログ出力を Rust 側で必ず経由させるため。 |
| **不採用技術** | `tauri-plugin-sql` は不採用 | フロントエンド側へSQL実行責務が漏出しやすく、SQLCipher連携や複合トランザクション（DB更新＋FTS再構築＋メディアファイル操作）の一貫性制御に適さないため。 |

### 2.2 全体データアーキテクチャ図

```mermaid
flowchart TD
    UI["React + TypeScript<br/>UI / 4ビュー表示"]
    CMD["Tauri Command 層<br/>型付き DTO 境界"]

    subgraph RUST["Rust コア層"]
        SVC["ドメインサービス<br/>単一ライター / 曖昧日時UTC / 経県値"]
        DAO["rusqlite アクセス層<br/>マイグレーション / FTS同期"]
        FS["メディア管理<br/>BLAKE3 / EXIF / サムネイル"]
        IO["入出力サービス<br/>標準JSON / ZIPアーカイブ"]
        LOGW["構造化ロガー<br/>JSONL + ローテーション"]
    end

    subgraph STORAGE["ローカルデータ領域（dev / release 分離）"]
        DB[("SQLite DB<br/>WAL / STRICT / FTS5")]
        SNAP["snapshots/<br/>VACUUM INTO 退避"]
        MEDIA["media/<br/>originals/ + thumbs/"]
        LOGS["logs/<br/>日次 JSONL ログ"]
        EXPORT["標準JSON / ZIP<br/>外部移植・退避"]
    end

    UI <--> CMD
    CMD <--> SVC
    SVC --> DAO
    SVC --> FS
    SVC --> IO
    SVC --> LOGW

    DAO <--> DB
    DAO --> SNAP
    FS <--> MEDIA
    IO <--> EXPORT
    LOGW --> LOGS
```

### 2.3 ディレクトリ構成と `dev` / `release` 完全分離

Tauri のアプリデータディレクトリ配下において、ビルド種別（`cfg!(debug_assertions)` 等）に応じてルートディレクトリを物理分離し、開発検証による本番データ汚染を構造的に防止します。

```text
<AppDataRoot>/
├── dev/                          # 開発ビルド専用（releaseと完全分離）
│   ├── db/
│   │   └── locuslog.sqlite3      # メインSQLite DB（+ -wal / -shm）
│   ├── snapshots/                # マイグレーション実行前の VACUUM INTO 退避
│   │   └── pre_m0002_20260401T120000Z.sqlite3
│   ├── media/
│   │   ├── originals/            # 原本保管（ハッシュ先頭2文字等でシャード配置）
│   │   │   └── ab/ab3f...9c.jpg
│   │   └── thumbs/               # 表示用サムネイル（原本と分離管理）
│   │       └── ab/ab3f...9c.webp
│   └── logs/                     # 構造化JSONLログ（DB外・ローテーション管理）
│       └── locuslog-2026-04-01.jsonl
└── release/                      # 本番ビルド専用（v0.1.0 以降の実データ領域）
    ├── db/
    ├── snapshots/
    ├── media/
    │   ├── originals/
    │   └── thumbs/
    └── logs/
```

> [!IMPORTANT]
> 端末固有のUI設定（カラーテーマ、ウィンドウサイズ、外部バックアップ先パス等）は SQLite DB ではなく別途ローカル設定ファイル（`dev/` / `release/` それぞれに分離）で管理し、DB本体のデータ移植性を損なわない構成とします。

### 2.4 SQLite 運用・接続・マイグレーション規約

#### 接続・PRAGMA 規約
アプリ起動時およびDB接続確立時に、以下の設定を必須適用します。

| 設定項目 | 設定値・運用ルール | 目的 |
| :--- | :--- | :--- |
| **ライター制御** | アプリ内 **単一ライター直列化**（Rust 側 Mutex / 専用書き込みキュー） | SQLite の同時書き込み競合（`SQLITE_BUSY`）を構造的に排除し、DB更新＋FTS更新＋ファイル操作の順序一貫性を保証。 |
| **ジャーナルモード** | `PRAGMA journal_mode = WAL;` | 読み取りと書き込みの並行性を確保しつつ、クラッシュ耐性と書き込み性能を向上。 |
| **外部キー制約** | `PRAGMA foreign_keys = ON;`（毎接続必須） | すべての外部キー参照整合性および `ON DELETE` カスケード挙動をDBエンジン側で厳格強制。 |
| **ビジー待機** | `PRAGMA busy_timeout = 5000;`（5秒） | 瞬間的なロック競合（読取中のチェックポイント等）での即座エラーを防止。 |
| **同期モード** | `PRAGMA synchronous = NORMAL;`（WAL標準推奨） | WAL モード下での安全性とSSD書き込み負荷のバランス確保。 |

#### マイグレーションと自動スナップショット規約
1. アプリ起動時、同梱マイグレーション一覧と `schema_migrations` テーブルを比較し、未適用マイグレーションが存在するか判定する。
2. 未適用マイグレーションが1件以上存在する場合、**変更SQLを1行も実行する前に**、`VACUUM INTO '<snapshots_dir>/pre_m<target_ver>_<utc_ts>.sqlite3'` により整合性の取れた単一ファイルスナップショットを自動作成する（WAL未反映分も含め完全静止状態で退避）。
3. 各マイグレーションは原則単一トランザクション内で適用し、成功時に `schema_migrations` へバージョン番号・識別名・SQLチェックサム（BLAKE3）・適用日時・スナップショット相対パスを記録する。
4. 途中で失敗した場合はロールバックし、エラー詳細を `logs/` へ記録したうえで、退避済みスナップショットからの復元案内をユーザーへ提示する。
5. **`v0.1.0` 以降**は、一度リリースしたマイグレーション番号の定義変更・削除を禁止し、必ず新規バージョン番号の追加（Forward-only）で移行する。

### 2.5 型安全性・主キー方式・JSON格納規約

#### `STRICT` テーブルの原則採用
- すべての通常データテーブル・キャッシュテーブル・管理テーブルに **`STRICT`** キーワードを付与し、SQLite の動的型付けによる意図しない型混入（数値列への文字列格納等）をDBレベルで禁止します。
- `STRICT` 制約に従い、カラム型は `INTEGER` / `REAL` / `TEXT` / `BLOB` のみを使用します。真偽値は `INTEGER`（`CHECK (col IN (0, 1))`）で表現します。
- 仮想テーブルである `search_fts`（FTS5）のみ、SQLite仕様上 `STRICT` 対象外とします。

#### 主キー方式
| テーブル分類 | 主キー方式 | 仕様・理由 |
| :--- | :--- | :--- |
| **ユーザーデータ系・キャッシュ系** | **UUIDv7**（`TEXT` 型・ハイフン付き36文字・**小文字統一**）<br>例：`01960a1b-4c2d-7e8f-9a0b-1c2d3e4f5a6b` | ・クライアント側（PC／将来PWA）でサーバーレスに衝突なく採番可能<br>・先頭48bitがミリ秒タイムスタンプのためB-Tree局所性と時系列ソート親和性が高い<br>・小文字統一（`[0-9a-f-]`）により文字比較・JSON差分・重複判定の揺れを排除 |
| **公的固定コード参照キー** | **公的コード文字列**（`TEXT` 型） | 国コード（ISO 3166-1 alpha-2：2文字大文字）、都道府県コード（JIS 2桁）、市区町村コード（総務省5桁）など、国際／国内標準で一意性が定義された識別子はコード文字列をそのまま用いる。 |
| **システム管理テーブル** | `schema_migrations`: `INTEGER` 連番<br>`app_meta`: `TEXT` キー名 | バージョン順序管理およびキーバリュー参照に最適な自然キーを採用。 |

#### JSON格納形式の規約（`TEXT` 採用・`JSONB` 不採用）
- 拡張属性（`events.custom_attrs`, `events.enabled_modules`, `categories.default_modules`, `places.place_specs`, `timeline_items.custom_attrs`, `persons.custom_attrs`, `media_assets.exif_meta`, `weather_cache.raw_payload`）はすべて **標準 `TEXT` 型（UTF-8）＋ `CHECK(json_valid(...))`**（必要に応じて `json_type(...) = 'array'` / `'object'` を併用）で格納します。
- SQLite 3.45+ で導入されたバイナリ形式 **`JSONB` は不採用**とします。理由は以下の3点です。
  1. **SQLCipher 互換性**：バンドルされる SQLCipher / SQLite バージョン差異による非互換リスクを避けるため。
  2. **外部ビューア可読性**：DB Browser for SQLite 等の外部ツールで復号後に目視デバッグ・緊急救出が直接行えるため。
  3. **データ移植性**：標準JSONエクスポートや将来の SQLite WASM（PWA）環境への移植時にバイナリ変換が不要となるため。

#### 正規化カラムとJSON拡張枠の境界基準
- **正規化カラムに置くもの**：検索条件・絞り込み・ソート・統計相関解析（`04_analytics_math.md`）・集計KPI・外部キー参照の対象となる全項目。
- **JSON拡張枠に置くもの**：カテゴリや施設種別ごとに項目集合が大きく異なる属性（宿泊設備チェック、映画館スクリーン種別、ジャンル固有の任意追加評価軸、EXIF詳細ダンプ等）。将来的に高速集計が必要になったキーは仮想生成カラム＋インデックスで対応する（`DB-TBD-05`）。

---

## 3. ドメインデータモデルと主要設計規約

### 3.1 記録専用DBの境界と旅行計画（しおり）との疎結合方針

- LocusLog DB は「過去に起きた事実・体験の記録」のみを保持する**記録専用DB**とします。
- 旅行計画（しおり）向けの予定カラム（例：`planned_budget`, `planned_start_at`, `status = 'planned'` 等）はテーブル定義へ一切混在させません。
- 将来的に旅行計画（しおり）機能を追加する場合は、以下の2経路で疎結合連携します（詳細は `TBD-11` / `DB-TBD-09`）。
  1. **共通マスタ参照**：`places` / `persons` を読み取り参照してスポット・同行者候補を共有。
  2. **変換インターフェース経由の取り込み**：しおりデータを別変換IFで記録形式へマッピングし、LocusLog の `events`（初期状態 `'inbox'`）＋ `timeline_items` として生成。

### 3.2 2階層イベント構造と2段階入力（Inbox方式）

#### 2階層イベント構造（`events` ＋ `timeline_items`）
- 単発の映画鑑賞・カフェ立ち寄りから、数日間の国内外旅行まで、すべての出来事を同一の **`events`** テーブルで統一管理します。
- 複数スポット訪問・複数日行程・移動・宿泊の詳細が必要な記録のみ、配下に **`timeline_items`** を **0..N 行** ぶら下げる2階層構造を採用します。
- **イベントの親子入れ子（`parent_event_id`）は不採用**とします。イベント同士を入れ子にすると、総件数・総費用・移動距離・滞在日数の横断集計で二重計上が構造的に発生するためです。
- `timeline_items.item_type` は以下の4種別を固定値とします。
  - `'visit'`：観光地・飲食店・映画館・イベント会場等への訪問
  - `'lodging'`：ホテル・旅館・キャンプ場等への宿泊
  - `'transport'`：鉄道・新幹線・飛行機・車・フェリー等の移動区間
  - `'memo'`：行程上の区切り・出来事メモ・自由記述
- タイムスケジュール（行程表）表示およびHTML/PDF出力時は、`ORDER BY start_at_utc ASC NULLS LAST, sort_order ASC` により時系列と手動並び順を両立させます。

#### 2段階入力（Inbox方式）
- `events.record_status` は **`'inbox'`**（仮保存・未整理）と **`'completed'`**（整理完了）の **2値のみ** とします。
- `'inbox'` 状態でもタイトルのみ（日時や詳細項目は未入力のまま）で保存可能とし、後からPC上で落ち着いてタイムライン・費用・感想・写真を補完して `'completed'` へ昇格させるワークフローをDB制約上も許容します。

### 3.3 場所マスタ×訪問明細ハイブリッド

- 物理的な場所情報（**`places`**）と、特定イベントにおける訪問体験（**`timeline_items`**）を **1:N で分離**します。
- ただし、ちょっとした立ち寄り先まで毎回マスタ登録を強制すると入力負荷が高まるため、`timeline_items` には **`place_id`（NULL許容FK）** と **`place_name_raw`（直打ち名・訪問当時の名称保持）** の両方を持ち、以下3パターンを許容します。
  1. **マスタ参照＋名称スナップショット**：`place_id` を設定し、当時の施設名を `place_name_raw` にも保持（将来の施設改名・閉業やマスタ完全削除時でも当時の体験記録を保全）。
  2. **直打ちのみ**：`place_id = NULL`、`place_name_raw = '駅前のカフェ'` のようにテキストのみで素早く記録。
  3. **場所未指定**：`item_type = 'memo'` や移動明細など場所を特定しない場合は両方 NULL を許容。
- `places` には以下の専用機能カラムを備えます。
  - `privacy_radius_m`：自宅・職場等の座標保護半径（メートル、既定 `0`）。多層地図表示およびHTML/PDF共有出力時のマスク処理に使用。
  - `place_specs`：施設種別ごとのスペックを格納するJSONオブジェクト（宿泊設備のWi-Fi・大浴場・サウナ・朝食、映画館スクリーン種別等。初期キー定義プリセットは `DB-TBD-04`）。

### 3.4 人物マスタ統合とデータ最小化原則

- アプリ利用者本人（オーナー）、イベントの同行者、お土産を渡した／もらった相手をすべて単一の **`persons`** テーブルに統合します。
- **有効オーナー1名のDB保証**：`is_owner` 列（`0` / `1`）に対し、以下の部分一意インデックスを定義し、有効なオーナーレコードが常に最大1名であることをDB制約で保証します。
  ```sql
  CREATE UNIQUE INDEX uq_persons_single_owner
      ON persons(is_owner)
      WHERE is_owner = 1 AND deleted_at IS NULL;
  ```
- **当時の年齢の自動算出**：イベント実施時点のオーナー年齢は、DBへ冗長保存せず、`persons`（`is_owner = 1`）の `birth_date` と `events.start_at_local`（日付精度以上、または年・月単位の近似表示）から Rust 側で動的算出します。
- **データ最小化原則（高機微情報の意図的非保持）**：万一の端末盗難・情報漏洩時の実害を構造的に遮断するため、**住所・電話番号・メールアドレス・銀行口座／クレジットカード等の金融情報カラムは意図的に一切保持しません**。`custom_attrs` にもこれらを保存しない運用ガイドラインとします。

### 3.5 主観スコアと拡張モジュール非破壊トグル

#### 総合満足度＋2軸主観スコア
`events` テーブルに以下の主観評価カラムを標準装備します（すべて任意入力）。

| カラム名 | 型・制約 | 意味・スケール |
| :--- | :--- | :--- |
| `overall_rating` | `REAL`（`1.0 <= v <= 5.0`） | 総合満足度（0.5刻みまたは連続値入力を許容） |
| `valence` | `REAL`（`-1.0 <= v <= +1.0`） | 心理的な快不快軸（`-1.0` 不快 〜 `+1.0` 快・充実） |
| `energy` | `REAL`（`-1.0 <= v <= +1.0`） | 心身のエネルギー高低軸（`-1.0` 疲労・低覚醒 〜 `+1.0` 活力・高覚醒） |
| `mood_label` | `TEXT`（任意） | 気分・状態の簡潔な言語ラベル（例：「心地よい疲労」「最高に爽快」） |

#### 拡張モジュールの非破壊トグル
- `categories.default_modules`：カテゴリごとの初期ONモジュール識別子配列（例：`["timeline", "expenses", "packing", "gifts", "weather", "media"]`）。新規イベント作成時に該当カテゴリから初期値としてコピーされます（カテゴリ別の詳細プリセットは `DB-TBD-04`）。
- `events.enabled_modules`：イベント単位で現在UI上に有効表示しているモジュール識別子のJSON配列。
- **非破壊仕様**：ユーザーがイベント編集画面でモジュールをOFFにした場合、`events.enabled_modules` から該当識別子を取り除くのみとし、すでに登録されている `timeline_items` / `expenses` / `gifts` / `packing_items` / `event_media` 等のデータ行は**一切削除せず保持**します。再度ONにすれば元のデータがそのまま再表示されます。

### 3.6 総額と費用明細の切替規約

イベントの費用管理では「ざっくり総額だけ入れたい日帰り記録」と「明細を細かく積み上げたい旅行記録」の両方を無理なく扱うため、`events` に `cost_mode` / `total_cost` / `currency`（既定 `'JPY'`）/ `total_cost_jpy`（外貨イベントの横断円集計用）を持たせます。

| `cost_mode` | 総額の決定ロジック | 費用明細（`expenses`）との差額の扱い |
| :--- | :--- | :--- |
| **`'manual'`**（手入力・既定） | `events.total_cost` の値を正とする | ・`total_cost > SUM(expenses)` の場合：**`expenses` テーブルへダミー行は自動作成しない**。UI・グラフ・HTML/PDF出力時に差額（`total_cost - SUM(expenses)`）を **「その他（未内訳）」** として動的算出・表示する。<br>・`total_cost < SUM(expenses)`（明細合計が総額を超過）の場合：データの自動書き換えは行わず、UI上で **警告表示** を行いユーザーへ確認を促す。 |
| **`'sum_expenses'`**（明細合算） | 有効な `expenses` 行の合計値から算出（保存時に `events.total_cost` へ同期キャッシュ） | 明細の追加・更新・論理削除のたびに同一トランザクション内で `events.total_cost`（および外貨イベント時の `total_cost_jpy`）を再計算して一致させる（外貨混在時は `amount_jpy` またはイベント主通貨換算値を使用）。 |

- **外貨円換算列の統一運用**：外貨を含む記録を円ベースで横断集計できるよう、`expenses.amount_jpy` に加え、`events.total_cost_jpy`（`currency = 'JPY'` 時は `NULL` または `total_cost` と同額）および `gifts.cost_jpy`（お土産外貨の円換算額）を配置します。
- **金額 `REAL` 格納と丸め誤差防止規約**：DB 格納型は各通貨の小数桁差（JPY の 0 桁、USD/EUR の 2 桁、一部通貨の 3 桁等）を柔軟に扱うため `REAL` を維持します。一方で、Rust 側での金額合算、差額（「その他（未内訳）」）算出、および超過判定（`total_cost < SUM(expenses)`）においては、**固定小数点演算（`rust_decimal` 等）または微小イプシロン比較規約**を適用し、浮動小数点丸め誤差による誤警告・誤差表示を構造的に防止します。

### 3.7 曖昧日時・タイムゾーン・UTCソート列規約

過去の記憶（「2020年の夏」「2023年5月ごろ」）から分単位の行動ログ、さらに海外旅行のタイムゾーン跨ぎまで一貫して扱うため、`events` と `timeline_items` の両方に以下の日時列群を配置します。

| カラム名 | 役割 |
| :--- | :--- |
| `start_at_local` / `end_at_local` | **現地壁時計時刻**。利用者が体験した現地のカレンダー日時を精度に応じた正規フォーマットで保持（オフセット文字は含めない）。 |
| `start_precision` / `end_precision` | 日時精度（5段階固定：`'year'` / `'season'` / `'month'` / `'date'` / `'datetime'`）。 |
| `timezone` | **IANA タイムゾーン識別子**（例：`'Asia/Tokyo'`, `'Europe/Paris'`, `'America/Los_Angeles'`）。固定オフセット（`+09:00` 等）ではなく地域名で保持し、サマータイム（DST）を正確に扱う。 |
| `start_at_utc` / `end_at_utc` | **ソート・期間検索専用のUTC日時**（ISO 8601 `YYYY-MM-DDTHH:MM:SSZ`）。レコード保存・更新時に Rust 側（`chrono-tz` / `jiff` 等の IANA TZDB）がサマータイム込みで自動算出して書き込む。 |

#### 5段階精度の正規フォーマットと初期既定UTC正規化ルール

| 精度 (`*_precision`) | `*_local` 格納フォーマット例 | `start_at_utc` 算出時の現地基準日時 | `end_at_utc` 算出時の現地基準日時（終了指定時） |
| :--- | :--- | :--- | :--- |
| **`'year'`** | `2020` | `2020-01-01T00:00:00` | `2020-12-31T23:59:59` |
| **`'season'`** | `2020-spring`<br>`2020-summer`<br>`2020-autumn`<br>`2020-winter` | 初期既定正規化ルール：<br>・春（`spring`）：`YYYY-04-01T00:00:00`<br>・夏（`summer`）：`YYYY-07-01T00:00:00`<br>・秋（`autumn`）：`YYYY-10-01T00:00:00`<br>・冬（`winter`）：`YYYY-12-01T00:00:00` | 季節末日の `23:59:59`（例：春 `06-30`、夏 `09-30`、秋 `11-30`、冬は翌年 `02-28`/`29` または基準月ルール連動） |
| **`'month'`** | `2023-05` | `2023-05-01T00:00:00` | 当月末日 `23:59:59` |
| **`'date'`** | `2025-08-14` | `2025-08-14T00:00:00` | `2025-08-14T23:59:59` |
| **`'datetime'`** | `2025-08-14T09:30:00` | 入力そのまま（秒未指定時は `:00` 補完） | 入力そのまま（秒未指定時は `:00` 補完） |

> [!NOTE]
> `*_local` に `'2020-winter'` のように季節トークンを非破壊で保持しているため、将来的にアプリ設定で「冬の基準月を12月／1月切替」（`DB-TBD-01`）を導入しても、`*_local` を読み直して `*_utc` のみを安全に一括再計算できます。
> また、海外旅行等で「深夜0時跨ぎ」が起きても、カレンダー表示・日付グループ化には `*_local` を用い、全イベント横断の時系列ソートには `*_utc` を用いることで、日付ズレと時系列破綻を同時に防ぎます。
> さらに、DB レベルの日時整合性保証として、`events`・`timeline_items` 双方に `CHECK (end_at_local IS NULL OR end_precision IS NOT NULL)`（終了現地日時が設定されているのに終了精度が `NULL` となる不整合の禁止）および `CHECK (start_at_utc IS NULL OR end_at_utc IS NULL OR start_at_utc <= end_at_utc)`（開始・終了 UTC の逆転禁止）を付与します。

### 3.8 県跨ぎ・海外対応と経県値（6段階滞在深度）の算出規約

#### 複数エリア・海外対応
- `events` 本体は表示用の自由表記 **`area_label`**（例：「京都・大阪」「東北縦断」「イタリア周遊」）のみを持ち、都道府県コード等を単一列で固定しません。
- 集計・地図着色・絞り込み用の正規化エリアは **`event_regions`**（1:N）で保持し、1つのイベントに複数の都道府県・複数国・海外エリアを自在に紐づけられます。
- 公的コード体系は以下の標準を採用します。
  - `country_code`：**ISO 3166-1 alpha-2**（2文字大文字、例：`'JP'`, `'US'`, `'TW'`）
  - `pref_code`：**JIS X 0401 都道府県コード 2桁**（国内のみ `'01'` 北海道 〜 `'47'` 沖縄、海外は `NULL`）
  - `mncpl_code`：**総務省 全国地方公共団体コード 5桁**（初期任意。静的 JSON アセット同梱および非削除・論理廃止ポリシーの詳細は `5.6` 参照〔`DB-TBD-03` 解決済〕）

#### 経県値（6段階滞在深度）の定義と算出式

| 深度値 | 名称 | 定義・判定の目安 |
| :---: | :--- | :--- |
| **`0`** | 未踏 | 訪問記録・通過記録なし |
| **`1`** | 通過 | 新幹線・高速道路・乗り継ぎ等で通過したのみ |
| **`2`** | 接地 | 駅・SA・空港等に降り立ったが観光・滞在なし |
| **`3`** | 訪問 | 観光・食事・用事等で訪問（日帰り含む） |
| **`4`** | 宿泊 | 当該地域内で1泊以上宿泊 |
| **`5`** | 居住 | 当該地域に居住歴あり |

任意の地域 $r$（初期運用では都道府県単位 `(country_code='JP', pref_code)`、将来は市区町村単位 `mncpl_code` へ拡張）に対する現在の滞在深度 $D(r)$ は、有効（`deleted_at IS NULL`）な以下3系統の最大値として動的算出します。

$$
D(r) = \max\Big(\, 0,\; D_{\text{event\_regions}}(r),\; D_{\text{timeline}}(r),\; D_{\text{baseline}}(r) \,\Big)
$$

1. **$D_{\text{event\_regions}}(r)$**：有効な `events` に紐づく `event_regions.stay_depth` の最大値。
2. **$D_{\text{timeline}}(r)$**：有効な `events` 配下の有効な `timeline_items` が参照する `places`（`country_code` / `pref_code` / `mncpl_code` が $r$ に一致）からの最大値。`timeline_items.stay_depth` が明示設定されていればその値、未設定時は `item_type` の既定値（`lodging` → `4`、`visit` → `3`、`transport` → `1`）を適用。
3. **$D_{\text{baseline}}(r)$**：有効な `region_baselines.stay_depth`（LocusLog 導入前の居住歴・過去宿泊歴等の手動ベースライン）の最大値。上式は3系統の $\max$ で評価されるため、実態は記録値の上書き（override）ではなく**下限ベースライン**（`stay_depth = 0` を登録しても記録由来の深度を下げられない）として機能します。

### 3.9 代表気象スナップショットと外部APIキャッシュの役割分離

天気・気温と満足度等の統計相関解析（`04_analytics_math.md`）および完全なデータ移植性（標準 JSON エクスポート）を両立するため、気象データの保持責務を **`events`（代表気象スナップショット）** と **`weather_cache`（外部 API レスポンスキャッシュ）** へ明確に分離します。

- **`events` 側（代表気象スナップショット・標準 JSON 出力対象）**：Open-Meteo 等から取得してイベントへ確定適用した代表気象数値（`weather_code`, `temp_max_c`, `temp_min_c`, `temp_mean_c`, `precipitation_mm`）は、`weather_summary` と合わせて `events` テーブルへスナップショット保存し、**標準 JSON エクスポート対象に含めます**。これにより、外部キャッシュを削除・移行した後も統計相関解析と履歴再現性を失いません。
- **`weather_cache` 側（純粋な外部 API キャッシュ・標準 JSON 出力対象外）**：`weather_cache` は粗丸め座標・日付単位の純粋な外部 API レスポンスキャッシュに専念させ、引き続き標準 JSON 出力対象外とします。
- **複数日旅行の日別詳細天気への将来拡張**：初期実装（`v0.1.0`）ではイベント単位の代表気象スナップショットを `events` へ保持します。将来、複数日旅行の日別詳細天気が必要になった場合は、Forward-only マイグレーションにより `event_weather` テーブルを非破壊追加できる設計とします。

---

## 4. ライフサイクル・運用機能設計（論理削除・メディア・全文検索・ログ）

### 4.1 共通メタカラムと論理削除・部分一意インデックス規約

- すべての主要ユーザーデータテーブルに以下3つの共通メタカラムを配置します。
  - `created_at TEXT NOT NULL`：作成日時（UTC ISO 8601 `YYYY-MM-DDTHH:MM:SS.sssZ`）
  - `updated_at TEXT NOT NULL`：最終更新日時（UTC ISO 8601 `YYYY-MM-DDTHH:MM:SS.sssZ`）
  - `deleted_at TEXT`：論理削除日時（有効時は `NULL`、ゴミ箱移動時は UTC ISO 8601 `Z` 文字列）
- **部分一意インデックス規約**：論理削除されたレコードがゴミ箱に残っている状態で、ユーザーが同名カテゴリ・同名タグ・同一ファイルハッシュ・新規オーナー等を再登録した際に一意制約違反で衝突するのを防ぐため、論理削除対象テーブルの `UNIQUE` 制約は**すべて `WHERE deleted_at IS NULL` 付きの部分一意インデックス**として定義します（ゴミ箱復元時の衝突解決ルールは `4.2` を参照）。
- **イベント論理削除時の子レコード復元保全**：`events` をゴミ箱へ移動する際は `events.deleted_at` のみを設定し、配下子レコード（`timeline_items`, `expenses`, `gifts`, `packing_items`）の `deleted_at` は上書きしません。これにより、イベントをゴミ箱から復元した際、元々有効だった子レコードのみがそのまま復元され、イベント削除以前から個別に削除済みだった子レコードが誤復活する事故を防ぎます。

### 4.2 ゴミ箱の自動スイープ・参照中マスタ保護・復元衝突解決・物理削除カスケード規約

#### 自動スイープ（PCアプリ起動時）
1. PCアプリ起動時（マイグレーション完了後）にバックグラウンド処理として自動スイープを実行し、実行時刻を `app_meta['last_trash_sweep_at']` へ記録します。
2. 既定では **`deleted_at` から30日以上経過** した以下のレコードを自動物理削除します（保持日数の変更・OFF設定は `DB-TBD-02`）。
   - 通常記録：`events`（配下従属テーブルは `ON DELETE CASCADE` で自動消去）、個別削除された `timeline_items`, `expenses`, `gifts`, `packing_items`, `region_baselines`
   - 未参照マスタ：有効な過去記録から一切参照されていない `places`, `persons`（`is_owner = 0` のみ）, `categories`, `tags`, `media_assets`（物理削除時に対象の `managed` 原本ファイル・サムネイルもディスクから削除）
3. **参照中マスタの自動削除保護**：有効な過去記録（`events.deleted_at IS NULL`）から参照されている **`places`**（`timeline_items.place_id` または `gifts.purchased_place_id` から参照）および **`persons`**（`event_participants.person_id` または `gifts.recipient_person_id` から参照、または `is_owner = 1`）は、30日を経過しても**自動物理削除の対象外として保護**し、ゴミ箱に「参照中のため保護」として保持します。

#### ゴミ箱画面からの手動「完全削除」と警告フロー
- ゴミ箱画面には、ユーザー操作による手動「完全削除」ボタンを提供します。
- **参照中マスタ（`places` / `persons`）の手動完全削除時**：
  1. 削除実行前に Rust 側で影響件数（例：`places` なら参照中の訪問明細件数・お土産購入場所件数、`persons` なら参照中の参加イベント件数・お土産相手件数）を集計し、確認ダイアログで **影響件数** と **「マスタとの紐づけは解除されるが、各記録上に当時の名称（直打ちテキスト）は残存する」** 旨を明示警告する。
  2. ユーザーが承認した場合、同一トランザクション内で以下を実行する。
     - Step 1：参照先レコードのうち `*_raw`（`place_name_raw`, `purchased_place_raw`, `person_name_raw`, `recipient_name_raw`）が `NULL` の行へ、削除対象マスタの `name` / `display_name` を書き戻して直打ちテキストを保全する。
     - Step 2：マスタ行を物理 `DELETE` する（外部キーの `ON DELETE SET NULL` により紐づけIDのみが `NULL` となり、過去イベント本体は破壊されない）。
     - Step 3：影響を受けた `event_id` に対して `rebuild_event_fts` を実行する。
- ※`is_owner = 1` のオーナー行は原則として完全削除不可（別人物へのオーナー切替後のみ削除可）とする。

#### ゴミ箱復元時の部分一意インデックス衝突解決ルール
論理削除後に同名・同一キーの有効レコードを新規作成した状態で、ゴミ箱から旧レコードを復元（`deleted_at = NULL` へ更新）しようとすると、部分一意インデックス（`WHERE deleted_at IS NULL`）と衝突します。対象テーブル別に以下の解決規約を適用します。

| 対象テーブル（衝突キー） | 衝突時の処理規約 |
| :--- | :--- |
| **`categories`**（`name` / `slug`）<br>**`tags`**（`name`） | 復元をエラー通知し、UI 上で **「別名（別スラッグ）へリネームして復元する」** か **「既存マスタと統合する」** かを選択案内する。 |
| **`media_assets`**（`storage_mode = 'managed'` の `content_hash`） | 同一原本ハッシュの有効行が既に存在するため、重複実体を復活させず、**既存有効 `media_assets` への統合（紐づけ付け替え）または復元スキップ**として安全に扱う。 |
| **`persons`**（`is_owner = 1`） | 既に別の有効オーナーが存在するため、復元対象は **`is_owner = 0`（通常人物）へ降格して復元する**旨をユーザーへ明示確認のうえ実行する。 |
| **`region_baselines`**（同一地域キー） | 復元をエラー通知し、UI 上で **「既存のベースラインを維持する」** か **「既存ベースラインの滞在深度・メモを復元対象の値で更新する」** かを選択案内する。 |

#### 物理削除カスケード規約（`ON DELETE` 一覧）

| 親テーブル（物理削除時） | 子テーブル（FKカラム） | `ON DELETE` 挙動 | 設計理由 |
| :--- | :--- | :---: | :--- |
| `events` | `timeline_items`, `event_tags`, `event_participants`, `event_regions`, `expenses`, `gifts`, `packing_items`, `event_media` | **`CASCADE`** | イベント本体に完全従属する明細・紐づけのため、親の完全削除と同時に孤児を残さず一括消去する。 |
| `timeline_items` | `expenses.timeline_item_id`, `event_media.timeline_item_id` | **`SET NULL`** | 訪問明細を削除しても、イベント単位の費用記録や添付メディア本体は親イベント配下に保全する。 |
| `places` | `timeline_items.place_id`, `gifts.purchased_place_id` | **`SET NULL`** | 場所マスタ削除時も過去の訪問・購入履歴本体を保護し、`place_name_raw` / `purchased_place_raw` で名称を維持する。 |
| `persons` | `event_participants.person_id`, `gifts.recipient_person_id` | **`SET NULL`** | 人物マスタ削除時も過去の同行・お土産履歴を保護し、`person_name_raw` / `recipient_name_raw` で名称を維持する。 |
| `categories` | `events.category_id` | **`SET NULL`** | カテゴリ削除時も過去のイベント本体を保護する（未分類扱いへ移行）。 |
| `tags` | `event_tags.tag_id` | **`CASCADE`** | タグ自体の完全削除に伴いタグ付け中間行を解消する。 |
| `media_assets` | `event_media.media_asset_id` | **`CASCADE`** | メディア実体の完全削除に伴い添付紐づけ行を解消する。 |

### 4.3 DB外汎用メディア管理とEXIF原本非破壊設計

- **DB外管理と汎用形式対応**：写真だけでなくチケット控えPDF・レシート画像等の汎用メディアを `media_assets` で一元管理し、バイナリ実体は SQLite 外の `media/` フォルダへ保存します。
  - `storage_mode`：`'managed'`（専用フォルダコピー管理）と `'external'`（外部フォルダ直接参照）の2値。**初期実装（`v0.1.0`）は `'managed'` のみ**を有効とし、`'external'` の移動自動修復等は `DB-TBD-10` へ分離します。
  - `media_type`：`'image'` / `'pdf'` / `'other'`。詳細種別は `mime_type`（例：`image/jpeg`, `image/heic`, `application/pdf`）で保持。
- **相対パス強制（絶対パス保存禁止）**：`rel_path` および `thumb_rel_path` には常にメディアルートからの相対パス（スラッシュ `/` 区切り、例：`originals/ab/ab3f...9c.jpg`）のみを格納し、OS依存の絶対パス（`C:\...`, `/Users/...`）や `..` の保存をアプリ層および SQLite `CHECK` 制約の双方で禁止します。
- **BLAKE3 による重複排除・破損検知**：取り込み時にファイル全体の **BLAKE3 ハッシュ**（64文字小文字hex）を算出し `content_hash` に記録します。
  - 同一ハッシュの有効 `managed` メディアが既に存在する場合は実体コピーを行わず既存 `media_assets.id` を再利用して重複排除します。
  - 整合性チェックやバックアップ検証時にディスク上のファイルから再算出したハッシュと `content_hash` を照合することで、サイレント破損（ビットロット）や欠損を検知します。
- **サムネイル分離管理**：一覧・ダッシュボード表示用の軽量サムネイル（例：WebP）は `thumbs/` 配下に分離生成し、`thumb_rel_path` で管理します。サムネイルは破損・欠損時でも原本から再生成可能です。
- **EXIF 原本非破壊と `COALESCE` 参照規約**：
  - 写真取り込み時に EXIF から抽出した撮影日時・緯度経度は `exif_taken_at_local` / `exif_timezone` / `exif_taken_at_utc` / `exif_lat` / `exif_lon` / `exif_meta` へ保存し、**原本ファイルのバイナリおよび `exif_*` 列は一切書き換えません**。
  - ユーザーがアプリ上で撮影日時ズレや位置情報を補正した場合は、`corrected_taken_at_local` / `corrected_timezone` / `corrected_taken_at_utc` / `corrected_lat` / `corrected_lon` へ記録します。
  - 表示・地図プロット・時系列集計・エクスポート時の有効値は、常に以下の式で参照します。
    ```sql
    COALESCE(corrected_taken_at_utc, exif_taken_at_utc) AS effective_taken_at_utc,
    COALESCE(corrected_lat, exif_lat)                   AS effective_lat,
    COALESCE(corrected_lon, exif_lon)                   AS effective_lon
    ```
- **イベント／明細への紐づけ（`event_media`）**：`event_id` を必須、`timeline_item_id` を任意（NULL許容）とし、`role`（`'cover'`, `'gallery'`, `'ticket'`, `'receipt'`, `'document'`, `'other'`）で用途を識別します。

### 4.4 日本語全文検索設計（FTS5 ＋ LIKE ハイブリッド）

- **仮想テーブル定義**：SQLite 標準組み込みの **FTS5** に **`tokenize='trigram'`** を採用した `search_fts` テーブルを定義します（外部形態素解析辞書を不要とし、日本語・英語・記号混在の任意部分一致検索をゼロ依存で実現）。
- **検索対象カラムの限定**：人間が検索する文章のみを格納します（イベントタイトル、広域エリア、概要・感想・改善点・服装・ニュースメモ、タイムラインのタイトル・場所名・メモ、同行者・お土産相手名、お土産品名、持ち物名、タグ名）。UUID・数値ID・JSONキー名・EXIF機種ダンプ等のノイズは含めません。
- **ハイブリッド検索とページング**：
  - **検索語が3文字以上**：`search_fts` に対して FTS5 `MATCH`（`bm25(search_fts)` による関連度順または日時順）を実行し、`LIMIT / OFFSET`（またはキーセット）ページングで返す。
  - **検索語が1〜2文字**：`trigram` トークナイザは最小3文字単位のため、複数テーブルへ多段 JOIN して `LIKE` するのではなく、**`search_fts` 仮想テーブルの集約テキスト列（`title`, `area_label`, `body_text`, `places_text`, `people_text`, `tags_text`）に対して `LIKE '%query%' ESCAPE '\'` を実行する方式**へ自動フォールバックし、同様に `LIMIT` ページングを適用する。また、全角／半角および英字大小の表記ゆれを吸収するため、`rebuild_event_fts` でのインデックス格納時と検索クエリ発行時の双方で **Rust 側にて Unicode NFKC 正規化・大文字小文字統一** を適用する。
    - **設計理由**：フォールバック先を `search_fts` 集約列へ統一することで、3文字以上（FTS5 `MATCH`）と1〜2文字（`LIKE`）の**検索対象範囲が完全一致**し、多段 JOIN に伴う重複排除や検索対象追加時のクエリ分岐漏れを防いでクエリ構造を大幅に単純化できるため。
  - 複数語（スペース区切り AND 検索）の場合は、3文字以上の語を FTS5 `MATCH` で絞り込んだうえで、1〜2文字の語を同一 `search_fts` 行の集約テキスト列に対する `LIKE` 条件で追加フィルタする。
- **Rust トランザクション内同期（トリガー不採用）**：
  - 複数テーブル（`events`, `timeline_items`, `places`, `persons`, `tags`, `gifts`, `packing_items`）にまたがる文章を1イベント行へ集約するため、複雑な SQLite トリガー群は不採用とします。
  - 代わりに、イベントまたは関連レコードの追加・更新・論理削除・復元を行うすべての書き込みコマンドにおいて、**同一トランザクション内で Rust 共通関数 `rebuild_event_fts(tx, event_id)` を呼び出し**、対象 `event_id` の `search_fts` 行を削除→NFKC正規化・大文字小文字統一を施した最新集約テキストで再挿入（イベントが論理削除済みなら削除のみ）します。
  - マスタ名称（`places.name`, `persons.display_name`, `tags.name`）を変更した場合は、影響を受ける有効イベント一覧を同一トランザクション内で取得して `rebuild_event_fts` を実行します。
- **手動全再構築**：設定画面に「検索インデックス全再構築（`rebuild_all_fts`）」機能を備え、インポート後や将来の検索対象追加時にも一括再生成できるようにします。

### 4.5 ログ出力規約

- アプリの動作ログ・警告・エラー・主要データ操作ログ（マイグレーション開始/完了、ゴミ箱スイープ件数、エクスポート/インポート結果等）は **SQLite DB 内へは格納しません**（DB肥大化・書き込みロック競合・障害時のログ喪失を防止）。
- DB外の **`logs/` フォルダ**（`dev/`・`release/` それぞれ独立）へ **構造化 JSONL 形式（1行1JSON）＋日次／サイズ上限による自動ローテーション** で出力します。
- プライバシー配慮として、ログメッセージ内へイベント感想本文やメモ全文、暗号化鍵・パスフレーズ等の機微情報は出力せず、イベントID・テーブル名・処理件数・エラーコード等の運用情報に限定します。

---

## 5. ER図および全テーブル詳細定義（`TBD-01`）

### 5.1 ER図

PDF出力時の視認性と文字の重なり防止のため、主要エンティティ間のリレーションを **①コア記録・場所・タグ系**、**②人物・同行・お土産系**、**③地域・費用・持ち物・メディア系** の3枚に整理して記載します（各外部キーの `ON DELETE` 挙動は `4.2` を参照）。

#### ① コア記録・場所・タグ系 ER図

```mermaid
erDiagram
    direction LR
    places {
        text id PK
        text name
    }
    categories {
        text id PK
        text name
        text default_modules
    }
    tags {
        text id PK
        text name
    }
    events {
        text id PK
        text category_id FK
        text record_status
        text title
    }
    timeline_items {
        text id PK
        text event_id FK
        text place_id FK
        text item_type
    }
    event_tags {
        text event_id PK,FK
        text tag_id PK,FK
    }

    categories ||--o{ events : "分類"
    events ||--o{ timeline_items : "明細"
    places ||--o{ timeline_items : "場所"
    events ||--o{ event_tags : "タグ"
    tags ||--o{ event_tags : "参照"
```

#### ② 人物・同行・お土産系 ER図

```mermaid
erDiagram
    events {
        text id PK
        text title
    }
    persons {
        text id PK
        integer is_owner
        text display_name
        text birth_date
    }
    places {
        text id PK
        text name
    }
    event_participants {
        text id PK
        text event_id FK
        text person_id FK
        text person_name_raw
    }
    gifts {
        text id PK
        text event_id FK
        text recipient_person_id FK
        text purchased_place_id FK
        text item_name
    }

    events ||--o{ event_participants : "同行"
    persons ||--o{ event_participants : "人物"
    events ||--o{ gifts : "お土産"
    persons ||--o{ gifts : "相手"
    places ||--o{ gifts : "購入先"
```

#### ③ 地域・費用・持ち物・メディア系 ER図

```mermaid
erDiagram
    events {
        text id PK
        text title
    }
    event_regions {
        text id PK
        text event_id FK
        text country_code
        text pref_code
        integer stay_depth
    }
    packing_items {
        text id PK
        text event_id FK
        text item_name
    }
    timeline_items {
        text id PK
        text event_id FK
        text item_type
    }
    media_assets {
        text id PK
        text storage_mode
        text media_type
        text content_hash
    }
    expenses {
        text id PK
        text event_id FK
        text timeline_item_id FK
        real amount
    }
    event_media {
        text id PK
        text event_id FK
        text timeline_item_id FK
        text media_asset_id FK
        text role
    }

    events ||--o{ event_regions : "訪問地域"
    events ||--o{ packing_items : "持ち物"
    events ||--o{ timeline_items : "明細"
    events ||--o{ expenses : "費用"
    timeline_items ||--o{ expenses : "明細費"
    events ||--o{ event_media : "添付"
    timeline_items ||--o{ event_media : "明細添付"
    media_assets ||--o{ event_media : "実体"
```

> [!NOTE]
> 上記ER図に含まれない独立系テーブルとして、`region_baselines`（経県値の手動ベースライン）、`weather_cache`（座標丸め＋日付キーの独立キャッシュ）、`search_fts`（イベント単位集約のFTS5仮想テーブル）、`schema_migrations`・`app_meta`（システム管理テーブル）が存在します。

---

### 5.2 全テーブル一覧サマリー

全19オブジェクト（通常データ・キャッシュ系16テーブル ＋ FTS5仮想テーブル1 ＋ システム管理2テーブル）と参照用静的コード表の位置づけを以下に整理します。

| 分類 | No. | 物理名 | 論理名 | `STRICT` | 論理削除 | JSON出力 | 主な役割 |
| :--- | :---: | :--- | :--- | :---: | :---: | :---: | :--- |
| コア記録 | 1 | `categories` | カテゴリマスタ | ○ | ○ | 対象 | イベント分類・初期ONモジュール定義 |
| コア記録 | 2 | `events` | イベント記録 | ○ | ○ | 対象 | 全出来事の親記録（2段階入力・主観スコア・総額・代表気象スナップショット） |
| コア記録 | 3 | `timeline_items` | タイムライン明細 | ○ | ○ | 対象 | 訪問・宿泊・移動・メモの時系列明細（0..N） |
| コア記録 | 4 | `tags` | タグマスタ | ○ | ○ | 対象 | 横断分類用自由タグ |
| コア記録 | 5 | `event_tags` | イベント×タグ | ○ | － | 対象 | イベントとタグの多対多紐づけ |
| 共通マスタ | 6 | `persons` | 人物マスタ | ○ | ○ | 対象 | オーナー・同行者・お土産相手の統合マスタ |
| 共通マスタ | 7 | `event_participants` | イベント同行者 | ○ | － | 対象 | イベントへの同行者紐づけ（直打ち残存対応） |
| 共通マスタ | 8 | `places` | 場所マスタ | ○ | ○ | 対象 | 物理スポット・座標・マスク半径・施設スペック |
| 拡張・地域 | 9 | `event_regions` | イベント訪問地域 | ○ | － | 対象 | 県跨ぎ・海外エリア紐づけと滞在深度 |
| 拡張・地域 | 10 | `region_baselines` | 経県値手動ベースライン | ○ | ○ | 対象 | 記録外（過去居住歴等）の最低滞在深度設定 |
| 拡張・地域 | 11 | `expenses` | 費用明細 | ○ | ○ | 対象 | 費目別の支出明細（イベント／タイムライン紐づけ） |
| 拡張・地域 | 12 | `gifts` | お土産メモ | ○ | ○ | 対象 | 渡した／もらったお土産と人物・場所紐づけ |
| 拡張・地域 | 13 | `packing_items` | 持ち物リスト | ○ | ○ | 対象 | 持参物・役立ち度の振り返り明細 |
| キャッシュ | 14 | `weather_cache` | 過去天気キャッシュ | ○ | － | **除外** | Open-Meteo等の純粋な外部APIレスポンスキャッシュ（イベント確定値は `events` へ保存） |
| メディア | 15 | `media_assets` | 汎用メディアマスタ | ○ | ○ | 対象 | DB外ファイルメタ・BLAKE3・EXIF非破壊補正 |
| メディア | 16 | `event_media` | イベント×メディア | ○ | － | 対象 | イベント／明細へのメディア添付と用途ロール |
| 仮想検索 | 17 | `search_fts` | 全文検索インデックス | －(FTS5) | － | **除外** | 日本語全文検索用 FTS5 `trigram` 仮想テーブル |
| 管理 | 18 | `schema_migrations` | マイグレーション履歴 | ○ | － | **除外** | 適用済みスキーマバージョン・SQLチェックサム |
| 管理 | 19 | `app_meta` | DBメタ情報 | ○ | － | **除外** | DB個体UUID・データライン版数・スイープ履歴等 |
| 静的参照 | － | （静的同梱コード表） | 国・都道府県・市区町村 | － | － | 対象外 | ISO 3166-1 / JIS 2桁 / 総務省5桁（`DB-TBD-03` 解決済・`5.6` 参照） |

---

### 5.3 コア記録テーブル群

#### 1. `categories`（カテゴリマスタ）
| カラム名 | 型 | NULL | 既定値・制約 | 説明 |
| :--- | :--- | :---: | :--- | :--- |
| `id` | `TEXT` |不可 | `PRIMARY KEY` | UUIDv7（36文字小文字） |
| `name` | `TEXT` | 不可 | `length(trim(name)) > 0` | カテゴリ表示名（例：「旅行」「映画」「デート」） |
| `slug` | `TEXT` | 不可 | `length(trim(slug)) > 0` | 識別スラッグ（例：`travel`, `movie`） |
| `color_hex` | `TEXT` | 可 | `NULL` | 表示色（`#RRGGBB` 形式） |
| `icon` | `TEXT` | 可 | `NULL` | アイコン識別子 |
| `default_modules` | `TEXT` | 不可 | `'[]'`, `json_valid` & `array` | カテゴリ選択時の初期ON拡張モジュール配列 |
| `sort_order` | `INTEGER` | 不可 | `0` | UI表示順 |
| `is_system` | `INTEGER` | 不可 | `0`, `IN (0, 1)` | システム既定プリセットフラグ |
| `created_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 作成日時 |
| `updated_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 更新日時 |
| `deleted_at` | `TEXT` | 可 | `NULL` | 論理削除日時 |

- **主要インデックス**：`uq_categories_slug (slug) WHERE deleted_at IS NULL`、`uq_categories_name (name) WHERE deleted_at IS NULL`

#### 2. `events`（イベント記録）
| カラム名 | 型 | NULL | 既定値・制約 | 説明 |
| :--- | :--- | :---: | :--- | :--- |
| `id` | `TEXT` | 不可 | `PRIMARY KEY` | UUIDv7 |
| `record_status` | `TEXT` | 不可 | `'inbox'`, `IN ('inbox', 'completed')` | 2段階入力ステータス |
| `title` | `TEXT` | 不可 | `length(trim(title)) > 0` | イベントタイトル |
| `category_id` | `TEXT` | 可 | `FK -> categories(id) ON DELETE SET NULL` | カテゴリID |
| `start_at_local` | `TEXT` | 可 | `NULL` | 開始現地壁時計時刻（精度対応形式） |
| `start_precision` | `TEXT` | 不可 | `'date'`, 5段階 `CHECK` | `'year'` / `'season'` / `'month'` / `'date'` / `'datetime'` |
| `end_at_local` | `TEXT` | 可 | `NULL` | 終了現地壁時計時刻 |
| `end_precision` | `TEXT` | 可 | `NULL`, 5段階 `CHECK` | 終了日時精度 |
| `timezone` | `TEXT` | 不可 | `'Asia/Tokyo'` | IANA タイムゾーン名 |
| `start_at_utc` | `TEXT` | 可 | `NULL` | ソート用UTC開始日時（Rust自動算出） |
| `end_at_utc` | `TEXT` | 可 | `NULL` | ソート用UTC終了日時（Rust自動算出） |
| `area_label` | `TEXT` | 可 | `NULL` | 表示用の自由表記広域エリア |
| `overall_rating` | `REAL` | 可 | `1.0 <= v <= 5.0` | 総合満足度 |
| `valence` | `REAL` | 可 | `-1.0 <= v <= 1.0` | 2軸スコア：心理的な快不快 |
| `energy` | `REAL` | 可 | `-1.0 <= v <= 1.0` | 2軸スコア：心身のエネルギー高低 |
| `mood_label` | `TEXT` | 可 | `NULL` | 気分・状態ラベル |
| `cost_mode` | `TEXT` | 不可 | `'manual'`, `IN ('manual', 'sum_expenses')` | 総額算出モード |
| `total_cost` | `REAL` | 可 | `>= 0` | 総費用（`sum_expenses`時は明細合計を同期保持） |
| `currency` | `TEXT` | 不可 | `'JPY'` | 主通貨コード（ISO 4217） |
| `total_cost_jpy` | `REAL` | 可 | `>= 0` | 外貨イベントの横断円集計用（`currency = 'JPY'` 時は `NULL` または同額） |
| `distance_km` | `REAL` | 可 | `>= 0` | 総移動距離（km） |
| `steps` | `INTEGER` | 可 | `>= 0` | 歩数 |
| `weather_summary` | `TEXT` | 可 | `NULL` | 天気メモ・手動上書き要約 |
| `weather_code` | `INTEGER` | 可 | `NULL` | 代表気象スナップショット：WMO 天気コード |
| `temp_max_c` | `REAL` | 可 | `NULL` | 代表気象スナップショット：最高気温（℃） |
| `temp_min_c` | `REAL` | 可 | `NULL` | 代表気象スナップショット：最低気温（℃） |
| `temp_mean_c` | `REAL` | 可 | `NULL` | 代表気象スナップショット：平均気温（℃） |
| `precipitation_mm` | `REAL` | 可 | `>= 0` | 代表気象スナップショット：降水量（mm） |
| `outfit_memo` | `TEXT` | 可 | `NULL` | 服装メモ |
| `news_memo` | `TEXT` | 可 | `NULL` | 当時の主なニュースメモ |
| `summary` | `TEXT` | 可 | `NULL` | 一言メモ・概要 |
| `review_memo` | `TEXT` | 可 | `NULL` | 感想・振り返り本文 |
| `next_action_memo` | `TEXT` | 可 | `NULL` | 次回計画への改善点・引き継ぎメモ |
| `enabled_modules` | `TEXT` | 不可 | `'[]'`, `json_valid` & `array` | 有効な拡張モジュール配列（非破壊トグル） |
| `custom_attrs` | `TEXT` | 可 | `json_valid` & `object` | ジャンル固有追加評価軸等のJSON拡張枠 |
| `created_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 作成日時 |
| `updated_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 更新日時 |
| `deleted_at` | `TEXT` | 可 | `NULL` | 論理削除日時 |

- **テーブル制約**：`CHECK (end_at_local IS NULL OR end_precision IS NOT NULL)`（終了現地日時設定時の終了精度 `NULL` 禁止）、`CHECK (start_at_utc IS NULL OR end_at_utc IS NULL OR start_at_utc <= end_at_utc)`（開始・終了 UTC 逆転禁止）
- **主要インデックス**：`idx_events_start_utc (start_at_utc DESC) WHERE deleted_at IS NULL`、`idx_events_status_start (record_status, start_at_utc DESC) WHERE deleted_at IS NULL`、`idx_events_category (category_id) WHERE deleted_at IS NULL`、`idx_events_deleted_at (deleted_at) WHERE deleted_at IS NOT NULL`
- **注記**：代表気象スナップショット5列は標準 JSON エクスポート対象に含める。将来、複数日旅行の日別詳細天気が必要になった場合は Forward-only マイグレーションで `event_weather` テーブルを非破壊追加する（`3.9` 参照）。

#### 3. `timeline_items`（タイムライン／訪問明細）
| カラム名 | 型 | NULL | 既定値・制約 | 説明 |
| :--- | :--- | :---: | :--- | :--- |
| `id` | `TEXT` | 不可 | `PRIMARY KEY` | UUIDv7 |
| `event_id` | `TEXT` | 不可 | `FK -> events(id) ON DELETE CASCADE` | 親イベントID |
| `item_type` | `TEXT` | 不可 | `IN ('visit', 'lodging', 'transport', 'memo')` | 明細種別 |
| `title` | `TEXT` | 不可 | `length(trim(title)) > 0` | 明細タイトル |
| `place_id` | `TEXT` | 可 | `FK -> places(id) ON DELETE SET NULL` | 場所マスタ参照（ハイブリッド・任意） |
| `place_name_raw` | `TEXT` | 可 | `NULL` | 直打ち場所名・訪問当時の名称スナップショット |
| `start_at_local` | `TEXT` | 可 | `NULL` | 開始現地壁時計時刻 |
| `start_precision` | `TEXT` | 不可 | `'datetime'`, 5段階 `CHECK` | 開始日時精度 |
| `end_at_local` | `TEXT` | 可 | `NULL` | 終了現地壁時計時刻 |
| `end_precision` | `TEXT` | 可 | `NULL`, 5段階 `CHECK` | 終了日時精度 |
| `timezone` | `TEXT` | 不可 | `'Asia/Tokyo'` | IANA タイムゾーン名 |
| `start_at_utc` | `TEXT` | 可 | `NULL` | ソート用UTC開始日時（Rust自動算出） |
| `end_at_utc` | `TEXT` | 可 | `NULL` | ソート用UTC終了日時（Rust自動算出） |
| `sort_order` | `INTEGER` | 不可 | `0` | タイムスケジュール手動並び順 |
| `transport_mode` | `TEXT` | 可 | `NULL` | 交通手段（新幹線・飛行機・車・徒歩 等） |
| `is_reserved` | `INTEGER` | 可 | `IN (0, 1)` | 事前予約有無 |
| `wait_minutes` | `INTEGER` | 可 | `>= 0` | 待ち時間（分） |
| `distance_km` | `REAL` | 可 | `>= 0` | 区間移動距離（km） |
| `item_rating` | `REAL` | 可 | `1.0 <= v <= 5.0` | 明細単位の評価（任意） |
| `stay_depth` | `INTEGER` | 可 | `0 <= v <= 5` | 明細由来の滞在深度（未指定時は `item_type` 既定） |
| `memo` | `TEXT` | 可 | `NULL` | 明細メモ・体験記 |
| `custom_attrs` | `TEXT` | 可 | `json_valid` & `object` | 便名・座席・宿泊チェック結果等のJSON拡張枠 |
| `created_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 作成日時 |
| `updated_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 更新日時 |
| `deleted_at` | `TEXT` | 可 | `NULL` | 論理削除日時 |

- **テーブル制約**：`CHECK (end_at_local IS NULL OR end_precision IS NOT NULL)`（終了現地日時設定時の終了精度 `NULL` 禁止）、`CHECK (start_at_utc IS NULL OR end_at_utc IS NULL OR start_at_utc <= end_at_utc)`（開始・終了 UTC 逆転禁止）
- **主要インデックス**：`idx_timeline_event_order (event_id, start_at_utc, sort_order) WHERE deleted_at IS NULL`、`idx_timeline_place (place_id) WHERE place_id IS NOT NULL AND deleted_at IS NULL`、`idx_timeline_deleted_at (deleted_at) WHERE deleted_at IS NOT NULL`

#### 4. `tags`（タグマスタ）
| カラム名 | 型 | NULL | 既定値・制約 | 説明 |
| :--- | :--- | :---: | :--- | :--- |
| `id` | `TEXT` | 不可 | `PRIMARY KEY` | UUIDv7 |
| `name` | `TEXT` | 不可 | `length(trim(name)) > 0` | タグ名 |
| `color_hex` | `TEXT` | 可 | `NULL` | 表示色（`#RRGGBB`） |
| `created_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 作成日時 |
| `updated_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 更新日時 |
| `deleted_at` | `TEXT` | 可 | `NULL` | 論理削除日時 |

- **主要インデックス**：`uq_tags_name (name) WHERE deleted_at IS NULL`

#### 5. `event_tags`（イベント×タグ紐づけ）
| カラム名 | 型 | NULL | 既定値・制約 | 説明 |
| :--- | :--- | :---: | :--- | :--- |
| `event_id` | `TEXT` | 不可 | `PK`, `FK -> events(id) ON DELETE CASCADE` | イベントID |
| `tag_id` | `TEXT` | 不可 | `PK`, `FK -> tags(id) ON DELETE CASCADE` | タグID |
| `created_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 付与日時 |

- **主要インデックス**：`idx_event_tags_tag (tag_id)`

---

### 5.4 共通マスタテーブル群

#### 6. `persons`（人物マスタ：オーナー＋同行者＋お土産相手統合）
| カラム名 | 型 | NULL | 既定値・制約 | 説明 |
| :--- | :--- | :---: | :--- | :--- |
| `id` | `TEXT` | 不可 | `PRIMARY KEY` | UUIDv7 |
| `is_owner` | `INTEGER` | 不可 | `0`, `IN (0, 1)` | オーナー（自分自身）識別フラグ |
| `display_name` | `TEXT` | 不可 | `length(trim(display_name)) > 0` | 表示名（唯一の必須入力項目） |
| `nickname` | `TEXT` | 可 | `NULL` | ニックネーム |
| `relationship` | `TEXT` | 可 | `NULL` | 関係性（家族・友人・同僚 等） |
| `birth_date` | `TEXT` | 可 | `NULL` | 生年月日（`YYYY-MM-DD`、オーナーは当時年齢算出に使用） |
| `likes` | `TEXT` | 可 | `NULL` | 好きなもの |
| `dislikes` | `TEXT` | 可 | `NULL` | 苦手なもの |
| `allergies` | `TEXT` | 可 | `NULL` | アレルギー |
| `dietary_restrictions` | `TEXT` | 可 | `NULL` | 食事制限 |
| `clothing_size` | `TEXT` | 可 | `NULL` | 服・靴サイズメモ |
| `memo` | `TEXT` | 可 | `NULL` | 自由メモ |
| `custom_attrs` | `TEXT` | 可 | `json_valid` & `object` | 軽量拡張属性（住所・電話・メール・金融情報は非保持） |
| `created_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 作成日時 |
| `updated_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 更新日時 |
| `deleted_at` | `TEXT` | 可 | `NULL` | 論理削除日時 |

- **主要インデックス**：`uq_persons_single_owner (is_owner) WHERE is_owner = 1 AND deleted_at IS NULL`（有効オーナー1名保証）、`idx_persons_deleted_at (deleted_at) WHERE deleted_at IS NOT NULL`

#### 7. `event_participants`（イベント同行者紐づけ）
| カラム名 | 型 | NULL | 既定値・制約 | 説明 |
| :--- | :--- | :---: | :--- | :--- |
| `id` | `TEXT` | 不可 | `PRIMARY KEY` | UUIDv7 |
| `event_id` | `TEXT` | 不可 | `FK -> events(id) ON DELETE CASCADE` | イベントID |
| `person_id` | `TEXT` | 可 | `FK -> persons(id) ON DELETE SET NULL` | 人物マスタID（マスタ完全削除時は `NULL` 化） |
| `person_name_raw` | `TEXT` | 可 | `NULL` | 参加当時の表示名スナップショット／直打ち名 |
| `role` | `TEXT` | 可 | `NULL` | 役割メモ（同行者・幹事・運転等） |
| `created_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 登録日時 |

- **テーブル制約**：`CHECK (person_id IS NOT NULL OR (person_name_raw IS NOT NULL AND length(trim(person_name_raw)) > 0))`
- **主要インデックス**：`uq_event_participants_pair (event_id, person_id) WHERE person_id IS NOT NULL`、`idx_event_participants_person (person_id) WHERE person_id IS NOT NULL`

#### 8. `places`（場所マスタ）
| カラム名 | 型 | NULL | 既定値・制約 | 説明 |
| :--- | :--- | :---: | :--- | :--- |
| `id` | `TEXT` | 不可 | `PRIMARY KEY` | UUIDv7 |
| `name` | `TEXT` | 不可 | `length(trim(name)) > 0` | 場所・施設名 |
| `place_type` | `TEXT` | 可 | `NULL` | 種別（`lodging` / `restaurant` / `sightseeing` / `cinema` / `venue` / `home` / `workplace` 等） |
| `country_code` | `TEXT` | 不可 | `'JP'` | 国コード（ISO 3166-1 alpha-2） |
| `pref_code` | `TEXT` | 可 | `NULL` | JIS 2桁都道府県コード（国内のみ） |
| `mncpl_code` | `TEXT` | 可 | `NULL` | 総務省5桁市区町村コード（初期任意） |
| `address_display` | `TEXT` | 可 | `NULL` | 施設所在地・エリア補助表記 |
| `latitude` | `REAL` | 可 | `-90.0 <= v <= 90.0` | 緯度（WGS84） |
| `longitude` | `REAL` | 可 | `-180.0 <= v <= 180.0` | 経度（WGS84） |
| `privacy_radius_m` | `INTEGER` | 不可 | `0`, `>= 0` | プライバシーマスク半径（m、自宅・職場等の保護用） |
| `url` | `TEXT` | 可 | `NULL` | 公式サイト・参考URL |
| `place_specs` | `TEXT` | 可 | `json_valid` & `object` | 施設スペックJSON（宿泊設備・映画館仕様等） |
| `memo` | `TEXT` | 可 | `NULL` | 場所メモ |
| `created_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 作成日時 |
| `updated_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 更新日時 |
| `deleted_at` | `TEXT` | 可 | `NULL` | 論理削除日時 |

- **主要インデックス**：`idx_places_region (country_code, pref_code, mncpl_code) WHERE deleted_at IS NULL`、`idx_places_type (place_type) WHERE deleted_at IS NULL`、`idx_places_deleted_at (deleted_at) WHERE deleted_at IS NOT NULL`

---

### 5.5 拡張モジュール・地域・キャッシュテーブル群

#### 9. `event_regions`（イベント訪問地域：県跨ぎ・海外対応）
| カラム名 | 型 | NULL | 既定値・制約 | 説明 |
| :--- | :--- | :---: | :--- | :--- |
| `id` | `TEXT` | 不可 | `PRIMARY KEY` | UUIDv7 |
| `event_id` | `TEXT` | 不可 | `FK -> events(id) ON DELETE CASCADE` | 親イベントID |
| `country_code` | `TEXT` | 不可 | `'JP'` | 国コード（ISO 3166-1 alpha-2） |
| `pref_code` | `TEXT` | 可 | `NULL` | JIS 2桁都道府県コード（国内のみ） |
| `mncpl_code` | `TEXT` | 可 | `NULL` | 総務省5桁市区町村コード（初期任意） |
| `subdivision_label` | `TEXT` | 可 | `NULL` | 海外の州・都市名等補助表記 |
| `stay_depth` | `INTEGER` | 不可 | `3`, `0 <= v <= 5` | 6段階滞在深度（`0`未踏〜`5`居住） |
| `is_primary` | `INTEGER` | 不可 | `0`, `IN (0, 1)` | 主訪問地フラグ |
| `created_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 作成日時 |
| `updated_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 更新日時 |

- **主要インデックス**：`idx_event_regions_event (event_id)`、`idx_event_regions_code (country_code, pref_code, mncpl_code)`、`uq_event_regions_target (event_id, country_code, COALESCE(pref_code, ''), COALESCE(mncpl_code, ''), COALESCE(subdivision_label, ''))`

#### 10. `region_baselines`（経県値 手動ベースライン）
| カラム名 | 型 | NULL | 既定値・制約 | 説明 |
| :--- | :--- | :---: | :--- | :--- |
| `id` | `TEXT` | 不可 | `PRIMARY KEY` | UUIDv7 |
| `country_code` | `TEXT` | 不可 | `'JP'` | 国コード（ISO 3166-1 alpha-2） |
| `pref_code` | `TEXT` | 可 | `NULL` | JIS 2桁都道府県コード |
| `mncpl_code` | `TEXT` | 可 | `NULL` | 総務省5桁市区町村コード（初期任意） |
| `subdivision_label` | `TEXT` | 可 | `NULL` | 海外の州・都市名等補助表記 |
| `stay_depth` | `INTEGER` | 不可 | `0 <= v <= 5` | 手動ベースライン滞在深度（`0`〜`5`、下限値） |
| `note` | `TEXT` | 可 | `NULL` | 根拠メモ（例：「大学時代居住」「幼少期宿泊」） |
| `created_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 作成日時 |
| `updated_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 更新日時 |
| `deleted_at` | `TEXT` | 可 | `NULL` | 論理削除日時 |

- **主要インデックス**：`uq_region_baselines_area (country_code, COALESCE(pref_code, ''), COALESCE(mncpl_code, ''), COALESCE(subdivision_label, '')) WHERE deleted_at IS NULL`

#### 11. `expenses`（費用明細）
| カラム名 | 型 | NULL | 既定値・制約 | 説明 |
| :--- | :--- | :---: | :--- | :--- |
| `id` | `TEXT` | 不可 | `PRIMARY KEY` | UUIDv7 |
| `event_id` | `TEXT` | 不可 | `FK -> events(id) ON DELETE CASCADE` | 親イベントID |
| `timeline_item_id` | `TEXT` | 可 | `FK -> timeline_items(id) ON DELETE SET NULL` | 紐づけ先タイムライン明細（任意） |
| `expense_category` | `TEXT` | 不可 | 非空文字 `CHECK` | 費目（`transport` / `lodging` / `food` / `ticket` / `souvenir` / `other` 等） |
| `title` | `TEXT` | 不可 | `length(trim(title)) > 0` | 支出項目名 |
| `amount` | `REAL` | 不可 | `>= 0` | 支払金額 |
| `currency` | `TEXT` | 不可 | `'JPY'` | 通貨コード（ISO 4217） |
| `amount_jpy` | `REAL` | 可 | `>= 0` | 円換算額（外貨横断集計用、JPY時は任意） |
| `paid_at_local` | `TEXT` | 可 | `NULL` | 支払現地日時（任意） |
| `payment_method` | `TEXT` | 可 | `NULL` | 支払手段ラベル（現金・IC等、カード番号等は非保持） |
| `memo` | `TEXT` | 可 | `NULL` | 備考 |
| `created_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 作成日時 |
| `updated_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 更新日時 |
| `deleted_at` | `TEXT` | 可 | `NULL` | 論理削除日時 |

- **主要インデックス**：`idx_expenses_event (event_id) WHERE deleted_at IS NULL`、`idx_expenses_timeline (timeline_item_id) WHERE timeline_item_id IS NOT NULL AND deleted_at IS NULL`

#### 12. `gifts`（お土産・贈り物メモ）
| カラム名 | 型 | NULL | 既定値・制約 | 説明 |
| :--- | :--- | :---: | :--- | :--- |
| `id` | `TEXT` | 不可 | `PRIMARY KEY` | UUIDv7 |
| `event_id` | `TEXT` | 不可 | `FK -> events(id) ON DELETE CASCADE` | 親イベントID |
| `recipient_person_id` | `TEXT` | 可 | `FK -> persons(id) ON DELETE SET NULL` | 相手人物ID（マスタ完全削除時は `NULL` 化） |
| `recipient_name_raw` | `TEXT` | 可 | `NULL` | 相手直打ち名・スナップショット |
| `item_name` | `TEXT` | 不可 | `length(trim(item_name)) > 0` | お土産・品名 |
| `direction` | `TEXT` | 不可 | `'given'`, `IN ('given', 'received', 'self')` | 区分（渡した／もらった／自分用） |
| `quantity` | `INTEGER` | 不可 | `1`, `>= 1` | 個数 |
| `cost` | `REAL` | 可 | `>= 0` | 参考金額 |
| `currency` | `TEXT` | 不可 | `'JPY'` | 通貨コード |
| `cost_jpy` | `REAL` | 可 | `>= 0` | お土産外貨の円換算額（`currency = 'JPY'` 時は `NULL` または同額） |
| `purchased_place_id` | `TEXT` | 可 | `FK -> places(id) ON DELETE SET NULL` | 購入場所マスタ参照（任意） |
| `purchased_place_raw` | `TEXT` | 可 | `NULL` | 購入場所直打ち名・スナップショット |
| `reaction_memo` | `TEXT` | 可 | `NULL` | 相手の反応・メモ |
| `created_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 作成日時 |
| `updated_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 更新日時 |
| `deleted_at` | `TEXT` | 可 | `NULL` | 論理削除日時 |

- **主要インデックス**：`idx_gifts_event (event_id) WHERE deleted_at IS NULL`、`idx_gifts_recipient (recipient_person_id) WHERE recipient_person_id IS NOT NULL AND deleted_at IS NULL`、`idx_gifts_place (purchased_place_id) WHERE purchased_place_id IS NOT NULL AND deleted_at IS NULL`

#### 13. `packing_items`（持ち物リスト・振り返り）
| カラム名 | 型 | NULL | 既定値・制約 | 説明 |
| :--- | :--- | :---: | :--- | :--- |
| `id` | `TEXT` | 不可 | `PRIMARY KEY` | UUIDv7 |
| `event_id` | `TEXT` | 不可 | `FK -> events(id) ON DELETE CASCADE` | 親イベントID |
| `item_name` | `TEXT` | 不可 | `length(trim(item_name)) > 0` | 持ち物名 |
| `category` | `TEXT` | 可 | `NULL` | 分類（衣類・ガジェット・衛生用品 等） |
| `quantity` | `INTEGER` | 不可 | `1`, `>= 1` | 数量 |
| `brought` | `INTEGER` | 不可 | `1`, `IN (0, 1)` | 持参フラグ（`1`:持参、`0`:忘れた／現地調達） |
| `usefulness` | `TEXT` | 可 | `IN ('essential', 'useful', 'unused', 'missing')` | 振り返り評価 |
| `sort_order` | `INTEGER` | 不可 | `0` | 表示順 |
| `memo` | `TEXT` | 可 | `NULL` | 備考 |
| `created_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 作成日時 |
| `updated_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 更新日時 |
| `deleted_at` | `TEXT` | 可 | `NULL` | 論理削除日時 |

- **主要インデックス**：`idx_packing_event (event_id, sort_order) WHERE deleted_at IS NULL`

#### 14. `weather_cache`（過去天気ローカルキャッシュ）
| カラム名 | 型 | NULL | 既定値・制約 | 説明 |
| :--- | :--- | :---: | :--- | :--- |
| `id` | `TEXT` | 不可 | `PRIMARY KEY` | UUIDv7 |
| `provider` | `TEXT` | 不可 | `'open-meteo'` | 取得元プロバイダ名（API差し替え抽象化） |
| `lat_rounded` | `REAL` | 不可 | `-90.0 <= v <= 90.0` | プライバシー配慮のため粗く丸めた緯度（小数2位等） |
| `lon_rounded` | `REAL` | 不可 | `-180.0 <= v <= 180.0` | プライバシー配慮のため粗く丸めた経度 |
| `target_date` | `TEXT` | 不可 | `YYYY-MM-DD` | 対象現地日付 |
| `timezone` | `TEXT` | 不可 | `'Asia/Tokyo'` | IANA タイムゾーン名 |
| `weather_code` | `INTEGER` | 可 | `NULL` | WMO 天気コード |
| `temp_max_c` | `REAL` | 可 | `NULL` | 最高気温（℃） |
| `temp_min_c` | `REAL` | 可 | `NULL` | 最低気温（℃） |
| `temp_mean_c` | `REAL` | 可 | `NULL` | 平均気温（℃） |
| `precipitation_mm` | `REAL` | 可 | `>= 0` | 降水量（mm） |
| `raw_payload` | `TEXT` | 可 | `json_valid` | APIレスポンス要約JSON |
| `fetched_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 取得日時 |
| `expires_at` | `TEXT` | 可 | `NULL` | 再取得目安（確定過去日は `NULL`＝無期限） |

- **主要インデックス**：`uq_weather_cache_key (provider, lat_rounded, lon_rounded, target_date, timezone)`
- **役割境界**：本テーブルは純粋な外部 API レスポンスキャッシュに専念させ、標準 JSON 出力対象外とする。イベントへ確定適用した代表気象数値は `events` 側のスナップショット5列へ保存して標準 JSON へ含める（将来の日別詳細天気は Forward-only マイグレーションで `event_weather` を追加想定）。

---

### 5.6 メディア・検索・システム管理テーブル群

#### 15. `media_assets`（DB外汎用メディアマスタ）
| カラム名 | 型 | NULL | 既定値・制約 | 説明 |
| :--- | :--- | :---: | :--- | :--- |
| `id` | `TEXT` | 不可 | `PRIMARY KEY` | UUIDv7 |
| `storage_mode` | `TEXT` | 不可 | `'managed'`, `IN ('managed', 'external')` | 保管モード（初期実装は `'managed'` のみ） |
| `media_type` | `TEXT` | 不可 | `IN ('image', 'pdf', 'other')` | メディア大分類 |
| `mime_type` | `TEXT` | 不可 | `length(trim(mime_type)) > 0` | MIMEタイプ（例：`image/jpeg`, `application/pdf`） |
| `original_filename` | `TEXT` | 不可 | `length(trim(original_filename)) > 0` | 取り込み元ファイル名 |
| `rel_path` | `TEXT` | 不可 | 相対パス強制 `CHECK` | メディアルートからの相対パス（絶対パス禁止） |
| `thumb_rel_path` | `TEXT` | 可 | 相対パス強制 `CHECK` | 分離管理サムネイルの相対パス |
| `byte_size` | `INTEGER` | 不可 | `>= 0` | ファイルサイズ（バイト） |
| `content_hash` | `TEXT` | 不可 | `length(content_hash) = 64` | BLAKE3 ハッシュ（小文字hex・重複排除/破損検知） |
| `width` | `INTEGER` | 可 | `> 0` | 画像幅（px） |
| `height` | `INTEGER` | 可 | `> 0` | 画像高さ（px） |
| `exif_taken_at_local` | `TEXT` | 可 | `NULL` | EXIF原本：撮影現地日時（書換禁止） |
| `exif_timezone` | `TEXT` | 可 | `NULL` | EXIF原本：撮影TZ |
| `exif_taken_at_utc` | `TEXT` | 可 | `NULL` | EXIF原本：撮影UTC日時 |
| `exif_lat` | `REAL` | 可 | `-90.0 <= v <= 90.0` | EXIF原本：緯度 |
| `exif_lon` | `REAL` | 可 | `-180.0 <= v <= 180.0` | EXIF原本：経度 |
| `exif_meta` | `TEXT` | 可 | `json_valid` & `object` | EXIF原本：カメラ・露出等の要約JSON |
| `corrected_taken_at_local` | `TEXT` | 可 | `NULL` | 非破壊補正：撮影現地日時 |
| `corrected_timezone` | `TEXT` | 可 | `NULL` | 非破壊補正：撮影TZ |
| `corrected_taken_at_utc` | `TEXT` | 可 | `NULL` | 非破壊補正：撮影UTC日時 |
| `corrected_lat` | `REAL` | 可 | `-90.0 <= v <= 90.0` | 非破壊補正：緯度 |
| `corrected_lon` | `REAL` | 可 | `-180.0 <= v <= 180.0` | 非破壊補正：経度 |
| `caption` | `TEXT` | 可 | `NULL` | メディア既定キャプション |
| `created_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 作成日時 |
| `updated_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 更新日時 |
| `deleted_at` | `TEXT` | 可 | `NULL` | 論理削除日時 |

- **主要インデックス**：`uq_media_assets_hash_managed (content_hash) WHERE storage_mode = 'managed' AND deleted_at IS NULL`、`uq_media_assets_rel_path (rel_path) WHERE deleted_at IS NULL`、`idx_media_assets_deleted_at (deleted_at) WHERE deleted_at IS NOT NULL`

#### 16. `event_media`（イベント／明細×メディア紐づけ）
| カラム名 | 型 | NULL | 既定値・制約 | 説明 |
| :--- | :--- | :---: | :--- | :--- |
| `id` | `TEXT` | 不可 | `PRIMARY KEY` | UUIDv7 |
| `event_id` | `TEXT` | 不可 | `FK -> events(id) ON DELETE CASCADE` | 紐づけ先イベントID（必須） |
| `timeline_item_id` | `TEXT` | 可 | `FK -> timeline_items(id) ON DELETE SET NULL` | 紐づけ先タイムライン明細ID（任意） |
| `media_asset_id` | `TEXT` | 不可 | `FK -> media_assets(id) ON DELETE CASCADE` | メディアマスタID |
| `role` | `TEXT` | 不可 | `'gallery'`, 6種 `CHECK` | `'cover'` / `'gallery'` / `'ticket'` / `'receipt'` / `'document'` / `'other'` |
| `sort_order` | `INTEGER` | 不可 | `0` | 表示順 |
| `caption_override` | `TEXT` | 可 | `NULL` | 当該イベント内での個別キャプション上書き |
| `created_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 添付日時 |

- **主要インデックス**：`uq_event_media_pair (event_id, media_asset_id)`、`uq_event_media_cover (event_id) WHERE role = 'cover'`、`idx_event_media_asset (media_asset_id)`、`idx_event_media_timeline (timeline_item_id) WHERE timeline_item_id IS NOT NULL`

#### 17. `search_fts`（全文検索 FTS5 仮想テーブル）
| カラム名 | オプション | 格納内容（人間が検索する文章のみ） |
| :--- | :--- | :--- |
| `event_id` | `UNINDEXED` | 対象 `events.id`（検索結果からイベント本体へ結合するキー） |
| `title` | 索引対象 | `events.title` |
| `area_label` | 索引対象 | `events.area_label` および紐づく都道府県・地域表示名 |
| `body_text` | 索引対象 | `summary`, `review_memo`, `next_action_memo`, `outfit_memo`, `news_memo`, `weather_summary`, `timeline_items.title/memo`, `gifts.item_name/reaction_memo`, `packing_items.item_name/memo` |
| `places_text` | 索引対象 | 紐づく `places.name` および `timeline_items.place_name_raw` |
| `people_text` | 索引対象 | 紐づく `persons.display_name/nickname` および `*_name_raw` |
| `tags_text` | 索引対象 | 紐づく `tags.name` および `categories.name` |

- トークナイザ：`tokenize = 'trigram'`（更新は Rust 側 `rebuild_event_fts` にて NFKC 正規化・大文字小文字統一を適用して実施。検索語が 1〜2 文字のフォールバック時も本仮想テーブルの集約テキスト列に対して `LIKE '%query%' ESCAPE '\'` を実行する）。

#### 18. `schema_migrations`（スキーママイグレーション履歴）
| カラム名 | 型 | NULL | 既定値・制約 | 説明 |
| :--- | :--- | :---: | :--- | :--- |
| `version` | `INTEGER` | 不可 | `PRIMARY KEY` | マイグレーション連番（`1, 2, 3...`） |
| `name` | `TEXT` | 不可 | `length(trim(name)) > 0` | マイグレーション名（例：`0001_initial_schema`） |
| `checksum` | `TEXT` | 不可 | `length(checksum) = 64` | 適用SQLのBLAKE3ハッシュ |
| `applied_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 適用日時 |
| `snapshot_path` | `TEXT` | 可 | `NULL` | 事前自動スナップショットの相対パス |

#### 19. `app_meta`（DBメタ情報）
| カラム名 | 型 | NULL | 既定値・制約 | 説明 |
| :--- | :--- | :---: | :--- | :--- |
| `key` | `TEXT` | 不可 | `PRIMARY KEY` | メタキー名（`db_uuid`, `data_line_version`, `export_schema_version`, `last_trash_sweep_at` 等） |
| `value` | `TEXT` | 不可 | － | メタ値 |
| `updated_at` | `TEXT` | 不可 | UTC ISO 8601 `Z` | 更新日時 |

#### 参照用静的コード表マスタの位置づけ（`DB-TBD-03` 解決済）
- **保持形態（確定）**：国（ISO 3166-1 alpha-2）、都道府県（JIS X 0401 2桁：47件）、全国市区町村（総務省全国地方公共団体コード 5桁）の名称・読み・地方区分マスタは、ユーザーデータ DB・暗号化対象・`.llbak` バックアップ・標準 JSON エクスポートから完全に物理分離し、**静的 JSON アセット（`src-tauri/assets/region_codes/{countries,prefectures,municipalities}.json`）を Rust `include_str!` でバイナリ同梱＋`OnceLock` によるインメモリ O(1) 索引ローダー（`external::region_codes`）**として保持する。DB テーブル側（`places`, `event_regions`, `region_baselines`）は公的コード文字列のみを格納し、データ肥大化と標準 JSON の冗長出力を防ぐ。
- **自治体合併・再編ポリシー（確定：非削除・論理廃止）**：過去記録が参照する市区町村コードの表示名解決・検索を永続保全するため、合併・行政区再編で廃止された旧コードは**一切物理削除せず論理廃止**として保持する。各市区町村エントリは `is_abolished`（真偽値）・`valid_from`（施行日）・`valid_to`（廃止日）・`successor_codes: Vec<String>`（現役は空配列、単一合併は 1 件、浜松市行政区再編のような分割編入は複数件）を備え、ロード時に DFS で循環参照を検知・拒否する。新規入力ピッカーでは既定で現役（`is_abolished == false`）のみを提示し、過去記録の閲覧・検索時は廃止コードも当時名称で永続解決しつつ、`successor_codes` による現行自治体への非破壊名寄せにも対応する。
- **公式出典・取込運用（確定）**：都道府県は JIS X 0401 全 47 件を初期同梱、国は ISO 3166-1 alpha-2 主要国から段階拡充する。市区町村は総務省「全国地方公共団体コード」（公共データ利用規約 第1.0版／CC BY 4.0 互換）の 6 桁コードに対し、モジュラス 11 チェックディジット検証後に先頭 5 桁へ正規化・既存レコードを物理削除せず論理廃止マージする取込スクリプト（`scripts/import_municipalities.ps1`）を整備する。初期運用は都道府県レベルから開始し、市区町村は現役・政令市・合併廃止ケースを含むサンプル収録で検証したうえで、必要時に公式全約 1,900 件を取り込む運用とする。

---

### 5.7 完全DDL案（初回マイグレーション `0001_initial_schema.sql` 基準）

```sql
-- ============================================================================
-- LocusLog Initial Schema (v0.2 / STRICT + Partial Unique Indexes + FTS5)
-- 接続時に必須実行:
--   PRAGMA journal_mode = WAL;
--   PRAGMA foreign_keys = ON;
--   PRAGMA busy_timeout = 5000;
-- ============================================================================

-- 1. categories
CREATE TABLE categories (
    id              TEXT    PRIMARY KEY,
    name            TEXT    NOT NULL CHECK (length(trim(name)) > 0),
    slug            TEXT    NOT NULL CHECK (length(trim(slug)) > 0),
    color_hex       TEXT    CHECK (color_hex IS NULL OR length(color_hex) = 7),
    icon            TEXT,
    default_modules TEXT    NOT NULL DEFAULT '[]'
                            CHECK (json_valid(default_modules) AND json_type(default_modules) = 'array'),
    sort_order      INTEGER NOT NULL DEFAULT 0,
    is_system       INTEGER NOT NULL DEFAULT 0 CHECK (is_system IN (0, 1)),
    created_at      TEXT    NOT NULL,
    updated_at      TEXT    NOT NULL,
    deleted_at      TEXT
) STRICT;

CREATE UNIQUE INDEX uq_categories_slug ON categories(slug) WHERE deleted_at IS NULL;
CREATE UNIQUE INDEX uq_categories_name ON categories(name) WHERE deleted_at IS NULL;

-- 2. events
CREATE TABLE events (
    id               TEXT    PRIMARY KEY,
    record_status    TEXT    NOT NULL DEFAULT 'inbox'
                             CHECK (record_status IN ('inbox', 'completed')),
    title            TEXT    NOT NULL CHECK (length(trim(title)) > 0),
    category_id      TEXT    REFERENCES categories(id) ON DELETE SET NULL,
    start_at_local   TEXT,
    start_precision  TEXT    NOT NULL DEFAULT 'date'
                             CHECK (start_precision IN ('year', 'season', 'month', 'date', 'datetime')),
    end_at_local     TEXT,
    end_precision    TEXT    CHECK (end_precision IS NULL OR end_precision IN ('year', 'season', 'month', 'date', 'datetime')),
    timezone         TEXT    NOT NULL DEFAULT 'Asia/Tokyo',
    start_at_utc     TEXT,
    end_at_utc       TEXT,
    area_label       TEXT,
    overall_rating   REAL    CHECK (overall_rating IS NULL OR (overall_rating >= 1.0 AND overall_rating <= 5.0)),
    valence          REAL    CHECK (valence IS NULL OR (valence >= -1.0 AND valence <= 1.0)),
    energy           REAL    CHECK (energy IS NULL OR (energy >= -1.0 AND energy <= 1.0)),
    mood_label       TEXT,
    cost_mode        TEXT    NOT NULL DEFAULT 'manual'
                             CHECK (cost_mode IN ('manual', 'sum_expenses')),
    total_cost       REAL    CHECK (total_cost IS NULL OR total_cost >= 0),
    currency         TEXT    NOT NULL DEFAULT 'JPY',
    total_cost_jpy   REAL    CHECK (total_cost_jpy IS NULL OR total_cost_jpy >= 0),
    distance_km      REAL    CHECK (distance_km IS NULL OR distance_km >= 0),
    steps            INTEGER CHECK (steps IS NULL OR steps >= 0),
    weather_summary  TEXT,
    weather_code     INTEGER,
    temp_max_c       REAL,
    temp_min_c       REAL,
    temp_mean_c      REAL,
    precipitation_mm REAL    CHECK (precipitation_mm IS NULL OR precipitation_mm >= 0),
    outfit_memo      TEXT,
    news_memo        TEXT,
    summary          TEXT,
    review_memo      TEXT,
    next_action_memo TEXT,
    enabled_modules  TEXT    NOT NULL DEFAULT '[]'
                             CHECK (json_valid(enabled_modules) AND json_type(enabled_modules) = 'array'),
    custom_attrs     TEXT    CHECK (custom_attrs IS NULL OR (json_valid(custom_attrs) AND json_type(custom_attrs) = 'object')),
    created_at       TEXT    NOT NULL,
    updated_at       TEXT    NOT NULL,
    deleted_at       TEXT,
    CHECK (end_at_local IS NULL OR end_precision IS NOT NULL),
    CHECK (start_at_utc IS NULL OR end_at_utc IS NULL OR start_at_utc <= end_at_utc)
) STRICT;

CREATE INDEX idx_events_start_utc    ON events(start_at_utc DESC) WHERE deleted_at IS NULL;
CREATE INDEX idx_events_status_start ON events(record_status, start_at_utc DESC) WHERE deleted_at IS NULL;
CREATE INDEX idx_events_category     ON events(category_id) WHERE deleted_at IS NULL;
CREATE INDEX idx_events_deleted_at   ON events(deleted_at) WHERE deleted_at IS NOT NULL;

-- 3. places (timeline_items 等から参照されるため先に定義)
CREATE TABLE places (
    id               TEXT    PRIMARY KEY,
    name             TEXT    NOT NULL CHECK (length(trim(name)) > 0),
    place_type       TEXT,
    country_code     TEXT    NOT NULL DEFAULT 'JP',
    pref_code        TEXT,
    mncpl_code       TEXT,
    address_display  TEXT,
    latitude         REAL    CHECK (latitude IS NULL OR (latitude >= -90.0 AND latitude <= 90.0)),
    longitude        REAL    CHECK (longitude IS NULL OR (longitude >= -180.0 AND longitude <= 180.0)),
    privacy_radius_m INTEGER NOT NULL DEFAULT 0 CHECK (privacy_radius_m >= 0),
    url              TEXT,
    place_specs      TEXT    CHECK (place_specs IS NULL OR (json_valid(place_specs) AND json_type(place_specs) = 'object')),
    memo             TEXT,
    created_at       TEXT    NOT NULL,
    updated_at       TEXT    NOT NULL,
    deleted_at       TEXT
) STRICT;

CREATE INDEX idx_places_region     ON places(country_code, pref_code, mncpl_code) WHERE deleted_at IS NULL;
CREATE INDEX idx_places_type       ON places(place_type) WHERE deleted_at IS NULL;
CREATE INDEX idx_places_deleted_at ON places(deleted_at) WHERE deleted_at IS NOT NULL;

-- 4. timeline_items
CREATE TABLE timeline_items (
    id              TEXT    PRIMARY KEY,
    event_id        TEXT    NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    item_type       TEXT    NOT NULL CHECK (item_type IN ('visit', 'lodging', 'transport', 'memo')),
    title           TEXT    NOT NULL CHECK (length(trim(title)) > 0),
    place_id        TEXT    REFERENCES places(id) ON DELETE SET NULL,
    place_name_raw  TEXT,
    start_at_local  TEXT,
    start_precision TEXT    NOT NULL DEFAULT 'datetime'
                            CHECK (start_precision IN ('year', 'season', 'month', 'date', 'datetime')),
    end_at_local    TEXT,
    end_precision   TEXT    CHECK (end_precision IS NULL OR end_precision IN ('year', 'season', 'month', 'date', 'datetime')),
    timezone        TEXT    NOT NULL DEFAULT 'Asia/Tokyo',
    start_at_utc    TEXT,
    end_at_utc      TEXT,
    sort_order      INTEGER NOT NULL DEFAULT 0,
    transport_mode  TEXT,
    is_reserved     INTEGER CHECK (is_reserved IS NULL OR is_reserved IN (0, 1)),
    wait_minutes    INTEGER CHECK (wait_minutes IS NULL OR wait_minutes >= 0),
    distance_km     REAL    CHECK (distance_km IS NULL OR distance_km >= 0),
    item_rating     REAL    CHECK (item_rating IS NULL OR (item_rating >= 1.0 AND item_rating <= 5.0)),
    stay_depth      INTEGER CHECK (stay_depth IS NULL OR (stay_depth >= 0 AND stay_depth <= 5)),
    memo            TEXT,
    custom_attrs    TEXT    CHECK (custom_attrs IS NULL OR (json_valid(custom_attrs) AND json_type(custom_attrs) = 'object')),
    created_at      TEXT    NOT NULL,
    updated_at      TEXT    NOT NULL,
    deleted_at      TEXT,
    CHECK (end_at_local IS NULL OR end_precision IS NOT NULL),
    CHECK (start_at_utc IS NULL OR end_at_utc IS NULL OR start_at_utc <= end_at_utc)
) STRICT;

CREATE INDEX idx_timeline_event_order ON timeline_items(event_id, start_at_utc, sort_order) WHERE deleted_at IS NULL;
CREATE INDEX idx_timeline_place       ON timeline_items(place_id) WHERE place_id IS NOT NULL AND deleted_at IS NULL;
CREATE INDEX idx_timeline_deleted_at  ON timeline_items(deleted_at) WHERE deleted_at IS NOT NULL;

-- 5. tags & 6. event_tags
CREATE TABLE tags (
    id         TEXT PRIMARY KEY,
    name       TEXT NOT NULL CHECK (length(trim(name)) > 0),
    color_hex  TEXT CHECK (color_hex IS NULL OR length(color_hex) = 7),
    created_at TEXT NOT NULL,
    updated_at TEXT NOT NULL,
    deleted_at TEXT
) STRICT;

CREATE UNIQUE INDEX uq_tags_name ON tags(name) WHERE deleted_at IS NULL;

CREATE TABLE event_tags (
    event_id   TEXT NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    tag_id     TEXT NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    created_at TEXT NOT NULL,
    PRIMARY KEY (event_id, tag_id)
) STRICT;

CREATE INDEX idx_event_tags_tag ON event_tags(tag_id);

-- 7. persons & 8. event_participants
CREATE TABLE persons (
    id                   TEXT    PRIMARY KEY,
    is_owner             INTEGER NOT NULL DEFAULT 0 CHECK (is_owner IN (0, 1)),
    display_name         TEXT    NOT NULL CHECK (length(trim(display_name)) > 0),
    nickname             TEXT,
    relationship         TEXT,
    birth_date           TEXT,
    likes                TEXT,
    dislikes             TEXT,
    allergies            TEXT,
    dietary_restrictions TEXT,
    clothing_size        TEXT,
    memo                 TEXT,
    custom_attrs         TEXT    CHECK (custom_attrs IS NULL OR (json_valid(custom_attrs) AND json_type(custom_attrs) = 'object')),
    created_at           TEXT    NOT NULL,
    updated_at           TEXT    NOT NULL,
    deleted_at           TEXT
) STRICT;

CREATE UNIQUE INDEX uq_persons_single_owner ON persons(is_owner) WHERE is_owner = 1 AND deleted_at IS NULL;
CREATE INDEX idx_persons_deleted_at         ON persons(deleted_at) WHERE deleted_at IS NOT NULL;

CREATE TABLE event_participants (
    id              TEXT PRIMARY KEY,
    event_id        TEXT NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    person_id       TEXT REFERENCES persons(id) ON DELETE SET NULL,
    person_name_raw TEXT,
    role            TEXT,
    created_at      TEXT NOT NULL,
    CHECK (person_id IS NOT NULL OR (person_name_raw IS NOT NULL AND length(trim(person_name_raw)) > 0))
) STRICT;

CREATE UNIQUE INDEX uq_event_participants_pair ON event_participants(event_id, person_id) WHERE person_id IS NOT NULL;
CREATE INDEX idx_event_participants_person     ON event_participants(person_id) WHERE person_id IS NOT NULL;

-- 9. event_regions & 10. region_baselines
CREATE TABLE event_regions (
    id                TEXT    PRIMARY KEY,
    event_id          TEXT    NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    country_code      TEXT    NOT NULL DEFAULT 'JP',
    pref_code         TEXT,
    mncpl_code        TEXT,
    subdivision_label TEXT,
    stay_depth        INTEGER NOT NULL DEFAULT 3 CHECK (stay_depth >= 0 AND stay_depth <= 5),
    is_primary        INTEGER NOT NULL DEFAULT 0 CHECK (is_primary IN (0, 1)),
    created_at        TEXT    NOT NULL,
    updated_at        TEXT    NOT NULL
) STRICT;

CREATE INDEX idx_event_regions_event ON event_regions(event_id);
CREATE INDEX idx_event_regions_code  ON event_regions(country_code, pref_code, mncpl_code);
CREATE UNIQUE INDEX uq_event_regions_target
    ON event_regions(event_id, country_code, COALESCE(pref_code, ''), COALESCE(mncpl_code, ''), COALESCE(subdivision_label, ''));

CREATE TABLE region_baselines (
    id                TEXT    PRIMARY KEY,
    country_code      TEXT    NOT NULL DEFAULT 'JP',
    pref_code         TEXT,
    mncpl_code        TEXT,
    subdivision_label TEXT,
    stay_depth        INTEGER NOT NULL CHECK (stay_depth >= 0 AND stay_depth <= 5),
    note              TEXT,
    created_at        TEXT    NOT NULL,
    updated_at        TEXT    NOT NULL,
    deleted_at        TEXT
) STRICT;

CREATE UNIQUE INDEX uq_region_baselines_area
    ON region_baselines(country_code, COALESCE(pref_code, ''), COALESCE(mncpl_code, ''), COALESCE(subdivision_label, ''))
    WHERE deleted_at IS NULL;

-- 11. expenses
CREATE TABLE expenses (
    id               TEXT PRIMARY KEY,
    event_id         TEXT NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    timeline_item_id TEXT REFERENCES timeline_items(id) ON DELETE SET NULL,
    expense_category TEXT NOT NULL CHECK (length(trim(expense_category)) > 0),
    title            TEXT NOT NULL CHECK (length(trim(title)) > 0),
    amount           REAL NOT NULL CHECK (amount >= 0),
    currency         TEXT NOT NULL DEFAULT 'JPY',
    amount_jpy       REAL CHECK (amount_jpy IS NULL OR amount_jpy >= 0),
    paid_at_local    TEXT,
    payment_method   TEXT,
    memo             TEXT,
    created_at       TEXT NOT NULL,
    updated_at       TEXT NOT NULL,
    deleted_at       TEXT
) STRICT;

CREATE INDEX idx_expenses_event    ON expenses(event_id) WHERE deleted_at IS NULL;
CREATE INDEX idx_expenses_timeline ON expenses(timeline_item_id) WHERE timeline_item_id IS NOT NULL AND deleted_at IS NULL;

-- 12. gifts
CREATE TABLE gifts (
    id                  TEXT    PRIMARY KEY,
    event_id            TEXT    NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    recipient_person_id TEXT    REFERENCES persons(id) ON DELETE SET NULL,
    recipient_name_raw  TEXT,
    item_name           TEXT    NOT NULL CHECK (length(trim(item_name)) > 0),
    direction           TEXT    NOT NULL DEFAULT 'given' CHECK (direction IN ('given', 'received', 'self')),
    quantity            INTEGER NOT NULL DEFAULT 1 CHECK (quantity >= 1),
    cost                REAL    CHECK (cost IS NULL OR cost >= 0),
    currency            TEXT    NOT NULL DEFAULT 'JPY',
    cost_jpy            REAL    CHECK (cost_jpy IS NULL OR cost_jpy >= 0),
    purchased_place_id  TEXT    REFERENCES places(id) ON DELETE SET NULL,
    purchased_place_raw TEXT,
    reaction_memo       TEXT,
    created_at          TEXT    NOT NULL,
    updated_at          TEXT    NOT NULL,
    deleted_at          TEXT
) STRICT;

CREATE INDEX idx_gifts_event     ON gifts(event_id) WHERE deleted_at IS NULL;
CREATE INDEX idx_gifts_recipient ON gifts(recipient_person_id) WHERE recipient_person_id IS NOT NULL AND deleted_at IS NULL;
CREATE INDEX idx_gifts_place     ON gifts(purchased_place_id) WHERE purchased_place_id IS NOT NULL AND deleted_at IS NULL;

-- 13. packing_items
CREATE TABLE packing_items (
    id         TEXT    PRIMARY KEY,
    event_id   TEXT    NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    item_name  TEXT    NOT NULL CHECK (length(trim(item_name)) > 0),
    category   TEXT,
    quantity   INTEGER NOT NULL DEFAULT 1 CHECK (quantity >= 1),
    brought    INTEGER NOT NULL DEFAULT 1 CHECK (brought IN (0, 1)),
    usefulness TEXT    CHECK (usefulness IS NULL OR usefulness IN ('essential', 'useful', 'unused', 'missing')),
    sort_order INTEGER NOT NULL DEFAULT 0,
    memo       TEXT,
    created_at TEXT    NOT NULL,
    updated_at TEXT    NOT NULL,
    deleted_at TEXT
) STRICT;

CREATE INDEX idx_packing_event ON packing_items(event_id, sort_order) WHERE deleted_at IS NULL;

-- 14. weather_cache
CREATE TABLE weather_cache (
    id               TEXT    PRIMARY KEY,
    provider         TEXT    NOT NULL DEFAULT 'open-meteo',
    lat_rounded      REAL    NOT NULL CHECK (lat_rounded >= -90.0 AND lat_rounded <= 90.0),
    lon_rounded      REAL    NOT NULL CHECK (lon_rounded >= -180.0 AND lon_rounded <= 180.0),
    target_date      TEXT    NOT NULL,
    timezone         TEXT    NOT NULL DEFAULT 'Asia/Tokyo',
    weather_code     INTEGER,
    temp_max_c       REAL,
    temp_min_c       REAL,
    temp_mean_c      REAL,
    precipitation_mm REAL    CHECK (precipitation_mm IS NULL OR precipitation_mm >= 0),
    raw_payload      TEXT    CHECK (raw_payload IS NULL OR json_valid(raw_payload)),
    fetched_at       TEXT    NOT NULL,
    expires_at       TEXT
) STRICT;

CREATE UNIQUE INDEX uq_weather_cache_key
    ON weather_cache(provider, lat_rounded, lon_rounded, target_date, timezone);

-- 15. media_assets & 16. event_media
CREATE TABLE media_assets (
    id                       TEXT    PRIMARY KEY,
    storage_mode             TEXT    NOT NULL DEFAULT 'managed'
                                     CHECK (storage_mode IN ('managed', 'external')),
    media_type               TEXT    NOT NULL CHECK (media_type IN ('image', 'pdf', 'other')),
    mime_type                TEXT    NOT NULL CHECK (length(trim(mime_type)) > 0),
    original_filename        TEXT    NOT NULL CHECK (length(trim(original_filename)) > 0),
    rel_path                 TEXT    NOT NULL
                                     CHECK (
                                         length(rel_path) > 0
                                         AND substr(rel_path, 1, 1) != '/'
                                         AND instr(rel_path, '\') = 0
                                         AND instr(rel_path, ':') = 0
                                         AND instr(rel_path, '..') = 0
                                     ),
    thumb_rel_path           TEXT    CHECK (
                                         thumb_rel_path IS NULL OR (
                                             length(thumb_rel_path) > 0
                                             AND substr(thumb_rel_path, 1, 1) != '/'
                                             AND instr(thumb_rel_path, '\') = 0
                                             AND instr(thumb_rel_path, ':') = 0
                                             AND instr(thumb_rel_path, '..') = 0
                                         )
                                     ),
    byte_size                INTEGER NOT NULL CHECK (byte_size >= 0),
    content_hash             TEXT    NOT NULL CHECK (length(content_hash) = 64),
    width                    INTEGER CHECK (width IS NULL OR width > 0),
    height                   INTEGER CHECK (height IS NULL OR height > 0),
    exif_taken_at_local      TEXT,
    exif_timezone            TEXT,
    exif_taken_at_utc        TEXT,
    exif_lat                 REAL    CHECK (exif_lat IS NULL OR (exif_lat >= -90.0 AND exif_lat <= 90.0)),
    exif_lon                 REAL    CHECK (exif_lon IS NULL OR (exif_lon >= -180.0 AND exif_lon <= 180.0)),
    exif_meta                TEXT    CHECK (exif_meta IS NULL OR (json_valid(exif_meta) AND json_type(exif_meta) = 'object')),
    corrected_taken_at_local TEXT,
    corrected_timezone       TEXT,
    corrected_taken_at_utc   TEXT,
    corrected_lat            REAL    CHECK (corrected_lat IS NULL OR (corrected_lat >= -90.0 AND corrected_lat <= 90.0)),
    corrected_lon            REAL    CHECK (corrected_lon IS NULL OR (corrected_lon >= -180.0 AND corrected_lon <= 180.0)),
    caption                  TEXT,
    created_at               TEXT    NOT NULL,
    updated_at               TEXT    NOT NULL,
    deleted_at               TEXT
) STRICT;

CREATE UNIQUE INDEX uq_media_assets_hash_managed ON media_assets(content_hash) WHERE storage_mode = 'managed' AND deleted_at IS NULL;
CREATE UNIQUE INDEX uq_media_assets_rel_path     ON media_assets(rel_path) WHERE deleted_at IS NULL;
CREATE INDEX idx_media_assets_deleted_at         ON media_assets(deleted_at) WHERE deleted_at IS NOT NULL;

CREATE TABLE event_media (
    id               TEXT    PRIMARY KEY,
    event_id         TEXT    NOT NULL REFERENCES events(id) ON DELETE CASCADE,
    timeline_item_id TEXT    REFERENCES timeline_items(id) ON DELETE SET NULL,
    media_asset_id   TEXT    NOT NULL REFERENCES media_assets(id) ON DELETE CASCADE,
    role             TEXT    NOT NULL DEFAULT 'gallery'
                             CHECK (role IN ('cover', 'gallery', 'ticket', 'receipt', 'document', 'other')),
    sort_order       INTEGER NOT NULL DEFAULT 0,
    caption_override TEXT,
    created_at       TEXT    NOT NULL
) STRICT;

CREATE UNIQUE INDEX uq_event_media_pair     ON event_media(event_id, media_asset_id);
CREATE UNIQUE INDEX uq_event_media_cover    ON event_media(event_id) WHERE role = 'cover';
CREATE INDEX idx_event_media_asset          ON event_media(media_asset_id);
CREATE INDEX idx_event_media_timeline       ON event_media(timeline_item_id) WHERE timeline_item_id IS NOT NULL;

-- 17. search_fts (FTS5)
CREATE VIRTUAL TABLE search_fts USING fts5(
    event_id UNINDEXED,
    title,
    area_label,
    body_text,
    places_text,
    people_text,
    tags_text,
    tokenize = 'trigram'
);

-- 18. schema_migrations & 19. app_meta
CREATE TABLE schema_migrations (
    version       INTEGER PRIMARY KEY,
    name          TEXT    NOT NULL CHECK (length(trim(name)) > 0),
    checksum      TEXT    NOT NULL CHECK (length(checksum) = 64),
    applied_at    TEXT    NOT NULL,
    snapshot_path TEXT
) STRICT;

CREATE TABLE app_meta (
    key        TEXT PRIMARY KEY,
    value      TEXT NOT NULL,
    updated_at TEXT NOT NULL
) STRICT;
```

---

## 6. 標準JSONスキーマ契約と外部連携方針（`TBD-02`）

### 6.1 正本フォーマット方針（フラット正規化型 1系統）

ベンダーロックイン回避・他アプリへの完全移植・将来PWA連携の基盤として、標準JSONの正本フォーマットは **フラット正規化型（1系統）** に統一します。

- **フラット正規化型の採用理由**：
  - `places` / `persons` / `tags` / `media_assets` のように複数イベントから共有参照されるマスタを重複展開せずにそのまま UUIDv7 参照で表現でき、再インポート時の完全可逆性（ラウンドトリップ保証）が高い。
  - SQLite テーブル構造と 1対1 で対応するため、マイグレータ・検証・差分比較の実装が簡潔かつ堅牢になる。
- **正本から除外するテーブル**：
  - **`weather_cache`**：外部APIから再取得可能な純粋なローカルレスポンスキャッシュのため除外（イベントへ確定適用した代表気象数値は `events` 側のスナップショット列として標準JSON出力に含まれる）。
  - **`search_fts`**：インポート後に `rebuild_all_fts` で完全再構築可能な派生索引のため除外。
  - **`schema_migrations` / `app_meta`**：ローカルDB固有の物理管理情報のため除外（スキーマ版数は JSON 外枠 Envelope の `schema_version` で管理）。

### 6.2 外枠 Envelope 仕様と SemVer 互換規約

すべての標準JSONファイルは以下の共通 Envelope 構造を持ちます（文字コード UTF-8・BOMなし）。

| フィールド | 型 | 必須 | 説明 |
| :--- | :--- | :---: | :--- |
| `format` | `string` | 必須 | 固定識別子 `"locuslog-export"` |
| `schema_version` | `string` | 必須 | セマンティックバージョニング（例：`"1.0.0"`） |
| `export_type` | `string` | 必須 | 出力種別（`"full"`: 全件エクスポート、将来拡張：`"partial"` 等） |
| `exported_at` | `string` | 必須 | エクスポート日時（UTC ISO 8601 `Z` 形式） |
| `app_version` | `string` | 必須 | 出力した LocusLog アプリ版数（例：`"0.1.0"`） |
| `data` | `object` | 必須 | 対象15テーブルをキー名とする配列群オブジェクト |

#### SemVer 互換規約（`schema_version`）
| 桁変更 | 変更内容の例 | インポータ側の挙動規約 |
| :--- | :--- | :--- |
| **Major**（`1.x.x` → `2.0.0`） | 必須キー削除、型変更、意味破壊を伴う構造変更 | 専用 **マイグレータ関数** による旧Major→現行Majorへの段階変換を通して取り込む。未対応の未来Majorはエラーで安全に拒否する。 |
| **Minor**（`1.0.x` → `1.1.0`） | 任意カラム追加、新テーブル配列キー追加 | **未知キーを無視して後方互換を維持**する。旧版JSONの欠損任意キーは既定値／`NULL` として取り込む。 |
| **Patch**（`1.0.0` → `1.0.1`） | 制約解説の明確化、表現ゆれの軽微修正 | 構造互換を維持し、変換なしで相互読み込み可能。 |

### 6.3 `data` 配列構造と JSON 記述例

`data` 配下のキー名は、SQLite の物理テーブル名と厳密一致させます。また、DB上では `TEXT` 列として格納されている JSON カラム（`enabled_modules`, `default_modules`, `custom_attrs`, `place_specs`, `exif_meta`）は、標準JSON出力時には二重エスケープを避け、**ネイティブな JSON 配列／オブジェクト**としてシリアライズします。

```json
{
  "format": "locuslog-export",
  "schema_version": "1.0.0",
  "export_type": "full",
  "exported_at": "2026-04-12T09:15:00.000Z",
  "app_version": "0.1.0",
  "data": {
    "categories": [
      {
        "id": "01960a10-0001-7000-8000-000000000001",
        "name": "旅行",
        "slug": "travel",
        "color_hex": "#3B82F6",
        "icon": "luggage",
        "default_modules": ["timeline", "expenses", "packing", "gifts", "weather", "media"],
        "sort_order": 1,
        "is_system": 1,
        "created_at": "2026-04-01T00:00:00.000Z",
        "updated_at": "2026-04-01T00:00:00.000Z",
        "deleted_at": null
      }
    ],
    "persons": [
      {
        "id": "01960a10-0002-7000-8000-000000000001",
        "is_owner": 1,
        "display_name": "自分",
        "nickname": null,
        "relationship": "self",
        "birth_date": "1995-05-10",
        "likes": null,
        "dislikes": null,
        "allergies": null,
        "dietary_restrictions": null,
        "clothing_size": null,
        "memo": null,
        "custom_attrs": null,
        "created_at": "2026-04-01T00:00:00.000Z",
        "updated_at": "2026-04-01T00:00:00.000Z",
        "deleted_at": null
      }
    ],
    "places": [
      {
        "id": "01960a10-0003-7000-8000-000000000001",
        "name": "京都ホテル例",
        "place_type": "lodging",
        "country_code": "JP",
        "pref_code": "26",
        "mncpl_code": "26100",
        "address_display": "京都市中京区",
        "latitude": 35.0116,
        "longitude": 135.7681,
        "privacy_radius_m": 0,
        "url": null,
        "place_specs": { "wifi": true, "public_bath": true },
        "memo": null,
        "created_at": "2026-04-01T00:00:00.000Z",
        "updated_at": "2026-04-01T00:00:00.000Z",
        "deleted_at": null
      }
    ],
    "tags": [],
    "events": [
      {
        "id": "019628a0-1000-7000-8000-000000000001",
        "record_status": "completed",
        "title": "春の京都・奈良 1泊2日",
        "category_id": "01960a10-0001-7000-8000-000000000001",
        "start_at_local": "2026-04-04T08:00:00",
        "start_precision": "datetime",
        "end_at_local": "2026-04-05T19:30:00",
        "end_precision": "datetime",
        "timezone": "Asia/Tokyo",
        "start_at_utc": "2026-04-03T23:00:00Z",
        "end_at_utc": "2026-04-05T10:30:00Z",
        "area_label": "京都・奈良",
        "overall_rating": 4.5,
        "valence": 0.85,
        "energy": -0.2,
        "mood_label": "心地よい疲労",
        "cost_mode": "manual",
        "total_cost": 48000,
        "currency": "JPY",
        "total_cost_jpy": 48000,
        "distance_km": 920.5,
        "steps": 28400,
        "weather_summary": "晴れ時々曇り",
        "weather_code": 2,
        "temp_max_c": 19.4,
        "temp_min_c": 8.2,
        "temp_mean_c": 13.8,
        "precipitation_mm": 0.0,
        "outfit_memo": "薄手ジャケット",
        "news_memo": null,
        "summary": "桜満開で快適だった",
        "review_memo": "早朝移動が正解。",
        "next_action_memo": "次回は歩きやすい靴を優先",
        "enabled_modules": ["timeline", "expenses", "media"],
        "custom_attrs": null,
        "created_at": "2026-04-05T12:00:00.000Z",
        "updated_at": "2026-04-06T01:00:00.000Z",
        "deleted_at": null
      }
    ],
    "timeline_items": [],
    "event_tags": [],
    "event_participants": [],
    "event_regions": [
      {
        "id": "019628a0-2000-7000-8000-000000000001",
        "event_id": "019628a0-1000-7000-8000-000000000001",
        "country_code": "JP",
        "pref_code": "26",
        "mncpl_code": null,
        "subdivision_label": null,
        "stay_depth": 4,
        "is_primary": 1,
        "created_at": "2026-04-05T12:00:00.000Z",
        "updated_at": "2026-04-05T12:00:00.000Z"
      },
      {
        "id": "019628a0-2000-7000-8000-000000000002",
        "event_id": "019628a0-1000-7000-8000-000000000001",
        "country_code": "JP",
        "pref_code": "29",
        "mncpl_code": null,
        "subdivision_label": null,
        "stay_depth": 3,
        "is_primary": 0,
        "created_at": "2026-04-05T12:00:00.000Z",
        "updated_at": "2026-04-05T12:00:00.000Z"
      }
    ],
    "region_baselines": [],
    "expenses": [],
    "gifts": [
      {
        "id": "019628a0-3000-7000-8000-000000000001",
        "event_id": "019628a0-1000-7000-8000-000000000001",
        "recipient_person_id": null,
        "recipient_name_raw": "家族",
        "item_name": "生八ッ橋",
        "direction": "given",
        "quantity": 1,
        "cost": 1200,
        "currency": "JPY",
        "cost_jpy": 1200,
        "purchased_place_id": null,
        "purchased_place_raw": "京都駅",
        "reaction_memo": "好評だった",
        "created_at": "2026-04-05T12:00:00.000Z",
        "updated_at": "2026-04-05T12:00:00.000Z",
        "deleted_at": null
      }
    ],
    "packing_items": [],
    "media_assets": [],
    "event_media": []
  }
}
```

### 6.4 メディア本体を含むアーカイブ形式

- 標準JSONファイル単体には、写真やPDFのバイナリ本体（Base64エンコード等）を**一切埋め込みません**。JSON内には `media_assets` のメタデータ（`rel_path`, `content_hash`, EXIF・補正値等）のみを記載します。
- メディア実体込みで完全退避・端末移行する場合は、以下の **アーカイブ形式（ZIP等）** を用います。
  ```text
  locuslog_export_20260412T091500Z.zip
  ├── data.json                  # 標準JSON正本（Envelope + data）
  └── media/                     # media_assets.rel_path と一致する相対構造
      └── originals/
          └── ab/ab3f...9c.jpg
  ```
- サムネイル（`thumbs/`）は原本から再生成可能なため、アーカイブには原則含めずリストア後に再生成します。
- アーカイブ自体の暗号化方式・鍵管理・世代管理は `03_security_backup.md`（`TBD-03` / `DB-TBD-08`）へ委譲します。

### 6.5 インポート・エクスポート時の整合性ルール

1. **投入順序（FK解決順）**：インポート時は単一トランザクション内で、親テーブルから順に投入する。
   - 第1段：`categories`, `tags`, `persons`, `places`, `media_assets`, `region_baselines`
   - 第2段：`events`
   - 第3段：`timeline_items`, `event_tags`, `event_participants`, `event_regions`
   - 第4段：`expenses`, `gifts`, `packing_items`, `event_media`
2. **UTCソート列の再検証**：取り込み時に `start_at_utc` / `end_at_utc` が欠損している場合（他ツール生成JSON等）、Rust 側で `*_local` / `*_precision` / `timezone` から自動算出して補完する。
3. **メディア整合性検証**：アーカイブ取り込み時は展開ファイルの BLAKE3 ハッシュを算出し、`media_assets.content_hash` と一致することを検証する。
4. **FTS再構築**：インポート完了直後に同一トランザクション（または直後ジョブ）で `rebuild_all_fts` を実行し、検索インデックスを最新化する。
5. **論理削除レコードの扱い**：`"full"` エクスポートではデフォルトで有効レコードのみを出力し、ゴミ箱内レコードを含めるかどうかはエクスポートオプションで選択可能とする（完全バックアップでは論理削除済みも含め原状復旧可能とする）。

### 6.6 外部連携（しおり・AIコピペ・将来PWA）との疎結合変換IF方針

- 標準JSON正本（フラット正規化型）は、外部ツールや人間の手書き入力に迎合して構造を歪めない方針とします。
- 将来の **旅行計画（しおり）連携**（`TBD-11`）や **AIコピペ取り込み**（ニュース・旅行記のネスト型JSON等、`TBD-06`）には、正本とは明確に分離した **外部取り込み用の別変換インターフェース（アダプタ層）** を用意し、取り込み時にバリデーション＋UUIDv7採番＋マスタ名寄せを経て LocusLog 内部モデルへ変換します（詳細は `DB-TBD-09`）。
- 将来の **PWA（`@sqlite.org/sqlite-wasm` OPFS）＋ Google Drive `appDataFolder` 同期** では、標準JSONスキーマと一貫したエンティティ契約を基盤としつつ、追記型差分ログ（Delta Log / HLC）による同期プロトコルを別途設計します（`DB-TBD-07`）。

---

## 7. 未確定事項・今後の設計フェーズで決定する項目（`DB-TBD` 一覧）

以下の項目は `v0.2` 時点で意図的に決め打ちせず、該当フェーズまたは後続設計書にて確定します。

| ID | 未確定項目（DB-TBD） | 関連上位TBD | 策定予定先／フェーズ | 現時点の暫定方針・前提 |
| :---: | :--- | :---: | :--- | :--- |
| **DB-TBD-01** | `'season'` 精度の「冬」基準月（初期既定12月 `12-01`）をアプリ設定で1月／12月切替可能にする仕様（設定変更時の `start_at_utc` / `end_at_utc` 一括再計算フロー含む） | `TBD-01` | 機能詳細設計／設定仕様 | 初期既定は春 `04-01`・夏 `07-01`・秋 `10-01`・冬 `12-01`。`*_local` に季節文字列を保持しているため非破壊で再計算可能。 |
| **DB-TBD-02** | ゴミ箱の自動完全削除日数（既定30日）を設定画面から変更・OFF可能にする仕様 | `TBD-01` | `screens/`・運用詳細設計 | 初期既定は30日自動スイープ。参照中の `places` / `persons` は設定によらず自動削除対象外として保護。 |
| **DB-TBD-03** | 都道府県・市区町村コード表（全国約1,900自治体・約150KB）の保持形態（SQLite読取専用テーブル vs 静的JSONアセット）と自治体合併時の更新ポリシー | `TBD-01` / `TBD-06` | **解決済（`v0.2.1`・第5.6節）** | **【確定】**静的 JSON アセット（Rust `include_str!` 同梱＋`OnceLock` ローダー、`src-tauri/assets/region_codes/{countries,prefectures,municipalities}.json`）＋非削除・論理廃止（`is_abolished`/`valid_from`/`valid_to`/`successor_codes: Vec<String>`＋DFS 循環検知）。JIS 47都道府県全件同梱＋総務省 6 桁チェックディジット検証 5 桁取込スクリプト（`scripts/import_municipalities.ps1`）を整備し、初期運用は都道府県レベル開始（市区町村はサンプル＋必要時全約 1,900 件取込）。 |
| **DB-TBD-04** | カテゴリ別 `default_modules` および `custom_attrs` / `place_specs` の初期キー定義プリセット一覧 | `TBD-01` / `TBD-05` | UI・ドメイン詳細設計 | すべて標準 `TEXT` JSON で格納し、カテゴリごとの推奨キー・UIフォーム定義をプリセット化する。 |
| **DB-TBD-05** | 将来の高速集計・統計解析向け仮想生成カラム（`GENERATED ALWAYS AS (...) VIRTUAL`）および追加インデックスの対象選定 | `TBD-04` | `04_analytics_math.md` | 正規化カラム中心で開始し、JSON属性の集計ボトルネックが見えた段階で非破壊マイグレーションにより追加。 |
| **DB-TBD-06** | 将来の大容量GPS生軌跡（`gps_points` / `gps_tracks`）およびイベント間関連リンク（`event_links`）テーブルの詳細DDL | `TBD-04` / `TBD-06` | 将来拡張設計 | 初期 `v0.1.0` には含めず、`events` への追加テーブルとして疎結合に増設する。 |
| **DB-TBD-07** | 将来の PWA（`@sqlite.org/sqlite-wasm` OPFS）＋ Google Drive `appDataFolder` における追記型差分ログ（Delta Log / HLC）同期プロトコル詳細 | `TBD-02` | Webアプリ（PWA）設計フェーズ | 全ユーザーデータテーブルの UUIDv7 主キー・UTCメタカラム・論理削除設計を同期基盤として流用する。 |
| **DB-TBD-08** | SQLCipher 暗号化設定・鍵導出・鍵管理・ZIPバンドル暗号化・バックアップ世代管理の詳細 | `TBD-03` | `03_security_backup.md` | 本文書では SQLCipher 互換の `TEXT` JSON と ZIP 論理構造（`data.json`＋`media/`）を前提として確保済み。 |
| **DB-TBD-09** | 外部取り込み用ネスト型変換IFの詳細（将来の旅行計画・しおり連携およびAIコピペ取り込み連携） | `TBD-06` / `TBD-11` | 外部連携／しおり設計フェーズ | 標準JSON正本（フラット正規化型）は歪めず、別変換IFアダプタとして疎結合分離する。 |
| **DB-TBD-10** | 外部フォルダ直接参照モード（`storage_mode = 'external'`）時の移動ファイル自動修復ロジック（BLAKE3照合）、大容量動画ファイルの対応是非、場所マスタの Wishlist（行きたい）フラグ仕様 | `TBD-10` / `TBD-12` | 後続設計（`02`改訂／`03`／`screens/`） | 初期実装は `storage_mode = 'managed'`・画像/PDF/その他のみ。将来拡張を見据えて `storage_mode` 列は確保済み。将来 `storage_mode = 'external'` を導入する際は、Windows の別ドライブ参照（例：`D:\Photos\...`）が現行 `media_assets.rel_path` の `:` 禁止 `CHECK` 制約と衝突しないよう、外部ルート管理テーブル（`external_roots` 等）へドライブ／ルートディレクトリを登録し、`media_assets` 側はルートからの相対パスで参照する方式を想定する。 |
