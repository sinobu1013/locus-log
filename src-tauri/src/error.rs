//! LocusLog 統一構造化エラーモジュール。
//!
//! `00` 3.3規約および `06` 4.2規約に基づき、Rust 内部ドメインエラー（[`AppError`]）と
//! Tauri Command 境界の IPC 返却 DTO（[`AppErrorDto`]）を型レベルで分離する。
//! `detail` は `logs/` 構造化 JSONL 専用とし、IPC レスポンスへ一切露出しない。

use std::borrow::Cow;
use std::collections::BTreeMap;
use std::fmt;

use serde::{Deserialize, Serialize};
use specta::Type;
use thiserror::Error;

/// LocusLog 共通のドメイン処理結果型。
pub type AppResult<T> = Result<T, AppError>;

/// UI 分岐判定および構造化ログ記録に用いる安定したエラー分類コード。
///
/// `06` 5.3規約に従い、JSON / IPC / JSONL ログではすべて `snake_case` で表現する。
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type, PartialEq, Eq, Hash)]
#[serde(rename_all = "snake_case")]
pub enum ErrorCode {
    /// 入力値検証に失敗した場合（必須欠落・範囲外・形式不正）。
    ValidationFailed,
    /// 指定された対象レコード・アセット・コードが存在しない場合。
    NotFound,
    /// 一意制約や論理削除復元時の衝突が発生した場合（`02` 4.2規約）。
    Conflict,
    /// アプリまたは Vault がロック中のため操作を実行できない場合（`v0.2.0`）。
    AuthLocked,
    /// マスターパスフレーズまたはリカバリーキーが一致しない場合（`03` 4.1規約）。
    AuthInvalidPassphrase,
    /// 連続誤入力による段階的待機（レート制限）中の場合（`00` 3.3規約）。
    AuthRateLimited,
    /// 重要4操作の実行に必要な再認証が未完了の場合（`03`規約）。
    AuthReauthRequired,
    /// SQLite ロック競合により書込・読取を完了できなかった場合（`02` 2.4規約）。
    DbLocked,
    /// DB スキーママイグレーション適用に失敗した場合（`02` 2.4規約）。
    MigrationFailed,
    /// 未対応の未来版スキーマまたはフォーマットを安全拒否した場合（`00` 3.3規約）。
    UnsupportedFutureSchema,
    /// バックアップファイルの改ざん・破損・整合性不一致を検知した場合（`03`規約）。
    BackupCorrupted,
    /// メディア実体の BLAKE3 ハッシュ不一致または欠損を検知した場合（`02` 4.3規約）。
    MediaIntegrityMismatch,
    /// Open-Meteo 等の外部サービス連携に失敗した場合（`v0.4.0`）。
    ExternalServiceFailed,
    /// HTML / PDF / 標準 JSON エクスポート処理に失敗した場合。
    ExportFailed,
    /// 非表示 WebView 印刷や外部連携が制限時間内に完了しなかった場合。
    Timeout,
    /// ローカルファイルやディレクトリの I/O 処理に失敗した場合。
    IoFailed,
    /// 想定外の内部エラーが発生した場合。
    Internal,
}

impl ErrorCode {
    /// `snake_case` 表現の静的文字列を返却する。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::ValidationFailed => "validation_failed",
            Self::NotFound => "not_found",
            Self::Conflict => "conflict",
            Self::AuthLocked => "auth_locked",
            Self::AuthInvalidPassphrase => "auth_invalid_passphrase",
            Self::AuthRateLimited => "auth_rate_limited",
            Self::AuthReauthRequired => "auth_reauth_required",
            Self::DbLocked => "db_locked",
            Self::MigrationFailed => "migration_failed",
            Self::UnsupportedFutureSchema => "unsupported_future_schema",
            Self::BackupCorrupted => "backup_corrupted",
            Self::MediaIntegrityMismatch => "media_integrity_mismatch",
            Self::ExternalServiceFailed => "external_service_failed",
            Self::ExportFailed => "export_failed",
            Self::Timeout => "timeout",
            Self::IoFailed => "io_failed",
            Self::Internal => "internal",
        }
    }
}

impl fmt::Display for ErrorCode {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Rust 内部ドメイン層で伝播する統一構造化エラー。
///
/// `Display` 実装では `detail` を出力せず、`to_string()` 経由の意図しない内部詳細漏洩を防ぐ。
/// 内部診断要約 `detail` は [`AppError::detail`] 経由で `logs/` JSONL ロガーのみが参照する。
#[derive(Debug, Error)]
#[error("[{code}] {message_key}")]
pub struct AppError {
    /// 機械判定用の安定したエラー分類コード。
    code: ErrorCode,
    /// UI 側で日本語案内文へ解決するためのメッセージキー。
    message_key: Cow<'static, str>,
    /// メッセージ差し込み用の安全な任意パラメータ（影響件数・待機秒数等）。
    params: Option<BTreeMap<String, String>>,
    /// `logs/` 構造化 JSONL 専用の内部診断要約（機微情報・生 SQL は格納禁止）。
    detail: Option<String>,
}

impl AppError {
    /// 指定したエラー分類とメッセージキーから [`AppError`] を生成する。
    pub fn new(code: ErrorCode, message_key: impl Into<Cow<'static, str>>) -> Self {
        Self {
            code,
            message_key: message_key.into(),
            params: None,
            detail: None,
        }
    }

    /// 入力値検証エラー（[`ErrorCode::ValidationFailed`]）を生成する。
    pub fn validation(message_key: impl Into<Cow<'static, str>>) -> Self {
        Self::new(ErrorCode::ValidationFailed, message_key)
    }

    /// 対象未存在エラー（[`ErrorCode::NotFound`]）を生成する。
    pub fn not_found(message_key: impl Into<Cow<'static, str>>) -> Self {
        Self::new(ErrorCode::NotFound, message_key)
    }

    /// 衝突エラー（[`ErrorCode::Conflict`]）を生成する。
    pub fn conflict(message_key: impl Into<Cow<'static, str>>) -> Self {
        Self::new(ErrorCode::Conflict, message_key)
    }

    /// I/O エラー（[`ErrorCode::IoFailed`]）を生成する。
    pub fn io(message_key: impl Into<Cow<'static, str>>) -> Self {
        Self::new(ErrorCode::IoFailed, message_key)
    }

    /// 内部エラー（[`ErrorCode::Internal`]）を生成する。
    pub fn internal(message_key: impl Into<Cow<'static, str>>) -> Self {
        Self::new(ErrorCode::Internal, message_key)
    }

    /// 未来版スキーマ拒否エラー（[`ErrorCode::UnsupportedFutureSchema`]）を生成する。
    pub fn unsupported_future_schema(message_key: impl Into<Cow<'static, str>>) -> Self {
        Self::new(ErrorCode::UnsupportedFutureSchema, message_key)
    }

    /// ユーザー案内文への差し込みパラメータを 1 件追加する。
    ///
    /// パスフレーズ・鍵・感想本文などの機微情報は設定してはならない（`06` 4.4規約）。
    pub fn with_param(mut self, key: impl Into<String>, value: impl Into<String>) -> Self {
        self.params
            .get_or_insert_with(BTreeMap::new)
            .insert(key.into(), value.into());
        self
    }

    /// `logs/` 構造化 JSONL 専用の内部診断要約を付与する。
    ///
    /// `00` 3.3規約および `06` 4.4規約に従い、生 SQL・パスフレーズ・暗号鍵・感想本文は含めない。
    pub fn with_detail(mut self, detail: impl Into<String>) -> Self {
        self.detail = Some(detail.into());
        self
    }

    /// [`std::io::Error`] から安全な [`AppError`] へ変換する。
    ///
    /// 生のファイルパスや OS 依存文字列の漏洩を抑えるため、`detail` には操作名と
    /// `io::ErrorKind` のみを記録する。
    pub fn from_io(operation: &'static str, err: &std::io::Error) -> Self {
        Self::io("error.io.operation_failed")
            .with_detail(format!("operation={operation}, kind={:?}", err.kind()))
    }

    /// [`rusqlite::Error`] から安全な [`AppError`] へ変換する。
    ///
    /// `06` 4.4規約: 生 SQL 文をログやエラーへ出力しないため、`err.to_string()` は使用せず
    /// SQLite エラーコード分類のみを `detail` へ記録する。
    pub fn from_rusqlite(operation: &'static str, err: &rusqlite::Error) -> Self {
        let sqlite_err = match err {
            rusqlite::Error::SqliteFailure(e, _)
            | rusqlite::Error::SqlInputError { error: e, .. } => Some(e),
            _ => err.sqlite_error(),
        };
        let is_locked = matches!(
            sqlite_err.map(|e| e.code),
            Some(rusqlite::ErrorCode::DatabaseBusy | rusqlite::ErrorCode::DatabaseLocked)
        );
        let code = if is_locked {
            ErrorCode::DbLocked
        } else {
            ErrorCode::Internal
        };
        let message_key = if is_locked {
            "error.db.locked"
        } else {
            "error.db.operation_failed"
        };
        let detail = match sqlite_err {
            Some(e) => format!(
                "operation={operation}, sqlite_code={:?}, extended_code={}",
                e.code, e.extended_code
            ),
            None => format!("operation={operation}, sqlite_error_kind=non_ffi"),
        };
        Self::new(code, message_key).with_detail(detail)
    }

    /// エラー分類コードを返却する。
    pub fn code(&self) -> ErrorCode {
        self.code
    }

    /// メッセージキーを返却する。
    pub fn message_key(&self) -> &str {
        &self.message_key
    }

    /// 差し込みパラメータを返却する。
    pub fn params(&self) -> Option<&BTreeMap<String, String>> {
        self.params.as_ref()
    }

    /// ログ専用の内部診断要約を返却する。
    pub fn detail(&self) -> Option<&str> {
        self.detail.as_deref()
    }

    /// IPC 返却専用の [`AppErrorDto`] へ変換する（`detail` は構造的に除外される）。
    pub fn to_ipc_dto(&self) -> AppErrorDto {
        AppErrorDto {
            code: self.code,
            message_key: self.message_key.to_string(),
            params: self.params.clone(),
        }
    }
}

impl From<AppError> for AppErrorDto {
    fn from(value: AppError) -> Self {
        AppErrorDto {
            code: value.code,
            message_key: value.message_key.into_owned(),
            params: value.params,
        }
    }
}

/// Tauri Command 境界からフロントエンドへ返却する統一構造化エラー DTO。
///
/// `00` 3.3規約に基づき、`code`・`message_key`・任意の `params` のみを公開し、
/// 内部診断情報 `detail` はフィールド自体を持たないことで非露出を型レベルで保証する。
#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq)]
pub struct AppErrorDto {
    /// UI 側での分岐判定に用いる唯一の機械判定コード。
    pub code: ErrorCode,
    /// ユーザー向け日本語案内文へ解決するためのメッセージキー。
    pub message_key: String,
    /// 案内文への差し込み用パラメータ（影響件数・待機秒数等、機微情報は含めない）。
    pub params: Option<BTreeMap<String, String>>,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn error_code_serializes_as_snake_case() {
        let json = serde_json::to_string(&ErrorCode::UnsupportedFutureSchema).unwrap();
        assert_eq!(json, "\"unsupported_future_schema\"");

        let json_val = serde_json::to_string(&ErrorCode::ValidationFailed).unwrap();
        assert_eq!(json_val, "\"validation_failed\"");
    }

    #[test]
    fn app_error_dto_never_exposes_detail() {
        let secret_detail = "internal_diagnostic_only_token_xyz";
        let err = AppError::validation("error.validation.invalid_input")
            .with_param("field", "title")
            .with_detail(secret_detail);

        // Display 出力にも detail を含めないこと
        let displayed = err.to_string();
        assert!(!displayed.contains(secret_detail));
        assert_eq!(
            displayed,
            "[validation_failed] error.validation.invalid_input"
        );

        // IPC DTO の JSON シリアライズにも detail キー・値が一切含まれないこと
        let dto: AppErrorDto = err.into();
        let serialized = serde_json::to_string(&dto).unwrap();
        assert!(!serialized.contains("detail"));
        assert!(!serialized.contains(secret_detail));
        assert!(serialized.contains("\"code\":\"validation_failed\""));
        assert!(serialized.contains("\"message_key\":\"error.validation.invalid_input\""));
        assert!(serialized.contains("\"field\":\"title\""));
    }

    #[test]
    fn rusqlite_conversion_hides_raw_sql() {
        let err = rusqlite::Error::SqlInputError {
            error: rusqlite::ffi::Error::new(rusqlite::ffi::SQLITE_BUSY),
            msg: "database is locked".to_string(),
            sql: "SELECT review_memo FROM events WHERE title = 'secret'".to_string(),
            offset: 0,
        };
        let app_err = AppError::from_rusqlite("query_events", &err);
        assert_eq!(app_err.code(), ErrorCode::DbLocked);
        let detail = app_err.detail().unwrap_or_default();
        assert!(!detail.contains("SELECT"));
        assert!(!detail.contains("review_memo"));
        assert!(!detail.contains("secret"));
    }
}
