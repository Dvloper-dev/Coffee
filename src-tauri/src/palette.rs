use serde::Serialize;
use std::path::Path;

const SAMPLE_EDGE: u32 = 192;
const QUALITY: u8 = 5;
const MAX_COLORS: u8 = 12;

#[derive(Debug, thiserror::Error)]
pub enum PaletteError {
    #[error("image could not be read: {0}")]
    Decode(String),
    #[error("no colors could be extracted")]
    Empty,
}

#[derive(Debug, Clone, Serialize)]
pub struct Swatch {
    pub hex: String,
    pub r: u8,
    pub g: u8,
    pub b: u8,
    pub hue: f32,
    pub saturation: f32,
    pub lightness: f32,
    pub luminance: f32,
    pub weight: f32,
}

#[derive(Debug, Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Theme {
    pub swatches: Vec<Swatch>,
    pub dominant: String,
    pub accent: String,
    pub accent_soft: String,
    pub accent_contrast: String,
    pub complement: String,
    pub surface: String,
    pub surface_raised: String,
    pub surface_sunken: String,
    pub border: String,
    pub text_primary: String,
    pub text_secondary: String,
    pub text_muted: String,
    pub scrim: String,
    pub glow: String,
    pub image_luminance: f32,
    pub image_is_light: bool,
}

fn srgb_channel_to_linear(c: f32) -> f32 {
    if c <= 0.04045 {
        c / 12.92
    } else {
        ((c + 0.055) / 1.055).powf(2.4)
    }
}

fn relative_luminance(r: u8, g: u8, b: u8) -> f32 {
    let rl = srgb_channel_to_linear(r as f32 / 255.0);
    let gl = srgb_channel_to_linear(g as f32 / 255.0);
    let bl = srgb_channel_to_linear(b as f32 / 255.0);
    0.2126 * rl + 0.7152 * gl + 0.0722 * bl
}

fn rgb_to_hsl(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let rf = r as f32 / 255.0;
    let gf = g as f32 / 255.0;
    let bf = b as f32 / 255.0;
    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let l = (max + min) / 2.0;
    let delta = max - min;
    if delta <= f32::EPSILON {
        return (0.0, 0.0, l);
    }
    let s = if l > 0.5 {
        delta / (2.0 - max - min)
    } else {
        delta / (max + min)
    };
    let mut h = if max == rf {
        ((gf - bf) / delta).rem_euclid(6.0)
    } else if max == gf {
        (bf - rf) / delta + 2.0
    } else {
        (rf - gf) / delta + 4.0
    };
    h *= 60.0;
    if h < 0.0 {
        h += 360.0;
    }
    (h, s, l)
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (u8, u8, u8) {
    let h = h.rem_euclid(360.0);
    let s = s.clamp(0.0, 1.0);
    let l = l.clamp(0.0, 1.0);
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - (((h / 60.0) % 2.0) - 1.0).abs());
    let m = l - c / 2.0;
    let sector = (h / 60.0) as u32;
    let (r1, g1, b1) = match sector {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    let to_byte = |v: f32| (((v + m) * 255.0).round().clamp(0.0, 255.0)) as u8;
    (to_byte(r1), to_byte(g1), to_byte(b1))
}

fn hex(r: u8, g: u8, b: u8) -> String {
    format!("#{:02X}{:02X}{:02X}", r, g, b)
}

fn hsl_hex(h: f32, s: f32, l: f32) -> String {
    let (r, g, b) = hsl_to_rgb(h, s, l);
    hex(r, g, b)
}

fn rgba(r: u8, g: u8, b: u8, a: f32) -> String {
    format!("rgba({}, {}, {}, {:.3})", r, g, b, a.clamp(0.0, 1.0))
}

fn contrast_ratio(a: f32, b: f32) -> f32 {
    let (hi, lo) = if a > b { (a, b) } else { (b, a) };
    (hi + 0.05) / (lo + 0.05)
}

fn hue_distance(a: f32, b: f32) -> f32 {
    let d = (a - b).abs().rem_euclid(360.0);
    d.min(360.0 - d)
}

fn score_cmp(a: f32, b: f32) -> std::cmp::Ordering {
    a.partial_cmp(&b).unwrap_or(std::cmp::Ordering::Equal)
}

fn make_swatch(r: u8, g: u8, b: u8, weight: f32) -> Swatch {
    let (h, s, l) = rgb_to_hsl(r, g, b);
    Swatch {
        hex: hex(r, g, b),
        r,
        g,
        b,
        hue: h,
        saturation: s,
        lightness: l,
        luminance: relative_luminance(r, g, b),
        weight,
    }
}

pub fn extract(path: &Path) -> Result<Theme, PaletteError> {
    let img = image::open(path).map_err(|e| PaletteError::Decode(e.to_string()))?;
    let small = img.thumbnail(SAMPLE_EDGE, SAMPLE_EDGE).to_rgb8();
    let pixels = small.as_raw();
    if pixels.len() < 3 {
        return Err(PaletteError::Empty);
    }

    let mut total = 0.0f64;
    let mut count = 0u64;
    for chunk in pixels.chunks_exact(3) {
        total += relative_luminance(chunk[0], chunk[1], chunk[2]) as f64;
        count += 1;
    }
    let mean_luminance = (total / count.max(1) as f64) as f32;

    let colors = color_thief::get_palette(pixels, color_thief::ColorFormat::Rgb, QUALITY, MAX_COLORS)
        .map_err(|_| PaletteError::Empty)?;
    if colors.is_empty() {
        return Err(PaletteError::Empty);
    }

    let len = colors.len() as f32;
    let swatches: Vec<Swatch> = colors
        .iter()
        .enumerate()
        .map(|(i, c)| make_swatch(c.r, c.g, c.b, 1.0 - (i as f32 / len)))
        .collect();

    let dominant = swatches[0].clone();

    let vibrance = |s: &Swatch| s.saturation * 1.6 + s.weight * 0.6 - (s.lightness - 0.55).abs();
    let accent_source = swatches
        .iter()
        .filter(|s| s.saturation > 0.18 && s.lightness > 0.12 && s.lightness < 0.92)
        .max_by(|a, b| score_cmp(vibrance(a), vibrance(b)))
        .cloned()
        .unwrap_or_else(|| dominant.clone());

    let complement_source = swatches
        .iter()
        .filter(|s| s.saturation > 0.12)
        .max_by(|a, b| {
            score_cmp(
                hue_distance(a.hue, accent_source.hue),
                hue_distance(b.hue, accent_source.hue),
            )
        })
        .cloned()
        .unwrap_or_else(|| accent_source.clone());

    let shell_hue = dominant.hue;
    let shell_sat = (dominant.saturation * 0.55).clamp(0.10, 0.38);

    let accent_h = accent_source.hue;
    let accent_s = accent_source.saturation.clamp(0.45, 0.95);
    let accent_l = accent_source.lightness.clamp(0.52, 0.68);
    let accent_rgb = hsl_to_rgb(accent_h, accent_s, accent_l);
    let accent_lum = relative_luminance(accent_rgb.0, accent_rgb.1, accent_rgb.2);

    let accent_contrast = if contrast_ratio(accent_lum, 0.0) > contrast_ratio(accent_lum, 1.0) {
        hsl_hex(shell_hue, 0.30, 0.06)
    } else {
        hsl_hex(shell_hue, 0.08, 0.97)
    };

    let scrim_rgb = hsl_to_rgb(shell_hue, shell_sat, 0.06);

    Ok(Theme {
        dominant: dominant.hex.clone(),
        accent: hsl_hex(accent_h, accent_s, accent_l),
        accent_soft: hsl_hex(accent_h, accent_s.clamp(0.30, 0.70), 0.26),
        accent_contrast,
        complement: hsl_hex(
            complement_source.hue,
            complement_source.saturation.clamp(0.40, 0.90),
            complement_source.lightness.clamp(0.50, 0.70),
        ),
        surface: hsl_hex(shell_hue, shell_sat, 0.085),
        surface_raised: hsl_hex(shell_hue, shell_sat * 0.9, 0.135),
        surface_sunken: hsl_hex(shell_hue, shell_sat, 0.055),
        border: hsl_hex(shell_hue, shell_sat * 0.8, 0.22),
        text_primary: hsl_hex(shell_hue, 0.12, 0.96),
        text_secondary: hsl_hex(shell_hue, 0.10, 0.74),
        text_muted: hsl_hex(shell_hue, 0.10, 0.52),
        scrim: rgba(scrim_rgb.0, scrim_rgb.1, scrim_rgb.2, 0.55),
        glow: rgba(accent_rgb.0, accent_rgb.1, accent_rgb.2, 0.32),
        image_luminance: mean_luminance,
        image_is_light: mean_luminance > 0.32,
        swatches,
    })
}
