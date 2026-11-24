//! Pause menu UI: dimmed game, diagonal-edged panel sliding in from the left.
//!
//! The game HUD's `UiScale` maps 540 UI units to the view height; the menu art
//! grid is 640×360, so one grid pixel is `U` = 1.5 UI units here (always an
//! integer number of screen pixels, so the pixel font stays crisp).

use bevy::picking::events::{PointerClick, PointerOver};
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;

use super::model::{HINT, PauseItem, PauseModel, PauseScreen, TITLE, WARNING};
use super::{LeaveFade, PauseClick};
use crate::menu::font_data::{SANS_SMALL, SERIF};
use crate::menu::model::SettingsItem;
use crate::menu::pixel_font::{Bitmap, PixelFont};
use crate::menu::ui::{
    BUTTON_H, BUTTON_W, GLASS, GLASS_ACTIVE, INK, INK_ACTIVE, INK_HINT, TRIM, TRIM_ACTIVE,
    bitmap_image, diamond,
};
use crate::settings::Settings;

const GOLD_TITLE: Color = Color::srgb(0.97, 0.81, 0.48);
const WARN: Color = Color::srgba(0.86, 0.62, 0.52, 0.95);

#[derive(Component)]
pub struct PauseRoot;
#[derive(Component)]
pub struct PauseDim;
#[derive(Component)]
pub struct PausePanel;
#[derive(Component)]
pub struct PauseLeaveOverlay;
#[derive(Component)]
pub struct PauseWarning;
/// Button `index` on `screen`.
#[derive(Component, Clone, Copy)]
pub struct PauseButton {
    pub screen: PauseScreen,
    pub index: usize,
}
#[derive(Component)]
pub struct PauseLabel(pub PauseButton);
#[derive(Component)]
pub struct PauseMarker(pub PauseButton);
/// Container of one screen's buttons.
#[derive(Component)]
pub struct PauseGroup(pub PauseScreen);

fn px(v: f32) -> Val {
    Val::Px(v * U)
}

fn text_node(
    images: &mut Assets<Image>,
    font: &PixelFont,
    text: &str,
    color: Color,
) -> (ImageNode, Node) {
    let bmp = font.render(text);
    let node = Node {
        width: px(bmp.width as f32),
        height: px(bmp.height as f32),
        ..default()
    };
    (
        ImageNode {
            color,
            ..ImageNode::new(images.add(bitmap_image(&bmp)))
        },
        node,
    )
}

/// UI units per 640×360 grid pixel in the game's UI scale.
pub const U: f32 = 1.5;
/// Panel width at the top and bottom (grid pixels) and its height.
pub const PANEL_TOP_W: u32 = 280;
pub const PANEL_BOTTOM_W: u32 = 230;
pub const PANEL_H: u32 = 360;

/// Dark glass panel whose right edge slants from `width_top` (top row) to
/// `width_bottom` (bottom row), with a 1-px gold line along the slant.
pub fn diagonal_panel(width_top: u32, width_bottom: u32, height: u32) -> Bitmap {
    const FILL: [u8; 4] = [14, 19, 36, 244];
    const EDGE: [u8; 4] = [214, 172, 98, 255];
    const SHEEN: [u8; 4] = [26, 34, 60, 244];
    let w = width_top;
    let mut rgba = vec![0u8; (w * height * 4) as usize];
    for y in 0..height {
        let t = y as f32 / (height.max(2) - 1) as f32;
        let edge = (width_top as f32 + (width_bottom as f32 - width_top as f32) * t).round() as u32;
        let edge = edge.clamp(1, w);
        for x in 0..edge {
            let c = if x + 1 == edge {
                EDGE
            } else if x + 8 >= edge {
                SHEEN
            } else {
                FILL
            };
            let i = ((y * w + x) * 4) as usize;
            rgba[i..i + 4].copy_from_slice(&c);
        }
    }
    Bitmap {
        width: w,
        height,
        rgba,
    }
}

fn label_of(button: PauseButton, settings: &Settings) -> &'static str {
    match button.screen {
        PauseScreen::Main => PauseItem::ALL[button.index].label(),
        PauseScreen::Settings => SettingsItem::ALL[button.index].label(settings),
    }
}

fn spawn_button(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    marker: &Handle<Image>,
    parent: Entity,
    button: PauseButton,
    settings: &Settings,
) {
    let entity = commands
        .spawn((
            button,
            Node {
                width: px(BUTTON_W),
                height: px(BUTTON_H),
                padding: UiRect::axes(px(10.0), Val::Px(0.0)),
                border: UiRect::all(px(1.0)),
                align_items: AlignItems::Center,
                ..default()
            },
            BackgroundColor(GLASS),
            BorderColor::all(TRIM),
            ChildOf(parent),
        ))
        .observe(
            move |_over: On<PointerOver>, mut model: ResMut<PauseModel>| {
                if model.screen == button.screen && !model.leaving {
                    match button.screen {
                        PauseScreen::Main => model.selected = button.index,
                        PauseScreen::Settings => model.settings_selected = button.index,
                    }
                }
            },
        )
        .observe(
            move |click: On<PointerClick>,
                  model: Res<PauseModel>,
                  mut pending: ResMut<PauseClick>| {
                if click.button == PointerButton::Primary
                    && model.open
                    && model.screen == button.screen
                {
                    pending.0 = Some(button.index);
                }
            },
        )
        .id();
    commands.spawn((
        PauseMarker(button),
        ImageNode::new(marker.clone()),
        Node {
            position_type: PositionType::Absolute,
            left: px(-11.0),
            top: px(((BUTTON_H - 2.0 - 5.0) / 2.0).floor()),
            width: px(5.0),
            height: px(5.0),
            ..default()
        },
        Visibility::Hidden,
        Pickable::IGNORE,
        ChildOf(entity),
    ));
    let (img, node) = text_node(images, &SERIF, label_of(button, settings), INK);
    commands.spawn((
        PauseLabel(button),
        img,
        node,
        Pickable::IGNORE,
        ChildOf(entity),
    ));
}

pub fn spawn_pause_ui(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    settings: Res<Settings>,
) {
    let root = commands
        .spawn((
            PauseRoot,
            DespawnOnExit(crate::AppState::InGame),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            GlobalZIndex(80),
            Visibility::Hidden,
        ))
        .id();
    commands.spawn((
        PauseDim,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(Color::NONE),
        ChildOf(root),
    ));
    let panel_img = images.add(bitmap_image(&diagonal_panel(
        PANEL_TOP_W,
        PANEL_BOTTOM_W,
        PANEL_H,
    )));
    let panel = commands
        .spawn((
            PausePanel,
            ImageNode::new(panel_img),
            Node {
                position_type: PositionType::Absolute,
                left: px(-(PANEL_TOP_W as f32)),
                top: Val::Px(0.0),
                width: px(PANEL_TOP_W as f32),
                height: Val::Percent(100.0),
                ..default()
            },
            ChildOf(root),
        ))
        .id();
    let column = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: px(24.0),
                top: px(62.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(panel),
        ))
        .id();
    let (img, mut node) = text_node(&mut images, &SERIF, TITLE, GOLD_TITLE);
    node.margin = UiRect::bottom(px(18.0));
    commands.spawn((img, node, Pickable::IGNORE, ChildOf(column)));
    let marker = images.add(bitmap_image(&diamond()));
    for (screen, count) in [
        (PauseScreen::Main, PauseItem::ALL.len()),
        (PauseScreen::Settings, SettingsItem::ALL.len()),
    ] {
        let group = commands
            .spawn((
                PauseGroup(screen),
                Node {
                    flex_direction: FlexDirection::Column,
                    row_gap: px(8.0),
                    margin: UiRect::left(px(14.0)),
                    display: if screen == PauseScreen::Main {
                        Display::Flex
                    } else {
                        Display::None
                    },
                    ..default()
                },
                Pickable::IGNORE,
                ChildOf(column),
            ))
            .id();
        for index in 0..count {
            spawn_button(
                &mut commands,
                &mut images,
                &marker,
                group,
                PauseButton { screen, index },
                &settings,
            );
        }
    }
    let (img, mut node) = text_node(&mut images, &SANS_SMALL, WARNING, WARN);
    node.margin = UiRect::new(px(16.0), Val::Px(0.0), px(9.0), Val::Px(0.0));
    commands.spawn((
        PauseWarning,
        img,
        node,
        Visibility::Hidden,
        Pickable::IGNORE,
        ChildOf(column),
    ));
    let (img, mut node) = text_node(&mut images, &SANS_SMALL, HINT, INK_HINT);
    node.position_type = PositionType::Absolute;
    node.left = px(24.0);
    node.bottom = px(18.0);
    commands.spawn((img, node, Pickable::IGNORE, ChildOf(panel)));
    commands.spawn((
        PauseLeaveOverlay,
        DespawnOnExit(crate::AppState::InGame),
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(Color::NONE),
        GlobalZIndex(90),
        Pickable::IGNORE,
    ));
}

type ButtonQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static PauseButton,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
    ),
    Without<PauseDim>,
>;

/// Apply the model to the UI: slide, dim, screen, highlight, labels.
// Disjoint UI queries need explicit filters; aliasing each would not help.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn pause_ui_refresh(
    model: Res<PauseModel>,
    leave: Res<LeaveFade>,
    settings: Res<Settings>,
    mut images: ResMut<Assets<Image>>,
    mut root: Query<
        &mut Visibility,
        (With<PauseRoot>, Without<PauseMarker>, Without<PauseWarning>),
    >,
    mut dim: Query<&mut BackgroundColor, (With<PauseDim>, Without<PauseLeaveOverlay>)>,
    mut leave_overlay: Query<
        &mut BackgroundColor,
        (
            With<PauseLeaveOverlay>,
            Without<PauseDim>,
            Without<PauseButton>,
        ),
    >,
    mut panel: Query<&mut Node, (With<PausePanel>, Without<PauseGroup>, Without<PauseLabel>)>,
    mut groups: Query<(&PauseGroup, &mut Node), (Without<PausePanel>, Without<PauseLabel>)>,
    mut buttons: ButtonQ,
    mut labels: Query<
        (&PauseLabel, &mut ImageNode, &mut Node),
        (Without<PausePanel>, Without<PauseGroup>),
    >,
    mut markers: Query<
        (&PauseMarker, &mut Visibility),
        (Without<PauseRoot>, Without<PauseWarning>),
    >,
    mut warning: Query<
        &mut Visibility,
        (With<PauseWarning>, Without<PauseRoot>, Without<PauseMarker>),
    >,
) {
    let fade = leave
        .0
        .map_or(0.0, |t| (t / crate::menu::FADE_OUT).min(1.0));
    for mut bg in &mut leave_overlay {
        let c = Color::srgba(0.0, 0.0, 0.0, fade);
        if bg.0 != c {
            bg.0 = c;
        }
    }
    let shown = model.slide > 0.0 || model.open;
    for mut vis in &mut root {
        vis.set_if_neq(if shown {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    if !shown {
        return;
    }
    for mut bg in &mut dim {
        let c = Color::srgba(0.0, 0.0, 0.0, model.dim_alpha());
        if bg.0 != c {
            bg.0 = c;
        }
    }
    let left = Val::Px(model.panel_offset(PANEL_TOP_W as f32 * U));
    for mut node in &mut panel {
        if node.left != left {
            node.left = left;
        }
    }
    for (g, mut node) in &mut groups {
        let d = if g.0 == model.screen {
            Display::Flex
        } else {
            Display::None
        };
        if node.display != d {
            node.display = d;
        }
    }
    let selected = |b: &PauseButton| {
        b.screen == model.screen
            && b.index
                == match b.screen {
                    PauseScreen::Main => model.selected,
                    PauseScreen::Settings => model.settings_selected,
                }
    };
    for (b, mut bg, mut border) in &mut buttons {
        let (g, t) = if selected(b) {
            (GLASS_ACTIVE, TRIM_ACTIVE)
        } else {
            (GLASS, TRIM)
        };
        if bg.0 != g {
            bg.0 = g;
            *border = BorderColor::all(t);
        }
    }
    for (m, mut vis) in &mut markers {
        vis.set_if_neq(if selected(&m.0) {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for (l, mut img, mut node) in &mut labels {
        if settings.is_changed() && l.0.screen == PauseScreen::Settings {
            let bmp = SERIF.render(label_of(l.0, &settings));
            node.width = px(bmp.width as f32);
            node.height = px(bmp.height as f32);
            img.image = images.add(bitmap_image(&bmp));
        }
        let c = if selected(&l.0) { INK_ACTIVE } else { INK };
        if img.color != c {
            img.color = c;
        }
    }
    for mut vis in &mut warning {
        vis.set_if_neq(if model.shows_progress_warning() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagonal_panel_shape() {
        let b = diagonal_panel(PANEL_TOP_W, PANEL_BOTTOM_W, PANEL_H);
        assert_eq!((b.width, b.height), (PANEL_TOP_W, PANEL_H));
        let a = |x, y| b.pixel(x, y)[3];
        let (top, bottom) = (PANEL_TOP_W, PANEL_BOTTOM_W);
        assert!(a(0, 0) > 0 && a(top - 1, 0) > 0);
        assert!(a(0, PANEL_H - 1) > 0 && a(bottom - 1, PANEL_H - 1) > 0);
        assert_eq!(a(bottom + 5, PANEL_H - 1), 0);
        assert_eq!(a(top - 1, PANEL_H / 2), 0);
        // Buttons (left 24 + 14, width BUTTON_W) stay inside the slant.
        let button_end = (24.0 + 14.0 + BUTTON_W) as u32;
        assert!(a(button_end, PANEL_H * 2 / 3) > 0);
        // Gold edge: the last opaque pixel of a row is warm (red > blue).
        for y in [0, PANEL_H / 2, PANEL_H - 1] {
            let x = (0..PANEL_TOP_W).rev().find(|&x| a(x, y) > 0).unwrap();
            let p = b.pixel(x, y);
            assert!(p[0] > p[2] + 40, "row {y}: {p:?}");
        }
    }
}
