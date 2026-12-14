# AGENTS.md — LocusLog AI エージェント参照ハブ

本ファイルは、LocusLog リポジトリで作業する AI エージェントが**実装・調査・修正に着手する前に必ず参照すべき正本と厳守ルール**を集約したエントリポイントです。詳細な判断は必ず下記の正本ドキュメントを参照してください。

## 1. 必読の正本ドキュメント

作業開始前に、必ず以下の2本を確認してください。

- **進捗・ロードマップ・TBD 台帳（最優先）**：`docs/specs/00_roadmap_and_progress.md`
  - 現在地サマリー、段階リリース計画（`v0.0.x`〜`v1.0.0`）、共通実装の器（ディレクトリ構成・型契約・`AppError`・テスト3本柱・3層ドキュメント生成）、フェーズ別チェックリスト、全41件横断 TBD 台帳。
- **開発・コーディング規約（実装時の必読基準）**：`docs/specs/06_coding_guidelines.md`
  - フォーマッタ／静的解析、日本語 Doc コメント規約、安全・アーキテクチャ境界、命名規則、Git 運用。

領域別の仕様判断は以下の正本を参照します（未確定事項 TBD を推測で決め打ちしないこと）：

- 要件定義：`docs/specs/01_requirements.md`
- DB・データフォーマット：`docs/specs/02_db_and_data_format.md`
- セキュリティ・バックアップ：`docs/specs/03_security_backup.md`
- 解析・可視化・数式：`docs/specs/04_analytics_math.md`
- UI アーキテクチャ・画面骨格：`docs/specs/screens/01_ui_architecture.md`

## 2. 厳守すべきアーキテクチャ・安全境界

1. **ランニングコスト完全 0 円・寛容型 OSS 厳守**
   - 有償クラウド・常駐サーバー・非寛容ライセンス依存を導入しない。
2. **厳格な MVVM 境界**
   - `src/`（React / TypeScript）で直接 SQL 実行、統計・数式・金額丸め計算の実装、ローカル実ファイルパス直参照、WebView ストレージ（`localStorage` / `sessionStorage` / `IndexedDB`）への下書き平文保存を行わない。
   - `src-tauri/src/commands/` は薄層に徹底し、業務ロジックは各ドメイン層（`db/`, `crypto/`, `media/`, `analytics/`, `backup/`, `external/`）へ委譲する。
3. **Rust パニック保護と統一エラー契約**
   - Rust 本番コード（`#[cfg(not(test))]`）での `.unwrap()` / `.expect()` / `panic!()` / `todo!()` / `unimplemented!()` は原則禁止。`?` 演算子と統一構造化エラー `AppError` で返却する。
   - `src-tauri/Cargo.toml` の `[profile.release]` は `ZeroizeOnDrop` 確実実行のため **`panic = "unwind"` を維持**する（`panic = "abort"` 禁止）。
4. **自動生成コードの保護（`src/ipc/`）**
   - `src/ipc/` 配下の自動生成ファイルは**手動編集禁止**。フロントエンド側での DTO 二重定義も禁止し、常に Rust 側定義を単一の真実源（Single Source of Truth）とする。
5. **機微情報非出力・メモリ保護・`dev` / `release` 完全分離**
   - パスフレーズ・リカバリーキー・暗号鍵・`PRAGMA key`・生 SQL・感想本文／プライベートメモをログ・エラー・標準出力へ一切出力しない。
   - 鍵・パスフレーズ型には `Zeroize` / `ZeroizeOnDrop` と手動 `Debug` マスクを必須適用する。
   - DB・設定・メディア・ログ・OS 鍵ストアサービス名は常に `dev` と `release` で物理分離する。
6. **CSP / Capabilities 最小権限維持**
   - `src-tauri/tauri.conf.json` で `"csp": null` を禁止し、本番 `csp` と開発専用 `devCsp` を分離して最小権限を維持する。
   - 将来のカスタムプロトコル配信（スパイク #2）や ECharts / MapLibre GL JS / KaTeX（スパイク #3）で必要となるディレクティブや `src-tauri/capabilities/default.json` の権限は、該当スパイク・実装時に最小範囲のみ追加する。外部 API 通信（Open-Meteo 等）は Rust 側で実行し WebView の `connect-src` へ安易に追加しない。
7. **コメント・拡張・文字コード規約**
   - コメント・Doc コメントは日本語で Why と仕様参照（例：`03 5.4規約`）を記述し、無期限 `TODO` を禁止する（`TODO(v0.x.0):` / `TODO(<TBD-ID>):` 形式）。
   - 新規解析・可視化カードは「Rust Analyzer ＋ React Widget Registry ＋ KaTeX 解説辞書」の 3点セットで追加する。
   - テキストファイルは原則 **UTF-8（BOM なし）・LF** 統一。ただし Windows PowerShell 5.1 互換のため **`*.ps1`（特に `docs/make_pdf.ps1`）は UTF-8（BOM 付き）・LF を維持**すること。

## 3. 進捗台帳の逐一更新・Git 運用

- 仕様改訂・技術スパイク・実装タスク完了時は、必ず `docs/specs/00_roadmap_and_progress.md` の **第1.3節（現在地サマリー）・第4章（チェックリスト）・必要に応じて第5章（TBD 台帳）・改訂履歴（版数インクリメント）** を更新する。
- コミットメッセージは Conventional Commits＋簡潔な日本語要約（例：`chore: ...`, `feat(events): ...`, `docs: ...`）を使用する。
- コミット前に `git status` を確認し、`*.llbak`, `vault.json`, `*.sqlite3*`, `logs/`, `.env`, `docs/api-ts/`, `docs/_site/` 等の除外対象が混入していないことを確認する。

## 4. 標準チェック＆3層自動ドキュメント生成コマンド

```powershell
# 品質チェック一括（Biome + tsc + rustfmt + clippy）
npm run check

# 個別品質チェック・ビルド
npm run check:biome
npm run format:biome
npm run typecheck
npm run check:rust
npm run build
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml

# 3層自動ドキュメント生成（出力先はすべて .gitignore 除外）
npm run docs:specs   # 第1層: DocFX HTML + PDF (docs/_site/)
npm run docs:rust    # 第2層: rustdoc (src-tauri/target/doc/)
npm run docs:ts      # 第3層: TypeDoc (docs/api-ts/)
npm run docs:all     # 3層一括生成
```
