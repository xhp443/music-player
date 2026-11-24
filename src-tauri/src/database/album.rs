use std::collections::HashMap;

use rusqlite::{Connection, params, params_from_iter};

use crate::{
    database::{IN_CLAUSE_CHUNK, placeholders},
    error::AppResult,
    models::album::Album,
    utils::to_like_pattern,
};

/// 查询专辑，可选按专辑名或艺术家搜索。
pub fn find_all(connection: &Connection, keyword: Option<&str>) -> AppResult<Vec<Album>> {
    let pattern = keyword.map(to_like_pattern);
    let mut statement = connection.prepare(
        "SELECT
            trim(album) AS name,
            MIN(cover_path) AS cover_path,
            COALESCE(SUM(duration_ms), 0) AS duration_ms,
            COUNT(*) AS song_count
         FROM songs
         WHERE album IS NOT NULL
            AND trim(album) <> ''
            AND (
                ?1 IS NULL
                OR trim(album) LIKE ?1 ESCAPE '\\'
                OR EXISTS (
                    SELECT 1
                    FROM song_artists
                    INNER JOIN artists ON artists.id = song_artists.artist_id
                    WHERE song_artists.song_id = songs.id
                        AND artists.name LIKE ?1 ESCAPE '\\'
                )
            )
         GROUP BY trim(album)
         ORDER BY name COLLATE NOCASE",
    )?;

    let mut albums = statement
        .query_map(params![pattern], |row| {
            Ok(Album {
                artist: Vec::new(),
                cover_path: row.get("cover_path")?,
                duration_ms: row.get("duration_ms")?,
                name: row.get("name")?,
                song_count: row.get("song_count")?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    let names = albums
        .iter()
        .map(|album| album.name.clone())
        .collect::<Vec<_>>();

    let mut artists = find_artists(connection, &names)?;

    for album in &mut albums {
        album.artist = artists.remove(&album.name).unwrap_or_default();
    }

    Ok(albums)
}

/// 按专辑名批量查询艺术家，保持名字排序。
fn find_artists(
    connection: &Connection,
    album_names: &[String],
) -> AppResult<HashMap<String, Vec<String>>> {
    let mut artists: HashMap<String, Vec<String>> = HashMap::new();

    for chunk in album_names.chunks(IN_CLAUSE_CHUNK) {
        let mut statement = connection.prepare(&format!(
            "SELECT DISTINCT trim(songs.album) AS album, artists.name
             FROM songs
             INNER JOIN song_artists ON song_artists.song_id = songs.id
             INNER JOIN artists ON artists.id = song_artists.artist_id
             WHERE songs.album IS NOT NULL
                AND trim(songs.album) <> ''
                AND trim(songs.album) IN ({placeholders})
             ORDER BY artists.name COLLATE NOCASE",
            placeholders = placeholders(chunk.len())
        ))?;

        let mut rows = statement.query(params_from_iter(chunk))?;

        while let Some(row) = rows.next()? {
            artists.entry(row.get(0)?).or_default().push(row.get(1)?);
        }
    }

    Ok(artists)
}
