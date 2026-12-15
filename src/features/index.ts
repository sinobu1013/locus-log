/**
 * 画面機能領域（`src/features/`）の骨格定義。
 *
 * `00` 3.1規約に基づき、解錠画面および各主要画面機能の領域識別子を定義する。
 * `06` 4.3規約に従い、TypeDoc 警告ゼロを維持するため `src/ipc/bindings.ts` の
 * 自動生成型は本モジュールの公開シグネチャへ露出しない。
 */

/** LocusLog の 10 画面機能領域を表す識別子。 */
export type FeatureAreaId =
  | "unlock"
  | "overview"
  | "map"
  | "lab"
  | "wrapped"
  | "events"
  | "masters"
  | "trash"
  | "settings"
  | "export";

/** 各画面機能領域のナビゲーション骨格メタ情報。 */
export interface FeatureAreaDescriptor {
  /** 機能領域の安定識別子。 */
  readonly id: FeatureAreaId;
  /** UI 表示用の日本語名称。 */
  readonly label: string;
  /** 本実装の予定リリースバージョン。 */
  readonly targetVersion: "v0.1.0" | "v0.2.0" | "v0.3.0" | "v0.4.0";
}

/**
 * `00` 3.1規約で規定された 10 画面機能領域の一覧。
 *
 * `TODO(v0.1.0):` メインシェル実装時に各サブディレクトリおよびルートコンポーネントを接続する。
 */
export const FEATURE_AREAS: readonly FeatureAreaDescriptor[] = [
  { id: "unlock", label: "解錠・認証", targetVersion: "v0.2.0" },
  { id: "overview", label: "概要 KPI", targetVersion: "v0.1.0" },
  { id: "map", label: "多層地図探索", targetVersion: "v0.3.0" },
  { id: "lab", label: "統計・相関ラボ", targetVersion: "v0.3.0" },
  { id: "wrapped", label: "期間サマリー", targetVersion: "v0.4.0" },
  { id: "events", label: "イベント記録", targetVersion: "v0.1.0" },
  { id: "masters", label: "マスタ管理", targetVersion: "v0.1.0" },
  { id: "trash", label: "ゴミ箱", targetVersion: "v0.1.0" },
  { id: "settings", label: "設定", targetVersion: "v0.1.0" },
  { id: "export", label: "HTML / PDF 出力", targetVersion: "v0.4.0" },
];
