//! 技術スパイク #4：HTML → PDF レンダリング抽象境界および WebView2 COM 実装モジュール。
//!
//! 将来の `v0.4.0` 本実装や別プラットフォーム向けレンダラー差し替えを容易にするため、
//! `PdfRenderer` trait で HTML 生成層と印刷エンジン層を分離する。
//! Windows では `ICoreWebView2_16::PrintToPdfStream`（メモリ完結 `IStream` 出力）を最優先で使用し、
//! 非対応ランタイム時のみ `ICoreWebView2_7::PrintToPdf` へフォールバックする。

use std::future::Future;

use crate::spike_ipc::SpikeError;
#[cfg(not(windows))]
use crate::spike_ipc::SpikeErrorCode;

/// PDF レンダリング結果。
#[derive(Debug, Clone)]
pub struct PdfRenderOutput {
    /// 生成された PDF バイト列。
    pub pdf_bytes: Vec<u8>,
    /// `ICoreWebView2_16::PrintToPdfStream`（メモリ完結ストリーム API）を使用したか。
    pub used_stream_api: bool,
}

/// 単一自己完結 HTML バイト列を PDF バイト列へ変換する抽象境界。
pub trait PdfRenderer {
    /// HTML バイト列を非同期に PDF へレンダリングする。
    fn render_html_to_pdf(
        &self,
        html_bytes: Vec<u8>,
    ) -> impl Future<Output = Result<PdfRenderOutput, SpikeError>> + Send;
}

/// Tauri v2 + Windows WebView2（COM API）によるサイレント PDF レンダラー。
#[derive(Clone)]
pub struct WebView2PdfRenderer {
    #[cfg(windows)]
    app: tauri::AppHandle,
}

impl WebView2PdfRenderer {
    /// `tauri::AppHandle` から WebView2 PDF レンダラーを生成する。
    pub fn new(app: tauri::AppHandle) -> Self {
        #[cfg(not(windows))]
        let _ = app;
        Self {
            #[cfg(windows)]
            app,
        }
    }
}

impl PdfRenderer for WebView2PdfRenderer {
    async fn render_html_to_pdf(&self, html_bytes: Vec<u8>) -> Result<PdfRenderOutput, SpikeError> {
        #[cfg(windows)]
        {
            windows_impl::render_html_to_pdf_windows(&self.app, html_bytes).await
        }
        #[cfg(not(windows))]
        {
            let _ = html_bytes;
            Err(SpikeError {
                code: SpikeErrorCode::ExportFailed,
                message_key: "spike.export.unsupported_platform".to_string(),
                detail: Some("WebView2 PDF rendering is only supported on Windows".to_string()),
            })
        }
    }
}

#[cfg(windows)]
mod windows_impl {
    use std::ffi::c_void;
    use std::path::PathBuf;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::{Arc, Mutex, OnceLock, mpsc};
    use std::time::Duration;

    use tauri::webview::{PageLoadEvent, WebviewWindowBuilder};
    use tauri::{Manager, WebviewUrl};
    use webview2_com::Microsoft::Web::WebView2::Win32::{
        ICoreWebView2, ICoreWebView2_7, ICoreWebView2_16, ICoreWebView2Environment,
        ICoreWebView2Environment6, ICoreWebView2PrintSettings,
    };
    use webview2_com::{PrintToPdfCompletedHandler, PrintToPdfStreamCompletedHandler};
    use windows::Win32::System::Com::{IStream, STREAM_SEEK_SET};
    use windows_core::{HSTRING, Interface, PCWSTR};

    use super::PdfRenderOutput;
    use crate::spike_export::protocol::{ExportPrintStore, PRINT_PROTOCOL_SCHEME};
    use crate::spike_ipc::{SpikeError, SpikeErrorCode};

    /// 非表示ウィンドウのページ読込完了待ちタイムアウト。
    const PAGE_LOAD_TIMEOUT: Duration = Duration::from_secs(20);

    /// Base64 埋め込み画像のデコード完了を確実にするための短い安定化待機。
    const RENDER_SETTLE_DELAY: Duration = Duration::from_millis(250);

    /// WebView2 PDF 生成完了待ちタイムアウト。
    const PDF_PRINT_TIMEOUT: Duration = Duration::from_secs(30);

    /// メモリ保護のための PDF ストリーム読み出し上限（128 MiB）。
    const MAX_PDF_BYTES: usize = 128 * 1024 * 1024;

    /// `IStream::Read` 1 回あたりのチャンクサイズ（64 KiB）。
    const STREAM_READ_CHUNK_BYTES: usize = 64 * 1024;

    /// 非表示ウィンドウの一意ラベル採番用カウンタ。
    static WINDOW_SEQ: AtomicU64 = AtomicU64::new(1);

    /// WebView2 並列印刷（`E_ABORT`）を防ぐための直列化ロック。
    fn print_job_lock() -> &'static tauri::async_runtime::Mutex<()> {
        static LOCK: OnceLock<tauri::async_runtime::Mutex<()>> = OnceLock::new();
        LOCK.get_or_init(|| tauri::async_runtime::Mutex::new(()))
    }

    /// 非表示 `WebviewWindow` の RAII クローズガード。
    ///
    /// タイムアウト・エラー・パニック時を含め、関数終了時に確実にウィンドウを破棄する。
    struct HiddenWindowGuard {
        window: Option<tauri::WebviewWindow>,
    }

    impl HiddenWindowGuard {
        fn new(window: tauri::WebviewWindow) -> Self {
            Self {
                window: Some(window),
            }
        }

        fn as_ref(&self) -> Option<&tauri::WebviewWindow> {
            self.window.as_ref()
        }
    }

    impl Drop for HiddenWindowGuard {
        fn drop(&mut self) {
            if let Some(window) = self.window.take() {
                let _ = window.close();
            }
        }
    }

    /// フォールバック経路（`ICoreWebView2_7::PrintToPdf`）用ステージングファイルの RAII 削除ガード。
    struct TempFileGuard {
        path: PathBuf,
    }

    impl TempFileGuard {
        fn new(path: PathBuf) -> Self {
            Self { path }
        }
    }

    impl Drop for TempFileGuard {
        fn drop(&mut self) {
            let _ = std::fs::remove_file(&self.path);
        }
    }

    /// Windows WebView2 非表示ウィンドウ経由で単一 HTML を PDF バイト列へ変換する。
    pub async fn render_html_to_pdf_windows(
        app: &tauri::AppHandle,
        html_bytes: Vec<u8>,
    ) -> Result<PdfRenderOutput, SpikeError> {
        let _serial_guard = print_job_lock().lock().await;

        let store = app.state::<ExportPrintStore>();
        let (token, _token_guard) = store.register_once(html_bytes)?;
        let expected_path = format!("/{token}");

        let url = tauri::Url::parse(&format!("{PRINT_PROTOCOL_SCHEME}://localhost/{token}"))
            .map_err(|err| SpikeError {
                code: SpikeErrorCode::Internal,
                message_key: "spike.export.invalid_protocol_url".to_string(),
                detail: Some(format!("failed to parse locusprint URL: {err}")),
            })?;

        let seq = WINDOW_SEQ.fetch_add(1, Ordering::Relaxed);
        let label = format!("spike-pdf-renderer-{seq}");

        let (load_tx, load_rx) = mpsc::sync_channel::<()>(1);
        let load_tx_slot = Arc::new(Mutex::new(Some(load_tx)));

        // NOTE: 非表示ウィンドウは JS / Tauri IPC を一切使用せず、Rust 側の on_page_load と
        // with_webview だけで完結するため capabilities 追加は不要。
        let window = WebviewWindowBuilder::new(app, &label, WebviewUrl::CustomProtocol(url))
            .title("LocusLog PDF Renderer")
            .inner_size(794.0, 1123.0)
            .visible(false)
            .skip_taskbar(true)
            .focused(false)
            .on_page_load(move |_win, payload| {
                // about:blank 等の初期イベントによる誤発火を防ぐためパス一致を必須検証する
                if matches!(payload.event(), PageLoadEvent::Finished)
                    && payload.url().path() == expected_path
                    && let Ok(mut slot) = load_tx_slot.lock()
                    && let Some(tx) = slot.take()
                {
                    let _ = tx.send(());
                }
            })
            .build()
            .map_err(|err| SpikeError {
                code: SpikeErrorCode::ExportFailed,
                message_key: "spike.export.window_create_failed".to_string(),
                detail: Some(format!("failed to build hidden webview window: {err}")),
            })?;

        let window_guard = HiddenWindowGuard::new(window);

        // 読込完了＋埋め込み画像のデコード安定化待機
        let wait_result = tauri::async_runtime::spawn_blocking(move || {
            load_rx
                .recv_timeout(PAGE_LOAD_TIMEOUT)
                .map_err(|_| SpikeError {
                    code: SpikeErrorCode::Timeout,
                    message_key: "spike.export.page_load_timeout".to_string(),
                    detail: Some("hidden webview page load timed out".to_string()),
                })?;
            std::thread::sleep(RENDER_SETTLE_DELAY);
            Ok::<(), SpikeError>(())
        })
        .await
        .map_err(|err| SpikeError {
            code: SpikeErrorCode::Internal,
            message_key: "spike.export.runtime_join_failed".to_string(),
            detail: Some(format!("page load wait task failed: {err}")),
        })?;
        wait_result?;

        let staging_path = std::env::temp_dir().join(format!(
            "locuslog_spike4_staging_{}_{}.pdf",
            std::process::id(),
            seq
        ));
        // フォールバック経路で作成される一時ファイルは成功・失敗・タイムアウト問わず必ず削除する
        let _staging_guard = TempFileGuard::new(staging_path.clone());

        let (pdf_tx, pdf_rx) = mpsc::sync_channel::<Result<PdfRenderOutput, SpikeError>>(1);
        let Some(window_ref) = window_guard.as_ref() else {
            return Err(SpikeError {
                code: SpikeErrorCode::Internal,
                message_key: "spike.export.window_missing".to_string(),
                detail: Some("hidden window guard unexpectedly empty".to_string()),
            });
        };

        window_ref
            .with_webview(move |platform_webview| {
                let controller = platform_webview.controller();
                let environment = platform_webview.environment();

                // SAFETY: Tauri の `with_webview` は WebView2 STA UI スレッド上で有効な COM オブジェクトを提供する。
                let core_webview = match unsafe { controller.CoreWebView2() } {
                    Ok(wv) => wv,
                    Err(err) => {
                        let _ = pdf_tx.send(Err(SpikeError {
                            code: SpikeErrorCode::ExportFailed,
                            message_key: "spike.export.core_webview_failed".to_string(),
                            detail: Some(format!("CoreWebView2 acquisition failed: {err}")),
                        }));
                        return;
                    }
                };

                let print_settings = match build_a4_print_settings(&environment) {
                    Ok(settings) => settings,
                    Err(err) => {
                        let _ = pdf_tx.send(Err(err));
                        return;
                    }
                };

                invoke_webview2_pdf(&core_webview, &print_settings, staging_path, pdf_tx);
            })
            .map_err(|err| SpikeError {
                code: SpikeErrorCode::ExportFailed,
                message_key: "spike.export.with_webview_failed".to_string(),
                detail: Some(format!("with_webview dispatch failed: {err}")),
            })?;

        tauri::async_runtime::spawn_blocking(move || {
            pdf_rx
                .recv_timeout(PDF_PRINT_TIMEOUT)
                .map_err(|_| SpikeError {
                    code: SpikeErrorCode::Timeout,
                    message_key: "spike.export.pdf_timeout".to_string(),
                    detail: Some("WebView2 PDF generation timed out".to_string()),
                })?
        })
        .await
        .map_err(|err| SpikeError {
            code: SpikeErrorCode::Internal,
            message_key: "spike.export.runtime_join_failed".to_string(),
            detail: Some(format!("PDF wait task failed: {err}")),
        })?
    }

    /// A4 縦・背景印刷 ON・ブラウザ標準ヘッダ/フッタ OFF・余白 0（CSS `@page` 制御）の印刷設定を生成する。
    fn build_a4_print_settings(
        environment: &ICoreWebView2Environment,
    ) -> Result<ICoreWebView2PrintSettings, SpikeError> {
        let env6: ICoreWebView2Environment6 = environment.cast().map_err(|err| SpikeError {
            code: SpikeErrorCode::ExportFailed,
            message_key: "spike.export.print_settings_unsupported".to_string(),
            detail: Some(format!("ICoreWebView2Environment6 cast failed: {err}")),
        })?;

        // SAFETY: `env6` は有効な COM 環境ポインタであり、`CreatePrintSettings` は標準 COM 呼び出し。
        let settings = unsafe { env6.CreatePrintSettings() }.map_err(|err| SpikeError {
            code: SpikeErrorCode::ExportFailed,
            message_key: "spike.export.print_settings_failed".to_string(),
            detail: Some(format!("CreatePrintSettings failed: {err}")),
        })?;

        (|| -> windows_core::Result<()> {
            // SAFETY: 取得済み `settings` のプロパティ設定呼び出し。
            unsafe {
                settings.SetShouldPrintBackgrounds(true)?;
                settings.SetShouldPrintHeaderAndFooter(false)?;
                settings.SetPageWidth(8.27)?;
                settings.SetPageHeight(11.69)?;
                settings.SetMarginTop(0.0)?;
                settings.SetMarginBottom(0.0)?;
                settings.SetMarginLeft(0.0)?;
                settings.SetMarginRight(0.0)?;
            }
            Ok(())
        })()
        .map_err(|err| SpikeError {
            code: SpikeErrorCode::ExportFailed,
            message_key: "spike.export.print_settings_failed".to_string(),
            detail: Some(format!(
                "ICoreWebView2PrintSettings configuration failed: {err}"
            )),
        })?;

        Ok(settings)
    }

    /// `ICoreWebView2_16::PrintToPdfStream` を最優先で実行し、非対応時のみ `ICoreWebView2_7::PrintToPdf` へフォールバックする。
    fn invoke_webview2_pdf(
        core_webview: &ICoreWebView2,
        print_settings: &ICoreWebView2PrintSettings,
        staging_path: PathBuf,
        pdf_tx: mpsc::SyncSender<Result<PdfRenderOutput, SpikeError>>,
    ) {
        if let Ok(webview16) = core_webview.cast::<ICoreWebView2_16>() {
            let tx_cb = pdf_tx.clone();
            let handler = PrintToPdfStreamCompletedHandler::create(Box::new(
                move |error_code, pdf_stream| {
                    let outcome = match error_code {
                        Err(err) => Err(SpikeError {
                            code: SpikeErrorCode::ExportFailed,
                            message_key: "spike.export.print_to_pdf_stream_failed".to_string(),
                            detail: Some(format!("PrintToPdfStream callback error: {err}")),
                        }),
                        Ok(()) => match pdf_stream {
                            Some(stream) => {
                                read_com_stream_to_vec(&stream).map(|pdf_bytes| PdfRenderOutput {
                                    pdf_bytes,
                                    used_stream_api: true,
                                })
                            }
                            None => Err(SpikeError {
                                code: SpikeErrorCode::ExportFailed,
                                message_key: "spike.export.empty_pdf_stream".to_string(),
                                detail: Some("PrintToPdfStream returned null IStream".to_string()),
                            }),
                        },
                    };
                    let _ = tx_cb.send(outcome);
                    Ok(())
                },
            ));

            // SAFETY: `webview16`, `print_settings`, `handler` はいずれも STA 上で有効な COM インターフェース。
            if let Err(err) = unsafe { webview16.PrintToPdfStream(print_settings, &handler) } {
                let _ = pdf_tx.send(Err(SpikeError {
                    code: SpikeErrorCode::ExportFailed,
                    message_key: "spike.export.print_to_pdf_stream_failed".to_string(),
                    detail: Some(format!("PrintToPdfStream invocation failed: {err}")),
                }));
            }
            return;
        }

        // フォールバック: WebView2 Runtime < 109 等で ICoreWebView2_16 が利用不可な場合のみ ICoreWebView2_7::PrintToPdf を使用
        let webview7: ICoreWebView2_7 = match core_webview.cast() {
            Ok(wv7) => wv7,
            Err(err) => {
                let _ = pdf_tx.send(Err(SpikeError {
                    code: SpikeErrorCode::ExportFailed,
                    message_key: "spike.export.print_api_unavailable".to_string(),
                    detail: Some(format!("ICoreWebView2_7 cast failed: {err}")),
                }));
                return;
            }
        };

        let path_hstring = HSTRING::from(staging_path.as_os_str());
        let read_path = staging_path;
        let tx_cb = pdf_tx.clone();
        let handler =
            PrintToPdfCompletedHandler::create(Box::new(move |error_code, is_successful| {
                let outcome = match error_code {
                    Err(err) => Err(SpikeError {
                        code: SpikeErrorCode::ExportFailed,
                        message_key: "spike.export.print_to_pdf_failed".to_string(),
                        detail: Some(format!("PrintToPdf callback error: {err}")),
                    }),
                    Ok(()) if !is_successful => Err(SpikeError {
                        code: SpikeErrorCode::ExportFailed,
                        message_key: "spike.export.print_to_pdf_failed".to_string(),
                        detail: Some("PrintToPdf reported is_successful = false".to_string()),
                    }),
                    Ok(()) => std::fs::read(&read_path)
                        .map(|pdf_bytes| PdfRenderOutput {
                            pdf_bytes,
                            used_stream_api: false,
                        })
                        .map_err(|err| SpikeError {
                            code: SpikeErrorCode::ExportFailed,
                            message_key: "spike.export.staging_read_failed".to_string(),
                            detail: Some(format!("failed to read fallback staging PDF: {err}")),
                        }),
                };
                let _ = tx_cb.send(outcome);
                Ok(())
            }));

        // SAFETY: `path_hstring` は同期呼出の間有効な NULL 終端 UTF-16 文字列であり、
        // `webview7`, `print_settings`, `handler` も STA 上で有効。
        if let Err(err) =
            unsafe { webview7.PrintToPdf(PCWSTR(path_hstring.as_ptr()), print_settings, &handler) }
        {
            let _ = pdf_tx.send(Err(SpikeError {
                code: SpikeErrorCode::ExportFailed,
                message_key: "spike.export.print_to_pdf_failed".to_string(),
                detail: Some(format!("PrintToPdf invocation failed: {err}")),
            }));
        }
    }

    /// COM `IStream` から `pcbRead == 0` まで部分読み出しに対応して全バイトを安全に読み出す。
    fn read_com_stream_to_vec(stream: &IStream) -> Result<Vec<u8>, SpikeError> {
        // 念のため先頭へシーク（ランタイムによっては既に先頭だが防御的に巻き戻す）
        // SAFETY: 有効な COM `IStream` への標準 `Seek` 呼び出し。
        let _ = unsafe { stream.Seek(0, STREAM_SEEK_SET, None) };

        let mut pdf_bytes = Vec::new();
        let mut buf = vec![0u8; STREAM_READ_CHUNK_BYTES];

        loop {
            let mut bytes_read: u32 = 0;
            let chunk_len = u32::try_from(buf.len()).unwrap_or(u32::MAX);
            // SAFETY: `buf` は `chunk_len` バイト以上の有効な可変バッファであり、`bytes_read` も有効なスタック変数。
            let hr = unsafe {
                stream.Read(
                    buf.as_mut_ptr().cast::<c_void>(),
                    chunk_len,
                    Some(&mut bytes_read),
                )
            };

            if hr.is_err() {
                return Err(SpikeError {
                    code: SpikeErrorCode::ExportFailed,
                    message_key: "spike.export.stream_read_failed".to_string(),
                    detail: Some(format!(
                        "IStream::Read failed with HRESULT 0x{:08x}",
                        hr.0 as u32
                    )),
                });
            }

            if bytes_read == 0 {
                break;
            }

            let n = bytes_read as usize;
            if n > buf.len() || pdf_bytes.len().saturating_add(n) > MAX_PDF_BYTES {
                return Err(SpikeError {
                    code: SpikeErrorCode::ExportFailed,
                    message_key: "spike.export.pdf_too_large".to_string(),
                    detail: Some("PDF stream exceeded 128 MiB safety limit".to_string()),
                });
            }

            pdf_bytes.extend_from_slice(&buf[..n]);
            // NOTE: `S_FALSE` で `bytes_read > 0` の部分読み出しが返るケースもあるため、
            // 読み出し済みチャンクを保持しつつ次反復の `bytes_read == 0` まで確実にループする。
        }

        Ok(pdf_bytes)
    }
}
