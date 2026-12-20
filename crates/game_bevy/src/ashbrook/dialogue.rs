//! Dialogue content and keyboard navigation for Ashbrook conversations.
#[derive(Debug, PartialEq, Eq)]
pub struct Topic {
    pub question: &'static str,
    pub answer: &'static str,
}

pub struct Villager {
    pub id: &'static str,
    pub name: &'static str,
    pub greeting: &'static str,
    pub topics: Vec<Topic>,
}

pub fn villagers() -> Vec<Villager> {
    let mut villagers: Vec<Villager> = Vec::new();
    for row in include_str!("../../../../content/dialogue/ashbrook.tr.tsv")
        .lines()
        .skip(1)
    {
        let columns: Vec<_> = row.split('\t').collect();
        let [id, name, _, _, greeting, question, answer, _] = columns.as_slice() else {
            continue;
        };
        let topic = Topic { question, answer };
        if let Some(villager) = villagers.iter_mut().find(|v| v.id == *id) {
            villager.topics.push(topic);
        } else {
            villagers.push(Villager {
                id,
                name,
                greeting,
                topics: vec![topic],
            });
        }
    }
    villagers
}

use crate::dialogue_style::Side;
use crate::menu::{font_data::SANS_SMALL, ui::bitmap_image};
use crate::{AppState, ArtHandles, GameSim};
use bevy::prelude::*;

#[derive(Component)]
pub struct Conversation {
    villagers: Vec<Villager>,
    active: Option<usize>,
    selected: usize,
    answer: Option<usize>,
    clicked: Option<usize>,
    rested: bool,
    rest_fade: Option<f32>,
    question_time: f32,
    guest_time: f32,
    guest_line: &'static str,
    slide: f32,
    side: Side,
    portraits: Vec<Handle<Image>>,
    prince: Handle<Image>,
    guest_layout: Handle<TextureAtlasLayout>,
    prince_layout: Handle<TextureAtlasLayout>,
    rendered: Vec<String>,
}

#[derive(Component)]
pub struct VillagerSprite(usize);

#[derive(Component)]
pub struct DialogueRow(usize);

#[derive(Component)]
pub struct SpeechPanel;

#[derive(Component)]
pub struct Portrait;

const LOCATIONS: [f32; 6] = [180., 450., -830., 1460., 790., -810.];

pub(super) fn spawn(
    commands: &mut Commands,
    assets: &AssetServer,
    art: &mut ArtHandles,
    layouts: &mut Assets<TextureAtlasLayout>,
    images: &mut Assets<Image>,
) {
    let villagers = villagers();
    let actor_layout = layouts.add(TextureAtlasLayout::from_grid(
        UVec2::splat(96),
        10,
        1,
        None,
        None,
    ));
    for (i, villager) in villagers.iter().enumerate() {
        let texture =
            assets.load::<Image>(format!("environment/ashbrook/{}-actor.png", villager.id));
        art.0.push(texture.clone().untyped());
        let mut sprite = Sprite::from_atlas_image(
            texture,
            TextureAtlas {
                layout: actor_layout.clone(),
                index: 0,
            },
        );
        sprite.custom_size = Some(Vec2::splat(48.));
        commands.spawn((
            DespawnOnExit(AppState::InGame),
            VillagerSprite(i),
            sprite,
            Transform::from_xyz(LOCATIONS[i], super::ROOM_FLOOR + 24., 1.),
        ));
    }
    let portraits: Vec<_> = villagers
        .iter()
        .map(|npc| assets.load::<Image>(format!("environment/ashbrook/{}-talk.png", npc.id)))
        .collect();
    let prince = assets.load::<Image>("dialogue/prince-speaking.png");
    art.0.extend(portraits.iter().cloned().map(Handle::untyped));
    art.0.push(prince.clone().untyped());
    commands.spawn((
        DespawnOnExit(AppState::InGame),
        TalkPrompt,
        ImageNode::new(images.add(bitmap_image(&SANS_SMALL.render("E  Konuş")))),
        Node {
            position_type: PositionType::Absolute,
            right: Val::Px(24.),
            bottom: Val::Px(28.),
            width: Val::Px(SANS_SMALL.measure("E  Konuş") as f32 * 1.75),
            height: Val::Px(SANS_SMALL.height as f32 * 1.75),
            ..default()
        },
        Visibility::Hidden,
        Pickable::IGNORE,
    ));
    let (paper, border, _, _) = Side::Guest.colors();
    commands
        .spawn((
            DespawnOnExit(AppState::InGame),
            GuestCard,
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(18.),
                bottom: Val::Px(18.),
                width: Val::Px(464.),
                height: Val::Px(122.),
                ..default()
            },
            GlobalZIndex(109),
            Pickable::IGNORE,
        ))
        .with_children(|root| {
            root.spawn((
                Side::Guest.panel(22.),
                BackgroundColor(paper),
                BorderColor::all(border),
            ))
            .with_children(|panel| {
                for row in 0..4 {
                    panel.spawn((GuestLine(row), ImageNode::default(), Node::default()));
                }
            });
            root.spawn((GuestFace, Side::Guest.portrait(), ImageNode::default()));
            root.spawn((
                GuestShadow,
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::ZERO,
                    right: Val::Px(34.),
                    top: Val::Px(22.),
                    bottom: Val::ZERO,
                    ..default()
                },
                BackgroundColor(Color::BLACK.with_alpha(0.36)),
                Pickable::IGNORE,
            ));
        });
    commands
        .spawn((
            DespawnOnExit(AppState::InGame),
            Conversation {
                villagers,
                active: None,
                selected: 0,
                answer: None,
                clicked: None,
                rested: false,
                rest_fade: None,
                question_time: 0.,
                guest_time: 0.,
                guest_line: "",
                slide: 0.,
                side: Side::Guest,
                portraits,
                prince,
                guest_layout: layouts.add(TextureAtlasLayout::from_grid(
                    UVec2::splat(88),
                    3,
                    1,
                    None,
                    None,
                )),
                prince_layout: layouts.add(TextureAtlasLayout::from_grid(
                    UVec2::splat(64),
                    5,
                    1,
                    None,
                    None,
                )),
                rendered: Vec::new(),
            },
            Visibility::Hidden,
            Node {
                position_type: PositionType::Absolute,
                width: Val::Px(464.),
                bottom: Val::Px(18.),
                height: Val::Px(150.),
                ..default()
            },
            GlobalZIndex(110),
            Pickable::IGNORE,
        ))
        .with_children(|root| {
            let (paper, border, _, _) = Side::Guest.colors();
            root.spawn((
                SpeechPanel,
                Side::Guest.panel(22.),
                BackgroundColor(paper),
                BorderColor::all(border),
                Pickable::IGNORE,
            ))
            .with_children(|panel| {
                for i in 0..7 {
                    panel.spawn((DialogueRow(i), ImageNode::default(), Node::default())).observe(
                        move |click: On<PointerClick>, mut sessions: Query<&mut Conversation>| {
                            if click.button == PointerButton::Primary
                                && let Ok(mut session) = sessions.single_mut()
                                && session.active.is_some()
                            {
                                session.clicked = Some(i);
                            }
                        },
                    );
                }
            });
            root.spawn((
                Portrait,
                ImageNode::default(),
                Side::Guest.portrait(),
                Pickable::IGNORE,
            ));
        });
}

#[derive(Component)]
pub struct TalkPrompt;

pub fn controls_available(conversation: Query<&Conversation>) -> bool {
    conversation.single().map_or(true, |session| {
        session.active.is_none() && session.rest_fade.is_none()
    })
}

#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn update(
    mut keys: ResMut<ButtonInput<KeyCode>>,
    mut sim: ResMut<GameSim>,
    scene: Res<crate::readiness::SceneReady>,
    mut images: ResMut<Assets<Image>>,
    mut session: Single<(&mut Conversation, &mut Visibility, &mut Node)>,
    mut sprites: Query<
        (
            &VillagerSprite,
            &mut Sprite,
            &mut Visibility,
            &mut Transform,
        ),
        Without<Conversation>,
    >,
    time: Res<Time>,
    mut route_time: Local<f32>,
    mut rows: Query<
        (&DialogueRow, &mut ImageNode, &mut Node),
        (
            Without<Conversation>,
            Without<Portrait>,
            Without<SpeechPanel>,
        ),
    >,
    mut panel: Single<
        (&mut Node, &mut BackgroundColor, &mut BorderColor),
        (
            With<SpeechPanel>,
            Without<Conversation>,
            Without<Portrait>,
            Without<super::Doors>,
        ),
    >,
    mut portrait: Single<
        (&mut Node, &mut ImageNode),
        (With<Portrait>, Without<Conversation>, Without<SpeechPanel>),
    >,
    mut prompt: Single<
        &mut Visibility,
        (
            With<TalkPrompt>,
            Without<Conversation>,
            Without<VillagerSprite>,
        ),
    >,
    doors: Single<&super::Doors>,
    mut shade: Single<&mut BackgroundColor, With<super::Doors>>,
) {
    let (state, visible, root) = &mut *session;
    **prompt = Visibility::Hidden;
    let feet = sim.0.player.position;
    let interior = doors.exterior.as_ref().map(|(_, x)| *x);
    let available = scene.is_ready() && !sim.0.is_paused() && doors.fade.is_none();
    if available && state.active.is_none() {
        *route_time += time.delta_secs();
    }
    let mut nearest = None;
    for (npc, mut sprite, mut vis, mut transform) in &mut sprites {
        let i = npc.0;
        let present = match i {
            2 => interior == Some(super::DOORS[2]),
            5 => interior == Some(super::DOORS[4]),
            _ => interior.is_none(),
        };
        vis.set_if_neq(if present {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
        if state.active == Some(i) {
            sprite.flip_x = feet.x < transform.translation.x;
        } else if available && state.active.is_none() && matches!(i, 0 | 3) {
            let cycle = (*route_time * 0.25).fract();
            transform.translation.x =
                LOCATIONS[i] + (1.0 - (cycle * 2.0 - 1.0).abs()) * 24.0 - 12.0;
            sprite.flip_x = cycle > 0.5;
        }
        let clock = time.elapsed_secs() + i as f32 * 0.37;
        if let Some(atlas) = sprite.texture_atlas.as_mut() {
            atlas.index = if state.active == Some(i) && state.guest_time > 0. {
                2 + (clock * 7.) as usize % 4
            } else if available && state.active.is_none() && matches!(i, 0 | 3) {
                6 + (*route_time * 4.) as usize % 4
            } else {
                (clock * 1.25) as usize % 2
            };
        }
        let distance = (feet.x - transform.translation.x).abs();
        if present
            && distance <= 24.
            && (feet.y - super::ROOM_FLOOR).abs() < 12.
            && nearest.is_none_or(|(_, current)| distance < current)
        {
            nearest = Some((i, distance));
        }
    }
    if !available {
        **visible = Visibility::Hidden;
        return;
    }
    let nearest = nearest.map(|(i, _)| i);
    if let Some(elapsed) = state.rest_fade {
        let next = elapsed + time.delta_secs();
        if elapsed < 0.4 && next >= 0.4 {
            super::wake_at_inn(&mut sim.0);
            sim.0.teleports += 1;
            sim.0.set_paused(false);
            state.rested = true;
        }
        shade.0 = Color::BLACK.with_alpha((1.0 - (next / 0.4 - 1.0).abs()).clamp(0.0, 1.0));
        state.rest_fade = (next < 0.8).then_some(next);
        **visible = Visibility::Hidden;
        return;
    }
    let clicked = state.clicked.take();
    let lodging = state.active == Some(5) && state.answer == Some(1) && !state.rested;
    if let Some(i) = state.active {
        if keys.just_pressed(KeyCode::Escape) {
            keys.clear_just_pressed(KeyCode::Escape);
            state.active = None;
            state.question_time = 0.;
        } else if state.question_time > 0. {
            state.question_time = if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
                0.
            } else {
                (state.question_time - time.delta_secs()).max(0.)
            };
            if state.question_time == 0. {
                let line = state.villagers[i].topics[state.answer.unwrap()].answer;
                state.guest_line = line;
                state.guest_time = reading_time(line);
            }
        } else if state.guest_time > 0. {
            state.guest_time = (state.guest_time - time.delta_secs()).max(0.);
        } else if lodging {
            if keys.any_just_pressed([KeyCode::ArrowUp, KeyCode::ArrowDown]) {
                state.selected = 1 - state.selected;
            }
            let choice = if keys.just_pressed(KeyCode::Digit1) || clicked == Some(4) {
                Some(0)
            } else if keys.just_pressed(KeyCode::Digit2) || clicked == Some(5) {
                Some(1)
            } else if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
                Some(state.selected)
            } else {
                None
            };
            if let Some(choice) = choice {
                state.answer = None;
                if choice == 0 {
                    state.active = None;
                    state.rest_fade = Some(0.0);
                    **visible = Visibility::Hidden;
                    return;
                }
            }
        } else {
            let count = state.villagers[i].topics.len();
            if keys.any_just_pressed([KeyCode::ArrowUp, KeyCode::ArrowDown]) {
                state.selected = (state.selected + 1) % count;
            }
            let selected = if keys.just_pressed(KeyCode::Digit1) {
                Some(0)
            } else if keys.just_pressed(KeyCode::Digit2) {
                Some(1)
            } else if keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter]) {
                Some(state.selected)
            } else {
                clicked.and_then(|row| row.checked_sub(4))
            };
            if let Some(choice) = selected.filter(|&n| n < count) {
                state.answer = Some(choice);
                state.question_time = 1.6;
            }
            if i == 5 && state.answer == Some(1) {
                state.selected = 0;
            }
        }
    } else if let Some(i) = nearest
        && keys.just_pressed(KeyCode::KeyE)
    {
        state.active = Some(i);
        state.guest_line = state.villagers[i].greeting;
        state.guest_time = reading_time(state.guest_line);
        state.selected = 0;
        state.answer = None;
        state.question_time = 0.;
        sim.0.player.velocity.x = 0.;
        sim.0.set_paused(false);
    }

    if state.active.is_none() && nearest.is_some() {
        **prompt = Visibility::Inherited;
    }
    if state.active.is_none() {
        state.slide = (state.slide - time.delta_secs() / 0.2).max(0.);
        slide_card(state.side, root, visible, state.slide);
        return;
    }
    let i = state.active.expect("the active speaker was checked above");
    if state.guest_time > 0. {
        **visible = Visibility::Hidden;
        state.slide = 0.;
        return;
    }
    let side = Side::Prince;
    let side_changed = state.side != side;
    if side_changed {
        state.side = side;
        state.slide = 0.;
    }
    state.slide = (state.slide + time.delta_secs() / 0.24).min(1.);
    slide_card(side, root, visible, state.slide);
    let (paper, border, title, ink) = side.colors();
    let (portrait_node, portrait_image) = &mut *portrait;
    if side_changed {
        **portrait_node = side.portrait();
    }
    if side == Side::Prince {
        let frame = [0, 1, 2, 3, 4, 0][(state.question_time * 7.) as usize % 6];
        if portrait_image.image != state.prince {
            **portrait_image = ImageNode::from_atlas_image(
                state.prince.clone(),
                TextureAtlas {
                    layout: state.prince_layout.clone(),
                    index: frame,
                },
            );
        } else if let Some(atlas) = portrait_image.texture_atlas.as_mut() {
            atlas.index = frame;
        }
    } else if portrait_image.image != state.portraits[i] || side_changed {
        **portrait_image = ImageNode::new(state.portraits[i].clone());
    }

    let mut copy = vec![String::new(); 7];
    let npc = &state.villagers[i];
    copy[0] = "Prens".into();
    if state.question_time > 0. {
        for (index, line) in SANS_SMALL
            .wrap(npc.topics[state.answer.unwrap()].question, 235, 235)
            .into_iter()
            .take(3)
            .enumerate()
        {
            copy[index + 1] = line;
        }
    } else {
        if lodging {
            copy[4] = choice_label(0, state.selected, "Geceyi burada geçir");
            copy[5] = choice_label(1, state.selected, "Şimdilik hayır");
        } else {
            for (index, topic) in npc.topics.iter().enumerate() {
                copy[index + 4] = choice_label(index, state.selected, topic.question);
            }
        }
        copy[6] = "Enter  Seç     Esc  Kapat".into();
    }
    if state.rendered == copy && !side_changed {
        return;
    }
    let height = match copy.iter().filter(|line| !line.is_empty()).count() {
        n if n >= 7 => 188.,
        n if n >= 6 => 168.,
        n if n >= 5 => 148.,
        _ => 114.,
    };
    root.height = Val::Px(height);
    let (panel_node, panel_fill, panel_border) = &mut *panel;
    **panel_node = side.panel(22.);
    **panel_fill = BackgroundColor(paper);
    **panel_border = BorderColor::all(border);
    for (row, mut image, mut node) in &mut rows {
        let line = &copy[row.0];
        node.display = if line.is_empty() {
            Display::None
        } else {
            Display::Flex
        };
        if line.is_empty() {
            continue;
        }
        let bitmap = SANS_SMALL.render(line);
        let scale = if row.0 == 0 { 1.65 } else { 1.45 };
        node.width = Val::Px(bitmap.width as f32 * scale);
        node.height = Val::Px(bitmap.height as f32 * scale);
        let color = if row.0 == 0 || line.starts_with('>') {
            title
        } else {
            ink
        };
        image.image = images.add(bitmap_image(&color_ink(bitmap, color)));
    }
    state.rendered = copy;
}

fn reading_time(line: &str) -> f32 {
    (line.chars().count() as f32 * 0.08).max(1.2)
}

#[derive(Component)]
pub struct GuestCard;
#[derive(Component)]
pub struct GuestFace;
#[derive(Component)]
pub struct GuestLine(usize);
#[derive(Component)]
pub struct GuestShadow;

#[allow(clippy::type_complexity, clippy::too_many_arguments)]
pub fn guest_card(
    session: Single<&Conversation>,
    mut images: ResMut<Assets<Image>>,
    card: Single<(&mut Visibility, &mut Node), (With<GuestCard>, Without<GuestLine>)>,
    mut shadow: Single<&mut Visibility, (With<GuestShadow>, Without<GuestCard>)>,
    mut face: Single<&mut ImageNode, (With<GuestFace>, Without<GuestLine>)>,
    mut rows: Query<(&GuestLine, &mut Node, &mut ImageNode)>,
    mut last: Local<Option<(usize, &'static str)>>,
    time: Res<Time>,
    mut slide: Local<f32>,
) {
    let (mut visible, mut node) = card.into_inner();
    let Some(i) = session.active else {
        *slide = (*slide - time.delta_secs() / 0.2).max(0.);
        slide_card(Side::Guest, &mut node, &mut visible, *slide);
        return;
    };
    *slide = (*slide + time.delta_secs() / 0.24).min(1.);
    slide_card(Side::Guest, &mut node, &mut visible, *slide);
    let listening = session.guest_time <= 0.;
    **shadow = if listening {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    face.color = if listening {
        Color::srgb(0.67, 0.67, 0.67)
    } else {
        Color::WHITE
    };
    face.texture_atlas = Some(TextureAtlas {
        layout: session.guest_layout.clone(),
        index: if listening {
            0
        } else {
            [0, 1, 2, 1, 0, 2][(time.elapsed_secs() * 8.) as usize % 6]
        },
    });
    if face.image == session.portraits[i] && *last == Some((i, session.guest_line)) {
        return;
    }
    *last = Some((i, session.guest_line));
    face.image = session.portraits[i].clone();
    let (_, _, title, ink) = Side::Guest.colors();
    let mut lines = vec![session.villagers[i].name.to_string()];
    lines.extend(SANS_SMALL.wrap(session.guest_line, 235, 235));
    for (row, mut node, mut image) in &mut rows {
        let Some(line) = lines.get(row.0) else {
            node.display = Display::None;
            continue;
        };
        let bitmap = SANS_SMALL.render(line);
        node.display = Display::Flex;
        node.width = Val::Px(bitmap.width as f32 * 1.45);
        node.height = Val::Px(bitmap.height as f32 * 1.45);
        image.image = images.add(bitmap_image(&color_ink(
            bitmap,
            if row.0 == 0 { title } else { ink },
        )));
    }
}

fn choice_label(index: usize, selected: usize, question: &str) -> String {
    let cursor = if index == selected { ">" } else { " " };
    format!("{cursor} {}  {question}", index + 1)
}

fn color_ink(
    mut bitmap: crate::menu::pixel_font::Bitmap,
    color: Color,
) -> crate::menu::pixel_font::Bitmap {
    let srgb = color.to_srgba();
    let ink = [srgb.red, srgb.green, srgb.blue].map(|c| (c * 255.).round() as u8);
    for pixel in bitmap.rgba.as_chunks_mut::<4>().0 {
        if pixel[0] > 200 {
            pixel[..3].copy_from_slice(&ink);
        } else {
            pixel[3] = 0;
        }
    }
    bitmap
}

fn slide_card(side: Side, node: &mut Node, visibility: &mut Visibility, slide: f32) {
    *visibility = if slide > 0. {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    let offset = Val::Px(18. - 494. * (1. - slide).powi(3));
    (node.left, node.right) = match side {
        Side::Prince => (offset, Val::Auto),
        Side::Guest => (Val::Auto, offset),
    };
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fifty_turkish_letters_take_four_seconds() {
        assert_eq!(reading_time(&"ş".repeat(50)), 4.);
    }

    #[test]
    fn chapter_has_six_villagers_with_distinct_replies() {
        let data = villagers();
        assert_eq!(data.len(), LOCATIONS.len());
        for npc in &data {
            assert_eq!(npc.topics.len(), 2);
            assert_ne!(npc.topics[0].answer, npc.topics[1].answer);
        }
        assert_eq!(data[0].topics[0].question, data[4].topics[1].question);
        assert_ne!(data[0].topics[0].answer, data[4].topics[1].answer);
    }
}
