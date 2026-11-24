//! Player settings, persisted as a tiny `key=value` text file.
//!
//! ```text
//! subtitles=on
//! chapter1_seen=false
//! ```
//!
//! Location: `CROWNWIND_SETTINGS_PATH`, else `%APPDATA%\crownwind\settings.txt`
//! (Windows), `$XDG_CONFIG_HOME/crownwind/settings.txt` or
//! `$HOME/.config/crownwind/settings.txt`. A missing or broken file means
//! defaults; a failed write is only logged. Developer runs (menu skipped,
//! intro frame capture) never write the file.

use std::path::PathBuf;

use bevy::prelude::*;

/// Current player settings.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// Show subtitles in cinematics.
    pub subtitles: bool,
    /// The Chapter I story cinematic has been played (or skipped) once.
    pub chapter1_seen: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            subtitles: true,
            chapter1_seen: false,
        }
    }
}

fn parse_bool(v: &str) -> Option<bool> {
    match v.trim().to_ascii_lowercase().as_str() {
        "on" | "true" | "1" => Some(true),
        "off" | "false" | "0" => Some(false),
        _ => None,
    }
}

/// Parse a settings file; unknown keys and malformed lines are ignored.
pub fn parse(text: &str) -> Settings {
    let mut s = Settings::default();
    for line in text.lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let Some(value) = parse_bool(value) else {
            continue;
        };
        match key.trim() {
            "subtitles" => s.subtitles = value,
            "chapter1_seen" => s.chapter1_seen = value,
            _ => {}
        }
    }
    s
}

/// The file contents for `s`.
pub fn serialize(s: &Settings) -> String {
    format!(
        "subtitles={}\nchapter1_seen={}\n",
        if s.subtitles { "on" } else { "off" },
        s.chapter1_seen
    )
}

/// Settings file location from an environment lookup (testable).
pub fn settings_path_from(get: impl Fn(&str) -> Option<String>, windows: bool) -> Option<PathBuf> {
    let non_empty = |k: &str| get(k).filter(|v| !v.is_empty());
    if let Some(p) = non_empty("CROWNWIND_SETTINGS_PATH") {
        return Some(PathBuf::from(p));
    }
    let file = |dir: PathBuf| dir.join("crownwind").join("settings.txt");
    if windows {
        return non_empty("APPDATA").map(|d| file(PathBuf::from(d)));
    }
    if let Some(d) = non_empty("XDG_CONFIG_HOME") {
        return Some(file(PathBuf::from(d)));
    }
    non_empty("HOME").map(|h| file(PathBuf::from(h).join(".config")))
}

/// Where settings live and whether this run may write them.
#[derive(Resource, Debug, Clone)]
pub struct SettingsStore {
    pub path: Option<PathBuf>,
    pub persist: bool,
}

impl SettingsStore {
    pub fn load(&self) -> Settings {
        self.path
            .as_ref()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .map(|t| parse(&t))
            .unwrap_or_default()
    }

    pub fn save(&self, s: &Settings) {
        if !self.persist {
            return;
        }
        let Some(path) = &self.path else {
            return;
        };
        let result = path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(path, serialize(s)));
        match result {
            Ok(()) => info!("settings saved to {}", path.display()),
            Err(e) => warn!("could not save settings to {}: {e}", path.display()),
        }
    }
}

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        let persist = crate::menu::initial_state() == crate::AppState::MainMenu
            && std::env::var("CROWNWIND_INTRO_FRAMES").is_err();
        let store = SettingsStore {
            path: settings_path_from(|k| std::env::var(k).ok(), cfg!(windows)),
            persist,
        };
        let settings = store.load();
        info!("settings: {settings:?} (persist: {persist})");
        app.insert_resource(settings).insert_resource(store);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults() {
        assert_eq!(
            Settings::default(),
            Settings {
                subtitles: true,
                chapter1_seen: false
            }
        );
    }

    #[test]
    fn round_trip() {
        for s in [
            Settings {
                subtitles: false,
                chapter1_seen: true,
            },
            Settings::default(),
        ] {
            assert_eq!(parse(&serialize(&s)), s);
        }
        assert_eq!(
            serialize(&Settings::default()),
            "subtitles=on\nchapter1_seen=false\n"
        );
    }

    #[test]
    fn tolerant_parse() {
        assert_eq!(parse(""), Settings::default());
        assert_eq!(
            parse("garbage\n=\nfoo=bar\nsubtitles = OFF \r\nchapter1_seen=1\r\n"),
            Settings {
                subtitles: false,
                chapter1_seen: true
            }
        );
        assert_eq!(parse("subtitles=maybe"), Settings::default());
    }

    #[test]
    fn path_priority() {
        fn env(m: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
            move |k| m.iter().find(|(a, _)| *a == k).map(|(_, v)| v.to_string())
        }
        assert_eq!(
            settings_path_from(
                env(&[("CROWNWIND_SETTINGS_PATH", "/x/s.txt"), ("HOME", "/h")]),
                false
            ),
            Some("/x/s.txt".into())
        );
        assert_eq!(
            settings_path_from(env(&[("XDG_CONFIG_HOME", "/c"), ("HOME", "/h")]), false),
            Some("/c/crownwind/settings.txt".into())
        );
        assert_eq!(
            settings_path_from(env(&[("HOME", "/h")]), false),
            Some("/h/.config/crownwind/settings.txt".into())
        );
        assert_eq!(settings_path_from(env(&[]), false), None);
    }

    #[test]
    fn store_saves_and_loads_in_new_dir() {
        let root = std::env::temp_dir().join(format!("crownwind-settings-{}", std::process::id()));
        let store = SettingsStore {
            path: Some(root.join("nested").join("settings.txt")),
            persist: true,
        };
        let s = Settings {
            subtitles: false,
            chapter1_seen: true,
        };
        store.save(&s);
        assert_eq!(store.load(), s);
        let off = SettingsStore {
            persist: false,
            ..store.clone()
        };
        off.save(&Settings::default());
        assert_eq!(store.load(), s);
        let _ = std::fs::remove_dir_all(root);
    }
}
