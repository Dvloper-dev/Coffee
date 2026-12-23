use rusqlite::{params, Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::path::Path;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Track {
    pub id: i64,
    pub path: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub album_artist: String,
    pub genre: String,
    pub year: i64,
    pub track_no: i64,
    pub duration_ms: i64,
    pub bitrate: i64,
    pub sample_rate: i64,
    pub art_path: Option<String>,
    pub added_at: i64,
    pub play_count: i64,
    pub last_played_at: i64,
    pub favorite: bool,
    pub file_size: i64,
    pub modified_at: i64,
    pub source_url: Option<String>,
    pub cover_url: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Playlist {
    pub id: i64,
    pub name: String,
    pub created_at: i64,
    pub track_count: i64,
    pub duration_ms: i64,
    pub cover_path: Option<String>,
}

#[derive(Debug, Clone)]
pub struct TrackInput {
    pub path: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub album_artist: String,
    pub genre: String,
    pub year: i64,
    pub track_no: i64,
    pub duration_ms: i64,
    pub bitrate: i64,
    pub sample_rate: i64,
    pub art_path: Option<String>,
    pub file_size: i64,
    pub modified_at: i64,
    pub source_url: Option<String>,
}

pub fn open(path: &Path) -> Result<Connection, String> {
    let conn = Connection::open(path).map_err(|e| e.to_string())?;
    conn.pragma_update(None, "journal_mode", "WAL")
        .map_err(|e| e.to_string())?;
    conn.pragma_update(None, "synchronous", "NORMAL")
        .map_err(|e| e.to_string())?;
    conn.pragma_update(None, "foreign_keys", "ON")
        .map_err(|e| e.to_string())?;
    migrate(&conn)?;
    Ok(conn)
}

fn migrate(conn: &Connection) -> Result<(), String> {
    conn.execute_batch(
        "
        CREATE TABLE IF NOT EXISTS tracks (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            path TEXT NOT NULL UNIQUE,
            title TEXT NOT NULL DEFAULT '',
            artist TEXT NOT NULL DEFAULT '',
            album TEXT NOT NULL DEFAULT '',
            album_artist TEXT NOT NULL DEFAULT '',
            genre TEXT NOT NULL DEFAULT '',
            year INTEGER NOT NULL DEFAULT 0,
            track_no INTEGER NOT NULL DEFAULT 0,
            duration_ms INTEGER NOT NULL DEFAULT 0,
            bitrate INTEGER NOT NULL DEFAULT 0,
            sample_rate INTEGER NOT NULL DEFAULT 0,
            art_path TEXT,
            added_at INTEGER NOT NULL DEFAULT 0,
            play_count INTEGER NOT NULL DEFAULT 0,
            last_played_at INTEGER NOT NULL DEFAULT 0,
            favorite INTEGER NOT NULL DEFAULT 0,
            deleted INTEGER NOT NULL DEFAULT 0,
            file_size INTEGER NOT NULL DEFAULT 0,
            modified_at INTEGER NOT NULL DEFAULT 0
        );

        CREATE INDEX IF NOT EXISTS idx_tracks_deleted ON tracks(deleted);
        CREATE INDEX IF NOT EXISTS idx_tracks_artist ON tracks(artist);
        CREATE INDEX IF NOT EXISTS idx_tracks_album ON tracks(album);

        CREATE TABLE IF NOT EXISTS playlists (
            id INTEGER PRIMARY KEY AUTOINCREMENT,
            name TEXT NOT NULL,
            created_at INTEGER NOT NULL DEFAULT 0,
            cover_path TEXT
        );

        CREATE TABLE IF NOT EXISTS playlist_tracks (
            playlist_id INTEGER NOT NULL REFERENCES playlists(id) ON DELETE CASCADE,
            track_id INTEGER NOT NULL REFERENCES tracks(id) ON DELETE CASCADE,
            position INTEGER NOT NULL DEFAULT 0,
            PRIMARY KEY (playlist_id, track_id)
        );

        CREATE INDEX IF NOT EXISTS idx_playlist_tracks_order
            ON playlist_tracks(playlist_id, position);

        CREATE TABLE IF NOT EXISTS stream_plays (
            video_id TEXT PRIMARY KEY,
            title TEXT NOT NULL DEFAULT '',
            artist TEXT NOT NULL DEFAULT '',
            play_count INTEGER NOT NULL DEFAULT 0,
            last_played_at INTEGER NOT NULL DEFAULT 0
        );
        ",
    )
    .map_err(|e| e.to_string())?;

    if !column_exists(conn, "tracks", "source_url")? {
        conn.execute_batch(
            "
            ALTER TABLE tracks ADD COLUMN source_url TEXT;
            ALTER TABLE tracks ADD COLUMN cover_url TEXT;
            UPDATE tracks SET modified_at = 0;
            ",
        )
        .map_err(|e| e.to_string())?;
    }

    Ok(())
}

fn column_exists(conn: &Connection, table: &str, column: &str) -> Result<bool, String> {
    let mut stmt = conn
        .prepare(&format!("PRAGMA table_info({})", table))
        .map_err(|e| e.to_string())?;
    let names = stmt
        .query_map([], |row| row.get::<_, String>(1))
        .map_err(|e| e.to_string())?;
    for name in names {
        if name.map_err(|e| e.to_string())? == column {
            return Ok(true);
        }
    }
    Ok(false)
}

pub fn now() -> i64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0)
}

pub fn upsert_track(conn: &Connection, input: &TrackInput) -> Result<i64, String> {
    conn.execute(
        "INSERT INTO tracks (
            path, title, artist, album, album_artist, genre, year, track_no,
            duration_ms, bitrate, sample_rate, art_path, added_at, file_size, modified_at,
            source_url, deleted
         ) VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14, ?15, ?16, 0)
         ON CONFLICT(path) DO UPDATE SET
            title = excluded.title,
            artist = excluded.artist,
            album = excluded.album,
            album_artist = excluded.album_artist,
            genre = excluded.genre,
            year = excluded.year,
            track_no = excluded.track_no,
            duration_ms = excluded.duration_ms,
            bitrate = excluded.bitrate,
            sample_rate = excluded.sample_rate,
            art_path = excluded.art_path,
            file_size = excluded.file_size,
            modified_at = excluded.modified_at,
            cover_url = CASE
                WHEN tracks.source_url IS excluded.source_url THEN tracks.cover_url
                ELSE NULL
            END,
            source_url = excluded.source_url,
            deleted = 0",
        params![
            input.path,
            input.title,
            input.artist,
            input.album,
            input.album_artist,
            input.genre,
            input.year,
            input.track_no,
            input.duration_ms,
            input.bitrate,
            input.sample_rate,
            input.art_path,
            now(),
            input.file_size,
            input.modified_at,
            input.source_url,
        ],
    )
    .map_err(|e| e.to_string())?;

    conn.query_row(
        "SELECT id FROM tracks WHERE path = ?1",
        params![input.path],
        |row| row.get(0),
    )
    .map_err(|e| e.to_string())
}

fn row_to_track(row: &rusqlite::Row<'_>) -> rusqlite::Result<Track> {
    Ok(Track {
        id: row.get("id")?,
        path: row.get("path")?,
        title: row.get("title")?,
        artist: row.get("artist")?,
        album: row.get("album")?,
        album_artist: row.get("album_artist")?,
        genre: row.get("genre")?,
        year: row.get("year")?,
        track_no: row.get("track_no")?,
        duration_ms: row.get("duration_ms")?,
        bitrate: row.get("bitrate")?,
        sample_rate: row.get("sample_rate")?,
        art_path: row.get("art_path")?,
        added_at: row.get("added_at")?,
        play_count: row.get("play_count")?,
        last_played_at: row.get("last_played_at")?,
        favorite: row.get::<_, i64>("favorite")? != 0,
        file_size: row.get("file_size")?,
        modified_at: row.get("modified_at")?,
        source_url: row.get("source_url")?,
        cover_url: row.get("cover_url")?,
    })
}

pub fn set_cover_url(conn: &Connection, id: i64, url: &str) -> Result<(), String> {
    conn.execute(
        "UPDATE tracks SET cover_url = ?2 WHERE id = ?1",
        params![id, url],
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

const TRACK_COLUMNS: &str = "id, path, title, artist, album, album_artist, genre, year, track_no,
     duration_ms, bitrate, sample_rate, art_path, added_at, play_count, last_played_at,
     favorite, file_size, modified_at, source_url, cover_url";

pub fn list_tracks(conn: &Connection) -> Result<Vec<Track>, String> {
    let sql = format!(
        "SELECT {TRACK_COLUMNS} FROM tracks WHERE deleted = 0
         ORDER BY artist COLLATE NOCASE, album COLLATE NOCASE, track_no, title COLLATE NOCASE"
    );
    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], row_to_track)
        .map_err(|e| e.to_string())?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())
}

pub fn get_track(conn: &Connection, id: i64) -> Result<Option<Track>, String> {
    let sql = format!("SELECT {TRACK_COLUMNS} FROM tracks WHERE id = ?1");
    conn.query_row(&sql, params![id], row_to_track)
        .optional()
        .map_err(|e| e.to_string())
}

pub fn existing_paths(conn: &Connection) -> Result<Vec<(i64, String, i64)>, String> {
    let mut stmt = conn
        .prepare("SELECT id, path, modified_at FROM tracks WHERE deleted = 0")
        .map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map([], |row| Ok((row.get(0)?, row.get(1)?, row.get(2)?)))
        .map_err(|e| e.to_string())?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())
}

pub fn soft_delete(conn: &Connection, id: i64) -> Result<(), String> {
    conn.execute("UPDATE tracks SET deleted = 1 WHERE id = ?1", params![id])
        .map(|_| ())
        .map_err(|e| e.to_string())
}

pub fn purge(conn: &Connection, id: i64) -> Result<(), String> {
    conn.execute("DELETE FROM tracks WHERE id = ?1", params![id])
        .map(|_| ())
        .map_err(|e| e.to_string())
}

pub fn set_favorite(conn: &Connection, id: i64, value: bool) -> Result<(), String> {
    conn.execute(
        "UPDATE tracks SET favorite = ?2 WHERE id = ?1",
        params![id, if value { 1 } else { 0 }],
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

pub fn mark_played(conn: &Connection, id: i64) -> Result<(), String> {
    conn.execute(
        "UPDATE tracks SET play_count = play_count + 1, last_played_at = ?2 WHERE id = ?1",
        params![id, now()],
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

pub fn mark_stream_played(
    conn: &Connection,
    video_id: &str,
    title: &str,
    artist: &str,
) -> Result<(), String> {
    conn.execute(
        "INSERT INTO stream_plays (video_id, title, artist, play_count, last_played_at)
         VALUES (?1, ?2, ?3, 1, ?4)
         ON CONFLICT(video_id) DO UPDATE SET
             play_count = play_count + 1,
             last_played_at = excluded.last_played_at,
             title = excluded.title,
             artist = excluded.artist",
        params![video_id, title, artist, now()],
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

/// Artists the user plays most, from the library and from streamed songs.
pub fn taste_artists(conn: &Connection, limit: usize) -> Result<Vec<String>, String> {
    use std::collections::HashMap;

    let mut scores: HashMap<String, (String, i64)> = HashMap::new();

    let mut local = conn
        .prepare(
            "SELECT artist, SUM(play_count) AS plays FROM tracks
             WHERE deleted = 0 AND play_count > 0 AND artist != ''
             GROUP BY artist",
        )
        .map_err(|e| e.to_string())?;
    let rows = local
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })
        .map_err(|e| e.to_string())?;
    for row in rows {
        let (artist, plays) = row.map_err(|e| e.to_string())?;
        add_score(&mut scores, &artist, plays);
    }

    let mut streamed = conn
        .prepare(
            "SELECT artist, SUM(play_count) AS plays FROM stream_plays
             WHERE artist != '' GROUP BY artist",
        )
        .map_err(|e| e.to_string())?;
    let rows = streamed
        .query_map([], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, i64>(1)?))
        })
        .map_err(|e| e.to_string())?;
    for row in rows {
        let (artist, plays) = row.map_err(|e| e.to_string())?;
        add_score(&mut scores, &artist, plays);
    }

    let mut ranked: Vec<(String, i64)> = scores.into_values().collect();
    ranked.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    Ok(ranked
        .into_iter()
        .take(limit)
        .map(|(artist, _)| artist)
        .collect())
}

fn add_score(scores: &mut std::collections::HashMap<String, (String, i64)>, artist: &str, plays: i64) {
    let name = artist.trim();
    if name.is_empty() || plays <= 0 {
        return;
    }
    let entry = scores
        .entry(name.to_lowercase())
        .or_insert_with(|| (name.to_string(), 0));
    entry.1 += plays;
}

pub fn list_playlists(conn: &Connection) -> Result<Vec<Playlist>, String> {
    let mut stmt = conn
        .prepare(
            "SELECT p.id, p.name, p.created_at, p.cover_path,
                    COUNT(pt.track_id) AS track_count,
                    COALESCE(SUM(t.duration_ms), 0) AS duration_ms
             FROM playlists p
             LEFT JOIN playlist_tracks pt ON pt.playlist_id = p.id
             LEFT JOIN tracks t ON t.id = pt.track_id AND t.deleted = 0
             GROUP BY p.id
             ORDER BY p.created_at DESC",
        )
        .map_err(|e| e.to_string())?;

    let rows = stmt
        .query_map([], |row| {
            Ok(Playlist {
                id: row.get("id")?,
                name: row.get("name")?,
                created_at: row.get("created_at")?,
                cover_path: row.get("cover_path")?,
                track_count: row.get("track_count")?,
                duration_ms: row.get("duration_ms")?,
            })
        })
        .map_err(|e| e.to_string())?;

    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())
}

pub fn create_playlist(conn: &Connection, name: &str) -> Result<i64, String> {
    conn.execute(
        "INSERT INTO playlists (name, created_at) VALUES (?1, ?2)",
        params![name, now()],
    )
    .map_err(|e| e.to_string())?;
    Ok(conn.last_insert_rowid())
}

pub fn playlist_cover(conn: &Connection, id: i64) -> Result<Option<String>, String> {
    conn.query_row(
        "SELECT cover_path FROM playlists WHERE id = ?1",
        params![id],
        |row| row.get(0),
    )
    .optional()
    .map(Option::flatten)
    .map_err(|e| e.to_string())
}

pub fn set_playlist_cover(conn: &Connection, id: i64, cover: Option<&str>) -> Result<(), String> {
    conn.execute(
        "UPDATE playlists SET cover_path = ?2 WHERE id = ?1",
        params![id, cover],
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

pub fn rename_playlist(conn: &Connection, id: i64, name: &str) -> Result<(), String> {
    conn.execute(
        "UPDATE playlists SET name = ?2 WHERE id = ?1",
        params![id, name],
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

pub fn delete_playlist(conn: &Connection, id: i64) -> Result<(), String> {
    conn.execute("DELETE FROM playlists WHERE id = ?1", params![id])
        .map(|_| ())
        .map_err(|e| e.to_string())
}

pub fn playlist_tracks(conn: &Connection, playlist_id: i64) -> Result<Vec<Track>, String> {
    let sql = format!(
        "SELECT {} FROM tracks t
         JOIN playlist_tracks pt ON pt.track_id = t.id
         WHERE pt.playlist_id = ?1 AND t.deleted = 0
         ORDER BY pt.position",
        TRACK_COLUMNS
            .split(',')
            .map(|c| format!("t.{}", c.trim()))
            .collect::<Vec<_>>()
            .join(", ")
    );
    let mut stmt = conn.prepare(&sql).map_err(|e| e.to_string())?;
    let rows = stmt
        .query_map(params![playlist_id], row_to_track)
        .map_err(|e| e.to_string())?;
    rows.collect::<rusqlite::Result<Vec<_>>>()
        .map_err(|e| e.to_string())
}

pub fn add_to_playlist(conn: &Connection, playlist_id: i64, track_id: i64) -> Result<(), String> {
    let next: i64 = conn
        .query_row(
            "SELECT COALESCE(MAX(position), -1) + 1 FROM playlist_tracks WHERE playlist_id = ?1",
            params![playlist_id],
            |row| row.get(0),
        )
        .map_err(|e| e.to_string())?;

    conn.execute(
        "INSERT INTO playlist_tracks (playlist_id, track_id, position)
         VALUES (?1, ?2, ?3)
         ON CONFLICT(playlist_id, track_id) DO NOTHING",
        params![playlist_id, track_id, next],
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

pub fn remove_from_playlist(
    conn: &Connection,
    playlist_id: i64,
    track_id: i64,
) -> Result<(), String> {
    conn.execute(
        "DELETE FROM playlist_tracks WHERE playlist_id = ?1 AND track_id = ?2",
        params![playlist_id, track_id],
    )
    .map(|_| ())
    .map_err(|e| e.to_string())
}

