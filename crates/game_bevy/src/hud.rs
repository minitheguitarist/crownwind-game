//! Loading, transient effects and chapter completion HUD.
use bevy::prelude::*;
use game_core as gc;

use crate::GameSim;
use crate::effects::{BestTime, FLASH_DURATION, ScreenFlash, Toast};
use crate::readiness::SceneReady;

const TEXT: Color = Color::srgb(0.95, 0.93, 0.88);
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
pub struct VictoryText;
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

/// Victory panel hint. HUD labels use Bevy's default font, which only has
/// ASCII glyphs (like the rest of this English HUD).
pub const VICTORY_HINT: &str = "R  Play again      Esc  Menu";

pub fn spawn_hud(mut commands: Commands) {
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
            full_screen(AlignItems::FlexStart, UiRect::top(Val::Px(110.0))),
            Visibility::Hidden,
        ))
        .with_children(|p| {
            p.spawn((panel_box(), BackgroundColor(PANEL)))
                .with_children(|b| {
                    b.spawn(label("Course complete!", 28.0, ACCENT));
                    b.spawn((VictoryText, label("", 18.0, TEXT)));
                    b.spawn(label(VICTORY_HINT, 15.0, DIM));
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

pub fn format_time(seconds: f32) -> String {
    let total_cs = (seconds.max(0.0) * 100.0).round() as u32;
    let m = total_cs / 6000;
    let s = (total_cs / 100) % 60;
    let cs = total_cs % 100;
    format!("{m}:{s:02}.{cs:02}")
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

type Others<'w, 's> = (
    Query<
        'w,
        's,
        (&'static mut Text, &'static mut TextColor),
        (With<ToastText>, Without<VictoryText>),
    >,
    Query<'w, 's, &'static mut Text, (With<VictoryText>, Without<ToastText>)>,
);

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
    best: Res<BestTime>,
    mut others: ParamSet<Others>,
    mut panels: Panels,
    mut overlay: Query<&mut BackgroundColor, With<FlashOverlay>>,
) {
    let s = &sim.0;
    if let Ok((mut text, mut color)) = others.p0().single_mut() {
        let want = if toast.remaining > 0.0 {
            toast.text.clone()
        } else {
            String::new()
        };
        set_text(&mut text, want);
        color.0.set_alpha((toast.remaining / 0.5).clamp(0.0, 1.0));
    }
    if let Ok(mut text) = others.p1().single_mut() {
        let best = best.0.map_or_else(|| "-".to_string(), format_time);
        set_text(
            &mut text,
            format!(
                "Time {}    Best {}    Deaths {}",
                format_time(s.elapsed),
                best,
                s.deaths
            ),
        );
    }

    let ready = scene.is_ready();
    for (mut vis, victory, loading) in &mut panels {
        let show = (victory && s.phase == gc::Phase::Completed) || (loading && !ready);
        set_vis(&mut vis, show);
    }

    if let Ok(mut bg) = overlay.single_mut() {
        let a = 0.45 * (flash.remaining / FLASH_DURATION).clamp(0.0, 1.0);
        bg.0 = Color::srgba(0.60, 0.16, 0.24, a);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn time_format() {
        assert_eq!(format_time(0.0), "0:00.00");
        assert_eq!(format_time(61.234), "1:01.23");
        assert_eq!(format_time(9.999), "0:10.00");
        assert_eq!(format_time(76.55), "1:16.55");
    }
}

#[cfg(test)]
mod font_tests {
    use super::*;

    #[test]
    fn default_font_labels_are_ascii() {
        for t in [VICTORY_HINT, "Course complete!", "Loading Windwood..."] {
            assert!(t.is_ascii(), "{t:?} needs glyphs the HUD font lacks");
        }
    }
}
