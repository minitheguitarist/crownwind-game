//! Non-blocking, timed asides before the Chapter I movement lessons.
use super::{Guide, copy::Copy, line};
use crate::dialogue_style::Side;
use crate::{AppState, GameSim, menu::font_data::SANS_SMALL, readiness::SceneReady};
use bevy::prelude::*;

#[derive(Component)]
pub struct Opening {
    index: usize,
    elapsed: f32,
    durations: [f32; 4],
}
#[derive(Component)]
pub struct Speech(usize);
#[derive(Component)]
pub struct Medallion;

pub(super) fn spawn(
    commands: &mut Commands,
    server: &AssetServer,
    images: &mut Assets<Image>,
    layouts: &mut Assets<TextureAtlasLayout>,
    words: &Copy,
) {
    let atlas = TextureAtlas {
        layout: layouts.add(TextureAtlasLayout::from_grid(
            UVec2::splat(64),
            5,
            1,
            None,
            None,
        )),
        index: 0,
    };
    commands
        .spawn((
            DespawnOnExit(AppState::InGame),
            Opening {
                index: 0,
                elapsed: 0.,
                durations: words.opening.map(|s| 1.5 + s.chars().count() as f32 / 15.),
            },
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(-520.),
                bottom: Val::Px(14.),
                width: Val::Px(496.),
                height: Val::Px(120.),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .with_children(|root| {
            let (paper, border, title, ink) = Side::Prince.colors();
            root.spawn((
                Side::Prince.panel(22.),
                BackgroundColor(paper),
                BorderColor::all(border),
            ))
            .with_children(|bar| {
                line(bar, images, words.prince, 1.5, title);
                for (n, body) in words.opening.iter().enumerate() {
                    bar.spawn((
                        Speech(n),
                        Node {
                            display: Display::None,
                            flex_direction: FlexDirection::Column,
                            ..default()
                        },
                    ))
                    .with_children(|lines| {
                        for s in SANS_SMALL.wrap(body, 245, 245) {
                            line(lines, images, &s, 1.5, ink);
                        }
                    });
                }
            });
            root.spawn((
                Medallion,
                ImageNode::from_atlas_image(server.load("dialogue/prince-speaking.png"), atlas),
                Side::Prince.portrait(),
            ));
        });
}

#[allow(clippy::too_many_arguments)]
pub fn update(
    mut commands: Commands,
    time: Res<Time>,
    scene: Res<SceneReady>,
    sim: Res<GameSim>,
    mut guide: ResMut<Guide>,
    mut roots: Query<(Entity, &mut Opening, &mut Node, &mut Visibility), Without<Speech>>,
    mut lines: Query<(&Speech, &mut Node)>,
    mut portrait: Query<&mut ImageNode, With<Medallion>>,
) {
    let Ok((entity, mut opening, mut node, mut vis)) = roots.single_mut() else {
        return;
    };
    if !scene.is_ready() || sim.0.is_paused() || sim.0.phase != game_core::Phase::Playing {
        *vis = Visibility::Hidden;
        return;
    }
    opening.elapsed += time.delta_secs();
    let duration = opening.durations[opening.index];
    if opening.elapsed >= duration {
        opening.elapsed -= duration;
        opening.index += 1;
        if opening.index == opening.durations.len() {
            *vis = Visibility::Hidden;
            commands.entity(entity).despawn();
            guide.visible = true;
            return;
        }
    }
    *vis = Visibility::Inherited;
    let duration = opening.durations[opening.index];
    let fraction = (opening.elapsed.min(duration - opening.elapsed) / 0.32).clamp(0., 1.);
    node.left = Val::Px(12. - 512. * (1. - fraction).powi(3));
    for (speech, mut node) in &mut lines {
        node.display = if speech.0 == opening.index {
            Display::Flex
        } else {
            Display::None
        };
    }
    if let Ok(mut image) = portrait.single_mut()
        && let Some(atlas) = &mut image.texture_atlas
    {
        atlas.index = [0, 1, 2, 3, 4, 0, 0, 0][(opening.elapsed * 6.) as usize % 8];
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    #[test]
    fn four_free_movement_lines_then_the_first_lesson() {
        let mut app = App::new();
        let mut clock = Time::<()>::default();
        clock.advance_by(Duration::from_secs(1));
        app.insert_resource(clock)
            .init_resource::<SceneReady>()
            .insert_resource(GameSim(game_core::Simulation::new(
                game_core::tutorial_level(),
                Default::default(),
            )))
            .insert_resource(Guide {
                visible: false,
                step: 0,
                elapsed: 0.,
            })
            .add_systems(Update, update);
        let id = app
            .world_mut()
            .spawn((
                Opening {
                    index: 0,
                    elapsed: 0.,
                    durations: [2.; 4],
                },
                Node::default(),
                Visibility::Hidden,
            ))
            .id();
        app.update();
        assert_eq!(app.world().get::<Opening>(id).unwrap().elapsed, 0.);
        app.world_mut().resource_mut::<SceneReady>().ready = true;
        for i in 0..4 {
            app.update();
            assert_eq!(app.world().get::<Opening>(id).unwrap().index, i);
            assert!(!app.world().resource::<Guide>().visible);
            app.world_mut().resource_mut::<GameSim>().0.set_paused(true);
            app.update();
            assert_eq!(app.world().get::<Opening>(id).unwrap().elapsed, 1.);
            app.world_mut()
                .resource_mut::<GameSim>()
                .0
                .set_paused(false);
            app.update();
        }
        assert!(app.world().get::<Opening>(id).is_none());
        let guide = app.world().resource::<Guide>();
        assert!(guide.visible);
        assert_eq!(guide.step, 0);
    }
}
