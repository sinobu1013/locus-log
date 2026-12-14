//! 技術スパイク #2：Tauri カスタムプロトコル（`locusmedia`）配信検証モジュール。
//!
//! 03 2.3規約（`MediaStore` trait ＋カスタムプロトコル配信による React への実パス非公開）および
//! 03 5.4規約（厳格 CSP・最小権限）に基づき、WebView2 向けの非同期配信ハンドラと
//! RFC 9110 単一バイト `Range` 応答・パストラバーサル防御・厳格 Origin 限定 CORS を実装する。

use tauri::http::{HeaderValue, Method, Request, Response, StatusCode, header};

use crate::spike_ipc::{SpikeMediaDescriptor, SpikeMediaKind};

/// LocusLog メディア配信用カスタム URI スキーム名。
///
/// Windows WebView2（`useHttpsScheme: false` 既定）では `http://locusmedia.localhost/<media_id>`
/// としてアクセスされる。
pub const MEDIA_PROTOCOL_SCHEME: &str = "locusmedia";

/// `media_id` として許容する最大文字長。
const MAX_MEDIA_ID_LEN: usize = 128;

/// 本番 WebView2 で許可するオリジン（Tauri v2 Windows 既定）。
const PROD_ALLOWED_ORIGIN_HTTP: &str = "http://tauri.localhost";

/// 本番 WebView2 で許可する HTTPS オリジン（`useHttpsScheme` 有効時の備え）。
const PROD_ALLOWED_ORIGIN_HTTPS: &str = "https://tauri.localhost";

/// 開発ビルド（`tauri dev`）限定で許可する Vite 開発サーバーオリジン。
const DEV_ALLOWED_ORIGIN: &str = "http://localhost:1420";

/// ストアから取得されるメディア実体。
#[derive(Debug, Clone)]
pub struct MediaAsset {
    /// メディアの論理識別子。
    pub media_id: &'static str,
    /// 配信用 MIME タイプ（拡張子推測に頼らずストア側で確定する）。
    pub mime_type: &'static str,
    /// メディア種別。
    pub kind: SpikeMediaKind,
    /// 配信対象バイト列。
    pub bytes: Vec<u8>,
}

/// メディア読み出しの抽象境界（`03` 2.3規約）。
///
/// 初期フェーズ（案C：平文保管）から将来フェーズ（案B：ローカル暗号化復号ストリーム）へ
/// フロントエンド無改修で差し替えるための trait 骨格。
pub trait MediaStore: Send + Sync {
    /// 検証済みの `media_id` に対応するメディア実体を取得する。
    fn get(&self, media_id: &str) -> Option<MediaAsset>;

    /// 利用可能なメディアの論理メタ情報一覧を返却する。
    fn list_descriptors(&self) -> Vec<SpikeMediaDescriptor>;
}

/// 技術スパイク #2 用のインメモリ固定メディアストア。
///
/// ローカルディスク上の実ファイルには触れず、規格準拠の PNG / SVG / PDF テストバイト列を供給する。
#[derive(Debug, Default, Clone, Copy)]
pub struct MockMediaStore;

impl MediaStore for MockMediaStore {
    fn get(&self, media_id: &str) -> Option<MediaAsset> {
        match media_id {
            "sample_png" => Some(MediaAsset {
                media_id: "sample_png",
                mime_type: "image/png",
                kind: SpikeMediaKind::ImagePng,
                bytes: build_sample_png(64, 64),
            }),
            "sample_svg" => Some(MediaAsset {
                media_id: "sample_svg",
                mime_type: "image/svg+xml",
                kind: SpikeMediaKind::ImageSvg,
                bytes: build_sample_svg(),
            }),
            "sample_pdf" => Some(MediaAsset {
                media_id: "sample_pdf",
                mime_type: "application/pdf",
                kind: SpikeMediaKind::Pdf,
                bytes: build_sample_pdf(),
            }),
            _ => None,
        }
    }

    fn list_descriptors(&self) -> Vec<SpikeMediaDescriptor> {
        ["sample_png", "sample_svg", "sample_pdf"]
            .into_iter()
            .filter_map(|id| self.get(id))
            .map(|asset| SpikeMediaDescriptor {
                media_id: asset.media_id.to_string(),
                kind: asset.kind,
                mime_type: asset.mime_type.to_string(),
                byte_size: asset.bytes.len() as u64,
            })
            .collect()
    }
}

/// リクエストパスから `media_id` を抽出し、パストラバーサル等を厳格に拒否する。
///
/// ホワイトリスト（`[A-Za-z0-9_-]`、1〜128文字）以外をすべて拒否することで、
/// `..`・`/`・`\`・`%2e`・NUL バイト等を含む不正パスをストア到達前に確実に遮断する。
pub fn validate_media_id(uri_path: &str) -> Option<&str> {
    let id = uri_path.strip_prefix('/')?;
    if id.is_empty() || id.len() > MAX_MEDIA_ID_LEN {
        return None;
    }
    if id
        .bytes()
        .all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-')
    {
        Some(id)
    } else {
        None
    }
}

/// RFC 9110 単一バイト `Range` ヘッダ（`bytes=start-end` / `bytes=start-` / `bytes=-suffix`）を解析する。
///
/// # 戻り値
/// - `Some((start, end))`: 包括的バイト範囲 `[start, end]`（`0 <= start <= end < total_len` を保証）
/// - `None`: 構文不正・マルチレンジ・範囲外・空リソース（`416 Range Not Satisfiable` 対象）
pub fn parse_single_byte_range(range_header: &str, total_len: usize) -> Option<(usize, usize)> {
    if total_len == 0 {
        return None;
    }

    let spec = range_header.trim().strip_prefix("bytes=")?;
    // マルチレンジ（カンマ区切り）は非対応として明示的に拒否する
    if spec.contains(',') {
        return None;
    }

    let (start_str, end_str) = spec.split_once('-')?;
    let start_str = start_str.trim();
    let end_str = end_str.trim();

    if start_str.is_empty() {
        // suffix-byte-range-spec: "bytes=-N"（末尾 N バイト）
        let suffix: usize = end_str.parse().ok()?;
        if suffix == 0 {
            return None;
        }
        let start = total_len.saturating_sub(suffix);
        return Some((start, total_len - 1));
    }

    let start: usize = start_str.parse().ok()?;
    if start >= total_len {
        return None;
    }

    if end_str.is_empty() {
        // open-ended range: "bytes=start-"
        return Some((start, total_len - 1));
    }

    let end: usize = end_str.parse().ok()?;
    if start > end {
        return None;
    }

    // RFC 9110 14.1.2: last-pos がリソース長以上であれば末尾位置へ丸める
    let clamped_end = end.min(total_len - 1);
    Some((start, clamped_end))
}

/// リクエストの `Origin` ヘッダが許可オリジンに一致する場合のみその値を返す。
fn resolve_allowed_origin(origin: Option<&str>, allow_dev_origin: bool) -> Option<&'static str> {
    match origin? {
        PROD_ALLOWED_ORIGIN_HTTP => Some(PROD_ALLOWED_ORIGIN_HTTP),
        PROD_ALLOWED_ORIGIN_HTTPS => Some(PROD_ALLOWED_ORIGIN_HTTPS),
        DEV_ALLOWED_ORIGIN if allow_dev_origin => Some(DEV_ALLOWED_ORIGIN),
        _ => None,
    }
}

/// カスタムプロトコル要求を処理し、HTTP レスポンスを生成する純粋ハンドラ。
///
/// Tauri ランタイムから独立して単体／統合テスト可能とするため、`http::Request` を直接受け取る。
pub fn handle_media_request(
    store: &dyn MediaStore,
    request: &Request<Vec<u8>>,
    allow_dev_origin: bool,
) -> Response<Vec<u8>> {
    let origin = request
        .headers()
        .get(header::ORIGIN)
        .and_then(|v| v.to_str().ok());
    let allowed_origin = resolve_allowed_origin(origin, allow_dev_origin);

    // WebView2 からの `fetch(..., { headers: { Range: ... } })` は CORS プリフライト（OPTIONS）を送る
    if request.method() == Method::OPTIONS {
        return build_options_response(allowed_origin);
    }

    let is_head = match *request.method() {
        Method::GET => false,
        Method::HEAD => true,
        _ => {
            return build_simple_error(
                StatusCode::METHOD_NOT_ALLOWED,
                allowed_origin,
                Some(("Allow", "GET, HEAD, OPTIONS")),
            );
        }
    };

    // パスだけでなくクエリ文字列・エンコード文字による迂回も防ぐため厳格検証する
    let Some(media_id) = validate_media_id(request.uri().path()) else {
        return build_simple_error(StatusCode::BAD_REQUEST, allowed_origin, None);
    };

    let Some(asset) = store.get(media_id) else {
        return build_simple_error(StatusCode::NOT_FOUND, allowed_origin, None);
    };

    let total_len = asset.bytes.len();

    if let Some(range_val) = request.headers().get(header::RANGE) {
        let range_parsed = range_val
            .to_str()
            .ok()
            .and_then(|s| parse_single_byte_range(s, total_len));

        return match range_parsed {
            Some((start, end)) => {
                let slice = &asset.bytes[start..=end];
                let body = if is_head { Vec::new() } else { slice.to_vec() };
                build_media_response(
                    StatusCode::PARTIAL_CONTENT,
                    asset.mime_type,
                    slice.len(),
                    Some(format!("bytes {start}-{end}/{total_len}")),
                    allowed_origin,
                    body,
                )
            }
            None => build_range_not_satisfiable(total_len, allowed_origin),
        };
    }

    let body = if is_head { Vec::new() } else { asset.bytes };
    build_media_response(
        StatusCode::OK,
        asset.mime_type,
        total_len,
        None,
        allowed_origin,
        body,
    )
}

/// 共通のセキュリティヘッダおよび許可オリジン限定 CORS ヘッダを付与したメディア応答を生成する。
fn build_media_response(
    status: StatusCode,
    mime_type: &str,
    content_length: usize,
    content_range: Option<String>,
    allowed_origin: Option<&'static str>,
    body: Vec<u8>,
) -> Response<Vec<u8>> {
    let mut builder = Response::builder()
        .status(status)
        .header(header::CONTENT_TYPE, mime_type)
        .header(header::ACCEPT_RANGES, "bytes")
        .header(header::CONTENT_LENGTH, content_length.to_string())
        // 03 5.3規約との整合: 将来のロック時に復号済み画像・PDF が WebView2 ディスクキャッシュへ残存するのを防ぐ
        .header(header::CACHE_CONTROL, "private, no-store")
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::VARY, "Origin");

    if let Some(range) = content_range {
        builder = builder.header(header::CONTENT_RANGE, range);
    }

    if let Some(origin) = allowed_origin {
        builder = builder
            .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin)
            .header(
                header::ACCESS_CONTROL_EXPOSE_HEADERS,
                "Content-Range, Accept-Ranges, Content-Length, Content-Type",
            );
    }

    finalize_response(builder, body)
}

/// CORS プリフライト（`OPTIONS`）用の `204 No Content` 応答を生成する。
fn build_options_response(allowed_origin: Option<&'static str>) -> Response<Vec<u8>> {
    let mut builder = Response::builder()
        .status(StatusCode::NO_CONTENT)
        .header(header::VARY, "Origin");

    if let Some(origin) = allowed_origin {
        builder = builder
            .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin)
            .header(header::ACCESS_CONTROL_ALLOW_METHODS, "GET, HEAD, OPTIONS")
            .header(header::ACCESS_CONTROL_ALLOW_HEADERS, "Range")
            .header(header::ACCESS_CONTROL_MAX_AGE, "600");
    }

    finalize_response(builder, Vec::new())
}

/// `416 Range Not Satisfiable` 応答（RFC 9110 準拠の `Content-Range: bytes */<total>` 付き）を生成する。
fn build_range_not_satisfiable(
    total_len: usize,
    allowed_origin: Option<&'static str>,
) -> Response<Vec<u8>> {
    let mut builder = Response::builder()
        .status(StatusCode::RANGE_NOT_SATISFIABLE)
        .header(header::CONTENT_RANGE, format!("bytes */{total_len}"))
        .header(header::CACHE_CONTROL, "private, no-store")
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::VARY, "Origin");

    if let Some(origin) = allowed_origin {
        builder = builder
            .header(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin)
            .header(header::ACCESS_CONTROL_EXPOSE_HEADERS, "Content-Range");
    }

    finalize_response(builder, Vec::new())
}

/// `400` / `404` / `405` 等のシンプルなエラー応答を生成する。
fn build_simple_error(
    status: StatusCode,
    allowed_origin: Option<&'static str>,
    extra_header: Option<(&'static str, &'static str)>,
) -> Response<Vec<u8>> {
    let mut builder = Response::builder()
        .status(status)
        .header(header::CACHE_CONTROL, "private, no-store")
        .header(header::X_CONTENT_TYPE_OPTIONS, "nosniff")
        .header(header::VARY, "Origin");

    if let Some((name, value)) = extra_header {
        builder = builder.header(name, value);
    }

    if let Some(origin) = allowed_origin {
        builder = builder.header(header::ACCESS_CONTROL_ALLOW_ORIGIN, origin);
    }

    finalize_response(builder, Vec::new())
}

/// `Response::Builder::body` の失敗時にパニックさせず `500` フォールバックを返す（`06` 4.2規約）。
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

/// 外部クレート非依存で規格準拠の RGB PNG テスト画像（グラデーション）を生成する。
fn build_sample_png(width: u32, height: u32) -> Vec<u8> {
    // 1行あたり: filter byte (0x00) + width * 3 bytes (RGB)
    let row_bytes = 1 + (width as usize) * 3;
    let mut raw = Vec::with_capacity(row_bytes * (height as usize));
    for y in 0..height {
        raw.push(0u8); // Filter type 0 (None)
        for x in 0..width {
            let r = ((x * 255) / width.max(1)) as u8;
            let g = ((y * 255) / height.max(1)) as u8;
            let b = 210u8;
            raw.extend_from_slice(&[r, g, b]);
        }
    }

    let zlib_data = wrap_zlib_stored(&raw);

    let mut png = Vec::with_capacity(64 + zlib_data.len());
    png.extend_from_slice(b"\x89PNG\r\n\x1a\n");

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.push(8); // bit depth
    ihdr.push(2); // color type: Truecolor (RGB)
    ihdr.push(0); // compression
    ihdr.push(0); // filter
    ihdr.push(0); // interlace
    push_png_chunk(&mut png, *b"IHDR", &ihdr);
    push_png_chunk(&mut png, *b"IDAT", &zlib_data);
    push_png_chunk(&mut png, *b"IEND", &[]);
    png
}

/// PNG チャンク（Length + Type + Data + CRC32）を追記する。
fn push_png_chunk(out: &mut Vec<u8>, chunk_type: [u8; 4], data: &[u8]) {
    let len = u32::try_from(data.len()).unwrap_or(u32::MAX);
    out.extend_from_slice(&len.to_be_bytes());
    out.extend_from_slice(&chunk_type);
    out.extend_from_slice(data);
    let mut crc = crc32_update(0xFFFF_FFFF, &chunk_type);
    crc = crc32_update(crc, data);
    out.extend_from_slice(&(!crc).to_be_bytes());
}

/// IEEE 802.3 CRC-32 を更新計算する。
fn crc32_update(mut crc: u32, bytes: &[u8]) -> u32 {
    for &byte in bytes {
        crc ^= u32::from(byte);
        for _ in 0..8 {
            if (crc & 1) != 0 {
                crc = (crc >> 1) ^ 0xEDB8_8320;
            } else {
                crc >>= 1;
            }
        }
    }
    crc
}

/// RFC 1950 zlib 非圧縮ブロック（stored blocks）＋ Adler-32 でバイト列を包む。
fn wrap_zlib_stored(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len() + 32);
    // Zlib ヘッダ: CMF=0x78 (Deflate, 32K window), FLG=0x01 (FCHECK 整合済)
    out.extend_from_slice(&[0x78, 0x01]);

    let chunks = raw.chunks(65_535);
    let total_chunks = chunks.len().max(1);
    if raw.is_empty() {
        out.push(0x01); // BFINAL=1, BTYPE=00
        out.extend_from_slice(&0u16.to_le_bytes());
        out.extend_from_slice(&(!0u16).to_le_bytes());
    } else {
        for (idx, chunk) in chunks.enumerate() {
            let is_final = idx + 1 == total_chunks;
            out.push(if is_final { 0x01 } else { 0x00 });
            let len = u16::try_from(chunk.len()).unwrap_or(u16::MAX);
            out.extend_from_slice(&len.to_le_bytes());
            out.extend_from_slice(&(!len).to_le_bytes());
            out.extend_from_slice(chunk);
        }
    }

    let mut s1: u32 = 1;
    let mut s2: u32 = 0;
    for &b in raw {
        s1 = (s1 + u32::from(b)) % 65_521;
        s2 = (s2 + s1) % 65_521;
    }
    let adler32 = (s2 << 16) | s1;
    out.extend_from_slice(&adler32.to_be_bytes());
    out
}

/// 視覚確認しやすい SVG テスト画像を生成する。
fn build_sample_svg() -> Vec<u8> {
    br##"<svg xmlns="http://www.w3.org/2000/svg" width="240" height="80" viewBox="0 0 240 80">
  <rect x="2" y="2" width="236" height="76" rx="10" fill="#1e293b" stroke="#38bdf8" stroke-width="3"/>
  <circle cx="38" cy="40" r="16" fill="#38bdf8"/>
  <text x="68" y="36" fill="#f8fafc" font-family="sans-serif" font-size="16" font-weight="bold">LocusLog</text>
  <text x="68" y="56" fill="#94a3b8" font-family="sans-serif" font-size="12">locusmedia SVG OK</text>
</svg>
"##
    .to_vec()
}

/// 規格準拠の正確な `xref` オフセットを持つ検証用 PDF 1.4 バイト列を生成する。
fn build_sample_pdf() -> Vec<u8> {
    let stream_body = "BT /F1 16 Tf 36 740 Td (LocusLog Custom Protocol PDF Spike OK) Tj 0 -24 Td (Scheme: locusmedia / Range 206 Ready) Tj ET\n";
    let obj1 = "1 0 obj\n<< /Type /Catalog /Pages 2 0 R >>\nendobj\n".to_string();
    let obj2 = "2 0 obj\n<< /Type /Pages /Kids [3 0 R] /Count 1 >>\nendobj\n".to_string();
    let obj3 = "3 0 obj\n<< /Type /Page /Parent 2 0 R /MediaBox [0 0 595 842] /Resources << /Font << /F1 4 0 R >> >> /Contents 5 0 R >>\nendobj\n".to_string();
    let obj4 =
        "4 0 obj\n<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>\nendobj\n".to_string();
    let obj5 = format!(
        "5 0 obj\n<< /Length {} >>\nstream\n{}endstream\nendobj\n",
        stream_body.len(),
        stream_body
    );

    let mut pdf = Vec::with_capacity(1024);
    pdf.extend_from_slice(b"%PDF-1.4\n%\xE2\xE3\xCF\xD3\n");

    let mut offsets = Vec::with_capacity(5);
    for obj in [&obj1, &obj2, &obj3, &obj4, &obj5] {
        offsets.push(pdf.len());
        pdf.extend_from_slice(obj.as_bytes());
    }

    let xref_offset = pdf.len();
    pdf.extend_from_slice(b"xref\n0 6\n0000000000 65535 f \n");
    for offset in offsets {
        pdf.extend_from_slice(format!("{offset:010} 00000 n \n").as_bytes());
    }
    pdf.extend_from_slice(
        format!("trailer\n<< /Size 6 /Root 1 0 R >>\nstartxref\n{xref_offset}\n%%EOF\n").as_bytes(),
    );
    pdf
}
