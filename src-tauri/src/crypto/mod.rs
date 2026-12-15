//! 保存時暗号化・2 層エンベロープ鍵管理・リカバリーキー・OS 鍵ストア連携ドメイン層。
//!
//! `03` 仕様および `00` 3.1規約に基づき、`v0.2.0` にて以下を本実装する受け皿とする：
//! - `vault.json`（`active_db_file` 単一コミット原子的置換）
//! - Argon2id / `XChaCha20-Poly1305` / HKDF-SHA256 鍵階層
//! - Crockford Base32 リカバリーキー（BLAKE3 10bit チェックサム）
//! - Windows Credential Manager（`keyring`、`dev` / `release` サービス名分離）
//! - 鍵・パスフレーズ型への `Zeroize` / `ZeroizeOnDrop` および手動 `Debug` マスク適用
//!
//! `TODO(v0.2.0):` 暗号化・鍵管理サブモジュール群を追加する。
