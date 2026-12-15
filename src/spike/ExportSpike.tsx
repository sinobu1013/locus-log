import { useState } from "react";
import {
  commands,
  type SpikeError_Serialize,
  type SpikeExportHtmlResponse,
  type SpikeExportMapBasemap,
  type SpikeExportPdfResponse,
} from "../ipc/bindings";
import type { MapBasemapMode, MapCaptureSnapshot } from "./MapLibreSpike";

/** `ExportSpike` コンポーネントの公開 Props（TypeDoc 警告回避のため自動生成型は露出しない）。 */
export interface ExportSpikeProps {
  /** ECharts のオフスクリーン白地キャプチャ PNG Data URL（未取得時は `null`）。 */
  echartsWhitePngUrl: string | null;
  /** MapLibre の地図キャプチャ情報（未取得時は `null`）。 */
  mapSnapshot: MapCaptureSnapshot | null;
  /** スパイク #4 パネル上から直接オフスクリーン白地 ECharts を生成するハンドラ。 */
  onCaptureWhiteECharts: () => void;
}

/** フロントエンドの背景地図モードを Rust IPC の `SpikeExportMapBasemap` 値へ変換する。 */
function toIpcBasemap(mode: MapBasemapMode | undefined): SpikeExportMapBasemap {
  switch (mode) {
    case "gsi_pale":
      return "gsi_pale";
    case "openfreemap_dark":
      return "open_free_map_dark";
    default:
      return "offline";
  }
}

/** 構造化エラー `SpikeError` の `code` に基づき日本語メッセージを解決する（`06` 4.2規約）。 */
function formatExportError(error: SpikeError_Serialize): string {
  const detailSuffix = error.detail ? ` — ${error.detail}` : "";
  switch (error.code) {
    case "ValidationFailed":
      return `入力エラー (${error.message_key})${detailSuffix}`;
    case "NotFound":
      return `対象が見つかりません (${error.message_key})${detailSuffix}`;
    case "ExportFailed":
      return `出力エラー (${error.message_key})${detailSuffix}`;
    case "Timeout":
      return `タイムアウト (${error.message_key})${detailSuffix}`;
    case "Internal":
      return `内部エラー (${error.message_key})${detailSuffix}`;
  }
}

/** バイト数を読みやすい KB / MB 表記へ整形する。 */
function formatBytes(bytes: number): string {
  if (bytes >= 1024 * 1024) {
    return `${(bytes / (1024 * 1024)).toFixed(2)} MiB (${bytes.toLocaleString("ja-JP")} B)`;
  }
  return `${Math.round(bytes / 1024).toLocaleString("ja-JP")} KB (${bytes.toLocaleString("ja-JP")} B)`;
}

/**
 * 技術スパイク #4：単一自己完結 HTML 生成 ＋ WebView2 サイレント PDF 生成（`PrintToPdfStream`）
 * の実機検証パネル。
 *
 * スパイク #3 で取得した ECharts 白地 PNG および MapLibre 地図 PNG を Rust コマンドへ渡し、
 * プライバシー制御（座標マスク・金額非表示・プライベートメモ非表示）と 2MB 超過 HTML の
 * `locusprint` 経由 PDF 化を検証する。
 */
export function ExportSpike({
  echartsWhitePngUrl,
  mapSnapshot,
  onCaptureWhiteECharts,
}: ExportSpikeProps) {
  const [reportTitle, setReportTitle] = useState("2025年 行動ログ振り返りレポート");
  const [includeMockPhoto, setIncludeMockPhoto] = useState(true);
  const [paddingKb, setPaddingKb] = useState<number>(0);

  // プライバシー保護既定 ON（全マスク ON で安全側に倒す）
  const [maskCoordinates, setMaskCoordinates] = useState(true);
  const [hideCosts, setHideCosts] = useState(true);
  const [hidePrivateMemo, setHidePrivateMemo] = useState(true);

  const [busyMode, setBusyMode] = useState<"html" | "pdf" | null>(null);
  const [htmlResult, setHtmlResult] = useState<SpikeExportHtmlResponse | null>(null);
  const [pdfResult, setPdfResult] = useState<SpikeExportPdfResponse | null>(null);
  const [errorMessage, setErrorMessage] = useState<string | null>(null);

  function buildPayload() {
    return {
      report_title: reportTitle,
      echarts_png_data_url: echartsWhitePngUrl,
      map_png_data_url: mapSnapshot?.dataUrl ?? null,
      map_basemap: toIpcBasemap(mapSnapshot?.basemapMode),
      include_mock_photo: includeMockPhoto,
      padding_kb: paddingKb > 0 ? paddingKb : null,
      privacy: {
        mask_coordinates: maskCoordinates,
        hide_costs: hideCosts,
        hide_private_memo: hidePrivateMemo,
      },
    };
  }

  async function handleExportHtml() {
    setBusyMode("html");
    setErrorMessage(null);
    try {
      const res = await commands.spikeExportHtml(buildPayload());
      if (res.status === "ok") {
        setHtmlResult(res.data);
      } else {
        setErrorMessage(formatExportError(res.error));
      }
    } catch (err: unknown) {
      setErrorMessage(`HTML 出力呼び出し失敗: ${String(err)}`);
    } finally {
      setBusyMode(null);
    }
  }

  async function handleExportPdf() {
    setBusyMode("pdf");
    setErrorMessage(null);
    try {
      const res = await commands.spikeExportPdf(buildPayload());
      if (res.status === "ok") {
        setPdfResult(res.data);
      } else {
        setErrorMessage(formatExportError(res.error));
      }
    } catch (err: unknown) {
      setErrorMessage(`PDF 生成呼び出し失敗: ${String(err)}`);
    } finally {
      setBusyMode(null);
    }
  }

  return (
    <div className="spike-stack">
      <section className="spike-card">
        <div className="spike-card-header">
          <h2>1. 連携済みスナップショット（スパイク #3 実物静止画）</h2>
          <div className="spike-controls">
            <button type="button" onClick={onCaptureWhiteECharts}>
              白地 ECharts を即時生成（オフスクリーン）
            </button>
          </div>
        </div>

        <div className="spike-export-assets">
          <div className="spike-asset-box">
            <p className="spike-status">
              <strong>ECharts 白地 PNG:</strong>{" "}
              {echartsWhitePngUrl
                ? `取得済み（約 ${Math.round(echartsWhitePngUrl.length / 1024)} KB）`
                : "未取得（上ボタンまたはスパイク #3 から生成可能）"}
            </p>
            {echartsWhitePngUrl && (
              <img
                src={echartsWhitePngUrl}
                alt="連携済み ECharts 白地 PNG"
                className="spike-snapshot-img"
              />
            )}
          </div>

          <div className="spike-asset-box">
            <p className="spike-status">
              <strong>MapLibre 地図 PNG:</strong>{" "}
              {mapSnapshot
                ? `取得済み（約 ${Math.round(mapSnapshot.dataUrl.length / 1024)} KB / モード: ${mapSnapshot.basemapMode}）`
                : "未取得（スパイク #3 の「地図静止画キャプチャ」で連携可能）"}
            </p>
            {mapSnapshot && (
              <>
                <img
                  src={mapSnapshot.dataUrl}
                  alt="連携済み MapLibre 地図 PNG"
                  className="spike-snapshot-img"
                />
                <p className="spike-status">適用予定クレジット: {mapSnapshot.attributionText}</p>
              </>
            )}
          </div>
        </div>
      </section>

      <section className="spike-card">
        <h2>2. 出力設定・プライバシー制御・2MB 超過ストレステスト</h2>

        <div className="row">
          <label htmlFor="spike4-title">レポートタイトル</label>
          <input
            id="spike4-title"
            className="spike-input-wide"
            value={reportTitle}
            onChange={(e) => setReportTitle(e.currentTarget.value)}
          />
        </div>

        <div className="row">
          <label className="spike-checkbox">
            <input
              type="checkbox"
              checked={maskCoordinates}
              onChange={(e) => setMaskCoordinates(e.currentTarget.checked)}
            />
            座標マスク ON（生緯度経度を 1 バイトも出力しない）
          </label>
          <label className="spike-checkbox">
            <input
              type="checkbox"
              checked={hideCosts}
              onChange={(e) => setHideCosts(e.currentTarget.checked)}
            />
            金額非表示 ON（金額・合計・費用列を完全除外）
          </label>
          <label className="spike-checkbox">
            <input
              type="checkbox"
              checked={hidePrivateMemo}
              onChange={(e) => setHidePrivateMemo(e.currentTarget.checked)}
            />
            プライベートメモ非表示 ON（本文を完全除外）
          </label>
        </div>

        <div className="row">
          <label className="spike-checkbox">
            <input
              type="checkbox"
              checked={includeMockPhoto}
              onChange={(e) => setIncludeMockPhoto(e.currentTarget.checked)}
            />
            添付写真モック（`sample_png`）を Base64 同梱
          </label>
          <label htmlFor="spike4-padding">2MB 超過パディング:</label>
          <select
            id="spike4-padding"
            value={paddingKb}
            onChange={(e) => setPaddingKb(Number(e.currentTarget.value))}
          >
            <option value={0}>なし（標準サイズ）</option>
            <option value={2600}>
              2,600 KB 追加（&gt; 2.5 MiB・NavigateToString 上限突破検証）
            </option>
          </select>
        </div>

        <div className="row">
          <button
            type="button"
            disabled={busyMode !== null}
            onClick={() => void handleExportHtml()}
          >
            {busyMode === "html" ? "HTML 出力中..." : "単一 HTML 出力（%TEMP%\\locuslog_spike4）"}
          </button>
          <button type="button" disabled={busyMode !== null} onClick={() => void handleExportPdf()}>
            {busyMode === "pdf"
              ? "WebView2 サイレント PDF 生成中..."
              : "WebView2 サイレント PDF 生成（PrintToPdfStream）"}
          </button>
        </div>

        {errorMessage && (
          <p role="alert" className="spike-error">
            {errorMessage}
          </p>
        )}
      </section>

      <section className="spike-card">
        <h2>3. 実行結果サマリー（出力先はすべて %TEMP% 配下）</h2>

        {htmlResult ? (
          <pre className="spike-pre">
            {[
              "[HTML 出力成功]",
              `output_path     : ${htmlResult.output_path}`,
              `html_byte_size  : ${formatBytes(htmlResult.html_byte_size)}`,
              `exceeds_2mb     : ${String(htmlResult.exceeds_2mb)}`,
              `attributions    : ${htmlResult.applied_attributions.join(" / ")}`,
            ].join("\n")}
          </pre>
        ) : (
          <p className="spike-status">HTML 出力：未実行</p>
        )}

        {pdfResult ? (
          <pre className="spike-pre">
            {[
              "[PDF 生成成功]",
              `output_path     : ${pdfResult.output_path}`,
              `html_byte_size  : ${formatBytes(pdfResult.html_byte_size)}`,
              `pdf_byte_size   : ${formatBytes(pdfResult.pdf_byte_size)}`,
              `used_stream_api : ${String(pdfResult.used_stream_api)} (true = ICoreWebView2_16::PrintToPdfStream)`,
              `pdf_header_valid: ${String(pdfResult.pdf_header_valid)} (%PDF- マジックバイト検証)`,
              `exceeds_2mb     : ${String(pdfResult.exceeds_2mb)}`,
              `attributions    : ${pdfResult.applied_attributions.join(" / ")}`,
            ].join("\n")}
          </pre>
        ) : (
          <p className="spike-status">PDF 生成：未実行</p>
        )}
      </section>
    </div>
  );
}
