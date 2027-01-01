//! M-Radr / ytm-rs: shared library for the desktop app and the Android/iOS ports.
//!
//! Desktop builds keep `src/main.rs` as the windowed entry. Android loads this crate as
//! a `cdylib` (`android_main`). iOS links the same library and calls [`run`].

#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// First: its tr! is used everywhere after.
#[macro_use]
mod i18n;
mod appicon;
mod autostart;
mod fullscreen;
mod dash;
mod hls;
mod proxy;
mod quality;
mod raster;
mod recap;
mod renderer;
mod rtss;
mod aerilink;
mod airplay;
mod chromecast;
mod art;
mod audio;
mod awake;
mod backdrop;
mod backend;
mod bidi;
mod audio_cache;
mod cache;
mod canvas;
mod covers;
mod deeplink;
mod destination;
mod discord;
mod dns;
mod elsewhere;
#[cfg(target_os = "macos")]
mod dock_icon;
mod downloads;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod hotkeys;
#[cfg(any(target_os = "android", target_os = "ios"))]
#[path = "mobile/hotkeys.rs"]
mod hotkeys;
mod images;
mod jam;
mod japanese;
mod innertube;
mod h264;
mod jsc;
mod heatmap;
mod history;
mod hook;
mod lastfm;
mod scrobble_store;
#[cfg(test)]
mod scrobble_tests;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod login;
#[cfg(any(target_os = "android", target_os = "ios"))]
#[path = "mobile/login.rs"]
mod login;
mod link;
mod listenbrainz;
mod locale;
mod lookups;
mod lyrics;
mod lyrics_cache;
#[cfg(target_os = "macos")]
mod macos;
mod m4a;
mod mp3;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod media;
#[cfg(any(target_os = "android", target_os = "ios"))]
#[path = "mobile/media.rs"]
mod media;
mod mix;
mod model;
mod node;
mod notify;
mod occluded;
mod open;
mod opus;
mod playlist_export;
mod preset;
mod recognize;
mod remote;
mod shader;
mod sing;
mod sources;
mod sponsorblock;
mod stream;
mod theme;
mod themes_site;
mod transfer;
mod translate;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod tray;
#[cfg(any(target_os = "android", target_os = "ios"))]
#[path = "mobile/tray.rs"]
mod tray;
mod trim;
#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod turnstile;
#[cfg(any(target_os = "android", target_os = "ios"))]
#[path = "mobile/turnstile.rs"]
mod turnstile;
mod tv;
mod ui;
mod update;
mod video;
mod waveform;
mod webmusic;
mod ytdlp;
mod ytm;
mod vault;
mod ytmapi;

#[cfg(not(any(target_os = "android", target_os = "ios")))]
mod desktop;
mod dialog;
mod platform;
#[cfg(any(target_os = "android", target_os = "ios"))]
mod mobile;

pub use platform::{data_dir, unix_ms, unix_secs, wayland_session, wayland_window, DEFAULT_SIZE, MIN_SIZE};

/// Start the app. Desktop opens the existing window; phones use the mobile entry.
pub fn run() -> eframe::Result {
    #[cfg(target_os = "ios")]
    {
        return mobile::run();
    }
    #[cfg(target_os = "android")]
    {
        unreachable!("Android starts through android_main");
    }
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    desktop::run()
}

#[cfg(target_os = "android")]
#[unsafe(no_mangle)]
fn android_main(app: winit::platform::android::activity::AndroidApp) {
    android_logger::init_once(
        android_logger::Config::default().with_max_level(log::LevelFilter::Info),
    );
    if let Some(path) = app.internal_data_path() {
        platform::set_data_dir(path);
    }
    if let Err(e) = mobile::run(app) {
        log::error!("failed to start: {e}");
    }
}
