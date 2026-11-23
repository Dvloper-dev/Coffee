use serde::{Deserialize, Serialize};
use std::io::{BufRead, BufReader};
use std::path::Path;
use std::process::{Command, Stdio};
use tauri::{AppHandle, Emitter};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

const PROGRESS_TAG: &str = "COFFEEPROG";

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadRequest {
    pub url: String,
    pub format: String,
    pub quality: String,
    pub embed_thumbnail: bool,
    pub embed_metadata: bool,
    pub playlist: bool,
    pub cookies_file: Option<String>,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadProgress {
    pub id: String,
    pub url: String,
    pub title: String,
    pub percent: f64,
    pub speed: String,
    pub eta: String,
    pub stage: String,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DownloadOutcome {
    pub id: String,
    pub url: String,
    pub success: bool,
    pub message: String,
}

fn humanize_speed(raw: &str) -> String {
    match raw.parse::<f64>() {
        Ok(bytes) if bytes > 0.0 => {
            let mb = bytes / 1_048_576.0;
            if mb >= 1.0 {
                format!("{:.1} MB/s", mb)
            } else {
                format!("{:.0} KB/s", bytes / 1024.0)
            }
        }
        _ => String::new(),
    }
}

fn humanize_eta(raw: &str) -> String {
    match raw.parse::<f64>() {
        Ok(seconds) if seconds > 0.0 => {
            let total = seconds.round() as i64;
            format!("{}:{:02}", total / 60, total % 60)
        }
        _ => String::new(),
    }
}

pub fn tool_available(tool: &str) -> bool {
    let Ok(paths) = std::env::var("PATH") else {
        return false;
    };

    let candidates = [format!("{}.exe", tool), format!("{}.cmd", tool), tool.to_string()];

    std::env::split_paths(&paths).any(|dir| {
        candidates
            .iter()
            .any(|name| dir.join(name).is_file())
    })
}

pub fn run(app: AppHandle, id: String, request: DownloadRequest, target: &Path) -> DownloadOutcome {
    if !tool_available("yt-dlp") {
        return DownloadOutcome {
            id,
            url: request.url,
            success: false,
            message: "yt-dlp was not found on PATH".to_string(),
        };
    }

    let output_template = target.join("%(title)s.%(ext)s");
    let quality = if request.quality.eq_ignore_ascii_case("best") {
        "0".to_string()
    } else {
        format!("{}K", request.quality.trim_end_matches(|c: char| !c.is_ascii_digit()))
    };

    let mut command = Command::new("yt-dlp");
    command
        .arg("--extract-audio")
        .arg("--audio-format")
        .arg(&request.format)
        .arg("--audio-quality")
        .arg(&quality)
        .arg("--output")
        .arg(output_template.to_string_lossy().to_string())
        .arg("--newline")
        .arg("--no-warnings")
        .arg("--progress-template")
        .arg(format!(
            "download:{} %(progress.downloaded_bytes)s %(progress.total_bytes)s %(progress.speed)s %(progress.eta)s %(info.title)s",
            PROGRESS_TAG
        ))
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());

    if request.embed_thumbnail {
        command.arg("--embed-thumbnail");
    }
    if request.embed_metadata {
        command.arg("--embed-metadata");
    }
    if !request.playlist {
        command.arg("--no-playlist");
    }
    if let Some(cookies) = request.cookies_file.as_ref() {
        if !cookies.trim().is_empty() && Path::new(cookies).is_file() {
            command.arg("--cookies").arg(cookies);
        }
    }

    command.arg(&request.url);

    #[cfg(windows)]
    command.creation_flags(CREATE_NO_WINDOW);

    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(error) => {
            return DownloadOutcome {
                id,
                url: request.url,
                success: false,
                message: error.to_string(),
            }
        }
    };

    let mut title = String::new();

    let stderr_reader = child.stderr.take().map(|stderr| {
        std::thread::spawn(move || {
            let reader = BufReader::new(stderr);
            let mut collected = String::new();
            for line in reader.lines().map_while(Result::ok) {
                let trimmed = line.trim();
                if !trimmed.is_empty() {
                    collected.push_str(trimmed);
                    collected.push('\n');
                }
            }
            collected
        })
    });

    if let Some(stdout) = child.stdout.take() {
        let reader = BufReader::new(stdout);
        for line in reader.lines().map_while(Result::ok) {
            if let Some(rest) = line.strip_prefix(&format!("{} ", PROGRESS_TAG)) {
                let parts: Vec<&str> = rest.splitn(5, ' ').collect();
                let downloaded = parts.first().and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
                let total = parts.get(1).and_then(|v| v.parse::<f64>().ok()).unwrap_or(0.0);
                let percent = if total > 0.0 {
                    (downloaded / total * 100.0).clamp(0.0, 100.0)
                } else {
                    0.0
                };
                if let Some(name) = parts.get(4) {
                    if !name.is_empty() && *name != "NA" {
                        title = name.trim().to_string();
                    }
                }
                let _ = app.emit(
                    "download:progress",
                    DownloadProgress {
                        id: id.clone(),
                        url: request.url.clone(),
                        title: title.clone(),
                        percent,
                        speed: humanize_speed(parts.get(2).copied().unwrap_or("")),
                        eta: humanize_eta(parts.get(3).copied().unwrap_or("")),
                        stage: "downloading".to_string(),
                    },
                );
            } else if line.contains("[ExtractAudio]") || line.contains("[Metadata]") {
                let _ = app.emit(
                    "download:progress",
                    DownloadProgress {
                        id: id.clone(),
                        url: request.url.clone(),
                        title: title.clone(),
                        percent: 100.0,
                        speed: String::new(),
                        eta: String::new(),
                        stage: "converting".to_string(),
                    },
                );
            }
        }
    }

    let errors = stderr_reader
        .map(|handle| handle.join().unwrap_or_default())
        .unwrap_or_default();

    let status = child.wait();
    let success = status.map(|s| s.success()).unwrap_or(false);

    DownloadOutcome {
        id,
        url: request.url,
        success,
        message: if success {
            if title.is_empty() {
                "Download complete".to_string()
            } else {
                title
            }
        } else if errors.contains("confirm you") && errors.contains("not a bot") {
            "YouTube wants a signed in session for this one. Add a cookies file in Settings."
                .to_string()
        } else {
            errors
                .lines()
                .rev()
                .find(|line| line.starts_with("ERROR:"))
                .map(|line| line.trim_start_matches("ERROR:").trim().to_string())
                .or_else(|| errors.lines().last().map(|line| line.to_string()))
                .unwrap_or_else(|| "yt-dlp exited with an error".to_string())
        },
    }
}
