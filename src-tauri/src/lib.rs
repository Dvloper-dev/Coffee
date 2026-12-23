mod db;
mod download;
mod library;
mod paths;
mod rpc;
mod settings;
mod stream;
mod ytmusic;

use db::{Playlist, Track};
use download::{DownloadOutcome, DownloadRequest};
use library::ScanReport;
use paths::Paths;
use rpc::{DiscordRpc, Presence};
use rusqlite::Connection;
use serde::Serialize;
use settings::Settings;
use std::path::PathBuf;
use std::sync::{Mutex, RwLock};
use tauri::{AppHandle, Emitter, Manager, State};

pub struct AppState {
    pub paths: Paths,
    pub db: Mutex<Connection>,
    pub settings: RwLock<Settings>,
    pub rpc: Mutex<DiscordRpc>,
    pub download_lock: Mutex<()>,
    pub streams: Mutex<Vec<(String, String)>>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BackgroundInfo {
    pub path: String,
    pub name: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ToolStatus {
    pub yt_dlp: bool,
    pub ffmpeg: bool,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct FontEntry {
    pub family: String,
    pub path: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Environment {
    pub library_path: String,
}

fn resolve_asset(app: &AppHandle, relative: &str) -> Option<PathBuf> {
    if let Ok(dir) = app.path().resource_dir() {
        for base in [dir.join("assets"), dir.join("_up_").join("assets")] {
            let packaged = base.join(relative);
            if packaged.exists() {
                return Some(packaged);
            }
        }
    }
    let dev = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()?
        .join("assets")
        .join(relative);
    if dev.exists() {
        return Some(dev);
    }
    None
}

fn read_background(path: String) -> Result<BackgroundInfo, String> {
    let p = PathBuf::from(&path);
    if !p.is_file() {
        return Err("background image not found".to_string());
    }
    Ok(BackgroundInfo {
        name: p
            .file_stem()
            .map(|s| s.to_string_lossy().to_string())
            .unwrap_or_else(|| "background".to_string()),
        path,
    })
}

#[tauri::command]
async fn default_background(
    app: AppHandle,
    state: State<'_, AppState>,
) -> Result<BackgroundInfo, String> {
    let configured = state
        .settings
        .read()
        .map_err(|_| "settings lock poisoned".to_string())?
        .background
        .path
        .clone();

    if let Some(path) = configured {
        if PathBuf::from(&path).exists() {
            return read_background(path);
        }
    }

    let path = resolve_asset(&app, "backgrounds/cat-listening.png")
        .ok_or_else(|| "default background is missing".to_string())?;
    read_background(path.to_string_lossy().to_string())
}

fn background_dir(app: &AppHandle) -> Option<PathBuf> {
    if let Ok(dir) = app.path().resource_dir() {
        for base in [dir.join("assets"), dir.join("_up_").join("assets")] {
            let packaged = base.join("backgrounds");
            if packaged.is_dir() {
                return Some(packaged);
            }
        }
    }
    let dev = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()?
        .join("assets")
        .join("backgrounds");
    dev.is_dir().then_some(dev)
}

#[tauri::command]
async fn bundled_backgrounds(app: AppHandle) -> Result<Vec<BackgroundInfo>, String> {
    let dir = background_dir(&app).ok_or_else(|| "background images are missing".to_string())?;
    let entries = std::fs::read_dir(dir).map_err(|error| error.to_string())?;
    let mut items = Vec::new();

    for entry in entries.flatten() {
        let path = entry.path();
        let supported = path
            .extension()
            .and_then(|value| value.to_str())
            .map(|value| {
                matches!(
                    value.to_ascii_lowercase().as_str(),
                    "png" | "jpg" | "jpeg" | "webp" | "bmp"
                )
            })
            .unwrap_or(false);
        if !supported {
            continue;
        }
        if let Ok(info) = read_background(path.to_string_lossy().to_string()) {
            items.push(info);
        }
    }

    items.sort_by(|left, right| left.name.cmp(&right.name));
    Ok(items)
}

#[tauri::command]
async fn bundled_background(app: AppHandle) -> Result<BackgroundInfo, String> {
    let path = resolve_asset(&app, "backgrounds/cat-listening.png")
        .ok_or_else(|| "default background is missing".to_string())?;
    read_background(path.to_string_lossy().to_string())
}

#[tauri::command]
async fn background_info(path: String) -> Result<BackgroundInfo, String> {
    read_background(path)
}

#[tauri::command]
fn report(level: String, message: String) {
    eprintln!("[coffee::{}] {}", level, message);
}

#[tauri::command]
async fn get_settings(state: State<'_, AppState>) -> Result<Settings, String> {
    state
        .settings
        .read()
        .map(|s| s.clone())
        .map_err(|_| "settings lock poisoned".to_string())
}

fn commit_settings(state: &AppState, mut next: Settings) -> Result<Settings, String> {
    next.clamp();
    next.save(&state.paths.settings_file)?;

    if let Ok(mut rpc) = state.rpc.lock() {
        rpc.set_application_id(next.discord.application_id.clone());
        if !next.discord.enabled {
            let _ = rpc.clear();
            rpc.disconnect();
        }
    }

    *state
        .settings
        .write()
        .map_err(|_| "settings lock poisoned".to_string())? = next.clone();
    Ok(next)
}

#[tauri::command]
async fn save_settings(state: State<'_, AppState>, value: Settings) -> Result<Settings, String> {
    commit_settings(&state, value)
}

#[tauri::command]
async fn reset_settings(state: State<'_, AppState>) -> Result<Settings, String> {
    commit_settings(
        &state,
        Settings {
            library_paths: vec![state.paths.library.to_string_lossy().to_string()],
            ..Settings::default()
        },
    )
}

#[tauri::command]
fn environment(state: State<'_, AppState>) -> Environment {
    Environment {
        library_path: state.paths.library.to_string_lossy().to_string(),
    }
}

#[tauri::command]
async fn tools_status() -> ToolStatus {
    ToolStatus {
        yt_dlp: download::tool_available("yt-dlp"),
        ffmpeg: download::tool_available("ffmpeg"),
    }
}

const COVER_SIZES: [&str; 3] = ["maxresdefault", "sddefault", "hqdefault"];

#[tauri::command]
async fn resolve_cover(state: State<'_, AppState>, id: i64) -> Result<Option<String>, String> {
    let (source, cached) = {
        let conn = state.db.lock().map_err(|_| "database busy".to_string())?;
        match db::get_track(&conn, id)? {
            Some(track) => (track.source_url, track.cover_url),
            None => return Ok(None),
        }
    };

    if let Some(url) = cached {
        return Ok(Some(url));
    }

    let Some(video) = source.as_deref().and_then(library::youtube_id) else {
        return Ok(None);
    };

    let client = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(6))
        .build()
        .map_err(|e| e.to_string())?;

    for size in COVER_SIZES {
        let url = format!("https://i.ytimg.com/vi/{}/{}.jpg", video, size);
        let found = matches!(
            client.head(&url).send().await,
            Ok(response) if response.status().is_success()
        );
        if found {
            let conn = state.db.lock().map_err(|_| "database busy".to_string())?;
            db::set_cover_url(&conn, id, &url)?;
            return Ok(Some(url));
        }
    }

    Ok(None)
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImportReport {
    pub imported: usize,
    pub skipped: usize,
    pub added: usize,
}

#[tauri::command]
async fn import_audio(
    app: AppHandle,
    state: State<'_, AppState>,
    paths: Vec<String>,
) -> Result<ImportReport, String> {
    let (roots, library) = {
        let settings = state
            .settings
            .read()
            .map_err(|_| "settings lock poisoned".to_string())?;
        let roots = settings.roots();
        let library = roots
            .first()
            .cloned()
            .unwrap_or_else(|| state.paths.library.clone());
        (roots, library)
    };

    let mut imported = 0usize;
    let mut skipped = 0usize;

    for path in paths {
        let source = PathBuf::from(&path);
        if !library::is_audio_file(&source) {
            skipped += 1;
            continue;
        }
        match library::import_file(&source, &library) {
            Ok(Some(_)) => imported += 1,
            Ok(None) => skipped += 1,
            Err(_) => skipped += 1,
        }
    }

    let report = {
        let conn = state.db.lock().map_err(|_| "database busy".to_string())?;
        library::scan(&conn, &roots, &state.paths.art)?
    };

    let _ = app.emit("library:changed", &report);

    Ok(ImportReport {
        imported,
        skipped,
        added: report.added,
    })
}

#[tauri::command]
async fn scan_library(app: AppHandle, state: State<'_, AppState>) -> Result<ScanReport, String> {
    let roots = state
        .settings
        .read()
        .map_err(|_| "settings lock poisoned".to_string())?
        .roots();

    let conn = state.db.lock().map_err(|_| "database busy".to_string())?;
    let report = library::scan(&conn, &roots, &state.paths.art)?;
    drop(conn);

    let _ = app.emit("library:changed", &report);
    Ok(report)
}

#[tauri::command]
async fn list_tracks(state: State<'_, AppState>) -> Result<Vec<Track>, String> {
    let conn = state.db.lock().map_err(|_| "database busy".to_string())?;
    db::list_tracks(&conn)
}

#[tauri::command]
async fn list_playlists(state: State<'_, AppState>) -> Result<Vec<Playlist>, String> {
    let conn = state.db.lock().map_err(|_| "database busy".to_string())?;
    db::list_playlists(&conn)
}

#[tauri::command]
async fn playlist_tracks(state: State<'_, AppState>, playlist_id: i64) -> Result<Vec<Track>, String> {
    let conn = state.db.lock().map_err(|_| "database busy".to_string())?;
    db::playlist_tracks(&conn, playlist_id)
}

#[tauri::command]
async fn create_playlist(state: State<'_, AppState>, name: String) -> Result<i64, String> {
    let conn = state.db.lock().map_err(|_| "database busy".to_string())?;
    db::create_playlist(&conn, name.trim())
}

#[tauri::command]
async fn set_playlist_cover(
    state: State<'_, AppState>,
    id: i64,
    cover: Option<String>,
) -> Result<(), String> {
    let stored = match cover {
        Some(source) => {
            let from = PathBuf::from(&source);
            if !from.is_file() {
                return Err("image not found".to_string());
            }
            let extension = from
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("png")
                .to_ascii_lowercase();
            let target = state
                .paths
                .art
                .join(format!("playlist-{}-{}.{}", id, db::now(), extension));
            std::fs::copy(&from, &target).map_err(|e| e.to_string())?;
            Some(target.to_string_lossy().to_string())
        }
        None => None,
    };

    let conn = state.db.lock().map_err(|_| "database busy".to_string())?;
    let previous = db::playlist_cover(&conn, id)?;
    db::set_playlist_cover(&conn, id, stored.as_deref())?;
    drop(conn);

    remove_owned_file(&state, previous.as_deref());
    Ok(())
}

fn remove_owned_file(state: &AppState, path: Option<&str>) {
    if let Some(path) = path {
        let path = PathBuf::from(path);
        if path.starts_with(&state.paths.art) {
            let _ = std::fs::remove_file(path);
        }
    }
}

#[tauri::command]
async fn rename_playlist(state: State<'_, AppState>, id: i64, name: String) -> Result<(), String> {
    let conn = state.db.lock().map_err(|_| "database busy".to_string())?;
    db::rename_playlist(&conn, id, name.trim())
}

#[tauri::command]
async fn delete_playlist(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    let conn = state.db.lock().map_err(|_| "database busy".to_string())?;
    let cover = db::playlist_cover(&conn, id)?;
    db::delete_playlist(&conn, id)?;
    drop(conn);

    remove_owned_file(&state, cover.as_deref());
    Ok(())
}

#[tauri::command]
async fn add_to_playlist(
    state: State<'_, AppState>,
    playlist_id: i64,
    track_ids: Vec<i64>,
) -> Result<(), String> {
    let conn = state.db.lock().map_err(|_| "database busy".to_string())?;
    for track_id in track_ids {
        db::add_to_playlist(&conn, playlist_id, track_id)?;
    }
    Ok(())
}

#[tauri::command]
async fn remove_from_playlist(
    state: State<'_, AppState>,
    playlist_id: i64,
    track_id: i64,
) -> Result<(), String> {
    let conn = state.db.lock().map_err(|_| "database busy".to_string())?;
    db::remove_from_playlist(&conn, playlist_id, track_id)
}

#[tauri::command]
async fn delete_track(state: State<'_, AppState>, id: i64, hard: bool) -> Result<(), String> {
    let conn = state.db.lock().map_err(|_| "database busy".to_string())?;
    let track = db::get_track(&conn, id)?.ok_or_else(|| "track not found".to_string())?;

    if !hard {
        return db::soft_delete(&conn, id);
    }

    library::delete_file(&PathBuf::from(&track.path))?;
    db::purge(&conn, id)?;
    drop(conn);

    remove_owned_file(&state, track.art_path.as_deref());
    Ok(())
}

#[tauri::command]
async fn set_favorite(state: State<'_, AppState>, id: i64, value: bool) -> Result<(), String> {
    let conn = state.db.lock().map_err(|_| "database busy".to_string())?;
    db::set_favorite(&conn, id, value)
}

#[tauri::command]
async fn mark_played(state: State<'_, AppState>, id: i64) -> Result<(), String> {
    let conn = state.db.lock().map_err(|_| "database busy".to_string())?;
    db::mark_played(&conn, id)
}

#[tauri::command]
async fn mark_stream_played(
    state: State<'_, AppState>,
    video_id: String,
    title: String,
    artist: String,
) -> Result<(), String> {
    let conn = state.db.lock().map_err(|_| "database busy".to_string())?;
    db::mark_stream_played(&conn, &video_id, &title, &artist)
}

#[tauri::command]
fn start_download(
    app: AppHandle,
    state: State<'_, AppState>,
    url: String,
    playlist: bool,
) -> Result<String, String> {
    let trimmed = url.trim().to_string();
    if trimmed.is_empty() {
        return Err("paste a link first".to_string());
    }

    let settings = state
        .settings
        .read()
        .map_err(|_| "settings lock poisoned".to_string())?
        .clone();

    let target = settings
        .roots()
        .into_iter()
        .next()
        .unwrap_or_else(|| state.paths.library.clone());

    let id = format!("dl-{}", db::now());
    let request = DownloadRequest {
        url: trimmed,
        format: settings.downloads.format.clone(),
        quality: settings.downloads.quality.clone(),
        embed_thumbnail: settings.downloads.embed_thumbnail,
        cookies_file: settings.downloads.cookies_file.clone(),
        playlist,
    };

    let handle = app.clone();
    let job_id = id.clone();

    std::thread::spawn(move || {
        let outcome: DownloadOutcome = {
            let state = handle.state::<AppState>();
            let _guard = state.download_lock.lock();
            download::run(handle.clone(), job_id, request, &target)
        };
        let _ = handle.emit("download:finished", &outcome);

        if !outcome.success {
            return;
        }

        let rescan = {
            let state = handle.state::<AppState>();
            let roots = match state.settings.read() {
                Ok(settings) => settings.roots(),
                Err(_) => return,
            };
            let conn = match state.db.lock() {
                Ok(conn) => conn,
                Err(_) => return,
            };
            library::scan(&conn, &roots, &state.paths.art)
        };

        if let Ok(report) = rescan {
            let _ = handle.emit("library:changed", &report);
        }
    });

    Ok(id)
}

#[tauri::command]
async fn update_presence(state: State<'_, AppState>, presence: Presence) -> Result<bool, String> {
    let settings = state
        .settings
        .read()
        .map_err(|_| "settings lock poisoned".to_string())?
        .clone();

    if !settings.discord.enabled {
        return Ok(false);
    }

    let mut rpc = state.rpc.lock().map_err(|_| "rpc busy".to_string())?;
    match rpc.set_presence(
        &presence,
        settings.discord.show_artwork,
        settings.discord.show_timestamps,
    ) {
        Ok(()) => Ok(true),
        Err(_) => Ok(false),
    }
}

#[tauri::command]
async fn clear_presence(state: State<'_, AppState>) -> Result<(), String> {
    let mut rpc = state.rpc.lock().map_err(|_| "rpc busy".to_string())?;
    let _ = rpc.clear();
    Ok(())
}

#[tauri::command]
async fn list_fonts(state: State<'_, AppState>) -> Result<Vec<FontEntry>, String> {
    let mut fonts = Vec::new();
    let dir = &state.paths.fonts;
    if let Ok(entries) = std::fs::read_dir(dir) {
        for entry in entries.filter_map(|e| e.ok()) {
            let path = entry.path();
            let extension = path
                .extension()
                .and_then(|e| e.to_str())
                .map(|e| e.to_ascii_lowercase())
                .unwrap_or_default();
            if !matches!(extension.as_str(), "ttf" | "otf" | "woff" | "woff2") {
                continue;
            }
            let family = path
                .file_stem()
                .map(|s| s.to_string_lossy().to_string())
                .unwrap_or_else(|| "Font".to_string());
            fonts.push(FontEntry {
                family,
                path: path.to_string_lossy().to_string(),
            });
        }
    }
    fonts.sort_by_key(|entry| entry.family.to_lowercase());
    Ok(fonts)
}

#[tauri::command]
async fn import_file(state: State<'_, AppState>, source: String, kind: String) -> Result<String, String> {
    let from = PathBuf::from(&source);
    if !from.exists() {
        return Err("file not found".to_string());
    }
    let dir = match kind.as_str() {
        "font" => &state.paths.fonts,
        "background" => &state.paths.backgrounds,
        _ => return Err("unknown import kind".to_string()),
    };
    let name = from
        .file_name()
        .ok_or_else(|| "invalid file name".to_string())?;
    let target = dir.join(name);
    std::fs::copy(&from, &target).map_err(|e| e.to_string())?;
    Ok(target.to_string_lossy().to_string())
}

#[tauri::command]
async fn read_lyrics(state: State<'_, AppState>, key: String) -> Result<Option<String>, String> {
    let path = state.paths.lyrics.join(format!("{}.lrc", key));
    Ok(std::fs::read_to_string(path).ok())
}

#[tauri::command]
async fn write_lyrics(state: State<'_, AppState>, key: String, content: String) -> Result<(), String> {
    let path = state.paths.lyrics.join(format!("{}.lrc", key));
    std::fs::write(path, content).map_err(|e| e.to_string())
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_opener::init())
        .plugin(tauri_plugin_process::init())
        .plugin(tauri_plugin_updater::Builder::new().build())
        .invoke_handler(tauri::generate_handler![
            default_background,
            background_info,
            bundled_background,
            bundled_backgrounds,
            report,
            get_settings,
            save_settings,
            reset_settings,
            environment,
            tools_status,
            scan_library,
            import_audio,
            resolve_cover,
            list_tracks,
            list_playlists,
            playlist_tracks,
            create_playlist,
            set_playlist_cover,
            rename_playlist,
            delete_playlist,
            add_to_playlist,
            remove_from_playlist,
            delete_track,
            set_favorite,
            mark_played,
            start_download,
            update_presence,
            clear_presence,
            list_fonts,
            import_file,
            read_lyrics,
            write_lyrics,
            ytmusic::ytmusic_status,
            ytmusic::ytmusic_search,
            ytmusic::ytmusic_album,
            ytmusic::ytmusic_playlist,
            ytmusic::ytmusic_artist,
            ytmusic::ytmusic_video_alt,
            ytmusic::ytmusic_recommendations,
            mark_stream_played,
            stream::ytmusic_stream
        ])
        .register_asynchronous_uri_scheme_protocol(stream::protocol_scheme(), stream::protocol)
        .setup(|app| {
            let handle = app.handle().clone();
            let paths = Paths::resolve(&handle);
            let settings = Settings::load(&paths.settings_file, &paths.library);
            let connection = db::open(&paths.database_file)
                .map_err(std::io::Error::other)?;
            let discord = DiscordRpc::new(settings.discord.application_id.clone());

            app.manage(AppState {
                paths,
                db: Mutex::new(connection),
                settings: RwLock::new(settings),
                rpc: Mutex::new(discord),
                download_lock: Mutex::new(()),
                streams: Mutex::new(Vec::new()),
            });

            let scanner = handle.clone();
            std::thread::spawn(move || {
                let outcome = {
                    let state = scanner.state::<AppState>();
                    let roots = match state.settings.read() {
                        Ok(settings) => settings.roots(),
                        Err(_) => return,
                    };
                    let conn = match state.db.lock() {
                        Ok(conn) => conn,
                        Err(_) => return,
                    };
                    library::scan(&conn, &roots, &state.paths.art)
                };
                if let Ok(report) = outcome {
                    let _ = scanner.emit("library:changed", &report);
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Coffee failed to start");
}
