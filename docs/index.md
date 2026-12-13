# LocusLog 設計ドキュメント

**LocusLog**（リポジトリ：`locus-log`）は、旅行・映画・デート・イベント・ちょっとしたお出かけまで、幅広い「お出かけ・出来事の軌跡」を詳細に記録し、**理系が眺めて楽しいダッシュボード（グラフ・表・地図・数式解析）**で振り返るための個人用ライフログ／旅行データベースです。

---

## ドキュメント一覧

| No. | ドキュメント | 対象ファイル | ステータス | 概要 |
| :-: | :--- | :--- | :-: | :--- |
| 01 | **要件定義書** | [01_requirements.md](specs/01_requirements.md) | 初版作成済 | コンセプト、システム全体構成、記録データ方針、主要機能・非機能要件、未確定事項（TBD） |
| 02 | **DB・データフォーマット設計書** | [02_db_and_data_format.md](specs/02_db_and_data_format.md) | 初版作成済 | テーブル構造、ER図、JSON拡張枠、他アプリ移植・Web連携用標準JSONスキーマ |
| 03 | **セキュリティ・バックアップ設計書** | [03_security_backup.md](specs/03_security_backup.md) | 初版作成済 | 暗号化方式、鍵導出、リカバリーキー、ON/OFF切替、バックアップ世代管理・リストア |
| 04 | **解析・可視化・数式設計書** | [04_analytics_math.md](specs/04_analytics_math.md) | 初版作成済 | 解析アーキテクチャ、2層UX・レイアウト、統計ガードレール、可視化ライブラリ、数式モデル・ウィジェットカタログ |
| 05 | **UIアーキテクチャ・画面骨格設計書** | [screens/01_ui_architecture.md](specs/screens/01_ui_architecture.md) | 初版作成済 | 共通ナビゲーション骨格、認証・ロック時下書き退避遷移、入力体験骨格、テーマ・Simple×Lab・レイアウト編集、必須モーダル契約 |

---

## ドキュメントのビルド・プレビュー方法

本ドキュメントは **Markdown + Mermaid + DocFX（.NET 8 / DocFX 2.81.0 互換）** で管理しています。

```powershell
# 仕様書一式をビルドし、1冊のPDF（_site/specs/LocusLog_Specs.pdf）を出力
.\docs\make_pdf.ps1

# ローカルWebサーバーでプレビュー（既定ポート: 8080）
.\docs\make_pdf.ps1 -Serve
```
