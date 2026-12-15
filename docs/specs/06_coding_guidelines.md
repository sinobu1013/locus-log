# LocusLog 開発・コーディング規約

| 項目 | 内容 |
| :--- | :--- |
| **文書番号** | `06_coding_guidelines` |
| **版数** | `v0.1.2` |
| **対象システム** | **LocusLog**（リポジトリ名：`locus-log`） |
| **関連仕様** | [00_roadmap_and_progress.md](00_roadmap_and_progress.md)（`v0.1.7`）、[01_requirements.md](01_requirements.md)（`v0.2.1`）、[02_db_and_data_format.md](02_db_and_data_format.md)（`v0.2`）、[03_security_backup.md](03_security_backup.md)（`v0.2.1`）、[04_analytics_math.md](04_analytics_math.md)（`v0.2.1`）、[screens/01_ui_architecture.md](screens/01_ui_architecture.md)（`v0.1.1`） |
| **ステータス** | 確定事項（Fixed）として策定（開発フェーズ・技術スパイク結果に応じて改訂） |

### 改訂履歴

| 版数 | 概要 |
| :---: | :--- |
| `v0.1` | 初版作成（目的・適用範囲、フォーマッタ＆静的解析ツール、コメント・Doc コメント＆3層自動ドキュメント生成規約、LocusLog 固有の安全・アーキテクチャ規約、命名規則、Git 運用・コミット・バージョニング規約） |
| `v0.1.1` | 技術スパイク #2 の確定結果を反映（第4.3節：`tauri-specta` による `src/ipc/bindings.ts` の運用規約〔`// @ts-nocheck` 不要・`LOCUSLOG_UPDATE_IPC=1` 更新＆`cargo test` ドリフト検知・TypeDoc 除外に伴う `export` シグネチャ露出禁止注意点〕を追記、第5.3節：IPC DTO フィールド `snake_case` 統一および自動生成 TS コマンド関数名 `camelCase` を正式確定） |
| `v0.1.2` | 技術スパイク #4 の確定結果を反映（第4.1節：印刷専用ワンタイム・インメモリプロトコル `locusprint` の隔離規約、`PdfRenderer` trait 境界・WebView2 `PrintToPdfStream` 優先／`PrintToPdf` フォールバック・RAII 破棄規約、およびレポート出力時のプライバシー項目 1 バイト非漏洩の構造的除外規約を追記） |

---

## 1. はじめに（目的・適用範囲）

### 1.1 本文書の目的

本文書は、**人間（開発者）と AI コーディングエージェント（Antigravity 等）の双方が、一貫した品質・可読性・安全性で LocusLog を実装・保守するための実践的コーディング規約**を定めるものです。

個人開発であっても、LocusLog は長年にわたるプライベートな行動履歴・位置情報・写真・費用情報を扱うデスクトップアプリであり、以下の設計前提をソースコードレベルで揺るぎなく担保することを目的とします。

1. **ランニングコスト完全0円**：開発ツール・静的解析・ドキュメント生成基盤に至るまで、完全無料かつ寛容型ライセンスの OSS のみで構成する。
2. **厳格な MVVM 境界とセキュリティ保護**：フロントエンド（React / TypeScript）とバックエンド（Rust / Tauri v2）の責務境界、メモリゼロ化（`zeroize`）、機微情報非出力を実装規約として明文化する。
3. **`dev` / `release` の完全物理分離とデータ本採用耐性**：`v0.1.0` 以降の実データを破壊しない開発・検証・Git 運用を定着させる。

### 1.2 ルールの2層分離方針（機械強制 vs 設計・安全境界）

規約の陳腐化とレビュー負荷の肥大化を防ぐため、本プロジェクトではルールを以下の2層へ明確に切り分けます。

| ルール区分 | 対象範囲 | 担保手段 | 運用方針 |
| :--- | :--- | :--- | :--- |
| **① 機械で強制できるルール** | インデント、改行幅、import 順、末尾カンマ、未使用変数、定型的なコード品質・バグパターン、文字コード・改行コード | `rustfmt` / `clippy` / **Biome** / `tsc` / `.gitattributes` / `.editorconfig` | **ツールの自動整形・静的解析へ全面委譲**し、規約文書へ細かな空白・括弧位置ルールを手書きしない。 |
| **② 設計・安全境界のルール** | MVVM 境界、コマンド薄層化、統一 `AppError`、パニック保護、`zeroize`、機微情報非出力、自動生成コード保護、3点セット拡張、コメントの質・命名意図 | 本文書（`06`）＋設計書（`00`〜`05`）＋コードレビュー・自動テスト | フォーマッタでは検出できない **LocusLog 固有の致命的リスクと設計意図** を厳守ルールとして集中管理する。 |

### 1.3 適用範囲と他仕様書との役割分担

- **適用対象**：本リポジトリ配下の Rust バックエンド（`src-tauri/src/`）、フロントエンド（`src/`）、DB マイグレーション／SQL、テストコード、および設計ドキュメント（`docs/specs/`）。
- **他仕様書との役割分担**：
  - [00_roadmap_and_progress.md](00_roadmap_and_progress.md)（第3章）：ディレクトリ構成骨格、型自動生成契約、統一 `AppError` 構造、自動テストの3本柱など「コーディング前の共通実装の器」とプロジェクト全体の進捗管理を担う。
  - **本文書（`06_coding_guidelines.md`）**：日々の実装・コメント記述・静的解析・命名・Git コミットにおける具体的な遵守ルールとチェック基準を担う。
  - 機能仕様・DDL・暗号プロトコル・統計数式・UI 骨格の詳細判断は、常に正本である `01`〜`04` および `screens/01` を参照する。

---

## 2. フォーマッタ・静的解析ツール（完全無料・OSS）

すべての品質保証ツールは、ランニングコスト完全0円方針に従い、完全無料かつ実績豊富な OSS を採用します。

### 2.1 採用ツール一覧

| 対象領域 | 採用ツール | ライセンス | 役割 | 基本チェックコマンド |
| :--- | :--- | :---: | :--- | :--- |
| **Rust（Format）** | **`rustfmt`**（Rust 標準） | MIT / Apache-2.0 | コード自動整形（標準設定） | `cargo fmt --check` |
| **Rust（Lint）** | **`clippy`**（Rust 標準） | MIT / Apache-2.0 | 静的解析・非推奨/危険パターン検出 | `cargo clippy --all-targets` |
| **TS / React / CSS / JSON** | **Biome** | MIT / Apache-2.0 | **Format ＋ Lint を単一ツールへ統一** | `npx @biomejs/biome check`（npm スクリプト経由） |
| **TypeScript（型検査）** | **`tsc`**（TypeScript 標準） | Apache-2.0 | 厳格な静的型チェック | `npx tsc --noEmit` |
| **文字コード・改行統一** | **`.gitattributes` / `.editorconfig`** | － | UTF-8（BOMなし）・LF のリポジトリ統一 | Git・エディタ自動適用 |

> [!NOTE]
> `biome.json`・`.editorconfig`・`.gitattributes` などの設定ファイルおよび npm スクリプトの実導入は、Phase 1（`v0.0.x` リポジトリ衛生整備）にて実施します。

### 2.2 Rust（`rustfmt` ＋ `clippy`）

- **フォーマッタ（`rustfmt`）**：
  - Rust 公式の標準設定（`rustfmt` デフォルト）をそのまま採用し、独自スタイルへの過剰なカスタマイズを行いません。
  - ソース変更時は必ず `cargo fmt` を適用し、検証時は `cargo fmt --check` が差分ゼロであることを確認します。
- **静的解析（`clippy`）**：
  - **`cargo clippy --all-targets` で警告ゼロ**を基本基準とします（テスト・ベンチマーク・ビルドスクリプト含む全ターゲットを対象）。
  - 本番コード（`#[cfg(not(test))]`）での危険なパニック・デバッグ残留の検知を補強するため、必要に応じてクレート属性や `Cargo.toml` の `[lints.clippy]` 活用を許容します。
  - やむを得ず局所的に警告を抑止する（`#[allow(clippy::...)]`）場合は、**抑止対象の直上コメントに「なぜその抑止が安全・妥当か」の理由を必須記載**します。モジュール全体やクレート全体への無差別な警告抑止は禁止します。

### 2.3 TypeScript / React / CSS / JSON（Biome）

- **Biome 単一ツール統一**：
  - ESLint + Prettier の多重設定・依存肥大化を避け、TypeScript・TSX（React）・CSS・JSON のフォーマットおよび Lint を **Biome**（MIT / Apache-2.0）1本へ統一します。
  - **`biome check` で警告・エラーゼロ**を基本基準とします。
  - Biome のフォーマット・Lint 対象から、自動生成コード（`src/ipc/` 配下、ビルド成果物 `dist/`、ドキュメント出力先 `docs/api-ts/` 等）は適切に除外設定し、生成物との無用な競合を防ぎます。
- **TypeScript 厳格型検査の併用**：
  - Biome の静的チェックに加え、`tsc --noEmit`（`strict: true` 前提）で型エラーゼロを維持します。
  - `any` 型の無断使用や理由のない `@ts-ignore` / `@ts-expect-error` は禁止とし、外部ライブラリ型不足などやむを得ない場合のみ `@ts-expect-error`＋日本語理由コメントを付記します。

### 2.4 改行コード・文字コード統一

- リポジトリ内のテキストファイル（ソースコード、SQL、JSON、YAML、TOML、Markdown 等）は、原則として **UTF-8（BOM なし）・LF（`\n`）** に統一します。
- Windows 環境での開発を前提としているため、`.gitattributes`（`* text=auto eol=lf`、Windows 専用バッチ等を除く）および `.editorconfig`（`charset = utf-8`, `end_of_line = lf`）により、開発者・AI・エディタを問わず CRLF や BOM の混入を構造的に防止します。

---

## 3. コメント・Doc コメント＆自動ドキュメント生成規約

### 3.1 言語方針と設計書用語の統一

- **識別子は英語**：型名、関数名、メソッド名、変数名、モジュール名、ファイル名、DB カラム名、JSON キー、エラーコードはすべて自然で一貫した英語で記述します。
- **コメントおよび Doc コメントは日本語で統一**：インラインコメント（`//`）および API Doc コメント（Rust `///`・`//!`、TypeScript `/** ... */`）はすべて日本語で記述します。
- **設計書 `01`〜`05` との用語一致**：ドメイン固有概念は独自表現へ言い換えず、設計書の正式用語と一致させます。
  - 用語統一の例：`経県値`、`曖昧日時`、`非破壊トグル`、`単一ライター`、`2層エンベロープ`、`重要4操作`、`統計ガードレール`、`3点セット`、`データ本採用ライン`、`プライバシーマスク`、`EXIF 原本非破壊`

### 3.2 「Why（なぜ）」を書く原則と仕様書参照記法

コードを読めば自明な動作説明（What コメント）はノイズになり保守時に腐敗するため避け、**「なぜこの実装・順序・制約が必要なのか（Why）」** を簡潔に記述します。

- **書くべき内容**：設計意図、セキュリティ／データ整合性の不変条件、境界条件（DST・小標本・丸め誤差等）、非自明なアルゴリズム選択理由、意図的に不採用とした実装を避けている背景。
- **仕様書参照記法**：設計書の規約に基づく制約には、文書番号と章節番号を明示します（例：`// 03 4.1規約: PRAGMA key 適用順序を厳守`、`// 02 3.6規約: 金額合算の丸め誤差防止のため固定小数点で比較`、`// 04 4.4規約: N < 3 または標本分散 0 は計算不可（insufficient）`）。

```rust
// 悪い例（コードの直訳：What のみ）
// カウントを1増やす
revision += 1;

// 良い例（設計意図と仕様参照：Why を明記）
// 04 2.4規約: 書込トランザクション確定ごとに世代番号を進め、旧世代の解析キャッシュを自動無効化する
revision += 1;
```

### 3.3 3層ドキュメント自動生成体制

LocusLog のドキュメントは、役割の異なる **3層構造** ですべて完全無料 OSS により自動生成・管理します。

| 層 | ドキュメント種別 | 生成ツール | ソース／対象 | 出力先・Git 管理方針 |
| :---: | :--- | :--- | :--- | :--- |
| **第1層** | **仕様・設計書** | **DocFX** | `docs/specs/`（`00`〜`06`・`screens/`） | `docs/_site/`（HTML・`LocusLog_Specs.pdf`、`.gitignore` 除外） |
| **第2層** | **Rust API リファレンス** | **`cargo doc`（`rustdoc`）** | `src-tauri/src/` の `//!`・`///` | `src-tauri/target/doc/`（`.gitignore` 除外）<br>実行コマンド：`cargo doc --no-deps --document-private-items` |
| **第3層** | **TypeScript API リファレンス** | **TypeDoc**（Apache-2.0） | `src/` の TSDoc / JSDoc（`/** ... */`） | `docs/api-ts/` 等（`.gitignore` 除外、Phase 1 にて整備） |

> [!IMPORTANT]
> 第1層（仕様書）は「何を作るか・なぜそう設計したか（What / Why）」の正本とし、第2層・第3層（`cargo doc` / `TypeDoc`）は「コード上の公開契約・型・引数・エラー条件」をソースコードから自動抽出する構成とします。同じ関数仕様を手動で二重管理せず、コード変更と同時に Doc コメントを更新することでドキュメント乖離を防ぎます。

### 3.4 Doc コメント必須対象と記述形式

#### Rust（`//!` および `///`）

- **必須対象**：
  1. クレート・主要モジュール先頭の役割説明（`//!`）
  2. すべての `pub` な構造体・enum・trait・関数・メソッド
  3. すべての Tauri Command（`#[tauri::command]`）
  4. 暗号化（`crypto/`）・DB 接続／マイグレーション／FTS 同期（`db/`）・統計計算ロジック（`analytics/`）の中核関数（非公開ヘルパーでも仕様上の不変条件を持つもの）
- **記載要素**：1行目の簡潔な要約、必要に応じて `# 引数`・`# 戻り値`・`# エラー`（返す `ErrorCode` や失敗条件）・`# 仕様参照`（該当設計書の章節）を記載します。

```rust
//! SQLite / SQLCipher 接続確立および PRAGMA 初期化モジュール。
//!
//! 02 2.4規約および 03 4.1規約に基づき、単一ライター前提の接続初期化を提供する。

/// 暗号化または平文の SQLite DB 接続を開き、必須 PRAGMA を規定順序で適用する。
///
/// 03 4.1規約: `PRAGMA key` 実行前に他クエリを発行すると復号エラーとなるため、
/// ① `PRAGMA key` → ② 復号検証クエリ → ③ WAL/FK 等の標準 PRAGMA の順序を厳守する。
///
/// # 引数
/// - `db_path`: オープン対象 DB ファイルパス（`vault.json` の `active_db_file` 解決済み）
/// - `db_key`: 暗号化 ON 時の 256bit DB 派生サブ鍵（暗号化 OFF 時は `None`）
///
/// # エラー
/// - `ErrorCode::AuthInvalidPassphrase`: 復号検証クエリ失敗時
/// - `ErrorCode::DbLocked` / `ErrorCode::Internal`: ファイルオープンまたは PRAGMA 適用失敗時
pub fn open_database(db_path: &Path, db_key: Option<&DbSubKey>) -> Result<Connection, AppError> {
    // ...
}
```

#### TypeScript / React（TSDoc 形式 `/** ... */`）

- **必須対象**：
  1. 公開 React コンポーネントおよびその Props 型（各プロパティの意味が型名から自明でない場合）
  2. カスタムフック（`useXxx`）
  3. 共通ユーティリティ関数・フォーマッタ・型ガード
  4. Widget Registry エントリ定義および解説辞書エントリ
- **記載要素**：TypeDoc と整合する TSDoc 形式（`/** ... */`、`@param`、`@returns` 等）で簡潔に日本語記述します（TypeScript の型注釈と重複する `{string}` 等の JSDoc 型表記は省略）。

```ts
/**
 * 統計カード共通の信頼性バッジおよび除外件数インジケータを表示するヘッダ部品。
 *
 * 04 4.4規約（3段階統計ガードレール）および screens/01 5.2規約に準拠し、
 * すべての統計・相関カードで統一された誠実性表示を強制する。
 */
export interface StatsCardHeaderProps {
  /** カード表示タイトル */
  title: string;
  /** Rust 解析エンジンから返却された統一メタ情報（有効標本数・除外内訳・信頼性レベル） */
  statsMeta: StatsMeta;
  /** `?` アイコンから参照する KaTeX 5ブロック解説辞書 ID */
  formulaDocId?: string;
}
```

### 3.5 コメントタグ規約

コード内の注記タグは以下の3種類に統一し、**対象バージョンまたは設計書 TBD ID のない無期限 TODO を禁止**します。

| タグ書式 | 用途 | 記載例 |
| :--- | :--- | :--- |
| **`TODO(v0.x.0):`** | 実装予定バージョンが確定している未着手タスク | `// TODO(v0.2.0): OS鍵ストア ON 時の重要4操作再認証フックを接続` |
| **`TODO(<TBD-ID>):`** | 設計書上の未確定項目（TBD）に紐づく保留実装 | `// TODO(SEC-TBD-02): 案B移行時に暗号化 MediaStore 実装を追加` |
| **`NOTE:`** | 削除・リファクタ時に壊しやすい設計上の補足・注意点 | `// NOTE: ゴミ箱復元時の部分一意インデックス衝突は 02 4.2規約に従い UI 選択へ委ねる` |
| **`FIXME:`** | 既知の不具合・暫定回避策など要修正箇所（対象版数・理由を併記） | `// FIXME(v0.1.0): WebView2 の Range 要求で 206 応答ヘッダ欠落時のフォールバックを検証` |

---

## 4. LocusLog 固有の安全・アーキテクチャ規約（厳守ルール）

本章の規約は、フォーマッタ／Linter だけでは防ぎきれない **データ保全・セキュリティ・長期保守性の防波堤** です。人間・AI を問わず例外なく遵守します。

### 4.1 厳格な MVVM 境界

[00_roadmap_and_progress.md](00_roadmap_and_progress.md)（`3.1`）、[02_db_and_data_format.md](02_db_and_data_format.md)（`2.1`）、[03_security_backup.md](03_security_backup.md)（`2.3`）、[04_analytics_math.md](04_analytics_math.md)（`2.1`）、[screens/01_ui_architecture.md](screens/01_ui_architecture.md)（`1.4`, `3.2`）で確定した境界をコードレベルで強制します。

#### `src/`（React / TypeScript）での厳禁事項
1. **直接 SQL 実行の禁止**：フロントエンドから SQLite へ直接アクセスしない（`tauri-plugin-sql` 不採用）。すべてのデータ取得・更新は型付き Tauri Command 経由で行う。
2. **統計・数式計算ロジック実装の禁止**：平均・中央値・$IQR$・相関・回帰・検定・乱数シミュレーション・経県値集計・金額の丸め/差額算出などを TypeScript 側で実装しない（画面表示と HTML / PDF 出力の数値一致を壊すため、Rust 解析エンジンへ完全集約する）。
3. **ローカル実ファイルパス直参照の禁止**：`C:\Users\...` 等のローカル実ファイルパスを React 側へ受け渡さず、`media_assets.id` 等の論理識別子のみを扱い、画像・PDF 表示は必ず **Tauri カスタムプロトコル配信** を経由する（将来の案Bメディア暗号化移行時に React を無改修で維持するため）。
4. **WebView ストレージへの下書き平文保存禁止**：`localStorage`・`sessionStorage`・`IndexedDB` へ編集中フォーム下書き・感想本文・機微メモ・鍵情報を一切保存しない（ロック時の下書き退避は Rust インメモリバッファのみを使用し、React メインシェル DOM は完全アンマウントする）。
5. **パスフレーズ・リカバリーキーの残留禁止**：解錠・再認証・バックアップ入力フォームで Tauri Command を呼び出した直後に、React state および入力参照の機微文字列を即座に空文字クリアする。

#### `src-tauri/src/`（Rust）の層分離と境界ルール
- **`commands/` は薄層に徹底する**：`src-tauri/src/commands/` 配下の関数は「入力の基本検証 → AppState からのロック／サービス取得 → ドメイン層呼出 → DTO / `AppError` 返却」のみに責務を限定し、SQL 組み立て・暗号処理・統計計算・業務ルールを抱え込まない。
- **ドメイン層への委譲先**（`00` 第3.1節準拠）：`db/`、`crypto/`、`media/`、`analytics/`、`backup/`、`external/`。
- **不変の横断面規約**：
  - `dev` / `release` のデータ・設定・ログ・OS 鍵ストアサービス名を常に物理分離する。
  - 単一ライター直列化を経由し、イベントや関連マスタの書き込みトランザクション内で `rebuild_event_fts` を漏れなく同期する。
  - `vault.json` 更新は `.tmp` 出力 → `sync_all()` → 原子的置換（Win32 `ReplaceFileW` 相当）の単一コミット手順を厳守する。
  - 欠損値 `NULL` の自動 0 埋めを禁止し、金額演算では浮動小数点丸め誤差防止規約（固定小数点演算または微小イプシロン比較、`02` 3.6）を守る。
- **カスタムプロトコル隔離・HTML / PDF 出力境界（`v0.0.x` スパイク #2・#4 確定）**：
  - メディア閲覧用カスタムプロトコル（`locusmedia`）と印刷・PDF 生成用カスタムプロトコル（`locusprint`）は別スキーム・別オリジンへ完全分離する。
  - `locusprint` はワンタイム・インメモリ配信（1 回 `GET` 即消費、RAII ガードによる未消費時・異常時メモリ破棄、CORS ヘッダ非付与、`Cache-Control: private, no-store`、`script-src 'none'` 厳格 CSP ヘッダ）を徹底し、一時平文 HTML をディスクへ書き出さず、`tauri.conf.json` の CSP および `capabilities/default.json` の権限を一切緩和しない。
  - HTML 生成層と印刷エンジン実装は `PdfRenderer` trait 境界で分離し、Windows では `ICoreWebView2_16::PrintToPdfStream`（COM `IStream` を `pcbRead == 0` まで部分読み出し対応で全回収）を最優先、非対応時のみ `ICoreWebView2_7::PrintToPdf`（RAII 一時ファイル削除ガード必須）へフォールバックする。非表示ウィンドウ生成はデッドロック防止のため `async fn` コマンド＋タイムアウト＋RAII `close()` を厳守する。
  - HTML / PDF レポート出力時の非表示対象（金額・プライベートメモ・マスク座標）は CSS 非表示ではなく、HTML 生成段階で 1 バイトも出力しない構造的除外を行う。

### 4.2 エラーハンドリング・パニック保護規約

- **Rust 本番コードでのパニック誘発操作の原則禁止**：
  - 本番コード（`#[cfg(not(test))]`）において、**`.unwrap()`・`.expect()`・`panic!()`・`todo!()`・`unimplemented!()` の使用を原則禁止**とします。
  - エラーは `?` 演算子で上位へ伝播し、`thiserror` ベースの統一構造化エラー **`AppError`**（`code: ErrorCode` ＋ `message_key`〔＋任意パラメータ〕＋内部 `detail`、`00` 第3.3節）へ変換して Tauri Command 境界から返却します。
  - コンパイル時に不変条件が数学的に自明なケース（例：静的正規表現・定数変換）などでやむを得ず `.expect()` を使用する場合に限り、**「なぜパニックが絶対に起きないか」を説明する日本語コメントを必須記載**します（テストコード `#[cfg(test)]` 内での `.unwrap()` / `.expect()` は可読性のため許容）。
- **`[profile.release]` の `panic = "unwind"` 維持**：
  - [03_security_backup.md](03_security_backup.md) 第5.4節の要件に基づき、万一のパニック発生時にも `ZeroizeOnDrop` による鍵メモリ消去や一時資源の `Drop` を確実に実行させるため、`src-tauri/Cargo.toml` の `[profile.release]` では **`panic = "unwind"` を維持**します（`panic = "abort"` への変更禁止）。
- **React 側のエラーハンドリング**：
  - UI 分岐はエラー文字列の正規表現・部分一致ではなく、必ず `AppError.code`（`ErrorCode`）を唯一の判定基準とし、`message_key` をユーザー向けの分かりやすい日本語メッセージへマッピング表示します。

### 4.3 自動生成コードの保護（`src/ipc/`）

- `tauri-specta`（`=2.0.0-rc.30` ＋ `specta = "=2.0.0-rc.29"` ＋ `specta-typescript = "0.0.16"`、`v0.0.x` スパイク #2 確定）によって `src/ipc/bindings.ts` へ自動生成される TypeScript 型定義および Tauri `invoke` ラッパーは、**手動編集を全面禁止**とします。
- フロントエンド側でバックエンド DTO と同じ型を手動で二重定義することも禁止します。
- IPC インターフェースを変更する場合は、必ず **Rust 側の構造体・enum・Command 定義を単一の真実源（Single Source of Truth）として修正し、自動生成を再実行**して差分を取り込みます。
- **運用規約（スパイク #2 確定）**：
  - **厳格型検査の維持**：`src/ipc/bindings.ts` は `// @ts-nocheck` を付与せず出力し、TypeScript 厳格設定（`strict` / `noUnusedLocals` / `noUnusedParameters`）をそのまま通過する状態を維持します（`biome.json` および `typedoc.json` からは除外済）。
  - **更新とドリフト検知**：`src/ipc/bindings.ts` の明示的再生成は `LOCUSLOG_UPDATE_IPC=1` を付与したテスト実行（またはデバッグビルド起動時の自動出力）で行い、通常の `cargo test` で Rust 定義と `src/ipc/bindings.ts` の完全一致を検証して差分ドリフトを自動検知します。
  - **TypeDoc との整合注意点**：`typedoc.json` で `src/ipc/**` をドキュメント生成対象外としているため、`src/` 配下の公開 `export` 関数の引数・戻り値シグネチャへ `src/ipc/bindings.ts` の自動生成型を直接露出させると TypeDoc の未公開参照警告が発生します。自動生成型を扱う変換・フォーマット処理はモジュール内非公開ヘルパーとするか、フロントエンド側の公開インターフェース境界で整理して警告ゼロを維持します。

### 4.4 機微情報非出力・メモリ保護規約

- **ログ・エラー・デバッグ出力への機微情報出力厳禁**：
  - `logs/` 構造化 JSONL、エラーメッセージ（`AppError` の `message_key` / `detail` の双方）、および標準出力・デバッグ出力（`println!` / `eprintln!` / `dbg!` / `console.log` / `console.debug` 等）へ、以下の機微情報を**一切出力してはならない**。
    - マスターパスフレーズ・バックアップ用パスフレーズ・リカバリーキー
    - 暗号鍵（`Master DEK`、KEK、HKDF 派生サブ鍵、Raw Key hex）
    - `PRAGMA key` 文およびパラメータを含む生 SQL 文
    - イベントの感想本文・メモ全文・プライベートメモ・人物の自由メモ
  - ログへ記録してよい情報は、イベント ID・テーブル名・処理件数・所要時間・`ErrorCode`・安全な診断要約などの運用メタ情報に限定します（`02` 4.5 / `03` 4.1）。
- **デバッグ出力の残留禁止**：
  - 本番コードへの `dbg!`、`println!`、不要な `console.log` の残留を禁止します（正式な診断記録は Rust 側 `logging.rs` の構造化 JSONL ロガーのみを使用する）。
- **鍵・パスフレーズ型の `Zeroize` と `Debug` マスク**：
  - Rust 側で鍵バイト列・パスフレーズ文字列・`PRAGMA key` 組み立て用一時バッファを保持する型には **`Zeroize` / `ZeroizeOnDrop`** を必須適用します。
  - 鍵・パスフレーズ・リカバリーキーを含む構造体へ安易に `#[derive(Debug)]` を付与してはならず、手動 `impl fmt::Debug` で `"[REDACTED]"` 等へマスク出力する実装を徹底します。

### 4.5 ファイル分割・プラガブル拡張規約

- **新規解析・可視化カード追加時の「3点セット」厳守**（`04` 第2.2節準拠）：
  - 新しい統計指標・グラフ・地図レイヤーを追加する際は、既存のフィルタ・ガードレール・キャッシュ・レイアウト基盤へ散発的な分岐を増やさず、以下の **3点セット** を揃えて増設します。
    1. **Rust Analyzer 1モジュール**：共通 Query Builder と `AnalyticsFilter` を受け取り、`AnalyticsEnvelope<T>` を返す副作用なしの読取専用モジュール。
    2. **React Widget Registry 1エントリ**：`AnalyticsEnvelope<T>` の描画に専念するコンポーネントと、Registry メタデータ（`widget_id`, `view_id`, `density_tier`, `supported_widths`, `formula_doc_id` 等）の登録。
    3. **KaTeX 解説辞書 1エントリ**：`formula_doc_id` に対応する 5ブロック統一解説（一言サマリー・定義式＋実測代入式・前提条件・解釈上の注意点・次の確認アクション）。
- **ファイル肥大化の防止（分割目安）**：
  - 1ファイルが **目安 300〜400行を超えた段階** で、責務単位（ドメインサブモジュール、UI 子コンポーネント、カスタムフック、純粋フォーマッタ等）への分割を検討します。
  - ただし、自動生成ファイル（`src/ipc/`）、単一マイグレーション SQL（`0001_initial_schema.sql`）、統計ゴールデンテスト用フィクスチャ等の宣言的データは分割目安の対象外とします。

---

## 5. 命名規則

### 5.1 Rust 命名規則（公式規約準拠）

Rust 公式ガイドライン（RFC 430）に厳密準拠します。

| 対象 | 記法 | 具体例 |
| :--- | :--- | :--- |
| ファイル・モジュール・ディレクトリ | `snake_case` | `vault_store.rs`, `query_builder.rs`, `analytics/` |
| 関数・メソッド・Tauri Command | `snake_case` | `rebuild_event_fts`, `unlock_vault`, `compute_correlation_ranking` |
| ローカル変数・構造体フィールド | `snake_case` | `active_db_file`, `effective_n`, `privacy_radius_m` |
| 構造体・enum・enum バリアント・trait・型エイリアス | `PascalCase` | `AppError`, `ErrorCode::UnsupportedFutureSchema`, `MediaStore`, `AnalyticsEnvelope<T>` |
| 定数（`const`）・静的変数（`static`） | `SCREAMING_SNAKE_CASE` | `DEFAULT_BUSY_TIMEOUT_MS`, `HKDF_INFO_DB_V1` |
| クレート名・Cargo feature | `kebab-case` | `locus-log`, `bundled-sqlcipher-vendored-openssl` |

### 5.2 TypeScript / React / CSS 命名規則

| 対象 | 記法 | 具体例・補足 |
| :--- | :--- | :--- |
| React コンポーネント（ファイル＆シンボル） | `PascalCase.tsx` / `PascalCase` | `EmotionQuadrantCard.tsx`, `ReauthModal.tsx`, `EventDetailDrawer.tsx` |
| カスタムフック（ファイル＆関数） | `useXxx.ts` / `useXxx` | `useAnalyticsFilter.ts`, `useUnlockState.ts` |
| 一般モジュール・ユーティリティファイル | `camelCase.ts` | `formatCurrency.ts`, `widgetRegistry.ts`, `formulaDictionary.ts` |
| 関数・メソッド・ローカル変数 | `camelCase` | `formatAmbiguousDate`, `isDirtyForm`, `handleDrilldown` |
| 型（`type`）・`interface`・enum | `PascalCase` | `WidgetRegistryEntry`, `StatsCardHeaderProps`（`I` プレフィックスは付けない） |
| 定数（モジュールスコープ不変値） | `SCREAMING_SNAKE_CASE` | `MAX_RECOVERY_GROUPS`, `DEFAULT_VIEW_ID` |
| テストファイル | `*.test.ts` / `*.test.tsx` | `formatAmbiguousDate.test.ts`, `ReauthModal.test.tsx` |
| **CSS Variables デザイントークン** | **`--ll-*`**（kebab-case） | `--ll-bg-canvas`, `--ll-bg-surface`, `--ll-text-primary`, `--ll-accent-primary`, `--ll-border-subtle`（Dark / Light / Print 白地基準の切替を `screens/01` 5.1 準拠で統一） |

### 5.3 DB / JSON / IPC 命名規則

- **SQLite テーブル・カラム・制約・インデックス**（`02` 準拠）：
  - テーブル名：複数形 `snake_case`（例：`events`, `timeline_items`, `media_assets`, `region_baselines`）
  - カラム名：`snake_case`（例：`start_at_local`, `start_at_utc`, `total_cost_jpy`, `deleted_at`）
  - インデックス名：通常 `idx_<table_short>_<cols>`、一意 `uq_<table_short>_<purpose>`（例：`idx_events_start_utc`, `uq_persons_single_owner`）
  - マイグレーション SQL：`0001_initial_schema.sql` のように **4桁ゼロ埋め連番＋`snake_case` 識別名**
- **標準 JSON・設定 JSON・アーカイブ JSON**：
  - `data.json`（標準 JSON 正本）、`vault.json`、`dashboard_layout.json`、`manifest.json`、および `AnalyticsEnvelope<T>` のキー名はすべて **`snake_case`** で統一します（`02`〜`04` 準拠）。
- **Tauri IPC 境界（`v0.0.x` スパイク #2 確定）**：
  - **Tauri Command 名（Rust 側・IPC 識別子）**：Rust 準拠の **`snake_case`** とします（例：`spike_echo_dto`, `unlock_vault`）。
  - **IPC DTO フィールド名**：標準 JSON・設定 JSON・`AnalyticsEnvelope<T>` と一貫する **`snake_case` 統一** とし、Command ごとの混在（個別の `#[serde(rename_all = "camelCase")]` 等）を禁止します。
  - **自動生成される TypeScript 側コマンド呼び出し関数名**：`tauri-specta` 既定（`Casing::CamelCase`）に従い **`camelCase`** とします（例：`commands.spikeEchoDto(...)`）。これにより `5.2`（TS 関数名 `camelCase`）と `5.3`（IPC 識別子・JSON フィールド名 `snake_case`）の双方に整合させます。

---

## 6. Git 運用・コミット・バージョニング規約

### 6.1 コミットメッセージ（Conventional Commits）

コミット履歴から変更種別と意図を人間・AI の双方が即座に追跡できるよう、**Conventional Commits 形式＋簡潔な日本語要約**を採用します。

```text
<type>: <簡潔な日本語要約>
# 必要に応じてスコープ併記可: <type>(<scope>): <簡潔な日本語要約>
```

| プレフィックス | 用途 | コミットメッセージ例 |
| :--- | :--- | :--- |
| **`feat:`** | 新機能の追加 | `feat(events): クイック記録 Inbox モーダルと仮保存コマンドを追加` |
| **`fix:`** | バグ修正 | `fix(datetime): DST 境界日における start_at_utc 算出のオフセット誤りを修正` |
| **`docs:`** | 設計書・規約・README・Doc コメントのみの更新 | `docs: 開発・コーディング規約 06_coding_guidelines.md を新規作成` |
| **`refactor:`** | 外部挙動を変えないリファクタリング・ファイル分割 | `refactor(analytics): 共通 Query Builder から曖昧日時フィルタを抽出` |
| **`test:`** | テストコード・ゴールデンフィクスチャの追加／修正 | `test(analytics): Spearman タイ補正および FDR q値のゴールデンテストを追加` |
| **`chore:`** | ビルド設定・依存更新・衛生整備・ツール設定 | `chore: Cargo.toml の release プロファイルを panic = "unwind" へ変更` |
| **`style:`** | 動作・ロジックに影響しない整形・空白・フォーマット修正 | `style: rustfmt および Biome によるコードフォーマットを適用` |

- **粒度原則**：1コミット1関心事を基本とし、「機能追加」と「大規模フォーマット整形」や「設計書改訂」は可能な限り分離します。

### 6.2 タグ＆バージョニング運用

[01_requirements.md](01_requirements.md)（`6.4`）および [00_roadmap_and_progress.md](00_roadmap_and_progress.md)（第2章）の段階リリース計画と完全に連動させたバージョニングを運用します。

| バージョン帯・タグ | 位置づけ | スキーマ・データ互換ポリシー |
| :--- | :--- | :--- |
| **`v0.0.0`** | **設計書・開発規約策定完了ベースライン** | 設計書（`00`〜`06`・`screens/01`）と開発規約が揃った出発点タグ。 |
| **`v0.0.x`** | **技術スパイク・プロトタイプ検証** | 破壊的変更を許容（実データ本投入前）。スパイク結果と衛生整備を反復確定する期間。 |
| **`v0.1.0` 以降** | **データ本採用ライン（MVP〜`v1.0.0`）** | **SemVer（`MAJOR.MINOR.PATCH`）準拠**。実データの継続利用を保証し、DB スキーマ変更はすべて **Forward-only マイグレーション**（既出番号の変更・削除禁止＋事前自動 `VACUUM INTO` 退避）で保護する。 |

- リリース時は `package.json`・`src-tauri/Cargo.toml`・`src-tauri/tauri.conf.json` のバージョンを一致させたうえで、注釈付き Git タグ（例：`git tag -a v0.1.0 -m "v0.1.0 MVP リリース"`）を付与します。

### 6.3 コミット前チェックリスト

コミット（および PR / マージ）を実行する前に、変更領域に応じて以下のチェックを完了させます。

1. **Rust 静的チェック＆テスト**（`src-tauri/` 変更時）
   - [ ] `cargo fmt --check` が差分ゼロで通ること
   - [ ] `cargo clippy --all-targets` が警告ゼロで通ること
   - [ ] `cargo test` が全件合格すること
2. **フロントエンド静的チェック＆型検査**（`src/` 変更時）
   - [ ] Biome チェック（`biome check`）が警告・エラーゼロで通ること
   - [ ] `tsc --noEmit` が型エラーゼロで通ること
   - [ ] `src/ipc/` の自動生成ファイルを手動編集しておらず、最新 Rust 定義と同期していること
3. **ドキュメント整合確認**（`docs/specs/` 変更時）
   - [ ] 関連仕様の版数・相互リンク・`toc.yml`・`00_roadmap_and_progress.md` に矛盾がなく、DocFX ビルドがエラーなく通ること
4. **機微情報・不要ファイル非混入確認**（全コミット必須）
   - [ ] `git status` および `git diff --cached` を目視確認し、`*.llbak`、`vault.json`、`*.sqlite3`、`logs/`、`.env`、個人の実データ・実写真、不要な `dbg!` / `console.log` が一切含まれていないこと
