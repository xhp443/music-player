mod connection;

pub mod album;
pub mod artist;
pub mod music_folder;
pub mod playlist;
pub mod song;
pub mod song_folder;
pub mod statistics;

pub use connection::{Database, Db};

/// `IN (...)` 查询的单批参数上限，避免超出 SQLite 的参数数量限制。
pub(crate) const IN_CLAUSE_CHUNK: usize = 500;

/// 生成 `IN (?, ?, ...)` 用的占位符。
pub(crate) fn placeholders(len: usize) -> String {
    std::iter::repeat_n("?", len).collect::<Vec<_>>().join(", ")
}
