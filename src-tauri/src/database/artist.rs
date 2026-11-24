use rusqlite::{Connection, params};

use crate::{error::AppResult, models::artist::Artist, utils::to_like_pattern};

/// 查询艺术家，可选按艺术家名搜索。
pub fn find_all(connection: &Connection, keyword: Option<&str>) -> AppResult<Vec<Artist>> {
    let pattern = keyword.map(to_like_pattern);
    let mut statement = connection.prepare(
        "SELECT
            artists.name,
            MIN(songs.cover_path) AS cover_path,
            COUNT(DISTINCT song_artists.song_id) AS song_count,
            COUNT(DISTINCT NULLIF(trim(songs.album), '')) AS album_count
         FROM artists
         INNER JOIN song_artists ON song_artists.artist_id = artists.id
         INNER JOIN songs ON songs.id = song_artists.song_id
         WHERE ?1 IS NULL OR artists.name LIKE ?1 ESCAPE '\\'
         GROUP BY artists.id
         ORDER BY artists.name COLLATE NOCASE",
    )?;

    let artists = statement
        .query_map(params![pattern], |row| {
            Ok(Artist {
                album_count: row.get("album_count")?,
                cover_path: row.get("cover_path")?,
                name: row.get("name")?,
                song_count: row.get("song_count")?,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;

    Ok(artists)
}
