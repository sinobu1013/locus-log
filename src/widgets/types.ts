/**
 * Widget Registry および KaTeX 5 ブロック解説辞書の骨格型定義。
 *
 * `04` 2.2規約および `06` 4.5規約（新規解析・可視化カード追加時の 3 点セット契約：
 * Rust Analyzer ＋ React Widget Registry ＋ KaTeX 解説辞書）のフロントエンド側契約を定める。
 */

/** ダッシュボードの密度切替層（`screens/01` 規約）。 */
export type WidgetDensityTier = "simple" | "lab";

/** Phase 1 レイアウト編集モードで許容する離散 3 段階カード幅（`04` 規約）。 */
export type WidgetWidthSpan = 1 | 2 | "full";

/** ウィジェットが属するダッシュボードビュー識別子。 */
export type WidgetViewId = "overview" | "map" | "lab" | "wrapped";

/**
 * Widget Registry へ登録する各可視化カードのメタデータ契約。
 *
 * `TODO(v0.3.0):` 実描画コンポーネントおよび `AnalyticsEnvelope<T>` バインディングを接続する。
 */
export interface WidgetRegistryEntry {
  /** カードの一意識別子（`dashboard_layout.json` 保存キーと一致させる）。 */
  readonly widgetId: string;
  /** 所属するダッシュボードビュー。 */
  readonly viewId: WidgetViewId;
  /** 表示タイトル。 */
  readonly title: string;
  /** 対象密度層（`simple` または `lab`）。 */
  readonly densityTier: WidgetDensityTier;
  /** レイアウト編集時に選択可能な幅の一覧。 */
  readonly supportedWidths: readonly WidgetWidthSpan[];
  /** `?` アイコンから参照する KaTeX 5 ブロック解説辞書 ID（統計カードは必須）。 */
  readonly formulaDocId?: string;
}

/**
 * KaTeX 5 ブロック統一解説辞書の 1 エントリ契約（`06` 4.5規約）。
 *
 * すべての統計・相関カードで統一された誠実性解説を提供する。
 */
export interface FormulaDocEntry {
  /** 解説エントリの一意識別子。 */
  readonly id: string;
  /** 指標・検定の日本語名称。 */
  readonly title: string;
  /** 1. 一言サマリー。 */
  readonly summary: string;
  /** 2. 定義式（KaTeX LaTeX 文字列）。 */
  readonly formulaLatex: string;
  /** 3. 統計的前提条件。 */
  readonly assumptions: readonly string[];
  /** 4. 解釈上の注意点（相関と因果の分離、小標本注意等）。 */
  readonly caveats: readonly string[];
  /** 5. 次の確認アクション。 */
  readonly nextActions: readonly string[];
}
