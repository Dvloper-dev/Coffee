use serde::{Deserialize, Serialize};
use serde_json::json;
use std::io::{Read, Write};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

const OP_HANDSHAKE: u32 = 0;
const OP_FRAME: u32 = 1;
const OP_CLOSE: u32 = 2;
const ACTIVITY_LISTENING: u8 = 2;
const ASSET_KEY: &str = "coffee";
const MIN_INTERVAL: Duration = Duration::from_millis(2200);
const RECONNECT_INTERVAL: Duration = Duration::from_secs(15);

#[derive(Debug, Clone, Default, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct Presence {
    pub title: String,
    pub artist: String,
    pub album: String,
    pub art_url: Option<String>,
    pub position_ms: i64,
    pub duration_ms: i64,
    pub playing: bool,
}

const TEXT_MIN: usize = 2;
const TEXT_MAX: usize = 128;

fn discord_text(text: &str) -> Option<String> {
    let trimmed = text.trim();
    let units = trimmed.encode_utf16().count();

    if units == 0 {
        return None;
    }
    if units < TEXT_MIN {
        return Some(format!("{}\u{200b}", trimmed));
    }
    if units <= TEXT_MAX {
        return Some(trimmed.to_string());
    }

    let mut cut = String::new();
    let mut used = 0;
    for ch in trimmed.chars() {
        if used + ch.len_utf16() > TEXT_MAX - 1 {
            break;
        }
        used += ch.len_utf16();
        cut.push(ch);
    }
    Some(format!("{}\u{2026}", cut.trim_end()))
}

#[cfg(windows)]
fn open_pipe() -> Option<std::fs::File> {
    for index in 0..10 {
        let name = format!(r"\\.\pipe\discord-ipc-{}", index);
        if let Ok(file) = std::fs::OpenOptions::new().read(true).write(true).open(&name) {
            return Some(file);
        }
    }
    None
}

#[cfg(not(windows))]
fn open_pipe() -> Option<std::os::unix::net::UnixStream> {
    let base = std::env::var("XDG_RUNTIME_DIR")
        .or_else(|_| std::env::var("TMPDIR"))
        .unwrap_or_else(|_| "/tmp".to_string());
    for index in 0..10 {
        let path = format!("{}/discord-ipc-{}", base.trim_end_matches('/'), index);
        if let Ok(stream) = std::os::unix::net::UnixStream::connect(&path) {
            return Some(stream);
        }
    }
    None
}

#[cfg(windows)]
type Pipe = std::fs::File;

#[cfg(not(windows))]
type Pipe = std::os::unix::net::UnixStream;

pub struct DiscordRpc {
    pipe: Option<Pipe>,
    application_id: String,
    nonce: u64,
    last_sent: Option<Instant>,
    last_payload: Option<String>,
    last_attempt: Option<Instant>,
    pub connected: bool,
}

impl DiscordRpc {
    pub fn new(application_id: String) -> Self {
        Self {
            pipe: None,
            application_id,
            nonce: 0,
            last_sent: None,
            last_payload: None,
            last_attempt: None,
            connected: false,
        }
    }

    pub fn set_application_id(&mut self, id: String) {
        if id != self.application_id {
            self.application_id = id;
            self.disconnect();
        }
    }

    fn next_nonce(&mut self) -> String {
        self.nonce = self.nonce.wrapping_add(1);
        format!("coffee-{}", self.nonce)
    }

    fn write_frame(&mut self, opcode: u32, payload: &str) -> Result<(), String> {
        let pipe = self.pipe.as_mut().ok_or_else(|| "not connected".to_string())?;
        let bytes = payload.as_bytes();
        let mut frame = Vec::with_capacity(8 + bytes.len());
        frame.extend_from_slice(&opcode.to_le_bytes());
        frame.extend_from_slice(&(bytes.len() as u32).to_le_bytes());
        frame.extend_from_slice(bytes);
        pipe.write_all(&frame).map_err(|e| e.to_string())?;
        pipe.flush().map_err(|e| e.to_string())
    }

    fn read_frame(&mut self) -> Result<(u32, String), String> {
        let pipe = self.pipe.as_mut().ok_or_else(|| "not connected".to_string())?;
        let mut header = [0u8; 8];
        pipe.read_exact(&mut header).map_err(|e| e.to_string())?;
        let opcode = u32::from_le_bytes([header[0], header[1], header[2], header[3]]);
        let length = u32::from_le_bytes([header[4], header[5], header[6], header[7]]) as usize;
        if length > 1024 * 64 {
            return Err("frame too large".to_string());
        }
        let mut body = vec![0u8; length];
        pipe.read_exact(&mut body).map_err(|e| e.to_string())?;
        Ok((opcode, String::from_utf8_lossy(&body).to_string()))
    }

    pub fn connect(&mut self) -> Result<(), String> {
        if self.connected {
            return Ok(());
        }
        if let Some(last) = self.last_attempt {
            if last.elapsed() < RECONNECT_INTERVAL {
                return Err("waiting before reconnect".to_string());
            }
        }
        self.last_attempt = Some(Instant::now());

        let pipe = open_pipe().ok_or_else(|| "discord is not running".to_string())?;
        self.pipe = Some(pipe);

        let handshake = json!({ "v": 1, "client_id": self.application_id }).to_string();
        self.write_frame(OP_HANDSHAKE, &handshake)?;

        let (opcode, body) = self.read_frame()?;
        if opcode == OP_CLOSE {
            self.pipe = None;
            return Err(format!("discord rejected the handshake: {}", body));
        }

        self.connected = true;
        self.last_payload = None;
        Ok(())
    }

    pub fn disconnect(&mut self) {
        self.pipe = None;
        self.connected = false;
        self.last_payload = None;
        self.last_sent = None;
    }

    fn send_activity(&mut self, activity: serde_json::Value) -> Result<(), String> {
        let nonce = self.next_nonce();
        let payload = json!({
            "cmd": "SET_ACTIVITY",
            "nonce": nonce,
            "args": { "pid": std::process::id(), "activity": activity }
        })
        .to_string();

        let exchanged = self
            .write_frame(OP_FRAME, &payload)
            .and_then(|()| self.read_frame());

        match exchanged {
            Ok((OP_CLOSE, body)) => {
                self.disconnect();
                Err(format!("discord closed the connection: {}", body))
            }
            Ok((_, body)) => {
                let reply: serde_json::Value = serde_json::from_str(&body).unwrap_or_default();
                if reply["evt"] == "ERROR" {
                    Err(format!("discord rejected the activity: {}", reply["data"]))
                } else {
                    Ok(())
                }
            }
            Err(error) => {
                self.disconnect();
                Err(error)
            }
        }
    }

    pub fn clear(&mut self) -> Result<(), String> {
        if !self.connected || self.last_payload.is_none() {
            return Ok(());
        }
        self.last_payload = None;
        self.send_activity(serde_json::Value::Null)
    }

    pub fn set_presence(&mut self, presence: &Presence, show_art: bool, show_time: bool) -> Result<(), String> {
        if !self.connected {
            self.connect()?;
        }

        let mut activity = json!({
            "type": ACTIVITY_LISTENING,
            "details": discord_text(&presence.title).unwrap_or_else(|| "Unknown track".to_string()),
            "state": discord_text(&presence.artist)
                .and_then(|artist| discord_text(&format!("by {}", artist)))
                .unwrap_or_else(|| "Unknown artist".to_string()),
        });

        if show_art {
            let mut assets = match presence.art_url.as_ref() {
                Some(url) => json!({
                    "large_image": url,
                    "small_image": ASSET_KEY,
                    "small_text": "Coffee"
                }),
                None => json!({ "large_image": ASSET_KEY }),
            };
            if let Some(album) = discord_text(&presence.album) {
                assets["large_text"] = json!(album);
            }
            activity["assets"] = assets;
        }

        if show_time && presence.playing && presence.duration_ms > 0 {
            let now = SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .map(|d| d.as_millis() as i64)
                .unwrap_or(0);
            let start = now - presence.position_ms.max(0);
            let end = start + presence.duration_ms;
            activity["timestamps"] = json!({ "start": start, "end": end });
        }

        let fingerprint = format!(
            "{}|{}|{}|{}|{}|{}|{}|{}",
            presence.title,
            presence.artist,
            presence.album,
            presence.playing,
            presence.duration_ms,
            presence.art_url.as_deref().unwrap_or(""),
            show_art,
            show_time
        );

        let unchanged = self.last_payload.as_deref() == Some(fingerprint.as_str());
        let recent = self
            .last_sent
            .is_some_and(|last| last.elapsed() < MIN_INTERVAL);
        if unchanged && recent {
            return Ok(());
        }

        self.send_activity(activity)?;
        self.last_payload = Some(fingerprint);
        self.last_sent = Some(Instant::now());
        Ok(())
    }
}
