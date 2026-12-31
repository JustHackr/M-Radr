//! Archived songs: hidden from catalogue views (Home, Search, Library Songs/Albums/Playlists)
//! and kept in Library › Archives so users can restore or play them any time.

use std::collections::HashSet;

use crate::model::Track;

#[derive(Clone, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct ArchivedSongs {
    /// Ordered most-recently archived first.
    pub tracks: Vec<Track>,
    #[serde(skip)]
    pub ids: HashSet<String>,
}

impl ArchivedSongs {
    pub fn load(json: Option<String>) -> Self {
        let mut s: Self = json.and_then(|j| serde_json::from_str(&j).ok()).unwrap_or_default();
        s.rebuild_index();
        s
    }

    pub fn saved(&self) -> String {
        serde_json::to_string(&self.tracks).unwrap_or_default()
    }

    fn rebuild_index(&mut self) {
        self.ids = self.tracks.iter().map(|t| t.id.clone()).collect();
    }

    pub fn from_tracks(tracks: Vec<Track>) -> Self {
        let mut s = Self { tracks, ids: HashSet::new() };
        s.rebuild_index();
        s
    }

    pub fn load_array_or_obj(json: Option<String>) -> Self {
        let Some(j) = json else { return Self::default() };
        if let Ok(tracks) = serde_json::from_str::<Vec<Track>>(&j) {
            return Self::from_tracks(tracks);
        }
        Self::load(Some(j))
    }

    pub fn contains(&self, id: &str) -> bool {
        self.ids.contains(id)
    }

    pub fn set_archived(&mut self, t: Track, archive: bool) -> bool {
        if archive {
            if self.ids.contains(&t.id) {
                return false;
            }
            self.ids.insert(t.id.clone());
            self.tracks.insert(0, t);
            true
        } else {
            if !self.ids.remove(&t.id) {
                return false;
            }
            self.tracks.retain(|x| x.id != t.id);
            true
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ArchivedSongs;
    use crate::model::Track;

    fn song(id: &str, title: &str) -> Track {
        Track { id: id.into(), title: title.into(), ..Default::default() }
    }

    #[test]
    fn archives_and_restores_tracks_without_duplicates() {
        let mut a = ArchivedSongs::default();
        assert!(a.tracks.is_empty());
        assert!(a.set_archived(song("s1", "First"), true));
        assert!(!a.set_archived(song("s1", "First"), true));
        assert!(a.set_archived(song("s2", "Second"), true));
        assert!(a.contains("s1") && a.contains("s2"));
        assert_eq!(a.tracks[0].id, "s2");
        let saved = a.saved();
        let loaded = ArchivedSongs::load_array_or_obj(Some(saved));
        assert_eq!(loaded.tracks.len(), 2);
        assert!(loaded.contains("s1") && loaded.contains("s2"));
        let mut loaded = loaded;
        assert!(loaded.set_archived(song("s1", "First"), false));
        assert!(!loaded.contains("s1") && loaded.contains("s2"));
    }
}
