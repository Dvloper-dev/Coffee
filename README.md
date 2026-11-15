# Coffee

A local music player for Windows built with Rust and Tauri. Your library, your background image, your fonts, and an audio chain that goes considerably further than a tone control.

## What it does

**Playback** sits on a Web Audio graph rather than a plain audio element, so every effect is live and gapless to adjust:

- **Bass multiplier** from 0.1x to 10x. A true amplitude multiplier on a low shelf at 110 Hz, so 1x is flat and 10x is +20 dB. A limiter catches the clipping that implies, and you can switch it off.
- **Speed** from 0.5x to 2.0x, with a toggle for whether pitch follows. Off gives you the slowed and sped up sound, on changes tempo alone.
- **Reverb** with an impulse response generated at runtime, so there are no files to ship. Mix and room size are separate controls.
- **Five band equalizer** at 60, 230, 910, 3600 and 14000 Hz, plus a preamp.

**Library** is a SQLite index built from your music folder. Tags, duration and embedded cover art are read on scan. Removing a track from the library and deleting the file are separate, deliberate actions.

**Playlists** hold references, never copies, and can carry their own cover image.

**Download** takes a link, runs yt-dlp, and writes audio straight into the library, then rescans so it appears without a restart.

**Lyrics** come from LRCLIB. Synced lyrics scroll with the track and the current line is shown large and centered on the home screen. Results are cached on disk.

**Discord** presence reads as Listening to Coffee rather than Playing, over a hand written IPC client.

**The interface** sits directly on your background image with no panel behind it, and fades away entirely after a few seconds so the image is all that is left. Any movement brings it back.

## Requirements

- Windows 10 or 11
- [yt-dlp](https://github.com/yt-dlp/yt-dlp) and [ffmpeg](https://ffmpeg.org) on PATH, for downloads only

Keep yt-dlp current. YouTube changes its delivery regularly and older builds start returning HTTP 403 on the media URL.

## Building

```
npm install
npm run tauri dev
npm run tauri build
```

The Rust toolchain must be able to target your machine. On a memory constrained system the dev profile already disables debug info, because the Windows crates are large enough to exhaust the compiler's stack otherwise.

## Configuration

Settings live in `settings.json` under the app data directory and are also editable from the Settings screen. Fonts dropped into the fonts folder appear in the font pickers. The background image, its focal point, blur and brightness are all per image.

The Discord application ID in the settings file is a public identifier. Coffee never uses or stores a client secret, because Rich Presence over the local IPC socket does not need one.

## Licence

GPL-3.0-only. See [LICENSE](LICENSE).

yt-dlp and ffmpeg are invoked as separate processes and are not linked into the binary.
