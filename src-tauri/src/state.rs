//! アプリケーション共通状態および `dev` / `release` パス完全分離モジュール。
//!
//! `00` 3.1規約・`02` 2.3規約・`03` 仕様に基づき、以下を一元管理する：
//! - `dev` / `release` のディレクトリ・ファイル・OS 鍵ストアサービス名完全分離（[`AppPaths`]）
//! - `logs/` 構造化 JSONL ロガー（[`JsonlLogger`]）
//! - 単一ライター直列化枠（[`DbWriteSlot`]）
//! - 解錠状態枠（[`VaultLockState`]）
//! - 解析キャッシュ `revision` 枠（`AtomicU64` ＋ [`AnalyticsCacheSlot`]）
//! - ロック時インメモリ下書き退避枠（[`StashedDraft`]・手動 `Debug` マスク）

use std::fmt;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::analytics::AnalyticsCacheSlot;
use crate::db::DbWriteSlot;
use crate::error::{AppError, AppErrorDto, AppResult};
use crate::logging::{JsonlLogger, LogRotationConfig};

/// 既定のメイン SQLite DB ファイル名。
pub const DEFAULT_DB_FILE_NAME: &str = "locuslog.sqlite3";

/// 開発ビルドと本番ビルドを物理分離するための実行環境種別。
///
/// `02` 2.3規約および `06` 4.1規約に基づき、データ・設定・メディア・ログ・
/// OS 鍵ストアサービス名を常に `dev` と `release` で分離する。
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum BuildEnv {
    /// 開発ビルド専用環境（`<AppDataRoot>/dev/`）。
    Dev,
    /// 本番ビルド専用環境（`<AppDataRoot>/release/`）。
    Release,
}

impl BuildEnv {
    /// 現在のビルドプロファイル（`cfg!(debug_assertions)`）に応じた環境種別を返却する。
    pub const fn current() -> Self {
        if cfg!(debug_assertions) {
            Self::Dev
        } else {
            Self::Release
        }
    }

    /// サブディレクトリ名および識別子に用いる `snake_case` 文字列を返却する。
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Dev => "dev",
            Self::Release => "release",
        }
    }

    /// OS 鍵ストア（Windows Credential Manager / `keyring`）用の分離済みサービス名を返却する。
    pub const fn keyring_service_name(self) -> &'static str {
        match self {
            Self::Dev => "com.sinobu1013.locus-log.dev",
            Self::Release => "com.sinobu1013.locus-log.release",
        }
    }
}

/// `<AppDataRoot>/{dev,release}/` 配下のすべての規定パスを管理するパス解決器。
///
/// テスト時は [`AppPaths::new`] へ一時ベースディレクトリを注入することで、
/// 実環境を一切汚染せずに `dev` / `release` 双方の挙動を検証できる。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AppPaths {
    /// Tauri アプリデータルート（`<AppDataRoot>`）。
    app_data_root: PathBuf,
    /// 対象実行環境（`dev` または `release`）。
    env: BuildEnv,
}

impl AppPaths {
    /// 任意のベースディレクトリと実行環境から [`AppPaths`] を構築する。
    pub fn new(app_data_root: PathBuf, env: BuildEnv) -> Self {
        Self { app_data_root, env }
    }

    /// アプリデータルート（`<AppDataRoot>`）を返却する。
    pub fn app_data_root(&self) -> &Path {
        &self.app_data_root
    }

    /// 対象の実行環境種別を返却する。
    pub fn env(&self) -> BuildEnv {
        self.env
    }

    /// OS 鍵ストア用の分離済みサービス名を返却する。
    pub fn keyring_service_name(&self) -> &'static str {
        self.env.keyring_service_name()
    }

    /// 環境別ルートディレクトリ（`<AppDataRoot>/{dev,release}`）を返却する。
    pub fn env_root(&self) -> PathBuf {
        self.app_data_root.join(self.env.as_str())
    }

    /// SQLite DB ディレクトリ（`<env_root>/db`）を返却する。
    pub fn db_dir(&self) -> PathBuf {
        self.env_root().join("db")
    }

    /// 既定のメイン SQLite DB ファイルパス（`<env_root>/db/locuslog.sqlite3`）を返却する。
    pub fn default_db_file(&self) -> PathBuf {
        self.db_dir().join(DEFAULT_DB_FILE_NAME)
    }

    /// `vault.json` の `active_db_file`（例：`locuslog_<generation_id>.sqlite3`）等の
    /// 単一 DB ファイル名を安全に解決し、`<env_root>/db/<file_name>` を返却する。
    ///
    /// パストラバーサル防止のため、空文字・前後空白・`/`・`\`・`..`・`:`・制御文字、
    /// および単一 `Component::Normal` 以外の入力を厳格拒否する（`03` v0.2.1規約）。
    pub fn db_file(&self, file_name: &str) -> AppResult<PathBuf> {
        if file_name.is_empty()
            || file_name.trim() != file_name
            || file_name == "."
            || file_name == ".."
            || file_name.contains('/')
            || file_name.contains('\\')
            || file_name.contains("..")
            || file_name.contains(':')
            || file_name.chars().any(char::is_control)
        {
            return Err(AppError::validation("error.paths.invalid_db_file_name")
                .with_detail("db file name contains forbidden path characters or structure"));
        }

        let mut components = Path::new(file_name).components();
        match (components.next(), components.next()) {
            (Some(Component::Normal(_)), None) => Ok(self.db_dir().join(file_name)),
            _ => Err(AppError::validation("error.paths.invalid_db_file_name")
                .with_detail("db file name must be a single normal path component")),
        }
    }

    /// マイグレーション前 `VACUUM INTO` スナップショット保存先（`<env_root>/snapshots`）を返却する。
    pub fn snapshots_dir(&self) -> PathBuf {
        self.env_root().join("snapshots")
    }

    /// L2 日次自動 DB バックアップ保存先（`<env_root>/backups/db`）を返却する。
    pub fn backups_db_dir(&self) -> PathBuf {
        self.env_root().join("backups").join("db")
    }

    /// メディアルート（`<env_root>/media`）を返却する。
    pub fn media_dir(&self) -> PathBuf {
        self.env_root().join("media")
    }

    /// メディア原本保管先（`<env_root>/media/originals`）を返却する。
    pub fn media_originals_dir(&self) -> PathBuf {
        self.media_dir().join("originals")
    }

    /// サムネイル分離保管先（`<env_root>/media/thumbs`）を返却する。
    pub fn media_thumbs_dir(&self) -> PathBuf {
        self.media_dir().join("thumbs")
    }

    /// 構造化 JSONL ログ出力先（`<env_root>/logs`）を返却する。
    pub fn logs_dir(&self) -> PathBuf {
        self.env_root().join("logs")
    }

    /// 鍵メタデータファイルパス（`<env_root>/vault.json`）を返却する。
    pub fn vault_file(&self) -> PathBuf {
        self.env_root().join("vault.json")
    }

    /// ダッシュボードレイアウト設定ファイルパス（`<env_root>/dashboard_layout.json`）を返却する。
    pub fn dashboard_layout_file(&self) -> PathBuf {
        self.env_root().join("dashboard_layout.json")
    }

    /// 規定のサブディレクトリ群をすべて冪等に作成する。
    pub fn ensure_directories(&self) -> AppResult<()> {
        let required_dirs = [
            self.db_dir(),
            self.snapshots_dir(),
            self.backups_db_dir(),
            self.media_originals_dir(),
            self.media_thumbs_dir(),
            self.logs_dir(),
        ];
        for dir in required_dirs {
            fs::create_dir_all(&dir)
                .map_err(|err| AppError::from_io("ensure_app_directories", &err))?;
        }
        Ok(())
    }
}

/// Vault の解錠・ロック状態を表す状態列挙型。
///
/// `TODO(v0.2.0):` `Unlocked` 状態に対応する鍵セッションハンドル（`ZeroizeOnDrop` ＋
/// 手動 `Debug` マスク付き `DbSubKey`）を別スロットで紐づける。
#[derive(Debug, Clone, Copy, Serialize, Deserialize, Type, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum VaultLockState {
    /// 暗号化 OFF（平文 DB・`v0.1.0` 既定）により即利用可能。
    PlaintextReady,
    /// 暗号化 ON かつ未解錠またはロック中。
    Locked,
    /// 暗号化 ON かつ解錠済み。
    Unlocked,
}

/// ロック発動時に Rust インメモリのみへ一時退避する編集中フォーム下書き。
///
/// `06` 4.1規約・4.4規約に基づき、WebView ストレージやディスクへは一切保存せず、
/// `Debug` 出力でも本文 `payload_json` を `"[REDACTED]"` へマスクする。
/// `TODO(v0.2.0):` `zeroize` 導入時に `Drop` で `payload_json` をメモリゼロ化する。
#[derive(Clone, PartialEq, Eq)]
pub struct StashedDraft {
    /// 下書き対象フォーム種別（例：`"event_editor"`, `"quick_inbox"`）。
    pub draft_kind: String,
    /// 編集対象レコード ID（新規作成時は `None`）。
    pub target_id: Option<String>,
    /// 編集中フォームのシリアライズ済み JSON 本文（機微・プライベート内容を含み得る）。
    pub payload_json: String,
    /// 退避時刻（UTC ISO 8601 `Z` 文字列）。
    pub stashed_at_utc: String,
}

impl fmt::Debug for StashedDraft {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("StashedDraft")
            .field("draft_kind", &self.draft_kind)
            .field("target_id", &self.target_id)
            .field("payload_json", &"[REDACTED]")
            .field("stashed_at_utc", &self.stashed_at_utc)
            .finish()
    }
}

/// Tauri `app.manage(...)` へ登録するアプリケーション全体の共有状態。
pub struct AppState {
    /// `dev` / `release` 分離済みのアプリパス群。
    paths: AppPaths,
    /// `logs/` 構造化 JSONL ロガー。
    logger: Arc<JsonlLogger>,
    /// 単一ライター直列化枠（`02` 2.4規約）。
    writer: Mutex<Option<DbWriteSlot>>,
    /// 解錠・ロック状態枠（`v0.2.0` で鍵セッションへ拡張）。
    lock_state: Mutex<VaultLockState>,
    /// 書込トランザクション確定ごとに単調増加する解析キャッシュ世代番号（`04` 2.4規約）。
    analytics_revision: AtomicU64,
    /// 解析キャッシュ枠（`v0.3.0` で実キャッシュ格納へ拡張）。
    analytics_cache: Mutex<AnalyticsCacheSlot>,
    /// ロック時インメモリ下書き退避枠（ディスク・WebView ストレージ非保存）。
    draft_stash: Mutex<Option<StashedDraft>>,
}

impl AppState {
    /// 既定のログローテーション設定で [`AppState`] を初期化する。
    pub fn initialize(paths: AppPaths) -> AppResult<Self> {
        Self::initialize_with_log_config(paths, LogRotationConfig::default())
    }

    /// 任意のログローテーション設定を指定して [`AppState`] を初期化する（主にテスト用）。
    pub fn initialize_with_log_config(
        paths: AppPaths,
        log_config: LogRotationConfig,
    ) -> AppResult<Self> {
        paths.ensure_directories()?;
        let logger = Arc::new(JsonlLogger::new(paths.logs_dir(), log_config)?);
        Ok(Self {
            paths,
            logger,
            writer: Mutex::new(Some(DbWriteSlot::new())),
            lock_state: Mutex::new(VaultLockState::PlaintextReady),
            analytics_revision: AtomicU64::new(0),
            analytics_cache: Mutex::new(AnalyticsCacheSlot::new()),
            draft_stash: Mutex::new(None),
        })
    }

    /// アプリパス解決器への参照を返却する。
    pub fn paths(&self) -> &AppPaths {
        &self.paths
    }

    /// 構造化 JSONL ロガーへの参照を返却する。
    pub fn logger(&self) -> &Arc<JsonlLogger> {
        &self.logger
    }

    /// 単一ライター排他ロックを獲得し、書き込み処理クロージャを直列実行する。
    pub fn with_writer<T, F>(&self, f: F) -> AppResult<T>
    where
        F: FnOnce(&mut DbWriteSlot) -> AppResult<T>,
    {
        let mut guard = self.writer.lock().map_err(|_| {
            AppError::internal("error.state.writer_lock_poisoned")
                .with_detail("single writer mutex poisoned")
        })?;
        let slot = guard.as_mut().ok_or_else(|| {
            AppError::new(
                crate::error::ErrorCode::AuthLocked,
                "error.state.writer_unavailable",
            )
            .with_detail("writer slot is not initialized")
        })?;
        f(slot)
    }

    /// 現在の Vault 解錠・ロック状態を返却する。
    pub fn lock_state(&self) -> AppResult<VaultLockState> {
        let guard = self.lock_state.lock().map_err(|_| {
            AppError::internal("error.state.lock_state_poisoned")
                .with_detail("lock_state mutex poisoned")
        })?;
        Ok(*guard)
    }

    /// Vault 解錠・ロック状態を更新する。
    pub fn set_lock_state(&self, next: VaultLockState) -> AppResult<()> {
        let mut guard = self.lock_state.lock().map_err(|_| {
            AppError::internal("error.state.lock_state_poisoned")
                .with_detail("lock_state mutex poisoned")
        })?;
        *guard = next;
        Ok(())
    }

    /// 現在の解析キャッシュ世代番号（`revision`）を返却する。
    pub fn analytics_revision(&self) -> u64 {
        self.analytics_revision.load(Ordering::Acquire)
    }

    /// 解析キャッシュ世代番号を 1 進め、キャッシュスロットを無効化して新世代番号を返却する。
    ///
    /// `04` 2.4規約: 書込トランザクション確定ごとに呼び出し、旧世代キャッシュを確実に破棄する。
    pub fn bump_analytics_revision(&self) -> AppResult<u64> {
        let next = self.analytics_revision.fetch_add(1, Ordering::AcqRel) + 1;
        let mut cache = self.analytics_cache.lock().map_err(|_| {
            AppError::internal("error.state.analytics_cache_poisoned")
                .with_detail("analytics_cache mutex poisoned")
        })?;
        cache.invalidate_if_stale(next);
        Ok(next)
    }

    /// 解析キャッシュスロットが保持している基準世代番号を返却する（主に検証・監視用）。
    pub fn analytics_cache_revision(&self) -> AppResult<u64> {
        let cache = self.analytics_cache.lock().map_err(|_| {
            AppError::internal("error.state.analytics_cache_poisoned")
                .with_detail("analytics_cache mutex poisoned")
        })?;
        Ok(cache.cached_revision())
    }

    /// 編集中フォーム下書きを Rust インメモリへ退避する。
    pub fn stash_draft(&self, draft: StashedDraft) -> AppResult<()> {
        let mut guard = self.draft_stash.lock().map_err(|_| {
            AppError::internal("error.state.draft_stash_poisoned")
                .with_detail("draft_stash mutex poisoned")
        })?;
        *guard = Some(draft);
        Ok(())
    }

    /// 退避中の下書きを取り出してスロットを空にする（再解錠後復帰用）。
    pub fn take_draft(&self) -> AppResult<Option<StashedDraft>> {
        let mut guard = self.draft_stash.lock().map_err(|_| {
            AppError::internal("error.state.draft_stash_poisoned")
                .with_detail("draft_stash mutex poisoned")
        })?;
        Ok(guard.take())
    }

    /// 退避中の下書きが存在するか返却する（ロック中終了確認ダイアログ判定用）。
    pub fn has_draft(&self) -> AppResult<bool> {
        let guard = self.draft_stash.lock().map_err(|_| {
            AppError::internal("error.state.draft_stash_poisoned")
                .with_detail("draft_stash mutex poisoned")
        })?;
        Ok(guard.is_some())
    }

    /// 退避中の下書きを破棄する。
    pub fn clear_draft(&self) -> AppResult<()> {
        let mut guard = self.draft_stash.lock().map_err(|_| {
            AppError::internal("error.state.draft_stash_poisoned")
                .with_detail("draft_stash mutex poisoned")
        })?;
        *guard = None;
        Ok(())
    }

    /// Tauri Command 境界の統一エラーハンドラ。
    ///
    /// `AppError` の内部 `detail` を `logs/` 構造化 JSONL へ記録したうえで、
    /// `detail` を除外した [`AppErrorDto`] をフロントエンド返却用に生成する（`00` 3.3規約）。
    pub fn report_command_error(&self, target: &str, err: AppError) -> AppErrorDto {
        self.logger.log_app_error(target, &err);
        err.into()
    }
}
