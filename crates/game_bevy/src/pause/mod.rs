//! In-game pause menu (Esc): slides in from the left over the dimmed game.
//!
//! The simulation's `paused` flag is the source of truth for "the game is
//! stopped"; whenever it is set (Esc, window focus loss, `CROWNWIND_PAUSED`)
//! the menu opens. Leaving through "Ana menüye dön" fades to black and goes
//! to `AppState::MainMenu`, where the game world is torn down.

pub mod model;
pub mod ui;

use bevy::prelude::*;

use crate::settings::{Settings, SettingsStore};
use crate::{AppState, GameSim};
use model::{PauseConfirm, PauseEvent, PauseModel, PauseScreen};

pub struct PausePlugin;

impl Plugin for PausePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PauseModel>()
            .init_resource::<PauseClick>()
            .init_resource::<LeaveFade>()
            .add_systems(
                OnEnter(AppState::InGame),
                (reset_pause, ui::spawn_pause_ui).chain(),
            )
            .add_systems(
                Update,
                (pause_tick, ui::pause_ui_refresh)
                    .chain()
                    .run_if(in_state(AppState::InGame)),
            )
            .add_systems(OnExit(AppState::InGame), reset_pause);
    }
}

fn reset_pause(
    mut model: ResMut<PauseModel>,
    mut click: ResMut<PauseClick>,
    mut leave: ResMut<LeaveFade>,
) {
    *model = PauseModel::default();
    click.0 = None;
    leave.0 = None;
}

/// A pause button clicked with the mouse this frame (index on its screen).
#[derive(Resource, Default)]
pub struct PauseClick(pub Option<usize>);

/// Seconds into the fade to black after "Ana menüye dön".
#[derive(Resource, Default)]
pub struct LeaveFade(pub Option<f32>);

/// Open the menu whenever the game got paused some other way.
pub fn sync_open_with_sim(sim: Res<GameSim>, mut model: ResMut<PauseModel>) {
    if sim.0.is_paused() && !model.open && !model.leaving {
        model.open();
    }
}

/// Keyboard and mouse for the pause menu; applies its events.
#[allow(clippy::too_many_arguments)]
pub fn pause_input(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut model: ResMut<PauseModel>,
    mut sim: ResMut<GameSim>,
    mut settings: ResMut<Settings>,
    store: Res<SettingsStore>,
    mut click: ResMut<PauseClick>,
    mut leave: ResMut<LeaveFade>,
    exit: Option<Res<crate::world::ExitWalk>>,
) {
    if exit.is_some_and(|e| e.finished) && !sim.0.is_paused() {
        return;
    }
    let mut events = Vec::new();
    if keys.just_pressed(KeyCode::Escape) {
        events.extend(model.press_escape(sim.0.phase).map(PauseConfirm::Event));
    } else if model.open {
        if keys.any_just_pressed([KeyCode::ArrowUp, KeyCode::KeyW]) {
            model.navigate(-1);
        }
        if keys.any_just_pressed([KeyCode::ArrowDown, KeyCode::KeyS]) {
            model.navigate(1);
        }
        let side_toggle = model.screen == PauseScreen::Settings
            && crate::menu::model::SettingsItem::ALL[model.settings_selected]
                != crate::menu::model::SettingsItem::Back
            && keys.any_just_pressed([
                KeyCode::ArrowLeft,
                KeyCode::ArrowRight,
                KeyCode::KeyA,
                KeyCode::KeyD,
            ]);
        if let Some(index) = click.0.take() {
            match model.screen {
                PauseScreen::Main => model.selected = index,
                PauseScreen::Settings => model.settings_selected = index,
            }
            events.extend(model.confirm());
        } else if side_toggle
            || keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space])
        {
            events.extend(model.confirm());
        }
    }
    click.0 = None;
    for event in events {
        match event {
            PauseConfirm::Event(PauseEvent::Opened) => sim.0.set_paused(true),
            PauseConfirm::Event(PauseEvent::Resumed) => {
                sim.0.set_paused(false);
                // The key that resumed must not also act in the game.
                keys.clear();
            }
            PauseConfirm::Event(PauseEvent::ToMainMenu) => leave.0 = Some(0.0),
            PauseConfirm::ToggleFpsCounter => {
                settings.fps_counter = !settings.fps_counter;
                store.save(&settings);
            }
            PauseConfirm::ToggleSubtitles => {
                settings.subtitles = !settings.subtitles;
                store.save(&settings);
            }
        }
    }
}

/// Slide animation and the fade out to the main menu (real time).
pub fn pause_tick(
    time: Res<Time<Real>>,
    mut model: ResMut<PauseModel>,
    mut leave: ResMut<LeaveFade>,
    mut next: ResMut<NextState<AppState>>,
) {
    let dt = time.delta_secs();
    model.tick(dt);
    if let Some(t) = leave.0.as_mut() {
        *t += dt;
        if *t >= crate::menu::FADE_OUT {
            leave.0 = None;
            next.set(AppState::MainMenu);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use game_core as gc;
    use std::time::Duration;

    #[derive(Resource, Default)]
    struct SawSpace(Option<bool>);

    fn pause_app() -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                16,
            )))
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(GameSim(gc::Simulation::new(
                gc::tutorial_level(),
                gc::MovementConfig::default(),
            )))
            .insert_resource(Settings::default())
            .insert_resource(SettingsStore {
                path: None,
                persist: false,
            })
            .init_resource::<PauseModel>()
            .init_resource::<PauseClick>()
            .init_resource::<LeaveFade>()
            .init_resource::<SawSpace>()
            .insert_state(AppState::InGame)
            .add_systems(
                Update,
                (
                    sync_open_with_sim,
                    pause_input,
                    |keys: Res<ButtonInput<KeyCode>>, mut saw: ResMut<SawSpace>| {
                        saw.0 = Some(keys.just_pressed(KeyCode::Space));
                    },
                    pause_tick,
                )
                    .chain(),
            );
        app
    }

    fn press(app: &mut App, keys: &[KeyCode]) {
        let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        for k in keys {
            input.press(*k);
        }
        app.update();
        let mut input = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        input.release_all();
        input.clear();
    }

    fn paused(app: &App) -> bool {
        app.world().resource::<GameSim>().0.is_paused()
    }

    #[test]
    fn esc_pauses_and_resumes_sim() {
        let mut app = pause_app();
        app.update();
        press(&mut app, &[KeyCode::Escape]);
        assert!(app.world().resource::<PauseModel>().open);
        assert!(paused(&app));
        press(&mut app, &[KeyCode::Escape]);
        assert!(!app.world().resource::<PauseModel>().open);
        assert!(!paused(&app));
    }

    #[test]
    fn paused_sim_opens_menu() {
        let mut app = pause_app();
        app.world_mut().resource_mut::<GameSim>().0.set_paused(true);
        app.update();
        assert!(app.world().resource::<PauseModel>().open);
    }

    #[test]
    fn resume_swallows_keys() {
        let mut app = pause_app();
        press(&mut app, &[KeyCode::Escape]);
        press(&mut app, &[KeyCode::Enter, KeyCode::Space]);
        assert!(!paused(&app));
        assert_eq!(app.world().resource::<SawSpace>().0, Some(false));
    }

    #[test]
    fn subtitles_toggle_in_pause_settings() {
        let mut app = pause_app();
        press(&mut app, &[KeyCode::Escape]);
        press(&mut app, &[KeyCode::ArrowDown]);
        press(&mut app, &[KeyCode::Enter]);
        assert_eq!(
            app.world().resource::<PauseModel>().screen,
            PauseScreen::Settings
        );
        press(&mut app, &[KeyCode::Enter]);
        assert!(!app.world().resource::<Settings>().subtitles);
        press(&mut app, &[KeyCode::ArrowRight]);
        assert!(app.world().resource::<Settings>().subtitles);
        press(&mut app, &[KeyCode::Escape]);
        assert_eq!(
            app.world().resource::<PauseModel>().screen,
            PauseScreen::Main
        );
        assert!(paused(&app));
    }

    #[test]
    fn mouse_click_confirms() {
        let mut app = pause_app();
        press(&mut app, &[KeyCode::Escape]);
        app.world_mut().resource_mut::<PauseClick>().0 = Some(0);
        app.update();
        assert!(!paused(&app));
    }

    #[test]
    fn main_menu_item_leaves_to_menu() {
        let mut app = pause_app();
        press(&mut app, &[KeyCode::Escape]);
        press(&mut app, &[KeyCode::ArrowUp]);
        press(&mut app, &[KeyCode::Enter]);
        assert!(app.world().resource::<LeaveFade>().0.is_some());
        for _ in 0..40 {
            app.update();
        }
        assert_eq!(
            *app.world().resource::<State<AppState>>().get(),
            AppState::MainMenu
        );
    }

    #[test]
    fn r_does_nothing_while_paused() {
        let mut app = pause_app();
        press(&mut app, &[KeyCode::Escape]);
        let before = app.world().resource::<GameSim>().0.restarts;
        press(&mut app, &[KeyCode::KeyR]);
        assert_eq!(app.world().resource::<GameSim>().0.restarts, before);
        assert!(paused(&app));
    }
}
