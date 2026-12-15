//! 技術スパイク #4：単一自己完結 HTML レポート生成モジュール。
//!
//! 04 5.3規約（出典クレジット自動刻印）、03 5.4規約（XSS・データ漏洩防御）、
//! および白地基準の印刷 CSS（`@page`・`@media print`・`break-inside: avoid`・表ヘッダ繰り返し）
//! を満たす HTML 文字列を副作用なしで組み立てる。

use std::fmt::Write as _;

use crate::spike_export::{SpikeExportMapBasemap, SpikeExportRequest};
use crate::spike_ipc::{SpikeError, SpikeErrorCode};
use crate::spike_media::{MediaStore, MockMediaStore};

/// 2MB（`NavigateToString` 上限目安）を判定するしきい値（バイト）。
pub const TWO_MIB_BYTES: usize = 2 * 1024 * 1024;

/// 入力 Data URL 文字列の許容最大バイト長（16 MiB）。
const MAX_DATA_URL_BYTES: usize = 16 * 1024 * 1024;

/// ストレステスト用パディングの許容上限（KB）。
const MAX_PADDING_KB: u32 = 8192;

/// Data URL の許可プレフィックス（PNG Base64 のみ許可して XSS 注入を遮断する）。
const PNG_DATA_URL_PREFIX: &str = "data:image/png;base64,";

/// プライバシー非漏洩テスト用センチネル（京都イベントのプライベートメモ）。
pub const SENTINEL_PRIVATE_MEMO_KYOTO: &str = "SECRET_MEMO_KYOTO_9482";

/// プライバシー非漏洩テスト用センチネル（箱根イベントのプライベートメモ）。
pub const SENTINEL_PRIVATE_MEMO_HAKONE: &str = "SECRET_MEMO_HAKONE_7315";

/// プライバシー非漏洩テスト用センチネル（京都イベントの費用生値）。
pub const SENTINEL_COST_KYOTO_RAW: &str = "48500";

/// プライバシー非漏洩テスト用センチネル（京都イベントのカンマ整形費用）。
pub const SENTINEL_COST_KYOTO_FMT: &str = "48,500";

/// プライバシー非漏洩テスト用センチネル（箱根イベントの費用生値）。
pub const SENTINEL_COST_HAKONE_RAW: &str = "34000";

/// プライバシー非漏洩テスト用センチネル（箱根イベントのカンマ整形費用）。
pub const SENTINEL_COST_HAKONE_FMT: &str = "34,000";

/// プライバシー非漏洩テスト用センチネル（京都イベントの緯度生値）。
pub const SENTINEL_COORD_KYOTO_LAT: &str = "34.994856";

/// プライバシー非漏洩テスト用センチネル（京都イベントの経度生値）。
pub const SENTINEL_COORD_KYOTO_LNG: &str = "135.785046";

/// プライバシー非漏洩テスト用センチネル（箱根イベントの緯度生値）。
pub const SENTINEL_COORD_HAKONE_LAT: &str = "35.232383";

/// プライバシー非漏洩テスト用センチネル（箱根イベントの経度生値）。
pub const SENTINEL_COORD_HAKONE_LNG: &str = "139.106937";

/// 単一自己完結 HTML の生成結果。
#[derive(Debug, Clone)]
pub struct BuiltReportHtml {
    /// 生成された UTF-8 HTML 文字列。
    pub html: String,
    /// UTF-8 バイト長。
    pub html_byte_size: u64,
    /// `NavigateToString` 上限目安（2 MiB）を超過しているか。
    pub exceeds_2mb: bool,
    /// 自動刻印された出典クレジット文字列一覧。
    pub applied_attributions: Vec<String>,
}

/// PoC 検証用のモックイベントレコード。
struct MockReportEvent {
    event_id: &'static str,
    date_label: &'static str,
    title: &'static str,
    category: &'static str,
    rating_tenths: u8,
    cost_jpy: u32,
    coarse_area: &'static str,
    raw_lat: &'static str,
    raw_lng: &'static str,
    public_summary: &'static str,
    private_memo: Option<&'static str>,
}

const MOCK_REPORT_EVENTS: &[MockReportEvent] = &[
    MockReportEvent {
        event_id: "evt-06",
        date_label: "2025-11-22",
        title: "京都紅葉めぐり 2泊3日",
        category: "旅行",
        rating_tenths: 50,
        cost_jpy: 48_500,
        coarse_area: "京都府 京都市東山区（概略エリア）",
        raw_lat: SENTINEL_COORD_KYOTO_LAT,
        raw_lng: SENTINEL_COORD_KYOTO_LNG,
        public_summary: "早朝の清水周辺から哲学の道まで散策。澄んだ空気と紅葉のコントラストが印象的だった。",
        private_memo: Some("宿のチェックイン暗証番号と同行者メモ（SECRET_MEMO_KYOTO_9482）"),
    },
    MockReportEvent {
        event_id: "evt-05",
        date_label: "2025-10-18",
        title: "箱根温泉 1泊2日",
        category: "旅行",
        rating_tenths: 45,
        cost_jpy: 34_000,
        coarse_area: "神奈川県 足柄下郡箱根町（概略エリア）",
        raw_lat: SENTINEL_COORD_HAKONE_LAT,
        raw_lng: SENTINEL_COORD_HAKONE_LNG,
        public_summary: "露天風呂と美術館めぐりでゆっくり休息。夕方の霧が幻想的だった。",
        private_memo: Some("自宅最寄駅からの帰宅ルート控（SECRET_MEMO_HAKONE_7315）"),
    },
    MockReportEvent {
        event_id: "evt-07",
        date_label: "2025-09-07",
        title: "札幌・小樽グルメ旅",
        category: "旅行",
        rating_tenths: 50,
        cost_jpy: 62_000,
        coarse_area: "北海道 札幌市中央区（概略エリア）",
        raw_lat: "43.061771",
        raw_lng: "141.354451",
        public_summary: "時計台周辺から小樽運河まで移動し、海鮮と珈琲を堪能した。",
        private_memo: Some("精算時の立替内訳メモ（SECRET_MEMO_SAPPORO_4109）"),
    },
    MockReportEvent {
        event_id: "evt-03",
        date_label: "2025-06-15",
        title: "鎌倉あじさい日帰り散歩",
        category: "お出かけ",
        rating_tenths: 45,
        cost_jpy: 6_800,
        coarse_area: "神奈川県 鎌倉市（概略エリア）",
        raw_lat: "35.319225",
        raw_lng: "139.546687",
        public_summary: "雨上がりの紫陽花と江ノ電沿線の景色を楽しんだ日帰り記録。",
        private_memo: None,
    },
    MockReportEvent {
        event_id: "evt-08",
        date_label: "2025-05-03",
        title: "展示会＆科学館めぐり",
        category: "お出かけ",
        rating_tenths: 35,
        cost_jpy: 4_200,
        coarse_area: "東京都 千代田区（概略エリア）",
        raw_lat: "35.681236",
        raw_lng: "139.767125",
        public_summary: "企画展の解説パネルが充実しており、関連書籍の購入メモも残した。",
        private_memo: None,
    },
    MockReportEvent {
        event_id: "evt-04",
        date_label: "2025-04-12",
        title: "雨のアウトレット買物",
        category: "買物",
        rating_tenths: 25,
        cost_jpy: 18_500,
        coarse_area: "静岡県 御殿場市（概略エリア）",
        raw_lat: "35.307214",
        raw_lng: "138.965219",
        public_summary: "悪天候で屋外移動がやや大変だったが、目当てのレインウェアを確保できた。",
        private_memo: None,
    },
    MockReportEvent {
        event_id: "evt-02",
        date_label: "2025-03-21",
        title: "映画レイトショー鑑賞",
        category: "映画",
        rating_tenths: 45,
        cost_jpy: 2_400,
        coarse_area: "東京都 新宿区（概略エリア）",
        raw_lat: "35.690921",
        raw_lng: "139.700258",
        public_summary: "音響設備の整ったスクリーンで集中して鑑賞できた。",
        private_memo: None,
    },
    MockReportEvent {
        event_id: "evt-01",
        date_label: "2025-02-11",
        title: "近所の珈琲ロースタリー",
        category: "カフェ",
        rating_tenths: 40,
        cost_jpy: 1_200,
        coarse_area: "東京都 目黒区（概略エリア）",
        raw_lat: "35.641463",
        raw_lng: "139.698171",
        public_summary: "浅煎りのシングルオリジンを試飲。休日の読書にちょうど良い静けさ。",
        private_memo: None,
    },
];

/// PNG Base64 Data URL 形式を厳格に検証する。
///
/// `<img src="...">` への属性脱出・`javascript:`・`data:text/html` 等の注入を
/// ホワイトリスト検証で構造的に遮断する。
pub fn validate_png_data_url(raw: &str) -> Result<&str, SpikeError> {
    let trimmed = raw.trim();
    if trimmed.len() > MAX_DATA_URL_BYTES {
        return Err(SpikeError {
            code: SpikeErrorCode::ValidationFailed,
            message_key: "spike.export.data_url_too_large".to_string(),
            detail: Some("PNG Data URL exceeds 16 MiB limit".to_string()),
        });
    }

    let Some(payload) = trimmed.strip_prefix(PNG_DATA_URL_PREFIX) else {
        return Err(SpikeError {
            code: SpikeErrorCode::ValidationFailed,
            message_key: "spike.export.invalid_data_url".to_string(),
            detail: Some("data URL must start with data:image/png;base64,".to_string()),
        });
    };

    if payload.is_empty()
        || !payload
            .bytes()
            .all(|b| b.is_ascii_alphanumeric() || b == b'+' || b == b'/' || b == b'=')
    {
        return Err(SpikeError {
            code: SpikeErrorCode::ValidationFailed,
            message_key: "spike.export.invalid_data_url".to_string(),
            detail: Some("PNG Data URL contains non-base64 characters".to_string()),
        });
    }

    Ok(trimmed)
}

/// 選択された背景地図モードに対応する必須出典クレジット一覧を返す（`04` 5.3規約）。
pub fn resolve_attributions(map_basemap: SpikeExportMapBasemap) -> Vec<String> {
    let n03 = "出典：国土数値情報（行政区域データ）国土交通省を加工して作成".to_string();
    match map_basemap {
        SpikeExportMapBasemap::Offline => vec![n03],
        SpikeExportMapBasemap::GsiPale => vec!["出典：国土地理院".to_string(), n03],
        SpikeExportMapBasemap::OpenFreeMapDark => vec![
            "© OpenFreeMap".to_string(),
            "© OpenStreetMap contributors".to_string(),
            n03,
        ],
    }
}

/// 単一自己完結 HTML レポートを生成する純粋関数。
///
/// プライバシー制御フラグが ON の項目は CSS 非表示ではなく構造的に除外し、
/// 出力 HTML ソースへ 1 バイトも含めない。
pub fn build_report_html(input: &SpikeExportRequest) -> Result<BuiltReportHtml, SpikeError> {
    let title = input.report_title.trim();
    if title.is_empty() {
        return Err(SpikeError {
            code: SpikeErrorCode::ValidationFailed,
            message_key: "spike.export.empty_title".to_string(),
            detail: Some("report_title must not be empty".to_string()),
        });
    }

    let echarts_url = match input.echarts_png_data_url.as_deref() {
        Some(s) if !s.trim().is_empty() => Some(validate_png_data_url(s)?),
        _ => None,
    };

    let map_url = match input.map_png_data_url.as_deref() {
        Some(s) if !s.trim().is_empty() => Some(validate_png_data_url(s)?),
        _ => None,
    };

    let padding_kb = input.padding_kb.unwrap_or(0);
    if padding_kb > MAX_PADDING_KB {
        return Err(SpikeError {
            code: SpikeErrorCode::ValidationFailed,
            message_key: "spike.export.padding_too_large".to_string(),
            detail: Some(format!("padding_kb must be <= {MAX_PADDING_KB}")),
        });
    }

    let attributions = resolve_attributions(input.map_basemap);
    let attribution_line = attributions.join(" / ");
    let privacy = &input.privacy;

    let mut html = String::with_capacity(32 * 1024 + (padding_kb as usize) * 1024);

    html.push_str("<!DOCTYPE html>\n<html lang=\"ja\">\n<head>\n");
    html.push_str("<meta charset=\"utf-8\">\n");
    html.push_str("<meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">\n");
    html.push_str(
        "<meta http-equiv=\"Content-Security-Policy\" content=\"default-src 'none'; img-src data:; style-src 'unsafe-inline'; script-src 'none'; connect-src 'none'; frame-src 'none'; object-src 'none'; base-uri 'none'; form-action 'none';\">\n",
    );
    html.push_str("<link rel=\"icon\" href=\"data:,\">\n");
    let _ = writeln!(html, "<title>{}</title>", escape_html(title));
    html.push_str("<style>\n");
    html.push_str(PRINT_REPORT_CSS);
    html.push_str("\n</style>\n</head>\n<body>\n<main class=\"report-sheet\">\n");

    // レポートヘッダ
    html.push_str("<header class=\"report-header\">\n");
    html.push_str(
        "  <div class=\"report-kicker\">LocusLog Self-Contained Report (Spike #4 PoC)</div>\n",
    );
    let _ = writeln!(html, "  <h1>{}</h1>", escape_html(title));
    html.push_str("  <div class=\"badge-row\">\n");
    let _ = writeln!(
        html,
        "    <span class=\"badge\">座標マスク: {}</span>",
        if privacy.mask_coordinates {
            "ON"
        } else {
            "OFF"
        }
    );
    let _ = writeln!(
        html,
        "    <span class=\"badge\">金額非表示: {}</span>",
        if privacy.hide_costs { "ON" } else { "OFF" }
    );
    let _ = writeln!(
        html,
        "    <span class=\"badge\">プライベートメモ非表示: {}</span>",
        if privacy.hide_private_memo {
            "ON"
        } else {
            "OFF"
        }
    );
    html.push_str("  </div>\n</header>\n");

    // KPI サマリー（hide_costs == true 時は金額 KPI カード自体を構造的に除外）
    let event_count = MOCK_REPORT_EVENTS.len();
    let avg_rating_tenths = MOCK_REPORT_EVENTS
        .iter()
        .map(|ev| u32::from(ev.rating_tenths))
        .sum::<u32>()
        / (event_count as u32);
    html.push_str("<section class=\"kpi-grid\">\n");
    let _ = writeln!(
        html,
        "  <div class=\"report-card kpi-card\"><div class=\"kpi-label\">対象イベント件数</div><div class=\"kpi-value\">{event_count} 件</div></div>"
    );
    let _ = writeln!(
        html,
        "  <div class=\"report-card kpi-card\"><div class=\"kpi-label\">平均満足度（参考値）</div><div class=\"kpi-value\">{}.{} / 5.0</div></div>",
        avg_rating_tenths / 10,
        avg_rating_tenths % 10
    );
    if !privacy.hide_costs {
        let total_cost: u32 = MOCK_REPORT_EVENTS.iter().map(|ev| ev.cost_jpy).sum();
        let _ = writeln!(
            html,
            "  <div class=\"report-card kpi-card\"><div class=\"kpi-label\">合計費用</div><div class=\"kpi-value\">¥{}</div></div>",
            format_jpy(total_cost)
        );
    }
    html.push_str("</section>\n");

    // 可視化静止画セクション（ECharts / MapLibre）
    html.push_str("<section class=\"section-block\">\n");
    html.push_str("  <h2>可視化スナップショット</h2>\n");
    html.push_str("  <div class=\"figure-grid\">\n");

    html.push_str("    <figure class=\"figure-card\">\n");
    html.push_str("      <figcaption class=\"figure-title\">解析チャート（Apache ECharts 白地出力）</figcaption>\n");
    if let Some(src) = echarts_url {
        let _ = writeln!(
            html,
            "      <img class=\"figure-img\" src=\"{src}\" alt=\"ECharts 白地レポート用グラフ\">"
        );
    } else {
        html.push_str("      <div class=\"figure-placeholder\">チャート静止画未添付（スパイク #3 または #4 から生成可能）</div>\n");
    }
    html.push_str("    </figure>\n");

    html.push_str("    <figure class=\"figure-card\">\n");
    html.push_str("      <figcaption class=\"figure-title\">行動地図（MapLibre GL JS ＋ N03 都道府県ポリゴン）</figcaption>\n");
    if let Some(src) = map_url {
        let _ = writeln!(
            html,
            "      <img class=\"figure-img\" src=\"{src}\" alt=\"MapLibre 行動地図スナップショット\">"
        );
    } else {
        html.push_str("      <div class=\"figure-placeholder\">地図静止画未添付（スパイク #3 の地図キャプチャを連携可能）</div>\n");
    }
    let _ = writeln!(
        html,
        "      <p class=\"attribution-caption\">{}</p>",
        escape_html(&attribution_line)
    );
    html.push_str("    </figure>\n");

    html.push_str("  </div>\n</section>\n");

    // 添付写真モック（MockMediaStore の PNG をインメモリ Base64 埋め込み）
    if input.include_mock_photo {
        let store = MockMediaStore;
        if let Some(photo) = store.get("sample_png") {
            let b64 = encode_base64(&photo.bytes);
            html.push_str("<section class=\"section-block\">\n");
            html.push_str("  <h2>添付写真サンプル（自己完結 Base64 埋込）</h2>\n");
            html.push_str("  <figure class=\"figure-card photo-card\">\n");
            let _ = writeln!(
                html,
                "    <img class=\"photo-img\" src=\"{PNG_DATA_URL_PREFIX}{b64}\" alt=\"モック添付写真\">"
            );
            html.push_str("    <figcaption class=\"photo-caption\">インメモリ MockMediaStore の PNG を単一 HTML へ完全同梱（外部パス参照なし）。</figcaption>\n");
            html.push_str("  </figure>\n</section>\n");
        }
    }

    // 2MB 超過ストレステスト用パディング（実デコード可能な規格準拠 PNG を埋め込む）
    if padding_kb > 0 {
        let pad_png = build_padding_png_for_base64_kb(padding_kb);
        let pad_b64 = encode_base64(&pad_png);
        html.push_str("<section class=\"section-block\">\n");
        html.push_str("  <h2>2MB 上限突破ストレステスト用埋め込み画像</h2>\n");
        html.push_str("  <figure class=\"figure-card\">\n");
        let _ = writeln!(
            html,
            "    <img class=\"padding-img\" src=\"{PNG_DATA_URL_PREFIX}{pad_b64}\" alt=\"大容量パディング検証用 PNG\">"
        );
        let _ = writeln!(
            html,
            "    <figcaption class=\"photo-caption\">目標パディング: {} KB（実 Base64 長: {} バイト / NavigateToString 2MB 制限回避確認用）</figcaption>",
            padding_kb,
            pad_b64.len()
        );
        html.push_str("  </figure>\n</section>\n");
    }

    // 一覧テーブル（thead 繰り返し＋行分断防止）
    html.push_str("<section class=\"section-block\">\n");
    html.push_str("  <h2>行動ログ一覧</h2>\n");
    html.push_str("  <table class=\"report-table\">\n");
    html.push_str("    <thead>\n      <tr>\n");
    html.push_str("        <th>日付</th>\n");
    html.push_str("        <th>タイトル</th>\n");
    html.push_str("        <th>カテゴリ</th>\n");
    html.push_str("        <th>場所</th>\n");
    html.push_str("        <th class=\"num\">満足度</th>\n");
    if !privacy.hide_costs {
        html.push_str("        <th class=\"num\">費用</th>\n");
    }
    html.push_str("      </tr>\n    </thead>\n    <tbody>\n");

    for ev in MOCK_REPORT_EVENTS {
        html.push_str("      <tr>\n");
        let _ = writeln!(html, "        <td>{}</td>", escape_html(ev.date_label));
        let _ = writeln!(html, "        <td>{}</td>", escape_html(ev.title));
        let _ = writeln!(html, "        <td>{}</td>", escape_html(ev.category));
        if privacy.mask_coordinates {
            let _ = writeln!(html, "        <td>{}</td>", escape_html(ev.coarse_area));
        } else {
            let _ = writeln!(
                html,
                "        <td>{}<br><span class=\"coord-text\">({}, {})</span></td>",
                escape_html(ev.coarse_area),
                escape_html(ev.raw_lat),
                escape_html(ev.raw_lng)
            );
        }
        let _ = writeln!(
            html,
            "        <td class=\"num\">{}.{}</td>",
            ev.rating_tenths / 10,
            ev.rating_tenths % 10
        );
        if !privacy.hide_costs {
            let _ = writeln!(
                html,
                "        <td class=\"num\">¥{}</td>",
                format_jpy(ev.cost_jpy)
            );
        }
        html.push_str("      </tr>\n");
    }
    html.push_str("    </tbody>\n  </table>\n</section>\n");

    // イベント詳細カード群（break-inside: avoid 検証＋日本語テキスト選択検証）
    html.push_str("<section class=\"section-block\">\n");
    html.push_str("  <h2>ハイライト詳細記録</h2>\n");
    html.push_str("  <div class=\"event-list\">\n");
    for ev in MOCK_REPORT_EVENTS {
        html.push_str("    <article class=\"event-card\">\n");
        html.push_str("      <div class=\"event-card-head\">\n");
        let _ = writeln!(
            html,
            "        <h3>{} <span class=\"event-id\">({})</span></h3>",
            escape_html(ev.title),
            escape_html(ev.event_id)
        );
        let _ = writeln!(
            html,
            "        <span class=\"event-meta\">{} / {} / 満足度 {}.{}</span>",
            escape_html(ev.date_label),
            escape_html(ev.category),
            ev.rating_tenths / 10,
            ev.rating_tenths % 10
        );
        html.push_str("      </div>\n");
        if privacy.mask_coordinates {
            let _ = writeln!(
                html,
                "      <p class=\"event-loc\">エリア: {}</p>",
                escape_html(ev.coarse_area)
            );
        } else {
            let _ = writeln!(
                html,
                "      <p class=\"event-loc\">エリア: {} / 座標: {}, {}</p>",
                escape_html(ev.coarse_area),
                escape_html(ev.raw_lat),
                escape_html(ev.raw_lng)
            );
        }
        if !privacy.hide_costs {
            let _ = writeln!(
                html,
                "      <p class=\"event-cost\">支出: ¥{}</p>",
                format_jpy(ev.cost_jpy)
            );
        }
        let _ = writeln!(
            html,
            "      <p class=\"event-summary\">{}</p>",
            escape_html(ev.public_summary)
        );
        if !privacy.hide_private_memo
            && let Some(memo) = ev.private_memo
        {
            let _ = writeln!(
                html,
                "      <p class=\"private-memo\"><strong>プライベートメモ:</strong> {}</p>",
                escape_html(memo)
            );
        }
        html.push_str("    </article>\n");
    }
    html.push_str("  </div>\n</section>\n");

    // 必須出典クレジットフッタ
    html.push_str("<footer class=\"report-footer\">\n");
    html.push_str("  <div class=\"footer-title\">出典・権利表記</div>\n");
    let _ = writeln!(html, "  <p>{}</p>", escape_html(&attribution_line));
    html.push_str("</footer>\n");

    html.push_str("</main>\n</body>\n</html>\n");

    let byte_len = html.len();
    let html_byte_size = u64::try_from(byte_len).unwrap_or(u64::MAX);
    Ok(BuiltReportHtml {
        html,
        html_byte_size,
        exceeds_2mb: byte_len > TWO_MIB_BYTES,
        applied_attributions: attributions,
    })
}

/// HTML テキスト／属性値向けの厳格エスケープ。
fn escape_html(input: &str) -> String {
    let mut out = String::with_capacity(input.len());
    for ch in input.chars() {
        match ch {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\'' => out.push_str("&#39;"),
            _ => out.push(ch),
        }
    }
    out
}

/// 金額を 3 桁カンマ区切り文字列へ整形する。
fn format_jpy(amount: u32) -> String {
    let digits = amount.to_string();
    let mut out = String::with_capacity(digits.len() + digits.len() / 3);
    for (idx, ch) in digits.chars().enumerate() {
        if idx > 0 && (digits.len() - idx).is_multiple_of(3) {
            out.push(',');
        }
        out.push(ch);
    }
    out
}

/// 外部クレート非依存の RFC 4648 標準 Base64 エンコーダ。
pub fn encode_base64(bytes: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity(bytes.len().div_ceil(3) * 4);
    for chunk in bytes.chunks(3) {
        let b0 = u32::from(chunk[0]);
        let b1 = if chunk.len() > 1 {
            u32::from(chunk[1])
        } else {
            0
        };
        let b2 = if chunk.len() > 2 {
            u32::from(chunk[2])
        } else {
            0
        };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        out.push(char::from(TABLE[((triple >> 18) & 0x3F) as usize]));
        out.push(char::from(TABLE[((triple >> 12) & 0x3F) as usize]));
        if chunk.len() > 1 {
            out.push(char::from(TABLE[((triple >> 6) & 0x3F) as usize]));
        } else {
            out.push('=');
        }
        if chunk.len() > 2 {
            out.push(char::from(TABLE[(triple & 0x3F) as usize]));
        } else {
            out.push('=');
        }
    }
    out
}

/// 指定 KB 相当の Base64 長を持つ規格準拠の非圧縮（stored-zlib）PNG を生成する。
fn build_padding_png_for_base64_kb(target_kb: u32) -> Vec<u8> {
    // Base64 は生バイト長の約 4/3 倍になるため、必要生バイト数 = target_kb * 1024 * 3 / 4
    let target_raw_bytes = ((u64::from(target_kb) * 1024) * 3).div_ceil(4) as usize;
    let width: u32 = 512;
    let row_bytes = 1 + (width as usize) * 3;
    let height = (target_raw_bytes.div_ceil(row_bytes)).max(1) as u32;

    let mut raw = Vec::with_capacity(row_bytes * (height as usize));
    for y in 0..height {
        raw.push(0u8); // Filter type 0 (None)
        let g = (y % 256) as u8;
        for x in 0..width {
            let r = ((x * 255) / width) as u8;
            let b = 220u8;
            raw.extend_from_slice(&[r, g, b]);
        }
    }

    let zlib_data = wrap_zlib_stored(&raw);
    let mut png = Vec::with_capacity(64 + zlib_data.len());
    png.extend_from_slice(b"\x89PNG\r\n\x1a\n");

    let mut ihdr = Vec::with_capacity(13);
    ihdr.extend_from_slice(&width.to_be_bytes());
    ihdr.extend_from_slice(&height.to_be_bytes());
    ihdr.push(8);
    ihdr.push(2);
    ihdr.push(0);
    ihdr.push(0);
    ihdr.push(0);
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

/// RFC 1950 zlib 非圧縮ブロック＋Adler-32 でバイト列を包む。
fn wrap_zlib_stored(raw: &[u8]) -> Vec<u8> {
    let mut out = Vec::with_capacity(raw.len() + (raw.len() / 65_535 + 2) * 5 + 8);
    out.extend_from_slice(&[0x78, 0x01]);

    let chunks = raw.chunks(65_535);
    let total_chunks = chunks.len().max(1);
    if raw.is_empty() {
        out.push(0x01);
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

/// 白地基準の印刷 CSS（`@page`・`@media print`・改ページ制御・表ヘッダ繰り返し）。
const PRINT_REPORT_CSS: &str = r#"@page {
  size: A4 portrait;
  margin: 14mm;
}

* {
  box-sizing: border-box;
  -webkit-print-color-adjust: exact;
  print-color-adjust: exact;
}

body {
  margin: 0;
  background-color: #ffffff;
  color: #0f172a;
  font-family: "Yu Gothic UI", "BIZ UDPGothic", "Meiryo", "Hiragino Kaku Gothic ProN", sans-serif;
  font-size: 11pt;
  line-height: 1.55;
}

.report-sheet {
  max-width: 190mm;
  margin: 0 auto;
  padding: 8mm 6mm 12mm;
  background-color: #ffffff;
}

.report-header {
  border-bottom: 2px solid #0284c7;
  padding-bottom: 10px;
  margin-bottom: 14px;
}

.report-kicker {
  font-size: 8.5pt;
  font-weight: 600;
  color: #0369a1;
  letter-spacing: 0.04em;
  text-transform: uppercase;
}

.report-header h1 {
  margin: 4px 0 8px;
  font-size: 18pt;
  line-height: 1.3;
  color: #0f172a;
}

.badge-row {
  display: flex;
  flex-wrap: wrap;
  gap: 6px;
}

.badge {
  display: inline-block;
  padding: 2px 8px;
  border-radius: 999px;
  background-color: #f1f5f9;
  border: 1px solid #cbd5e1;
  color: #334155;
  font-size: 8.5pt;
}

.kpi-grid {
  display: grid;
  grid-template-columns: repeat(auto-fit, minmax(150px, 1fr));
  gap: 10px;
  margin-bottom: 16px;
}

.report-card,
.figure-card,
.event-card {
  break-inside: avoid;
  page-break-inside: avoid;
}

.kpi-card {
  border: 1px solid #cbd5e1;
  border-radius: 8px;
  padding: 10px 12px;
  background-color: #f8fafc;
}

.kpi-label {
  font-size: 8.5pt;
  color: #475569;
}

.kpi-value {
  font-size: 15pt;
  font-weight: 700;
  color: #0f172a;
  margin-top: 2px;
}

.section-block {
  margin-bottom: 18px;
}

.section-block h2 {
  margin: 0 0 10px;
  font-size: 13pt;
  color: #0f172a;
  border-left: 4px solid #0284c7;
  padding-left: 8px;
  break-after: avoid;
  page-break-after: avoid;
}

.figure-grid {
  display: grid;
  grid-template-columns: 1fr;
  gap: 12px;
}

.figure-card {
  margin: 0;
  padding: 10px 12px;
  border: 1px solid #cbd5e1;
  border-radius: 8px;
  background-color: #ffffff;
}

.figure-title {
  font-size: 9.5pt;
  font-weight: 600;
  color: #1e293b;
  margin-bottom: 8px;
}

.figure-img {
  display: block;
  width: 100%;
  max-height: 92mm;
  object-fit: contain;
  border: 1px solid #e2e8f0;
  border-radius: 4px;
  background-color: #ffffff;
}

.figure-placeholder {
  padding: 16px;
  border: 1px dashed #94a3b8;
  border-radius: 4px;
  color: #475569;
  font-size: 9.5pt;
  text-align: center;
  background-color: #f8fafc;
}

.photo-card {
  display: flex;
  align-items: center;
  gap: 12px;
}

.photo-img {
  width: 64px;
  height: 64px;
  border: 1px solid #cbd5e1;
  border-radius: 6px;
  flex-shrink: 0;
}

.padding-img {
  display: block;
  width: 240px;
  height: 40px;
  object-fit: cover;
  border: 1px solid #cbd5e1;
  border-radius: 4px;
}

.photo-caption,
.attribution-caption {
  margin: 6px 0 0;
  font-size: 8.5pt;
  color: #475569;
}

.report-table {
  width: 100%;
  border-collapse: collapse;
  font-size: 9.5pt;
}

.report-table thead {
  display: table-header-group;
}

.report-table tfoot {
  display: table-footer-group;
}

.report-table tr {
  break-inside: avoid;
  page-break-inside: avoid;
}

.report-table th,
.report-table td {
  border: 1px solid #cbd5e1;
  padding: 6px 8px;
  text-align: left;
  vertical-align: top;
}

.report-table th {
  background-color: #f1f5f9;
  color: #0f172a;
  font-weight: 600;
}

.report-table .num {
  text-align: right;
  white-space: nowrap;
}

.coord-text {
  font-size: 8pt;
  color: #64748b;
}

.event-list {
  display: flex;
  flex-direction: column;
  gap: 10px;
}

.event-card {
  border: 1px solid #cbd5e1;
  border-radius: 8px;
  padding: 10px 12px;
  background-color: #ffffff;
}

.event-card-head {
  display: flex;
  flex-wrap: wrap;
  justify-content: space-between;
  align-items: baseline;
  gap: 6px;
  margin-bottom: 4px;
}

.event-card-head h3 {
  margin: 0;
  font-size: 11pt;
  color: #0f172a;
}

.event-id {
  font-size: 8.5pt;
  font-weight: 400;
  color: #64748b;
}

.event-meta {
  font-size: 8.5pt;
  color: #475569;
}

.event-loc,
.event-cost,
.event-summary,
.private-memo {
  margin: 4px 0 0;
  font-size: 9.5pt;
}

.private-memo {
  padding: 6px 8px;
  border-radius: 4px;
  background-color: #fef3c7;
  border: 1px solid #f59e0b;
  color: #78350f;
}

.report-footer {
  margin-top: 18px;
  padding-top: 10px;
  border-top: 1px solid #cbd5e1;
  font-size: 8.5pt;
  color: #475569;
  break-inside: avoid;
  page-break-inside: avoid;
}

.footer-title {
  font-weight: 600;
  color: #1e293b;
  margin-bottom: 4px;
}

.report-footer p {
  margin: 0;
}

@media print {
  body {
    background-color: #ffffff;
    color: #0f172a;
  }

  .report-sheet {
    max-width: none;
    padding: 0;
    margin: 0;
  }
}"#;
