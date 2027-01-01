//! Phone media session stub. Lock-screen controls can land here later; the UI
//! still speaks the same events as the desktop souvlaki path.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;

use crossbeam_channel::Sender;

use crate::ui::Repeat;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LoopStatus {
    None,
    Track,
    Playlist,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SeekDirection {
    Forward,
    Backward,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MediaPosition(pub Duration);

#[derive(Clone, Debug, PartialEq)]
pub enum MediaControlEvent {
    Play,
    Pause,
    Toggle,
    Next,
    Previous,
    Stop,
    Seek(SeekDirection),
    SeekBy(SeekDirection, Duration),
    SetPosition(MediaPosition),
    SetVolume(f64),
    OpenUri(String),
    Raise,
    Quit,
    SetShuffle(bool),
    SetLoopStatus(LoopStatus),
}

#[derive(Clone)]
pub struct Direct {
    audio: crate::audio::AudioHandle,
    open: Arc<AtomicBool>,
}

impl Direct {
    pub fn new(audio: crate::audio::AudioHandle) -> Self {
        Self { audio, open: Arc::new(AtomicBool::new(false)) }
    }

    pub fn set_open(&self, open: bool) {
        self.open.store(open, Ordering::Relaxed);
    }
}

pub struct Media {
    _tx: Sender<MediaControlEvent>,
    _direct: Direct,
}

impl Media {
    pub fn new(
        _hwnd: Option<*mut std::ffi::c_void>,
        tx: Sender<MediaControlEvent>,
        direct: Direct,
        _wake: impl Fn() + Send + Sync + 'static,
    ) -> Self {
        Self { _tx: tx, _direct: direct }
    }

    pub fn set_enabled(&mut self, _on: bool) {}
    pub fn set_direct(&self, open: bool) {
        self._direct.set_open(open);
    }
    pub fn set_track(&mut self, _title: &str, _artist: &str, _album: Option<&str>, _cover: Option<&str>, _secs: Option<u32>) {}
    pub fn set_cover(&mut self, _file: &str) {}
    pub fn sync_length(&mut self, _len: Option<Duration>, _live: bool) {}
    pub fn start(&mut self, _at: Duration) {}
    pub fn sync(&mut self, _playing: bool, _loading: bool, _pos: Option<Duration>) {}
    pub fn sync_volume(&mut self, _volume: f32) -> Option<Duration> {
        None
    }
    pub fn sync_modes(&mut self, _shuffle: bool, _repeat: Repeat) {}
    pub fn resend_playback(&mut self) {}
    pub fn resend_shuffle(&mut self) {}
    pub fn resend_repeat(&mut self) {}
}

pub fn loop_status(repeat: Repeat) -> LoopStatus {
    match repeat {
        Repeat::Off => LoopStatus::None,
        Repeat::One => LoopStatus::Track,
        Repeat::All => LoopStatus::Playlist,
    }
}

pub fn repeat_from_os(status: LoopStatus) -> Repeat {
    match status {
        LoopStatus::None => Repeat::Off,
        LoopStatus::Track => Repeat::One,
        LoopStatus::Playlist => Repeat::All,
    }
}

pub fn seek_target(ev: &MediaControlEvent, pos: Duration, len: Duration) -> Option<Duration> {
    let by = |dir: SeekDirection, step: Duration| match dir {
        SeekDirection::Forward => Some(pos.saturating_add(step).min(len)),
        SeekDirection::Backward => Some(pos.saturating_sub(step)),
    };
    match ev {
        MediaControlEvent::SetPosition(MediaPosition(at)) => Some((*at).min(len)),
        MediaControlEvent::Seek(dir) => by(*dir, Duration::from_secs(10)),
        MediaControlEvent::SeekBy(dir, step) => by(*dir, *step),
        _ => None,
    }
}
