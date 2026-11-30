//! Loading, transient effects and chapter completion HUD.
use crate::menu::{
    font_data::{SANS_SMALL, SERIF},
    ui::bitmap_image,
};
use bevy::prelude::*;

use crate::GameSim;
use crate::effects::{BestTime, FLASH_DURATION, ScreenFlash, Toast};
use crate::readiness::SceneReady;

const DIM: Color = Color::srgb(0.80, 0.82, 0.86);
const ACCENT: Color = Color::srgb_u8(0xD8, 0xAC, 0x66);
const GOOD: Color = Color::srgb_u8(0xF2, 0xC8, 0xA0);
const PANEL: Color = Color::srgba(0.09, 0.07, 0.12, 0.82);
#[derive(Component)]
pub struct ToastText;
#[derive(Component)]
pub struct FlashOverlay;
#[derive(Component)]
pub struct VictoryPanel;

#[derive(Component)]
pub struct LoadingPanel;
fn label(text: impl Into<String>, size: f32, color: Color) -> impl Bundle {
    (
        Text::new(text),
        TextFont::from_font_size(size),
        TextColor(color),
    )
}

/// Full-screen layout container. Note: percentage padding resolves against
/// the parent's *width* (CSS rules), so offsets here are in pixels.
fn full_screen(align: AlignItems, padding: UiRect) -> Node {
    Node {
        position_type: PositionType::Absolute,
        width: Val::Percent(100.0),
        height: Val::Percent(100.0),
        justify_content: JustifyContent::Center,
        align_items: align,
        padding,
        ..default()
    }
}

fn panel_box() -> Node {
    Node {
        flex_direction: FlexDirection::Column,
        align_items: AlignItems::Center,
        padding: UiRect::axes(Val::Px(28.0), Val::Px(16.0)),
        row_gap: Val::Px(8.0),
        border_radius: BorderRadius::all(Val::Px(4.0)),
        ..default()
    }
}

pub fn spawn_hud(mut commands: Commands, mut images: ResMut<Assets<Image>>) {
    commands.insert_resource(crate::world::ExitWalk::default());
    commands.insert_resource(Toast::default());
    commands.insert_resource(ScreenFlash::default());
    commands.insert_resource(BestTime::default());

    // Death flash (full screen, behind everything else).
    commands.spawn((
        DespawnOnExit(crate::AppState::InGame),
        FlashOverlay,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(Color::NONE),
    ));

    // Toast (upper middle).
    commands
        .spawn((
            DespawnOnExit(crate::AppState::InGame),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                top: Val::Px(60.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
        ))
        .with_children(|p| {
            p.spawn((ToastText, label("", 20.0, GOOD)));
        });

    // Victory panel.
    commands
        .spawn((
            DespawnOnExit(crate::AppState::InGame),
            VictoryPanel,
            full_screen(AlignItems::Center, UiRect::ZERO),
            BackgroundColor(Color::srgba(0.045, 0.04, 0.075, 0.85)),
            Visibility::Hidden,
        ))
        .with_children(|p| {
            p.spawn((panel_box(), BackgroundColor(PANEL)))
                .with_children(|b| {
                    for (font, words, scale, tint) in [
                        (&SANS_SMALL, "WINDWOOD", 1.2, ACCENT),
                        (&SERIF, "Bölüm I tamamlandı", 2.0, Color::WHITE),
                        (&SANS_SMALL, "R   Yeniden oyna      Esc   Menü", 1.0, DIM),
                    ] {
                        let bmp = font.render(words);
                        b.spawn((
                            ImageNode {
                                color: tint,
                                ..ImageNode::new(images.add(bitmap_image(&bmp)))
                            },
                            Node {
                                width: Val::Px(bmp.width as f32 * scale),
                                height: Val::Px(bmp.height as f32 * scale),
                                ..default()
                            },
                        ));
                    }
                });
        });

    // Loading notice, until the scene can actually be drawn.
    commands
        .spawn((
            LoadingPanel,
            DespawnOnExit(crate::AppState::InGame),
            full_screen(AlignItems::Center, UiRect::ZERO),
        ))
        .with_children(|p| {
            p.spawn(label("Loading Windwood...", 18.0, DIM));
        });
}

fn set_text(text: &mut Text, value: String) {
    if text.0 != value {
        text.0 = value;
    }
}

fn set_vis(vis: &mut Visibility, show: bool) {
    let want = if show {
        Visibility::Inherited
    } else {
        Visibility::Hidden
    };
    if *vis != want {
        *vis = want;
    }
}

type Panels<'w, 's> = Query<
    'w,
    's,
    (
        &'static mut Visibility,
        Has<VictoryPanel>,
        Has<LoadingPanel>,
    ),
    Or<(With<VictoryPanel>, With<LoadingPanel>)>,
>;

#[allow(clippy::too_many_arguments)]
pub fn update_hud(
    sim: Res<GameSim>,
    scene: Res<SceneReady>,
    toast: Res<Toast>,
    flash: Res<ScreenFlash>,
    exit: Res<crate::world::ExitWalk>,
    mut texts: Query<(&mut Text, &mut TextColor), With<ToastText>>,
    mut panels: Panels,
    mut overlay: Query<&mut BackgroundColor, With<FlashOverlay>>,
) {
    if let Ok((mut text, mut color)) = texts.single_mut() {
        let want = if toast.remaining > 0.0 {
            toast.text.clone()
        } else {
            String::new()
        };
        set_text(&mut text, want);
        color.0.set_alpha((toast.remaining / 0.5).clamp(0.0, 1.0));
    }
    let ready = scene.is_ready();
    for (mut vis, victory, loading) in &mut panels {
        let show = (victory && exit.finished && !sim.0.is_paused()) || (loading && !ready);
        set_vis(&mut vis, show);
    }

    if let Ok(mut bg) = overlay.single_mut() {
        let a = 0.45 * (flash.remaining / FLASH_DURATION).clamp(0.0, 1.0);
        bg.0 = Color::srgba(0.60, 0.16, 0.24, a);
    }
}
