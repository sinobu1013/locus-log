//! 技術スパイク #4：HTML / PDF カスタマイズ出力方式 PoC の統合テスト。
//!
//! プライバシー項目の 1 バイト非漏洩、白地基準印刷 CSS・出典クレジット自動刻印・XSS 防御、
//! 2MB 超過 HTML 生成および `locusprint` ワンタイムプロトコル（RAII 破棄含む）、
//! ならびにモック `PdfRenderer` を用いた PDF 出力パイプラインを検証する。

use std::fs;
use std::path::PathBuf;

use locus_log_lib::spike_export::html_builder::{
    SENTINEL_COORD_HAKONE_LAT, SENTINEL_COORD_HAKONE_LNG, SENTINEL_COORD_KYOTO_LAT,
    SENTINEL_COORD_KYOTO_LNG, SENTINEL_COST_HAKONE_FMT, SENTINEL_COST_HAKONE_RAW,
    SENTINEL_COST_KYOTO_FMT, SENTINEL_COST_KYOTO_RAW, SENTINEL_PRIVATE_MEMO_HAKONE,
    SENTINEL_PRIVATE_MEMO_KYOTO, TWO_MIB_BYTES, build_report_html,
};
use locus_log_lib::spike_export::pdf_renderer::{PdfRenderOutput, PdfRenderer};
use locus_log_lib::spike_export::protocol::{
    ExportPrintStore, handle_print_request, validate_print_token,
};
use locus_log_lib::spike_export::{
    SpikeExportMapBasemap, SpikeExportPrivacyOptions, SpikeExportRequest,
    execute_pdf_export_with_renderer, spike_export_html,
};
use locus_log_lib::spike_ipc::{SpikeError, SpikeErrorCode};
use tauri::http::{Method, Request, StatusCode, header};

/// テスト用の最小有効入力を作成する。
fn base_request(privacy: SpikeExportPrivacyOptions) -> SpikeExportRequest {
    SpikeExportRequest {
        report_title: "2025年 行動ログ振り返りレポート".to_string(),
        echarts_png_data_url: Some("data:image/png;base64,iVBORw0KGgo=".to_string()),
        map_png_data_url: Some("data:image/png;base64,iVBORw0KGgo=".to_string()),
        map_basemap: SpikeExportMapBasemap::Offline,
        include_mock_photo: true,
        padding_kb: None,
        privacy,
    }
}

#[test]
fn test_1_privacy_omission_zero_byte_leak() {
    // 1. 全プライバシー制御 ON: 金額・プライベートメモ・生座標が 1 バイトも含まれないこと
    let strict_req = base_request(SpikeExportPrivacyOptions {
        mask_coordinates: true,
        hide_costs: true,
        hide_private_memo: true,
    });
    let strict = build_report_html(&strict_req).expect("全マスク ON の HTML 生成に失敗");

    for forbidden in [
        SENTINEL_COST_KYOTO_RAW,
        SENTINEL_COST_KYOTO_FMT,
        SENTINEL_COST_HAKONE_RAW,
        SENTINEL_COST_HAKONE_FMT,
        "177,600",
        "合計費用",
        "支出:",
        "<th>費用</th>",
        SENTINEL_PRIVATE_MEMO_KYOTO,
        SENTINEL_PRIVATE_MEMO_HAKONE,
        "SECRET_MEMO_SAPPORO_4109",
        "プライベートメモ:</strong>",
        SENTINEL_COORD_KYOTO_LAT,
        SENTINEL_COORD_KYOTO_LNG,
        SENTINEL_COORD_HAKONE_LAT,
        SENTINEL_COORD_HAKONE_LNG,
    ] {
        assert!(
            !strict.html.contains(forbidden),
            "非表示指定された機微情報 `{forbidden}` が HTML ソース内に漏洩しています"
        );
    }

    // 概略エリア表記は維持されること
    assert!(
        strict.html.contains("京都府 京都市東山区（概略エリア）"),
        "座標マスク ON 時も概略エリア名は出力される必要があります"
    );

    // 2. 対照テスト（全フラグ OFF）: 金額・プライベートメモ・生座標が意図どおり出力されること
    let open_req = base_request(SpikeExportPrivacyOptions {
        mask_coordinates: false,
        hide_costs: false,
        hide_private_memo: false,
    });
    let open = build_report_html(&open_req).expect("全マスク OFF の HTML 生成に失敗");

    for expected in [
        SENTINEL_COST_KYOTO_FMT,
        SENTINEL_COST_HAKONE_FMT,
        "合計費用",
        SENTINEL_PRIVATE_MEMO_KYOTO,
        SENTINEL_PRIVATE_MEMO_HAKONE,
        SENTINEL_COORD_KYOTO_LAT,
        SENTINEL_COORD_KYOTO_LNG,
        SENTINEL_COORD_HAKONE_LAT,
        SENTINEL_COORD_HAKONE_LNG,
    ] {
        assert!(
            open.html.contains(expected),
            "全マスク OFF 時に期待文字列 `{expected}` が HTML に含まれていません"
        );
    }
}

#[test]
fn test_2_white_print_css_attributions_and_xss_defense() {
    let cases = [
        (
            SpikeExportMapBasemap::Offline,
            vec!["出典：国土数値情報（行政区域データ）国土交通省を加工して作成"],
        ),
        (
            SpikeExportMapBasemap::GsiPale,
            vec![
                "出典：国土地理院",
                "出典：国土数値情報（行政区域データ）国土交通省を加工して作成",
            ],
        ),
        (
            SpikeExportMapBasemap::OpenFreeMapDark,
            vec![
                "© OpenFreeMap",
                "© OpenStreetMap contributors",
                "出典：国土数値情報（行政区域データ）国土交通省を加工して作成",
            ],
        ),
    ];

    for (basemap, expected_credits) in cases {
        let mut req = base_request(SpikeExportPrivacyOptions {
            mask_coordinates: true,
            hide_costs: true,
            hide_private_memo: true,
        });
        req.map_basemap = basemap;
        req.report_title = "<script>alert(\"xss\")</script> & レポート".to_string();

        let built = build_report_html(&req).expect("HTML 生成に失敗");

        // 白地基準印刷 CSS 要素の網羅確認
        for css_token in [
            "@page",
            "@media print",
            "background-color: #ffffff",
            "break-inside: avoid",
            "display: table-header-group",
        ] {
            assert!(
                built.html.contains(css_token),
                "印刷 CSS 要素 `{css_token}` が含まれていません"
            );
        }

        // 出典クレジット自動刻印確認
        for credit in expected_credits {
            assert!(
                built.html.contains(credit),
                "basemap={basemap:?} の必須出典 `{credit}` が刻印されていません"
            );
        }

        // XSS エスケープ確認（生 <script> が存在しないこと）
        assert!(
            !built.html.contains("<script>alert"),
            "タイトル内の script タグが生出力されています"
        );
        assert!(
            built
                .html
                .contains("&lt;script&gt;alert(&quot;xss&quot;)&lt;/script&gt; &amp; レポート"),
            "タイトルの HTML エスケープ結果が期待と一致しません"
        );
    }

    // 不正 Data URL は ValidationFailed で拒否されること
    for malicious_url in [
        "javascript:alert(1)",
        "data:text/html;base64,PHNjcmlwdD4=",
        "data:image/png;base64,abc\" onerror=\"alert(1)",
        "data:image/png;base64,",
    ] {
        let mut req = base_request(SpikeExportPrivacyOptions {
            mask_coordinates: true,
            hide_costs: true,
            hide_private_memo: true,
        });
        req.echarts_png_data_url = Some(malicious_url.to_string());
        let err = build_report_html(&req).expect_err("不正 Data URL が通過しました");
        assert_eq!(err.code, SpikeErrorCode::ValidationFailed);
    }
}

#[test]
fn test_3_over_2mb_html_and_locusprint_onetime_protocol() {
    let mut req = base_request(SpikeExportPrivacyOptions {
        mask_coordinates: true,
        hide_costs: true,
        hide_private_memo: true,
    });
    req.padding_kb = Some(2600);

    let built = build_report_html(&req).expect("2MB 超 HTML 生成に失敗");
    assert!(
        built.html.len() > TWO_MIB_BYTES,
        "パディング指定時に 2 MiB を超えていません: {} bytes",
        built.html.len()
    );
    assert!(built.exceeds_2mb);

    let store = ExportPrintStore::default();
    let expected_bytes = built.html.into_bytes();
    let (token, _guard) = store
        .register_once(expected_bytes.clone())
        .expect("ワンタイム HTML 登録に失敗");

    // 1 回目 GET は 200 OK・厳格 CSP・キャッシュ禁止・CORS 非付与・本文完全一致
    let req_get = Request::builder()
        .method(Method::GET)
        .uri(format!("http://locusprint.localhost/{token}"))
        .body(Vec::new())
        .expect("GET リクエスト構築に失敗");
    let resp_ok = handle_print_request(&store, &req_get);
    assert_eq!(resp_ok.status(), StatusCode::OK);
    assert_eq!(
        resp_ok
            .headers()
            .get(header::CONTENT_TYPE)
            .and_then(|v| v.to_str().ok()),
        Some("text/html; charset=utf-8")
    );
    assert_eq!(
        resp_ok
            .headers()
            .get(header::CACHE_CONTROL)
            .and_then(|v| v.to_str().ok()),
        Some("private, no-store")
    );
    assert_eq!(
        resp_ok
            .headers()
            .get(header::X_CONTENT_TYPE_OPTIONS)
            .and_then(|v| v.to_str().ok()),
        Some("nosniff")
    );
    let csp = resp_ok
        .headers()
        .get(header::CONTENT_SECURITY_POLICY)
        .and_then(|v| v.to_str().ok())
        .expect("CSP ヘッダが付与されていません");
    assert!(csp.contains("script-src 'none'"));
    assert!(
        resp_ok
            .headers()
            .get(header::ACCESS_CONTROL_ALLOW_ORIGIN)
            .is_none(),
        "locusprint 応答へ CORS 許可ヘッダを付与してはいけません"
    );
    assert_eq!(resp_ok.body(), &expected_bytes);

    // 2 回目 GET はワンタイム消費済みのため 404 Not Found
    let resp_second = handle_print_request(&store, &req_get);
    assert_eq!(resp_second.status(), StatusCode::NOT_FOUND);

    // 不正パス・トラバーサルは 400 Bad Request
    for bad_path in ["/", "/../secret", "/%2e%2e", "/a/b"] {
        assert!(validate_print_token(bad_path).is_none());
        let req_bad = Request::builder()
            .method(Method::GET)
            .uri(format!("http://locusprint.localhost{bad_path}"))
            .body(Vec::new())
            .expect("不正パスリクエスト構築に失敗");
        assert_eq!(
            handle_print_request(&store, &req_bad).status(),
            StatusCode::BAD_REQUEST
        );
    }

    // POST は 405 Method Not Allowed
    let req_post = Request::builder()
        .method(Method::POST)
        .uri(format!("http://locusprint.localhost/{token}"))
        .body(Vec::new())
        .expect("POST リクエスト構築に失敗");
    assert_eq!(
        handle_print_request(&store, &req_post).status(),
        StatusCode::METHOD_NOT_ALLOWED
    );

    // 未消費のまま PrintTokenGuard をドロップするとストアから確実に削除される（RAII 破棄）
    let unconsumed_token = {
        let (tok, guard) = store
            .register_once(b"<html></html>".to_vec())
            .expect("RAII 検証用登録に失敗");
        assert!(store.contains(&tok));
        drop(guard);
        tok
    };
    assert!(
        !store.contains(&unconsumed_token),
        "PrintTokenGuard の Drop で未消費トークンが削除されていません"
    );
}

/// 統合テスト用のモック PDF レンダラー。
struct MockPdfRenderer {
    payload: Vec<u8>,
    used_stream_api: bool,
}

impl PdfRenderer for MockPdfRenderer {
    async fn render_html_to_pdf(
        &self,
        _html_bytes: Vec<u8>,
    ) -> Result<PdfRenderOutput, SpikeError> {
        Ok(PdfRenderOutput {
            pdf_bytes: self.payload.clone(),
            used_stream_api: self.used_stream_api,
        })
    }
}

#[test]
fn test_4_html_export_and_mock_pdf_renderer_pipeline() {
    let req = base_request(SpikeExportPrivacyOptions {
        mask_coordinates: true,
        hide_costs: true,
        hide_private_memo: true,
    });

    // 1. HTML ファイル保存コマンドの検証（%TEMP% 配下へ出力し終了時に掃除）
    let html_res = spike_export_html(req.clone()).expect("spike_export_html に失敗");
    let html_path = PathBuf::from(&html_res.output_path);
    assert!(html_path.exists(), "出力 HTML ファイルが存在しません");
    let written = fs::read_to_string(&html_path).expect("出力 HTML 読込に失敗");
    assert_eq!(written.len() as u64, html_res.html_byte_size);
    let _ = fs::remove_file(&html_path);

    // 2. モック PdfRenderer 経由の正常 PDF パイプライン検証
    let test_dir = std::env::temp_dir().join("locuslog_spike4_test");
    let valid_renderer = MockPdfRenderer {
        payload: b"%PDF-1.4\n%mock\n%%EOF\n".to_vec(),
        used_stream_api: true,
    };
    let pdf_res = tauri::async_runtime::block_on(execute_pdf_export_with_renderer(
        &valid_renderer,
        &req,
        &test_dir,
    ))
    .expect("モック PDF 出力に失敗");
    assert!(pdf_res.used_stream_api);
    assert!(pdf_res.pdf_header_valid);
    let pdf_path = PathBuf::from(&pdf_res.output_path);
    assert!(pdf_path.exists());
    let _ = fs::remove_file(&pdf_path);

    // 3. 非 PDF バイト列を返す異常レンダラーは ExportFailed となること
    let broken_renderer = MockPdfRenderer {
        payload: b"NOT_A_PDF".to_vec(),
        used_stream_api: false,
    };
    let err = tauri::async_runtime::block_on(execute_pdf_export_with_renderer(
        &broken_renderer,
        &req,
        &test_dir,
    ))
    .expect_err("不正 PDF ヘッダがエラーになりませんでした");
    assert_eq!(err.code, SpikeErrorCode::ExportFailed);
    let _ = fs::remove_dir_all(&test_dir);
}
