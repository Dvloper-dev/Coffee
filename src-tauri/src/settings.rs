use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

pub const MAX_BASS_MULTIPLIER: f32 = 10.0;
pub const MIN_SPEED: f32 = 0.5;
pub const MAX_SPEED: f32 = 2.0;

fn default_bass() -> f32 {
    1.0
}

fn default_speed() -> f32 {
    1.0
}

fn default_preamp() -> f32 {
    1.0
}

fn default_volume() -> f32 {
    0.7
}

fn default_eq() -> Vec<f32> {
    vec![0.0, 0.0, 0.0, 0.0, 0.0]
}

fn default_true() -> bool {
    true
}

fn default_application_id() -> String {
    "1571363736793649264".to_string()
}

fn default_quality() -> String {
    "320".to_string()
}

fn default_format() -> String {
    "mp3".to_string()
}

fn default_focal() -> f32 {
    50.0
}

fn default_one() -> f32 {
    1.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct AudioSettings {
    #[serde(default = "default_bass")]
    pub bass: f32,
    #[serde(default = "default_speed")]
    pub speed: f32,
    #[serde(default)]
    pub reverb: f32,
    #[serde(default)]
    pub reverb_size: f32,
    #[serde(default = "default_preamp")]
    pub preamp: f32,
    #[serde(default = "default_volume")]
    pub volume: f32,
    #[serde(default = "default_eq")]
    pub eq: Vec<f32>,
    #[serde(default)]
    pub pitch_preserve: bool,
    #[serde(default = "default_true")]
    pub limiter: bool,
}

impl Default for AudioSettings {
    fn default() -> Self {
        Self {
            bass: default_bass(),
            speed: default_speed(),
            reverb: 0.0,
            reverb_size: 0.5,
            preamp: default_preamp(),
            volume: default_volume(),
            eq: default_eq(),
            pitch_preserve: false,
            limiter: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct BackgroundSettings {
    pub path: Option<String>,
    #[serde(default = "default_focal")]
    pub focal_x: f32,
    #[serde(default = "default_focal")]
    pub focal_y: f32,
    #[serde(default)]
    pub blur: f32,
    #[serde(default = "default_one")]
    pub brightness: f32,
    #[serde(default)]
    pub scrim: f32,
}

impl Default for BackgroundSettings {
    fn default() -> Self {
        Self {
            path: None,
            focal_x: default_focal(),
            focal_y: default_focal(),
            blur: 0.0,
            brightness: 1.0,
            scrim: 0.0,
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct FontSettings {
    pub display: Option<String>,
    pub ui: Option<String>,
    pub mono: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DiscordSettings {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_application_id")]
    pub application_id: String,
    #[serde(default = "default_true")]
    pub show_artwork: bool,
    #[serde(default = "default_true")]
    pub show_timestamps: bool,
}

impl Default for DiscordSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            application_id: default_application_id(),
            show_artwork: true,
            show_timestamps: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct DownloadSettings {
    #[serde(default = "default_format")]
    pub format: String,
    #[serde(default = "default_quality")]
    pub quality: String,
    #[serde(default = "default_true")]
    pub embed_thumbnail: bool,
    #[serde(default = "default_true")]
    pub embed_metadata: bool,
    #[serde(default)]
    pub cookies_file: Option<String>,
}

impl Default for DownloadSettings {
    fn default() -> Self {
        Self {
            format: default_format(),
            quality: default_quality(),
            embed_thumbnail: true,
            embed_metadata: true,
            cookies_file: None,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Settings {
    pub library_paths: Vec<String>,
    pub audio: AudioSettings,
    pub background: BackgroundSettings,
    pub fonts: FontSettings,
    pub discord: DiscordSettings,
    pub downloads: DownloadSettings,
    #[serde(default = "default_true")]
    pub lyrics_enabled: bool,
    #[serde(default = "default_true")]
    pub hard_delete_confirm: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            library_paths: Vec::new(),
            audio: AudioSettings::default(),
            background: BackgroundSettings::default(),
            fonts: FontSettings::default(),
            discord: DiscordSettings::default(),
            downloads: DownloadSettings::default(),
            lyrics_enabled: true,
            hard_delete_confirm: true,
        }
    }
}

impl Settings {
    pub fn load(path: &Path, default_library: &Path) -> Self {
        let mut settings = std::fs::read_to_string(path)
            .ok()
            .and_then(|raw| serde_json::from_str::<Settings>(&raw).ok())
            .unwrap_or_default();

        if settings.library_paths.is_empty() {
            settings.library_paths = vec![default_library.to_string_lossy().to_string()];
        }

        settings.clamp();
        settings
    }

    pub fn save(&self, path: &Path) -> Result<(), String> {
        let raw = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        std::fs::write(path, raw).map_err(|e| e.to_string())
    }

    pub fn clamp(&mut self) {
        self.audio.bass = self.audio.bass.clamp(0.0, MAX_BASS_MULTIPLIER);
        self.audio.speed = self.audio.speed.clamp(MIN_SPEED, MAX_SPEED);
        self.audio.reverb = self.audio.reverb.clamp(0.0, 1.0);
        self.audio.reverb_size = self.audio.reverb_size.clamp(0.0, 1.0);
        self.audio.preamp = self.audio.preamp.clamp(0.0, 2.0);
        self.audio.volume = self.audio.volume.clamp(0.0, 1.0);
        self.background.brightness = self.background.brightness.clamp(0.2, 1.6);
        self.background.blur = self.background.blur.clamp(0.0, 40.0);
        self.background.scrim = self.background.scrim.clamp(0.0, 1.0);
        self.background.focal_x = self.background.focal_x.clamp(0.0, 100.0);
        self.background.focal_y = self.background.focal_y.clamp(0.0, 100.0);
        for band in self.audio.eq.iter_mut() {
            *band = band.clamp(-18.0, 18.0);
        }
    }

    pub fn roots(&self) -> Vec<PathBuf> {
        self.library_paths.iter().map(PathBuf::from).collect()
    }
}
