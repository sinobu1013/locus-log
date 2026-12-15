//! 技術スパイク #2：Rust ⇔ TypeScript 型契約（`tauri-specta`）検証用モジュール。
//!
//! 00 3.2規約（型契約）、00 3.3規約（統一エラー契約）、06 5.3規約（IPC DTO `snake_case` 統一）
//! の実機検証を目的とした最小限の DTO および Tauri Command を定義する。

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::spike_media::{MediaStore, MockMediaStore};

/// 統一エラー契約（`00` 3.3規約）を模した機械判定用エラー分類。
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type, PartialEq, Eq)]
pub enum SpikeErrorCode {
    /// 入力値検証に失敗した場合。
    ValidationFailed,
    /// 指定対象が存在しない場合。
    NotFound,
    /// HTML / PDF 出力や WebView2 印刷処理に失敗した場合。
    ExportFailed,
    /// 非表示 WebView の読込・PDF 化が制限時間内に完了しなかった場合。
    Timeout,
    /// 想定外の内部エラーが発生した場合。
    Internal,
}

/// Tauri Command 境界から返却する構造化エラー DTO（`00` 3.3規約）。
#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq)]
pub struct SpikeError {
    /// UI 側での分岐判定に用いる安定したエラー分類。
    pub code: SpikeErrorCode,
    /// ユーザー向け案内文へマッピングするメッセージキー。
    pub message_key: String,
    /// 任意パラメータや安全な補助診断情報（機微情報は含めない）。
    pub detail: Option<String>,
}

/// カスタムプロトコル検証で配信するメディア種別。
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum SpikeMediaKind {
    /// PNG 画像。
    ImagePng,
    /// SVG ベクタ画像。
    ImageSvg,
    /// PDF 文書。
    Pdf,
}

/// カスタムプロトコル経由で参照するメディアの論理メタ情報 DTO。
///
/// 03 2.3規約に従い、ローカル実ファイルパスは一切含めず論理識別子 `media_id` のみを公開する。
#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq)]
pub struct SpikeMediaDescriptor {
    /// メディアの論理識別子（カスタムプロトコルのパス部として使用する）。
    pub media_id: String,
    /// メディア種別。
    pub kind: SpikeMediaKind,
    /// 配信時に付与する MIME タイプ。
    pub mime_type: String,
    /// バイトサイズ（`u64` → TS `number` 変換の検証対象）。
    pub byte_size: u64,
}

/// 型自動生成検証用の入力 DTO（構造体・`Option<T>`・数値型・enum を網羅）。
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct SpikeEchoRequest {
    /// 検証用タイトル（空文字の場合は `ValidationFailed` を返す）。
    pub title: String,
    /// 任意の満足度スコア（`1.0`〜`5.0` の範囲外は `ValidationFailed`）。
    pub rating: Option<f64>,
    /// 検証用整数カウンタ。
    pub sample_count: i32,
    /// 返却対象として選択するモックメディア種別。
    pub prefer_kind: SpikeMediaKind,
}

/// 型自動生成検証用の応答 DTO。
#[derive(Debug, Clone, Serialize, Deserialize, Type)]
pub struct SpikeEchoResponse {
    /// 前後空白を除去したタイトル文字列。
    pub normalized_title: String,
    /// 入力された任意の満足度スコア。
    pub rating: Option<f64>,
    /// `sample_count` を 2 倍した計算結果。
    pub doubled_count: i32,
    /// 選択されたモックメディアのメタ情報。
    pub selected_media: SpikeMediaDescriptor,
}

/// 入力 DTO を検証し、正規化済み応答または構造化エラー `SpikeError` を返却する。
///
/// Tauri 2.13+ のネイティブコマンドメタデータ対応により、`#[specta::specta]` なしで
/// `tauri-specta` が引数・戻り値・エラー型を自動収集する。
#[tauri::command]
pub fn spike_echo_dto(input: SpikeEchoRequest) -> Result<SpikeEchoResponse, SpikeError> {
    let trimmed = input.title.trim();
    if trimmed.is_empty() {
        return Err(SpikeError {
            code: SpikeErrorCode::ValidationFailed,
            message_key: "spike.validation.empty_title".to_string(),
            detail: Some("title must not be empty".to_string()),
        });
    }

    if let Some(rating) = input.rating
        && (!rating.is_finite() || !(1.0..=5.0).contains(&rating))
    {
        return Err(SpikeError {
            code: SpikeErrorCode::ValidationFailed,
            message_key: "spike.validation.rating_out_of_range".to_string(),
            detail: Some("rating must be between 1.0 and 5.0".to_string()),
        });
    }

    let store = MockMediaStore;
    let selected_media = store
        .list_descriptors()
        .into_iter()
        .find(|item| item.kind == input.prefer_kind)
        .ok_or_else(|| SpikeError {
            code: SpikeErrorCode::NotFound,
            message_key: "spike.media.not_found".to_string(),
            detail: None,
        })?;

    Ok(SpikeEchoResponse {
        normalized_title: trimmed.to_string(),
        rating: input.rating,
        doubled_count: input.sample_count.saturating_mul(2),
        selected_media,
    })
}

/// カスタムプロトコル検証用のモックメディア一覧を返却する。
#[tauri::command]
pub fn spike_list_mock_media() -> Vec<SpikeMediaDescriptor> {
    let store = MockMediaStore;
    store.list_descriptors()
}
