use serde::Serialize;
use std::path::Path;

const SAMPLE_EDGE: u32 = 192;
const LIGHT_THRESHOLD: f32 = 0.32;

#[derive(Debug, thiserror::Error)]
pub enum PaletteError {
    #[error("image could not be read: {0}")]
    Decode(String),
    #[error("the image has no pixels")]
    Empty,
}

#[derive(Debug, Clone, Copy, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ImageTone {
    pub luminance: f32,
    pub is_light: bool,
}

fn srgb_to_linear(channel: f32) -> f32 {
    if channel <= 0.04045 {
        channel / 12.92
    } else {
        ((channel + 0.055) / 1.055).powf(2.4)
    }
}

fn relative_luminance(r: u8, g: u8, b: u8) -> f32 {
    0.2126 * srgb_to_linear(r as f32 / 255.0)
        + 0.7152 * srgb_to_linear(g as f32 / 255.0)
        + 0.0722 * srgb_to_linear(b as f32 / 255.0)
}

pub fn read_tone(path: &Path) -> Result<ImageTone, PaletteError> {
    let image = image::open(path).map_err(|e| PaletteError::Decode(e.to_string()))?;
    let sample = image.thumbnail(SAMPLE_EDGE, SAMPLE_EDGE).to_rgb8();
    let pixels = sample.as_raw();

    if pixels.len() < 3 {
        return Err(PaletteError::Empty);
    }

    let mut total = 0.0f64;
    let mut count = 0u64;
    for chunk in pixels.chunks_exact(3) {
        total += relative_luminance(chunk[0], chunk[1], chunk[2]) as f64;
        count += 1;
    }

    let luminance = (total / count.max(1) as f64) as f32;

    Ok(ImageTone {
        luminance,
        is_light: luminance > LIGHT_THRESHOLD,
    })
}
