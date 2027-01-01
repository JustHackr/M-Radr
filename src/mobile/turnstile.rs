//! Lyrics verification uses a desktop webview. Phones skip it.

use std::path::PathBuf;

pub const FLAG: &str = "--turnstile";

pub fn obtain(_profile_dir: PathBuf) -> anyhow::Result<String> {
    anyhow::bail!("lyrics verification isn't available in this mobile build")
}

pub fn child_main(_profile_dir: PathBuf) {}
