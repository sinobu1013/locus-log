//! 統合テスト共通ハーネス（3 本柱テスト基盤受け皿）。
//!
//! `00` 3.4規約の自動テスト 3 本柱を今後追加しやすいよう、一時 `<AppDataRoot>` の
//! 自動生成・RAII 破棄、JSONL ログ読取・パース、フィクスチャパス解決を共通提供する。
//!
//! ## 今後の 3 本柱テストファイル配置規約
//! - 柱① 統計ゴールデンテスト（`v0.3.0`〜）：`src-tauri/tests/analytics_golden.rs`
//! - 柱② マイグレーション＆リストア異常系テスト（`v0.1.0`〜）：`src-tauri/tests/migration_and_restore.rs`
//! - 柱③ 曖昧日時・TZ・DST 境界テスト（`v0.1.0`〜）：`src-tauri/tests/datetime_tz_dst.rs`

use std::fs;
use std::path::{Path, PathBuf};

use locus_log_lib::logging::LogRotationConfig;
use locus_log_lib::state::{AppPaths, AppState, BuildEnv};
use tempfile::TempDir;

/// 一時 `<AppDataRoot>` と初期化済み [`AppState`] を束ねる RAII テストワークスペース。
///
/// ドロップ時に [`TempDir`] が自動破棄されるため、テスト間の干渉や実環境汚染を防止する。
// 複数統合テストバイナリから共用されるため、個別テストで未使用のヘルパーに対する dead_code 警告を抑止する
#[allow(dead_code)]
pub struct TestWorkspace {
    /// RAII で自動削除される一時ルートディレクトリ。
    _temp_dir: TempDir,
    /// テスト用アプリパス設定。
    pub paths: AppPaths,
    /// 初期化済みアプリ状態。
    pub state: AppState,
}

#[allow(dead_code)]
impl TestWorkspace {
    /// `dev` 環境構成の一時テストワークスペースを作成する。
    pub fn new_dev() -> Self {
        Self::with_env_and_log_config(BuildEnv::Dev, LogRotationConfig::default())
    }

    /// `release` 環境構成の一時テストワークスペースを作成する。
    pub fn new_release() -> Self {
        Self::with_env_and_log_config(BuildEnv::Release, LogRotationConfig::default())
    }

    /// 環境種別およびログローテーション設定を指定してワークスペースを作成する。
    pub fn with_env_and_log_config(env: BuildEnv, log_config: LogRotationConfig) -> Self {
        let temp_dir = TempDir::new().expect("テスト用一時ディレクトリの作成に失敗");
        let paths = AppPaths::new(temp_dir.path().to_path_buf(), env);
        let state = AppState::initialize_with_log_config(paths.clone(), log_config)
            .expect("テスト用 AppState の初期化に失敗");
        Self {
            _temp_dir: temp_dir,
            paths,
            state,
        }
    }

    /// `logs/` 配下のすべての `.jsonl` ファイルから JSON レコードを読み出して返却する。
    pub fn read_log_records(&self) -> Vec<serde_json::Value> {
        let mut files: Vec<PathBuf> = fs::read_dir(self.paths.logs_dir())
            .expect("logs ディレクトリの読取に失敗")
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("jsonl"))
            .collect();
        files.sort();

        let mut records = Vec::new();
        for file in files {
            let content = fs::read_to_string(&file).expect("JSONL ログファイルの読込に失敗");
            for line in content.lines() {
                if line.trim().is_empty() {
                    continue;
                }
                let parsed: serde_json::Value =
                    serde_json::from_str(line).expect("JSONL 行の JSON パースに失敗");
                records.push(parsed);
            }
        }
        records
    }

    /// `src-tauri/tests/fixtures/` 配下のフィクスチャパスを解決する。
    pub fn fixture_path(relative: impl AsRef<Path>) -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("tests")
            .join("fixtures")
            .join(relative)
    }
}
