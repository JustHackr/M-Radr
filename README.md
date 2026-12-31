<div align="center">
  <img src="assets/icon/icon.png" alt="M-Radr app icon" width="96">
  <h1>M-Radr</h1>
  <p><strong>YouTube Music in a fast, native desktop app — a feature-packed fork of <a href="https://github.com/grapedjuice/aeri">Aeri</a>.</strong></p>
  <p>Built in Rust with <code>egui</code> and <code>rodio</code>. No Electron, no embedded browser player, native Windows, macOS, and Linux builds, plus Spotify-style Playlist Mix mode, Nintendo 3DS Sound visualizers, and ordered album playback.</p>
  <p><sub>M-Radr is a fork of <a href="https://github.com/grapedjuice/aeri">Aeri</a> (formerly <code>ytm-rs</code>). To preserve compatibility with existing configs and OS packages, the binary and internal data folders still use <code>ytm-rs</code>.</sub></p>

  <p>
    <a href="https://github.com/JustHackr/M-Radr/releases/latest"><img src="https://img.shields.io/github/v/release/JustHackr/M-Radr?style=flat-square&color=ff4e45" alt="Latest release"></a>
    <a href="https://github.com/JustHackr/M-Radr/releases"><img src="https://img.shields.io/github/downloads/JustHackr/M-Radr/total?style=flat-square&color=ff4e45" alt="Downloads"></a>
    <img src="https://img.shields.io/badge/platform-Windows%20%7C%20macOS%20%7C%20Linux-333?style=flat-square" alt="Platforms">
    <a href="LICENSE"><img src="https://img.shields.io/github/license/JustHackr/M-Radr?style=flat-square&color=333" alt="License: GPL-3.0"></a>
  </p>

  <p>
    <a href="https://github.com/JustHackr/M-Radr/releases/latest">Download</a> ·
    <a href="#what-m-radr-adds">What's New in M-Radr</a> ·
    <a href="#features">Features</a> ·
    <a href="#installation">Installation</a> ·
    <a href="#building-from-source">Build from source</a> ·
    <a href="#credits--acknowledgements">Credits</a>
  </p>
</div>

<p align="center">
  <img src="docs/readme/v3/hero.webp" alt="M-Radr playing music with synced lyrics and glass theme UI" width="100%">
</p>

## Why M-Radr

Most YouTube Music desktop apps wrap the web player inside a hidden browser. M-Radr (forked from Aeri) renders everything natively in Rust, keeping startup fast and memory usage around **27–40 MB** while playing, and expands Aeri with DJ-style playlist mixing and interactive retro 3DS audio visualizers.

| | M-Radr | YouTube Music in Chrome | Pear Desktop |
| --- | --- | --- | --- |
| Memory with a song playing | **~27–40 MB** | 496 MB | 638 MB |
| Runs a web browser inside | No | Yes | Yes |
| Playlist Mix mode (EQ + filter curves) | **Yes** | No | No |
| Interactive 3DS Sound visualizers | **Yes** | No | No |

## Table of contents

- [Why M-Radr](#why-m-radr)
- [What M-Radr Adds](#what-m-radr-adds)
- [Features](#features)
- [Screenshots](#screenshots)
- [Installation](#installation)
- [Usage](#usage)
- [Building from source](#building-from-source)
- [Notes](#notes)
- [Contributing](#contributing)
- [License](#license)
- [Credits & Acknowledgements](#credits--acknowledgements)

## What M-Radr Adds

On top of upstream [Aeri](https://github.com/grapedjuice/aeri), M-Radr includes:

- **Spotify-Style Playlist Mix Mode:**
  - Toggle **Mix** in any playlist header to estimate BPM and Camelot musical keys from prefetched audio (`src/audio/analyze.rs`) and auto-populate transitions between adjacent tracks.
  - Click any transition pill to open the **Transition Editor** (`src/ui/mix_editor.rs`) with `Auto`, `Fade`, `Rise`, and `Cut` presets, adjustable overlap duration, interactive curve editors for **Volume**, **3-Band EQ (Low / Mid / High)**, and **Low-Pass / High-Pass filter sweeps**, plus a **Preview Transition** audition button.
  - Real-time sample-accurate DSP curves (`src/audio/transition_dsp.rs`) integrated directly into the `rodio` playback/crossfade pipeline, persisted per playlist ID.
- **Nintendo 3DS Sound-Inspired Audio Visualizers:**
  - Lock-free 2048-sample PCM audio tap + `rustfft` 32-band logarithmic analyzer (`src/audio/tap.rs`) computing `kick_punch`, `snare_flash`, `smooth_energy`, and spectral bands with zero audio-thread blocking.
  - Interactive presets (`src/ui/visualizer_3ds.rs`) selectable right from the bottom hotbar in **Now playing** or **Settings › Appearance**:
    - **3DS Star Wing (`StarFox3DS`)**: Super-FX canyon, snow-capped mountains, corridor slats, target rings, cursor/`WASD` Arwing steering, and `Space`/click twin lasers that shatter beat-synced octahedrons.
    - **3DS Excitebike (`Excitebike3DS`)**: 4-lane dirt track with stadium crowd stands, audio-sculpted jumps, wheelies, `Q`/`E` or click boosts, finish arch & trophy, and a 10% track-load easter egg cyclist.
    - **3DS Soccer LCD (`GameAndWatch3DS`)**: Playable Game & Watch soccer juggler with `3×5` dot-matrix scoreboard and `A`/`D`, Arrow, or click controls.
    - **3DS Clockwork (`Clockwork3DS`)**: Interlocking mechanical cog wheels and an analog dial with an audio-reactive frequency sweep wedge.
    - **3DS Cyber Grid (`CyberGrid3DS`)**: Synthwave horizon sun with 32-band mountain terrain grid.
    - **3DS Kaleidoscope (`Kaleidoscope3DS`)**: 8-fold counter-rotating geometric crystal mandala with Bezier ribbons and motion trails.
    - **Previous (Test) Modes**: `Test: Tunnel`, `Test: Starfield`, `Test: Ocean`, and `Test: Skyline`.
  - Dynamic **Album Colors** (up to 3 dominant colors extracted from album cover art) or **Retro Neon** palette, cursor parallax, and adjustable background dimness (`0%–85%`) with edge vignette so lyrics stay crisp.
- **Ordered Album Playback Setting:**
  - Albums play strictly in track order by default, even if shuffle was previously enabled on a playlist.
  - Opt-in **Shuffle albums** toggle (and **Shuffle only unplayed album tracks**) in **Settings › Playback**.

## Features

**Listening**
- **Your music feed:** Listen again, Quick picks, personalized mixes, and mood filters (refresh with `F5`).
- **Explore and search:** New releases, charts, and search across songs, albums, artists, and playlists. Paste links from YouTube Music, YouTube, or Spotify to play songs or open albums.
- **Your library:** Liked songs, saved albums and playlists, history, local audio uploads, playlist editing with drag-and-drop ordering, and optional podcasts.
- **Playback:** Queue, song radio, shuffle and Smart shuffle, repeat, autoplay, gapless playback, crossfade, A-B repeat, sleep timer, and Skip silence.
- **Sound:** Volume normalization, 10-band equalizer with presets, playback speed (with pitch preservation), transpose, reverb, crossfeed, mono, and balance.
- **Play on:** Local speakers/headphones, AirPlay, or Chromecast devices on your network.
- **Custom audio sources & downloads:** Add external audio sources in **Settings › Playback › Sources**, or download tracks cleanly as `.m4a`, `.opus`, or `.mp3` with embedded cover art and lyrics.
- **SponsorBlock & song recognition:** Automatically skips non-music segments in music videos and includes experimental audio fingerprinting in search.

**Lyrics and Looks**
- **Karaoke & synced lyrics:** Word-by-word lyrics with fallback providers (LRCLIB, Unison, YouTube Music), romanization, translations, and timing offsets.
- **Sing mode:** Vocal reduction/isolation running locally after a one-time model download.
- **Themes & customization:** Built-in light/dark themes plus community CSS-inspired presets, custom accents, custom fonts, frosted glass, and `theme.conf` support.

**Desktop & Together**
- **Listen together:** Share a jam code/link and listen in sync with friends.
- **Spotify transfer, Last.fm, ListenBrainz & Discord:** Transfer playlists/likes, scrobble plays, and show Rich Presence.
- **Desktop integration:** System media controls, tray icon, close-to-tray (including Wayland), mini player, global shortcuts, command palette (`Ctrl+K`), 23 languages, proxy support, and automatic background updates.

## Screenshots

<p align="center">
  <img src="docs/readme/v3/themes-grid.webp" alt="Themes and synced lyrics view" width="100%">
</p>

<p align="center">
  <img src="docs/readme/v3/features.webp" alt="Home, Listen together, Up next queue, equalizer, mini player, and Discord preview" width="100%">
</p>

## Installation

Prebuilt binaries and installers for **Windows**, **macOS**, and **Linux** are published on the [Releases page](https://github.com/JustHackr/M-Radr/releases). Once installed, M-Radr checks [JustHackr/M-Radr releases](https://github.com/JustHackr/M-Radr/releases) for updates automatically (or switch to nightly builds in **Settings › About › Updates**).

If GitHub API rate limits update checks on a shared IP/VPN, create a public-only [personal access token](https://github.com/settings/personal-access-tokens/new) and set `YTM_GITHUB_TOKEN`.

<details open>
<summary><b>Windows (x64 & ARM64)</b></summary>

Download `m-radr-setup-<version>.exe` (Intel/AMD 64-bit) or `m-radr-setup-<version>-arm64.exe` (Windows on ARM) from the [latest release](https://github.com/JustHackr/M-Radr/releases/latest) and run it.

- Installs for the current user with no administrator prompt required.
- Adds a Start menu shortcut and Windows Settings uninstall entry.
- Portable build: download `m-radr-portable-<version>.zip` (or `-arm64.zip`), extract anywhere, and run `ytm-rs.exe` (settings are stored alongside it while `portable.txt` is present).

</details>

<details open>
<summary><b>Linux (x86_64 & ARM64)</b></summary>

**Quick user install script (self-updating):**

```sh
curl -fsSL https://raw.githubusercontent.com/JustHackr/M-Radr/main/linux/install.sh | sh
```

This installs M-Radr in `~/.local/lib/ytm-rs` with a `ytm-rs` command and desktop menu entry, and installs missing runtime dependencies (`webkit2gtk-4.1`, `gtk3`, `alsa`, `libxkbcommon-x11`, `gst-plugins-good`, `desktop-file-utils`). To uninstall: `~/.local/lib/ytm-rs/install.sh --uninstall`.

**Distribution packages (from the [latest release](https://github.com/JustHackr/M-Radr/releases/latest)):**

- **Debian / Ubuntu:**
  ```sh
  sudo apt install ./m-radr_<version>_amd64.deb
  ```
- **Arch Linux:**
  ```sh
  sudo pacman -U ./m-radr-<version>-1-x86_64.pkg.tar.zst
  ```
- **Fedora / openSUSE:**
  ```sh
  sudo dnf install ./m-radr-<version>-1.x86_64.rpm
  # openSUSE: sudo zypper install --allow-unsigned-rpm ./m-radr-<version>-1.x86_64.rpm
  ```
- **AppImage (`x86_64` and `aarch64`, glibc 2.35+):**
  ```sh
  chmod +x m-radr-<version>-linux-x86_64.AppImage
  ./m-radr-<version>-linux-x86_64.AppImage
  ```
- **Portable tarball:** extract `m-radr-portable-<version>-linux-x86_64.tar.gz` and run `./ytm-rs`.

For Aeri Link local phone pairing, allow TCP port `26541` on your firewall (`sudo ufw allow 26541/tcp` or `sudo firewall-cmd --permanent --add-port=26541/tcp && sudo firewall-cmd --reload`).

</details>

<details>
<summary><b>macOS (Apple Silicon & Intel)</b></summary>

Download `m-radr-setup-<version>-macos-aarch64.dmg` (Apple Silicon) or `m-radr-setup-<version>-macos-x86_64.dmg` (Intel), open it, and drag **ytm-rs.app** (displayed as **M-Radr**) to **Applications**. Requires macOS 11 or later.

Since releases are ad-hoc signed rather than notarized, clear quarantine on first launch:

```sh
xattr -dr com.apple.quarantine /Applications/ytm-rs.app
```

</details>

## Usage

| To… | Do this |
| --- | --- |
| **Mix playlists** | Open any playlist, toggle **Mix** in the header, and click any transition pill to customize overlap, EQ, and filter curves. |
| **Use 3DS visualizers** | Open **Now playing**, then click the sparkles icon in the bottom player hotbar (or visit **Settings › Appearance**) to pick a preset, palette, and dimness. |
| **Play albums in order** | Albums play tracks sequentially by default; toggle **Shuffle albums** in **Settings › Playback** if you want to shuffle albums. |
| **Sign in** | **Settings › Account › Sign in with Google** to unlock your personalized feed, library, likes, and history. |
| **Listen together** | Click **Listen together** in the sidebar, start a jam, and share the code or link. |
| **Shape the sound** | **Settings › Equalizer**, **Settings › Sound**, and **Settings › Playback** control EQ, normalization, crossfade, speed, and effects. |

## Building from source

Install the [Rust toolchain](https://rustup.rs/), then clone M-Radr:

```sh
git clone https://github.com/JustHackr/M-Radr.git
cd M-Radr
```

<details open>
<summary><b>Windows</b></summary>

Install the Microsoft C++ Build Tools (MSVC) and optionally [Inno Setup 6](https://jrsoftware.org/isinfo.php) if building the installer:

```powershell
cargo build --release --locked
```

Output binary: `target\release\ytm-rs.exe`.

To package the Windows setup installer:

```powershell
iscc installer\ytm-rs.iss
```

Output installer: `installer\Output\m-radr-setup-<version>.exe`.

</details>

<details open>
<summary><b>Linux</b></summary>

**Debian / Ubuntu:**
```sh
sudo apt install build-essential pkg-config perl nasm libasound2-dev \
  libgtk-3-dev libwebkit2gtk-4.1-dev libxdo-dev libdbus-1-dev
cargo build --release --locked
```

**Fedora:**
```sh
sudo dnf install gcc gcc-c++ make pkgconfig perl nasm alsa-lib-devel \
  gtk3-devel webkit2gtk4.1-devel libxdo-devel dbus-devel
cargo build --release --locked
```

**Arch Linux:**
```sh
sudo pacman -S --needed base-devel pkgconf perl nasm alsa-lib gtk3 \
  webkit2gtk-4.1 xdotool dbus
cargo build --release --locked
```

Output binary: `target/release/ytm-rs`. Run `sh linux/deb.sh target/release/ytm-rs <version> out` to build a `.deb`, or `sh linux/install.sh` from a staged tarball to install locally.

</details>

<details>
<summary><b>macOS</b></summary>

Install Xcode Command Line Tools (`xcode-select --install`), then build and bundle:

```sh
MACOSX_DEPLOYMENT_TARGET=11.0 cargo build --release --locked
sh macos/bundle.sh target/release/ytm-rs "$(grep -m1 '^version' Cargo.toml | cut -d'"' -f2)" out
```

Output bundle: `out/ytm-rs.app`.

</details>

Optional build-time Last.fm API keys can be passed via `YTM_LASTFM_API_KEY` and `YTM_LASTFM_API_SECRET`.

### Listen together relay

The Cloudflare Worker relay lives in `server/` (`npx wrangler dev --local`, launched with `YTM_JAM_SERVER=ws://127.0.0.1:8787`). By default, M-Radr connects to the hosted relay.

## Notes

- **Lyrics sources notice:** Per upstream Aeri policy, Aeri's private paid `lyrics.aerimusic.app` proxy is strictly reserved for official upstream Aeri releases. M-Radr builds without Aeri's private proxy key and uses public lyrics providers (LRCLIB, Unison, YouTube Music) directly.
- M-Radr is an unofficial client. Changes to YouTube Music or third-party services can affect playback, sign-in, or lyrics.
- Audio playback, visualizer rendering, and Mix DSP run completely natively on your machine.

## Contributing

Found a bug or have an idea for M-Radr? [Open an issue](https://github.com/JustHackr/M-Radr/issues) or submit a pull request. See [CONTRIBUTING.md](CONTRIBUTING.md) and [TRANSLATING.md](TRANSLATING.md).

## License

M-Radr is licensed under [GPL-3.0](LICENSE).

## Credits & Acknowledgements

- **Upstream project — [Aeri (`grapedjuice/aeri`)](https://github.com/grapedjuice/aeri) by grapedjuice:** M-Radr is a fork of Aeri. Huge thanks to grapedjuice and all [Aeri contributors](https://github.com/grapedjuice/aeri/graphs/contributors) for building the native Rust YouTube Music client, renderer, audio engine, themes, lyrics stack, and cross-platform packaging.
- **M-Radr author:** [JustHackr](https://github.com/JustHackr) — Playlist Mix mode (BPM/key analysis & interactive transition curves), Nintendo 3DS Sound-inspired audio visualizers, and ordered album playback controls.
- [egui](https://github.com/emilk/egui) for the immediate-mode UI and `egui::Mesh` rendering, [rodio](https://github.com/RustAudio/rodio), [rustfft](https://github.com/ejmahler/RustFFT), and Symphonia for audio & DSP.
- [Better Lyrics](https://github.com/better-lyrics) for the Kawarp animated backdrop and theme inspirations.
- [SongRec](https://github.com/marin-m/SongRec) (GPL-3.0) for audio fingerprinting, [yt-dlp/ejs](https://github.com/yt-dlp/ejs) for stream signature solving, and [Lindera](https://github.com/lindera/lindera) + IPADIC / UniDic for Japanese romanization.
- Fonts: Inter, DM Sans, Google Sans Flex, Figtree, Instrument Sans (SIL OFL 1.1) · Icons: Lucide (ISC).
