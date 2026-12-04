use crate::db::{self, TrackInput};
use lofty::file::{AudioFile, TaggedFileExt};
use lofty::picture::MimeType;
use lofty::probe::Probe;
use lofty::tag::{Accessor, ItemKey};
use rusqlite::Connection;
use serde::Serialize;
use std::collections::hash_map::DefaultHasher;
use std::collections::HashSet;
use std::hash::{Hash, Hasher};
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

pub const AUDIO_EXTENSIONS: &[&str] = &[
    "mp3", "flac", "wav", "ogg", "opus", "m4a", "aac", "wma", "aiff", "aif", "alac", "mp4",
];

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanReport {
    pub scanned: usize,
    pub added: usize,
    pub updated: usize,
    pub removed: usize,
    pub skipped: usize,
    pub duration_ms: u128,
}

fn is_audio(path: &Path) -> bool {
    path.extension()
        .and_then(|e| e.to_str())
        .map(|e| AUDIO_EXTENSIONS.contains(&e.to_ascii_lowercase().as_str()))
        .unwrap_or(false)
}

fn hash_path(path: &str) -> String {
    let mut hasher = DefaultHasher::new();
    path.hash(&mut hasher);
    format!("{:016x}", hasher.finish())
}

fn picture_extension(mime: Option<&MimeType>) -> &'static str {
    match mime {
        Some(MimeType::Png) => "png",
        Some(MimeType::Jpeg) => "jpg",
        Some(MimeType::Gif) => "gif",
        Some(MimeType::Bmp) => "bmp",
        Some(MimeType::Tiff) => "tiff",
        _ => "jpg",
    }
}

fn stem_title(path: &Path) -> String {
    path.file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "Unknown".to_string())
}

fn first_youtube_url(text: &str) -> Option<String> {
    text.split_whitespace()
        .map(|word| word.trim_matches(|c: char| c == '"' || c == '\'' || c == '<' || c == '>'))
        .find(|word| {
            word.starts_with("http")
                && (word.contains("youtube.com/watch") || word.contains("youtu.be/"))
        })
        .map(|word| word.to_string())
}

fn source_url(tag: &lofty::tag::Tag) -> Option<String> {
    if let Some(comment) = tag.comment() {
        if let Some(url) = first_youtube_url(&comment) {
            return Some(url);
        }
    }

    let texts: Vec<&str> = tag.items().filter_map(|item| item.value().text()).collect();

    texts
        .iter()
        .filter(|text| !text.trim().contains(char::is_whitespace))
        .find_map(|text| first_youtube_url(text))
        .or_else(|| texts.iter().find_map(|text| first_youtube_url(text)))
}

pub fn youtube_id(url: &str) -> Option<String> {
    let valid = |id: &str| {
        id.len() == 11
            && id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
    };

    let candidate = if let Some(index) = url.find("v=") {
        &url[index + 2..]
    } else if let Some(index) = url.find("youtu.be/") {
        &url[index + 9..]
    } else if let Some(index) = url.find("/shorts/") {
        &url[index + 8..]
    } else {
        &url[url.find("/embed/")? + 7..]
    };

    let id: String = candidate.chars().take(11).collect();
    valid(&id).then_some(id)
}

fn read_metadata(path: &Path, art_dir: &Path) -> Option<TrackInput> {
    let meta = std::fs::metadata(path).ok()?;
    let modified_at = meta
        .modified()
        .ok()
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis() as i64)
        .unwrap_or(0);

    let path_text = path.to_string_lossy().to_string();
    let tagged = Probe::open(path).ok()?.read().ok()?;
    let properties = tagged.properties();

    let duration_ms = properties.duration().as_millis() as i64;
    let bitrate = properties.audio_bitrate().unwrap_or(0) as i64;
    let sample_rate = properties.sample_rate().unwrap_or(0) as i64;

    let tag = tagged.primary_tag().or_else(|| tagged.first_tag());

    let mut input = TrackInput {
        title: stem_title(path),
        artist: String::new(),
        album: String::new(),
        album_artist: String::new(),
        genre: String::new(),
        year: 0,
        track_no: 0,
        duration_ms,
        bitrate,
        sample_rate,
        art_path: None,
        file_size: meta.len() as i64,
        modified_at,
        path: path_text.clone(),
        source_url: None,
    };

    if let Some(tag) = tag {
        if let Some(value) = tag.title() {
            let trimmed = value.trim();
            if !trimmed.is_empty() {
                input.title = trimmed.to_string();
            }
        }
        input.artist = tag.artist().map(|v| v.trim().to_string()).unwrap_or_default();
        input.album = tag.album().map(|v| v.trim().to_string()).unwrap_or_default();
        input.genre = tag.genre().map(|v| v.trim().to_string()).unwrap_or_default();
        input.year = tag.year().unwrap_or(0) as i64;
        input.track_no = tag.track().unwrap_or(0) as i64;
        input.album_artist = tag
            .get_string(&ItemKey::AlbumArtist)
            .map(|v| v.trim().to_string())
            .unwrap_or_default();
        input.source_url = source_url(tag);

        if let Some(picture) = tag.pictures().first() {
            let extension = picture_extension(picture.mime_type());
            let target = art_dir.join(format!("{}.{}", hash_path(&path_text), extension));
            if !target.exists() {
                let _ = std::fs::write(&target, picture.data());
            }
            if target.exists() {
                input.art_path = Some(target.to_string_lossy().to_string());
            }
        }
    }

    if input.album_artist.is_empty() {
        input.album_artist = input.artist.clone();
    }

    Some(input)
}

pub fn scan(conn: &Connection, roots: &[PathBuf], art_dir: &Path) -> Result<ScanReport, String> {
    let started = std::time::Instant::now();
    let mut report = ScanReport {
        scanned: 0,
        added: 0,
        updated: 0,
        removed: 0,
        skipped: 0,
        duration_ms: 0,
    };

    let known = db::existing_paths(conn)?;
    let mut known_map = std::collections::HashMap::new();
    for (id, path, modified) in known {
        known_map.insert(path, (id, modified));
    }

    let mut seen: HashSet<String> = HashSet::new();

    for root in roots {
        if !root.exists() {
            continue;
        }
        for entry in WalkDir::new(root)
            .follow_links(false)
            .into_iter()
            .filter_map(|e| e.ok())
        {
            if !entry.file_type().is_file() {
                continue;
            }
            let path = entry.path();
            if !is_audio(path) {
                continue;
            }

            report.scanned += 1;
            let path_text = path.to_string_lossy().to_string();
            seen.insert(path_text.clone());

            let modified_at = entry
                .metadata()
                .ok()
                .and_then(|m| m.modified().ok())
                .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0);

            if let Some((_, known_modified)) = known_map.get(&path_text) {
                if *known_modified == modified_at {
                    report.skipped += 1;
                    continue;
                }
            }

            match read_metadata(path, art_dir) {
                Some(input) => {
                    let existed = known_map.contains_key(&path_text);
                    db::upsert_track(conn, &input)?;
                    if existed {
                        report.updated += 1;
                    } else {
                        report.added += 1;
                    }
                }
                None => {
                    report.skipped += 1;
                }
            }
        }
    }

    for (path, (id, _)) in known_map.iter() {
        if !seen.contains(path) && !Path::new(path).exists() {
            db::soft_delete(conn, *id)?;
            report.removed += 1;
        }
    }

    report.duration_ms = started.elapsed().as_millis();
    Ok(report)
}

pub fn is_audio_file(path: &Path) -> bool {
    is_audio(path)
}

fn unique_target(dir: &Path, name: &str) -> PathBuf {
    let candidate = dir.join(name);
    if !candidate.exists() {
        return candidate;
    }

    let stem = Path::new(name)
        .file_stem()
        .map(|s| s.to_string_lossy().to_string())
        .unwrap_or_else(|| "track".to_string());
    let extension = Path::new(name)
        .extension()
        .map(|s| format!(".{}", s.to_string_lossy()))
        .unwrap_or_default();

    for index in 2..1000 {
        let next = dir.join(format!("{} ({}){}", stem, index, extension));
        if !next.exists() {
            return next;
        }
    }

    dir.join(format!("{}-{}{}", stem, crate::db::now(), extension))
}

pub fn import_file(source: &Path, library: &Path) -> Result<Option<PathBuf>, String> {
    if !source.is_file() || !is_audio(source) {
        return Ok(None);
    }

    let inside = match (source.canonicalize(), library.canonicalize()) {
        (Ok(file), Ok(root)) => file.starts_with(root),
        _ => source.starts_with(library),
    };
    if inside {
        return Ok(Some(source.to_path_buf()));
    }

    let name = source
        .file_name()
        .map(|s| s.to_string_lossy().to_string())
        .ok_or_else(|| "invalid file name".to_string())?;

    std::fs::create_dir_all(library).map_err(|e| e.to_string())?;
    let target = unique_target(library, &name);
    std::fs::copy(source, &target).map_err(|e| e.to_string())?;
    Ok(Some(target))
}

pub fn delete_file(path: &Path) -> Result<(), String> {
    if !path.exists() {
        return Ok(());
    }
    std::fs::remove_file(path).map_err(|e| e.to_string())
}
