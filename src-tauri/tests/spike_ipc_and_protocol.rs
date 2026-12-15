//! 技術スパイク #2：`tauri-specta` 型自動生成・ドリフト検知および
//! カスタムプロトコル（`locusmedia`）配信ハンドラの統合テスト。

use std::fs;
use std::path::PathBuf;

use locus_log_lib::spike_ipc::{SpikeErrorCode, SpikeMediaKind};
use locus_log_lib::spike_media::{
    MediaStore, MockMediaStore, handle_media_request, validate_media_id,
};
use locus_log_lib::{create_specta_builder, create_typescript_exporter};
use tauri::http::{Method, Request, StatusCode, header};

/// `src/ipc/bindings.ts` の絶対パスを解決する。
fn bindings_output_path() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../src/ipc/bindings.ts")
}

/// 改行差異（CRLF/LF）の影響を吸収して文字列比較するための正規化。
fn normalize_lf(input: &str) -> String {
    input.replace("\r\n", "\n")
}

#[test]
fn test_1_tauri_specta_bindings_generation_and_drift_check() {
    let builder = create_specta_builder();
    let target_path = bindings_output_path();

    // 一時ファイルへ最新バインディングをエクスポートして内容を取得する
    let temp_path =
        std::env::temp_dir().join(format!("locuslog_spike_bindings_{}.ts", std::process::id()));
    let _ = fs::remove_file(&temp_path);

    builder
        .export(create_typescript_exporter(), &temp_path)
        .expect("tauri-specta による TypeScript バインディング生成に失敗");

    let generated =
        normalize_lf(&fs::read_to_string(&temp_path).expect("一時生成 bindings.ts の読込に失敗"));
    let _ = fs::remove_file(&temp_path);

    // 期待される型・コマンド・snake_case フィールドが含まれていることを検証する
    assert!(
        generated.contains("spike_echo_dto"),
        "spike_echo_dto コマンドが生成されていません"
    );
    assert!(
        generated.contains("spike_list_mock_media"),
        "spike_list_mock_media コマンドが生成されていません"
    );
    assert!(
        generated.contains("spike_export_html"),
        "spike_export_html コマンドが生成されていません"
    );
    assert!(
        generated.contains("spike_export_pdf"),
        "spike_export_pdf コマンドが生成されていません"
    );
    assert!(
        generated.contains("SpikeErrorCode"),
        "SpikeErrorCode 型が生成されていません"
    );
    assert!(
        generated.contains("normalized_title"),
        "snake_case フィールド normalized_title が生成されていません"
    );
    assert!(
        generated.contains("byte_size: number"),
        "u64 フィールド byte_size が number として生成されていません"
    );

    // 環境変数 LOCUSLOG_UPDATE_IPC=1 指定時のみ `src/ipc/bindings.ts` を再生成・上書きする
    if std::env::var("LOCUSLOG_UPDATE_IPC").ok().as_deref() == Some("1") {
        if let Some(parent) = target_path.parent() {
            fs::create_dir_all(parent).expect("src/ipc ディレクトリ作成に失敗");
        }
        fs::write(&target_path, &generated).expect("src/ipc/bindings.ts の書き出しに失敗");
    }

    assert!(
        target_path.exists(),
        "src/ipc/bindings.ts が存在しません。LOCUSLOG_UPDATE_IPC=1 を指定して生成してください"
    );

    let committed =
        normalize_lf(&fs::read_to_string(&target_path).expect("src/ipc/bindings.ts の読込に失敗"));
    assert_eq!(
        committed, generated,
        "src/ipc/bindings.ts が Rust 定義と乖離しています（ドリフト検知）。LOCUSLOG_UPDATE_IPC=1 で再生成してください"
    );
}

#[test]
fn test_2_custom_protocol_full_get_png_svg_pdf_and_security_headers() {
    let store = MockMediaStore;

    let cases = [
        ("sample_png", "image/png", b"\x89PNG\r\n\x1a\n".as_slice()),
        ("sample_svg", "image/svg+xml", b"<svg ".as_slice()),
        ("sample_pdf", "application/pdf", b"%PDF-1.4".as_slice()),
    ];

    for (media_id, expected_mime, expected_prefix) in cases {
        let req = Request::builder()
            .method(Method::GET)
            .uri(format!("http://locusmedia.localhost/{media_id}"))
            .header(header::ORIGIN, "http://tauri.localhost")
            .body(Vec::new())
            .expect("GET リクエスト構築に失敗");

        let resp = handle_media_request(&store, &req, false);
        assert_eq!(resp.status(), StatusCode::OK, "media_id={media_id}");
        assert_eq!(
            resp.headers()
                .get(header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok()),
            Some(expected_mime)
        );
        assert_eq!(
            resp.headers()
                .get(header::ACCEPT_RANGES)
                .and_then(|v| v.to_str().ok()),
            Some("bytes")
        );
        assert_eq!(
            resp.headers()
                .get(header::CACHE_CONTROL)
                .and_then(|v| v.to_str().ok()),
            Some("private, no-store")
        );
        assert_eq!(
            resp.headers()
                .get(header::X_CONTENT_TYPE_OPTIONS)
                .and_then(|v| v.to_str().ok()),
            Some("nosniff")
        );
        assert_eq!(
            resp.headers()
                .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
                .and_then(|v| v.to_str().ok()),
            Some("http://tauri.localhost")
        );
        assert_eq!(
            resp.headers()
                .get(header::CONTENT_LENGTH)
                .and_then(|v| v.to_str().ok()),
            Some(resp.body().len().to_string().as_str())
        );
        assert!(
            resp.body().starts_with(expected_prefix),
            "media_id={media_id} の先頭マジックバイトが期待と不一致"
        );
    }
}

#[test]
fn test_3_custom_protocol_range_206_and_invalid_range_416() {
    let store = MockMediaStore;
    let full_pdf = store
        .get("sample_pdf")
        .expect("sample_pdf の取得に失敗")
        .bytes;
    let total = full_pdf.len();
    assert!(total > 128, "PDF テストデータが小さすぎます");

    // 1. 通常の範囲指定（bytes=0-63）
    let req_head = Request::builder()
        .method(Method::GET)
        .uri("http://locusmedia.localhost/sample_pdf")
        .header(header::RANGE, "bytes=0-63")
        .header(header::ORIGIN, "http://localhost:1420")
        .body(Vec::new())
        .expect("Range リクエスト構築に失敗");
    let resp_head = handle_media_request(&store, &req_head, true);
    assert_eq!(resp_head.status(), StatusCode::PARTIAL_CONTENT);
    assert_eq!(
        resp_head
            .headers()
            .get(header::CONTENT_RANGE)
            .and_then(|v| v.to_str().ok()),
        Some(format!("bytes 0-63/{total}").as_str())
    );
    assert_eq!(
        resp_head
            .headers()
            .get(header::CONTENT_LENGTH)
            .and_then(|v| v.to_str().ok()),
        Some("64")
    );
    assert_eq!(resp_head.body().as_slice(), &full_pdf[0..=63]);
    assert_eq!(
        resp_head
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .and_then(|v| v.to_str().ok()),
        Some("http://localhost:1420")
    );

    // 2. 開始位置のみ指定（bytes=100-）
    let req_open = Request::builder()
        .method(Method::GET)
        .uri("http://locusmedia.localhost/sample_pdf")
        .header(header::RANGE, "bytes=100-")
        .body(Vec::new())
        .expect("open-ended Range 構築に失敗");
    let resp_open = handle_media_request(&store, &req_open, false);
    assert_eq!(resp_open.status(), StatusCode::PARTIAL_CONTENT);
    assert_eq!(resp_open.body().as_slice(), &full_pdf[100..]);

    // 3. 末尾サフィックス指定（bytes=-16）
    let req_suffix = Request::builder()
        .method(Method::GET)
        .uri("http://locusmedia.localhost/sample_pdf")
        .header(header::RANGE, "bytes=-16")
        .body(Vec::new())
        .expect("suffix Range 構築に失敗");
    let resp_suffix = handle_media_request(&store, &req_suffix, false);
    assert_eq!(resp_suffix.status(), StatusCode::PARTIAL_CONTENT);
    assert_eq!(resp_suffix.body().as_slice(), &full_pdf[total - 16..]);

    // 4. 不正 Range 各種（範囲外・逆転・構文不正・マルチレンジ）は 416 を返すこと
    let invalid_ranges = [
        format!("bytes={total}-"),
        "bytes=50-10".to_string(),
        "bytes=0-10, 20-30".to_string(),
        "bytes=-0".to_string(),
        "items=0-10".to_string(),
    ];
    for bad_range in invalid_ranges {
        let req_bad = Request::builder()
            .method(Method::GET)
            .uri("http://locusmedia.localhost/sample_pdf")
            .header(header::RANGE, bad_range.as_str())
            .body(Vec::new())
            .expect("不正 Range リクエスト構築に失敗");
        let resp_bad = handle_media_request(&store, &req_bad, false);
        assert_eq!(
            resp_bad.status(),
            StatusCode::RANGE_NOT_SATISFIABLE,
            "range={bad_range} が 416 になりませんでした"
        );
        assert_eq!(
            resp_bad
                .headers()
                .get(header::CONTENT_RANGE)
                .and_then(|v| v.to_str().ok()),
            Some(format!("bytes */{total}").as_str())
        );
    }
}

#[test]
fn test_4_custom_protocol_security_traversal_cors_and_methods() {
    let store = MockMediaStore;

    // バックスラッシュや NUL など HTTP URI パーサ前段の不正文字列も validate_media_id が直接拒否すること
    for raw_bad in ["/foo\\bar", "/a\0b", "no_leading_slash"] {
        assert!(
            validate_media_id(raw_bad).is_none(),
            "不正文字列 {raw_bad:?} が validate_media_id を通過しました"
        );
    }

    // パストラバーサルおよび不正 ID は 400 Bad Request で即時拒否されること
    let malicious_paths = [
        "/",
        "/..",
        "/../secret.sqlite3",
        "/foo/bar",
        "/foo%5cbar",
        "/%2e%2e",
        "/sample.png",
        "/sample%20png",
    ];
    for bad_path in malicious_paths {
        assert!(
            validate_media_id(bad_path).is_none(),
            "不正パス {bad_path} が validate_media_id を通過しました"
        );
        let req = Request::builder()
            .method(Method::GET)
            .uri(format!("http://locusmedia.localhost{bad_path}"))
            .body(Vec::new())
            .expect("不正パスリクエスト構築に失敗");
        let resp = handle_media_request(&store, &req, false);
        assert_eq!(
            resp.status(),
            StatusCode::BAD_REQUEST,
            "path={bad_path} が 400 になりませんでした"
        );
    }

    // 未登録の正当フォーマット ID は 404 Not Found を返すこと
    let req_404 = Request::builder()
        .method(Method::GET)
        .uri("http://locusmedia.localhost/unknown_media_id_123")
        .body(Vec::new())
        .expect("404 リクエスト構築に失敗");
    assert_eq!(
        handle_media_request(&store, &req_404, false).status(),
        StatusCode::NOT_FOUND
    );

    // GET / HEAD / OPTIONS 以外は 405 Method Not Allowed を返すこと
    let req_post = Request::builder()
        .method(Method::POST)
        .uri("http://locusmedia.localhost/sample_png")
        .body(Vec::new())
        .expect("POST リクエスト構築に失敗");
    assert_eq!(
        handle_media_request(&store, &req_post, false).status(),
        StatusCode::METHOD_NOT_ALLOWED
    );

    // HEAD リクエストは Content-Length を維持しつつボディ空で返ること
    let req_head = Request::builder()
        .method(Method::HEAD)
        .uri("http://locusmedia.localhost/sample_svg")
        .body(Vec::new())
        .expect("HEAD リクエスト構築に失敗");
    let resp_head = handle_media_request(&store, &req_head, false);
    assert_eq!(resp_head.status(), StatusCode::OK);
    assert!(resp_head.body().is_empty());
    assert!(resp_head.headers().contains_key(header::CONTENT_LENGTH));

    // OPTIONS プリフライト：許可オリジンのみ CORS 許可、未知オリジン・本番時の dev オリジンは非許可
    let req_opt_dev = Request::builder()
        .method(Method::OPTIONS)
        .uri("http://locusmedia.localhost/sample_pdf")
        .header(header::ORIGIN, "http://localhost:1420")
        .body(Vec::new())
        .expect("OPTIONS リクエスト構築に失敗");
    let resp_opt_dev_allowed = handle_media_request(&store, &req_opt_dev, true);
    assert_eq!(resp_opt_dev_allowed.status(), StatusCode::NO_CONTENT);
    assert_eq!(
        resp_opt_dev_allowed
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .and_then(|v| v.to_str().ok()),
        Some("http://localhost:1420")
    );
    let resp_opt_dev_in_prod = handle_media_request(&store, &req_opt_dev, false);
    assert!(
        resp_opt_dev_in_prod
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_none(),
        "本番設定で dev オリジンが CORS 許可されてはいけません"
    );

    let req_opt_evil = Request::builder()
        .method(Method::OPTIONS)
        .uri("http://locusmedia.localhost/sample_pdf")
        .header(header::ORIGIN, "https://evil.example")
        .body(Vec::new())
        .expect("未知 Origin リクエスト構築に失敗");
    assert!(
        handle_media_request(&store, &req_opt_evil, true)
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_none(),
        "未知オリジンへ Access-Control-Allow-Origin を返してはいけません"
    );
}

#[test]
fn test_5_spike_echo_dto_command_behavior() {
    use locus_log_lib::spike_ipc::{SpikeEchoRequest, spike_echo_dto};

    let ok_res = spike_echo_dto(SpikeEchoRequest {
        title: "  函館の夜景  ".to_string(),
        rating: Some(4.5),
        sample_count: 21,
        prefer_kind: SpikeMediaKind::ImagePng,
    })
    .expect("正常入力がエラーになりました");
    assert_eq!(ok_res.normalized_title, "函館の夜景");
    assert_eq!(ok_res.doubled_count, 42);
    assert_eq!(ok_res.selected_media.media_id, "sample_png");

    let err_empty = spike_echo_dto(SpikeEchoRequest {
        title: "   ".to_string(),
        rating: None,
        sample_count: 1,
        prefer_kind: SpikeMediaKind::Pdf,
    })
    .expect_err("空タイトルがバリデーションエラーになりませんでした");
    assert_eq!(err_empty.code, SpikeErrorCode::ValidationFailed);
    assert_eq!(err_empty.message_key, "spike.validation.empty_title");
}
