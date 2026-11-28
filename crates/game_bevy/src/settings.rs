//! Player settings, persisted as a tiny `key=value` text file.
//!
//! ```text
//! subtitles=on
//! ```
//!
//! Location: `CROWNWIND_SETTINGS_PATH`, else `%APPDATA%\crownwind\settings.txt`
//! (Windows), `$XDG_CONFIG_HOME/crownwind/settings.txt` or
//! `$HOME/.config/crownwind/settings.txt`. A missing or broken file means
//! defaults; a failed write is only logged. Developer runs (menu skipped or
//! any developer switch, see [`may_persist`]) never write the player's file.

use std::path::PathBuf;

use bevy::prelude::*;

/// Current player settings.
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct Settings {
    /// Show subtitles in cinematics.
    pub subtitles: bool,
    pub fps_counter: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            subtitles: true,
            fps_counter: false,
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
            "fps_counter" => s.fps_counter = value,
            _ => {}
        }
    }
    s
}

/// The file contents for `s`.
pub fn serialize(s: &Settings) -> String {
    format!(
        "subtitles={}\nfps_counter={}\n",
        if s.subtitles { "on" } else { "off" },
        if s.fps_counter { "on" } else { "off" }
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

/// Whether this run may write the settings file (from an env lookup).
/// Developer runs (screenshots, autostart, forced/skipped story, scripted
/// keys, frame capture) never touch the player's real settings file; with an
/// explicit `CROWNWIND_SETTINGS_PATH` the file is the developer's own.
pub fn may_persist(get: impl Fn(&str) -> Option<String>) -> bool {
    const DEV: [&str; 8] = [
        "CROWNWIND_SCREENSHOT",
        "CROWNWIND_SCREENSHOT_SERIES",
        "CROWNWIND_MENU_AUTOSTART",
        "CROWNWIND_MENU_FRAMES",
        "CROWNWIND_FORCE_STORY",
        "CROWNWIND_SKIP_STORY",
        "CROWNWIND_INTRO_SPACE_AT",
        "CROWNWIND_INTRO_FRAMES",
    ];
    get("CROWNWIND_SETTINGS_PATH").is_some_and(|v| !v.is_empty())
        || DEV.iter().all(|k| get(k).is_none())
}

pub struct SettingsPlugin;

impl Plugin for SettingsPlugin {
    fn build(&self, app: &mut App) {
        let persist = crate::menu::initial_state() == crate::AppState::MainMenu
            && may_persist(|k| std::env::var(k).ok());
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
                fps_counter: false
            }
        );
    }

    #[test]
    fn round_trip() {
        for s in [
            Settings {
                subtitles: false,
                ..Settings::default()
            },
            Settings {
                fps_counter: true,
                ..Settings::default()
            },
            Settings::default(),
        ] {
            assert_eq!(parse(&serialize(&s)), s);
        }
        assert_eq!(
            serialize(&Settings::default()),
            "subtitles=on\nfps_counter=off\n"
        );
    }

    #[test]
    fn old_seen_key_is_ignored() {
        assert_eq!(
            parse("subtitles=off\nchapter1_seen=true\n"),
            Settings {
                subtitles: false,
                ..Settings::default()
            }
        );
    }

    #[test]
    fn tolerant_parse() {
        assert_eq!(parse(""), Settings::default());
        assert_eq!(
            parse("garbage\n=\nfoo=bar\nsubtitles = OFF \r\nchapter1_seen=1\r\n"),
            Settings {
                subtitles: false,
                ..Settings::default()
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
    fn developer_runs_do_not_persist_unless_path_given() {
        fn env(m: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
            move |k| m.iter().find(|(a, _)| *a == k).map(|(_, v)| v.to_string())
        }
        assert!(may_persist(env(&[])));
        for key in [
            "CROWNWIND_SCREENSHOT",
            "CROWNWIND_SCREENSHOT_SERIES",
            "CROWNWIND_MENU_AUTOSTART",
            "CROWNWIND_MENU_FRAMES",
            "CROWNWIND_FORCE_STORY",
            "CROWNWIND_SKIP_STORY",
            "CROWNWIND_INTRO_SPACE_AT",
            "CROWNWIND_INTRO_FRAMES",
        ] {
            let one: &'static [(&'static str, &'static str)] = Box::leak(Box::new([(key, "1")]));
            assert!(!may_persist(env(one)), "{key}");
        }
        // An explicit settings file is the developer's own: writing it is fine.
        assert!(may_persist(env(&[
            ("CROWNWIND_FORCE_STORY", "1"),
            ("CROWNWIND_SETTINGS_PATH", "/tmp/x.txt")
        ])));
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
            ..Settings::default()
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
