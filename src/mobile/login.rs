//! Sign-in on phones: the desktop webview child process is not available.
//! Playback of public YouTube Music pages still works signed out.

use std::path::PathBuf;

#[derive(Clone, Copy)]
pub enum Site {
    Google,
    Spotify,
}

impl Site {
    fn flag(self) -> &'static str {
        match self {
            Self::Google => FLAG,
            Self::Spotify => SPOTIFY_FLAG,
        }
    }
}

pub enum Outcome {
    Cookie(String),
    Cancelled,
    Failed(String),
}

pub const FLAG: &str = "--login";
pub const SPOTIFY_FLAG: &str = "--login-spotify";

pub fn spawn(site: Site, _profile_dir: PathBuf, done: impl FnOnce(Outcome) + Send + 'static) {
    let _ = site.flag();
    std::thread::spawn(move || {
        done(Outcome::Failed("Sign-in isn't available in this mobile build yet.".into()));
    });
}

pub fn log_stderr(_window: &'static str, _stderr: impl std::io::Read + Send + 'static) {}

pub fn webkit_env(_cmd: &mut std::process::Command) {}

pub fn child_main(_site: Site, _profile_dir: PathBuf) {}

pub fn forget(profile_dir: &std::path::Path) {
    let _ = std::fs::remove_dir_all(profile_dir);
}
