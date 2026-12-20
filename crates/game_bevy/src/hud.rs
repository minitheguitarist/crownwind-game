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

pub fn spawn_hud(
    mut commands: Commands,
    mut images: ResMut<Assets<Image>>,
    active: Res<crate::saves::ActiveSlot>,
) {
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

    if active.chapter == 2 {
        let bmp = SERIF.render("Bölüm II · Külpınar");
        commands.spawn((
            DespawnOnExit(crate::AppState::InGame),
            ChapterHeading(3.0),
            ImageNode::new(images.add(bitmap_image(&bmp))),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(20.),
                top: Val::Px(18.),
                width: Val::Px(bmp.width as f32 * 2.),
                height: Val::Px(bmp.height as f32 * 2.),
                ..default()
            },
        ));
    }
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
                        (
                            &SANS_SMALL,
                            "Bölüm II başlıyor     Esc   Ana menü",
                            1.0,
                            DIM,
                        ),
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
                    b.spawn((
                        Node {
                            width: Val::Px(200.),
                            height: Val::Px(3.),
                            ..default()
                        },
                        BackgroundColor(DIM.with_alpha(0.25)),
                    ))
                    .with_children(|track| {
                        track.spawn((
                            ChapterLine(0.),
                            Node {
                                width: Val::Percent(0.),
                                height: Val::Percent(100.),
                                ..default()
                            },
                            BackgroundColor(ACCENT),
                        ));
                    });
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

#[derive(Component)]
pub struct ChapterLine(f32);
#[derive(Component)]
pub struct ChapterHeading(f32);

#[allow(clippy::too_many_arguments)]
pub fn advance_chapter(
    time: Res<Time<Real>>,
    keys: Res<ButtonInput<KeyCode>>,
    exit: Res<crate::world::ExitWalk>,
    sim: Res<GameSim>,
    scene: Res<SceneReady>,
    mut active: ResMut<crate::saves::ActiveSlot>,
    mut next: ResMut<NextState<crate::AppState>>,
    mut lines: Query<(&mut ChapterLine, &mut Node)>,
    mut headings: Query<(&mut ChapterHeading, &mut ImageNode)>,
) {
    if !scene.is_ready() || sim.0.is_paused() {
        return;
    }
    for (mut timer, mut img) in &mut headings {
        timer.0 = (timer.0 - time.delta_secs()).max(0.);
        img.color.set_alpha(timer.0.min(1.));
    }
    if !exit.finished || active.chapter != 1 {
        return;
    }
    if keys.just_pressed(KeyCode::Escape) {
        next.set(crate::AppState::MainMenu);
        return;
    }
    if let Ok((mut line, mut node)) = lines.single_mut() {
        line.0 = (line.0 + time.delta_secs()).min(3.);
        node.width = Val::Percent(line.0 / 3. * 100.);
        if line.0 >= 3. {
            active.chapter = 2;
            active.new_game = false;
            next.set(crate::AppState::ChapterChange);
        }
    }
}

#[cfg(test)]
mod transition_tests {
    use super::*;
    use crate::{AppState, saves::ActiveSlot, world::ExitWalk};
    use std::time::Duration;

    fn countdown() -> App {
        let mut app = App::new();
        let mut time = Time::<Real>::default();
        time.advance_by(Duration::from_secs(1));
        app.insert_resource(time)
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<ActiveSlot>()
            .init_resource::<NextState<AppState>>()
            .init_resource::<SceneReady>()
            .insert_resource(ExitWalk { finished: false })
            .insert_resource(GameSim(game_core::Simulation::new(
                game_core::tutorial_level(),
                Default::default(),
            )))
            .add_systems(Update, advance_chapter);
        app.world_mut().resource_mut::<SceneReady>().ready = true;
        app.world_mut().spawn((ChapterLine(0.), Node::default()));
        app.update();
        app.world_mut().resource_mut::<ExitWalk>().finished = true;
        app
    }
    #[test]
    fn countdown_begins_after_exit_and_advances_at_three_seconds() {
        let mut app = countdown();
        app.update();
        app.update();
        assert_eq!(app.world().resource::<ActiveSlot>().chapter, 1);
        app.update();
        assert_eq!(app.world().resource::<ActiveSlot>().chapter, 2);
        assert!(matches!(
            app.world().resource::<NextState<AppState>>(),
            NextState::Pending(AppState::ChapterChange)
        ));
    }
    #[test]
    fn escape_wins_on_the_last_countdown_frame() {
        let mut app = countdown();
        app.update();
        app.update();
        app.world_mut()
            .resource_mut::<ButtonInput<KeyCode>>()
            .press(KeyCode::Escape);
        app.update();
        assert!(matches!(
            app.world().resource::<NextState<AppState>>(),
            NextState::Pending(AppState::MainMenu)
        ));
    }
}
