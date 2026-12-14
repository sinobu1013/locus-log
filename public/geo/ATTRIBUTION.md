# 同梱地理データ出典・加工記録（`public/geo/`）

## `japan_prefectures_n03.geojson`

- **元データ（原典）**：国土交通省 国土数値情報（行政区域データ：N03）
  - URL：<https://nlftp.mlit.go.jp/ksj/>
- **軽量化・都道府県統合データ取得元**：スマートニュース メディア研究所 `smartnews-smri/japan-topography`
  - ファイル：`data/municipality/geojson/s0001/prefectures.json`（簡素化 0.1%、都道府県単位へ結合済）
  - URL：<https://github.com/smartnews-smri/japan-topography>
  - 利用条件：商用・非商用を問わず無償利用可（加工者クレジット任意。原典である国土交通省のクレジット記載必須）。
- **LocusLog での加工内容**：
  1. `N03_001`（都道府県名）から JIS X 0401 都道府県コード 2桁文字列（`"01"`〜`"47"`）を付与し、属性を `pref_code`・`pref_name` の 2 項目へ正規化（あわせて MapLibre `feature-state` 用に数値 `id` `1`〜`47` を付与）。
  2. 座標を小数点以下 4 桁（約 11m 精度）へ丸め、改行・余白を最小化してアプリ同梱サイズを軽量化。
- **アプリ内および HTML / PDF 出力時の必須出典表記**：
  - 「出典：国土数値情報（行政区域データ）国土交通省を加工して作成」
