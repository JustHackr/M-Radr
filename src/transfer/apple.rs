//! Apple Music public playlist & Apple Music / iTunes / M3U / CSV library file reader
//! for transferring & keeping Apple Music playlists in sync with YouTube Music.

use std::path::Path;

use anyhow::{Context, Result, bail, ensure};
use serde_json::Value;

use super::spotify::{Entry, Playlist, Source, Track};
use crate::ytmapi::between;

const UA: &str = "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/140.0.0.0 Safari/537.36";

/// Parse an Apple Music playlist URL into `(storefront, playlist_id)`.
/// Accepts URLs such as `https://music.apple.com/us/playlist/todays-hits/pl.f4d106fed2bd41149aaacabb233eb5eb`.
pub fn parse_url(link: &str) -> Result<(String, String)> {
    let link = link.trim();
    let (_, rest) = link.split_once("://").ok_or_else(|| anyhow::anyhow!("Not an Apple Music link"))?;
    let (host, path) = rest.split_once('/').unwrap_or((rest, ""));
    let host = host.split(':').next().unwrap_or(host);
    ensure!(matches!(host, "music.apple.com" | "beta.music.apple.com" | "itunes.apple.com"), "Not an Apple Music link");
    let path = path.split(['?', '#']).next().unwrap_or("");
    let parts: Vec<&str> = path.split('/').filter(|p| !p.is_empty()).collect();
    // Patterns:
    // - [<sf>, "playlist", <slug>, <pl.id>]
    // - [<sf>, "playlist", <pl.id>]
    // - ["playlist", <slug>, <pl.id>]
    // - ["playlist", <pl.id>]
    match parts.as_slice() {
        [sf, "playlist", _, id] | [sf, "playlist", id] if id.starts_with("pl.") && valid_apple_id(id) => {
            Ok((sf.to_ascii_lowercase(), (*id).to_owned()))
        }
        ["playlist", _, id] | ["playlist", id] if id.starts_with("pl.") && valid_apple_id(id) => {
            Ok(("us".to_owned(), (*id).to_owned()))
        }
        _ => bail!("Paste a public Apple Music playlist link (music.apple.com/.../playlist/pl.…)"),
    }
}

fn valid_apple_id(id: &str) -> bool {
    id.len() >= 6 && id.len() <= 80 && id.bytes().all(|b| b.is_ascii_alphanumeric() || matches!(b, b'.' | b'-' | b'_'))
}

pub fn playlist_url(storefront: &str, id: &str) -> String {
    let sf = if storefront.is_empty() { "us" } else { storefront };
    format!("https://music.apple.com/{sf}/playlist/{id}")
}

pub async fn playlist_info(storefront: &str, id: &str) -> Result<Entry> {
    let p = playlist(storefront, id).await?;
    Ok(Entry {
        source: Source::ApplePlaylist { storefront: storefront.to_owned(), id: id.to_owned() },
        name: p.name,
        owner: "Apple Music".to_owned(),
        count: Some(p.tracks.len()),
        art: p.art,
    })
}

pub async fn playlist(storefront: &str, id: &str) -> Result<Playlist> {
    let http = crate::proxy::apply(reqwest::Client::builder())
        .user_agent(UA)
        .connect_timeout(crate::proxy::CONNECT)
        .timeout(std::time::Duration::from_secs(20))
        .build()?;
    let url = playlist_url(storefront, id);
    let resp = http.get(&url).header("Accept-Language", "en-US,en;q=0.9").send().await?;
    if resp.status().as_u16() == 404 {
        return Err(anyhow::Error::new(super::spotify::NotFound));
    }
    let html = resp.error_for_status()?.text().await?;
    parse_html(&html).with_context(|| format!("Couldn't read Apple Music playlist {id}"))
}

pub fn parse_html(html: &str) -> Result<Playlist> {
    let mut name = String::new();
    let mut art: Option<String> = None;
    let mut tracks: Vec<Track> = Vec::new();

    if let Some(raw_json) = between(html, r#"id="serialized-server-data">"#, "</script>")
        .or_else(|| between(html, r#"type="application/json" id="serialized-server-data">"#, "</script>"))
        && let Ok(val) = serde_json::from_str::<Value>(raw_json.trim())
    {
        extract_serialized(&val, &mut name, &mut art, &mut tracks);
    }

    if tracks.is_empty()
        && let Some(ld) = between(html, r#"type="application/ld+json">"#, "</script>")
        && let Ok(val) = serde_json::from_str::<Value>(ld.trim())
    {
        extract_ld_json(&val, &mut name, &mut art, &mut tracks);
    }

    if name.trim().is_empty()
        && let Some(og) = between(html, r#"<meta property="og:title" content=""#, "\"")
    {
        name = html_unescape(og).trim().to_owned();
    }
    if art.is_none()
        && let Some(og) = between(html, r#"<meta property="og:image" content=""#, "\"")
    {
        art = Some(og.to_owned());
    }

    ensure!(!tracks.is_empty(), "No tracks found in Apple Music playlist page");
    if name.trim().is_empty() {
        name = "Apple Music Playlist".to_owned();
    }
    Ok(Playlist { name, art, tracks, skipped: 0 })
}

fn extract_serialized(val: &Value, name: &mut String, art: &mut Option<String>, tracks: &mut Vec<Track>) {
    fn walk(v: &Value, name: &mut String, art: &mut Option<String>, tracks: &mut Vec<Track>) {
        match v {
            Value::Array(arr) => {
                for x in arr {
                    walk(x, name, art, tracks);
                }
            }
            Value::Object(obj) => {
                // Header / playlist metadata
                if name.is_empty()
                    && let Some(kind) = obj.get("itemKind").and_then(Value::as_str)
                    && kind == "playlistHeader"
                    && let Some(t) = obj.get("title").and_then(Value::as_str)
                {
                    *name = t.trim().to_owned();
                }
                if art.is_none()
                    && let Some(tpl) = v.pointer("/artwork/dictionary/url").and_then(Value::as_str)
                {
                    *art = Some(tpl.replace("{w}", "160").replace("{h}", "160").replace("{f}", "jpg"));
                }
                // Track item lockup in serialized-server-data
                let is_track = obj.get("trackNumber").is_some()
                    || obj.get("duration").is_some()
                    || obj.get("itemKind").and_then(Value::as_str) == Some("trackLockup");
                if is_track && let Some(title) = obj.get("title").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()) {
                    let artists: Vec<String> = obj
                        .get("subtitleLinks")
                        .and_then(Value::as_array)
                        .map(|arr| {
                            arr.iter()
                                .filter_map(|l| l.get("title").and_then(Value::as_str).map(str::trim).filter(|s| !s.is_empty()).map(str::to_owned))
                                .collect()
                        })
                        .filter(|v: &Vec<String>| !v.is_empty())
                        .or_else(|| {
                            obj.get("artistName")
                                .and_then(Value::as_str)
                                .map(|s| s.split([',', '&']).map(|p| p.trim().to_owned()).filter(|p| !p.is_empty()).collect())
                        })
                        .unwrap_or_default();
                    if !artists.is_empty() {
                        let duration = obj
                            .get("duration")
                            .and_then(Value::as_u64)
                            .map(|ms| (ms / if ms > 10_000 { 1000 } else { 1 }) as u32);
                        let art_url = v
                            .pointer("/artwork/dictionary/url")
                            .and_then(Value::as_str)
                            .map(|tpl| tpl.replace("{w}", "64").replace("{h}", "64").replace("{f}", "jpg"));
                        let id = v
                            .pointer("/contentDescriptor/identifiers/storeAdamID")
                            .and_then(Value::as_str)
                            .or_else(|| obj.get("id").and_then(Value::as_str));
                        tracks.push(Track {
                            name: title.to_owned(),
                            artists,
                            local: false,
                            art: art_url,
                            duration,
                            uri: id.map(|i| format!("apple:song:{i}")),
                        });
                    }
                }
                for child in obj.values() {
                    walk(child, name, art, tracks);
                }
            }
            _ => {}
        }
    }
    walk(val, name, art, tracks);
}

fn extract_ld_json(val: &Value, name: &mut String, art: &mut Option<String>, tracks: &mut Vec<Track>) {
    if name.is_empty()
        && let Some(t) = val.get("name").and_then(Value::as_str)
    {
        *name = html_unescape(t).trim().to_owned();
    }
    if art.is_none()
        && let Some(img) = val.get("image").and_then(Value::as_str)
    {
        *art = Some(img.to_owned());
    }
    if let Some(items) = val.get("track").and_then(Value::as_array) {
        for item in items {
            let Some(title) = item.get("name").and_then(Value::as_str).map(|s| html_unescape(s).trim().to_owned()) else {
                continue;
            };
            let artist = item
                .pointer("/byArtist/0/name")
                .or_else(|| item.pointer("/byArtist/name"))
                .and_then(Value::as_str)
                .map(|s| html_unescape(s).trim().to_owned())
                .unwrap_or_default();
            if !title.is_empty() && !artist.is_empty() {
                tracks.push(Track {
                    name: title,
                    artists: vec![artist],
                    local: false,
                    art: None,
                    duration: None,
                    uri: item.get("url").and_then(Value::as_str).map(str::to_owned),
                });
            }
        }
    }
}

fn html_unescape(s: &str) -> String {
    s.replace("&amp;", "&")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
}

/// Parse an exported playlist file (Apple Music XML, `.m3u` / `.m3u8`, or `.csv`).
pub fn parse_local_file(path: &Path) -> Result<Playlist> {
    let raw = std::fs::read_to_string(path).with_context(|| format!("Couldn't read {}", path.display()))?;
    let fallback_name = path.file_stem().and_then(|s| s.to_str()).unwrap_or("Imported Playlist").to_owned();
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_ascii_lowercase();
    if ext == "xml" || raw.trim_start().starts_with("<?xml") || raw.contains("<plist") {
        return parse_itunes_xml(&raw, &fallback_name);
    }
    if ext == "m3u" || ext == "m3u8" || raw.contains("#EXTINF:") {
        return parse_m3u(&raw, &fallback_name);
    }
    parse_csv(&raw, &fallback_name)
}

fn parse_itunes_xml(xml: &str, fallback_name: &str) -> Result<Playlist> {
    let doc = roxmltree::Document::parse(xml).context("Invalid Apple Music / iTunes XML file")?;
    let mut name = String::new();
    let mut tracks = Vec::new();
    let dict_nodes = doc.descendants().filter(|n| n.has_tag_name("dict"));
    for dict in dict_nodes {
        let mut children = dict.children().filter(roxmltree::Node::is_element);
        let mut cur_title = None;
        let mut cur_artist = None;
        let mut cur_ms = None;
        let mut pl_name = None;
        let mut has_pl_items = false;
        while let (Some(k), Some(v)) = (children.next(), children.next()) {
            if !k.has_tag_name("key") {
                continue;
            }
            let key = k.text().unwrap_or("");
            match key {
                "Name" if cur_title.is_none() => {
                    let s = v.text().unwrap_or("").trim().to_owned();
                    cur_title = Some(s.clone());
                    pl_name = Some(s);
                }
                "Artist" => cur_artist = Some(v.text().unwrap_or("").trim().to_owned()),
                "Total Time" => cur_ms = v.text().and_then(|s| s.trim().parse::<u64>().ok()),
                "Playlist Items" => has_pl_items = true,
                _ => {}
            }
        }
        if has_pl_items && name.is_empty() && let Some(p) = pl_name {
            name = p;
        }
        if let (Some(title), Some(artist)) = (cur_title, cur_artist)
            && !title.is_empty()
            && !artist.is_empty()
        {
            tracks.push(Track {
                name: title.clone(),
                artists: vec![artist.clone()],
                local: false,
                art: None,
                duration: cur_ms.map(|ms| (ms / 1000) as u32),
                uri: Some(format!("apple:xml:{}:{}", artist.to_lowercase(), title.to_lowercase())),
            });
        }
    }
    ensure!(!tracks.is_empty(), "No tracks found in Apple Music XML");
    if name.is_empty() {
        name = fallback_name.to_owned();
    }
    Ok(Playlist { name, art: None, tracks, skipped: 0 })
}

fn parse_m3u(raw: &str, name: &str) -> Result<Playlist> {
    let mut tracks = Vec::new();
    for line in raw.lines().map(str::trim) {
        if let Some(info) = line.strip_prefix("#EXTINF:") {
            let (dur_raw, rest) = info.split_once(',').unwrap_or(("", info));
            let dur = dur_raw.trim().parse::<i64>().ok().filter(|&d| d > 0).map(|d| d as u32);
            let (artist, title) = rest.split_once(" - ").unwrap_or(("", rest));
            let (title, artist) = (title.trim(), artist.trim());
            if !title.is_empty() {
                let artists = if artist.is_empty() { Vec::new() } else { vec![artist.to_owned()] };
                tracks.push(Track { name: title.to_owned(), artists, local: false, art: None, duration: dur, uri: None });
            }
        }
    }
    ensure!(!tracks.is_empty(), "No #EXTINF tracks found in M3U file");
    Ok(Playlist { name: name.to_owned(), art: None, tracks, skipped: 0 })
}

fn split_csv_row(line: &str) -> Vec<String> {
    let mut cols = Vec::new();
    let mut cur = String::new();
    let mut quoted = false;
    let mut chars = line.chars().peekable();
    while let Some(c) = chars.next() {
        if c == '"' {
            if quoted && chars.peek() == Some(&'"') {
                cur.push('"');
                chars.next();
            } else {
                quoted = !quoted;
            }
        } else if c == ',' && !quoted {
            cols.push(cur.trim().to_owned());
            cur.clear();
        } else {
            cur.push(c);
        }
    }
    cols.push(cur.trim().to_owned());
    cols
}

fn parse_csv(raw: &str, name: &str) -> Result<Playlist> {
    let mut lines = raw.lines().filter(|l| !l.trim().is_empty());
    let header_line = lines.next().context("Empty CSV file")?;
    let header: Vec<String> = split_csv_row(header_line).into_iter().map(|h| h.to_ascii_lowercase()).collect();
    let col = |names: &[&str]| header.iter().position(|h| names.iter().any(|n| h.contains(n)));
    let title_idx = col(&["track name", "title", "song", "name"]).unwrap_or(0);
    let artist_idx = col(&["artist"]).unwrap_or(1);
    let dur_idx = col(&["duration"]);

    let mut tracks = Vec::new();
    for line in lines {
        let cols = split_csv_row(line);
        let Some(title) = cols.get(title_idx).map(|s| s.trim().to_owned()).filter(|s| !s.is_empty()) else {
            continue;
        };
        let artists: Vec<String> = cols
            .get(artist_idx)
            .map(|s| s.split([',', ';']).map(|p| p.trim().to_owned()).filter(|p| !p.is_empty()).collect())
            .unwrap_or_default();
        if artists.is_empty() {
            continue;
        }
        let duration = dur_idx
            .and_then(|i| cols.get(i))
            .and_then(|s| s.parse::<u64>().ok())
            .map(|v| (v / if v > 10_000 { 1000 } else { 1 }) as u32);
        tracks.push(Track { name: title, artists, local: false, art: None, duration, uri: None });
    }
    ensure!(!tracks.is_empty(), "No tracks found in CSV file");
    Ok(Playlist { name: name.to_owned(), art: None, tracks, skipped: 0 })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_apple_music_playlist_urls() {
        let (sf, id) = parse_url("https://music.apple.com/us/playlist/todays-hits/pl.f4d106fed2bd41149aaacabb233eb5eb").unwrap();
        assert_eq!(sf, "us");
        assert_eq!(id, "pl.f4d106fed2bd41149aaacabb233eb5eb");
        assert!(parse_url("https://open.spotify.com/playlist/123").is_err());
    }

    #[test]
    fn parses_itunes_xml_m3u_and_csv() {
        let m3u = "#EXTM3U\n#EXTINF:215,Daft Punk - Instant Crush\n/music/track.m4a\n";
        let pl = parse_m3u(m3u, "Mix").unwrap();
        assert_eq!(pl.tracks.len(), 1);
        assert_eq!(pl.tracks[0].name, "Instant Crush");
        assert_eq!(pl.tracks[0].artists, ["Daft Punk"]);
        assert_eq!(pl.tracks[0].duration, Some(215));

        let csv = "Track Name,Artist Name(s),Duration (ms)\n\"Around the World\",\"Daft Punk\",429000\n";
        let cpl = parse_csv(csv, "Favorites").unwrap();
        assert_eq!(cpl.tracks[0].duration, Some(429));
    }
}
