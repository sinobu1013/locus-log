# LocusLog 設計ドキュメント

**LocusLog**（リポジトリ：`locus-log`）は、旅行・映画・デート・イベント・ちょっとしたお出かけまで、幅広い「お出かけ・出来事の軌跡」を詳細に記録し、**理系が眺めて楽しいダッシュボード（グラフ・表・地図・数式解析）**で振り返るための個人用ライフログ／旅行データベースです。

---

## ドキュメント一覧

| No. | ドキュメント | 対象ファイル | 版数・ステータス | 概要 |
| :-: | :--- | :--- | :-: | :--- |
| 00 | **ロードマップ・進捗管理** | [00_roadmap_and_progress.md](specs/00_roadmap_and_progress.md) | `v0.1.2`<br>運用中 | 現在地サマリー、段階リリース計画＆受け入れ基準（`TBD-07`）、共通実装規約・3層自動ドキュメント方針、進捗チェックリスト、横断 TBD 台帳 |
| 01 | **要件定義書** | [01_requirements.md](specs/01_requirements.md) | `v0.2.1`<br>策定済 | コンセプト、システム全体構成、記録データ方針、主要機能・非機能要件、未確定事項（TBD） |
| 02 | **DB・データフォーマット設計書** | [02_db_and_data_format.md](specs/02_db_and_data_format.md) | `v0.2`<br>策定済 | テーブル構造、ER図、曖昧日時・経県値・論理削除・FTS5、JSON拡張枠、標準JSONスキーマ |
| 03 | **セキュリティ・バックアップ設計書** | [03_security_backup.md](specs/03_security_backup.md) | `v0.2`<br>策定済 | 脅威モデル、2層エンベロープ鍵階層、リカバリーキー、SQLCipher ON/OFF切替、`.llbak` 3層運用・安全リストア |
| 04 | **解析・可視化・数式設計書** | [04_analytics_math.md](specs/04_analytics_math.md) | `v0.2`<br>策定済 | 解析アーキテクチャ、2層UX・レイアウト、統計ガードレール、可視化ライブラリ、4階層数式モデル・ウィジェットカタログ |
| 05 | **UIアーキテクチャ・画面骨格設計書** | [screens/01_ui_architecture.md](specs/screens/01_ui_architecture.md) | `v0.1.1`<br>策定済 | 共通ナビゲーション骨格、認証・ロック時下書き退避遷移、入力体験骨格、テーマ・Simple×Lab・レイアウト編集、必須モーダル契約 |
| 06 | **開発・コーディング規約** | [06_coding_guidelines.md](specs/06_coding_guidelines.md) | `v0.1`<br>策定済 | フォーマッタ・Linter（`rustfmt`/`clippy`/Biome）、日本語Docコメント＆3層自動ドキュメント生成、MVVM・安全境界、命名規則、Git運用 |

---

## ドキュメントのビルド・プレビュー方法

本ドキュメントは **Markdown + Mermaid + DocFX（.NET 8 / DocFX 2.81.0 互換）** で管理しています。

```powershell
# 仕様書一式をビルドし、1冊のPDF（_site/specs/LocusLog_Specs.pdf）を出力
.\docs\make_pdf.ps1

# ローカルWebサーバーでプレビュー（既定ポート: 8080）
.\docs\make_pdf.ps1 -Serve
```
