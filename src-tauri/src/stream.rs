use crate::db;
use crate::AppState;
use std::time::Duration;
use tauri::{Manager, State, UriSchemeContext, UriSchemeResponder, Wry};

/// Keep this many stream links around so seeking still works for recent songs.
const STREAM_LIMIT: usize = 64;

pub fn protocol_scheme() -> &'static str {
    "coffee"
}

fn public_url(token: &str) -> String {
    #[cfg(windows)]
    {
        format!("http://coffee.localhost/stream/{}", token)
    }
    #[cfg(not(windows))]
    {
        format!("coffee://localhost/stream/{}", token)
    }
}

fn remember(state: &AppState, link: String) -> String {
    let Ok(mut streams) = state.streams.lock() else {
        return String::new();
    };

    let mut token = format!("t{:x}", db::now());
    while streams.iter().any(|(key, _)| *key == token) {
        token.push('a');
    }

    streams.push((token.clone(), link));
    while streams.len() > STREAM_LIMIT {
        streams.remove(0);
    }
    token
}

fn lookup(state: &AppState, token: &str) -> Option<String> {
    let streams = state.streams.lock().ok()?;
    streams
        .iter()
        .find(|(key, _)| key == token)
        .map(|(_, link)| link.clone())
}

/// Resolves a playable link and returns the local proxy address.
#[tauri::command]
pub async fn ytmusic_stream(
    state: State<'_, AppState>,
    video_id: String,
) -> Result<String, String> {
    let link = crate::ytmusic::stream_link(&video_id).await?;
    let token = remember(&state, link);
    if token.is_empty() {
        return Err("could not keep the stream link".to_string());
    }
    Ok(public_url(&token))
}

fn text_response(status: u16, message: &str) -> tauri::http::Response<Vec<u8>> {
    let builder = tauri::http::Response::builder()
        .status(status)
        .header("content-type", "text/plain; charset=utf-8")
        .header("access-control-allow-origin", "*");
    match builder.body(message.as_bytes().to_vec()) {
        Ok(response) => response,
        Err(_) => tauri::http::Response::new(Vec::new()),
    }
}

/// Serves audio in small pieces so playback starts before the whole song is read.
const CHUNK: u64 = 1_048_576;

fn forward_range(range: Option<&str>, chunk: u64) -> String {
    let last_chunk_byte = chunk.saturating_sub(1);
    let Some(spec) = range.and_then(|value| value.trim().strip_prefix("bytes=")) else {
        return format!("bytes=0-{}", last_chunk_byte);
    };

    let mut parts = spec.splitn(2, '-');
    let start = parts
        .next()
        .and_then(|value| value.trim().parse::<u64>().ok());
    let end = parts
        .next()
        .and_then(|value| value.trim().parse::<u64>().ok());

    let Some(start) = start else {
        return format!("bytes=0-{}", last_chunk_byte);
    };

    let stop = end
        .map(|end| end.min(start.saturating_add(last_chunk_byte)))
        .unwrap_or_else(|| start.saturating_add(last_chunk_byte));
    format!("bytes={}-{}", start, stop)
}

async fn proxy(link: &str, range: Option<String>) -> tauri::http::Response<Vec<u8>> {
    let client = match reqwest::Client::builder()
        .connect_timeout(Duration::from_secs(10))
        .build()
    {
        Ok(client) => client,
        Err(error) => return text_response(500, &error.to_string()),
    };

    let request = client
        .get(link)
        .header("user-agent", crate::ytmusic::STREAM_AGENT)
        .header("accept", "*/*")
        .header("range", forward_range(range.as_deref(), CHUNK));

    let response = match request.send().await {
        Ok(response) => response,
        Err(error) => return text_response(502, &error.to_string()),
    };

    let status = response.status().as_u16();
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .map(str::to_string);
    let content_range = response
        .headers()
        .get("content-range")
        .and_then(|value| value.to_str().ok())
        .map(str::to_string);

    let body = match response.bytes().await {
        Ok(bytes) => bytes,
        Err(error) => return text_response(502, &error.to_string()),
    };

    let mut builder = tauri::http::Response::builder()
        .status(status)
        .header("access-control-allow-origin", "*")
        .header("access-control-expose-headers", "content-range, content-length, accept-ranges")
        .header("accept-ranges", "bytes");

    if let Some(value) = content_type {
        builder = builder.header("content-type", value);
    }
    if let Some(value) = content_range {
        builder = builder.header("content-range", value);
    }

    match builder.body(body.to_vec()) {
        Ok(response) => response,
        Err(error) => text_response(500, &error.to_string()),
    }
}

/// Serves a resolved song to the audio element through a local, CORS-friendly URL.
pub fn protocol(
    context: UriSchemeContext<'_, Wry>,
    request: tauri::http::Request<Vec<u8>>,
    responder: UriSchemeResponder,
) {
    if request.method() == &tauri::http::Method::OPTIONS {
        let preflight = tauri::http::Response::builder()
            .status(204)
            .header("access-control-allow-origin", "*")
            .header("access-control-allow-methods", "GET, HEAD, OPTIONS")
            .header("access-control-allow-headers", "range")
            .body(Vec::new());
        responder.respond(match preflight {
            Ok(response) => response,
            Err(_) => tauri::http::Response::new(Vec::new()),
        });
        return;
    }

    let path = request.uri().path().trim_start_matches('/').to_string();
    let range = request
        .headers()
        .get("range")
        .and_then(|value| value.to_str().ok())
        .map(str::to_string);

    let token = path.strip_prefix("stream/").unwrap_or("").to_string();
    let link = if token.is_empty() {
        None
    } else {
        lookup(context.app_handle().state::<AppState>().inner(), &token)
    };

    let Some(link) = link else {
        responder.respond(text_response(404, "stream not found"));
        return;
    };

    tauri::async_runtime::spawn(async move {
        responder.respond(proxy(&link, range).await);
    });
}
