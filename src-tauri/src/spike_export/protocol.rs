//! 技術スパイク #4：ワンタイム・インメモリ HTML 配信プロトコル（`locusprint`）モジュール。
//!
//! WebView2 の `NavigateToString` 上限（約 2MB）を回避しつつディスク上へ一時平文 HTML を
//! 一切書き出さないため、専用カスタムプロトコル `locusprint` 経由でインメモリ HTML を
//! 1 回限り配信し、RAII ガードで未消費時も含め確実にメモリから破棄する。

use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{SystemTime, UNIX_EPOCH};

use tauri::http::{HeaderValue, Method, Request, Response, StatusCode, header};

use crate::spike_ipc::{SpikeError, SpikeErrorCode};

/// 印刷用 HTML 配信専用のカスタム URI スキーム名。
///
/// 既存の `locusmedia` とはオリジンを完全分離し、CORS ヘッダも付与しないことで
/// メイン画面側からの誤参照を構造的に遮断する。
pub const PRINT_PROTOCOL_SCHEME: &str = "locusprint";

/// 印刷用 HTML 応答へ付与する厳格 CSP（JS 実行・外部通信・フレーム埋込を全面禁止）。
pub const PRINT_HTML_CSP: &str = "default-src 'none'; img-src data:; style-src 'unsafe-inline'; script-src 'none'; connect-src 'none'; frame-src 'none'; object-src 'none'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'";

/// トークンとして許容する最大文字長。
const MAX_TOKEN_LEN: usize = 128;

/// ワンタイム印刷用 HTML をインメモリ保持するストア。
#[derive(Debug, Clone, Default)]
pub struct ExportPrintStore {
    entries: Arc<Mutex<HashMap<String, Vec<u8>>>>,
    seq: Arc<AtomicU64>,
}

/// 登録済みワンタイム HTML トークンの RAII 破棄ガード。
///
/// 正常消費後にドロップされた場合は no-op、タイムアウトやエラーで未消費のまま
/// スコープを抜けた場合でも確実に平文 HTML をメモリから削除する。
#[derive(Debug)]
pub struct PrintTokenGuard {
    entries: Arc<Mutex<HashMap<String, Vec<u8>>>>,
    token: String,
}

impl Drop for PrintTokenGuard {
    fn drop(&mut self) {
        let mut map = self
            .entries
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        map.remove(&self.token);
    }
}

impl ExportPrintStore {
    /// HTML バイト列をワンタイムトークン付きで登録し、トークンと RAII 破棄ガードを返す。
    pub fn register_once(
        &self,
        html_bytes: Vec<u8>,
    ) -> Result<(String, PrintTokenGuard), SpikeError> {
        let seq = self.seq.fetch_add(1, Ordering::Relaxed);
        let nanos = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let token = format!("print_{}_{}_{}", std::process::id(), nanos, seq);

        let mut map = self.entries.lock().map_err(|_| SpikeError {
            code: SpikeErrorCode::Internal,
            message_key: "spike.export.store_lock_failed".to_string(),
            detail: Some("print store mutex poisoned".to_string()),
        })?;
        map.insert(token.clone(), html_bytes);

        let guard = PrintTokenGuard {
            entries: Arc::clone(&self.entries),
            token: token.clone(),
        };
        Ok((token, guard))
    }

    /// トークンに対応する HTML バイト列を 1 回限り取り出す（取得と同時に削除）。
    pub fn take(&self, token: &str) -> Option<Vec<u8>> {
        let mut map = self
            .entries
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        map.remove(token)
    }

    /// 指定トークンが現在ストアに残存しているかを返す（統合テスト検証用）。
    pub fn contains(&self, token: &str) -> bool {
        let map = self
            .entries
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        map.contains_key(token)
    }
}

/// リクエストパスからトークンを抽出し、パストラバーサル等を厳格拒否する。
pub fn validate_print_token(uri_path: &str) -> Option<&str> {
    let token = uri_path.strip_prefix('/')?;
    if token.is_empty() || token.len() > MAX_TOKEN_LEN {
        return None;
    }
    if token
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        Some(token)
    } else {
        None
    }
}

/// `locusprint` カスタムプロトコル要求を処理する純粋ハンドラ。
///
/// `GET` のみを許可し、1 回目の取得で HTML を消費して返却する。
/// メイン画面オリジン向けの CORS ヘッダは一切付与しない。
pub fn handle_print_request(
    store: &ExportPrintStore,
    request: &Request<Vec<u8>>,
) -> Response<Vec<u8>> {
    if request.method() != Method::GET {
        return build_error_response(StatusCode::METHOD_NOT_ALLOWED, Some(("Allow", "GET")));
    }

    let Some(token) = validate_print_token(request.uri().path()) else {
        return build_error_response(StatusCode::BAD_REQUEST, None);
    };

    let Some(html_bytes) = store.take(token) else {
        return build_error_response(StatusCode::NOT_FOUND, None);
    };

    let builder = Response::builder()
        .status(StatusCode::OK)
        .header(header::CONTENT_TYPE, "text/html; charset=utf-8")
        .header(header::CONTENT_LENGTH, html_bytes.len().to_string())
        .header(header::CONTENT_SECURITY_POLICY, PRINT_HTML_CSP)
        .header(header::CACHE_CONTROL, "private, no-store")
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff");

    finalize_response(builder, html_bytes)
}

/// エラー応答を生成する（CORS ヘッダ非付与・キャッシュ全面禁止）。
fn build_error_response(
    status: StatusCode,
    extra_header: Option<(&'static str, &'static str)>,
) -> Response<Vec<u8>> {
    let mut builder = Response::builder()
        .status(status)
        .header(header::CACHE_CONTROL, "private, no-store")
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff");

    if let Some((name, value)) = extra_header {
        builder = builder.header(name, value);
    }

    finalize_response(builder, Vec::new())
}

/// `Response::Builder::body` 失敗時にパニックさせず `500` フォールバックを返す（`06` 4.2規約）。
fn finalize_response(builder: tauri::http::response::Builder, body: Vec<u8>) -> Response<Vec<u8>> {
    match builder.body(body) {
        Ok(resp) => resp,
        Err(_) => {
            let mut fallback = Response::new(Vec::new());
            *fallback.status_mut() = StatusCode::INTERNAL_SERVER_ERROR;
            fallback
                .headers_mut()
                .insert(header::CACHE_CONTROL, HeaderValue::from_static("no-store"));
            fallback
        }
    }
}
