use std::path::{Path, PathBuf};
use tauri::{AppHandle, Manager};

#[derive(Debug, Clone)]
pub struct Paths {
    pub data: PathBuf,
    pub cache: PathBuf,
    pub art: PathBuf,
    pub lyrics: PathBuf,
    pub themes: PathBuf,
    pub fonts: PathBuf,
    pub backgrounds: PathBuf,
    pub library: PathBuf,
    pub settings_file: PathBuf,
    pub database_file: PathBuf,
}

fn ensure(dir: &Path) {
    let _ = std::fs::create_dir_all(dir);
}

impl Paths {
    pub fn resolve(app: &AppHandle) -> Self {
        let data = app
            .path()
            .app_data_dir()
            .unwrap_or_else(|_| PathBuf::from("."));
        let cache = app
            .path()
            .app_cache_dir()
            .unwrap_or_else(|_| data.join("cache"));

        let library = dirs::audio_dir()
            .map(|d| d.join("Coffee"))
            .unwrap_or_else(|| data.join("library"));

        let paths = Self {
            art: cache.join("art"),
            lyrics: cache.join("lyrics"),
            themes: data.join("themes"),
            fonts: data.join("fonts"),
            backgrounds: data.join("backgrounds"),
            settings_file: data.join("settings.json"),
            database_file: data.join("coffee.db"),
            library,
            data,
            cache,
        };

        ensure(&paths.data);
        ensure(&paths.cache);
        ensure(&paths.art);
        ensure(&paths.lyrics);
        ensure(&paths.themes);
        ensure(&paths.fonts);
        ensure(&paths.backgrounds);
        ensure(&paths.library);

        paths
    }
}
