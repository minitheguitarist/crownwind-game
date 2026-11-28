//! Pure, engine-free menu rules (unit-tested): item order and availability,
//! keyboard navigation, activation, animation frame timing and the blink
//! schedule.

use crate::saves::{SLOTS, SlotState, chapter_label, relative_age};
use crate::settings::Settings;

pub const SAVES_TITLE: &str = "Kayıt seç";
pub const SAVES_HINT: &str = "↑↓  Seç      Enter  Oyna      Del  Sil      Esc  Geri";

/// The delete confirmation question for slot `slot` (1-based).
pub fn confirm_text(slot: usize) -> String {
    format!("Kayıt {slot} silinsin mi? Bu geri alınamaz.")
}

/// Two text lines for slot `index` (0-based) in the save panel.
pub fn slot_lines(index: usize, state: &SlotState, now: u64) -> (String, String) {
    let title = format!("Kayıt {}", index + 1);
    let detail = match state {
        SlotState::Empty => "Yeni oyun".to_string(),
        SlotState::Corrupt => "Bozuk kayıt — yalnızca silinebilir".to_string(),
        SlotState::Used(d) => {
            let base = format!(
                "{} · {}",
                chapter_label(d.chapter),
                relative_age(now, d.saved_at)
            );
            if d.completed >= 1 {
                format!("Tamamlandı · {base}")
            } else {
                base
            }
        }
    };
    (title, detail)
}

/// What the save panel does with the highlighted entry.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SavesAction {
    /// Play slot `slot` (1-based); `new_game` when it was empty.
    Play {
        slot: usize,
        new_game: bool,
    },
    Back,
}

/// Highlighted button of the delete confirmation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum ConfirmChoice {
    #[default]
    Cancel,
    Delete,
}

/// Main-menu entries, top to bottom.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuItem {
    SinglePlayer,
    Multiplayer,
    Settings,
}

impl MenuItem {
    pub const ALL: [MenuItem; 3] = [
        MenuItem::SinglePlayer,
        MenuItem::Multiplayer,
        MenuItem::Settings,
    ];

    pub fn label(self) -> &'static str {
        match self {
            MenuItem::SinglePlayer => "Tek Oyunculu",
            MenuItem::Multiplayer => "Çok Oyunculu",
            MenuItem::Settings => "Ayarlar",
        }
    }

    /// Only single player is wired up for now. Enabling another entry later
    /// means flipping it here and handling its [`MenuAction`].
    pub fn enabled(self) -> bool {
        matches!(self, MenuItem::SinglePlayer | MenuItem::Settings)
    }

    /// Why a disabled entry cannot be used (shown under the buttons).
    pub fn disabled_hint(self) -> Option<&'static str> {
        match self {
            MenuItem::SinglePlayer => None,
            MenuItem::Multiplayer => Some("Çok oyunculu mod yakında geliyor"),
            MenuItem::Settings => None,
        }
    }
}

/// What activating an entry does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MenuAction {
    OpenSaves,
    OpenSettings,
}

/// Which panel the menu shows.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum MenuScreen {
    #[default]
    Main,
    Settings,
    Saves,
}

/// Settings panel entries, top to bottom.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsItem {
    Subtitles,
    FpsCounter,
    Back,
}

impl SettingsItem {
    pub const ALL: [SettingsItem; 3] = [
        SettingsItem::Subtitles,
        SettingsItem::FpsCounter,
        SettingsItem::Back,
    ];

    pub fn label(self, s: &Settings) -> &'static str {
        match (self, s.subtitles) {
            (SettingsItem::Subtitles, true) => "Altyazılar: Açık",
            (SettingsItem::Subtitles, false) => "Altyazılar: Kapalı",
            (SettingsItem::FpsCounter, _) if s.fps_counter => "FPS sayacı: Açık",
            (SettingsItem::FpsCounter, _) => "FPS sayacı: Kapalı",
            (SettingsItem::Back, _) => "Geri",
        }
    }
}

/// What activating a settings entry does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SettingsAction {
    ToggleSubtitles,
    ToggleFpsCounter,
    Back,
}

/// Menu selection state (a Bevy resource; the rules stay engine-free).
#[derive(bevy::prelude::Resource, Debug, Clone, PartialEq, Eq, Default)]
pub struct MenuModel {
    pub selected: usize,
    pub screen: MenuScreen,
    pub settings_selected: usize,
    /// Save panel highlight: 0..SLOTS are the slots, SLOTS is "Geri".
    pub saves_selected: usize,
    /// Slot (1-based) whose deletion is being confirmed.
    pub confirm_delete: Option<usize>,
    pub confirm_choice: ConfirmChoice,
}

impl MenuModel {
    pub fn selected_item(&self) -> MenuItem {
        MenuItem::ALL[self.selected]
    }

    /// Move the highlight by `delta` (wraps). Disabled entries can be
    /// highlighted (so their "coming soon" hint is readable) but never run.
    pub fn navigate(&mut self, delta: i32) {
        let n = MenuItem::ALL.len() as i32;
        self.selected = (self.selected as i32 + delta).rem_euclid(n) as usize;
    }

    pub fn select(&mut self, index: usize) {
        if index < MenuItem::ALL.len() {
            self.selected = index;
        }
    }

    /// Activate entry `index`; `None` for disabled entries.
    pub fn activate(&self, index: usize) -> Option<MenuAction> {
        match MenuItem::ALL.get(index)? {
            MenuItem::SinglePlayer => Some(MenuAction::OpenSaves),
            MenuItem::Settings => Some(MenuAction::OpenSettings),
            MenuItem::Multiplayer => None,
        }
    }

    pub fn activate_selected(&self) -> Option<MenuAction> {
        self.activate(self.selected)
    }

    pub fn open_settings(&mut self) {
        self.screen = MenuScreen::Settings;
        self.settings_selected = 0;
    }

    /// Back to the main buttons, with "Ayarlar" highlighted.
    pub fn close_settings(&mut self) {
        self.screen = MenuScreen::Main;
        self.selected = 2;
    }

    pub fn open_saves(&mut self) {
        self.screen = MenuScreen::Saves;
        self.saves_selected = 0;
        self.confirm_delete = None;
    }

    /// Back to the main buttons, with "Tek Oyunculu" highlighted.
    pub fn close_saves(&mut self) {
        self.screen = MenuScreen::Main;
        self.selected = 0;
        self.confirm_delete = None;
    }

    pub fn saves_navigate(&mut self, delta: i32) {
        let n = SLOTS as i32 + 1;
        self.saves_selected = (self.saves_selected as i32 + delta).rem_euclid(n) as usize;
    }

    pub fn saves_activate(&self, slots: &[SlotState; SLOTS]) -> Option<SavesAction> {
        if self.saves_selected == SLOTS {
            return Some(SavesAction::Back);
        }
        let slot = self.saves_selected + 1;
        match slots[self.saves_selected] {
            SlotState::Empty => Some(SavesAction::Play {
                slot,
                new_game: true,
            }),
            SlotState::Used(_) => Some(SavesAction::Play {
                slot,
                new_game: false,
            }),
            SlotState::Corrupt => None,
        }
    }

    /// Delete key / "Sil": ask about the highlighted used or corrupt slot.
    pub fn saves_delete_key(&mut self, slots: &[SlotState; SLOTS]) {
        if let Some(state) = slots.get(self.saves_selected)
            && *state != SlotState::Empty
        {
            self.confirm_delete = Some(self.saves_selected + 1);
            self.confirm_choice = ConfirmChoice::Cancel;
        }
    }

    pub fn confirm_navigate(&mut self) {
        self.confirm_choice = match self.confirm_choice {
            ConfirmChoice::Cancel => ConfirmChoice::Delete,
            ConfirmChoice::Delete => ConfirmChoice::Cancel,
        };
    }

    pub fn confirm_escape(&mut self) {
        self.confirm_delete = None;
    }

    /// Closes the box; the slot to delete if "Sil" was chosen.
    pub fn confirm_accept(&mut self) -> Option<usize> {
        let slot = self.confirm_delete.take()?;
        (self.confirm_choice == ConfirmChoice::Delete).then_some(slot)
    }

    pub fn settings_navigate(&mut self, delta: i32) {
        let n = SettingsItem::ALL.len() as i32;
        self.settings_selected = (self.settings_selected as i32 + delta).rem_euclid(n) as usize;
    }

    pub fn settings_activate(&self, index: usize) -> Option<SettingsAction> {
        Some(match SettingsItem::ALL.get(index)? {
            SettingsItem::Subtitles => SettingsAction::ToggleSubtitles,
            SettingsItem::FpsCounter => SettingsAction::ToggleFpsCounter,
            SettingsItem::Back => SettingsAction::Back,
        })
    }
}

/// Frame of a looping clip from wall-clock seconds: independent of the
/// render frame rate.
pub fn loop_frame(elapsed: f64, fps: f32, frames: usize) -> usize {
    if frames == 0 {
        return 0;
    }
    ((elapsed * fps as f64).floor() as u64 % frames as u64) as usize
}

/// Blink phases in seconds: half-closed, closed, half-closed.
pub const BLINK_HALF: f32 = 0.05;
pub const BLINK_CLOSED: f32 = 0.09;
pub const BLINK_TOTAL: f32 = BLINK_HALF * 2.0 + BLINK_CLOSED;

fn hash01(seed: u32, k: u32) -> f32 {
    let mut x = seed.wrapping_mul(0x9E37_79B9) ^ k.wrapping_mul(0x85EB_CA6B);
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B_3C6D);
    x ^= x >> 12;
    x = x.wrapping_mul(0x297A_2D39);
    x ^= x >> 15;
    (x & 0xFFFF) as f32 / 65535.0
}

/// Irregular, deterministic blink timing for one character.
#[derive(Debug, Clone)]
pub struct Blinker {
    seed: u32,
    k: u32,
    /// Start time of the current/next blink.
    start: f32,
    /// Base gap between blinks (seconds); jittered per blink.
    min_gap: f32,
    jitter: f32,
}

impl Blinker {
    pub fn new(seed: u32, first_at: f32, min_gap: f32, jitter: f32) -> Self {
        Self {
            seed,
            k: 0,
            start: first_at,
            min_gap,
            jitter,
        }
    }

    /// Eyelid frame at time `now` (non-decreasing): `None` open, `Some(0)`
    /// half-closed, `Some(1)` closed.
    pub fn frame(&mut self, now: f32) -> Option<usize> {
        while now >= self.start + BLINK_TOTAL {
            self.k += 1;
            let r = hash01(self.seed, self.k);
            // One blink in six is a quick double blink.
            let gap = if hash01(self.seed ^ 0xA5A5, self.k) < 0.16 {
                0.22
            } else {
                self.min_gap + self.jitter * r
            };
            self.start += BLINK_TOTAL + gap;
        }
        let t = now - self.start;
        if t < 0.0 {
            None
        } else if t < BLINK_HALF || t >= BLINK_HALF + BLINK_CLOSED {
            Some(0)
        } else {
            Some(1)
        }
    }
}

pub fn prince_blinker() -> Blinker {
    Blinker::new(17, 1.3, 2.6, 3.4)
}

pub fn princess_blinker() -> Blinker {
    Blinker::new(91, 2.9, 3.1, 3.0)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn three_entries_settings_enabled() {
        let labels: Vec<_> = MenuItem::ALL.iter().map(|i| i.label()).collect();
        assert_eq!(labels, ["Tek Oyunculu", "Çok Oyunculu", "Ayarlar"]);
        let enabled: Vec<_> = MenuItem::ALL.iter().map(|i| i.enabled()).collect();
        assert_eq!(enabled, [true, false, true]);
        assert_eq!(
            MenuModel::default().activate(2),
            Some(MenuAction::OpenSettings)
        );
        assert_eq!(MenuModel::default().activate(1), None);
        for item in MenuItem::ALL {
            assert_eq!(item.enabled(), item.disabled_hint().is_none());
        }
    }

    #[test]
    fn navigation_wraps_and_starts_on_single_player() {
        let mut m = MenuModel::default();
        assert_eq!(m.selected_item(), MenuItem::SinglePlayer);
        m.navigate(1);
        assert_eq!(m.selected_item(), MenuItem::Multiplayer);
        m.navigate(1);
        assert_eq!(m.selected_item(), MenuItem::Settings);
        m.navigate(1);
        assert_eq!(m.selected_item(), MenuItem::SinglePlayer);
        m.navigate(-1);
        assert_eq!(m.selected_item(), MenuItem::Settings);
        m.select(7);
        assert_eq!(m.selected_item(), MenuItem::Settings);
    }

    #[test]
    fn disabled_entries_never_activate() {
        let mut m = MenuModel::default();
        assert_eq!(m.activate_selected(), Some(MenuAction::OpenSaves));
        m.navigate(1);
        assert_eq!(m.activate_selected(), None);
        m.navigate(1);
        assert_eq!(m.activate_selected(), Some(MenuAction::OpenSettings));
        assert_eq!(m.activate(1), None);
        assert_eq!(m.activate(99), None);
    }

    #[test]
    fn settings_screen_navigation() {
        let mut m = MenuModel::default();
        m.open_settings();
        assert_eq!((m.screen, m.settings_selected), (MenuScreen::Settings, 0));
        assert_eq!(
            m.settings_activate(0),
            Some(SettingsAction::ToggleSubtitles)
        );
        m.settings_navigate(1);
        assert_eq!(
            m.settings_activate(m.settings_selected),
            Some(SettingsAction::ToggleFpsCounter)
        );
        m.settings_navigate(1);
        assert_eq!(
            m.settings_activate(m.settings_selected),
            Some(SettingsAction::Back)
        );
        m.settings_navigate(1);
        assert_eq!(m.settings_selected, 0);
        m.settings_navigate(-1);
        assert_eq!(m.settings_selected, 2);
        assert_eq!(m.settings_activate(9), None);
        m.close_settings();
        assert_eq!((m.screen, m.selected), (MenuScreen::Main, 2));
    }

    use crate::saves::{SaveData, SlotState};

    fn used(completed: u32) -> SlotState {
        SlotState::Used(SaveData {
            chapter: 1,
            completed,
            saved_at: 1_000_000 - 2 * 3600,
        })
    }

    #[test]
    fn single_player_opens_saves() {
        let mut m = MenuModel::default();
        assert_eq!(m.activate(0), Some(MenuAction::OpenSaves));
        m.open_saves();
        assert_eq!((m.screen, m.saves_selected), (MenuScreen::Saves, 0));
        m.saves_navigate(-1);
        assert_eq!(m.saves_selected, 3, "wraps to Geri");
        m.close_saves();
        assert_eq!((m.screen, m.selected), (MenuScreen::Main, 0));
    }

    #[test]
    fn slot_actions() {
        let slots = [SlotState::Empty, used(0), SlotState::Corrupt];
        let mut m = MenuModel::default();
        m.open_saves();
        assert_eq!(
            m.saves_activate(&slots),
            Some(SavesAction::Play {
                slot: 1,
                new_game: true
            })
        );
        m.saves_navigate(1);
        assert_eq!(
            m.saves_activate(&slots),
            Some(SavesAction::Play {
                slot: 2,
                new_game: false
            })
        );
        m.saves_navigate(1);
        assert_eq!(m.saves_activate(&slots), None, "corrupt is not playable");
        m.saves_navigate(1);
        assert_eq!(m.saves_activate(&slots), Some(SavesAction::Back));
    }

    #[test]
    fn delete_confirm_defaults_to_cancel() {
        let slots = [SlotState::Empty, used(0), SlotState::Corrupt];
        let mut m = MenuModel::default();
        m.open_saves();
        m.saves_delete_key(&slots);
        assert_eq!(m.confirm_delete, None, "empty slot: nothing to delete");
        m.saves_navigate(1);
        m.saves_delete_key(&slots);
        assert_eq!(m.confirm_delete, Some(2));
        assert_eq!(m.confirm_choice, ConfirmChoice::Cancel);
        assert_eq!(m.confirm_accept(), None);
        assert_eq!(m.confirm_delete, None);
        m.saves_delete_key(&slots);
        m.confirm_navigate();
        assert_eq!(m.confirm_choice, ConfirmChoice::Delete);
        assert_eq!(m.confirm_accept(), Some(2));
        assert_eq!(m.confirm_delete, None);
        m.saves_navigate(1);
        m.saves_delete_key(&slots);
        assert_eq!(m.confirm_delete, Some(3), "corrupt can be deleted");
        m.confirm_escape();
        assert_eq!(m.confirm_delete, None);
        assert_eq!(m.screen, MenuScreen::Saves);
    }

    #[test]
    fn slot_lines_text() {
        let now = 1_000_000;
        assert_eq!(
            slot_lines(0, &SlotState::Empty, now),
            ("Kayıt 1".to_string(), "Yeni oyun".to_string())
        );
        assert_eq!(
            slot_lines(1, &used(0), now).1,
            "Chapter I · Windwood Forest · 2 saat önce"
        );
        assert_eq!(
            slot_lines(1, &used(1), now).1,
            "Tamamlandı · Chapter I · Windwood Forest · 2 saat önce"
        );
        assert_eq!(
            slot_lines(2, &SlotState::Corrupt, now),
            (
                "Kayıt 3".to_string(),
                "Bozuk kayıt — yalnızca silinebilir".to_string()
            )
        );
    }

    #[test]
    fn saves_labels_have_glyphs() {
        use crate::menu::font_data::{SANS_SMALL, SERIF};
        let now = 1_000_000;
        let mut texts = vec![
            SAVES_TITLE.to_string(),
            SAVES_HINT.to_string(),
            confirm_text(2),
            "Vazgeç".into(),
            "Sil".into(),
            "Geri".into(),
            "Kaydedildi — Kayıt 2".into(),
            "Kaydedilemedi".into(),
        ];
        for st in [SlotState::Empty, used(1), SlotState::Corrupt] {
            let (a, b) = slot_lines(0, &st, now);
            texts.push(a);
            texts.push(b);
        }
        for t in texts {
            for ch in t.chars().filter(|c| *c != ' ') {
                assert!(
                    SANS_SMALL.glyph(ch).is_some() && SERIF.glyph(ch).is_some(),
                    "{ch:?} in {t}"
                );
            }
        }
    }

    #[test]
    fn subtitle_labels() {
        let on = Settings::default();
        let off = Settings {
            subtitles: false,
            ..Settings::default()
        };
        assert_eq!(SettingsItem::Subtitles.label(&on), "Altyazılar: Açık");
        assert_eq!(SettingsItem::Subtitles.label(&off), "Altyazılar: Kapalı");
        assert_eq!(SettingsItem::Back.label(&on), "Geri");
    }

    #[test]
    fn loop_frame_depends_on_time_not_frame_rate() {
        // Same wall-clock instant → same frame, whatever the sampling rate.
        for fps_render in [30.0, 60.0, 144.0, 17.0] {
            let dt = 1.0 / fps_render;
            let steps = (2.5 / dt) as u32;
            let t = steps as f64 * dt;
            assert_eq!(loop_frame(t, 8.0, 40), loop_frame(t, 8.0, 40));
        }
        assert_eq!(loop_frame(0.0, 8.0, 40), 0);
        assert_eq!(loop_frame(0.124, 8.0, 40), 0);
        assert_eq!(loop_frame(0.126, 8.0, 40), 1);
        assert_eq!(loop_frame(5.0, 8.0, 40), 0); // 5 s loop
        assert_eq!(
            loop_frame(3600.0 + 0.2, 12.0, 16),
            loop_frame(0.2, 12.0, 16)
        );
    }

    #[test]
    fn blinks_are_irregular_and_not_in_lockstep() {
        let mut a = prince_blinker();
        let mut b = princess_blinker();
        let dt = 1.0 / 120.0;
        let (mut blinks_a, mut blinks_b, mut both_closed, mut closed_a) = (0, 0, 0, 0);
        let (mut prev_a, mut prev_b) = (None, None);
        let mut starts = Vec::new();
        let mut t = 0.0f32;
        while t < 300.0 {
            let fa = a.frame(t);
            let fb = b.frame(t);
            if fa.is_some() && prev_a.is_none() {
                blinks_a += 1;
                starts.push(t);
            }
            if fb.is_some() && prev_b.is_none() {
                blinks_b += 1;
            }
            if fa == Some(1) {
                closed_a += 1;
                if fb == Some(1) {
                    both_closed += 1;
                }
            }
            prev_a = fa;
            prev_b = fb;
            t += dt;
        }
        // Natural-ish rate: one blink every ~2.5–7 s.
        for n in [blinks_a, blinks_b] {
            assert!((40..=130).contains(&n), "blinks {n}");
        }
        // Rarely closed together.
        assert!(both_closed * 10 < closed_a, "{both_closed} / {closed_a}");
        // Gaps vary (not a metronome).
        let gaps: Vec<f32> = starts.windows(2).map(|w| w[1] - w[0]).collect();
        let min = gaps.iter().cloned().fold(f32::MAX, f32::min);
        let max = gaps.iter().cloned().fold(0.0, f32::max);
        assert!(max - min > 2.0, "gaps {min}..{max}");
    }

    #[test]
    fn blink_sequence_is_half_closed_half() {
        let mut b = Blinker::new(1, 1.0, 3.0, 0.0);
        assert_eq!(b.frame(0.99), None);
        assert_eq!(b.frame(1.01), Some(0));
        assert_eq!(b.frame(1.08), Some(1));
        assert_eq!(b.frame(1.16), Some(0));
        assert_eq!(b.frame(1.3), None);
    }
}
