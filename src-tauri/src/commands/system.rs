//! システム基盤の稼働状態確認コマンド（最小薄層）。
//!
//! Phase 1 共通実装基盤の `AppState` → `AppErrorDto` → `tauri-specta` 境界疎通を
//! 担う読取専用コマンドを提供する。`06` 4.1規約に従い、ローカル実ファイルパスは
//! 一切 DTO へ含めない。

use serde::{Deserialize, Serialize};
use specta::Type;

use crate::error::AppErrorDto;
use crate::state::{AppState, BuildEnv, VaultLockState};

/// アプリケーション基盤の論理稼働状態 DTO。
///
/// `06` 4.1規約・5.3規約に基づき、全フィールドを `snake_case` で統一し、
/// OS 依存のローカル実ファイルパスは一切含めない。
#[derive(Debug, Clone, Serialize, Deserialize, Type, PartialEq, Eq)]
pub struct RuntimeStatusDto {
    /// 実行ビルド環境（`dev` または `release`）。
    pub build_env: BuildEnv,
    /// LocusLog アプリケーションバージョン（`Cargo.toml` の `version`）。
    pub app_version: String,
    /// 現在の Vault 解錠・ロック状態。
    pub lock_state: VaultLockState,
    /// 現在の解析キャッシュ世代番号（書込ごとに単調増加）。
    pub analytics_revision: u64,
    /// ロック時インメモリ下書き退避が存在するか。
    pub has_stashed_draft: bool,
}

/// [`AppState`] から [`RuntimeStatusDto`] を組み立てる純粋ヘルパー（統合テストからも直接利用可能）。
pub fn build_runtime_status(state: &AppState) -> Result<RuntimeStatusDto, AppErrorDto> {
    let lock_state = state
        .lock_state()
        .map_err(|err| state.report_command_error("commands::system", err))?;
    let has_stashed_draft = state
        .has_draft()
        .map_err(|err| state.report_command_error("commands::system", err))?;

    Ok(RuntimeStatusDto {
        build_env: state.paths().env(),
        app_version: env!("CARGO_PKG_VERSION").to_string(),
        lock_state,
        analytics_revision: state.analytics_revision(),
        has_stashed_draft,
    })
}

/// アプリケーション基盤の論理稼働状態を取得する Tauri Command。
#[tauri::command]
pub fn get_runtime_status(
    state: tauri::State<'_, AppState>,
) -> Result<RuntimeStatusDto, AppErrorDto> {
    build_runtime_status(&state)
}
