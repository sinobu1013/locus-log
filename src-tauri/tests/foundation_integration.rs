//! Phase 1 共通実装基盤および `DB-TBD-03`（静的地域コード表）の統合テスト。

mod common;

use std::collections::BTreeMap;
use std::fs;
use std::path::PathBuf;

use common::TestWorkspace;
use jiff::Timestamp;
use locus_log_lib::commands::system::build_runtime_status;
use locus_log_lib::error::{AppError, AppErrorDto, ErrorCode};
use locus_log_lib::external::region_codes::{RegionCodeCatalog, verify_soumu_6digit_code};
use locus_log_lib::logging::{LogEntry, LogLevel, LogRotationConfig};
use locus_log_lib::state::{AppPaths, BuildEnv, StashedDraft, VaultLockState};
use tempfile::TempDir;

#[test]
fn foundation_1_app_error_contract_and_ipc_bindings_isolation() {
    let ws = TestWorkspace::new_dev();
    let sensitive_detail = "internal_sql_state_token_never_for_ipc";

    let err = AppError::validation("error.events.invalid_title")
        .with_param("max_len", "200")
        .with_detail(sensitive_detail);

    // report_command_error は detail を JSONL に記録しつつ IPC DTO から除外すること
    let dto: AppErrorDto = ws.state.report_command_error("commands::events", err);
    assert_eq!(dto.code, ErrorCode::ValidationFailed);
    assert_eq!(dto.message_key, "error.events.invalid_title");
    assert_eq!(
        dto.params
            .as_ref()
            .and_then(|p| p.get("max_len"))
            .map(String::as_str),
        Some("200")
    );

    let dto_json = serde_json::to_string(&dto).expect("AppErrorDto のシリアライズに失敗");
    assert!(dto_json.contains("\"code\":\"validation_failed\""));
    assert!(!dto_json.contains("detail"));
    assert!(!dto_json.contains(sensitive_detail));

    let records = ws.read_log_records();
    assert_eq!(records.len(), 1);
    assert_eq!(records[0]["level"], "warn");
    assert_eq!(records[0]["error_code"], "validation_failed");
    assert_eq!(records[0]["message"], sensitive_detail);
    assert_eq!(
        records[0]["fields"]["message_key"],
        "error.events.invalid_title"
    );

    // 自動生成された src/ipc/bindings.ts に基盤コマンド・型が含まれ、AppErrorDto に detail がないこと
    let bindings_path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../src/ipc/bindings.ts");
    let bindings = fs::read_to_string(&bindings_path).expect("src/ipc/bindings.ts の読込に失敗");
    assert!(bindings.contains("get_runtime_status"));
    assert!(bindings.contains("export type ErrorCode ="));
    assert!(bindings.contains("\"validation_failed\""));
    assert!(bindings.contains("export type AppErrorDto"));
    assert!(bindings.contains("export type RuntimeStatusDto"));
}

#[test]
fn foundation_2_dev_release_path_separation_and_db_file_guard() {
    let temp = TempDir::new().expect("一時ルート作成に失敗");
    let dev = AppPaths::new(temp.path().to_path_buf(), BuildEnv::Dev);
    let rel = AppPaths::new(temp.path().to_path_buf(), BuildEnv::Release);

    // dev / release で全パスと keyring サービス名が物理分離されていること
    assert_ne!(dev.env_root(), rel.env_root());
    assert_ne!(dev.db_dir(), rel.db_dir());
    assert_ne!(dev.default_db_file(), rel.default_db_file());
    assert_ne!(dev.snapshots_dir(), rel.snapshots_dir());
    assert_ne!(dev.backups_db_dir(), rel.backups_db_dir());
    assert_ne!(dev.media_originals_dir(), rel.media_originals_dir());
    assert_ne!(dev.media_thumbs_dir(), rel.media_thumbs_dir());
    assert_ne!(dev.logs_dir(), rel.logs_dir());
    assert_ne!(dev.vault_file(), rel.vault_file());
    assert_ne!(dev.dashboard_layout_file(), rel.dashboard_layout_file());
    assert_ne!(dev.keyring_service_name(), rel.keyring_service_name());

    dev.ensure_directories()
        .expect("dev ディレクトリ作成に失敗");
    rel.ensure_directories()
        .expect("release ディレクトリ作成に失敗");

    for dir in [
        dev.db_dir(),
        dev.snapshots_dir(),
        dev.backups_db_dir(),
        dev.media_originals_dir(),
        dev.media_thumbs_dir(),
        dev.logs_dir(),
        rel.db_dir(),
        rel.snapshots_dir(),
        rel.backups_db_dir(),
        rel.media_originals_dir(),
        rel.media_thumbs_dir(),
        rel.logs_dir(),
    ] {
        assert!(
            dir.is_dir(),
            "規定ディレクトリが作成されていません: {dir:?}"
        );
    }

    // 世代付き DB ファイル名（03 v0.2.1規約 active_db_file）の正常解決
    let gen_db = dev
        .db_file("locuslog_01960a1b.sqlite3")
        .expect("世代付き DB ファイル名の解決に失敗");
    assert_eq!(gen_db, dev.db_dir().join("locuslog_01960a1b.sqlite3"));

    // パストラバーサル・不正ファイル名はすべて ValidationFailed で拒否されること
    for invalid in [
        "",
        " ",
        " locuslog.sqlite3",
        "locuslog.sqlite3 ",
        ".",
        "..",
        "../evil.sqlite3",
        "sub/locuslog.sqlite3",
        "sub\\locuslog.sqlite3",
        "C:locuslog.sqlite3",
        "locuslog..sqlite3",
        "bad\0name.sqlite3",
    ] {
        let err = dev
            .db_file(invalid)
            .expect_err(&format!("不正 DB ファイル名 {invalid:?} が通過しました"));
        assert_eq!(err.code(), ErrorCode::ValidationFailed);
    }
}

#[test]
fn foundation_3_jsonl_logger_rotation_and_sensitive_sanitization() {
    let ws = TestWorkspace::with_env_and_log_config(
        BuildEnv::Dev,
        LogRotationConfig {
            max_file_bytes: 260,
            max_files: 3,
        },
    );

    let day1: Timestamp = "2026-05-01T08:00:00.000Z".parse().unwrap();
    let day2: Timestamp = "2026-05-02T08:00:00.250Z".parse().unwrap();

    // 機微情報を含むフィールドおよびメッセージを投入
    let mut dirty_fields = BTreeMap::new();
    dirty_fields.insert("event_id".to_string(), serde_json::json!("01960a1b-0001"));
    dirty_fields.insert(
        "passphrase".to_string(),
        serde_json::json!("ultra-secret-passphrase-123"),
    );
    dirty_fields.insert(
        "review_memo".to_string(),
        serde_json::json!("秘密の感想本文は絶対に出力されないこと"),
    );
    dirty_fields.insert(
        "private_memo".to_string(),
        serde_json::json!("プライベートメモ平文"),
    );
    dirty_fields.insert(
        "note_sql".to_string(),
        serde_json::json!("SELECT * FROM events WHERE title = 'secret'"),
    );

    ws.state
        .logger()
        .log_at(
            day1,
            LogEntry {
                level: LogLevel::Info,
                target: "db::open",
                event: "open_attempt",
                error_code: None,
                message: Some("PRAGMA key = \"x'0123456789abcdef0123456789abcdef'\""),
                fields: dirty_fields,
            },
        )
        .expect("JSONL ログ書込に失敗");

    // サイズ超過ローテーションを複数回発生させる
    for seq in 0..4 {
        let mut fields = BTreeMap::new();
        fields.insert("seq".to_string(), serde_json::json!(seq));
        ws.state
            .logger()
            .log_at(
                day1,
                LogEntry {
                    level: LogLevel::Info,
                    target: "backup::rotate",
                    event: "chunk_written",
                    error_code: None,
                    message: Some("padding_payload_0123456789_abcdefghijklmnopqrstuvwxyz"),
                    fields,
                },
            )
            .expect("ローテーション検証ログ書込に失敗");
    }

    // 日次切替
    ws.state
        .logger()
        .log_at(
            day2,
            LogEntry {
                level: LogLevel::Info,
                target: "app::daily",
                event: "day_changed",
                error_code: None,
                message: Some("RECOVERY ABCD-EFGH-JKMN-PQRS-TVWX-9999"),
                fields: BTreeMap::new(),
            },
        )
        .expect("日次切替ログ書込に失敗");

    let jsonl_files: Vec<PathBuf> = fs::read_dir(ws.paths.logs_dir())
        .unwrap()
        .filter_map(|e| e.ok())
        .map(|e| e.path())
        .filter(|p| p.extension().and_then(|s| s.to_str()) == Some("jsonl"))
        .collect();
    assert!(
        jsonl_files.len() <= 3,
        "保持世代数上限 3 を超過: {jsonl_files:?}"
    );
    assert!(
        ws.paths
            .logs_dir()
            .join("locuslog-2026-05-02.jsonl")
            .is_file()
    );

    // 残存するすべてのログファイルに機微情報の平文が 1 バイトも含まれないこと
    for path in &jsonl_files {
        let raw = fs::read_to_string(path).unwrap();
        for forbidden in [
            "ultra-secret-passphrase-123",
            "秘密の感想本文は絶対に出力されないこと",
            "プライベートメモ平文",
            "0123456789abcdef0123456789abcdef",
            "ABCD-EFGH-JKMN-PQRS-TVWX-9999",
            "SELECT * FROM events",
        ] {
            assert!(
                !raw.contains(forbidden),
                "ログファイル {path:?} に機微情報 {forbidden:?} が平文残留しています"
            );
        }
    }

    let records = ws.read_log_records();
    assert!(!records.is_empty());
    let day2_rec = records
        .iter()
        .find(|r| r["event"] == "day_changed")
        .expect("day_changed レコードが見つかりません");
    assert_eq!(day2_rec["ts"], "2026-05-02T08:00:00.250Z");
    assert_eq!(day2_rec["message"], "[REDACTED:RECOVERY_KEY]");
}

#[test]
fn foundation_4_app_state_slots_and_runtime_status_no_paths() {
    let ws = TestWorkspace::new_release();

    // 単一ライター枠の直列更新
    let count = ws
        .state
        .with_writer(|slot| Ok(slot.record_write()))
        .expect("単一ライター実行に失敗");
    assert_eq!(count, 1);

    // 解析キャッシュ revision 単調増加とキャッシュ無効化同期
    assert_eq!(ws.state.analytics_revision(), 0);
    let rev1 = ws.state.bump_analytics_revision().unwrap();
    let rev2 = ws.state.bump_analytics_revision().unwrap();
    assert_eq!(rev1, 1);
    assert_eq!(rev2, 2);
    assert_eq!(ws.state.analytics_cache_revision().unwrap(), 2);

    // 解錠状態遷移
    assert_eq!(
        ws.state.lock_state().unwrap(),
        VaultLockState::PlaintextReady
    );
    ws.state.set_lock_state(VaultLockState::Locked).unwrap();
    assert_eq!(ws.state.lock_state().unwrap(), VaultLockState::Locked);

    // 退避下書き枠の退避・Debug マスク・復帰・破棄
    let secret_body = "{\"review_memo\":\"ロック中に書いていた極秘メモ\"}";
    let draft = StashedDraft {
        draft_kind: "event_editor".to_string(),
        target_id: Some("01960a1b-0000-7000-8000-000000000001".to_string()),
        payload_json: secret_body.to_string(),
        stashed_at_utc: "2026-05-01T12:00:00.000Z".to_string(),
    };
    let debug_text = format!("{draft:?}");
    assert!(!debug_text.contains("極秘メモ"));
    assert!(debug_text.contains("[REDACTED]"));

    ws.state.stash_draft(draft.clone()).unwrap();
    assert!(ws.state.has_draft().unwrap());

    // RuntimeStatusDto にローカル実パスが一切含まれないこと
    let status = build_runtime_status(&ws.state).expect("RuntimeStatusDto 生成に失敗");
    assert_eq!(status.build_env, BuildEnv::Release);
    assert_eq!(status.lock_state, VaultLockState::Locked);
    assert_eq!(status.analytics_revision, 2);
    assert!(status.has_stashed_draft);

    let status_json = serde_json::to_string(&status).unwrap();
    let root_str = ws.paths.app_data_root().to_string_lossy();
    assert!(!status_json.contains(root_str.as_ref()));

    // 下書き取り出しと破棄
    let restored = ws.state.take_draft().unwrap();
    assert_eq!(restored, Some(draft));
    assert!(!ws.state.has_draft().unwrap());
    ws.state.clear_draft().unwrap();
}

#[test]
fn foundation_5_region_codes_embedded_and_error_cases() {
    let catalog = RegionCodeCatalog::load_embedded().expect("同梱地域コード表の読込に失敗");
    assert_eq!(catalog.prefectures().len(), 47);
    assert!(catalog.find_country("JP").is_some());
    assert!(catalog.find_country("US").is_some());

    // 静岡県（22）：include_abolished 切替
    let active_22 = catalog.municipalities_by_pref("22", false);
    let all_22 = catalog.municipalities_by_pref("22", true);
    assert!(all_22.len() > active_22.len());
    assert!(active_22.iter().all(|m| !m.is_abolished));

    // 後継解決：現役・単一合併・分割編入
    let self_active = catalog.resolve_current_municipalities("26100").unwrap();
    assert_eq!(self_active.len(), 1);
    assert_eq!(self_active[0].code, "26100");

    let single = catalog.resolve_current_municipalities("22131").unwrap();
    let single_codes: Vec<&str> = single.iter().map(|m| m.code.as_str()).collect();
    assert_eq!(single_codes, vec!["22138"]);

    let split = catalog.resolve_current_municipalities("22135").unwrap();
    let split_codes: Vec<&str> = split.iter().map(|m| m.code.as_str()).collect();
    assert_eq!(split_codes, vec!["22138", "22139"]);

    // 地域コード整合検証
    catalog
        .validate_region_codes("JP", Some("26"), Some("26100"))
        .unwrap();
    catalog.validate_region_codes("US", None, None).unwrap();
    assert_eq!(
        catalog
            .validate_region_codes("US", Some("13"), None)
            .unwrap_err()
            .code(),
        ErrorCode::ValidationFailed
    );
    assert_eq!(
        catalog
            .validate_region_codes("JP", Some("13"), Some("26100"))
            .unwrap_err()
            .code(),
        ErrorCode::ValidationFailed
    );

    // 6 桁モジュラス 11 チェックディジット検証
    assert_eq!(verify_soumu_6digit_code("011002").unwrap(), "01100");
    assert_eq!(verify_soumu_6digit_code("011011").unwrap(), "01101");
    assert_eq!(verify_soumu_6digit_code("131130").unwrap(), "13113");
    assert_eq!(verify_soumu_6digit_code("221384").unwrap(), "22138");
    assert_eq!(
        verify_soumu_6digit_code("221380").unwrap_err().code(),
        ErrorCode::ValidationFailed
    );

    // 異常系フィクスチャ群（パニックせず適切な ErrorCode で拒否すること）
    let valid_countries = r#"{"schema_version":1,"dataset_version":"1","source_name":"t","source_url":"u","license":"l","items":[{"code":"JP","name_ja":"日本","name_en":"Japan","kana":"にほん","region_group":"asia","is_abolished":false}]}"#;
    let valid_prefs = r#"{"schema_version":1,"dataset_version":"1","source_name":"t","source_url":"u","license":"l","items":[{"code":"22","name_ja":"静岡県","name_en":"Shizuoka","kana":"しずおかけん","region_group":"chubu"}]}"#;

    // 1. 不正 JSON
    let bad_json = RegionCodeCatalog::from_json_str("{invalid", valid_prefs, valid_prefs);
    assert_eq!(bad_json.unwrap_err().code(), ErrorCode::ValidationFailed);

    // 2. 未来 schema_version -> UnsupportedFutureSchema
    let future_mncpl = r#"{"schema_version":99,"dataset_version":"1","source_name":"t","source_url":"u","license":"l","items":[]}"#;
    assert_eq!(
        RegionCodeCatalog::from_json_str(valid_countries, valid_prefs, future_mncpl)
            .unwrap_err()
            .code(),
        ErrorCode::UnsupportedFutureSchema
    );

    // 3. 重複コード
    let dup_mncpl = r#"{"schema_version":1,"dataset_version":"1","source_name":"t","source_url":"u","license":"l","items":[
        {"code":"22138","pref_code":"22","name_ja":"A","kana":"a","is_designated_city":false,"is_abolished":false,"valid_from":null,"valid_to":null,"successor_codes":[]},
        {"code":"22138","pref_code":"22","name_ja":"B","kana":"b","is_designated_city":false,"is_abolished":false,"valid_from":null,"valid_to":null,"successor_codes":[]}
    ]}"#;
    assert_eq!(
        RegionCodeCatalog::from_json_str(valid_countries, valid_prefs, dup_mncpl)
            .unwrap_err()
            .code(),
        ErrorCode::ValidationFailed
    );

    // 4. 都道府県コード不一致（26100 に pref_code=22）
    let mismatch_mncpl = r#"{"schema_version":1,"dataset_version":"1","source_name":"t","source_url":"u","license":"l","items":[
        {"code":"26100","pref_code":"22","name_ja":"誤","kana":"a","is_designated_city":false,"is_abolished":false,"valid_from":null,"valid_to":null,"successor_codes":[]}
    ]}"#;
    assert_eq!(
        RegionCodeCatalog::from_json_str(valid_countries, valid_prefs, mismatch_mncpl)
            .unwrap_err()
            .code(),
        ErrorCode::ValidationFailed
    );

    // 5. 現役なのに successor_codes を持つ
    let active_with_succ = r#"{"schema_version":1,"dataset_version":"1","source_name":"t","source_url":"u","license":"l","items":[
        {"code":"22138","pref_code":"22","name_ja":"A","kana":"a","is_designated_city":false,"is_abolished":false,"valid_from":null,"valid_to":null,"successor_codes":["22139"]},
        {"code":"22139","pref_code":"22","name_ja":"B","kana":"b","is_designated_city":false,"is_abolished":false,"valid_from":null,"valid_to":null,"successor_codes":[]}
    ]}"#;
    assert_eq!(
        RegionCodeCatalog::from_json_str(valid_countries, valid_prefs, active_with_succ)
            .unwrap_err()
            .code(),
        ErrorCode::ValidationFailed
    );

    // 6. 循環 successor_codes（22131 -> 22132 -> 22131）
    let cycle_mncpl = r#"{"schema_version":1,"dataset_version":"1","source_name":"t","source_url":"u","license":"l","items":[
        {"code":"22131","pref_code":"22","name_ja":"旧A","kana":"a","is_designated_city":false,"is_abolished":true,"valid_from":null,"valid_to":"2023-12-31","successor_codes":["22132"]},
        {"code":"22132","pref_code":"22","name_ja":"旧B","kana":"b","is_designated_city":false,"is_abolished":true,"valid_from":null,"valid_to":"2023-12-31","successor_codes":["22131"]}
    ]}"#;
    let cycle_err =
        RegionCodeCatalog::from_json_str(valid_countries, valid_prefs, cycle_mncpl).unwrap_err();
    assert_eq!(cycle_err.code(), ErrorCode::ValidationFailed);
    assert_eq!(
        cycle_err.message_key(),
        "error.region_codes.successor_cycle"
    );
}
