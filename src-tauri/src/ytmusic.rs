use crate::AppState;
use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};
use tauri::State;

const API: &str = "https://music.youtube.com/youtubei/v1";
const CLIENT_VERSION: &str = "1.20241127.01.00";
const USER_AGENT: &str = "Mozilla/5.0 (Windows NT 10.0; Win64; x64) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/126.0.0.0 Safari/537.36";
const VISION_AGENT: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 15_7_3) AppleWebKit/605.1.15 (KHTML, like Gecko) Version/26.0 Safari/605.1.15";
/// Audio links only answer requests that use the same client agent.
pub const STREAM_AGENT: &str = VISION_AGENT;
const VISION_CLIENT_VERSION: &str = "1.02";
const CACHE_TTL: Duration = Duration::from_secs(600);
const CACHE_LIMIT: usize = 64;
const SEED_LIMIT: usize = 5;

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct YtMusicStatus {
    pub library: bool,
    pub version: String,
    pub message: String,
}

fn client() -> &'static reqwest::Client {
    static CLIENT: OnceLock<reqwest::Client> = OnceLock::new();
    CLIENT.get_or_init(|| {
        reqwest::Client::builder()
            .connect_timeout(Duration::from_secs(6))
            .timeout(Duration::from_secs(20))
            .build()
            .unwrap_or_else(|_| reqwest::Client::new())
    })
}

fn cache() -> &'static Mutex<HashMap<String, (Instant, Value)>> {
    static CACHE: OnceLock<Mutex<HashMap<String, (Instant, Value)>>> = OnceLock::new();
    CACHE.get_or_init(|| Mutex::new(HashMap::new()))
}

fn cached(key: &str) -> Option<Value> {
    let mut entries = cache().lock().ok()?;
    match entries.get(key) {
        Some((at, value)) if at.elapsed() < CACHE_TTL => Some(value.clone()),
        Some(_) => {
            entries.remove(key);
            None
        }
        None => None,
    }
}

fn remember(key: String, value: Value) {
    let Ok(mut entries) = cache().lock() else {
        return;
    };
    if entries.len() >= CACHE_LIMIT {
        let oldest = entries
            .iter()
            .min_by_key(|(_, (at, _))| *at)
            .map(|(key, _)| key.clone());
        if let Some(oldest) = oldest {
            entries.remove(&oldest);
        }
    }
    entries.insert(key, (Instant::now(), value));
}

fn context() -> Value {
    json!({
        "client": {
            "clientName": "WEB_REMIX",
            "clientVersion": CLIENT_VERSION,
            "hl": "en",
            "gl": "US"
        }
    })
}

async fn post(endpoint: &str, body: Value) -> Result<Value, String> {
    let response = client()
        .post(format!("{API}/{endpoint}?prettyPrint=false"))
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .header("x-goog-api-format-version", "2")
        .header(reqwest::header::ORIGIN, "https://music.youtube.com")
        .header(reqwest::header::USER_AGENT, USER_AGENT)
        .body(body.to_string())
        .send()
        .await
        .map_err(|error| format!("YouTube Music did not answer: {error}"))?;

    let status = response.status();
    let text = response
        .text()
        .await
        .map_err(|error| error.to_string())?;

    if !status.is_success() {
        return Err(format!("YouTube Music returned {status}"));
    }

    serde_json::from_str(&text).map_err(|error| format!("YouTube Music sent unreadable data: {error}"))
}

async fn browse(browse_id: &str, playlist: bool) -> Result<Value, String> {
    let key = if playlist {
        format!("list:{browse_id}")
    } else {
        format!("browse:{browse_id}")
    };

    if let Some(hit) = cached(&key) {
        return Ok(hit);
    }

    let id = if playlist && !browse_id.starts_with("VL") {
        format!("VL{browse_id}")
    } else {
        browse_id.to_string()
    };

    let answer = post("browse", json!({ "context": context(), "browseId": id })).await?;
    remember(key, answer.clone());
    Ok(answer)
}

fn text(value: &Value) -> String {
    if let Some(simple) = value.get("simpleText").and_then(Value::as_str) {
        return simple.trim().to_string();
    }
    let mut out = String::new();
    if let Some(runs) = value.get("runs").and_then(Value::as_array) {
        for run in runs {
            if let Some(piece) = run.get("text").and_then(Value::as_str) {
                out.push_str(piece);
            }
        }
    }
    out.trim().to_string()
}

fn find<'a>(value: &'a Value, key: &str) -> Option<&'a Value> {
    match value {
        Value::Object(map) => {
            if let Some(found) = map.get(key) {
                return Some(found);
            }
            map.values().find_map(|child| find(child, key))
        }
        Value::Array(items) => items.iter().find_map(|child| find(child, key)),
        _ => None,
    }
}

fn collect<'a>(value: &'a Value, key: &str, out: &mut Vec<&'a Value>) {
    match value {
        Value::Object(map) => {
            for (name, child) in map {
                if name == key {
                    out.push(child);
                }
                collect(child, key, out);
            }
        }
        Value::Array(items) => {
            for child in items {
                collect(child, key, out);
            }
        }
        _ => {}
    }
}

fn all<'a>(value: &'a Value, key: &str) -> Vec<&'a Value> {
    let mut found = Vec::new();
    collect(value, key, &mut found);
    found
}

fn thumbnail(item: &Value) -> Option<String> {
    let holder = item.get("thumbnail").unwrap_or(item);
    let list = find(holder, "thumbnails")?.as_array()?;
    list.last()?.get("url")?.as_str().map(str::to_string)
}

fn parts(value: &Value) -> Vec<String> {
    let mut out = Vec::new();
    let mut current = String::new();

    fn push(current: &mut String, out: &mut Vec<String>) {
        let clean = current.trim().to_string();
        if !clean.is_empty() {
            out.push(clean);
        }
        current.clear();
    }

    if let Some(runs) = value.get("runs").and_then(Value::as_array) {
        for run in runs {
            let piece = run.get("text").and_then(Value::as_str).unwrap_or("");
            if piece.trim() == "•" || piece.trim() == "·" {
                push(&mut current, &mut out);
            } else {
                current.push_str(piece);
            }
        }
        push(&mut current, &mut out);
    } else {
        for piece in text(value).split(['•', '·']) {
            let clean = piece.trim();
            if !clean.is_empty() {
                out.push(clean.to_string());
            }
        }
    }

    out
}

fn seconds(value: &str) -> u32 {
    if !value.contains(':') {
        return 0;
    }
    let mut total = 0u32;
    for part in value.split(':') {
        let Ok(number) = part.trim().parse::<u32>() else {
            return 0;
        };
        total = total.saturating_mul(60).saturating_add(number);
    }
    total
}

fn kind_word(word: &str) -> Option<&'static str> {
    match word.trim().to_lowercase().as_str() {
        "song" | "songs" => Some("song"),
        "video" | "videos" => Some("video"),
        "album" | "albums" | "single" | "singles" | "ep" | "eps" => Some("album"),
        "artist" | "artists" | "profile" | "profiles" => Some("artist"),
        "playlist" | "playlists" | "community playlist" | "community playlists" => Some("playlist"),
        "podcast" | "podcasts" | "episode" | "episodes" => Some("episode"),
        _ => None,
    }
}

fn is_count(part: &str) -> bool {
    let lower = part.to_lowercase();
    lower.contains("views")
        || lower.contains("plays")
        || lower.contains("audience")
        || lower.contains("subscribers")
        || lower.contains("songs")
        || lower.contains("minute")
        || lower.contains("hour")
}

fn is_explicit(item: &Value) -> bool {
    if find(item, "isExplicit").and_then(Value::as_bool).unwrap_or(false) {
        return true;
    }
    all(item, "iconType")
        .iter()
        .any(|icon| icon.as_str() == Some("MUSIC_EXPLICIT_BADGE"))
}

fn is_year(part: &str) -> bool {
    part.len() == 4 && part.chars().all(|character| character.is_ascii_digit())
}

fn join(values: &[String]) -> String {
    values
        .iter()
        .filter(|value| !value.is_empty())
        .cloned()
        .collect::<Vec<_>>()
        .join(" · ")
}

fn filter_params(filter: &str) -> Option<&'static str> {
    match filter {
        "songs" => Some("EgWKAQIIAWoKEAkQBRAKEAMQBA%3D%3D"),
        "videos" => Some("EgWKAQIQAWoKEAkQChAFEAMQBA%3D%3D"),
        "albums" => Some("EgWKAQIYAWoKEAkQChAFEAMQBA%3D%3D"),
        "artists" => Some("EgWKAQIgAWoKEAkQChAFEAMQBA%3D%3D"),
        "playlists" => Some("EgWKAQIoAWoKEAkQChAFEAMQBA%3D%3D"),
        _ => None,
    }
}

fn filter_kind(filter: &str) -> Option<&'static str> {
    match filter {
        "songs" => Some("song"),
        "videos" => Some("video"),
        "albums" => Some("album"),
        "artists" => Some("artist"),
        "playlists" => Some("playlist"),
        _ => None,
    }
}

fn row(item: &Value, hint: Option<&str>, fallback_artist: &str) -> Option<Value> {
    let columns = item.get("flexColumns")?.as_array()?;
    let mut title = String::new();
    let mut pieces: Vec<String> = Vec::new();

    for (index, column) in columns.iter().enumerate() {
        let holder = column.get("musicResponsiveListItemFlexColumnRenderer")?;
        let value = holder.get("text").cloned().unwrap_or(Value::Null);
        if index == 0 {
            title = text(&value);
        } else {
            pieces.extend(parts(&value));
        }
    }

    if title.is_empty() {
        title = "Unknown".to_string();
    }

    let mut kind = hint.map(str::to_string);
    if let Some(first) = pieces.first() {
        let word = kind_word(first);
        if kind.is_none() {
            kind = word.map(str::to_string);
        }
        if word.is_some() {
            pieces.remove(0);
        }
    }
    let kind = kind.unwrap_or_else(|| "song".to_string());

    let mut artist = String::new();
    let mut album = String::new();
    let mut year = String::new();
    let mut duration = 0u32;

    for piece in &pieces {
        let clock = seconds(piece);
        if duration == 0 && clock > 0 {
            duration = clock;
        } else if year.is_empty() && is_year(piece) {
            year = piece.clone();
        } else if is_count(piece) {
            continue;
        } else if artist.is_empty() {
            artist = piece.clone();
        } else if album.is_empty() {
            album = piece.clone();
        }
    }

    if artist.is_empty() && !fallback_artist.is_empty() {
        artist = fallback_artist.to_string();
    }

    if duration == 0 {
        if let Some(fixed) = item
            .get("fixedColumns")
            .and_then(Value::as_array)
            .and_then(|columns| columns.first())
        {
            let value = fixed
                .get("musicResponsiveListItemFixedColumnRenderer")
                .and_then(|holder| holder.get("text"))
                .unwrap_or(&Value::Null);
            duration = seconds(&text(value));
        }
    }

    let video_id = find(item, "watchEndpoint")
        .and_then(|endpoint| endpoint.get("videoId"))
        .and_then(Value::as_str)
        .map(str::to_string);
    let browse_id = find(item, "browseEndpoint")
        .and_then(|endpoint| endpoint.get("browseId"))
        .and_then(Value::as_str)
        .map(str::to_string);
    let playlist_id = if kind == "playlist" {
        find(item, "watchPlaylistEndpoint")
            .and_then(|endpoint| endpoint.get("playlistId"))
            .and_then(Value::as_str)
            .map(str::to_string)
            .or_else(|| {
                browse_id
                    .as_deref()
                    .filter(|id| id.starts_with("VL"))
                    .map(|id| id[2..].to_string())
            })
    } else {
        None
    };

    let subtitle = if kind == "artist" {
        "Artist".to_string()
    } else {
        join(&[artist.clone(), album.clone(), year.clone()])
    };

    Some(json!({
        "kind": kind,
        "title": title,
        "subtitle": subtitle,
        "thumbnail": thumbnail(item),
        "browseId": browse_id,
        "playlistId": playlist_id,
        "videoId": video_id,
        "year": if year.is_empty() { Value::Null } else { json!(year) },
        "durationSeconds": duration,
        "artist": artist,
        "album": album,
        "explicit": is_explicit(item),
    }))
}

async fn search(query: &str, filter: Option<&str>, limit: usize) -> Result<Vec<Value>, String> {
    let key = format!(
        "search:{}:{}",
        filter.unwrap_or("all"),
        query.trim().to_lowercase()
    );
    let answer = match cached(&key) {
        Some(hit) => hit,
        None => {
            let mut body = json!({ "context": context(), "query": query });
            if let Some(params) = filter.and_then(filter_params) {
                body["params"] = json!(params);
            }
            let fresh = post("search", body).await?;
            remember(key, fresh.clone());
            fresh
        }
    };

    let hint = filter.and_then(filter_kind);
    let empty = Vec::new();
    let mut entries: Vec<Value> = Vec::new();

    if let Some(card) = find(&answer, "musicCardShelfRenderer").and_then(card_entry) {
        entries.push(card);
    }

    for shelf in all(&answer, "musicShelfRenderer") {
        let title = shelf.get("title").unwrap_or(&Value::Null);
        let shelf_kind = hint.or_else(|| kind_word(&text(title)));
        let contents = shelf.get("contents").and_then(Value::as_array).unwrap_or(&empty);
        for content in contents {
            if let Some(item) = content.get("musicResponsiveListItemRenderer") {
                if let Some(entry) = row(item, shelf_kind, "") {
                    entries.push(entry);
                }
            }
        }
    }

    if filter.is_none() {
        for section in all(&answer, "itemSectionRenderer") {
            let contents = section.get("contents").and_then(Value::as_array).unwrap_or(&empty);
            for content in contents {
                if let Some(item) = content.get("musicResponsiveListItemRenderer") {
                    if let Some(entry) = row(item, None, "") {
                        entries.push(entry);
                    }
                }
            }
        }
    }

    let mut seen = std::collections::HashSet::new();
    entries.retain(|entry| {
        let id = entry
            .get("videoId")
            .or_else(|| entry.get("browseId"))
            .or_else(|| entry.get("playlistId"))
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_string();
        id.is_empty() || seen.insert(id)
    });
    entries.truncate(limit);
    Ok(entries)
}

fn card_entry(card: &Value) -> Option<Value> {
    let title = text(card.get("title").unwrap_or(&Value::Null));
    if title.is_empty() {
        return None;
    }

    let pieces = parts(card.get("subtitle").unwrap_or(&Value::Null));
    let kind = pieces
        .first()
        .and_then(|piece| kind_word(piece))
        .unwrap_or("song")
        .to_string();
    let details: Vec<String> = pieces
        .iter()
        .skip(1)
        .filter(|piece| !is_count(piece))
        .cloned()
        .collect();

    let browse_id = find(card, "browseEndpoint")
        .and_then(|endpoint| endpoint.get("browseId"))
        .and_then(Value::as_str)
        .map(str::to_string);
    let video_id = if kind == "artist" {
        None
    } else {
        find(card, "watchEndpoint")
            .and_then(|endpoint| endpoint.get("videoId"))
            .and_then(Value::as_str)
            .map(str::to_string)
    };

    if kind == "artist" && browse_id.is_none() {
        return None;
    }

    let playlist_id = if kind == "playlist" {
        find(card, "watchPlaylistEndpoint")
            .and_then(|endpoint| endpoint.get("playlistId"))
            .and_then(Value::as_str)
            .map(str::to_string)
    } else {
        None
    };
    let artist = if kind == "artist" {
        title.clone()
    } else {
        details.first().cloned().unwrap_or_default()
    };
    let album = details.get(1).cloned().unwrap_or_default();
    let year = details
        .iter()
        .find(|piece| is_year(piece))
        .cloned()
        .unwrap_or_default();

    Some(json!({
        "kind": kind,
        "title": title,
        "subtitle": if kind == "artist" { "Artist".to_string() } else { join(&[artist.clone(), album.clone(), year.clone()]) },
        "thumbnail": thumbnail(card),
        "browseId": browse_id,
        "playlistId": playlist_id,
        "videoId": video_id,
        "year": if year.is_empty() { Value::Null } else { json!(year) },
        "durationSeconds": 0,
        "artist": artist,
        "album": album,
        "explicit": is_explicit(card),
    }))
}

fn detail_tracks(answer: &Value, hint: &str, artist: &str, limit: usize) -> Vec<Value> {
    let shelf = find(answer, "musicPlaylistShelfRenderer").or_else(|| find(answer, "musicShelfRenderer"));
    let Some(shelf) = shelf else {
        return Vec::new();
    };
    let empty = Vec::new();
    let contents = shelf.get("contents").and_then(Value::as_array).unwrap_or(&empty);
    let mut tracks = Vec::new();

    for content in contents.iter().take(limit) {
        let Some(item) = content.get("musicResponsiveListItemRenderer") else {
            continue;
        };
        let Some(entry) = row(item, Some(hint), artist) else {
            continue;
        };
        if entry["videoId"].is_null() {
            continue;
        }
        tracks.push(json!({
            "index": tracks.len() + 1,
            "title": entry["title"],
            "artist": entry["artist"],
            "album": entry["album"],
            "durationSeconds": entry["durationSeconds"],
            "videoId": entry["videoId"],
            "thumbnail": entry["thumbnail"],
            "explicit": entry["explicit"],
        }));
    }

    tracks
}

fn two_row(item: &Value) -> Option<Value> {
    let title = text(item.get("title").unwrap_or(&Value::Null));
    if title.is_empty() {
        return None;
    }
    let pieces = parts(item.get("subtitle").unwrap_or(&Value::Null));
    let year = pieces
        .iter()
        .find(|piece| is_year(piece))
        .cloned()
        .unwrap_or_default();
    let browse_id = find(item, "browseEndpoint")
        .and_then(|endpoint| endpoint.get("browseId"))
        .and_then(Value::as_str)
        .map(str::to_string);
    let playlist_id = find(item, "watchPlaylistEndpoint")
        .and_then(|endpoint| endpoint.get("playlistId"))
        .and_then(Value::as_str)
        .map(str::to_string)
        .or_else(|| {
            browse_id
                .as_deref()
                .filter(|id| id.starts_with("VL"))
                .map(|id| id[2..].to_string())
        });

    Some(json!({
        "kind": "album",
        "title": title,
        "subtitle": join(&[pieces.first().cloned().unwrap_or_default(), year.clone()]),
        "thumbnail": thumbnail(item),
        "browseId": browse_id,
        "playlistId": playlist_id,
        "videoId": Value::Null,
        "year": if year.is_empty() { Value::Null } else { json!(year) },
        "durationSeconds": 0,
        "artist": "",
        "album": "",
        "explicit": is_explicit(item),
    }))
}

async fn album(browse_id: &str) -> Result<Value, String> {
    let answer = browse(browse_id, false).await?;
    let empty = Value::Null;
    let header = find(&answer, "musicResponsiveHeaderRenderer").unwrap_or(&empty);
    let artist = text(header.get("straplineTextOne").unwrap_or(&Value::Null));
    let pieces = parts(header.get("subtitle").unwrap_or(&Value::Null));
    let year = pieces
        .iter()
        .find(|piece| is_year(piece))
        .cloned()
        .unwrap_or_default();
    let tracks = detail_tracks(&answer, "song", &artist, 200);
    let playlist_id = find(&answer, "watchPlaylistEndpoint")
        .and_then(|endpoint| endpoint.get("playlistId"))
        .and_then(Value::as_str)
        .map(str::to_string);

    Ok(json!({
        "kind": "album",
        "title": text(header.get("title").unwrap_or(&Value::Null)),
        "subtitle": join(&[
            artist,
            year.clone(),
            format!("{} tracks", tracks.len()),
        ]),
        "thumbnail": thumbnail(header).or_else(|| thumbnail(&answer)),
        "playlistId": playlist_id,
        "tracks": tracks,
        "albums": [],
    }))
}

async fn playlist(playlist_id: &str) -> Result<Value, String> {
    let answer = browse(playlist_id, true).await?;
    let empty = Value::Null;
    let header = find(&answer, "musicResponsiveHeaderRenderer")
        .or_else(|| find(&answer, "musicDetailHeaderRenderer"))
        .unwrap_or(&empty);
    let author = text(header.get("straplineTextOne").unwrap_or(&Value::Null));
    let tracks = detail_tracks(&answer, "song", "", 200);

    Ok(json!({
        "kind": "playlist",
        "title": text(header.get("title").unwrap_or(&Value::Null)),
        "subtitle": join(&[author, format!("{} tracks", tracks.len())]),
        "thumbnail": thumbnail(header).or_else(|| thumbnail(&answer)),
        "playlistId": playlist_id.trim_start_matches("VL"),
        "tracks": tracks,
        "albums": [],
    }))
}

async fn artist(browse_id: &str) -> Result<Value, String> {
    let answer = browse(browse_id, false).await?;
    let empty = Value::Null;
    let header = find(&answer, "musicImmersiveHeaderRenderer")
        .or_else(|| find(&answer, "musicVisualHeaderRenderer"))
        .or_else(|| find(&answer, "musicResponsiveHeaderRenderer"))
        .unwrap_or(&empty);
    let name = text(header.get("title").unwrap_or(&Value::Null));
    let tracks = detail_tracks(&answer, "song", &name, 50);
    let mut albums = Vec::new();
    let empty_list = Vec::new();

    for carousel in all(&answer, "musicCarouselShelfRenderer") {
        let title = carousel
            .get("header")
            .and_then(|header| find(header, "title"))
            .map(text)
            .unwrap_or_default()
            .to_lowercase();
        if !title.contains("album") && !title.contains("single") && !title.contains("ep") {
            continue;
        }
        let contents = carousel
            .get("contents")
            .and_then(Value::as_array)
            .unwrap_or(&empty_list);
        for content in contents {
            if let Some(item) = content.get("musicTwoRowItemRenderer").and_then(two_row) {
                albums.push(item);
            }
        }
    }

    Ok(json!({
        "kind": "artist",
        "title": name,
        "subtitle": "Artist",
        "thumbnail": thumbnail(header).or_else(|| thumbnail(&answer)),
        "playlistId": Value::Null,
        "tracks": tracks,
        "albums": albums,
    }))
}

async fn video_alt(video_id: &str, title: &str, artist: &str) -> Result<Value, String> {
    if title.trim().is_empty() {
        return Ok(json!({ "videoId": Value::Null }));
    }
    let query = format!("{} {}", title.trim(), artist.trim());
    let candidates = search(query.trim(), Some("videos"), 12).await?;
    let wanted = normalise(title);
    let first_artist = artist
        .split(',')
        .next()
        .unwrap_or("")
        .trim()
        .to_lowercase();

    let mut loose: Option<Value> = None;
    for entry in candidates {
        let other = entry.get("videoId").and_then(Value::as_str).unwrap_or("");
        if other.is_empty() || other == video_id {
            continue;
        }
        let name = normalise(entry.get("title").and_then(Value::as_str).unwrap_or(""));
        let found_artist = entry
            .get("artist")
            .and_then(Value::as_str)
            .unwrap_or("")
            .to_lowercase();
        if wanted.is_empty() || !name.contains(&wanted) {
            continue;
        }
        let same_artist = !first_artist.is_empty() && found_artist.contains(&first_artist);
        if name == wanted && same_artist {
            return Ok(json!({
                "videoId": other,
                "title": entry.get("title"),
                "durationSeconds": entry.get("durationSeconds"),
            }));
        }
        if same_artist && loose.is_none() {
            loose = Some(entry);
        }
    }

    Ok(match loose {
        Some(entry) => json!({
            "videoId": entry.get("videoId"),
            "title": entry.get("title"),
            "durationSeconds": entry.get("durationSeconds"),
        }),
        None => json!({ "videoId": Value::Null }),
    })
}

fn normalise(value: &str) -> String {
    let mut out = String::new();
    let mut depth = 0u8;
    for character in value.chars() {
        match character {
            '(' | '[' => depth = depth.saturating_add(1),
            ')' | ']' => depth = depth.saturating_sub(1),
            _ if depth == 0 => out.push(character.to_lowercase().next().unwrap_or(character)),
            _ => {}
        }
    }
    let cleaned = out.replace("official", " ").replace("video", " ").replace("audio", " ");
    cleaned
        .chars()
        .map(|character| if character.is_alphanumeric() { character } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

async fn visitor_data() -> String {
    static VISITOR: OnceLock<Mutex<Option<String>>> = OnceLock::new();
    let store = VISITOR.get_or_init(|| Mutex::new(None));

    if let Ok(guard) = store.lock() {
        if let Some(value) = guard.as_ref() {
            return value.clone();
        }
    }

    let Ok(response) = client()
        .get("https://music.youtube.com/")
        .header(reqwest::header::USER_AGENT, VISION_AGENT)
        .send()
        .await
    else {
        return String::new();
    };
    let Ok(html) = response.text().await else {
        return String::new();
    };

    for marker in ["\"VISITOR_DATA\":\"", "\"visitorData\":\""] {
        if let Some(start) = html.find(marker) {
            let rest = &html[start + marker.len()..];
            if let Some(end) = rest.find('"') {
                let value = rest[..end].to_string();
                if let Ok(mut guard) = store.lock() {
                    *guard = Some(value.clone());
                }
                return value;
            }
        }
    }

    String::new()
}

async fn stream(video_id: &str) -> Result<String, String> {
    let visitor = visitor_data().await;
    let mut context = json!({
        "client": {
            "clientName": "VISIONOS",
            "clientVersion": VISION_CLIENT_VERSION,
            "deviceMake": "Apple",
            "deviceModel": "RealityDevice17,1",
            "osName": "visionOS",
            "osVersion": "26.5.23O471",
            "hl": "en",
            "gl": "US"
        }
    });
    if !visitor.is_empty() {
        context["client"]["visitorData"] = json!(visitor);
    }

    let body = json!({
        "context": context,
        "videoId": video_id,
        "contentCheckOk": true,
        "racyCheckOk": true
    });

    let mut request = client()
        .post("https://www.youtube.com/youtubei/v1/player?prettyPrint=false")
        .header(reqwest::header::CONTENT_TYPE, "application/json")
        .header(reqwest::header::USER_AGENT, VISION_AGENT)
        .header("x-goog-api-format-version", "2")
        .header("x-youtube-client-name", "101")
        .header("x-youtube-client-version", VISION_CLIENT_VERSION)
        .header("origin", "https://music.youtube.com");
    if !visitor.is_empty() {
        request = request.header("x-goog-visitor-id", visitor.as_str());
    }

    let response = request
        .body(body.to_string())
        .send()
        .await
        .map_err(|error| format!("YouTube did not answer: {error}"))?;

    let status = response.status();
    let text = response.text().await.map_err(|error| error.to_string())?;
    if !status.is_success() {
        return Err(format!("YouTube returned {status}"));
    }

    let answer: Value =
        serde_json::from_str(&text).map_err(|error| format!("YouTube sent unreadable data: {error}"))?;

    let playable = answer
        .get("playabilityStatus")
        .and_then(|status| status.get("status"))
        .and_then(Value::as_str)
        .unwrap_or("");
    if playable != "OK" {
        let reason = answer
            .get("playabilityStatus")
            .and_then(|status| status.get("reason"))
            .and_then(Value::as_str)
            .unwrap_or("this song cannot be played");
        return Err(reason.to_string());
    }

    let mut formats: Vec<&Value> = Vec::new();
    if let Some(data) = answer.get("streamingData") {
        for key in ["adaptiveFormats", "formats"] {
            if let Some(list) = data.get(key).and_then(Value::as_array) {
                formats.extend(list);
            }
        }
    }

    let mut best: Option<(&Value, u64)> = None;
    for format in formats {
        let mime = format.get("mimeType").and_then(Value::as_str).unwrap_or("");
        let link = format.get("url").and_then(Value::as_str).unwrap_or("");
        if !mime.starts_with("audio/") || link.is_empty() {
            continue;
        }
        let bitrate = format.get("bitrate").and_then(Value::as_u64).unwrap_or(0);
        if best.map(|(_, current)| bitrate > current).unwrap_or(true) {
            best = Some((format, bitrate));
        }
    }

    best.and_then(|(format, _)| format.get("url").and_then(Value::as_str))
        .map(str::to_string)
        .ok_or_else(|| "no audio link for this song".to_string())
}

pub async fn stream_link(video_id: &str) -> Result<String, String> {
    stream(video_id).await
}

async fn recommend(seeds: Vec<String>) -> Result<Value, String> {
    if seeds.is_empty() {
        return Ok(json!({ "seeds": [], "rows": [] }));
    }

    let mut handles = Vec::new();
    for seed in seeds.iter().take(SEED_LIMIT).cloned() {
        handles.push(tauri::async_runtime::spawn(async move {
            (seed.clone(), search(&seed, Some("songs"), 16).await.unwrap_or_default())
        }));
    }

    let mut rows = Vec::new();
    let mut seen: std::collections::HashSet<String> = std::collections::HashSet::new();

    for handle in handles {
        let Ok((seed, entries)) = handle.await else {
            continue;
        };
        let wanted = seed.to_lowercase();
        let mut picked = Vec::new();
        for entry in entries {
            let artist = entry
                .get("artist")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_lowercase();
            if !artist.contains(&wanted) {
                continue;
            }
            let id = entry
                .get("videoId")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_string();
            if id.is_empty() || !seen.insert(id) {
                continue;
            }
            picked.push(entry);
            if picked.len() >= 6 {
                break;
            }
        }

        if picked.is_empty() {
            continue;
        }

        rows.push(json!({
            "title": format!("More like {seed}"),
            "subtitle": format!("Because you listen to {seed}"),
            "items": picked,
        }));
    }

    if rows.is_empty() {
        return Ok(json!({ "seeds": seeds, "rows": [] }));
    }

    let mut items: Vec<Value> = Vec::new();
    for row in &rows {
        if let Some(list) = row.get("items").and_then(Value::as_array) {
            for item in list.iter().take(2) {
                if items.len() < 12 {
                    items.push(item.clone());
                }
            }
        }
    }

    let mut all_rows = vec![json!({
        "title": "Made for you",
        "subtitle": "Picked from the artists you play most",
        "items": items,
    })];
    all_rows.extend(rows);
    all_rows.truncate(4);

    Ok(json!({ "seeds": seeds, "rows": all_rows }))
}

#[tauri::command]
pub async fn ytmusic_status() -> Result<YtMusicStatus, String> {
    Ok(YtMusicStatus {
        library: true,
        version: String::new(),
        message: String::new(),
    })
}

#[tauri::command]
pub async fn ytmusic_search(
    query: String,
    filter: Option<String>,
    limit: Option<u32>,
) -> Result<Value, String> {
    if query.trim().is_empty() {
        return Err("type something to search for".to_string());
    }
    let filter = filter.filter(|value| !value.is_empty() && value != "all");
    let limit = limit.unwrap_or(24).clamp(1, 50) as usize;
    let results = search(&query, filter.as_deref(), limit).await?;
    Ok(json!({ "results": results }))
}

#[tauri::command]
pub async fn ytmusic_album(browse_id: String) -> Result<Value, String> {
    album(&browse_id).await
}

#[tauri::command]
pub async fn ytmusic_playlist(playlist_id: String) -> Result<Value, String> {
    playlist(&playlist_id).await
}

#[tauri::command]
pub async fn ytmusic_artist(browse_id: String) -> Result<Value, String> {
    artist(&browse_id).await
}

#[tauri::command]
pub async fn ytmusic_video_alt(
    video_id: String,
    title: String,
    artist: String,
) -> Result<Value, String> {
    video_alt(&video_id, &title, &artist).await
}

#[tauri::command]
pub async fn ytmusic_recommendations(state: State<'_, AppState>) -> Result<Value, String> {
    let seeds = {
        let conn = state.db.lock().map_err(|_| "database busy".to_string())?;
        crate::db::taste_artists(&conn, 5)?
    };

    if seeds.is_empty() {
        return Ok(json!({ "seeds": [], "rows": [] }));
    }

    recommend(seeds).await
}
