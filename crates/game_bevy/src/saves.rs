//! Save slots: three files holding chapter progress.
//!
//! ```text
//! chapter=1
//! completed=0
//! saved_at=1795636200
//! ```
//!
//! Location: `CROWNWIND_SAVES_DIR`, else `saves/` next to
//! `CROWNWIND_SETTINGS_PATH`, else `<settings dir>/saves`
//! (`~/.config/crownwind/saves`). A slot is written when a new game starts
//! and at the end of each chapter, never mid-chapter. A file that exists but
//! cannot be read is `Corrupt`: shown, never overwritten, only deletable.
//! Developer runs never write or delete saves unless a directory is given
//! explicitly.

use std::path::PathBuf;

use bevy::prelude::*;

use crate::settings::{may_persist, settings_path_from};

pub const SLOTS: usize = 3;
/// Highest chapter that exists; finishing it replays it.
pub const LAST_CHAPTER: u32 = 2;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveData {
    /// Chapter to play when the slot is loaded (1-based).
    pub chapter: u32,
    /// Highest finished chapter (0 = none).
    pub completed: u32,
    /// Unix seconds of the last write.
    pub saved_at: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SlotState {
    Empty,
    Used(SaveData),
    Corrupt,
}

pub fn parse_save(text: &str) -> Option<SaveData> {
    let mut chapter = None;
    let mut completed = 0;
    let mut saved_at = 0;
    for line in text.trim_start_matches('\u{feff}').lines() {
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "chapter" => chapter = Some(value.parse::<u32>().ok()?),
            "completed" => completed = value.parse().ok()?,
            "saved_at" => saved_at = value.parse().ok()?,
            _ => {}
        }
    }
    let chapter = chapter.filter(|&c| c >= 1)?;
    Some(SaveData {
        chapter,
        completed,
        saved_at,
    })
}

pub fn serialize_save(d: &SaveData) -> String {
    format!(
        "chapter={}\ncompleted={}\nsaved_at={}\n",
        d.chapter, d.completed, d.saved_at
    )
}

pub fn new_game(now: u64) -> SaveData {
    SaveData {
        chapter: 1,
        completed: 0,
        saved_at: now,
    }
}

/// Progress after finishing chapter `finished`.
pub fn after_chapter(d: &SaveData, finished: u32, now: u64) -> SaveData {
    SaveData {
        chapter: (finished + 1).min(LAST_CHAPTER),
        completed: d.completed.max(finished),
        saved_at: now,
    }
}

/// "az önce", "5 dakika önce", "2 saat önce", "dün", "3 gün önce".
pub fn relative_age(now: u64, then: u64) -> String {
    let secs = now.saturating_sub(then);
    match secs {
        0..60 => "az önce".into(),
        60..3_600 => format!("{} dakika önce", secs / 60),
        3_600..86_400 => format!("{} saat önce", secs / 3_600),
        86_400..172_800 => "dün".into(),
        _ => format!("{} gün önce", secs / 86_400),
    }
}

impl SaveData {
    pub fn resume_chapter(&self) -> u32 {
        if self.completed >= 1 {
            2
        } else {
            self.chapter.min(LAST_CHAPTER)
        }
    }
}
pub fn chapter_label(chapter: u32) -> &'static str {
    if chapter == 2 {
        "Bölüm II"
    } else {
        "Chapter I · Windwood Forest"
    }
}

pub fn saves_dir_from(get: impl Fn(&str) -> Option<String>, windows: bool) -> Option<PathBuf> {
    if let Some(dir) = get("CROWNWIND_SAVES_DIR").filter(|v| !v.is_empty()) {
        return Some(PathBuf::from(dir));
    }
    // Next to the settings file (explicit or default).
    settings_path_from(get, windows).map(|p| {
        p.parent()
            .map_or_else(PathBuf::new, PathBuf::from)
            .join("saves")
    })
}

/// Settings rule, plus an explicit `CROWNWIND_SAVES_DIR` allows writing.
pub fn may_persist_saves(get: impl Fn(&str) -> Option<String>) -> bool {
    get("CROWNWIND_SAVES_DIR").is_some_and(|v| !v.is_empty()) || may_persist(get)
}

/// Where the slots live and whether this run may change them.
#[derive(Resource, Debug, Clone)]
pub struct SaveStore {
    pub dir: Option<PathBuf>,
    pub persist: bool,
}

impl SaveStore {
    pub fn path(&self, slot: usize) -> Option<PathBuf> {
        (1..=SLOTS)
            .contains(&slot)
            .then(|| {
                self.dir
                    .as_ref()
                    .map(|d| d.join(format!("kayit{slot}.txt")))
            })
            .flatten()
    }

    pub fn load(&self, slot: usize) -> SlotState {
        let Some(path) = self.path(slot) else {
            return SlotState::Empty;
        };
        match std::fs::read(&path) {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => SlotState::Empty,
            Err(e) => {
                warn!("could not read {}: {e}", path.display());
                SlotState::Corrupt
            }
            Ok(bytes) => String::from_utf8(bytes)
                .ok()
                .and_then(|t| parse_save(&t))
                .map_or(SlotState::Corrupt, SlotState::Used),
        }
    }

    pub fn load_all(&self) -> [SlotState; SLOTS] {
        std::array::from_fn(|i| self.load(i + 1))
    }

    /// Write via a temp file + rename. `persist == false` pretends success.
    pub fn write(&self, slot: usize, d: &SaveData) -> bool {
        if !self.persist {
            return true;
        }
        let Some(path) = self.path(slot) else {
            return false;
        };
        let tmp = path.with_extension("txt.tmp");
        let result = path
            .parent()
            .map_or(Ok(()), std::fs::create_dir_all)
            .and_then(|()| std::fs::write(&tmp, serialize_save(d)))
            .and_then(|()| std::fs::rename(&tmp, &path));
        match result {
            Ok(()) => {
                info!("saved slot {slot} to {}", path.display());
                true
            }
            Err(e) => {
                warn!("could not save slot {slot} to {}: {e}", path.display());
                let _ = std::fs::remove_file(&tmp);
                false
            }
        }
    }

    pub fn delete(&self, slot: usize) -> bool {
        if !self.persist {
            return true;
        }
        let Some(path) = self.path(slot) else {
            return false;
        };
        match std::fs::remove_file(&path) {
            Ok(()) => {
                info!("deleted slot {slot}");
                true
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => true,
            Err(e) => {
                warn!("could not delete {}: {e}", path.display());
                false
            }
        }
    }
}

pub fn now_secs() -> u64 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// The slot chosen in the menu (`None` in runs that skip the menu).
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct ActiveSlot {
    pub slot: Option<usize>,
    pub chapter: u32,
    pub new_game: bool,
}

impl Default for ActiveSlot {
    fn default() -> Self {
        Self {
            slot: None,
            chapter: 1,
            new_game: false,
        }
    }
}

pub struct SavesPlugin;

impl Plugin for SavesPlugin {
    fn build(&self, app: &mut App) {
        let env = |k: &str| std::env::var(k).ok();
        let store = SaveStore {
            dir: saves_dir_from(env, cfg!(windows)),
            persist: crate::menu::initial_state() == crate::AppState::MainMenu
                && may_persist_saves(env),
        };
        info!("saves: {:?} (persist: {})", store.dir, store.persist);
        app.insert_resource(store).init_resource::<ActiveSlot>();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn env(m: &'static [(&'static str, &'static str)]) -> impl Fn(&str) -> Option<String> {
        move |k| m.iter().find(|(a, _)| *a == k).map(|(_, v)| v.to_string())
    }

    #[test]
    fn round_trip_and_format() {
        let d = SaveData {
            chapter: 1,
            completed: 1,
            saved_at: 1_795_636_200,
        };
        assert_eq!(parse_save(&serialize_save(&d)), Some(d.clone()));
        assert_eq!(
            serialize_save(&new_game(5)),
            "chapter=1\ncompleted=0\nsaved_at=5\n"
        );
    }

    #[test]
    fn corrupt_inputs() {
        assert_eq!(parse_save(""), None);
        assert_eq!(parse_save("garbage"), None);
        assert_eq!(parse_save("chapter=0\n"), None);
        assert_eq!(parse_save("chapter=x\n"), None);
        assert_eq!(
            parse_save("\u{feff}chapter=1\r\ncompleted=1\r\n"),
            Some(SaveData {
                chapter: 1,
                completed: 1,
                saved_at: 0
            })
        );
    }

    #[test]
    fn chapter_end_rule() {
        let d = after_chapter(&new_game(1), 1, 9);
        assert_eq!(
            d,
            SaveData {
                chapter: 2,
                completed: 1,
                saved_at: 9
            }
        );
        assert_eq!(after_chapter(&d, 1, 10).completed, 1);
        assert_eq!(chapter_label(1), "Chapter I · Windwood Forest");
    }

    #[test]
    fn relative_ages() {
        let n = 1_000_000;
        assert_eq!(relative_age(n, n - 10), "az önce");
        assert_eq!(relative_age(n, n - 5 * 60), "5 dakika önce");
        assert_eq!(relative_age(n, n - 2 * 3600), "2 saat önce");
        assert_eq!(relative_age(n, n - 30 * 3600), "dün");
        assert_eq!(relative_age(n, n - 3 * 86_400), "3 gün önce");
        assert_eq!(relative_age(n, n + 50), "az önce");
    }

    #[test]
    fn dir_priority_and_persist() {
        assert_eq!(
            saves_dir_from(env(&[("CROWNWIND_SAVES_DIR", "/s"), ("HOME", "/h")]), false),
            Some("/s".into())
        );
        assert_eq!(
            saves_dir_from(env(&[("CROWNWIND_SETTINGS_PATH", "/x/set.txt")]), false),
            Some("/x/saves".into())
        );
        assert_eq!(
            saves_dir_from(env(&[("HOME", "/h")]), false),
            Some("/h/.config/crownwind/saves".into())
        );
        assert!(may_persist_saves(env(&[])));
        assert!(!may_persist_saves(env(&[("CROWNWIND_FORCE_STORY", "1")])));
        assert!(may_persist_saves(env(&[
            ("CROWNWIND_FORCE_STORY", "1"),
            ("CROWNWIND_SAVES_DIR", "/s")
        ])));
        // Empty values point nowhere: the real saves stay protected.
        assert!(!may_persist_saves(env(&[
            ("CROWNWIND_FORCE_STORY", "1"),
            ("CROWNWIND_SAVES_DIR", "")
        ])));
        assert!(!may_persist_saves(env(&[
            ("CROWNWIND_FORCE_STORY", "1"),
            ("CROWNWIND_SETTINGS_PATH", "")
        ])));
    }

    #[test]
    fn store_write_load_delete() {
        let root = std::env::temp_dir().join(format!("crownwind-saves-{}", std::process::id()));
        let store = SaveStore {
            dir: Some(root.join("nested")),
            persist: true,
        };
        assert_eq!(store.load(2), SlotState::Empty);
        assert!(store.write(2, &new_game(7)));
        assert_eq!(store.load(2), SlotState::Used(new_game(7)));
        let leftovers = std::fs::read_dir(root.join("nested"))
            .unwrap()
            .filter(|e| {
                e.as_ref()
                    .unwrap()
                    .path()
                    .extension()
                    .is_some_and(|x| x == "tmp")
            })
            .count();
        assert_eq!(leftovers, 0);
        std::fs::write(store.path(3).unwrap(), "nonsense").unwrap();
        assert_eq!(store.load(3), SlotState::Corrupt);
        let all = store.load_all();
        assert_eq!(all[0], SlotState::Empty);
        assert_eq!(all[2], SlotState::Corrupt);
        assert!(store.delete(2));
        assert_eq!(store.load(2), SlotState::Empty);
        assert!(store.delete(1));
        let off = SaveStore {
            persist: false,
            ..store.clone()
        };
        assert!(off.write(1, &new_game(1)));
        assert_eq!(store.load(1), SlotState::Empty);
        assert!(off.delete(3));
        assert_eq!(store.load(3), SlotState::Corrupt);
        assert_eq!(store.path(0), None);
        assert_eq!(store.path(4), None);
        let _ = std::fs::remove_dir_all(root);
    }
}
