//! Paths and platform facts shared by the desktop window and the phone builds.

use std::path::PathBuf;
use std::sync::OnceLock;

static DATA_DIR: OnceLock<PathBuf> = OnceLock::new();

/// Android (and tests) can pin the data folder before the first [`data_dir`] call.
#[cfg_attr(not(target_os = "android"), allow(dead_code))]
pub fn set_data_dir(path: PathBuf) {
    let _ = DATA_DIR.set(path);
}

/// Settings, caches and the sign-in: `data` beside the portable build's exe, else the
/// user's app data. Dev hook: YTM_DATA_DIR runs on a separate profile.
pub fn data_dir() -> PathBuf {
    if let Some(d) = std::env::var_os("YTM_DATA_DIR") {
        return d.into();
    }
    if let Some(dir) = DATA_DIR.get() {
        return dir.clone();
    }
    if let Some(dir) = crate::update::portable_dir() {
        return dir.join("data");
    }
    if let Some(dirs) = directories::ProjectDirs::from("", "", "ytm-rs") {
        return dirs.data_dir().to_path_buf();
    }
    // Phones have no home directory the `directories` crate understands. Keep the
    // profile in a folder the process can write, under the temp dir if need be.
    let fallback = std::env::temp_dir().join("ytm-rs");
    let _ = std::fs::create_dir_all(&fallback);
    fallback
}

/// Android or iOS.
pub const fn mobile() -> bool {
    cfg!(any(target_os = "android", target_os = "ios"))
}

/// Window size on first launch, and the smallest it may be (points).
pub const DEFAULT_SIZE: [f32; 2] = [1200.0, 780.0];
pub const MIN_SIZE: [f32; 2] = [760.0, 480.0];

/// Milliseconds since 1970, by the system clock (0 should it be set before then).
pub fn unix_ms() -> u64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64)
}

/// Seconds since 1970, by the system clock.
pub fn unix_secs() -> u64 {
    unix_ms() / 1000
}

/// The desktop session is Wayland. Phones have no Wayland session.
pub fn wayland_session() -> bool {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        crate::desktop::wayland_session()
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        false
    }
}

/// This run's window is a Wayland one.
pub fn wayland_window() -> bool {
    #[cfg(not(any(target_os = "android", target_os = "ios")))]
    {
        crate::desktop::wayland_window()
    }
    #[cfg(any(target_os = "android", target_os = "ios"))]
    {
        false
    }
}
