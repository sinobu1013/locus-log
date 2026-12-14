//! 技術スパイク #1（`SEC-TBD-01`）：Windows 11 + VS2022 MSVC での SQLCipher 4 静的リンク検証テスト。
//!
//! 本ファイルは `03_security_backup.md`（4.1〜4.3節・6.2節）および
//! `02_db_and_data_format.md`（2.4節・2.5節）の要件を実機で検証するための統合テストであり、
//! 本体クレート（`src-tauri/src/`）へは変更を加えず独立して実行する。

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};

use rusqlite::Connection;

/// SQLite 平文 DB ファイルの先頭 16 バイト固定ヘッダ。
const SQLITE_HEADER_MAGIC: &[u8; 16] = b"SQLite format 3\0";

/// 検証用ダミー 256bit Raw Key（64桁小文字 hex）。
/// 06 4.4規約にならい、本値および `PRAGMA key` 文はテスト出力へ一切出力しない。
const TEST_RAW_KEY_A: &str = "0123456789abcdef0123456789abcdef0123456789abcdef0123456789abcdef";

/// 誤鍵復号失敗テスト用の別 256bit Raw Key（64桁小文字 hex）。
const TEST_RAW_KEY_B: &str = "fedcba9876543210fedcba9876543210fedcba9876543210fedcba9876543210";

/// テストごとに一意な一時ディレクトリを管理し、ドロップ時に自動掃除するガード。
struct TestTempDir {
    path: PathBuf,
}

impl TestTempDir {
    /// 衝突しない作業ディレクトリを OS 一時領域配下へ作成する。
    fn new(label: &str) -> Self {
        static COUNTER: AtomicU64 = AtomicU64::new(0);
        let seq = COUNTER.fetch_add(1, Ordering::Relaxed);
        let dir_name = format!(
            "locuslog_spike_sqlcipher_{}_{}_{}",
            label,
            std::process::id(),
            seq
        );
        let path = std::env::temp_dir().join(dir_name);
        if path.exists() {
            let _ = fs::remove_dir_all(&path);
        }
        fs::create_dir_all(&path).expect("一時テストディレクトリの作成に失敗");
        Self { path }
    }

    fn path(&self) -> &Path {
        &self.path
    }
}

impl Drop for TestTempDir {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.path);
    }
}

/// 03 4.1規約および 02 2.4規約の順序で DB 接続を初期化する。
///
/// 順序：① `PRAGMA key`（暗号化時のみ）→ ② 復号検証クエリ → ③ 標準 PRAGMA 群。
fn open_and_configure_db(
    db_path: &Path,
    raw_key_hex: Option<&str>,
) -> rusqlite::Result<Connection> {
    let conn = Connection::open(db_path)?;

    if let Some(hex_key) = raw_key_hex {
        // 03 4.1規約: Raw Key（64桁小文字 hex）を渡し SQLCipher 内部 PBKDF2 をスキップする
        let pragma_sql = format!("PRAGMA key = \"x'{hex_key}'\";");
        conn.execute_batch(&pragma_sql)?;
    }

    // 03 4.1規約: PRAGMA key 自体は鍵正誤を返さないため、直後に初回ページ読込で復号検証する
    let _master_count: i64 =
        conn.query_row("SELECT count(*) FROM sqlite_master;", [], |row| row.get(0))?;

    // 02 2.4規約: WAL / foreign_keys / busy_timeout / synchronous を規定値で適用する
    let journal_mode: String =
        conn.query_row("PRAGMA journal_mode = WAL;", [], |row| row.get(0))?;
    assert_eq!(journal_mode.to_ascii_lowercase(), "wal");

    conn.execute_batch(
        "PRAGMA foreign_keys = ON;
         PRAGMA busy_timeout = 5000;
         PRAGMA synchronous = NORMAL;",
    )?;

    Ok(conn)
}

/// SQL 文字列リテラル向けに Windows パスのバックスラッシュ・シングルクォートを安全化する。
fn path_to_sql_literal(path: &Path) -> String {
    path.to_string_lossy()
        .replace('\\', "/")
        .replace('\'', "''")
}

/// ファイル先頭 16 バイトを読み出す。
fn read_header_16(path: &Path) -> [u8; 16] {
    let bytes = fs::read(path).expect("DB ファイルの読込に失敗");
    assert!(
        bytes.len() >= 16,
        "DB ファイルサイズが 16 バイト未満です: {} bytes",
        bytes.len()
    );
    let mut header = [0u8; 16];
    header.copy_from_slice(&bytes[..16]);
    header
}

/// 検証用のミニマムスキーマ（`STRICT` テーブル・FK・インデックス・FTS5 `trigram`）とサンプル行を作成する。
fn seed_sample_schema(conn: &Connection) -> rusqlite::Result<()> {
    conn.execute_batch(
        "CREATE TABLE events (
             id TEXT PRIMARY KEY,
             title TEXT NOT NULL,
             total_cost REAL,
             overall_rating REAL
         ) STRICT;

         CREATE TABLE expenses (
             id TEXT PRIMARY KEY,
             event_id TEXT NOT NULL REFERENCES events(id) ON DELETE CASCADE,
             label TEXT NOT NULL,
             amount REAL NOT NULL
         ) STRICT;

         CREATE INDEX idx_expenses_event_id ON expenses(event_id);

         CREATE VIRTUAL TABLE search_fts USING fts5(
             event_id UNINDEXED,
             title,
             body,
             tokenize = 'trigram'
         );",
    )?;

    conn.execute(
        "INSERT INTO events (id, title, total_cost, overall_rating) VALUES (?1, ?2, ?3, ?4)",
        ("evt-1", "京都の紅葉旅行", 42500.0_f64, 4.5_f64),
    )?;
    conn.execute(
        "INSERT INTO events (id, title, total_cost, overall_rating) VALUES (?1, ?2, ?3, ?4)",
        ("evt-2", "札幌の味噌ラーメン旅", 18300.0_f64, 5.0_f64),
    )?;
    conn.execute(
        "INSERT INTO expenses (id, event_id, label, amount) VALUES (?1, ?2, ?3, ?4)",
        ("exp-1", "evt-1", "新幹線往復", 28000.0_f64),
    )?;
    conn.execute(
        "INSERT INTO expenses (id, event_id, label, amount) VALUES (?1, ?2, ?3, ?4)",
        ("exp-2", "evt-1", "旅館宿泊", 14500.0_f64),
    )?;
    conn.execute(
        "INSERT INTO expenses (id, event_id, label, amount) VALUES (?1, ?2, ?3, ?4)",
        ("exp-3", "evt-2", "ラーメン食べ歩き", 3200.0_f64),
    )?;
    conn.execute(
        "INSERT INTO search_fts (event_id, title, body) VALUES (?1, ?2, ?3)",
        ("evt-1", "京都の紅葉旅行", "清水寺と東福寺を巡った"),
    )?;
    conn.execute(
        "INSERT INTO search_fts (event_id, title, body) VALUES (?1, ?2, ?3)",
        ("evt-2", "札幌の味噌ラーメン旅", "すすきので濃厚味噌を堪能"),
    )?;

    Ok(())
}

/// 整合性（`PRAGMA integrity_check`）と投入済みレコード件数・内容を検証する。
fn assert_sample_data_intact(conn: &Connection) {
    let integrity: String = conn
        .query_row("PRAGMA integrity_check;", [], |row| row.get(0))
        .expect("integrity_check の実行に失敗");
    assert_eq!(integrity, "ok", "integrity_check が ok ではありません");

    let event_count: i64 = conn
        .query_row("SELECT count(*) FROM events;", [], |row| row.get(0))
        .expect("events 件数取得に失敗");
    assert_eq!(event_count, 2);

    let expense_count: i64 = conn
        .query_row("SELECT count(*) FROM expenses;", [], |row| row.get(0))
        .expect("expenses 件数取得に失敗");
    assert_eq!(expense_count, 3);

    let kyoto_title: String = conn
        .query_row("SELECT title FROM events WHERE id = 'evt-1';", [], |row| {
            row.get(0)
        })
        .expect("events タイトル取得に失敗");
    assert_eq!(kyoto_title, "京都の紅葉旅行");

    let fts_hits: i64 = conn
        .query_row(
            "SELECT count(*) FROM search_fts WHERE search_fts MATCH '紅葉旅';",
            [],
            |row| row.get(0),
        )
        .expect("FTS5 trigram 検索に失敗");
    assert_eq!(fts_hits, 1, "FTS5 trigram 検索のヒット件数が一致しません");
}

#[test]
fn test_1_sqlcipher4_version_and_provider_enabled() {
    let conn = Connection::open_in_memory().expect("インメモリ接続の作成に失敗");

    let sqlite_ver: String = conn
        .query_row("SELECT sqlite_version();", [], |row| row.get(0))
        .expect("sqlite_version 取得に失敗");
    let cipher_ver: String = conn
        .query_row("PRAGMA cipher_version;", [], |row| row.get(0))
        .expect("PRAGMA cipher_version 取得に失敗");

    // SQLCipher の仕様上、cipher_provider / cipher_page_size は PRAGMA key 設定後にコーデックが初期化されて取得可能となる
    let pragma_sql = format!("PRAGMA key = \"x'{TEST_RAW_KEY_A}'\";");
    conn.execute_batch(&pragma_sql)
        .expect("テスト用 Raw Key の設定に失敗");

    let cipher_provider: String = conn
        .query_row("PRAGMA cipher_provider;", [], |row| row.get(0))
        .expect("PRAGMA cipher_provider 取得に失敗");
    let cipher_provider_ver: String = conn
        .query_row("PRAGMA cipher_provider_version;", [], |row| row.get(0))
        .expect("PRAGMA cipher_provider_version 取得に失敗");
    // SQLCipher 4 の PRAGMA cipher_page_size は文字列（例: "4096"）として返却される
    let cipher_page_size: String = conn
        .query_row("PRAGMA cipher_page_size;", [], |row| row.get(0))
        .expect("PRAGMA cipher_page_size 取得に失敗");

    println!(
        "[spike #1] sqlite_version={sqlite_ver}, cipher_version={cipher_ver}, provider={cipher_provider} ({cipher_provider_ver}), page_size={cipher_page_size}"
    );

    assert!(
        cipher_ver.starts_with("4."),
        "SQLCipher 4 が有効化されていません: {cipher_ver}"
    );
    assert!(
        cipher_provider.to_ascii_lowercase().contains("openssl"),
        "暗号プロバイダが OpenSSL ではありません: {cipher_provider}"
    );
    assert_eq!(
        cipher_page_size, "4096",
        "SQLCipher 4 標準ページサイズ 4096 と一致しません"
    );
}

#[test]
fn test_2_raw_key_and_required_pragmas_in_order() {
    let temp = TestTempDir::new("raw_key");
    let db_path = temp.path().join("encrypted.sqlite3");

    {
        let conn = open_and_configure_db(&db_path, Some(TEST_RAW_KEY_A))
            .expect("Raw Key と規定 PRAGMA 群の適用に失敗");

        // 02 2.4規約の各 PRAGMA 反映値を確認する
        let fk: i64 = conn
            .query_row("PRAGMA foreign_keys;", [], |row| row.get(0))
            .expect("foreign_keys 参照に失敗");
        let busy_timeout: i64 = conn
            .query_row("PRAGMA busy_timeout;", [], |row| row.get(0))
            .expect("busy_timeout 参照に失敗");
        let synchronous: i64 = conn
            .query_row("PRAGMA synchronous;", [], |row| row.get(0))
            .expect("synchronous 参照に失敗");

        assert_eq!(fk, 1, "foreign_keys が ON になっていません");
        assert_eq!(busy_timeout, 5000, "busy_timeout が 5000 になっていません");
        assert_eq!(synchronous, 1, "synchronous が NORMAL (1) になっていません");

        seed_sample_schema(&conn).expect("サンプルスキーマ・データ投入に失敗");

        // 外部キー制約が実際に効いていることを確認する
        let fk_violation = conn.execute(
            "INSERT INTO expenses (id, event_id, label, amount) VALUES ('exp-bad', 'no-such-event', '不正行', 100.0)",
            [],
        );
        assert!(
            fk_violation.is_err(),
            "存在しない event_id への INSERT が外部キー制約で拒否されませんでした"
        );

        // STRICT テーブルの型制約が効いていることを確認する
        let strict_violation = conn.execute(
            "INSERT INTO events (id, title, total_cost, overall_rating) VALUES ('evt-bad', '型違反', 'not-a-number', 3.0)",
            [],
        );
        assert!(
            strict_violation.is_err(),
            "STRICT テーブルへの不正型 INSERT が拒否されませんでした"
        );

        conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
            .expect("WAL チェックポイントに失敗");
    }

    // ディスク上の DB 先頭 16 バイトが平文 SQLite ヘッダではないことを確認する
    let header = read_header_16(&db_path);
    assert_ne!(
        &header, SQLITE_HEADER_MAGIC,
        "暗号化 DB の先頭ヘッダが平文 SQLite のままです"
    );

    // 同一 Raw Key で再オープンして全データが正常に読めることを確認する
    let reopened = open_and_configure_db(&db_path, Some(TEST_RAW_KEY_A))
        .expect("正しい Raw Key での再オープンに失敗");
    assert_sample_data_intact(&reopened);
}

#[test]
fn test_3_wrong_raw_key_and_missing_key_fail_decryption() {
    let temp = TestTempDir::new("wrong_key");
    let db_path = temp.path().join("secret.sqlite3");

    {
        let conn =
            open_and_configure_db(&db_path, Some(TEST_RAW_KEY_A)).expect("暗号化 DB 作成に失敗");
        seed_sample_schema(&conn).expect("サンプルデータ投入に失敗");
        conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
            .expect("WAL チェックポイントに失敗");
    }

    // 誤った Raw Key で開いた場合、復号検証クエリで失敗すること
    let wrong_key_result = open_and_configure_db(&db_path, Some(TEST_RAW_KEY_B));
    assert!(
        wrong_key_result.is_err(),
        "誤った Raw Key での復号がエラーになりませんでした"
    );

    // 鍵未指定で開いた場合も、復号検証クエリで失敗すること
    let no_key_result = open_and_configure_db(&db_path, None);
    assert!(
        no_key_result.is_err(),
        "鍵未指定での復号がエラーになりませんでした"
    );
}

#[test]
fn test_4_sqlcipher_export_roundtrip_plain_enc_plain() {
    let temp = TestTempDir::new("export_roundtrip");
    let plain_src_path = temp.path().join("01_plain_src.sqlite3");
    let encrypted_path = temp.path().join("02_encrypted.sqlite3");
    let plain_dst_path = temp.path().join("03_plain_dst.sqlite3");

    // 1. 平文 DB を作成してデータを投入する
    {
        let plain_conn =
            open_and_configure_db(&plain_src_path, None).expect("平文 DB の作成に失敗");
        seed_sample_schema(&plain_conn).expect("平文 DB へのデータ投入に失敗");
        plain_conn
            .execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
            .expect("平文 DB の WAL チェックポイントに失敗");

        // 03 4.3規約: 平文 DB → 暗号化 DB へ sqlcipher_export() で別ファイル変換する
        let enc_lit = path_to_sql_literal(&encrypted_path);
        let attach_sql = format!(
            "ATTACH DATABASE '{enc_lit}' AS target KEY \"x'{TEST_RAW_KEY_A}'\";
             SELECT sqlcipher_export('target');
             DETACH DATABASE target;"
        );
        plain_conn
            .execute_batch(&attach_sql)
            .expect("平文 → 暗号化 の sqlcipher_export に失敗");
    }

    assert_eq!(
        &read_header_16(&plain_src_path),
        SQLITE_HEADER_MAGIC,
        "元平文 DB のヘッダが平文 SQLite ではありません"
    );
    assert_ne!(
        &read_header_16(&encrypted_path),
        SQLITE_HEADER_MAGIC,
        "暗号化変換後 DB のヘッダが平文のままです"
    );

    // 2. 暗号化 DB を独立した新規接続で検証し、平文 DB へ再変換する
    {
        let enc_conn = open_and_configure_db(&encrypted_path, Some(TEST_RAW_KEY_A))
            .expect("変換後暗号化 DB のオープンに失敗");
        assert_sample_data_intact(&enc_conn);
        enc_conn
            .execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
            .expect("暗号化 DB の WAL チェックポイントに失敗");

        // 03 4.3規約: 暗号化 DB → 平文 DB へ sqlcipher_export() で別ファイル変換する
        let plain_dst_lit = path_to_sql_literal(&plain_dst_path);
        let attach_sql = format!(
            "ATTACH DATABASE '{plain_dst_lit}' AS target KEY '';
             SELECT sqlcipher_export('target');
             DETACH DATABASE target;"
        );
        enc_conn
            .execute_batch(&attach_sql)
            .expect("暗号化 → 平文 の sqlcipher_export に失敗");
    }

    assert_eq!(
        &read_header_16(&plain_dst_path),
        SQLITE_HEADER_MAGIC,
        "再平文化 DB のヘッダが平文 SQLite ではありません"
    );

    // 3. 再平文化 DB を鍵なしの新規接続で開き直し、整合性・件数・FTS5 を検証する
    let plain_dst_conn =
        open_and_configure_db(&plain_dst_path, None).expect("再平文化 DB のオープンに失敗");
    assert_sample_data_intact(&plain_dst_conn);
}

#[test]
fn test_5_encrypted_db_to_memory_plaintext_serialize() {
    let temp = TestTempDir::new("memory_serialize");
    let enc_path = temp.path().join("source_encrypted.sqlite3");

    // 暗号化 DB を作成・チェックポイントして準備する
    {
        let conn =
            open_and_configure_db(&enc_path, Some(TEST_RAW_KEY_A)).expect("暗号化 DB 作成に失敗");
        seed_sample_schema(&conn).expect("サンプルデータ投入に失敗");
        conn.execute_batch("PRAGMA wal_checkpoint(TRUNCATE);")
            .expect("WAL チェックポイントに失敗");
    }

    let mut enc_conn =
        open_and_configure_db(&enc_path, Some(TEST_RAW_KEY_A)).expect("暗号化 DB 再オープンに失敗");

    // 03 6.2規約: SQLCipher 4 は SQLite Online Backup API での暗号化 DB 複製に非対応
    // （実機確認済: "backup is not supported with encrypted databases"）のため、
    // ATTACH ':memory:' KEY '' → sqlcipher_export() → serialize() によるディスクレス平文化を検証する。
    // 作業ディレクトリ内の既存ファイル一覧をシリアライズ前に記録する
    let files_before: Vec<PathBuf> = fs::read_dir(temp.path())
        .expect("作業ディレクトリ読取に失敗")
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .collect();

    enc_conn
        .execute_batch(
            "ATTACH DATABASE ':memory:' AS mem_plain KEY '';
             SELECT sqlcipher_export('mem_plain');",
        )
        .expect("ATTACH ':memory:' + sqlcipher_export に失敗");

    let serialized_bytes: Vec<u8> = {
        let data = enc_conn
            .serialize(c"mem_plain")
            .expect("mem_plain の serialize に失敗");
        let slice: &[u8] = &data;
        slice.to_vec()
    };

    enc_conn
        .execute_batch("DETACH DATABASE mem_plain;")
        .expect("DETACH mem_plain に失敗");

    // 実行中に作業ディレクトリへ一時ファイルが一切増えなかったことを確認する
    let files_after: Vec<PathBuf> = fs::read_dir(temp.path())
        .expect("作業ディレクトリ読取に失敗")
        .filter_map(|entry| entry.ok().map(|e| e.path()))
        .collect();
    assert_eq!(
        files_before.len(),
        files_after.len(),
        "ディスクレス平文シリアライズ中に不要なファイルが生成されました"
    );

    println!(
        "[spike #1 test_5] ATTACH ':memory:' + sqlcipher_export + serialize: OK (bytes={})",
        serialized_bytes.len()
    );

    // 取得した平文バイト列の先頭 16 バイトが SQLite 平文ヘッダであることを確認する
    assert!(
        serialized_bytes.len() >= 16,
        "シリアライズ結果が 16 バイト未満です"
    );
    assert_eq!(
        &serialized_bytes[..16],
        SQLITE_HEADER_MAGIC,
        "シリアライズ結果の先頭が平文 SQLite ヘッダではありません"
    );

    // シリアライズされた平文バイト列を別ファイルへ展開し、鍵なしで完全に開けて整合性が保たれることを検証する
    let restored_path = temp.path().join("restored_from_serialized.sqlite3");
    fs::write(&restored_path, &serialized_bytes).expect("復元検証ファイルの書き出しに失敗");
    let restored_conn =
        open_and_configure_db(&restored_path, None).expect("シリアライズ復元 DB オープンに失敗");
    assert_sample_data_intact(&restored_conn);
}
