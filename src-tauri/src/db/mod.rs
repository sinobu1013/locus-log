//! SQLite / SQLCipher 接続管理・マイグレーション・DAO・FTS 同期ドメイン層。
//!
//! `02` 第 2 章および `00` 3.1規約に基づき、単一ライター直列化を前提とした
//! DB アクセス層の受け皿を定義する（実接続・`0001_initial_schema.sql` は `v0.1.0` で実装）。

/// 単一ライター直列化枠（[`crate::state::AppState`]）が保持する DB 書込ハンドル骨格。
///
/// `TODO(v0.1.0):` SQLite / SQLCipher の `rusqlite::Connection` および
/// 適用済みマイグレーション版数を保持する実体へ拡張する。
#[derive(Debug, Default)]
pub struct DbWriteSlot {
    /// 書き込み操作の累計実行回数（骨格検証・監査用カウンタ）。
    write_count: u64,
}

impl DbWriteSlot {
    /// 新しい [`DbWriteSlot`] を生成する。
    pub fn new() -> Self {
        Self::default()
    }

    /// 累計書き込み操作回数をインクリメントして新しい値を返却する。
    pub fn record_write(&mut self) -> u64 {
        self.write_count = self.write_count.saturating_add(1);
        self.write_count
    }

    /// 累計書き込み操作回数を返却する。
    pub fn write_count(&self) -> u64 {
        self.write_count
    }
}
