//! Steam-style customizable Home shelves: add, remove, and reorder shelves such as
//! Listen again, Quick picks, Forgotten favorites, Albums for you, From your library,
//! Song mixes, New releases, and more.

use crate::model::Shelf;

#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ShelfPref {
    pub key: String,
    pub label: String,
    pub visible: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct HomeShelvesConfig {
    pub entries: Vec<ShelfPref>,
    #[serde(default)]
    pub customized: bool,
}

/// Curated shelf presets users can add or remove on Home, Steam-library style.
pub const CATALOG: &[(&str, &str)] = &[
    ("listen_again", "Listen again"),
    ("quick_picks", "Quick picks"),
    ("forgotten_favorites", "Forgotten favorites"),
    ("albums_for_you", "Albums for you"),
    ("from_your_library", "From your library"),
    ("song_mixes", "Song mixes"),
    ("new_releases", "New releases"),
    ("recommended_videos", "Recommended music videos"),
    ("moods_and_genres", "Moods & genres"),
    ("charts", "Trending & charts"),
    ("from_your_history", "From your history"),
];

pub fn canonical_key(title: &str) -> String {
    let low = title.trim().to_ascii_lowercase();
    match low.as_str() {
        "listen again" | "speed dial" => "listen_again".to_owned(),
        "quick picks" => "quick_picks".to_owned(),
        "forgotten favorites" | "forgotten favourites" => "forgotten_favorites".to_owned(),
        "albums for you" | "recommended albums" => "albums_for_you".to_owned(),
        "from your library" | "your library" => "from_your_library".to_owned(),
        "your mixes" | "mixed for you" | "song mixes" | "mixes for you" => "song_mixes".to_owned(),
        "new releases" | "new release" => "new_releases".to_owned(),
        "recommended music videos" | "music videos for you" => "recommended_videos".to_owned(),
        "moods & genres" | "moods and genres" => "moods_and_genres".to_owned(),
        "trending songs" | "trending" | "charts" | "trending & charts" => "charts".to_owned(),
        "from your history" | "recently played" => "from_your_history".to_owned(),
        _ => {
            if low.contains("listen again") || low.contains("speed dial") {
                return "listen_again".to_owned();
            }
            if low.contains("forgotten") {
                return "forgotten_favorites".to_owned();
            }
            if low.contains("albums for you") || low.contains("recommended album") {
                return "albums_for_you".to_owned();
            }
            if low.contains("from your library") {
                return "from_your_library".to_owned();
            }
            if low.contains("mix") {
                return "song_mixes".to_owned();
            }
            if low.contains("new release") {
                return "new_releases".to_owned();
            }
            let slug: String = low.chars().map(|c| if c.is_ascii_alphanumeric() { c } else { '_' }).collect();
            slug.trim_matches('_').to_owned()
        }
    }
}

pub fn catalog_label(key: &str) -> Option<&'static str> {
    CATALOG.iter().find(|(k, _)| *k == key).map(|(_, l)| *l)
}

impl HomeShelvesConfig {
    pub fn load(json: Option<String>, hidden_legacy: &[String]) -> Self {
        if let Some(j) = json
            && let Ok(cfg) = serde_json::from_str::<Self>(&j)
            && (!cfg.entries.is_empty() || cfg.customized)
        {
            return cfg;
        }
        let mut entries: Vec<ShelfPref> = CATALOG
            .iter()
            .filter(|(k, _)| *k != "from_your_history")
            .map(|(k, label)| {
                let hidden = hidden_legacy.iter().any(|h| canonical_key(h) == *k);
                ShelfPref { key: (*k).to_owned(), label: (*label).to_owned(), visible: !hidden }
            })
            .collect();
        for h in hidden_legacy {
            let k = canonical_key(h);
            if !entries.iter().any(|e| e.key == k) {
                entries.push(ShelfPref { key: k, label: h.clone(), visible: false });
            }
        }
        Self { entries, customized: !hidden_legacy.is_empty() }
    }

    pub fn saved(&self) -> String {
        serde_json::to_string(self).unwrap_or_default()
    }

    /// Ensure any newly arrived live shelf from YouTube Music appears cleanly unless disabled.
    pub fn sync_from_live(&mut self, shelves: &[Shelf], hidden_legacy: &[String]) {
        for s in shelves {
            let k = canonical_key(&s.title);
            if k.is_empty() {
                continue;
            }
            if !self.entries.iter().any(|e| e.key == k) {
                let hidden = hidden_legacy.iter().any(|h| canonical_key(h) == k);
                self.entries.push(ShelfPref { key: k, label: s.title.clone(), visible: !hidden });
            }
        }
    }

    pub fn is_visible(&self, title: &str) -> bool {
        let k = canonical_key(title);
        self.entries.iter().find(|e| e.key == k).is_none_or(|e| e.visible)
    }

    pub fn hide(&mut self, key_or_title: &str) {
        self.customized = true;
        let k = canonical_key(key_or_title);
        if let Some(e) = self.entries.iter_mut().find(|e| e.key == k) {
            e.visible = false;
        } else {
            self.entries.push(ShelfPref { key: k, label: key_or_title.to_owned(), visible: false });
        }
    }

    pub fn add_or_show(&mut self, key: &str, label: &str) {
        self.customized = true;
        let k = canonical_key(key);
        if let Some(e) = self.entries.iter_mut().find(|e| e.key == k) {
            e.visible = true;
        } else {
            self.entries.push(ShelfPref { key: k, label: label.to_owned(), visible: true });
        }
    }

    pub fn move_entry(&mut self, idx: usize, delta: isize) -> bool {
        let next = idx as isize + delta;
        if idx >= self.entries.len() || next < 0 || next >= self.entries.len() as isize {
            return false;
        }
        self.customized = true;
        self.entries.swap(idx, next as usize);
        true
    }

    pub fn reset(&mut self) {
        *self = Self::load(None, &[]);
    }
}

#[cfg(test)]
mod tests {
    use super::{HomeShelvesConfig, canonical_key};

    #[test]
    fn canonicalizes_home_shelf_aliases() {
        assert_eq!(canonical_key("Speed dial"), "listen_again");
        assert_eq!(canonical_key("Listen again"), "listen_again");
        assert_eq!(canonical_key("Forgotten favourites"), "forgotten_favorites");
        assert_eq!(canonical_key("Mixed for you"), "song_mixes");
        assert_eq!(canonical_key("Albums for you"), "albums_for_you");
    }

    #[test]
    fn hide_show_reorder_and_persist() {
        let mut cfg = HomeShelvesConfig::load(None, &[]);
        assert!(cfg.is_visible("Listen again"));
        cfg.hide("Forgotten favorites");
        assert!(!cfg.is_visible("Forgotten favorites"));
        cfg.add_or_show("from_your_history", "From your history");
        assert!(cfg.is_visible("From your history"));
        let idx = cfg.entries.iter().position(|e| e.key == "albums_for_you").unwrap();
        assert!(cfg.move_entry(idx, -1));
        let reloaded = HomeShelvesConfig::load(Some(cfg.saved()), &[]);
        assert_eq!(reloaded, cfg);
    }
}
