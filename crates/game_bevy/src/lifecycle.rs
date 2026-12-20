//! Game world lifecycle: built on every `OnEnter(InGame)` from the active
//! save slot, removed on `OnExit(InGame)` (every world entity carries
//! `DespawnOnExit(AppState::InGame)`), so the main menu can be re-entered and
//! the next game starts clean.

use bevy::prelude::*;
use game_core as gc;

use crate::readiness::SceneReady;
use crate::saves::ActiveSlot;
use crate::{AppState, ArtHandles, ArtReady, GameSim};

/// Chapter II opens on a walkable Ashbrook valley.
pub fn level_for_chapter(chapter: u32) -> gc::Level {
    if chapter != 2 {
        return gc::tutorial_level();
    }
    gc::Level {
        name: "chapter_ii",
        solids: vec![
            gc::Rect::new(0., -128., 2240., 160.),
            gc::Rect::new(-16., -128., 16., 400.),
            gc::Rect::new(2240., -128., 16., 400.),
        ],
        hazards: vec![],
        checkpoints: vec![],
        spawn: gc::Vec2::new(64., 32.),
        kill_y: -160.,
        // No exit until the chapter's route is designed.
        goal: gc::Rect::new(2300., 32., 16., 32.),
    }
}

/// Fresh simulation for this entry (review mode keeps its review level).
pub fn build_sim(mut commands: Commands, active: Res<ActiveSlot>) {
    let level = if crate::review::enabled() {
        crate::review::review_level()
    } else {
        level_for_chapter(active.chapter)
    };
    commands.insert_resource(GameSim(gc::Simulation::new(
        level,
        gc::MovementConfig::default(),
    )));
}

/// Back to a clean slate when leaving the game.
pub fn reset_game_resources(mut commands: Commands) {
    commands.insert_resource(ArtHandles::default());
    commands.insert_resource(ArtReady::default());
    commands.insert_resource(SceneReady::default());
    commands.remove_resource::<crate::view::FollowCam>();
    commands.remove_resource::<crate::background::ForestOrigin>();
    commands.remove_resource::<crate::effects::Toast>();
    commands.remove_resource::<crate::effects::ScreenFlash>();
    commands.remove_resource::<crate::effects::BestTime>();
    commands.remove_resource::<crate::tutorial::Guide>();
}

/// Registers world build/teardown (shared by `GamePlugin` and tests).
pub fn register(app: &mut App) {
    app.add_systems(
        OnEnter(AppState::InGame),
        (
            build_sim,
            (
                crate::world::spawn_level,
                crate::ashbrook::spawn_exterior,
                crate::background::spawn_backdrop,
                crate::view::spawn_camera,
                crate::hud::spawn_hud,
                crate::tutorial::spawn,
                crate::progress::spawn_save_notice,
            ),
        )
            .chain(),
    )
    .add_systems(OnExit(AppState::InGame), reset_game_resources);
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;

    fn world_app() -> App {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            StatesPlugin,
            AssetPlugin::default(),
            bevy::image::ImagePlugin::default(),
        ))
        .init_asset::<TextureAtlasLayout>()
        .insert_resource(crate::animation::PrinceManifest(
            crate::manifest::AnimationManifest::hero(),
        ))
        .insert_resource(crate::animation::PrincessManifest(
            crate::manifest::AnimationManifest::princess(),
        ))
        .init_resource::<ArtHandles>()
        .init_resource::<ArtReady>()
        .init_resource::<SceneReady>()
        .init_resource::<crate::progress::SaveNotice>()
        .init_resource::<ActiveSlot>()
        .insert_resource(GameSim(gc::Simulation::new(
            gc::tutorial_level(),
            gc::MovementConfig::default(),
        )))
        .insert_state(AppState::MainMenu);
        register(&mut app);
        app
    }

    fn go(app: &mut App, state: AppState) {
        app.world_mut()
            .resource_mut::<NextState<AppState>>()
            .set(state);
        app.update();
        app.update();
    }

    fn count(app: &mut App) -> usize {
        app.world_mut().query::<()>().iter(app.world()).count()
    }

    fn scoped(app: &mut App) -> usize {
        app.world_mut()
            .query::<&DespawnOnExit<AppState>>()
            .iter(app.world())
            .count()
    }

    #[test]
    fn reentry_rebuilds_world_once() {
        let mut app = world_app();
        app.update();
        let baseline = count(&mut app);
        let mut first = None;
        // Bevy creates a few internal entities the first time the world is
        // built; after that, leaving must return to the same count.
        let mut after_exit = None;
        for _ in 0..3 {
            // Pretend the last session ran a while.
            app.world_mut().resource_mut::<GameSim>().0.elapsed = 99.0;
            go(&mut app, AppState::InGame);
            let n = count(&mut app);
            assert!(n > baseline, "world spawned");
            assert!(scoped(&mut app) > 0);
            assert_eq!(*first.get_or_insert(n), n, "same world every entry");
            assert_eq!(app.world().resource::<GameSim>().0.elapsed, 0.0);
            assert!(app.world().contains_resource::<crate::view::FollowCam>());
            go(&mut app, AppState::MainMenu);
            let left = count(&mut app);
            assert_eq!(*after_exit.get_or_insert(left), left, "no growth per visit");
            assert!(left < n);
            assert_eq!(scoped(&mut app), 0, "no game entities left");
            let mut cams = app.world_mut().query::<&crate::view::MainCamera>();
            assert_eq!(cams.iter(app.world()).count(), 0);
            let mut players = app.world_mut().query::<&crate::world::PlayerRoot>();
            assert_eq!(players.iter(app.world()).count(), 0);
            assert!(!app.world().contains_resource::<crate::view::FollowCam>());
            assert!(!app.world().resource::<ArtReady>().0);
            assert!(app.world().resource::<ArtHandles>().0.is_empty());
        }
    }

    #[test]
    fn level_for_chapter_is_tutorial() {
        assert_eq!(level_for_chapter(1).bounds(), gc::tutorial_level().bounds());
    }
}
