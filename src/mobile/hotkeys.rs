//! Keyboard shortcuts on phones: combinations can still be saved, but nothing is
//! registered with the OS.

use std::fs;
use std::path::Path;
use std::str::FromStr;

use serde::{Deserialize, Serialize};

const FILE: &str = "hotkeys.json";

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum Code {
    KeyA, KeyB, KeyC, KeyD, KeyE, KeyF, KeyG, KeyH, KeyI, KeyJ, KeyK, KeyL, KeyM,
    KeyN, KeyO, KeyP, KeyQ, KeyR, KeyS, KeyT, KeyU, KeyV, KeyW, KeyX, KeyY, KeyZ,
    Digit0, Digit1, Digit2, Digit3, Digit4, Digit5, Digit6, Digit7, Digit8, Digit9,
    F1, F2, F3, F4, F5, F6, F7, F8, F9, F10, F11, F12, F13, F14, F15, F16, F17, F18, F19, F20, F21, F22, F23, F24,
    ArrowUp, ArrowDown, ArrowLeft, ArrowRight,
    Space, Enter, Tab, Backspace, Delete, Insert, Home, End, PageUp, PageDown,
    Minus, Equal, Comma, Period, Semicolon, Slash, Backslash, BracketLeft, BracketRight, Backquote, Quote,
}

impl std::fmt::Display for Code {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}

impl FromStr for Code {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        Ok(match s {
            "KeyA" => Self::KeyA, "KeyB" => Self::KeyB, "KeyC" => Self::KeyC, "KeyD" => Self::KeyD,
            "KeyE" => Self::KeyE, "KeyF" => Self::KeyF, "KeyG" => Self::KeyG, "KeyH" => Self::KeyH,
            "KeyI" => Self::KeyI, "KeyJ" => Self::KeyJ, "KeyK" => Self::KeyK, "KeyL" => Self::KeyL,
            "KeyM" => Self::KeyM, "KeyN" => Self::KeyN, "KeyO" => Self::KeyO, "KeyP" => Self::KeyP,
            "KeyQ" => Self::KeyQ, "KeyR" => Self::KeyR, "KeyS" => Self::KeyS, "KeyT" => Self::KeyT,
            "KeyU" => Self::KeyU, "KeyV" => Self::KeyV, "KeyW" => Self::KeyW, "KeyX" => Self::KeyX,
            "KeyY" => Self::KeyY, "KeyZ" => Self::KeyZ,
            "Digit0" => Self::Digit0, "Digit1" => Self::Digit1, "Digit2" => Self::Digit2, "Digit3" => Self::Digit3,
            "Digit4" => Self::Digit4, "Digit5" => Self::Digit5, "Digit6" => Self::Digit6, "Digit7" => Self::Digit7,
            "Digit8" => Self::Digit8, "Digit9" => Self::Digit9,
            "F1" => Self::F1, "F2" => Self::F2, "F3" => Self::F3, "F4" => Self::F4, "F5" => Self::F5, "F6" => Self::F6,
            "F7" => Self::F7, "F8" => Self::F8, "F9" => Self::F9, "F10" => Self::F10, "F11" => Self::F11, "F12" => Self::F12,
            "F13" => Self::F13, "F14" => Self::F14, "F15" => Self::F15, "F16" => Self::F16, "F17" => Self::F17, "F18" => Self::F18,
            "F19" => Self::F19, "F20" => Self::F20, "F21" => Self::F21, "F22" => Self::F22, "F23" => Self::F23, "F24" => Self::F24,
            "ArrowUp" => Self::ArrowUp, "ArrowDown" => Self::ArrowDown, "ArrowLeft" => Self::ArrowLeft, "ArrowRight" => Self::ArrowRight,
            "Space" => Self::Space, "Enter" => Self::Enter, "Tab" => Self::Tab, "Backspace" => Self::Backspace,
            "Delete" => Self::Delete, "Insert" => Self::Insert, "Home" => Self::Home, "End" => Self::End,
            "PageUp" => Self::PageUp, "PageDown" => Self::PageDown, "Minus" => Self::Minus, "Equal" => Self::Equal,
            "Comma" => Self::Comma, "Period" => Self::Period, "Semicolon" => Self::Semicolon, "Slash" => Self::Slash,
            "Backslash" => Self::Backslash, "BracketLeft" => Self::BracketLeft, "BracketRight" => Self::BracketRight,
            "Backquote" => Self::Backquote, "Quote" => Self::Quote,
            _ => return Err(()),
        })
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Modifiers(u8);

impl Modifiers {
    pub const CONTROL: Self = Self(1);
    pub const ALT: Self = Self(2);
    pub const SHIFT: Self = Self(4);
    pub const META: Self = Self(8);

    pub const fn empty() -> Self {
        Self(0)
    }

    pub fn set(&mut self, other: Self, on: bool) {
        if on {
            self.0 |= other.0;
        } else {
            self.0 &= !other.0;
        }
    }

    pub fn intersects(self, other: Self) -> bool {
        self.0 & other.0 != 0
    }

    pub fn contains(self, other: Self) -> bool {
        self.0 & other.0 == other.0
    }
}

impl std::ops::BitOr for Modifiers {
    type Output = Self;
    fn bitor(self, rhs: Self) -> Self {
        Self(self.0 | rhs.0)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct HotKey {
    pub mods: Modifiers,
    pub key: Code,
}

impl HotKey {
    pub fn new(mods: Option<Modifiers>, key: Code) -> Self {
        Self { mods: mods.unwrap_or_else(Modifiers::empty), key }
    }

    pub fn id(&self) -> u32 {
        (self.mods.0 as u32) << 16 | (self.key as u32)
    }

    pub fn matches(&self, mods: Modifiers, key: Code) -> bool {
        self.mods == mods && self.key == key
    }

    pub fn into_string(self) -> String {
        self.to_string()
    }
}

impl std::fmt::Display for HotKey {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let mut parts = Vec::new();
        if self.mods.contains(Modifiers::SHIFT) {
            parts.push("shift");
        }
        if self.mods.contains(Modifiers::CONTROL) {
            parts.push("control");
        }
        if self.mods.contains(Modifiers::ALT) {
            parts.push("alt");
        }
        if self.mods.contains(Modifiers::META) {
            parts.push("super");
        }
        let key = format!("{:?}", self.key);
        parts.push(Box::leak(key.into_boxed_str()));
        write!(f, "{}", parts.join("+"))
    }
}

impl FromStr for HotKey {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let mut mods = Modifiers::empty();
        let mut key = None;
        for part in s.split('+') {
            match part.to_ascii_lowercase().as_str() {
                "shift" => mods.set(Modifiers::SHIFT, true),
                "control" | "ctrl" => mods.set(Modifiers::CONTROL, true),
                "alt" | "option" => mods.set(Modifiers::ALT, true),
                "super" | "meta" | "cmd" | "win" => mods.set(Modifiers::META, true),
                other => key = other.parse().ok().or_else(|| {
                    let mut chars = other.chars();
                    let first = chars.next()?;
                    let rest: String = chars.collect();
                    format!("{}{rest}", first.to_ascii_uppercase()).parse().ok()
                }),
            }
        }
        Ok(Self { mods, key: key.ok_or(())? })
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Cmd {
    TogglePlay,
    Next,
    Prev,
    VolumeUp,
    VolumeDown,
    Recognize,
    ToggleWindow,
    SwitchDevice,
    OpenSettings,
}

impl Cmd {
    pub const GLOBAL: [Cmd; 8] = [
        Self::TogglePlay, Self::Next, Self::Prev, Self::VolumeUp, Self::VolumeDown, Self::Recognize, Self::ToggleWindow, Self::SwitchDevice,
    ];

    fn all() -> impl Iterator<Item = Cmd> {
        Self::GLOBAL.into_iter().chain([Self::OpenSettings])
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::TogglePlay => crate::tr!("settings-play-pause"),
            Self::Next => crate::tr!("player-next-song"),
            Self::Prev => crate::tr!("player-previous-song"),
            Self::VolumeUp => crate::tr!("window-keyboard-volume-up"),
            Self::VolumeDown => crate::tr!("window-keyboard-volume-down"),
            Self::Recognize => crate::tr!("recognize-song"),
            Self::ToggleWindow => crate::tr!("settings-shortcut-toggle-window"),
            Self::SwitchDevice => crate::tr!("settings-shortcut-device"),
            Self::OpenSettings => crate::tr!("settings-shortcut-open-settings"),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(default)]
pub struct Bindings {
    play_pause: String,
    next: String,
    prev: String,
    volume_up: String,
    volume_down: String,
    recognize: String,
    toggle_window: String,
    switch_device: String,
    open_settings: String,
    pub enabled: bool,
    pub focused_only: bool,
    off: Vec<Cmd>,
}

impl Default for Bindings {
    fn default() -> Self {
        let combo = |key: &str| format!("shift+alt+{key}");
        Self {
            play_pause: combo("KeyP"),
            next: combo("KeyN"),
            prev: combo("KeyB"),
            volume_up: combo("Equal"),
            volume_down: combo("Minus"),
            recognize: String::new(),
            toggle_window: String::new(),
            switch_device: String::new(),
            open_settings: "control+Comma".into(),
            enabled: true,
            focused_only: false,
            off: Vec::new(),
        }
    }
}

impl Bindings {
    pub fn get(&self, cmd: Cmd) -> &str {
        match cmd {
            Cmd::TogglePlay => &self.play_pause,
            Cmd::Next => &self.next,
            Cmd::Prev => &self.prev,
            Cmd::VolumeUp => &self.volume_up,
            Cmd::VolumeDown => &self.volume_down,
            Cmd::Recognize => &self.recognize,
            Cmd::ToggleWindow => &self.toggle_window,
            Cmd::SwitchDevice => &self.switch_device,
            Cmd::OpenSettings => &self.open_settings,
        }
    }

    pub fn set(&mut self, cmd: Cmd, combo: String) {
        let slot = match cmd {
            Cmd::TogglePlay => &mut self.play_pause,
            Cmd::Next => &mut self.next,
            Cmd::Prev => &mut self.prev,
            Cmd::VolumeUp => &mut self.volume_up,
            Cmd::VolumeDown => &mut self.volume_down,
            Cmd::Recognize => &mut self.recognize,
            Cmd::ToggleWindow => &mut self.toggle_window,
            Cmd::SwitchDevice => &mut self.switch_device,
            Cmd::OpenSettings => &mut self.open_settings,
        };
        *slot = combo;
    }

    pub fn is_on(&self, cmd: Cmd) -> bool {
        !self.off.contains(&cmd)
    }

    pub fn set_on(&mut self, cmd: Cmd, on: bool) {
        self.off.retain(|c| *c != cmd);
        if !on {
            self.off.push(cmd);
        }
    }

    pub fn used_by(&self, hotkey: HotKey, except: Cmd) -> Option<Cmd> {
        Cmd::all().find(|c| *c != except && self.get(*c).parse::<HotKey>().is_ok_and(|h| h.id() == hotkey.id()))
    }

    pub fn load(dir: &Path) -> Self {
        let path = dir.join(FILE);
        let Ok(text) = fs::read_to_string(&path) else {
            return Self::default();
        };
        serde_json::from_str(&text).unwrap_or_else(|_| Self::default())
    }

    pub fn save(&self, dir: &Path) -> std::io::Result<()> {
        fs::create_dir_all(dir)?;
        let path = dir.join(FILE);
        let text = serde_json::to_string_pretty(self).map_err(std::io::Error::other)?;
        let tmp = path.with_extension("json.tmp");
        fs::write(&tmp, text)?;
        fs::rename(&tmp, &path)
    }
}

pub fn safe_to_grab(mods: Modifiers) -> bool {
    mods.intersects(Modifiers::CONTROL | Modifiers::ALT | Modifiers::META)
}

pub fn safe_alone(key: Code) -> bool {
    matches!(
        key,
        Code::F13 | Code::F14 | Code::F15 | Code::F16 | Code::F17 | Code::F18 | Code::F19 | Code::F20 | Code::F21 | Code::F22 | Code::F23 | Code::F24
    )
}

pub fn keycaps(combo: &str) -> Vec<String> {
    if combo.is_empty() {
        return Vec::new();
    }
    let Ok(hotkey) = combo.parse::<HotKey>() else {
        return vec![combo.to_owned()];
    };
    let mut caps = Vec::new();
    if hotkey.mods.contains(Modifiers::CONTROL) {
        caps.push("Ctrl".into());
    }
    if hotkey.mods.contains(Modifiers::ALT) {
        caps.push("Alt".into());
    }
    if hotkey.mods.contains(Modifiers::SHIFT) {
        caps.push("Shift".into());
    }
    if hotkey.mods.contains(Modifiers::META) {
        caps.push("Super".into());
    }
    caps.push(format!("{:?}", hotkey.key).trim_start_matches("Key").trim_start_matches("Digit").to_owned());
    caps
}

pub struct GlobalHotkeys;

impl GlobalHotkeys {
    pub fn new(_wake: impl Fn() + Send + Sync + 'static) -> Result<Self, String> {
        Ok(Self)
    }

    pub fn register(&mut self, _bindings: &Bindings, _away: bool) {}
    pub fn unregister_all(&mut self) {}
    pub fn failed(&self, _cmd: Cmd) -> bool {
        false
    }
    pub fn pressed(&self) -> Vec<Cmd> {
        Vec::new()
    }
}
