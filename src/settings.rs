// SPDX-License-Identifier: MPL-2.0
// Copyright (c) 2025 LightFoxLauncher contributors
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

//! Persisted launcher settings (the 设置 page).
//!
//! Stored as flat `key=value` lines in `<data dir>/lfl-settings.ini`. A tiny
//! hand-rolled format keeps this dependency-free and human-editable; the file is
//! written atomically so a crash mid-save cannot corrupt it.
//!
//! OWNER: lead.

use std::path::{Path, PathBuf};

use crate::util::Res;

/// Collapse a value onto one line so it cannot forge a second `key=value` line.
///
/// Control characters become spaces and the result is trimmed. Used by
/// [`Settings::save`] as a last line of defence: `validate` covers the fields a
/// form produces, but `Settings` is public and `save` can be called with
/// anything, including a value read from a hand-edited file.
fn one_line(v: &str) -> String {
    v.chars()
        .map(|c| if c.is_control() { ' ' } else { c })
        .collect::<String>()
        .trim()
        .to_string()
}

/// User-tunable options that outlive a single run.
#[derive(Debug, Clone, PartialEq)]
pub struct Settings {
    /// Concurrent file downloads (0 = automatic).
    pub workers: usize,
    /// Explicit Java path, when the user wants a specific runtime.
    pub java: Option<String>,
    /// Default heap size for new launches.
    pub memory: String,
    /// Default player name.
    pub user: String,
    /// Default instance name.
    pub instance: String,
    /// Keep partial downloads for resume (off means `clean` them each run).
    pub resume: bool,
    /// Show the aggregated download progress line.
    pub progress: bool,
    /// Announcement / update-check endpoint. `None` disables the feature
    /// entirely; there is deliberately no default, because a hard-coded URL
    /// would leak a request to a third party on every start.
    pub feed_url: Option<String>,
    /// Check the feed automatically on start.
    pub check_feed: bool,
    /// Whether the first-run "do you want announcements?" question has been
    /// asked and answered.
    ///
    /// This is separate from [`Settings::check_feed`] on purpose. `check_feed`
    /// is the *current* state of the switch and the user can flip it any number
    /// of times; `feed_prompted` records only that the one-time question is
    /// spent. Without it the launcher cannot tell "the user said no" from "the
    /// user has never been asked", and would either nag on every start or never
    /// ask at all.
    pub feed_prompted: bool,
    /// Room-code server for the 联机 page. `None` uses the built-in default
    /// ([`crate::room::DEFAULT_SERVER`]); an empty string also means default.
    ///
    /// Separate from `feed_url` because the two are unrelated services: a user
    /// may want announcements from one host and rooms from another, and the
    /// room server is only ever contacted when the user presses 建房号 or
    /// 用房间号连接 — never on startup.
    pub room_server: Option<String>,
    /// Active GUI theme name, stored as a plain token. The GUI maps unknown
    /// names back to its default, so an old or hand-edited value can never
    /// break settings loading.
    pub theme: String,
    /// Custom palette for the "custom" theme: eight `#RRGGBB` colours in the
    /// order bg, card, raised, ink, dim, line, accent, accent_hi, separated by
    /// commas. Empty means "not configured" (the GUI falls back to a built-in
    /// palette when `theme=custom` but this is empty).
    pub custom_colors: String,
}

/// Parse a custom palette string into eight packed RGB values.
///
/// Returns `None` on any malformed entry, so a hand-edited ini can never feed
/// a partial palette into the renderer. Accepted forms: `#RRGGBB` and
/// `RRGGBB`, with or without surrounding spaces.
pub fn parse_custom_colors(s: &str) -> Option<[u32; 8]> {
    let parts: Vec<&str> = s.split(',').map(str::trim).collect();
    if parts.len() != 8 {
        return None;
    }
    let mut out = [0u32; 8];
    for (i, p) in parts.iter().enumerate() {
        out[i] = parse_hex_color(p)?; // COLORREF
    }
    Some(out)
}

/// Parse a single `#RRGGBB` / `RRGGBB` colour into a COLORREF.
pub fn parse_hex_color(s: &str) -> Option<u32> {
    let hex = s.trim().strip_prefix('#').unwrap_or(s.trim());
    if hex.len() != 6 || !hex.bytes().all(|b| b.is_ascii_hexdigit()) {
        return None;
    }
    let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
    let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
    let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
    Some((r as u32) | ((g as u32) << 8) | ((b as u32) << 16))
}

/// Format one packed RGB value as `#RRGGBB`.
pub fn format_hex_color(c: u32) -> String {
    format!("#{:02X}{:02X}{:02X}", c & 0xFF, (c >> 8) & 0xFF, (c >> 16) & 0xFF)
}

/// Format eight packed RGB values as the `custom_colors` ini string.
pub fn format_custom_colors(colors: [u32; 8]) -> String {
    colors
        .iter()
        .map(|c| format!("#{:02X}{:02X}{:02X}", c & 0xFF, (c >> 8) & 0xFF, (c >> 16) & 0xFF))
        .collect::<Vec<_>>()
        .join(",")
}

/// A theme name is a short ASCII token. Kept deliberately permissive: the
/// rendering layer owns the list of *known* themes and falls back gracefully.
pub fn valid_theme_name(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 32
        && s.chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
}

impl Default for Settings {
    fn default() -> Self {
        Settings {
            workers: crate::net::default_workers(),
            java: None,
            memory: "2G".to_string(),
            user: "Steve".to_string(),
            instance: "default".to_string(),
            resume: true,
            progress: true,
            feed_url: None,
            // Off until the user is asked once and says yes; see `feed_prompted`.
            check_feed: false,
            feed_prompted: false,
            room_server: None,
            theme: "fox".to_string(),
            custom_colors: String::new(),
        }
    }
}

/// `key=value` lines; unknown keys are preserved-in-spirit (ignored on load,
/// dropped on save) and malformed lines are skipped rather than fatal.
impl Settings {
    pub fn file(dir: &Path) -> PathBuf {
        dir.join("lfl-settings.ini")
    }

    pub fn load(dir: &Path) -> Settings {
        let mut out = Settings::default();
        let text = match std::fs::read_to_string(Settings::file(dir)) {
            Ok(t) => t,
            Err(_) => return out,
        };
        // Tracked for the pre-0.3.2 migration below: whether the file said
        // anything about the consent question, and whether it already had a
        // feed URL configured.
        let mut saw_prompted = false;
        let mut saw_feed_url = false;
        for line in text.lines() {
            let line = line.trim();
            if line.is_empty() || line.starts_with('#') {
                continue;
            }
            let (k, v) = match line.split_once('=') {
                Some(kv) => kv,
                None => continue,
            };
            let v = v.trim();
            match k.trim() {
                "workers" => out.workers = v.parse().unwrap_or(out.workers),
                "java" if !v.is_empty() => out.java = Some(v.to_string()),
                "memory" if !v.is_empty() => out.memory = v.to_string(),
                "user" if !v.is_empty() => out.user = v.to_string(),
                "instance" if !v.is_empty() => out.instance = v.to_string(),
                "resume" => out.resume = v != "0",
                "progress" => out.progress = v != "0",
                "feed_url" if !v.is_empty() => {
                    out.feed_url = Some(v.to_string());
                    saw_feed_url = true;
                }
                "check_feed" => out.check_feed = v != "0",
                "feed_prompted" => {
                    out.feed_prompted = v != "0";
                    saw_prompted = true;
                }
                "room_server" if !v.is_empty() => out.room_server = Some(v.to_string()),
                "theme" if !v.is_empty() => out.theme = v.to_string(),
                "custom_colors" => out.custom_colors = v.to_string(),
                _ => {}
            }
        }
        // Migration for files written before 0.3.2, which have no
        // `feed_prompted` key. A user who already configured a feed URL has
        // plainly opted in — asking them "do you want announcements?" on the
        // first start after upgrading would be both confusing and a regression,
        // since the feature is already in use. Treat that as answered.
        //
        // A file with no URL and no key is a genuinely fresh install (or one
        // where the user never touched the page), so it stays unasked and the
        // first-run question appears.
        if !saw_prompted && saw_feed_url {
            out.feed_prompted = true;
        }
        out
    }

    pub fn save(&self, dir: &Path) -> Res<()> {
        crate::util::mkdirs(dir)?;
        // Every value is written as one `key=value` line, so a newline in any of
        // them would inject a second line — the same class of bug `notify.rs`
        // fixes for `lfl-seen.ini`. `validate()` already rejects control
        // characters in `user`/`memory`/`instance`, but `java` and `feed_url`
        // are only scheme-checked, and `save` is public, so a caller can reach
        // this with anything. Sanitising at the write point means no path can
        // produce a malformed file, whatever the values are.
        let body = format!(
            "# LFL settings — edit by hand or via the 设置 page\n\
             workers={}\n\
             java={}\n\
             memory={}\n\
             user={}\n\
             instance={}\n\
             resume={}\n\
             progress={}\n\
             feed_url={}\n\
             check_feed={}\n\
             feed_prompted={}\n\
             room_server={}\n\
             theme={}\n\
             custom_colors={}\n",
            self.workers,
            one_line(&self.java.clone().unwrap_or_default()),
            one_line(&self.memory),
            one_line(&self.user),
            one_line(&self.instance),
            self.resume as u8,
            self.progress as u8,
            one_line(&self.feed_url.clone().unwrap_or_default()),
            self.check_feed as u8,
            self.feed_prompted as u8,
            one_line(&self.room_server.clone().unwrap_or_default()),
            one_line(&self.theme),
            one_line(&self.custom_colors),
        );
        let target = Settings::file(dir);
        let tmp = dir.join("lfl-settings.ini.tmp");
        std::fs::write(&tmp, body)
            .map_err(|e| format!("cannot write {}: {e}", tmp.display()))?;
        // Atomic replace: a half-written settings file would be worse than none.
        if target.exists() {
            let _ = std::fs::remove_file(&target);
        }
        std::fs::rename(&tmp, &target)
            .map_err(|e| format!("cannot replace {}: {e}", target.display()))
    }

    /// `load` + validate + `apply` in one call. See the free function
    /// [`load_and_apply`] — the impl method forwards to it so both spellings
    /// behave the same.
    pub fn load_and_apply(dir: &Path) -> Settings {
        load_and_apply(dir)
    }

    /// Cross-check the values a settings form can produce.
    pub fn validate(&self) -> Result<(), String> {
        if !valid_theme_name(&self.theme) {
            return Err("theme: must be 1..=32 ASCII letters, digits, '_' or '-'".to_string());
        }
        if !self.custom_colors.is_empty() && parse_custom_colors(&self.custom_colors).is_none() {
            return Err("custom_colors: need 8 comma-separated #RRGGBB colours".to_string());
        }
        crate::launcher::validate_memory(&self.memory)?;
        crate::launcher::validate_instance_name(&self.instance)?;
        if self.user.is_empty() || self.user.len() > 16 {
            return Err("player name must be 1..=16 characters".to_string());
        }
        // The player name becomes a JVM argument (`--username`). The launcher's
        // own `Options::validate` rejects control characters, but this file can
        // also be *hand-edited*, and `load_and_apply` does not re-validate — so
        // the check has to exist here too, or a newline in `lfl-settings.ini`
        // reaches the game's command line unchecked.
        if self.user.chars().any(|c| c.is_control()) {
            return Err("player name must not contain control characters".to_string());
        }
        if self.workers > crate::net::MAX_WORKERS_LIMIT {
            return Err(format!(
                "worker count must be at most {}",
                crate::net::MAX_WORKERS_LIMIT
            ));
        }
        if let Some(u) = &self.feed_url {
            let lower = u.trim().to_ascii_lowercase();
            if !lower.is_empty()
                && !lower.starts_with("https://")
                && !lower.starts_with("http://")
            {
                return Err("通知地址必须以 https:// 或 http:// 开头".to_string());
            }
        }
        Ok(())
    }

    /// Apply the settings that the download/launch layer can take globally.
    pub fn apply(&self) {
        crate::net::set_workers(self.workers);
        crate::net::set_progress(self.progress);
    }
}

/// `load` → validate → apply, the normal startup path.
///
/// The validate step was missing: the ini is documented as human-editable, so
/// the file on disk is **untrusted input**, and the loaded values reach a
/// command line (the player name becomes `--username`). A hand-edited ini with
/// a control character in `user` used to pass straight through to the JVM.
///
/// On invalid values the offending fields are replaced with their defaults and
/// the rest of the file is kept. Falling back to `Settings::default()`
/// wholesale — which this used to do — meant one bad field (a stray character
/// in `user`) also discarded `feed_url`, `room_server`, the Java path and every
/// other preference, silently and without a way to tell which was at fault.
pub fn load_and_apply(dir: &Path) -> Settings {
    let mut s = Settings::load(dir);
    // Per-field repair, so a single bad value costs only that value.
    let mut problems: Vec<String> = Vec::new();
    if let Err(e) = crate::launcher::validate_memory(&s.memory) {
        problems.push(format!("memory: {e}"));
        s.memory = Settings::default().memory;
    }
    if let Err(e) = crate::launcher::validate_instance_name(&s.instance) {
        problems.push(format!("instance: {e}"));
        s.instance = Settings::default().instance;
    }
    if s.user.is_empty() || s.user.len() > 16 || s.user.chars().any(|c| c.is_control()) {
        problems.push("user: must be 1..=16 characters, no control characters".to_string());
        s.user = Settings::default().user;
    }
    if s.workers > crate::net::MAX_WORKERS_LIMIT {
        problems.push(format!(
            "workers: must be at most {}",
            crate::net::MAX_WORKERS_LIMIT
        ));
        s.workers = Settings::default().workers;
    }
    if let Some(u) = &s.feed_url {
        let lower = u.trim().to_ascii_lowercase();
        if !lower.is_empty() && !lower.starts_with("https://") && !lower.starts_with("http://") {
            problems.push("feed_url: must start with https:// or http://".to_string());
            s.feed_url = None;
        }
    }
    if !valid_theme_name(&s.theme) {
        problems.push("theme: invalid name, reset to default".to_string());
        s.theme = Settings::default().theme;
    }
    if let Some(u) = &s.room_server {
        let lower = u.trim().to_ascii_lowercase();
        if !lower.is_empty() && !lower.starts_with("https://") && !lower.starts_with("http://") {
            problems.push("room_server: must start with https:// or http://".to_string());
            s.room_server = None;
        }
    }
    if !problems.is_empty() {
        crate::util::info(&format!(
            "settings: replaced invalid value(s) with defaults ({}); the rest of the file was kept",
            problems.join("; ")
        ));
    }
    s.apply();
    s
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(tag: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!(
            "lfl-settings-{}-{}",
            tag,
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn round_trips() {
        let dir = temp("round");
        let s = Settings {
            workers: 6,
            java: Some("C:\\jdk\\bin\\javaw.exe".to_string()),
            memory: "4G".to_string(),
            user: "Notch".to_string(),
            instance: "pvp".to_string(),
            resume: false,
            progress: true,
            feed_url: Some("https://example.invalid/feed.json".to_string()),
            check_feed: false,
            feed_prompted: true,
            room_server: Some("https://rooms.example".to_string()),
            theme: "night".to_string(),
            custom_colors: String::new(),
        };
        s.save(&dir).unwrap();
        assert_eq!(Settings::load(&dir), s);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn the_consent_question_is_asked_once() {
        // `feed_prompted` is what distinguishes "the user said no" from "the
        // user has never been asked". Defaults must be unasked, and both
        // answers must round-trip — otherwise the dialog either nags on every
        // start or never appears.
        let d = Settings::default();
        assert!(!d.feed_prompted, "a fresh install has not been asked yet");
        assert!(!d.check_feed, "the feature starts off");
        assert_eq!(d.feed_url, None, "there is no built-in endpoint");

        let dir = temp("consent");
        // Answer: yes.
        let mut s = Settings::default();
        s.feed_prompted = true;
        s.check_feed = true;
        s.save(&dir).unwrap();
        let back = Settings::load(&dir);
        assert!(back.feed_prompted);
        assert!(back.check_feed);
        // Answer: no — must be remembered as answered, and stay off.
        let mut s2 = Settings::default();
        s2.feed_prompted = true;
        s2.check_feed = false;
        s2.save(&dir).unwrap();
        let back2 = Settings::load(&dir);
        assert!(back2.feed_prompted, "saying no still spends the question");
        assert!(!back2.check_feed);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_older_settings_file_is_treated_as_unasked() {
        // A file written before 0.3.2 has no `feed_prompted` key. One that
        // never configured a feed is a fresh install and must be asked.
        let dir = temp("oldini");
        std::fs::write(
            Settings::file(&dir),
            "workers=8\nuser=Alex\ncheck_feed=1\n",
        )
        .unwrap();
        let s = Settings::load(&dir);
        assert!(!s.feed_prompted, "missing key, no URL -> unasked");
        assert_eq!(s.user, "Alex");
        assert_eq!(s.feed_url, None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn one_bad_field_does_not_discard_the_rest() {
        // The old behaviour replaced the whole file with defaults when any
        // single value failed validation, so a stray character in `user` also
        // threw away the feed URL, the room server and every other preference
        // — silently, with no indication of which field was at fault.
        let dir = temp("onebad");
        std::fs::write(
            Settings::file(&dir),
            "user=Bad\u{7f}Name\n\
             feed_url=https://example.invalid/feed.json\n\
             room_server=https://rooms.example\n\
             workers=8\n\
             memory=4G\n\
             instance=pvp\n",
        )
        .unwrap();
        let s = load_and_apply(&dir);
        // The bad field fell back...
        assert_eq!(s.user, Settings::default().user, "bad user replaced");
        // ...and everything else survived.
        assert_eq!(
            s.feed_url.as_deref(),
            Some("https://example.invalid/feed.json"),
            "feed URL must survive an unrelated bad field"
        );
        assert_eq!(
            s.room_server.as_deref(),
            Some("https://rooms.example"),
            "room server must survive an unrelated bad field"
        );
        assert_eq!(s.workers, 8);
        assert_eq!(s.memory, "4G");
        assert_eq!(s.instance, "pvp");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn a_bad_room_server_is_dropped_without_touching_the_feed() {
        let dir = temp("badroom");
        std::fs::write(
            Settings::file(&dir),
            "room_server=ftp://nope\nfeed_url=https://example.invalid/f.json\n",
        )
        .unwrap();
        let s = load_and_apply(&dir);
        assert_eq!(s.room_server, None, "non-http room server dropped");
        assert_eq!(
            s.feed_url.as_deref(),
            Some("https://example.invalid/f.json"),
            "the feed is unrelated and must be kept"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn an_upgraded_file_that_already_has_a_feed_is_not_asked_again() {
        // The migration that matters: a 0.3.1 user who configured a feed has
        // already opted in. Asking them on the first start after upgrading
        // would be a regression — the feature is demonstrably in use.
        let dir = temp("upgrade");
        std::fs::write(
            Settings::file(&dir),
            "workers=8\nuser=Alex\nfeed_url=https://h/f\ncheck_feed=1\n",
        )
        .unwrap();
        let s = Settings::load(&dir);
        assert!(s.feed_prompted, "an existing feed URL counts as opted in");
        assert_eq!(s.feed_url.as_deref(), Some("https://h/f"));
        assert!(s.check_feed);
        // An explicit `feed_prompted=0` wins over the migration: a file that
        // says "not answered" was written by a build that knows the key.
        std::fs::write(
            Settings::file(&dir),
            "feed_url=https://h/f\nfeed_prompted=0\n",
        )
        .unwrap();
        assert!(!Settings::load(&dir).feed_prompted);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn missing_file_yields_defaults() {
        let dir = temp("missing");
        let s = Settings::load(&dir);
        assert_eq!(s, Settings::default());
        assert!(s.resume);
        assert!(s.progress);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn save_cannot_inject_a_second_key_line() {
        // `Settings` is public and `save` takes whatever the struct holds, so a
        // value with a newline must not be able to forge another line. The
        // `java` field is the realistic route: it is a path, only scheme-checked
        // for `feed_url`, and comes from a file the docs invite users to edit.
        let dir = temp("inject");
        let s = Settings {
            java: Some("C:/jdk/bin/javaw.exe\nuser=Admin".to_string()),
            feed_url: Some("https://h/f\ncheck_feed=0".to_string()),
            ..Settings::default()
        };
        s.save(&dir).unwrap();
        let body = std::fs::read_to_string(Settings::file(&dir)).unwrap();
        let count_key = |k: &str| {
            body.lines()
                .filter(|l| l.starts_with(&format!("{k}=")))
                .count()
        };
        assert_eq!(count_key("user"), 1, "{body}");
        assert_eq!(count_key("check_feed"), 1, "{body}");
        assert_eq!(count_key("java"), 1, "{body}");
        // The injected text is still present, just flattened onto the same line,
        // so the value is not silently truncated — only made harmless.
        assert!(body.contains("javaw.exe user=Admin"), "{body}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn tolerates_garbage() {
        let dir = temp("garbage");
        std::fs::write(
            Settings::file(&dir),
            "# comment\nnot-a-pair\nworkers=abc\nuser=\nmemory=8G\n",
        )
        .unwrap();
        let s = Settings::load(&dir);
        // Bad number falls back, empty value ignored.
        assert_eq!(s.memory, "8G");
        assert_eq!(s.workers, Settings::default().workers);
        assert_eq!(s.user, Settings::default().user);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn empty_java_means_automatic() {
        let dir = temp("nojava");
        std::fs::write(Settings::file(&dir), "java=\n").unwrap();
        assert_eq!(Settings::load(&dir).java, None);
        let _ = std::fs::remove_dir_all(&dir);
    }

    #[test]
    fn custom_colors_round_trip_and_validation() {
        use super::{format_custom_colors, parse_custom_colors};
        // #RRGGBB with and without '#', spaces tolerated.
        let s = "#010203, #FEFEFE,102030, 40 50 60,000000,FFFFFF,AABBCC,112233";
        // (the spaced entry above is intentionally malformed; use a clean one)
        let clean = "#010203,#FEFEFE,102030,405060,000000,FFFFFF,AABBCC,112233";
        let p = parse_custom_colors(clean).unwrap();
        assert_eq!(p[0], 0x030201); // COLORREF = 0x00BBGGRR
        assert_eq!(p[1], 0xFEFEFE);
        // Re-formatting always yields canonical #RRGGBB for all eight.
        let formatted = format_custom_colors(p);
        assert_eq!(formatted, "#010203,#FEFEFE,#102030,#405060,#000000,#FFFFFF,#AABBCC,#112233");
        assert_eq!(parse_custom_colors(&formatted), Some(p));
        // Wrong count / bad hex / spaces inside must be rejected.
        assert!(parse_custom_colors("#FFFFFF,#000000").is_none());
        assert!(parse_custom_colors(s).is_none());
        assert!(parse_custom_colors("#GGGGGG,#000000,#000000,#000000,#000000,#000000,#000000,#000000").is_none());
        // A Settings with a bad palette fails validation; a good one passes.
        let mut set = Settings::default();
        set.custom_colors = "garbage".to_string();
        assert!(set.validate().is_err());
        set.custom_colors = clean.to_string();
        assert!(set.validate().is_ok());
    }
}
