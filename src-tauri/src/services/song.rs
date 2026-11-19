use std::{
    fs,
    path::{Path, PathBuf},
    time::UNIX_EPOCH,
};

use crate::{
    database::{Database, song as repository},
    error::{AppError, AppResult},
    models::{
        page::Page,
        song::{NewSong, Song, SongTagPatch, SongTags},
    },
    services::metadata,
    utils,
};

/// 每页最大条数，防止一次拉取过多数据
const MAX_PAGE_SIZE: i64 = 200;

/// 分页查询歌曲，可选按标题、艺术家或专辑关键词过滤。
pub fn list(
    db: &Database,
    keyword: Option<&str>,
    page: i64,
    page_size: i64,
) -> AppResult<Page<Song>> {
    let keyword = keyword.filter(|keyword| !keyword.trim().is_empty());
    let page = page.max(1);
    let page_size = page_size.clamp(1, MAX_PAGE_SIZE);
    let offset = (page - 1) * page_size;

    let (items, total) =
        db.with_conn(|connection| repository::find_page(connection, keyword, page_size, offset))?;

    Ok(Page {
        has_more: page * page_size < total,
        items,
        page,
        page_size,
        total,
    })
}

/// 查询全部歌曲，供「播放全部」这类需要完整列表的场景使用。
pub fn list_all(db: &Database, keyword: Option<&str>) -> AppResult<Vec<Song>> {
    let keyword = keyword.filter(|keyword| !keyword.trim().is_empty());

    db.with_conn(|connection| repository::find_all(connection, keyword))
}

/// 读取音频文件里的标签，供编辑表单回填。
pub fn read_tags(db: &Database, song_id: i64) -> AppResult<SongTags> {
    let song = find(db, song_id)?;

    metadata::read_tags(Path::new(&song.path))
}

/// 修改音频文件里的标签，写回源文件后同步数据库，返回更新后的歌曲。
pub fn update_tags(
    db: &Database,
    cover_dir: &Path,
    song_id: i64,
    patch: &SongTagPatch,
) -> AppResult<Song> {
    let song = find(db, song_id)?;
    let path = PathBuf::from(&song.path);

    metadata::write_tags(&path, patch)?;

    // 文件已被改写，重新读取标签与文件状态，保持数据库和源文件一致
    let refreshed = inspect(&path, song.folder_id, cover_dir)?;

    db.with_conn(|connection| repository::update_metadata(connection, &refreshed))?;

    find(db, song_id)
}

fn find(db: &Database, song_id: i64) -> AppResult<Song> {
    db.with_conn(|connection| repository::find_by_id(connection, song_id))?
        .ok_or_else(|| AppError::message("歌曲不存在，可能已被移出音乐库"))
}

/// 读取文件状态与标签，组装成待入库的歌曲记录。
fn inspect(path: &Path, folder_id: Option<i64>, cover_dir: &Path) -> AppResult<NewSong> {
    let file_metadata = fs::metadata(path)?;

    let modified_at = file_metadata
        .modified()
        .ok()
        .and_then(|time| time.duration_since(UNIX_EPOCH).ok())
        .ok_or_else(|| AppError::message(format!("无法读取文件修改时间：{}", path.display())))?;

    let tags = metadata::read(path, cover_dir)?;

    let lyrics_path = metadata::find_lyrics(path).and_then(|lyrics| utils::normalize(&lyrics).ok());

    Ok(NewSong {
        album: tags.album,
        artist: tags.artist,
        bit_depth: tags.bit_depth,
        bitrate: tags.bitrate,
        channels: tags.channels,
        cover_path: tags.cover_path,
        duration_ms: tags.duration_ms,
        file_modified_at: modified_at.as_secs() as i64,
        file_size: file_metadata.len() as i64,
        folder_id,
        lyrics_path,
        path: utils::normalize(path)?,
        quality: tags.quality,
        sample_rate: tags.sample_rate,
        title: tags.title,
        track_number: tags.track_number,
    })
}
