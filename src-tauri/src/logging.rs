//! `logs/` 構造化 JSONL ロガーモジュール。
//!
//! `02` 4.5規約および `06` 4.4規約に基づき、SQLite DB 外の `logs/` ディレクトリへ
//! 1 行 1 JSON の構造化ログを出力する。日次・サイズ上限・世代保持ローテーションと、
//! 機微情報（パスフレーズ・暗号鍵・`PRAGMA key`・生 SQL・感想本文）の強制サニタイズを備える。

use std::collections::BTreeMap;
use std::fs::{self, File, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use jiff::Timestamp;
use jiff::tz::TimeZone;
use serde::Serialize;

use crate::error::{AppError, AppResult, ErrorCode};

/// 既定の 1 ログファイルあたりの最大バイト数（5 MiB）。
pub const DEFAULT_MAX_LOG_FILE_BYTES: u64 = 5 * 1024 * 1024;

/// 既定のログファイル保持世代数。
pub const DEFAULT_MAX_LOG_FILES: usize = 14;

/// 1 メッセージ／文字列フィールドの最大文字数上限（感想本文等の長文ダンプ抑止）。
const MAX_SANITIZED_CHARS: usize = 512;

/// ログファイル名の共通プレフィックス。
const LOG_FILE_PREFIX: &str = "locuslog-";

/// ログファイル名の拡張子。
const LOG_FILE_SUFFIX: &str = ".jsonl";

/// 機微情報を含む可能性があるため値を強制マスクするフィールドキー断片（小文字統一）。
const SENSITIVE_KEY_FRAGMENTS: &[&str] = &[
    "passphrase",
    "password",
    "recovery_key",
    "secret",
    "token",
    "dek",
    "kek",
    "subkey",
    "raw_key",
    "pragma_key",
    "sql",
    "query",
    "review_memo",
    "private_memo",
    "memo",
    "summary",
    "next_action_memo",
    "outfit_memo",
    "news_memo",
    "reaction_memo",
    "draft",
];

/// 構造化ログの重要度レベル。
#[derive(Debug, Clone, Copy, Serialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum LogLevel {
    /// 開発・詳細診断用ログ。
    Debug,
    /// 通常運用の主要イベント記録。
    Info,
    /// 回復可能な異常・警告。
    Warn,
    /// 処理失敗・要確認エラー。
    Error,
}

/// ログファイルのローテーションおよび世代保持設定。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LogRotationConfig {
    /// 1 ファイルあたりの最大バイト数（超過時に当日連番ファイルへローテーション）。
    pub max_file_bytes: u64,
    /// `logs/` 配下に保持する最大ファイル数（超過した最古ファイルから自動削除）。
    pub max_files: usize,
}

impl Default for LogRotationConfig {
    fn default() -> Self {
        Self {
            max_file_bytes: DEFAULT_MAX_LOG_FILE_BYTES,
            max_files: DEFAULT_MAX_LOG_FILES,
        }
    }
}

/// ロガーへ渡す 1 件分のログ入力パラメータ。
#[derive(Debug)]
pub struct LogEntry<'a> {
    /// 重要度レベル。
    pub level: LogLevel,
    /// 発生元モジュール・サブシステム識別子。
    pub target: &'a str,
    /// 機械判定可能な `snake_case` イベント名。
    pub event: &'a str,
    /// エラー伴う場合の統一エラー分類コード。
    pub error_code: Option<ErrorCode>,
    /// 短い診断メッセージ（出力時に必ずサニタイズされる）。
    pub message: Option<&'a str>,
    /// 構造化メタフィールド（出力時に必ずサニタイズされる）。
    pub fields: BTreeMap<String, serde_json::Value>,
}

/// JSONL 1 行としてシリアライズする構造化ログレコード。
#[derive(Debug, Serialize)]
struct LogRecord<'a> {
    /// UTC ISO 8601 ミリ秒タイムスタンプ（`YYYY-MM-DDTHH:MM:SS.sssZ`）。
    ts: String,
    /// ログレベル。
    level: LogLevel,
    /// 発生元モジュール・サブシステム識別子。
    target: &'a str,
    /// 機械判定可能な `snake_case` イベント名。
    event: &'a str,
    /// エラー伴う場合の統一エラー分類コード。
    #[serde(skip_serializing_if = "Option::is_none")]
    error_code: Option<ErrorCode>,
    /// サニタイズ済みの短い診断メッセージ。
    #[serde(skip_serializing_if = "Option::is_none")]
    message: Option<String>,
    /// サニタイズ済みの構造化メタフィールド。
    #[serde(skip_serializing_if = "BTreeMap::is_empty")]
    fields: BTreeMap<String, serde_json::Value>,
}

/// ロガー内部の可変ファイル状態。
#[derive(Debug)]
struct LoggerInner {
    /// 現在オープンしている日付キー（`YYYY-MM-DD`）。
    current_date: Option<String>,
    /// 現在オープンしている書き込み用ファイルハンドル。
    active_file: Option<File>,
    /// 現行ファイルの現在バイトサイズ。
    current_size: u64,
}

/// `logs/` 配下へ構造化 JSONL を出力するスレッドセーフなロガー。
#[derive(Debug)]
pub struct JsonlLogger {
    /// ログ出力先ディレクトリ。
    logs_dir: PathBuf,
    /// ローテーション・世代保持設定。
    config: LogRotationConfig,
    /// ファイル書き込みを直列化する内部状態。
    inner: Mutex<LoggerInner>,
}

impl JsonlLogger {
    /// 指定ディレクトリ向けの [`JsonlLogger`] を初期化する。
    ///
    /// 出力先ディレクトリが存在しない場合は自動的に作成する。
    pub fn new(logs_dir: PathBuf, config: LogRotationConfig) -> AppResult<Self> {
        fs::create_dir_all(&logs_dir).map_err(|err| AppError::from_io("create_logs_dir", &err))?;
        let normalized_config = LogRotationConfig {
            max_file_bytes: config.max_file_bytes.max(128),
            max_files: config.max_files.max(1),
        };
        Ok(Self {
            logs_dir,
            config: normalized_config,
            inner: Mutex::new(LoggerInner {
                current_date: None,
                active_file: None,
                current_size: 0,
            }),
        })
    }

    /// ログ出力先ディレクトリパスを返却する。
    pub fn logs_dir(&self) -> &Path {
        &self.logs_dir
    }

    /// 現在時刻（UTC）で構造化 JSONL ログを 1 行記録する。
    pub fn log(&self, entry: LogEntry<'_>) -> AppResult<()> {
        self.log_at(Timestamp::now(), entry)
    }

    /// 任意の UTC タイムスタンプを指定して構造化 JSONL ログを 1 行記録する。
    ///
    /// 日次切替・サイズ超過ローテーション・世代削除の決定論的テストにも利用する。
    pub fn log_at(&self, ts: Timestamp, entry: LogEntry<'_>) -> AppResult<()> {
        let (ts_iso, date_key) = format_utc_timestamp_and_date(ts);
        let sanitized_message = entry.message.map(sanitize_log_text);
        let sanitized_fields = sanitize_fields(entry.fields);

        let record = LogRecord {
            ts: ts_iso,
            level: entry.level,
            target: entry.target,
            event: entry.event,
            error_code: entry.error_code,
            message: sanitized_message,
            fields: sanitized_fields,
        };

        let mut line = serde_json::to_string(&record).map_err(|_| {
            AppError::internal("error.logging.serialize_failed")
                .with_detail("failed to serialize JSONL log record")
        })?;
        line.push('\n');
        let line_bytes = line.as_bytes();
        let line_len = line_bytes.len() as u64;

        let mut guard = self.inner.lock().map_err(|_| {
            AppError::internal("error.logging.lock_poisoned")
                .with_detail("jsonl logger mutex poisoned")
        })?;

        let mut should_prune = false;

        // 日付が変わった場合は旧ファイルハンドルを閉じて当日ファイルへ切り替える
        if guard.current_date.as_deref() != Some(date_key.as_str()) {
            guard.active_file = None;
            guard.current_date = Some(date_key.clone());
            let active_path = active_log_path(&self.logs_dir, &date_key);
            guard.current_size = file_len_or_zero(&active_path);
            should_prune = true;
        }

        // 現行ファイルに追記するとサイズ上限を超える場合は、閉じてから連番アーカイブへリネームする
        if guard.current_size > 0
            && guard.current_size.saturating_add(line_len) > self.config.max_file_bytes
        {
            // Windows のファイルロック競合を防ぐため、rename 前に必ず File ハンドルを破棄する
            guard.active_file = None;
            rotate_active_file(&self.logs_dir, &date_key)?;
            guard.current_size = 0;
            should_prune = true;
        }

        if guard.active_file.is_none() {
            let active_path = active_log_path(&self.logs_dir, &date_key);
            let file = OpenOptions::new()
                .create(true)
                .append(true)
                .open(&active_path)
                .map_err(|err| AppError::from_io("open_log_file", &err))?;
            let current_size = file.metadata().map(|m| m.len()).unwrap_or(0);
            guard.active_file = Some(file);
            guard.current_size = current_size;
            should_prune = true;
        }

        if let Some(file) = guard.active_file.as_mut() {
            file.write_all(line_bytes)
                .map_err(|err| AppError::from_io("write_log_line", &err))?;
            file.flush()
                .map_err(|err| AppError::from_io("flush_log_line", &err))?;
            guard.current_size = guard.current_size.saturating_add(line_len);
        }

        if should_prune {
            prune_old_log_files(&self.logs_dir, &date_key, self.config.max_files)?;
        }

        Ok(())
    }

    /// 運用ログを非パニック・ベストエフォートで記録する。
    ///
    /// ログ書込失敗で業務処理やアプリ起動をクラッシュさせないためのヘルパー。
    pub fn emit<const N: usize>(
        &self,
        level: LogLevel,
        target: &str,
        event: &str,
        message: Option<&str>,
        fields: [(&str, serde_json::Value); N],
    ) {
        let map: BTreeMap<String, serde_json::Value> = fields
            .into_iter()
            .map(|(k, v)| (k.to_string(), v))
            .collect();
        let _ = self.log(LogEntry {
            level,
            target,
            event,
            error_code: None,
            message,
            fields: map,
        });
    }

    /// [`AppError`] のエラーコード・メッセージキー・内部 `detail` を構造化ログへ記録する。
    ///
    /// `detail` は [`sanitize_log_text`] を必ず経由して出力する。
    pub fn log_app_error(&self, target: &str, err: &AppError) {
        let level = match err.code() {
            ErrorCode::ValidationFailed
            | ErrorCode::NotFound
            | ErrorCode::Conflict
            | ErrorCode::AuthLocked
            | ErrorCode::AuthInvalidPassphrase
            | ErrorCode::AuthRateLimited
            | ErrorCode::AuthReauthRequired => LogLevel::Warn,
            _ => LogLevel::Error,
        };
        let mut fields = BTreeMap::new();
        fields.insert(
            "message_key".to_string(),
            serde_json::Value::String(err.message_key().to_string()),
        );
        if let Some(params) = err.params() {
            for (k, v) in params {
                fields.insert(format!("param_{k}"), serde_json::Value::String(v.clone()));
            }
        }
        let _ = self.log(LogEntry {
            level,
            target,
            event: "command_error",
            error_code: Some(err.code()),
            message: err.detail(),
            fields,
        });
    }
}

/// `jiff::Timestamp` から UTC ISO 8601 ミリ秒文字列と `YYYY-MM-DD` 日付キーを生成する。
fn format_utc_timestamp_and_date(ts: Timestamp) -> (String, String) {
    let dt = TimeZone::UTC.to_datetime(ts);
    let date_key = format!("{:04}-{:02}-{:02}", dt.year(), dt.month(), dt.day());
    let ts_iso = format!(
        "{date_key}T{:02}:{:02}:{:02}.{:03}Z",
        dt.hour(),
        dt.minute(),
        dt.second(),
        dt.millisecond()
    );
    (ts_iso, date_key)
}

/// 当日現行ログファイルのパスを組み立てる（`02` 2.3規約：`locuslog-YYYY-MM-DD.jsonl`）。
fn active_log_path(logs_dir: &Path, date_key: &str) -> PathBuf {
    logs_dir.join(format!("{LOG_FILE_PREFIX}{date_key}{LOG_FILE_SUFFIX}"))
}

/// ファイルが存在すればそのバイト長、存在しなければ 0 を返す。
fn file_len_or_zero(path: &Path) -> u64 {
    fs::metadata(path).map(|m| m.len()).unwrap_or(0)
}

/// 現行の当日ログファイルを次の空き連番アーカイブ（`.001.jsonl` 等）へリネームする。
fn rotate_active_file(logs_dir: &Path, date_key: &str) -> AppResult<()> {
    let active_path = active_log_path(logs_dir, date_key);
    if !active_path.exists() {
        return Ok(());
    }
    let mut seq: u32 = 1;
    let archived_path = loop {
        let candidate = logs_dir.join(format!(
            "{LOG_FILE_PREFIX}{date_key}.{seq:03}{LOG_FILE_SUFFIX}"
        ));
        if !candidate.exists() {
            break candidate;
        }
        seq = seq.saturating_add(1);
    };
    fs::rename(&active_path, &archived_path)
        .map_err(|err| AppError::from_io("rotate_log_file", &err))
}

/// `locuslog-YYYY-MM-DD(.NNN)?.jsonl` 形式のファイル名を `(日付, 連番または u32::MAX)` へ解析する。
///
/// 同日内では `.001` < `.002` < 現行（連番なし = `u32::MAX`）の順に並ぶため、
/// 昇順ソートの先頭が常に最古ファイルとなる。
fn parse_log_file_sort_key(file_name: &str) -> Option<(String, u32)> {
    let body = file_name
        .strip_prefix(LOG_FILE_PREFIX)?
        .strip_suffix(LOG_FILE_SUFFIX)?;
    if body.len() == 10 && is_iso_date(body) {
        return Some((body.to_string(), u32::MAX));
    }
    let (date_part, seq_part) = body.split_once('.')?;
    if date_part.len() == 10 && is_iso_date(date_part) && !seq_part.is_empty() {
        let seq = seq_part.parse::<u32>().ok()?;
        return Some((date_part.to_string(), seq));
    }
    None
}

/// `YYYY-MM-DD` 形式の ASCII 日付文字列か簡易判定する。
fn is_iso_date(s: &str) -> bool {
    let bytes = s.as_bytes();
    bytes.len() == 10
        && bytes[0..4].iter().all(u8::is_ascii_digit)
        && bytes[4] == b'-'
        && bytes[5..7].iter().all(u8::is_ascii_digit)
        && bytes[7] == b'-'
        && bytes[8..10].iter().all(u8::is_ascii_digit)
}

/// 保持世代数 `max_files` を超過した古いログファイルを削除する。
fn prune_old_log_files(logs_dir: &Path, active_date_key: &str, max_files: usize) -> AppResult<()> {
    let active_name = format!("{LOG_FILE_PREFIX}{active_date_key}{LOG_FILE_SUFFIX}");
    let entries = fs::read_dir(logs_dir).map_err(|err| AppError::from_io("read_logs_dir", &err))?;

    let mut managed_files: Vec<((String, u32), PathBuf)> = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file() {
            continue;
        }
        let Some(name) = path.file_name().and_then(|n| n.to_str()) else {
            continue;
        };
        if let Some(sort_key) = parse_log_file_sort_key(name) {
            managed_files.push((sort_key, path));
        }
    }

    if managed_files.len() <= max_files {
        return Ok(());
    }

    managed_files.sort_by(|a, b| a.0.cmp(&b.0));
    let remove_count = managed_files.len().saturating_sub(max_files);
    for (_, path) in managed_files.into_iter().take(remove_count) {
        if path.file_name().and_then(|n| n.to_str()) == Some(active_name.as_str()) {
            continue;
        }
        let _ = fs::remove_file(path);
    }

    Ok(())
}

/// フィールドマップ全体へ機微情報サニタイズを適用する。
pub fn sanitize_fields(
    fields: BTreeMap<String, serde_json::Value>,
) -> BTreeMap<String, serde_json::Value> {
    fields
        .into_iter()
        .map(|(key, value)| {
            if is_sensitive_key(&key) {
                (key, serde_json::Value::String("[REDACTED]".to_string()))
            } else {
                (key, sanitize_json_value(value))
            }
        })
        .collect()
}

/// JSON 値を再帰的にサニタイズする。
fn sanitize_json_value(value: serde_json::Value) -> serde_json::Value {
    match value {
        serde_json::Value::String(s) => serde_json::Value::String(sanitize_log_text(&s)),
        serde_json::Value::Array(arr) => {
            serde_json::Value::Array(arr.into_iter().map(sanitize_json_value).collect())
        }
        serde_json::Value::Object(map) => {
            let mut out = serde_json::Map::new();
            for (k, v) in map {
                if is_sensitive_key(&k) {
                    out.insert(k, serde_json::Value::String("[REDACTED]".to_string()));
                } else {
                    out.insert(k, sanitize_json_value(v));
                }
            }
            serde_json::Value::Object(out)
        }
        other => other,
    }
}

/// キー名が機微情報対象に該当するか判定する。
fn is_sensitive_key(key: &str) -> bool {
    let lower = key.to_ascii_lowercase();
    SENSITIVE_KEY_FRAGMENTS
        .iter()
        .any(|frag| lower == *frag || lower.contains(frag))
}

/// ログ文字列から機微情報パターンを検知・マスクし、改行正規化と長さ上限を適用する。
///
/// `06` 4.4規約に基づき、`PRAGMA key`・SQLCipher 生鍵リテラル・生 SQL 文・
/// リカバリーキー形状・パスフレーズ代入表記を強制抑止する。
pub fn sanitize_log_text(input: &str) -> String {
    let normalized: String = input
        .chars()
        .map(|c| match c {
            '\r' | '\n' | '\t' => ' ',
            other => other,
        })
        .collect();
    let lower = normalized.to_ascii_lowercase();

    if lower.contains("pragma key")
        || lower.contains("pragma rekey")
        || lower.contains("pragma cipher")
    {
        return "[REDACTED:PRAGMA]".to_string();
    }

    if contains_sqlcipher_raw_key_literal(&lower) {
        return "[REDACTED:RAW_KEY]".to_string();
    }

    if looks_like_raw_sql(&lower) {
        return "[REDACTED:SQL]".to_string();
    }

    if contains_recovery_key_pattern(&normalized) {
        return "[REDACTED:RECOVERY_KEY]".to_string();
    }

    if contains_secret_assignment(&lower) {
        return "[REDACTED:SECRET]".to_string();
    }

    if normalized.chars().count() > MAX_SANITIZED_CHARS {
        let truncated: String = normalized.chars().take(MAX_SANITIZED_CHARS).collect();
        return format!("{truncated}...[TRUNCATED]");
    }

    normalized
}

/// SQLCipher 生鍵リテラル（`x'<16文字以上のhex>'`）を含むか判定する。
fn contains_sqlcipher_raw_key_literal(lower: &str) -> bool {
    let bytes = lower.as_bytes();
    let mut i = 0;
    while i + 2 < bytes.len() {
        if bytes[i] == b'x' && bytes[i + 1] == b'\'' {
            let start = i + 2;
            let mut j = start;
            while j < bytes.len() && bytes[j].is_ascii_hexdigit() {
                j += 1;
            }
            if j.saturating_sub(start) >= 16 && j < bytes.len() && bytes[j] == b'\'' {
                return true;
            }
        }
        i += 1;
    }
    false
}

/// パラメータを含む生 SQL 文に該当するキーワード組合せを含むか判定する。
fn looks_like_raw_sql(lower: &str) -> bool {
    (lower.contains("select ") && lower.contains(" from "))
        || lower.contains("insert into ")
        || (lower.contains("update ") && lower.contains(" set "))
        || lower.contains("delete from ")
        || lower.contains("attach database")
        || lower.contains("create table ")
        || lower.contains("drop table ")
        || lower.contains("alter table ")
}

/// Crockford Base32 リカバリーキー形状（ハイフン区切りの 4〜5 文字大文字英数字が 5 グループ以上連続）を検知する。
fn contains_recovery_key_pattern(text: &str) -> bool {
    for token in text.split_whitespace() {
        let trimmed = token.trim_matches(|c: char| !c.is_ascii_alphanumeric());
        let parts: Vec<&str> = trimmed.split('-').collect();
        if parts.len() >= 5
            && parts.iter().all(|part| {
                (4..=5).contains(&part.len())
                    && part
                        .chars()
                        .all(|c| c.is_ascii_uppercase() || c.is_ascii_digit())
            })
        {
            return true;
        }
    }
    false
}

/// `passphrase=...` 等の機微情報代入表現を含むか判定する。
fn contains_secret_assignment(lower: &str) -> bool {
    [
        "passphrase=",
        "password=",
        "recovery_key=",
        "secret=",
        "master_dek=",
    ]
    .iter()
    .any(|needle| lower.contains(needle))
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::TempDir;

    #[test]
    fn sanitize_redacts_all_forbidden_patterns() {
        assert_eq!(
            sanitize_log_text("PRAGMA key = 'my-secret-passphrase';"),
            "[REDACTED:PRAGMA]"
        );
        assert_eq!(
            sanitize_log_text("failed with x'0123456789abcdef0123456789abcdef'"),
            "[REDACTED:RAW_KEY]"
        );
        assert_eq!(
            sanitize_log_text("SELECT review_memo FROM events WHERE id = '1'"),
            "[REDACTED:SQL]"
        );
        assert_eq!(
            sanitize_log_text("key is ABCD-EFGH-JKMN-PQRS-TVWX-2345"),
            "[REDACTED:RECOVERY_KEY]"
        );
        assert_eq!(
            sanitize_log_text("auth failed passphrase=supersecret"),
            "[REDACTED:SECRET]"
        );

        let mut fields = BTreeMap::new();
        fields.insert("event_id".to_string(), serde_json::json!("01960a1b"));
        fields.insert(
            "review_memo".to_string(),
            serde_json::json!("最高だった感想本文"),
        );
        fields.insert("passphrase".to_string(), serde_json::json!("hunter2"));
        let sanitized = sanitize_fields(fields);
        assert_eq!(
            sanitized.get("event_id"),
            Some(&serde_json::json!("01960a1b"))
        );
        assert_eq!(
            sanitized.get("review_memo"),
            Some(&serde_json::json!("[REDACTED]"))
        );
        assert_eq!(
            sanitized.get("passphrase"),
            Some(&serde_json::json!("[REDACTED]"))
        );
    }

    #[test]
    fn logger_rotates_by_size_date_and_prunes_old_generations() {
        let temp = TempDir::new().unwrap();
        let logger = JsonlLogger::new(
            temp.path().to_path_buf(),
            LogRotationConfig {
                max_file_bytes: 220,
                max_files: 3,
            },
        )
        .unwrap();

        let ts_day1: Timestamp = "2026-04-01T10:00:00.123Z".parse().unwrap();
        let ts_day2: Timestamp = "2026-04-02T09:15:30.456Z".parse().unwrap();

        for i in 0..4 {
            let mut fields = BTreeMap::new();
            fields.insert("seq".to_string(), serde_json::json!(i));
            logger
                .log_at(
                    ts_day1,
                    LogEntry {
                        level: LogLevel::Info,
                        target: "test::rotation",
                        event: "step_completed",
                        error_code: None,
                        message: Some("payload_padding_for_rotation_test_0123456789"),
                        fields,
                    },
                )
                .unwrap();
        }

        // 日付跨ぎの書き込み
        logger
            .log_at(
                ts_day2,
                LogEntry {
                    level: LogLevel::Warn,
                    target: "test::rotation",
                    event: "day_rollover",
                    error_code: Some(ErrorCode::DbLocked),
                    message: Some("next day entry"),
                    fields: BTreeMap::new(),
                },
            )
            .unwrap();

        let files: Vec<String> = fs::read_dir(temp.path())
            .unwrap()
            .filter_map(|e| e.ok())
            .filter_map(|e| e.file_name().into_string().ok())
            .collect();

        assert!(files.len() <= 3, "世代上限 3 を超過しています: {files:?}");
        assert!(
            files.contains(&"locuslog-2026-04-02.jsonl".to_string()),
            "最新日次ファイルが存在しません: {files:?}"
        );

        let content = fs::read_to_string(temp.path().join("locuslog-2026-04-02.jsonl")).unwrap();
        let parsed: serde_json::Value = serde_json::from_str(content.trim()).unwrap();
        assert_eq!(parsed["ts"], "2026-04-02T09:15:30.456Z");
        assert_eq!(parsed["level"], "warn");
        assert_eq!(parsed["error_code"], "db_locked");
    }
}
