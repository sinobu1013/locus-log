//! 解析エンジン・共通 Query Builder・統計ガードレール・解析キャッシュドメイン層。
//!
//! `04` 仕様および `00` 3.1規約に基づき、書込トランザクション確定ごとの `revision` 更新で
//! 旧世代キャッシュを自動無効化する受け皿を定義する（Analyzer 本実装は `v0.3.0`）。

/// 解析キャッシュの世代整合性を管理する骨格スロット。
///
/// `04` 2.4規約: 書込トランザクション確定ごとに進む `analytics_revision` と照合し、
/// 世代が変化した時点で旧キャッシュを確実に無効化する。
/// `TODO(v0.3.0):` `AnalyticsEnvelope<T>` の実際のキャッシュマップを追加する。
#[derive(Debug, Default)]
pub struct AnalyticsCacheSlot {
    /// 現在保持しているキャッシュの基準世代番号。
    cached_revision: u64,
    /// キャッシュ済みエントリ件数（骨格段階では 0 固定）。
    entry_count: usize,
}

impl AnalyticsCacheSlot {
    /// 新しい [`AnalyticsCacheSlot`] を生成する。
    pub fn new() -> Self {
        Self::default()
    }

    /// 現在のキャッシュ基準世代番号を返却する。
    pub fn cached_revision(&self) -> u64 {
        self.cached_revision
    }

    /// 現在のキャッシュエントリ件数を返却する。
    pub fn entry_count(&self) -> usize {
        self.entry_count
    }

    /// 最新の `current_revision` と一致しない場合にキャッシュを無効化する。
    ///
    /// 無効化が発生した場合は `true` を返却する。
    pub fn invalidate_if_stale(&mut self, current_revision: u64) -> bool {
        if self.cached_revision != current_revision {
            self.cached_revision = current_revision;
            self.entry_count = 0;
            true
        } else {
            false
        }
    }
}
