use std::collections::HashMap;

use rusqlite::{Connection, OptionalExtension, Row, params, params_from_iter};

use crate::{
    database::{IN_CLAUSE_CHUNK, placeholders},
    error::AppResult,
    models::song::{NewSong, Song, SongFileState},
    utils::to_like_pattern,
};

const SONG_COLUMNS: &str = "id, folder_id, path, title, album, duration_ms, track_number, \
     file_size, file_modified_at, cover_path, lyrics_path, bitrate, sample_rate, bit_depth, \
     channels, quality, created_at, updated_at";

/// 带表别名的列清单，JOIN 查询时用，避免列名歧义。
pub(crate) fn song_columns(alias: &str) -> String {
    SONG_COLUMNS
        .split(',')
        .map(|column| format!("{alias}.{column}", column = column.trim()))
        .collect::<Vec<_>>()
        .join(", ")
}

/// 歌曲所在目录的 SQL 表达式：先把 `/` 统一成 `\`，再从右侧去掉所有非分隔符字符，
/// 剩下的正好是截断到最后一个分隔符（含）的前缀，即歌曲所在目录。
pub(crate) const DIRECTORY_EXPR: &str =
    r"rtrim(replace(path, '/', '\'), replace(replace(path, '/', '\'), '\', ''))";

pub(crate) fn row_to_song(row: &Row<'_>) -> rusqlite::Result<Song> {
    Ok(Song {
        album: row.get("album")?,
        // 由 [`attach_artists`] 统一回填
        artist: Vec::new(),
        bit_depth: row.get("bit_depth")?,
        bitrate: row.get("bitrate")?,
        channels: row.get("channels")?,
        cover_path: row.get("cover_path")?,
        created_at: row.get("created_at")?,
        duration_ms: row.get("duration_ms")?,
        file_modified_at: row.get("file_modified_at")?,
        file_size: row.get("file_size")?,
        folder_id: row.get("folder_id")?,
        id: row.get("id")?,
        lyrics_path: row.get("lyrics_path")?,
        path: row.get("path")?,
        quality: row.get("quality")?,
        sample_rate: row.get("sample_rate")?,
        title: row.get("title")?,
        track_number: row.get("track_number")?,
        updated_at: row.get("updated_at")?,
    })
}

/// 标题、艺术家、专辑的关键词过滤条件，`?1` 为空时不过滤。
const KEYWORD_FILTER: &str = "?1 IS NULL
            OR title LIKE ?1 ESCAPE '\\'
            OR album LIKE ?1 ESCAPE '\\'
            OR EXISTS (
                SELECT 1
                FROM song_artists
                INNER JOIN artists ON artists.id = song_artists.artist_id
                WHERE song_artists.song_id = songs.id
                    AND artists.name LIKE ?1 ESCAPE '\\'
            )";

/// 按歌曲 id 批量查询艺术家，歌曲内保持写入时的顺序。
pub(crate) fn artists_by_song_id(
    connection: &Connection,
    song_ids: &[i64],
) -> AppResult<HashMap<i64, Vec<String>>> {
    let mut artists: HashMap<i64, Vec<String>> = HashMap::new();

    for chunk in song_ids.chunks(IN_CLAUSE_CHUNK) {
        let mut statement = connection.prepare(&format!(
            "SELECT song_artists.song_id, artists.name
             FROM song_artists
             INNER JOIN artists ON artists.id = song_artists.artist_id
             WHERE song_artists.song_id IN ({placeholders})
             ORDER BY song_artists.song_id, song_artists.position",
            placeholders = placeholders(chunk.len())
        ))?;

        let mut rows = statement.query(params_from_iter(chunk))?;

        while let Some(row) = rows.next()? {
            artists.entry(row.get(0)?).or_default().push(row.get(1)?);
        }
    }

    Ok(artists)
}

/// 回填歌曲的艺术家列表。
pub(crate) fn attach_artists(connection: &Connection, songs: &mut [Song]) -> AppResult<()> {
    let song_ids = songs.iter().map(|song| song.id).collect::<Vec<_>>();

    let mut artists = artists_by_song_id(connection, &song_ids)?;

    for song in songs {
        song.artist = artists.remove(&song.id).unwrap_or_default();
    }

    Ok(())
}

/// 分页查询歌曲，最近入库的排在前面。
///
/// 可选按标题、艺术家、专辑关键词过滤；同时返回符合条件的总条数，便于前端计算页数。
pub fn find_page(
    connection: &Connection,
    keyword: Option<&str>,
    limit: i64,
    offset: i64,
) -> AppResult<(Vec<Song>, i64)> {
    let pattern = keyword.map(to_like_pattern);

    let total = connection.query_row(
        &format!("SELECT COUNT(*) FROM songs WHERE {KEYWORD_FILTER}"),
        params![pattern],
        |row| row.get(0),
    )?;

    let mut statement = connection.prepare(&format!(
        "SELECT {SONG_COLUMNS} FROM songs
         WHERE {KEYWORD_FILTER}
         ORDER BY id DESC
         LIMIT ?2 OFFSET ?3"
    ))?;

    let mut songs = statement
        .query_map(params![pattern, limit, offset], row_to_song)?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    attach_artists(connection, &mut songs)?;

    Ok((songs, total))
}

/// 查询全部歌曲（不分页），最近入库的排在前面。
pub fn find_all(connection: &Connection, keyword: Option<&str>) -> AppResult<Vec<Song>> {
    let pattern = keyword.map(to_like_pattern);

    let mut statement = connection.prepare(&format!(
        "SELECT {SONG_COLUMNS} FROM songs
         WHERE {KEYWORD_FILTER}
         ORDER BY id DESC"
    ))?;

    let mut songs = statement
        .query_map(params![pattern], row_to_song)?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    attach_artists(connection, &mut songs)?;

    Ok(songs)
}

/// 按完整专辑名查询全部歌曲。
pub fn find_by_album_name(connection: &Connection, name: &str) -> AppResult<Vec<Song>> {
    let mut statement = connection.prepare(&format!(
        "SELECT {SONG_COLUMNS} FROM songs \
         WHERE album IS NOT NULL AND trim(album) = trim(?1) \
         ORDER BY track_number, title COLLATE NOCASE, id"
    ))?;

    let mut songs = statement
        .query_map(params![name], row_to_song)?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    attach_artists(connection, &mut songs)?;

    Ok(songs)
}

/// 按所在目录查询全部歌曲。目录需与 `DIRECTORY_EXPR` 的结果一致（含结尾分隔符）。
pub fn find_by_directory(connection: &Connection, directory: &str) -> AppResult<Vec<Song>> {
    let mut statement = connection.prepare(&format!(
        "SELECT {SONG_COLUMNS} FROM songs \
         WHERE {DIRECTORY_EXPR} = ?1 \
         ORDER BY path COLLATE NOCASE"
    ))?;

    let mut songs = statement
        .query_map(params![directory], row_to_song)?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    attach_artists(connection, &mut songs)?;

    Ok(songs)
}

/// 按完整艺术家名查询歌曲。
pub fn find_by_artist_name(connection: &Connection, name: &str) -> AppResult<Vec<Song>> {
    let mut statement = connection.prepare(&format!(
        "SELECT {SONG_COLUMNS}
         FROM songs
         WHERE id IN (
            SELECT song_artists.song_id
            FROM song_artists
            INNER JOIN artists ON artists.id = song_artists.artist_id
            WHERE artists.name = trim(?1)
         )
         ORDER BY track_number, title COLLATE NOCASE, id"
    ))?;

    let mut songs = statement
        .query_map(params![name], row_to_song)?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    attach_artists(connection, &mut songs)?;

    Ok(songs)
}

/// 按 id 查询单曲。
pub fn find_by_id(connection: &Connection, id: i64) -> AppResult<Option<Song>> {
    let mut song = connection
        .query_row(
            &format!("SELECT {SONG_COLUMNS} FROM songs WHERE id = ?1"),
            params![id],
            row_to_song,
        )
        .optional()?;

    if let Some(song) = song.as_mut() {
        attach_artists(connection, std::slice::from_mut(song))?;
    }

    Ok(song)
}

/// 按文件路径查询增量扫描所需的信息。
pub fn find_file_state(connection: &Connection, path: &str) -> AppResult<Option<SongFileState>> {
    let state = connection
        .query_row(
            "SELECT file_size, file_modified_at, lyrics_path FROM songs WHERE path = ?1",
            params![path],
            |row| {
                Ok(SongFileState {
                    file_modified_at: row.get("file_modified_at")?,
                    file_size: row.get("file_size")?,
                    lyrics_path: row.get("lyrics_path")?,
                })
            },
        )
        .optional()?;

    Ok(state)
}

/// 按路径取歌曲 id，供写入关联表使用。
fn song_id_by_path(connection: &Connection, path: &str) -> AppResult<i64> {
    Ok(connection.query_row(
        "SELECT id FROM songs WHERE path = ?1",
        params![path],
        |row| row.get(0),
    )?)
}

/// 用给定艺术家覆盖歌曲的艺术家关联，保持列表顺序。
fn replace_artists(connection: &Connection, song_id: i64, artists: &[String]) -> AppResult<()> {
    connection.execute(
        "DELETE FROM song_artists WHERE song_id = ?1",
        params![song_id],
    )?;

    for (position, artist) in artists.iter().enumerate() {
        let name = artist.trim();

        if name.is_empty() {
            continue;
        }

        connection.execute(
            "INSERT OR IGNORE INTO artists (name) VALUES (?1)",
            params![name],
        )?;

        connection.execute(
            "INSERT OR IGNORE INTO song_artists (song_id, artist_id, position)
             SELECT ?1, id, ?2 FROM artists WHERE name = ?3",
            params![song_id, position as i64, name],
        )?;
    }

    Ok(())
}

/// 清理没有歌曲关联的艺术家，删除歌曲或修改标签后调用。
pub(crate) fn delete_orphan_artists(connection: &Connection) -> AppResult<()> {
    connection.execute(
        "DELETE FROM artists
         WHERE NOT EXISTS (
            SELECT 1 FROM song_artists WHERE song_artists.artist_id = artists.id
         )",
        [],
    )?;

    Ok(())
}

/// 新增或更新歌曲（以文件路径为唯一键）。
pub fn upsert(connection: &Connection, song: &NewSong, scan_id: &str) -> AppResult<()> {
    connection.execute(
        "INSERT INTO songs (
            folder_id, path, title, album,
            duration_ms, track_number, file_size, file_modified_at,
            cover_path, lyrics_path, bitrate, sample_rate, bit_depth,
            channels, quality, last_seen_scan_id
         ) VALUES (
            ?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8,
            ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16
         )
         ON CONFLICT(path) DO UPDATE SET
            folder_id = excluded.folder_id,
            title = excluded.title,
            album = excluded.album,
            duration_ms = excluded.duration_ms,
            track_number = excluded.track_number,
            file_size = excluded.file_size,
            file_modified_at = excluded.file_modified_at,
            cover_path = excluded.cover_path,
            lyrics_path = excluded.lyrics_path,
            bitrate = excluded.bitrate,
            sample_rate = excluded.sample_rate,
            bit_depth = excluded.bit_depth,
            channels = excluded.channels,
            quality = excluded.quality,
            last_seen_scan_id = excluded.last_seen_scan_id,
            updated_at = datetime('now')",
        params![
            song.folder_id,
            song.path,
            song.title,
            song.album,
            song.duration_ms,
            song.track_number,
            song.file_size,
            song.file_modified_at,
            song.cover_path,
            song.lyrics_path,
            song.bitrate,
            song.sample_rate,
            song.bit_depth,
            song.channels,
            song.quality,
            scan_id,
        ],
    )?;

    replace_artists(
        connection,
        song_id_by_path(connection, &song.path)?,
        &song.artist,
    )
}

/// 标签被改写后回写歌曲元数据。
///
/// 不改所属目录与扫描标记，避免影响增量扫描对文件是否存在的判断。
pub fn update_metadata(connection: &Connection, song: &NewSong) -> AppResult<()> {
    connection.execute(
        "UPDATE songs SET
            title = ?2,
            album = ?3,
            duration_ms = ?4,
            track_number = ?5,
            file_size = ?6,
            file_modified_at = ?7,
            cover_path = ?8,
            lyrics_path = ?9,
            bitrate = ?10,
            sample_rate = ?11,
            bit_depth = ?12,
            channels = ?13,
            quality = ?14,
            updated_at = datetime('now')
         WHERE path = ?1",
        params![
            song.path,
            song.title,
            song.album,
            song.duration_ms,
            song.track_number,
            song.file_size,
            song.file_modified_at,
            song.cover_path,
            song.lyrics_path,
            song.bitrate,
            song.sample_rate,
            song.bit_depth,
            song.channels,
            song.quality,
        ],
    )?;

    replace_artists(
        connection,
        song_id_by_path(connection, &song.path)?,
        &song.artist,
    )?;

    delete_orphan_artists(connection)
}

/// 标记歌曲在本次扫描中出现过。
pub fn mark_seen(
    connection: &Connection,
    path: &str,
    folder_id: i64,
    scan_id: &str,
) -> AppResult<()> {
    connection.execute(
        "UPDATE songs
         SET folder_id = ?1, last_seen_scan_id = ?2
         WHERE path = ?3",
        params![folder_id, scan_id, path],
    )?;

    Ok(())
}

/// 删除本次扫描中未出现的歌曲，返回删除数量。
pub fn delete_unseen(connection: &Connection, scan_id: &str) -> AppResult<usize> {
    let removed = connection.execute(
        "DELETE FROM songs
         WHERE last_seen_scan_id IS NULL OR last_seen_scan_id <> ?1",
        params![scan_id],
    )?;

    Ok(removed)
}

/// 把某个目录下的歌曲迁移到另一个目录（合并目录时使用）。
pub fn reassign_folder(
    connection: &Connection,
    from_folder_id: i64,
    to_folder_id: i64,
) -> AppResult<usize> {
    let moved = connection.execute(
        "UPDATE songs
         SET folder_id = ?1, updated_at = datetime('now')
         WHERE folder_id = ?2",
        params![to_folder_id, from_folder_id],
    )?;

    Ok(moved)
}
