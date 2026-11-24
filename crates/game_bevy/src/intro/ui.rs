//! Intro UI: black overlay, subtitles, skip hint and the title card.

use bevy::prelude::*;

use super::model::{IntroModel, Phase};
use super::script::{CHAPTER1, Speaker, TITLE_CARD};
use super::{IntroCamera, IntroFrame, IntroGate};
use crate::AppState;
use crate::menu::font_data::{SANS_SMALL, SERIF};
use crate::menu::pixel_font::{Bitmap, PixelFont};
use crate::menu::ui::bitmap_image;
use crate::settings::Settings;

const GOLD: Color = Color::srgb(0.97, 0.81, 0.48);
const TITLE_GOLD: Color = Color::srgb(0.86, 0.71, 0.45);
const INK: Color = Color::srgb(0.97, 0.95, 0.90);
const NARRATOR: Color = Color::srgb(0.93, 0.88, 0.76);
const CREAM: Color = Color::srgb(0.95, 0.88, 0.72);
const SOFT: Color = Color::srgb(0.85, 0.84, 0.80);
const GRAY: Color = Color::srgb(0.62, 0.62, 0.64);
const DIM: Color = Color::srgba(0.75, 0.75, 0.75, 0.8);
const STRIP: Color = Color::srgba(0.0, 0.0, 0.0, 0.45);
const KEY_BORDER: Color = Color::srgba(0.85, 0.68, 0.40, 0.75);
const KEY_FILL: Color = Color::srgba(0.0, 0.0, 0.0, 0.35);
const RULE: Color = Color::srgba(0.86, 0.71, 0.45, 0.35);

/// Subtitle text width in 640×360 UI units (70% of the screen).
pub const SUBTITLE_W: u32 = 448;

/// Gold line, diamonds and a crown above the title (≈ the reference card).
pub fn title_ornament() -> Bitmap {
    const W: i32 = 221;
    const H: i32 = 23;
    const GOLD: [u8; 4] = [214, 178, 104, 255];
    let mut rgba = vec![0u8; (W * H * 4) as usize];
    let mut dot = |x: i32, y: i32| {
        // Mirror every pixel so the ornament is exactly symmetric.
        for x in [x, W - 1 - x] {
            if (0..W).contains(&x) && (0..H).contains(&y) {
                let i = ((y * W + x) * 4) as usize;
                rgba[i..i + 4].copy_from_slice(&GOLD);
            }
        }
    };
    let line = |dot: &mut dyn FnMut(i32, i32), (x0, y0): (i32, i32), (x1, y1): (i32, i32)| {
        let n = (x1 - x0).abs().max((y1 - y0).abs()).max(1);
        for i in 0..=n {
            dot(x0 + (x1 - x0) * i / n, y0 + (y1 - y0) * i / n);
        }
    };
    // Side rules with a diamond at each end (left half; mirrored).
    line(&mut dot, (4, 15), (84, 15));
    for (cx, r) in [(2i32, 2i32), (86, 2)] {
        for dy in -r..=r {
            for dx in -r..=r {
                if dx.abs() + dy.abs() <= r {
                    dot(cx + dx, 15 + dy);
                }
            }
        }
    }
    // Crown outline: base, outer posts and three peaks (left half).
    line(&mut dot, (94, 20), (110, 20));
    line(&mut dot, (94, 22), (110, 22));
    line(&mut dot, (94, 20), (94, 8));
    line(&mut dot, (94, 8), (102, 14));
    line(&mut dot, (102, 14), (110, 2));
    Bitmap {
        width: W as u32,
        height: H as u32,
        rgba,
    }
}

/// Which fade an intro UI part follows.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FadeGroup {
    Subtitle,
    Hint,
    Title,
}

/// A UI part whose color is `base` × its group's alpha.
#[derive(Component)]
pub struct Fade {
    pub group: FadeGroup,
    pub base: Color,
}

#[derive(Component)]
pub struct BlackOverlay;

#[derive(Component)]
pub struct SubtitleBox;

/// The "Space" key outline in the skip hint.
#[derive(Component)]
pub struct KeyCap;

fn text(images: &mut Assets<Image>, font: &PixelFont, text: &str) -> (ImageNode, Node) {
    let bmp = font.render(text);
    let node = Node {
        width: Val::Px(bmp.width as f32),
        height: Val::Px(bmp.height as f32),
        ..default()
    };
    (
        ImageNode {
            color: Color::NONE,
            ..ImageNode::new(images.add(bitmap_image(&bmp)))
        },
        node,
    )
}

fn faded(group: FadeGroup, base: Color) -> Fade {
    Fade { group, base }
}

pub fn spawn_intro_ui(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    camera: Query<Entity, With<IntroCamera>>,
) {
    let Ok(cam) = camera.single() else {
        error!("intro camera missing");
        return;
    };
    let full = || Node {
        position_type: PositionType::Absolute,
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        ..default()
    };
    let root = commands
        .spawn((DespawnOnExit(AppState::Intro), UiTargetCamera(cam), full()))
        .id();

    // Subtitles (under the black overlay, so fades cover them too).
    let lane = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                right: Val::Px(0.0),
                bottom: Val::Px(26.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(55),
            ChildOf(root),
        ))
        .id();
    commands.spawn((
        SubtitleBox,
        Node {
            flex_direction: FlexDirection::Column,
            align_items: AlignItems::Center,
            row_gap: Val::Px(2.0),
            padding: UiRect::axes(Val::Px(6.0), Val::Px(4.0)),
            ..default()
        },
        BackgroundColor(Color::NONE),
        faded(FadeGroup::Subtitle, STRIP),
        ChildOf(lane),
    ));

    commands.spawn((
        BlackOverlay,
        full(),
        BackgroundColor(Color::BLACK),
        GlobalZIndex(60),
        ChildOf(root),
    ));

    // "Space  Hikâyeyi geç", bottom right.
    let hint = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                right: Val::Px(16.0),
                bottom: Val::Px(14.0),
                align_items: AlignItems::Center,
                column_gap: Val::Px(5.0),
                ..default()
            },
            GlobalZIndex(65),
            ChildOf(root),
        ))
        .id();
    let key = commands
        .spawn((
            Node {
                border: UiRect::all(Val::Px(1.0)),
                padding: UiRect::new(Val::Px(4.0), Val::Px(3.0), Val::Px(2.0), Val::Px(1.0)),
                ..default()
            },
            BackgroundColor(Color::NONE),
            BorderColor::all(Color::NONE),
            faded(FadeGroup::Hint, KEY_FILL),
            KeyCap,
            ChildOf(hint),
        ))
        .id();
    let (img, node) = text(&mut images, &SANS_SMALL, "Space");
    commands.spawn((img, node, faded(FadeGroup::Hint, INK), ChildOf(key)));
    let (img, node) = text(&mut images, &SANS_SMALL, "Hikâyeyi geç");
    commands.spawn((img, node, faded(FadeGroup::Hint, INK), ChildOf(hint)));

    // Title card (above the overlay, on black).
    let card = commands
        .spawn((
            Node {
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..full()
            },
            GlobalZIndex(70),
            ChildOf(root),
        ))
        .id();
    let margin = |px: f32| UiRect::bottom(Val::Px(px));
    let ornament = images.add(bitmap_image(&title_ornament()));
    let o = title_ornament();
    commands.spawn((
        ImageNode {
            color: Color::NONE,
            ..ImageNode::new(ornament)
        },
        Node {
            width: Val::Px(o.width as f32),
            height: Val::Px(o.height as f32),
            margin: margin(10.0),
            ..default()
        },
        faded(FadeGroup::Title, Color::WHITE),
        ChildOf(card),
    ));
    let parts: [(&PixelFont, &str, Color, f32); 6] = [
        (&SERIF, TITLE_CARD[0], TITLE_GOLD, 10.0),
        (&SANS_SMALL, "", RULE, 12.0), // divider placeholder (drawn below)
        (&SANS_SMALL, TITLE_CARD[1], SOFT, 6.0),
        (&SERIF, TITLE_CARD[2], CREAM, 6.0),
        (&SANS_SMALL, TITLE_CARD[3], GRAY, 22.0),
        (&SANS_SMALL, TITLE_CARD[4], DIM, 0.0),
    ];
    for (font, label, color, below) in parts {
        if label.is_empty() {
            commands.spawn((
                Node {
                    width: Val::Px(300.0),
                    height: Val::Px(1.0),
                    margin: margin(below),
                    ..default()
                },
                BackgroundColor(Color::NONE),
                faded(FadeGroup::Title, color),
                ChildOf(card),
            ));
            continue;
        }
        let (img, mut node) = text(&mut images, font, label);
        node.margin = margin(below);
        commands.spawn((img, node, faded(FadeGroup::Title, color), ChildOf(card)));
    }
}

/// Black overlay: the story's own fades, the skip fade, black behind the card.
pub fn update_overlay(
    model: Res<IntroModel>,
    frame: Res<IntroFrame>,
    gate: Res<IntroGate>,
    mut overlay: Query<&mut BackgroundColor, With<BlackOverlay>>,
) {
    let a = match model.phase {
        Phase::Story if gate.open => frame.0.black,
        Phase::Story => 1.0,
        Phase::SkipFade => model.skip_black(),
        Phase::TitleCard | Phase::Done => 1.0,
    };
    for mut bg in &mut overlay {
        let c = Color::srgba(0.0, 0.0, 0.0, a);
        if bg.0 != c {
            bg.0 = c;
        }
    }
}

/// The subtitle line on screen, as `(shot, line)`.
fn current_line(
    model: &IntroModel,
    frame: &IntroFrame,
    settings: &Settings,
) -> Option<(usize, usize)> {
    (settings.subtitles && model.phase == Phase::Story)
        .then_some(frame.0.subtitle)
        .flatten()
        .map(|(s, l, _)| (s, l))
}

/// Rebuild the subtitle rows when the line changes.
pub fn update_subtitle(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    model: Res<IntroModel>,
    frame: Res<IntroFrame>,
    settings: Res<Settings>,
    boxes: Query<Entity, With<SubtitleBox>>,
    mut shown: Local<Option<(usize, usize)>>,
) {
    let line = current_line(&model, &frame, &settings);
    if line == *shown {
        return;
    }
    *shown = line;
    let Ok(bx) = boxes.single() else {
        return;
    };
    commands.entity(bx).despawn_related::<Children>();
    let Some((s, l)) = line else {
        return;
    };
    let entry = &CHAPTER1[s].lines[l];
    let name = entry.speaker.name().map(|n| format!("{n}:"));
    let name_w = name.as_deref().map_or(0, |n| SANS_SMALL.measure(n) + 4);
    let body = if entry.speaker == Speaker::Narrator {
        NARRATOR
    } else {
        INK
    };
    for (i, row_text) in SANS_SMALL
        .wrap(entry.text, SUBTITLE_W - name_w, SUBTITLE_W)
        .iter()
        .enumerate()
    {
        let row = commands
            .spawn((
                Node {
                    column_gap: Val::Px(4.0),
                    ..default()
                },
                ChildOf(bx),
            ))
            .id();
        if let (0, Some(name)) = (i, &name) {
            let (img, node) = text(&mut images, &SANS_SMALL, name);
            commands.spawn((img, node, faded(FadeGroup::Subtitle, GOLD), ChildOf(row)));
        }
        let (img, node) = text(&mut images, &SANS_SMALL, row_text);
        commands.spawn((img, node, faded(FadeGroup::Subtitle, body), ChildOf(row)));
    }
}

type FadeTargets<'w, 's> = (
    Query<'w, 's, (&'static Fade, &'static mut ImageNode)>,
    // Every UI node carries a BackgroundColor/BorderColor: only paint them
    // on the non-text parts (strip, divider, key cap).
    Query<
        'w,
        's,
        (&'static Fade, &'static mut BackgroundColor),
        (Without<BlackOverlay>, Without<ImageNode>),
    >,
    Query<'w, 's, (&'static Fade, &'static mut BorderColor), With<KeyCap>>,
);

/// Apply each fade group's alpha to its parts.
pub fn apply_fades(
    model: Res<IntroModel>,
    frame: Res<IntroFrame>,
    settings: Res<Settings>,
    (mut imgs, mut bgs, mut borders): FadeTargets,
) {
    let subtitle = if current_line(&model, &frame, &settings).is_some() {
        frame.0.subtitle.map_or(0.0, |s| s.2)
    } else {
        0.0
    };
    let alpha = |g: FadeGroup| match g {
        FadeGroup::Subtitle => subtitle,
        FadeGroup::Hint => model.hint_alpha(),
        FadeGroup::Title => model.title_alpha(),
    };
    let tint = |f: &Fade| f.base.with_alpha(f.base.alpha() * alpha(f.group));
    for (f, mut img) in &mut imgs {
        let c = tint(f);
        if img.color != c {
            img.color = c;
        }
    }
    for (f, mut bg) in &mut bgs {
        let c = tint(f);
        if bg.0 != c {
            bg.0 = c;
        }
    }
    for (f, mut border) in &mut borders {
        // The key cap's border uses the gold trim, its fill the fade base.
        let c = KEY_BORDER.with_alpha(KEY_BORDER.alpha() * alpha(f.group));
        *border = BorderColor::all(c);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ornament_is_symmetric_and_gold() {
        let b = title_ornament();
        assert!(b.width > 150 && b.height >= 16);
        let mut ink = 0;
        for y in 0..b.height {
            for x in 0..b.width {
                assert_eq!(b.pixel(x, y), b.pixel(b.width - 1 - x, y), "({x},{y})");
                if b.pixel(x, y)[3] > 0 {
                    ink += 1;
                }
            }
        }
        assert!(ink > 100);
    }
}
