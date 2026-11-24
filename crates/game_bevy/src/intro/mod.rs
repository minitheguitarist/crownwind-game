//! Chapter I intro: story cinematic (first time only), title card, then play.
//!
//! Flow: `MainMenu` → (fade) → [`AppState::Intro`] → `InGame`. Inside Intro a
//! pure [`model::IntroModel`] runs `Story` (if not seen yet) → `TitleCard`.
//! The story is drawn at full window resolution with linear filtering (Ken
//! Burns pans/zooms on high-resolution art would shimmer on the 640×360
//! nearest-neighbour grid); the UI uses the menu's integer UI scale.
//!
//! Developer switches (environment variables):
//! - `CROWNWIND_FORCE_STORY=1`: play the story even if it was seen.
//! - `CROWNWIND_SKIP_STORY=1`: never play the story (title card only).
//! - `CROWNWIND_INTRO_FRAMES=<dir>`: save a screenshot every
//!   `CROWNWIND_INTRO_FRAMES_STEP` s (default 0.5) of intro time, exit when
//!   the game would start. Combine with `CROWNWIND_MENU_AUTOSTART`.
//! - `CROWNWIND_INTRO_SPACE_AT=<secs>[,<secs>…]`: act as if Space was
//!   pressed at these intro times (previews of the skip hint and skip).

pub mod model;
pub mod placeholder;
pub mod script;
pub mod ui;

use bevy::asset::LoadState;
use bevy::camera::ScalingMode;
use bevy::image::{ImageLoaderSettings, ImageSampler};
use bevy::prelude::*;
use bevy::render::view::screenshot::{Screenshot, save_to_disk};
use bevy::window::PrimaryWindow;

use crate::AppState;
use crate::settings::{Settings, SettingsStore};
use crate::view::ui_scale_for;
use model::{IntroEvent, IntroModel, Phase, StoryFrame, Timeline, place_layer};
use script::CHAPTER1;

/// Longest wait for the first story image before starting anyway.
pub const GATE_TIMEOUT: f32 = 3.0;

pub struct IntroPlugin;

impl Plugin for IntroPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<IntroArt>()
            .add_systems(
                OnEnter(AppState::Intro),
                (setup_intro, ui::spawn_intro_ui).chain(),
            )
            .add_systems(
                Update,
                (
                    fit_intro_ui,
                    open_gate,
                    scripted_space,
                    intro_input,
                    intro_tick,
                    apply_layers,
                    ui::update_overlay,
                    ui::update_subtitle,
                    ui::apply_fades,
                    intro_frames,
                    warn_slow_frames,
                )
                    .chain()
                    .run_if(in_state(AppState::Intro)),
            )
            .add_systems(OnExit(AppState::Intro), release_intro)
            .add_systems(OnEnter(AppState::InGame), swallow_pressed_keys);
    }
}

fn env_on(key: &str) -> bool {
    std::env::var(key).is_ok_and(|v| v == "1")
}

/// Whether the story plays this time (settings + developer switches).
pub fn story_requested(seen: bool) -> bool {
    model::story_should_play(
        seen,
        env_on("CROWNWIND_FORCE_STORY"),
        env_on("CROWNWIND_SKIP_STORY"),
    )
}

/// Start loading the story images with linear filtering (they are
/// high-resolution illustrations, scaled smoothly by the Ken Burns moves).
pub fn load_story_art(assets: &AssetServer) -> Vec<Handle<Image>> {
    CHAPTER1
        .iter()
        .map(|shot| {
            assets
                .load_builder()
                .with_settings(|s: &mut ImageLoaderSettings| s.sampler = ImageSampler::linear())
                .load(shot.image)
        })
        .collect()
}

#[derive(Component)]
pub struct IntroCamera;

/// Story image sprite; slot 0 is the bottom layer.
#[derive(Component)]
struct StoryLayer(usize);

/// Story artwork: real images (may be missing) and code-drawn placeholders.
#[derive(Resource, Default)]
pub struct IntroArt {
    pub shots: Vec<Handle<Image>>,
    pub placeholders: Vec<Handle<Image>>,
}

#[derive(Resource)]
pub struct IntroTimeline(pub Timeline);

/// Story time does not start until the first image is ready (or 3 s pass).
#[derive(Resource, Default)]
pub struct IntroGate {
    pub open: bool,
    pub waited: f32,
}

/// The story frame computed this update (black before the gate opens).
#[derive(Resource)]
pub struct IntroFrame(pub StoryFrame);

impl Default for IntroFrame {
    fn default() -> Self {
        Self(StoryFrame {
            layers: Vec::new(),
            black: 1.0,
            subtitle: None,
            shake: (0.0, 0.0),
        })
    }
}

impl IntroArt {
    /// Image to draw for `shot`: the artwork once loaded, the placeholder if
    /// it is missing or failed, the (still empty) artwork while loading.
    fn image_for(&self, shot: usize, assets: &AssetServer) -> Option<Handle<Image>> {
        let real = self.shots.get(shot);
        match pick_image(real.and_then(|h| assets.get_load_state(h.id()))) {
            ImageChoice::Real | ImageChoice::Wait => real.cloned(),
            ImageChoice::Placeholder => self.placeholders.get(shot).cloned(),
        }
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ImageChoice {
    Real,
    Placeholder,
    Wait,
}

/// Which image to show for a shot, from its load state.
pub fn pick_image(state: Option<LoadState>) -> ImageChoice {
    match state {
        Some(LoadState::Loaded) => ImageChoice::Real,
        Some(LoadState::Failed(_)) | None => ImageChoice::Placeholder,
        Some(LoadState::Loading | LoadState::NotLoaded) => ImageChoice::Wait,
    }
}

/// Forget key presses made during the intro so they never reach gameplay
/// (e.g. the Space that skipped the title card becoming a jump).
pub fn swallow_pressed_keys(mut keys: ResMut<ButtonInput<KeyCode>>) {
    keys.clear();
}

/// Space/Enter (new presses only) drive the model.
pub fn intro_input(
    keys: Res<ButtonInput<KeyCode>>,
    gate: Res<IntroGate>,
    mut model: ResMut<IntroModel>,
) {
    // Before the story is on screen a press could arm an invisible hint and
    // a second one would skip (and mark seen) a story nobody saw.
    if !gate.open {
        return;
    }
    if keys.just_pressed(KeyCode::Space) {
        model.press_space();
    }
    if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
        model.press_enter();
    }
}

/// Developer: Space presses at fixed intro times (`CROWNWIND_INTRO_SPACE_AT`).
fn scripted_space(
    time: Res<Time<Real>>,
    gate: Res<IntroGate>,
    mut model: ResMut<IntroModel>,
    mut state: Local<(f32, usize)>,
) {
    let Ok(list) = std::env::var("CROWNWIND_INTRO_SPACE_AT") else {
        return;
    };
    if !gate.open {
        return;
    }
    state.0 += time.delta_secs();
    let times: Vec<f32> = list
        .split(',')
        .filter_map(|v| v.trim().parse().ok())
        .collect();
    if times.get(state.1).is_some_and(|&at| state.0 >= at) {
        state.1 += 1;
        model.press_space();
    }
}

/// Longest step the intro advances in one update (a hitch must not skip
/// through a shot).
pub const MAX_STEP: f32 = 0.1;

/// Advance the model with real time and react to its events.
#[allow(clippy::too_many_arguments)]
pub fn intro_tick(
    time: Res<Time<Real>>,
    timeline: Res<IntroTimeline>,
    gate: Res<IntroGate>,
    mut model: ResMut<IntroModel>,
    mut frame: ResMut<IntroFrame>,
    mut settings: ResMut<Settings>,
    store: Res<SettingsStore>,
    mut next: ResMut<NextState<AppState>>,
) {
    if !gate.open {
        return;
    }
    let shots = script::CHAPTER1;
    let dt = time.delta_secs().min(MAX_STEP);
    for event in model.tick(dt, timeline.0.total) {
        match event {
            IntroEvent::StoryEnded => {
                settings.chapter1_seen = true;
                store.save(&settings);
            }
            IntroEvent::EnterGame => next.set(AppState::InGame),
        }
    }
    frame.0 = timeline.0.sample(shots, model.story_t);
    if model.phase == Phase::Story {
        model.skip_from_black = frame.0.black;
    }
}

fn setup_intro(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut art: ResMut<IntroArt>,
    settings: Res<Settings>,
) {
    let play = story_requested(settings.chapter1_seen);
    info!(
        "intro: story {}",
        if play { "plays" } else { "skipped (seen)" }
    );
    if play {
        if art.shots.is_empty() {
            art.shots = load_story_art(&assets);
        }
        art.placeholders = CHAPTER1
            .iter()
            .enumerate()
            .map(|(i, shot)| {
                let mut image =
                    crate::menu::ui::bitmap_image(&placeholder::placeholder_bitmap(i, shot.title));
                image.sampler = ImageSampler::linear();
                images.add(image)
            })
            .collect();
    }
    commands.insert_resource(IntroModel::new(play));
    commands.insert_resource(IntroTimeline(Timeline::build(CHAPTER1)));
    commands.insert_resource(IntroGate::default());
    commands.insert_resource(IntroFrame::default());
    commands.spawn((
        DespawnOnExit(AppState::Intro),
        IntroCamera,
        Camera2d,
        Camera {
            clear_color: ClearColorConfig::Custom(Color::BLACK),
            ..default()
        },
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::WindowSize,
            ..OrthographicProjection::default_2d()
        }),
    ));
    for slot in 0..2 {
        commands.spawn((
            DespawnOnExit(AppState::Intro),
            StoryLayer(slot),
            Sprite::default(),
            Transform::from_xyz(0.0, 0.0, slot as f32),
            Visibility::Hidden,
        ));
    }
}

fn fit_intro_ui(windows: Query<&Window, With<PrimaryWindow>>, mut ui_scale: ResMut<UiScale>) {
    let Ok(window) = windows.single() else {
        return;
    };
    let physical = window.physical_size();
    if physical.x == 0 || physical.y == 0 {
        return;
    }
    let scale = ui_scale_for(physical, window.scale_factor());
    if ui_scale.0 != scale {
        ui_scale.0 = scale;
    }
}

fn open_gate(
    time: Res<Time<Real>>,
    assets: Res<AssetServer>,
    art: Res<IntroArt>,
    model: Res<IntroModel>,
    mut gate: ResMut<IntroGate>,
) {
    if gate.open {
        return;
    }
    gate.waited += time.delta_secs();
    let first_ready = art
        .shots
        .first()
        .is_none_or(|h| pick_image(assets.get_load_state(h.id())) != ImageChoice::Wait);
    if model.phase != Phase::Story || first_ready || gate.waited >= GATE_TIMEOUT {
        gate.open = true;
    }
}

#[allow(clippy::too_many_arguments)]
fn apply_layers(
    frame: Res<IntroFrame>,
    model: Res<IntroModel>,
    art: Res<IntroArt>,
    assets: Res<AssetServer>,
    images: Res<Assets<Image>>,
    windows: Query<&Window, With<PrimaryWindow>>,
    mut layers: Query<(&StoryLayer, &mut Sprite, &mut Transform, &mut Visibility)>,
) {
    let Ok(window) = windows.single() else {
        return;
    };
    let view = (window.width(), window.height());
    let story_on = matches!(model.phase, Phase::Story | Phase::SkipFade);
    for (slot, mut sprite, mut transform, mut visibility) in &mut layers {
        let shown = frame
            .0
            .layers
            .get(slot.0)
            .filter(|_| story_on)
            .and_then(|layer| {
                let handle = art.image_for(layer.shot, &assets)?;
                let size = images.get(&handle)?.size_f32();
                Some((layer, handle, size))
            });
        let Some((layer, handle, size)) = shown else {
            visibility.set_if_neq(Visibility::Hidden);
            continue;
        };
        let ((w, h), (ox, oy)) = place_layer(view, (size.x, size.y), layer.framing, frame.0.shake);
        sprite.image = handle;
        sprite.custom_size = Some(Vec2::new(w, h));
        sprite.color = Color::WHITE.with_alpha(layer.alpha);
        transform.translation.x = ox;
        transform.translation.y = oy;
        visibility.set_if_neq(Visibility::Visible);
    }
}

/// A story frame slower than this is logged (stutter reports need data).
pub const SLOW_FRAME: f32 = 0.050;

fn warn_slow_frames(time: Res<Time<Real>>, model: Res<IntroModel>, frame: Res<IntroFrame>) {
    let dt = time.delta_secs();
    if dt > SLOW_FRAME && model.phase == Phase::Story && model.story_t > 0.5 {
        let shots: Vec<usize> = frame.0.layers.iter().map(|l| l.shot + 1).collect();
        warn!(
            "intro: slow frame {:.0} ms at story {:.1} s, shots {shots:?}",
            dt * 1000.0,
            model.story_t
        );
    }
}

fn release_intro(mut commands: Commands) {
    // Dropping the handles frees the story images.
    commands.insert_resource(IntroArt::default());
    commands.remove_resource::<IntroModel>();
    commands.remove_resource::<IntroTimeline>();
    commands.remove_resource::<IntroGate>();
    commands.remove_resource::<IntroFrame>();
}

fn intro_frames(
    mut commands: Commands,
    time: Res<Time<Real>>,
    gate: Res<IntroGate>,
    model: Res<IntroModel>,
    mut state: Local<(f32, u32)>,
    mut exit: MessageWriter<AppExit>,
) {
    let Ok(dir) = std::env::var("CROWNWIND_INTRO_FRAMES") else {
        return;
    };
    if !gate.open {
        return;
    }
    if model.phase == Phase::Done {
        exit.write(AppExit::Success);
        return;
    }
    let step = std::env::var("CROWNWIND_INTRO_FRAMES_STEP")
        .ok()
        .and_then(|v| v.parse::<f32>().ok())
        .unwrap_or(0.5);
    if state.0 >= state.1 as f32 * step {
        let path = format!("{dir}/intro_{:04}.png", state.1);
        commands
            .spawn(Screenshot::primary_window())
            .observe(save_to_disk(path));
        state.1 += 1;
    }
    state.0 += time.delta_secs();
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;
    use bevy::time::TimeUpdateStrategy;
    use std::time::Duration;

    #[test]
    fn pick_image_falls_back_on_failure() {
        let failed = LoadState::Failed(std::sync::Arc::new(
            bevy::asset::AssetLoadError::AssetMetaReadError,
        ));
        assert_eq!(pick_image(Some(LoadState::Loaded)), ImageChoice::Real);
        assert_eq!(pick_image(Some(failed)), ImageChoice::Placeholder);
        assert_eq!(pick_image(None), ImageChoice::Placeholder);
        assert_eq!(pick_image(Some(LoadState::Loading)), ImageChoice::Wait);
        assert_eq!(pick_image(Some(LoadState::NotLoaded)), ImageChoice::Wait);
    }

    fn intro_app(play_story: bool) -> App {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_millis(
                16,
            )))
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(Settings::default())
            .insert_resource(SettingsStore {
                path: None,
                persist: false,
            })
            .insert_resource(IntroModel::new(play_story))
            .insert_resource(IntroTimeline(Timeline::build(script::CHAPTER1)))
            .insert_resource(IntroGate {
                open: true,
                waited: 0.0,
            })
            .init_resource::<IntroFrame>()
            .init_state::<AppState>()
            .add_systems(Update, (intro_input, intro_tick).chain());
        app
    }

    fn press(app: &mut App, key: KeyCode) {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.press(key);
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(key);
        keys.clear();
    }

    fn updates(app: &mut App, n: usize) {
        for _ in 0..n {
            app.update();
        }
    }

    #[test]
    fn held_space_does_not_count() {
        let mut app = intro_app(true);
        updates(&mut app, 3);
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.press(KeyCode::Space);
        keys.clear(); // held from before: no new press
        updates(&mut app, 5);
        assert_eq!(app.world().resource::<IntroModel>().hint_shown_at, None);
    }

    #[test]
    fn space_before_gate_opens_is_ignored() {
        let mut app = intro_app(true);
        app.world_mut().resource_mut::<IntroGate>().open = false;
        press(&mut app, KeyCode::Space);
        press(&mut app, KeyCode::Space);
        let m = app.world().resource::<IntroModel>();
        assert_eq!(m.phase, Phase::Story);
        assert_eq!(m.hint_shown_at, None);
    }

    #[test]
    fn space_twice_reaches_title_and_marks_seen() {
        let mut app = intro_app(true);
        updates(&mut app, 5);
        press(&mut app, KeyCode::Space);
        assert!(app.world().resource::<IntroModel>().hint_shown_at.is_some());
        press(&mut app, KeyCode::Space);
        assert_eq!(app.world().resource::<IntroModel>().phase, Phase::SkipFade);
        updates(&mut app, 45);
        assert_eq!(app.world().resource::<IntroModel>().phase, Phase::TitleCard);
        assert!(app.world().resource::<Settings>().chapter1_seen);
    }

    #[test]
    fn title_card_leads_into_game() {
        let mut app = intro_app(false);
        updates(&mut app, 300);
        assert_eq!(
            *app.world().resource::<State<AppState>>().get(),
            AppState::InGame
        );
        assert!(!app.world().resource::<Settings>().chapter1_seen);
    }

    #[derive(Resource, Default)]
    struct SawJump(Option<bool>);

    #[test]
    fn entering_game_swallows_pressed_keys() {
        let mut app = App::new();
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<SawJump>()
            .init_state::<AppState>()
            .add_systems(OnEnter(AppState::InGame), swallow_pressed_keys)
            .add_systems(
                Update,
                (|keys: Res<ButtonInput<KeyCode>>, mut saw: ResMut<SawJump>| {
                    saw.0 = Some(keys.just_pressed(KeyCode::Space));
                })
                .run_if(in_state(AppState::InGame)),
            );
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Space);
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(AppState::InGame);
        app.update();
        assert_eq!(app.world().resource::<SawJump>().0, Some(false));
    }
}
