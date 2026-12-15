/**
 * 汎用 UI 部品（`src/components/`）の骨格定義。
 *
 * `00` 3.1規約に基づき、モーダル・ドロワー・2 軸スコアグリッド・曖昧日時入力・
 * 統一エラーバナー等の共通 UI 契約を配置する。
 */

/**
 * 統一構造化エラー表示コンポーネントへ渡す表示用モデル。
 *
 * `06` 4.2規約・4.3規約に従い、`src/ipc/bindings.ts` の自動生成型へ直接依存せず、
 * 機械判定コード（`snake_case`）と日本語案内文を分離して保持する。
 */
export interface ErrorAlertDisplay {
  /** Rust 側 `ErrorCode` に対応する機械判定コード（例：`"validation_failed"`）。 */
  readonly code: string;
  /** 解決済みのユーザー向け日本語案内文。 */
  readonly message: string;
  /** 補足アクション案内（任意）。 */
  readonly hint?: string;
}
