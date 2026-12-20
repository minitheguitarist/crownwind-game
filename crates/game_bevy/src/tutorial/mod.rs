//! Chapter I demonstrations use a UI sprite independent of the simulated prince.
mod copy;
pub(crate) mod opening;
use crate::{
    AppState, GameSim,
    animation::PrinceManifest,
    manifest,
    menu::{font_data::SANS_SMALL, ui::bitmap_image},
    readiness::SceneReady,
};
use bevy::prelude::*;

#[derive(Resource)]
pub struct Guide {
    step: usize,
    elapsed: f32,
    visible: bool,
}

impl Guide {
    fn advance(&mut self) {
        self.step += 1;
        self.elapsed = 0.0;
        self.visible = self.step == 1;
    }
}

// Bevy can evaluate this condition while the menu is active, outside the
// lifetime of the chapter-scoped Guide resource.
pub fn allows_play(guide: Option<Res<Guide>>) -> bool {
    guide.is_some_and(|guide| !guide.visible)
}

#[derive(Component)]
pub struct Page(usize);
#[derive(Component)]
pub struct Actor(usize);

fn line(
    parent: &mut ChildSpawnerCommands,
    images: &mut Assets<Image>,
    value: &str,
    scale: f32,
    color: Color,
) {
    let bitmap = SANS_SMALL.render(value);
    parent.spawn((
        ImageNode {
            color,
            ..ImageNode::new(images.add(bitmap_image(&bitmap)))
        },
        Node {
            width: Val::Px(bitmap.width as f32 * scale),
            height: Val::Px(bitmap.height as f32 * scale),
            ..default()
        },
    ));
}

pub fn spawn(
    mut commands: Commands,
    server: Res<AssetServer>,
    slot: Res<crate::saves::ActiveSlot>,
    mut images: ResMut<Assets<Image>>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let bypass = slot.chapter != 1
        || crate::review::enabled()
        || std::env::var("CROWNWIND_AUTOPLAY").as_deref() == Ok("1")
        || std::env::var("CROWNWIND_CHECKPOINT")
            .ok()
            .and_then(|s| s.parse::<usize>().ok())
            .is_some_and(|n| n > 0);
    commands.insert_resource(Guide {
        step: if bypass { 3 } else { 0 },
        elapsed: 0.,
        visible: false,
    });
    if bypass {
        return;
    }
    let words = copy::localized(&std::env::var("CROWNWIND_LANGUAGE").unwrap_or_default());
    opening::spawn(&mut commands, &server, &mut images, &mut layouts, &words);
    let layout = layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(96),
        manifest::HERO_ATLAS_COLUMNS,
        1,
        None,
        None,
    ));
    let gold = Color::srgb_u8(244, 205, 143);
    for (i, (title, body)) in words.steps.into_iter().enumerate() {
        commands
            .spawn((
                DespawnOnExit(AppState::InGame),
                Page(i),
                Visibility::Hidden,
                Node {
                    position_type: PositionType::Absolute,
                    top: Val::Px(14.),
                    width: Val::Percent(100.),
                    justify_content: JustifyContent::Center,
                    ..default()
                },
            ))
            .with_children(|root| {
                root.spawn((
                    Node {
                        flex_direction: FlexDirection::Column,
                        align_items: AlignItems::Center,
                        row_gap: Val::Px(4.),
                        padding: UiRect::axes(Val::Px(15.), Val::Px(8.)),
                        border_radius: BorderRadius::all(Val::Px(4.)),
                        ..default()
                    },
                    BackgroundColor(Color::srgba(0.085, 0.063, 0.10, 0.94)),
                ))
                .with_children(|card| {
                    line(card, &mut images, title, 1.4, gold);
                    card.spawn((
                        Node {
                            width: Val::Px(120.),
                            height: Val::Px(52.),
                            border: UiRect {
                                bottom: Val::Px(2.),
                                right: if i == 2 { Val::Px(3.) } else { Val::ZERO },
                                ..default()
                            },
                            ..default()
                        },
                        BorderColor::all(gold),
                    ))
                    .with_children(|stage| {
                        stage.spawn((
                            Actor(i),
                            ImageNode::from_atlas_image(
                                server.load(manifest::HERO_ATLAS_PATH),
                                TextureAtlas {
                                    layout: layout.clone(),
                                    index: 0,
                                },
                            ),
                            Node {
                                position_type: PositionType::Absolute,
                                width: Val::Px(38.),
                                height: Val::Px(38.),
                                ..default()
                            },
                        ));
                    });
                    for row in SANS_SMALL.wrap(body, 260, 260) {
                        line(card, &mut images, &row, 1., Color::WHITE);
                    }
                    line(
                        card,
                        &mut images,
                        if i == 0 { words.next } else { words.play },
                        1.,
                        gold,
                    );
                });
            });
    }
}

#[allow(clippy::too_many_arguments)]
pub fn update(
    time: Res<Time>,
    keys: Res<ButtonInput<KeyCode>>,
    scene: Res<SceneReady>,
    sim: Res<GameSim>,
    manifest: Res<PrinceManifest>,
    mut guide: ResMut<Guide>,
    mut pages: Query<(&Page, &mut Visibility)>,
    mut actors: Query<(&Actor, &mut Node, &mut ImageNode)>,
) {
    let playing =
        scene.is_ready() && !sim.0.is_paused() && sim.0.phase == game_core::Phase::Playing;
    let previously_visible = guide.visible;
    if playing && guide.step == 2 && sim.0.player.position.x >= 90. * game_core::TILE_SIZE {
        guide.visible = true;
    }
    if playing
        && previously_visible
        && guide.elapsed > 0.
        && keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter])
    {
        guide.advance();
    }
    let show = playing && guide.visible;
    for (page, mut visibility) in &mut pages {
        *visibility = if show && page.0 == guide.step {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    if !show {
        return;
    }
    guide.elapsed += time.delta_secs();
    let t = (guide.elapsed / 2.).fract();
    for (actor, mut node, mut image) in &mut actors {
        if actor.0 != guide.step {
            continue;
        }
        let (x, y, clip, flip) = match guide.step {
            0 => (80. * (1. - (2. * t - 1.).abs()), 0., "run", t > 0.5),
            1 => {
                let phase = (2. * t).fract();
                let h = if t < 0.5 { 8. } else { 21. };
                (
                    41.,
                    4. * h * phase * (1. - phase),
                    if phase < 0.5 { "jump" } else { "fall" },
                    false,
                )
            }
            _ if t < 0.35 => (81., 18. - 15. * t / 0.35, "fall", false),
            _ => {
                let p = (t - 0.35) / 0.65;
                (
                    81. - 76. * p,
                    3. * (1. - p) + 76. * p * (1. - p),
                    if p < 0.5 { "jump" } else { "fall" },
                    true,
                )
            }
        };
        node.left = Val::Px(x);
        node.bottom = Val::Px(y - 2.);
        image.flip_x = flip;
        if let (Some(atlas), Some(clip)) = (&mut image.texture_atlas, manifest.0.clip(clip)) {
            atlas.index = clip.frames[(guide.elapsed * clip.fps) as usize % clip.frames.len()];
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gameplay_condition_is_safe_before_and_after_a_chapter() {
        let mut app = App::new();
        app.add_systems(Update, (|| {}).run_if(allows_play));
        app.update();
        app.insert_resource(Guide {
            step: 0,
            elapsed: 0.,
            visible: true,
        });
        app.update();
        app.world_mut().remove_resource::<Guide>();
        app.update();
    }

    #[test]
    fn opening_pages_release_play_before_wall_lesson() {
        let mut g = Guide {
            step: 0,
            elapsed: 2.,
            visible: true,
        };
        g.advance();
        assert!(g.visible);
        assert_eq!(g.elapsed, 0.);
        g.advance();
        assert!(!g.visible);
        assert_eq!(g.step, 2);
        g.visible = true;
        g.advance();
        assert!(!g.visible);
        assert_eq!(g.step, 3);
    }
    #[test]
    fn tutorial_freezes_then_releases_the_real_simulation() {
        use std::time::Duration;
        let mut app = App::new();
        let mut time = Time::<()>::default();
        time.advance_by(Duration::from_secs_f32(1.0 / 30.0));
        let mut ready = SceneReady::default();
        ready.ready = true;
        app.insert_resource(time)
            .insert_resource(ready)
            .init_resource::<ButtonInput<KeyCode>>()
            .insert_resource(PrinceManifest(manifest::AnimationManifest::hero()))
            .insert_resource(GameSim(game_core::Simulation::new(
                game_core::tutorial_level(),
                Default::default(),
            )))
            .insert_resource(Guide {
                step: 0,
                elapsed: 0.,
                visible: true,
            })
            .add_systems(
                Update,
                (update, crate::simulate.run_if(allows_play)).chain(),
            );
        let enter = |app: &mut App| {
            app.world_mut()
                .resource_mut::<ButtonInput<KeyCode>>()
                .press(KeyCode::Enter);
            app.update();
            let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
            keys.release(KeyCode::Enter);
            keys.clear();
        };
        app.update();
        enter(&mut app);
        assert_eq!(app.world().resource::<Guide>().step, 1);
        assert_eq!(app.world().resource::<GameSim>().0.elapsed, 0.);
        enter(&mut app);
        let elapsed = app.world().resource::<GameSim>().0.elapsed;
        assert!(elapsed > 0.);
        app.world_mut()
            .resource_mut::<GameSim>()
            .0
            .player
            .position
            .x = 90. * game_core::TILE_SIZE;
        app.update();
        assert!(app.world().resource::<Guide>().visible);
        assert_eq!(app.world().resource::<GameSim>().0.elapsed, elapsed);
        enter(&mut app);
        assert!(app.world().resource::<GameSim>().0.elapsed > elapsed);
    }

    #[test]
    fn translations_have_renderable_glyphs() {
        for code in ["tr", "en-US"] {
            let words = copy::localized(code);
            for line in words
                .steps
                .into_iter()
                .flat_map(|(a, b)| [a, b])
                .chain([words.next, words.play])
            {
                for ch in line.chars().filter(|c| *c != ' ') {
                    assert!(SANS_SMALL.glyph(ch).is_some(), "missing {ch}");
                }
            }
        }
    }
}
