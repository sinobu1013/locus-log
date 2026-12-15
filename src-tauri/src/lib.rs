//! LocusLog Tauri バックエンドのルートライブラリ。
//!
//! `00` 3.1規約の共通実装基盤（`error`・`state`・`logging`・各ドメイン層・`commands`）と、
//! Phase 1 技術スパイク #2 / #4 の検証用モジュール（`spike_ipc`・`spike_media`・`spike_export`）を
//! 共存させて登録する。

pub mod analytics;
pub mod backup;
pub mod commands;
pub mod crypto;
pub mod db;
pub mod error;
pub mod external;
pub mod logging;
pub mod media;
pub mod spike_export;
pub mod spike_ipc;
pub mod spike_media;
pub mod state;

use specta_typescript::Typescript;
use tauri::Manager;
use tauri_specta::{Builder, ErrorHandlingMode, collect_commands};

/// `tauri-specta` ビルダーを構築する。
///
/// アプリ起動時と統合テスト（差分ドリフト検知）の双方から同一のコマンド・設定集合を
/// 参照できるよう、単一のファクトリ関数へ集約する（`00` 3.2規約）。
pub fn create_specta_builder() -> Builder<tauri::Wry> {
    Builder::<tauri::Wry>::new()
        .commands(collect_commands![
            commands::system::get_runtime_status,
            spike_ipc::spike_echo_dto,
            spike_ipc::spike_list_mock_media,
            spike_export::spike_export_html,
            spike_export::spike_export_pdf
        ])
        // 00 3.3規約・06 4.2規約: Result<T, AppErrorDto> を判別共用体として返却し、code による分岐を強制する
        .error_handling(ErrorHandlingMode::Result)
        // JSON の安全整数範囲（53bit）内の u64（バイトサイズ・revision 等）を TS number としてエクスポートする
        .dangerously_cast_bigints_to_number()
}

/// TypeScript バインディング生成用のエクスポータ設定を返却する。
pub fn create_typescript_exporter() -> Typescript {
    Typescript::default()
}

/// Tauri アプリケーションを初期化して起動する。
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let specta_builder = create_specta_builder();

    // 開発ビルド起動時に Rust 定義から `src/ipc/bindings.ts` を自動同期する（差分時のみ書込）
    #[cfg(debug_assertions)]
    if let Err(err) = specta_builder.export(create_typescript_exporter(), "../src/ipc/bindings.ts")
    {
        eprintln!("TypeScript バインディングの自動出力に失敗しました: {err}");
    }

    let app_result = tauri::Builder::default()
        .plugin(tauri_plugin_opener::init())
        .manage(spike_export::protocol::ExportPrintStore::default())
        // 02 2.3規約・4.5規約: 起動時に dev / release 分離ディレクトリ・JSONL ロガー・AppState を初期化する
        .setup(|app| {
            let app_data_root = app.path().app_data_dir()?;
            let paths = state::AppPaths::new(app_data_root, state::BuildEnv::current());
            let app_state = state::AppState::initialize(paths)?;
            app_state.logger().emit(
                logging::LogLevel::Info,
                "app::startup",
                "app_initialized",
                None,
                [
                    (
                        "build_env",
                        serde_json::json!(app_state.paths().env().as_str()),
                    ),
                    ("app_version", serde_json::json!(env!("CARGO_PKG_VERSION"))),
                ],
            );
            app.manage(app_state);
            Ok(())
        })
        // 03 2.3規約: React へローカル実パスを渡さず、非同期カスタムプロトコル経由でメディアを配信する
        .register_asynchronous_uri_scheme_protocol(
            spike_media::MEDIA_PROTOCOL_SCHEME,
            |_ctx, request, responder| {
                tauri::async_runtime::spawn(async move {
                    let store = spike_media::MockMediaStore;
                    let response =
                        spike_media::handle_media_request(&store, &request, cfg!(debug_assertions));
                    responder.respond(response);
                });
            },
        )
        // 技術スパイク #4: NavigateToString 2MB 上限回避＆一時平文ファイルゼロ化のためのワンタイム印刷プロトコル
        .register_asynchronous_uri_scheme_protocol(
            spike_export::protocol::PRINT_PROTOCOL_SCHEME,
            |ctx, request, responder| {
                let store = ctx
                    .app_handle()
                    .state::<spike_export::protocol::ExportPrintStore>()
                    .inner()
                    .clone();
                tauri::async_runtime::spawn(async move {
                    let response = spike_export::protocol::handle_print_request(&store, &request);
                    responder.respond(response);
                });
            },
        )
        .invoke_handler(specta_builder.invoke_handler())
        .run(tauri::generate_context!());

    if let Err(err) = app_result {
        eprintln!("LocusLog アプリケーションの実行に失敗しました: {err}");
    }
}
