//! Pure pause-menu rules (unit-tested): opening/closing, navigation, the
//! settings sub-screen, and the time-based slide animation.

use game_core::Phase;

use crate::menu::model::SettingsItem;

/// Slide-in / slide-out durations (seconds) and the dimming of the game.
pub const SLIDE_IN: f32 = 0.22;
pub const SLIDE_OUT: f32 = 0.16;
pub const DIM: f32 = 0.45;

pub const TITLE: &str = "Oyun duraklatıldı";
pub const WARNING: &str = "Kaydedilmemiş ilerleme kaybolur";
pub const HINT: &str = "↑↓  Seç      Enter  Onayla      Esc  Devam";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PauseItem {
    Resume,
    Settings,
    MainMenu,
}

impl PauseItem {
    pub const ALL: [PauseItem; 3] = [PauseItem::Resume, PauseItem::Settings, PauseItem::MainMenu];

    pub fn label(self) -> &'static str {
        match self {
            PauseItem::Resume => "Devam et",
            PauseItem::Settings => "Ayarlar",
            PauseItem::MainMenu => "Ana menüye dön",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PauseScreen {
    #[default]
    Main,
    Settings,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PauseEvent {
    Opened,
    Resumed,
    ToMainMenu,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PauseConfirm {
    Event(PauseEvent),
    ToggleSubtitles,
    ToggleFpsCounter,
}

#[derive(bevy::prelude::Resource, Debug, Clone, Default)]
pub struct PauseModel {
    pub open: bool,
    pub screen: PauseScreen,
    pub selected: usize,
    pub settings_selected: usize,
    /// 0 = hidden, 1 = fully shown.
    pub slide: f32,
    /// "Ana menüye dön" chosen: input is ignored while the screen fades.
    pub leaving: bool,
}

fn ease_out(x: f32) -> f32 {
    1.0 - (1.0 - x.clamp(0.0, 1.0)).powi(3)
}

impl PauseModel {
    pub fn can_open(phase: Phase) -> bool {
        matches!(phase, Phase::Playing | Phase::Completed)
    }

    pub fn open(&mut self) -> Option<PauseEvent> {
        if self.open {
            return None;
        }
        self.open = true;
        self.screen = PauseScreen::Main;
        self.selected = 0;
        self.settings_selected = 0;
        self.leaving = false;
        Some(PauseEvent::Opened)
    }

    fn close(&mut self) -> PauseEvent {
        self.open = false;
        PauseEvent::Resumed
    }

    pub fn press_escape(&mut self, phase: Phase) -> Option<PauseEvent> {
        if self.leaving {
            return None;
        }
        match (self.open, self.screen) {
            (false, _) if Self::can_open(phase) => self.open(),
            (false, _) => None,
            (true, PauseScreen::Settings) => {
                self.screen = PauseScreen::Main;
                None
            }
            (true, PauseScreen::Main) => Some(self.close()),
        }
    }

    pub fn navigate(&mut self, delta: i32) {
        if !self.open || self.leaving {
            return;
        }
        let wrap = |i: usize, n: usize| (i as i32 + delta).rem_euclid(n as i32) as usize;
        match self.screen {
            PauseScreen::Main => self.selected = wrap(self.selected, PauseItem::ALL.len()),
            PauseScreen::Settings => {
                self.settings_selected = wrap(self.settings_selected, SettingsItem::ALL.len())
            }
        }
    }

    pub fn confirm(&mut self) -> Option<PauseConfirm> {
        if !self.open || self.leaving {
            return None;
        }
        match self.screen {
            PauseScreen::Main => match PauseItem::ALL[self.selected] {
                PauseItem::Resume => Some(PauseConfirm::Event(self.close())),
                PauseItem::Settings => {
                    self.screen = PauseScreen::Settings;
                    self.settings_selected = 0;
                    None
                }
                PauseItem::MainMenu => {
                    self.leaving = true;
                    Some(PauseConfirm::Event(PauseEvent::ToMainMenu))
                }
            },
            PauseScreen::Settings => match SettingsItem::ALL[self.settings_selected] {
                SettingsItem::Subtitles => Some(PauseConfirm::ToggleSubtitles),
                SettingsItem::FpsCounter => Some(PauseConfirm::ToggleFpsCounter),
                SettingsItem::Back => {
                    self.screen = PauseScreen::Main;
                    None
                }
            },
        }
    }

    pub fn tick(&mut self, dt: f32) {
        self.slide = if self.open {
            (self.slide + dt / SLIDE_IN).min(1.0)
        } else {
            (self.slide - dt / SLIDE_OUT).max(0.0)
        };
    }

    pub fn panel_offset(&self, width: f32) -> f32 {
        -(1.0 - ease_out(self.slide)) * width
    }

    pub fn dim_alpha(&self) -> f32 {
        DIM * ease_out(self.slide)
    }

    pub fn shows_progress_warning(&self) -> bool {
        self.open
            && self.screen == PauseScreen::Main
            && PauseItem::ALL[self.selected] == PauseItem::MainMenu
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn escape_opens_only_in_play_or_completed() {
        let mut m = PauseModel::default();
        assert_eq!(m.press_escape(Phase::Dying { remaining: 0.3 }), None);
        assert!(!m.open);
        assert_eq!(m.press_escape(Phase::Completed), Some(PauseEvent::Opened));
        assert!(m.open);
        assert_eq!(m.press_escape(Phase::Completed), Some(PauseEvent::Resumed));
        assert!(!m.open);
        assert_eq!(m.press_escape(Phase::Playing), Some(PauseEvent::Opened));
        assert_eq!(m.open(), None, "already open");
    }

    #[test]
    fn opening_resets_selection() {
        let mut m = PauseModel::default();
        m.open();
        m.navigate(2);
        m.press_escape(Phase::Playing);
        m.open();
        assert_eq!((m.selected, m.screen), (0, PauseScreen::Main));
    }

    #[test]
    fn settings_sub_screen_escape_goes_back() {
        let mut m = PauseModel::default();
        m.open();
        m.navigate(1);
        assert_eq!(m.confirm(), None);
        assert_eq!(m.screen, PauseScreen::Settings);
        assert_eq!(m.press_escape(Phase::Playing), None);
        assert_eq!(m.screen, PauseScreen::Main);
        assert!(m.open);
    }

    #[test]
    fn confirm_items() {
        let mut m = PauseModel::default();
        m.open();
        assert_eq!(m.confirm(), Some(PauseConfirm::Event(PauseEvent::Resumed)));
        assert!(!m.open);
        m.open();
        m.navigate(1);
        m.confirm();
        assert_eq!(m.confirm(), Some(PauseConfirm::ToggleSubtitles));
        m.navigate(1);
        assert_eq!(m.confirm(), Some(PauseConfirm::ToggleFpsCounter));
        m.navigate(1);
        assert_eq!(m.confirm(), None);
        assert_eq!(m.screen, PauseScreen::Main);
        m.navigate(-1);
        m.navigate(-1);
        assert_eq!(m.selected, 2, "wraps");
        assert_eq!(
            m.confirm(),
            Some(PauseConfirm::Event(PauseEvent::ToMainMenu))
        );
        assert!(m.leaving);
        m.navigate(-1);
        assert_eq!(m.confirm(), None, "input ignored while leaving");
        assert_eq!(m.press_escape(Phase::Playing), None);
    }

    #[test]
    fn slide_is_time_based() {
        for fps in [30.0, 60.0, 144.0] {
            let mut m = PauseModel::default();
            m.open();
            let mut t = 0.0;
            while t < SLIDE_IN / 2.0 - 1e-6 {
                m.tick(1.0 / fps);
                t += 1.0 / fps;
            }
            // Depends only on elapsed time, whatever the frame rate.
            assert!(
                (m.slide - t / SLIDE_IN).abs() < 1e-4,
                "fps {fps}: {}",
                m.slide
            );
            for _ in 0..200 {
                m.tick(1.0 / fps);
            }
            assert_eq!(m.slide, 1.0);
        }
        let mut m = PauseModel::default();
        assert_eq!(m.panel_offset(200.0), -200.0);
        assert_eq!(m.dim_alpha(), 0.0);
        m.open();
        m.tick(1.0);
        assert_eq!(m.panel_offset(200.0), 0.0);
        assert!((m.dim_alpha() - DIM).abs() < 1e-6);
        m.press_escape(Phase::Playing);
        m.tick(SLIDE_OUT);
        assert!(m.slide < 1e-4);
    }

    #[test]
    fn warning_only_on_main_menu_item() {
        let mut m = PauseModel::default();
        m.open();
        assert!(!m.shows_progress_warning());
        m.navigate(2);
        assert!(m.shows_progress_warning());
        m.navigate(-1);
        m.confirm();
        assert!(!m.shows_progress_warning());
    }

    #[test]
    fn labels_have_glyphs() {
        use crate::menu::font_data::{SANS_SMALL, SERIF};
        let labels: Vec<&str> = PauseItem::ALL.iter().map(|i| i.label()).collect();
        assert_eq!(labels, ["Devam et", "Ayarlar", "Ana menüye dön"]);
        for t in labels.iter().chain([&TITLE]) {
            for ch in t.chars().filter(|c| *c != ' ') {
                assert!(SERIF.glyph(ch).is_some(), "{ch:?}");
            }
        }
        for t in [WARNING, HINT] {
            for ch in t.chars().filter(|c| *c != ' ') {
                assert!(SANS_SMALL.glyph(ch).is_some(), "{ch:?}");
            }
        }
    }
}
