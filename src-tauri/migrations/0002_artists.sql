-- 艺术家独立成表，歌曲与艺术家多对多，名字允许出现任意字符
CREATE TABLE
    IF NOT EXISTS artists (
        id INTEGER PRIMARY KEY AUTOINCREMENT,
        name TEXT NOT NULL COLLATE NOCASE UNIQUE,
        created_at TEXT NOT NULL DEFAULT (datetime ('now')),
        updated_at TEXT NOT NULL DEFAULT (datetime ('now'))
    );

-- position 保留歌曲内的艺术家顺序
CREATE TABLE
    IF NOT EXISTS song_artists (
        song_id INTEGER NOT NULL REFERENCES songs (id) ON DELETE CASCADE,
        artist_id INTEGER NOT NULL REFERENCES artists (id) ON DELETE CASCADE,
        position INTEGER NOT NULL,
        PRIMARY KEY (song_id, artist_id)
    );

CREATE INDEX IF NOT EXISTS idx_song_artists_artist_id ON song_artists (artist_id);

-- 艺术家不再存在歌曲表里
DROP INDEX IF EXISTS idx_songs_artist;

ALTER TABLE songs
DROP COLUMN artist;

-- 直接清空歌曲相关数据，由下一次扫描按新结构完整重建。
DELETE FROM song_play_stats;

DELETE FROM playlist_items;

DELETE FROM songs;

UPDATE player_state
SET
    current_song_id = NULL
WHERE
    id = 1;
