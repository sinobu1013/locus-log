//! 技術スパイク #4：HTML / PDF カスタマイズ出力方式 PoC モジュール。
//!
//! 案A（Rust 単一自己完結 HTML 生成 ＋ WebView2 `ICoreWebView2_16::PrintToPdfStream` 最優先＋
//! `ICoreWebView2_7::PrintToPdf` フォールバック）および専用ワンタイム・インメモリプロトコル
//! `locusprint` による 2MB 上限回避・一時平文ファイルゼロ化を検証する。

pub mod html_builder;
pub mod pdf_renderer;
pub mod protocol;

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::time::{SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::spike_export::html_builder::build_report_html;
use crate::spike_export::pdf_renderer::{PdfRenderer, WebView2PdfRenderer};
use crate::spike_ipc::{SpikeError, SpikeErrorCode};

/// 出力ファイル名の衝突防止用連番カウンタ。
static OUTPUT_FILE_SEQ: AtomicU64 = AtomicU64::new(1);

/// 地図静止画の背景タイルモード（出典クレジット自動刻印の正本判定に使用）。
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SpikeExportMapBasemap {
    /// 完全オフライン（同梱 N03 ポリゴンのみ）。
    Offline,
    /// 国土地理院 淡色タイル背景。
    GsiPale,
    /// OpenFreeMap ダーク背景。
    OpenFreeMapDark,
}

/// 出力時のプライバシー制御フラグ。
///
/// ON となった項目は CSS 非表示ではなく、HTML 生成段階で 1 バイトも出力しない構造的除外を行う。
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type, PartialEq, Eq)]
pub struct SpikeExportPrivacyOptions {
    /// 緯度経度の生数値を出力せず概略エリア名のみへマスクする。
    pub mask_coordinates: bool,
    /// 金額・合計費用・費用列をレポートから完全除外する。
    pub hide_costs: bool,
    /// プライベートメモ本文および欄をレポートから完全除外する。
    pub hide_private_memo: bool,
}

/// HTML / PDF 出力 PoC 共通の入力 DTO（`06` 5.3規約に従い `snake_case` 統一）。
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct SpikeExportRequest {
    /// レポートタイトル（空文字は `ValidationFailed`）。
    pub report_title: String,
    /// スパイク #3（ECharts 白地オフスクリーン）から受け取った PNG Data URL。
    pub echarts_png_data_url: Option<String>,
    /// スパイク #3（MapLibre Canvas）から受け取った PNG Data URL。
    pub map_png_data_url: Option<String>,
    /// 地図静止画の背景モード（出典クレジット自動刻印用）。
    pub map_basemap: SpikeExportMapBasemap,
    /// `MockMediaStore` のサンプル写真を Base64 同梱するか。
    pub include_mock_photo: bool,
    /// 2MB 超過ストレステスト用の追加パディングサイズ（KB、任意・上限 8192）。
    pub padding_kb: Option<u32>,
    /// プライバシー制御フラグ群。
    pub privacy: SpikeExportPrivacyOptions,
}

/// 単一自己完結 HTML 出力コマンドの応答 DTO。
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct SpikeExportHtmlResponse {
    /// 出力先 HTML ファイルのフルパス（`%TEMP%\locuslog_spike4\...`）。
    pub output_path: String,
    /// 生成された HTML のバイトサイズ。
    pub html_byte_size: u64,
    /// `NavigateToString` 上限目安（2 MiB）を超過しているか。
    pub exceeds_2mb: bool,
    /// 自動刻印された出典クレジット文字列一覧。
    pub applied_attributions: Vec<String>,
}

/// WebView2 サイレント PDF 生成コマンドの応答 DTO。
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct SpikeExportPdfResponse {
    /// 出力先 PDF ファイルのフルパス（`%TEMP%\locuslog_spike4\...`）。
    pub output_path: String,
    /// レンダリング元となった単一 HTML のバイトサイズ。
    pub html_byte_size: u64,
    /// 生成された PDF のバイトサイズ。
    pub pdf_byte_size: u64,
    /// `ICoreWebView2_16::PrintToPdfStream`（メモリ完結ストリーム API）を使用したか。
    pub used_stream_api: bool,
    /// 出力 PDF 先頭が `%PDF-` マジックバイトで始まるか。
    pub pdf_header_valid: bool,
    /// レンダリング元 HTML が 2 MiB を超過していたか。
    pub exceeds_2mb: bool,
    /// 自動刻印された出典クレジット文字列一覧。
    pub applied_attributions: Vec<String>,
}

/// PoC 出力先ディレクトリ（`%TEMP%\locuslog_spike4`）を解決して作成する。
pub fn ensure_spike_output_dir() -> Result<PathBuf, SpikeError> {
    let dir = std::env::temp_dir().join("locuslog_spike4");
    fs::create_dir_all(&dir).map_err(|err| SpikeError {
        code: SpikeErrorCode::ExportFailed,
        message_key: "spike.export.output_dir_failed".to_string(),
        detail: Some(format!("failed to create temp output dir: {err}")),
    })?;
    Ok(dir)
}

/// 一意な出力ファイルパスを生成する。
fn next_output_path(dir: &Path, extension: &str) -> PathBuf {
    let millis = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_millis())
        .unwrap_or(0);
    let seq = OUTPUT_FILE_SEQ.fetch_add(1, Ordering::Relaxed);
    dir.join(format!("locuslog_spike4_{millis}_{seq}.{extension}"))
}

/// 任意の `PdfRenderer` 実装を用いて HTML 生成 → PDF 化 → ヘッダ検証 → ファイル保存を行うオーケストレータ。
///
/// 統合テストからモック `PdfRenderer` を注入して検証できるよう、Tauri Command 本体から分離する。
pub async fn execute_pdf_export_with_renderer<R: PdfRenderer>(
    renderer: &R,
    input: &SpikeExportRequest,
    output_dir: &Path,
) -> Result<SpikeExportPdfResponse, SpikeError> {
    let built = build_report_html(input)?;
    let rendered = renderer.render_html_to_pdf(built.html.into_bytes()).await?;

    let pdf_header_valid = rendered.pdf_bytes.starts_with(b"%PDF-");
    if !pdf_header_valid {
        return Err(SpikeError {
            code: SpikeErrorCode::ExportFailed,
            message_key: "spike.export.invalid_pdf_header".to_string(),
            detail: Some("rendered output did not start with %PDF- magic header".to_string()),
        });
    }

    fs::create_dir_all(output_dir).map_err(|err| SpikeError {
        code: SpikeErrorCode::ExportFailed,
        message_key: "spike.export.output_dir_failed".to_string(),
        detail: Some(format!("failed to ensure output directory: {err}")),
    })?;
    let out_path = next_output_path(output_dir, "pdf");
    fs::write(&out_path, &rendered.pdf_bytes).map_err(|err| SpikeError {
        code: SpikeErrorCode::ExportFailed,
        message_key: "spike.export.write_failed".to_string(),
        detail: Some(format!("failed to write PDF output file: {err}")),
    })?;

    let pdf_byte_size = u64::try_from(rendered.pdf_bytes.len()).unwrap_or(u64::MAX);
    Ok(SpikeExportPdfResponse {
        output_path: out_path.to_string_lossy().into_owned(),
        html_byte_size: built.html_byte_size,
        pdf_byte_size,
        used_stream_api: rendered.used_stream_api,
        pdf_header_valid,
        exceeds_2mb: built.exceeds_2mb,
        applied_attributions: built.applied_attributions,
    })
}

/// 単一自己完結 HTML レポートを生成し、`%TEMP%\locuslog_spike4` 配下へ保存する。
#[tauri::command]
pub fn spike_export_html(input: SpikeExportRequest) -> Result<SpikeExportHtmlResponse, SpikeError> {
    let built = build_report_html(&input)?;
    let out_dir = ensure_spike_output_dir()?;
    let out_path = next_output_path(&out_dir, "html");
    fs::write(&out_path, built.html.as_bytes()).map_err(|err| SpikeError {
        code: SpikeErrorCode::ExportFailed,
        message_key: "spike.export.write_failed".to_string(),
        detail: Some(format!("failed to write HTML output file: {err}")),
    })?;

    Ok(SpikeExportHtmlResponse {
        output_path: out_path.to_string_lossy().into_owned(),
        html_byte_size: built.html_byte_size,
        exceeds_2mb: built.exceeds_2mb,
        applied_attributions: built.applied_attributions,
    })
}

/// 同一の単一自己完結 HTML から WebView2 経由でサイレント PDF を生成し、`%TEMP%\locuslog_spike4` へ保存する。
///
/// Windows WebView2 の同期コマンド内ウィンドウ生成デッドロックを防ぐため `async fn` として定義する。
#[tauri::command]
pub async fn spike_export_pdf(
    app: tauri::AppHandle,
    input: SpikeExportRequest,
) -> Result<SpikeExportPdfResponse, SpikeError> {
    let out_dir = ensure_spike_output_dir()?;
    let renderer = WebView2PdfRenderer::new(app);
    execute_pdf_export_with_renderer(&renderer, &input, &out_dir).await
}
