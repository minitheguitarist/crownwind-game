//! Village scenery shares the same world scale and lifecycle as Windwood.
use bevy::prelude::*;
pub(crate) mod dialogue;

use crate::{AppState, ArtHandles, GameSim};

pub fn spawn_exterior(
    mut commands: Commands,
    sim: Res<GameSim>,
    assets: Res<AssetServer>,
    mut art: ResMut<ArtHandles>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
    mut images: ResMut<Assets<Image>>,
) {
    if sim.0.level.name != "chapter_ii" {
        return;
    }
    for (path, size, foundation, placements) in [
        (
            "cottage",
            Vec2::new(130., 85.),
            4.,
            &[(320., 0.85, false), (570., 1., true), (1240., 0.95, false)][..],
        ),
        ("well", Vec2::new(88., 80.), 8., &[(765., 0.85, false)][..]),
        ("forge", Vec2::new(165., 97.), 9., &[(1000., 1., false)][..]),
        ("cabin", Vec2::new(151., 83.), 5., &[(1530., 1., false)][..]),
        ("inn", Vec2::new(152., 101.), 8., &[(1870., 1., false)][..]),
    ] {
        let texture = assets.load::<Image>(format!("environment/ashbrook/{path}.png"));
        art.0.push(texture.clone().untyped());
        for &(x, scale, mirrored) in placements {
            let scale = if path == "well" { scale } else { scale * 1.12 };
            let size = size * scale;
            let base = ROOM_FLOOR - foundation * scale - 2.0;
            commands.spawn((
                DespawnOnExit(AppState::InGame),
                Sprite {
                    custom_size: Some(size),
                    flip_x: mirrored,
                    ..Sprite::from_image(texture.clone())
                },
                Transform::from_xyz(x, (base + size.y / 2.).round(), -2.),
            ));
        }
    }
    spawn_doors(&mut commands, &assets, &mut art);
    dialogue::spawn(&mut commands, &assets, &mut art, &mut layouts, &mut images);
}

pub(crate) const ROOM_X: f32 = -1000.0;
pub(super) const ROOM_FLOOR: f32 = 32.0;
pub(crate) const ROOM_LEVEL: &str = "ashbrook_home";
const ROOM_CENTER_X: f32 = ROOM_X + crate::VIEW_WIDTH * 0.5;
const ROOM_ART_WIDTH: f32 = crate::VIEW_WIDTH;
const ROOM_LEFT: f32 = ROOM_CENTER_X - ROOM_ART_WIDTH * 0.5;
const ROOM_ENTRANCE: f32 = ROOM_LEFT + 23.0;
const FADE_HALF: f32 = 0.18;
pub(super) const DOORS: [f32; 5] = [294.0, 601.0, 1005.0, 1564.0, 1880.0];

/// The exterior level stays intact while the player visits a room.
#[derive(Component, Default)]
pub struct Doors {
    exterior: Option<(game_core::Level, f32)>,
    fade: Option<(f32, f32)>,
}

#[derive(Component)]
pub struct DoorPrompt;

#[derive(Component)]
pub struct RoomArt {
    home: Handle<Image>,
    forge: Handle<Image>,
    inn: Handle<Image>,
    cabin: Handle<Image>,
}

impl RoomArt {
    fn picture(&self, door: f32) -> (Handle<Image>, Vec2, f32) {
        let image = if door == DOORS[2] {
            &self.forge
        } else if door == DOORS[3] {
            &self.cabin
        } else if door == DOORS[4] {
            &self.inn
        } else {
            &self.home
        };
        (
            image.clone(),
            Vec2::new(crate::VIEW_WIDTH, crate::VIEW_HEIGHT),
            crate::VIEW_HEIGHT * 0.5,
        )
    }
}

pub fn controls_available(doors: Query<&Doors>) -> bool {
    doors.single().is_ok_and(|doors| doors.fade.is_none()) || doors.is_empty()
}

fn spawn_doors(commands: &mut Commands, assets: &AssetServer, art: &mut ArtHandles) {
    let room = assets.load::<Image>("environment/ashbrook/home-room.png");
    let forge = assets.load::<Image>("environment/ashbrook/forge-room.png");
    let inn = assets.load::<Image>("environment/ashbrook/inn-room.png");
    let cabin = assets.load::<Image>("environment/ashbrook/cabin-room.png");
    art.0.extend([
        room.clone().untyped(),
        forge.clone().untyped(),
        inn.clone().untyped(),
        cabin.clone().untyped(),
    ]);
    let art = RoomArt {
        home: room,
        forge,
        inn,
        cabin,
    };
    let (image, size, center_y) = art.picture(DOORS[0]);
    commands.spawn((
        DespawnOnExit(AppState::InGame),
        art,
        Sprite {
            custom_size: Some(size),
            ..Sprite::from_image(image)
        },
        Transform::from_xyz(ROOM_CENTER_X, center_y, -1.0),
    ));
    commands.spawn((
        DespawnOnExit(AppState::InGame),
        Doors::default(),
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(Color::NONE),
        GlobalZIndex(120),
        Pickable::IGNORE,
    ));
    commands.spawn((
        DespawnOnExit(AppState::InGame),
        DoorPrompt,
        ImageNode::default(),
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(18.0),
            bottom: Val::Px(25.0),
            ..default()
        },
        Visibility::Hidden,
        Pickable::IGNORE,
    ));
}

#[allow(clippy::too_many_arguments)]
pub fn use_doors(
    doors: Single<(&mut Doors, &mut BackgroundColor)>,
    prompt: Single<(&mut ImageNode, &mut Node, &mut Visibility), With<DoorPrompt>>,
    mut images: ResMut<Assets<Image>>,
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    scene: Res<crate::readiness::SceneReady>,
    mut game: ResMut<GameSim>,
    room: Single<(&RoomArt, &mut Sprite, &mut Transform)>,
) {
    let (mut doors, mut shade) = doors.into_inner();
    let (mut image, mut layout, mut visibility) = prompt.into_inner();
    *visibility = Visibility::Hidden;
    if !scene.is_ready() || game.0.is_paused() {
        return;
    }
    if let Some((door, elapsed)) = doors.fade {
        let next = elapsed + time.delta_secs();
        if elapsed < FADE_HALF && next >= FADE_HALF {
            let (art, mut sprite, mut transform) = room.into_inner();
            if doors.exterior.is_none() {
                let (image, size, center_y) = art.picture(door);
                sprite.image = image;
                sprite.custom_size = Some(size);
                transform.translation.y = center_y;
            }
            switch_room(&mut game.0, &mut doors, door);
        }
        let alpha = (1.0 - (next / FADE_HALF - 1.0).abs()).clamp(0.0, 1.0);
        shade.0 = Color::BLACK.with_alpha(alpha);
        doors.fade = (next < FADE_HALF * 2.0).then_some((door, next));
        return;
    }
    let (positions, label) = if doors.exterior.is_some() {
        (&[ROOM_ENTRANCE][..], "E  Dışarı çık")
    } else {
        (&DOORS[..], "E  İçeri gir")
    };
    let feet = game.0.player.position;
    if (feet.y - ROOM_FLOOR).abs() > 12.0 {
        return;
    }
    let Some(&door) = positions.iter().find(|&&x| (feet.x - x).abs() <= 18.0) else {
        return;
    };
    if keys.just_pressed(KeyCode::KeyE) {
        doors.fade = Some((door, 0.0));
        return;
    }
    let font = &crate::menu::font_data::SANS_SMALL;
    let bitmap = font.render(label);
    let width = Val::Px(bitmap.width as f32 * 2.0);
    if image.image == Handle::default() || layout.width != width {
        image.image = images.add(crate::menu::ui::bitmap_image(&bitmap));
        layout.width = width;
        layout.height = Val::Px(bitmap.height as f32 * 2.0);
    }
    *visibility = Visibility::Inherited;
}

fn switch_room(sim: &mut game_core::Simulation, doors: &mut Doors, door: f32) {
    use game_core::{Level, Rect, Vec2};
    let x = if let Some((exterior, return_x)) = doors.exterior.take() {
        sim.level = exterior;
        return_x
    } else {
        let room = Level {
            name: ROOM_LEVEL,
            solids: vec![
                Rect::new(ROOM_LEFT, 0.0, ROOM_ART_WIDTH, ROOM_FLOOR),
                Rect::new(ROOM_LEFT, ROOM_FLOOR, 10.0, 180.0),
                Rect::new(ROOM_LEFT + ROOM_ART_WIDTH - 10.0, ROOM_FLOOR, 10.0, 180.0),
            ],
            hazards: vec![],
            checkpoints: vec![],
            spawn: Vec2::new(ROOM_ENTRANCE, ROOM_FLOOR),
            kill_y: -32.0,
            goal: Rect::new(ROOM_X - 400.0, ROOM_FLOOR, 1.0, 1.0),
        };
        doors.exterior = Some((std::mem::replace(&mut sim.level, room), door));
        ROOM_ENTRANCE
    };
    let facing = sim.player.facing;
    sim.player = game_core::PlayerState::at(Vec2::new(x, ROOM_FLOOR));
    sim.player.facing = facing;
    sim.player.grounded = true;
    sim.teleports += 1;
    sim.set_paused(false);
}

pub(super) fn wake_at_inn(sim: &mut game_core::Simulation) {
    sim.player = game_core::PlayerState::at(game_core::Vec2::new(ROOM_LEFT + 245., ROOM_FLOOR));
    sim.player.grounded = true;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sleeping_at_the_inn_keeps_the_player_on_the_floor() {
        let mut sim =
            game_core::Simulation::new(crate::lifecycle::level_for_chapter(2), Default::default());
        let mut doors = Doors::default();
        switch_room(&mut sim, &mut doors, DOORS[4]);
        wake_at_inn(&mut sim);
        let wake = sim.player.position;
        assert!(wake.x > ROOM_LEFT + 10. && wake.x < ROOM_LEFT + ROOM_ART_WIDTH - 10.);
        for _ in 0..120 {
            sim.advance(1. / 60., Default::default());
        }
        assert_eq!(sim.player.position, wake);
        assert!(sim.player.grounded);
    }

    #[test]
    fn each_house_returns_to_its_own_door_and_retains_progress() {
        let level = crate::lifecycle::level_for_chapter(2);
        let mut sim = game_core::Simulation::new(level.clone(), Default::default());
        let mut doors = Doors::default();
        sim.elapsed = 12.0;
        for x in DOORS {
            switch_room(&mut sim, &mut doors, x);
            assert_eq!(sim.level.name, "ashbrook_home");
            assert_eq!(sim.player.position.x, ROOM_ENTRANCE);
            assert!(sim.player.grounded);
            assert_eq!(sim.player.position.y, ROOM_FLOOR);
            let frame = crate::view::camera_bounds(&sim.level);
            assert_eq!(frame.w, crate::VIEW_WIDTH);
            assert_eq!(frame.h, crate::VIEW_HEIGHT);
            switch_room(&mut sim, &mut doors, ROOM_ENTRANCE);
            assert_eq!(sim.level, level);
            assert_eq!(sim.player.position.x, x);
            assert_eq!(sim.elapsed, 12.0);
        }
        assert_eq!(sim.teleports, (DOORS.len() * 2) as u32);
    }
}
