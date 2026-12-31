//! Pin forever: user-pinned artists, songs, albums, and playlists shown in order
//! in a dedicated "Pinned" section above Listen again on Home. Only displayed when
//! at least one pinned item exists (from Pin forever or Listen again / Speed dial).

use std::collections::HashSet;

use crate::model::{Card, Shelf, ShelfKind, Target, Thumb, Track};

#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PinnedEntry {
    pub target: Target,
    pub title: String,
    #[serde(default)]
    pub subtitle: String,
    #[serde(default)]
    pub thumbs: Vec<Thumb>,
    #[serde(default)]
    pub round: bool,
}

impl PinnedEntry {
    pub fn key(&self) -> String {
        crate::ytm::target_key(&self.target)
    }

    pub fn to_card(&self) -> Card {
        Card {
            title: self.title.clone(),
            subtitle: self.subtitle.clone(),
            thumbs: self.thumbs.clone(),
            round: self.round,
            links: Vec::new(),
            album: None,
            target: self.target.clone(),
        }
    }

    pub fn from_card(c: &Card) -> Self {
        Self {
            target: c.target.clone(),
            title: c.title.clone(),
            subtitle: c.subtitle.clone(),
            thumbs: c.thumbs.clone(),
            round: c.round,
        }
    }

    pub fn from_track(t: &Track) -> Self {
        Self {
            target: Target::Song(t.clone()),
            title: t.title.clone(),
            subtitle: t.artist_line(),
            thumbs: t.thumbs.clone(),
            round: false,
        }
    }
}

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct PinnedStore {
    pub entries: Vec<PinnedEntry>,
}

impl PinnedStore {
    pub fn load(json: Option<String>) -> Self {
        json.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default()
    }

    pub fn saved(&self) -> String {
        serde_json::to_string(&self).unwrap_or_default()
    }

    pub fn index_of(&self, target: &Target) -> Option<usize> {
        let key = crate::ytm::target_key(target);
        self.entries.iter().position(|e| e.key() == key)
    }

    pub fn pin(&mut self, entry: PinnedEntry) -> bool {
        let key = entry.key();
        if let Some(pos) = self.entries.iter().position(|e| e.key() == key) {
            self.entries[pos] = entry;
            return false;
        }
        self.entries.push(entry);
        true
    }

    pub fn unpin(&mut self, target: &Target) -> bool {
        let key = crate::ytm::target_key(target);
        let before = self.entries.len();
        self.entries.retain(|e| e.key() != key);
        self.entries.len() != before
    }

    pub fn move_target(&mut self, target: &Target, delta: isize) -> bool {
        let Some(pos) = self.index_of(target) else { return false };
        let next = pos as isize + delta;
        if next < 0 || next >= self.entries.len() as isize {
            return false;
        }
        self.entries.swap(pos, next as usize);
        true
    }

    /// Combine explicit forever-pins (in user order) with any previously pinned
    /// Listen again / Speed dial items so the Pinned shelf mirrors both seamlessly.
    pub fn merged_cards(&self, home_shelves: &[Shelf]) -> Vec<Card> {
        let mut out = Vec::new();
        let mut seen = HashSet::new();
        for e in &self.entries {
            if seen.insert(e.key()) {
                out.push(e.to_card());
            }
        }
        for shelf in home_shelves.iter().filter(|s| s.speed_dial) {
            if let ShelfKind::Cards(cards) = &shelf.kind {
                for c in cards {
                    if crate::ytm::speed_dial(&c.target) == Some(true) {
                        let k = crate::ytm::target_key(&c.target);
                        if seen.insert(k) {
                            out.push(c.clone());
                        }
                    }
                }
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::{PinnedEntry, PinnedStore};
    use crate::model::{Target, Track};

    fn track(id: &str) -> Track {
        Track { id: id.into(), title: format!("Track {id}"), ..Default::default() }
    }

    #[test]
    fn pins_reorders_and_roundtrips() {
        let mut store = PinnedStore::default();
        assert!(store.pin(PinnedEntry::from_track(&track("t1"))));
        assert!(store.pin(PinnedEntry {
            target: Target::Artist("UC1".into()),
            title: "Artist".into(),
            subtitle: "Artist".into(),
            thumbs: Vec::new(),
            round: true,
        }));
        assert!(store.pin(PinnedEntry {
            target: Target::Album("MPRE1".into()),
            title: "Album".into(),
            subtitle: "Artist".into(),
            thumbs: Vec::new(),
            round: false,
        }));
        assert_eq!(store.entries.len(), 3);
        assert!(store.move_target(&Target::Artist("UC1".into()), -1));
        assert_eq!(store.entries[0].title, "Artist");
        assert!(store.unpin(&Target::Album("MPRE1".into())));
        let reloaded = PinnedStore::load(Some(store.saved()));
        assert_eq!(reloaded, store);
    }
}
