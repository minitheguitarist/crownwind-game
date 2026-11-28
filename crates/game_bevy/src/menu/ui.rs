//! Menu UI: logo, three translucent buttons, hint lines, fade overlay.
//!
//! Laid out in the menu camera's 640×360 viewport with one UI unit = one
//! render pixel (see `fit_menu_view`), so the bitmap labels and the logo
//! land on the same pixel grid as the scene. Buttons are real UI nodes:
//! hover selects, click / Enter activates — disabled entries never do.

use bevy::asset::RenderAssetUsages;
use bevy::picking::events::{PointerClick, PointerOver};
use bevy::picking::pointer::PointerButton;
use bevy::prelude::*;
use bevy::render::render_resource::{Extent3d, TextureDimension, TextureFormat};

use super::camp_layout::LOGO_SIZE;
use super::font_data::{SANS_SMALL, SERIF};
use super::model::{MenuAction, MenuItem, MenuModel, MenuScreen, SettingsAction, SettingsItem};
use super::pixel_font::{Bitmap, PixelFont};
use super::{AppState, FadeOverlay, MenuArt, MenuCamera, MenuTransition};
use crate::settings::{Settings, SettingsStore};

pub(crate) const BUTTON_W: f32 = 188.0;
pub(crate) const BUTTON_H: f32 = 26.0;

// Night-blue glass with antique-gold trim.
pub(crate) const GLASS: Color = Color::srgba(0.06, 0.09, 0.18, 0.45);
pub(crate) const GLASS_ACTIVE: Color = Color::srgba(0.10, 0.14, 0.27, 0.72);
const GLASS_OFF: Color = Color::srgba(0.05, 0.07, 0.12, 0.30);
const GLASS_OFF_ACTIVE: Color = Color::srgba(0.07, 0.09, 0.16, 0.48);
pub(crate) const TRIM: Color = Color::srgba(0.85, 0.68, 0.40, 0.45);
pub(crate) const TRIM_ACTIVE: Color = Color::srgba(0.97, 0.81, 0.48, 1.0);
const TRIM_OFF: Color = Color::srgba(0.55, 0.58, 0.66, 0.25);
const TRIM_OFF_ACTIVE: Color = Color::srgba(0.64, 0.68, 0.78, 0.6);
pub(crate) const INK: Color = Color::srgb(0.95, 0.91, 0.80);
pub(crate) const INK_ACTIVE: Color = Color::srgb(1.0, 0.87, 0.55);
pub(crate) const INK_OFF: Color = Color::srgba(0.56, 0.59, 0.67, 0.85);
const INK_OFF_ACTIVE: Color = Color::srgb(0.68, 0.72, 0.80);
pub(crate) const INK_HINT: Color = Color::srgba(0.74, 0.78, 0.86, 0.9);
const GOLD: [u8; 4] = [246, 206, 122, 255];

#[derive(Component)]
pub struct MenuButton(pub usize);
#[derive(Component)]
pub struct ButtonLabel(pub usize);
#[derive(Component)]
pub struct ButtonMarker(pub usize);
#[derive(Component)]
pub struct DisabledHint;
/// The three main buttons (hidden while the settings panel is open).
#[derive(Component)]
pub struct MainButtons;
#[derive(Component)]
pub struct SettingsPanel;
#[derive(Component)]
pub struct SettingsButton(pub usize);
#[derive(Component)]
pub struct SettingsLabel(pub usize);
#[derive(Component)]
pub struct SettingsMarker(pub usize);
/// Bottom-left controls line.
#[derive(Component)]
pub struct ControlsHint;

/// Controls lines for the main buttons and the settings panel.
#[derive(Resource)]
pub struct ControlsImages {
    pub main: (Handle<Image>, Vec2),
    pub settings: (Handle<Image>, Vec2),
    pub saves: (Handle<Image>, Vec2),
}

/// Pre-rendered "why disabled" captions, one per menu entry.
#[derive(Resource)]
pub struct HintImages(pub Vec<Option<(Handle<Image>, Vec2)>>);

pub fn bitmap_image(b: &Bitmap) -> Image {
    Image::new(
        Extent3d {
            width: b.width,
            height: b.height,
            depth_or_array_layers: 1,
        },
        TextureDimension::D2,
        b.rgba.clone(),
        TextureFormat::Rgba8UnormSrgb,
        RenderAssetUsages::RENDER_WORLD,
    )
}

pub(crate) fn text_node(
    images: &mut Assets<Image>,
    font: &PixelFont,
    text: &str,
    tint: Color,
) -> (ImageNode, Node) {
    let bmp = font.render(text);
    let size = Vec2::new(bmp.width as f32, bmp.height as f32);
    let handle = images.add(bitmap_image(&bmp));
    (
        ImageNode {
            color: tint,
            ..ImageNode::new(handle)
        },
        Node {
            width: Val::Px(size.x),
            height: Val::Px(size.y),
            ..default()
        },
    )
}

/// 5×5 gold diamond marking the highlighted entry.
pub(crate) fn diamond() -> Bitmap {
    let mut rgba = vec![0u8; 5 * 5 * 4];
    for y in 0..5i32 {
        for x in 0..5i32 {
            if (x - 2).abs() + (y - 2).abs() <= 2 {
                let i = ((y * 5 + x) * 4) as usize;
                rgba[i..i + 4].copy_from_slice(&GOLD);
            }
        }
    }
    Bitmap {
        width: 5,
        height: 5,
        rgba,
    }
}

pub fn spawn_menu_ui(
    mut commands: Commands,
    assets: Res<AssetServer>,
    mut images: ResMut<Assets<Image>>,
    mut art: ResMut<MenuArt>,
    camera: Query<Entity, With<MenuCamera>>,
    settings: Res<Settings>,
) {
    let Ok(cam) = camera.single() else {
        error!("menu camera missing");
        return;
    };
    commands.insert_resource(MenuModel::default());

    let logo: Handle<Image> = assets.load("menu/logo.png");
    art.0.push(logo.clone().untyped());
    let marker = images.add(bitmap_image(&diamond()));

    let hints = MenuItem::ALL
        .iter()
        .map(|item| {
            item.disabled_hint().map(|text| {
                let bmp = SANS_SMALL.render(text);
                let size = Vec2::new(bmp.width as f32, bmp.height as f32);
                (images.add(bitmap_image(&bmp)), size)
            })
        })
        .collect();
    commands.insert_resource(HintImages(hints));

    let root = commands
        .spawn((
            DespawnOnExit(AppState::MainMenu),
            UiTargetCamera(cam),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                ..default()
            },
            Pickable::IGNORE,
        ))
        .id();

    // Left column: logo, buttons, disabled hint.
    let column = commands
        .spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(24.0),
                top: Val::Px(62.0),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::FlexStart,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(root),
        ))
        .id();
    commands.spawn((
        ImageNode::new(logo),
        Node {
            width: Val::Px(LOGO_SIZE.0 as f32),
            height: Val::Px(LOGO_SIZE.1 as f32),
            margin: UiRect::bottom(Val::Px(26.0)),
            ..default()
        },
        Pickable::IGNORE,
        ChildOf(column),
    ));

    let buttons = commands
        .spawn((
            MainButtons,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                margin: UiRect::left(Val::Px(14.0)),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(column),
        ))
        .id();
    spawn_settings_panel(&mut commands, &mut images, &marker, &settings, column);
    super::saves_ui::spawn_saves_panel(&mut commands, &mut images, &marker, column);

    for (index, item) in MenuItem::ALL.into_iter().enumerate() {
        let button = commands
            .spawn((
                MenuButton(index),
                Node {
                    width: Val::Px(BUTTON_W),
                    height: Val::Px(BUTTON_H),
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(0.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    align_items: AlignItems::Center,
                    justify_content: JustifyContent::SpaceBetween,
                    ..default()
                },
                BackgroundColor(GLASS),
                BorderColor::all(TRIM),
                ChildOf(buttons),
            ))
            .observe(
                move |_over: On<PointerOver>, mut model: ResMut<MenuModel>| {
                    if model.selected != index {
                        model.select(index);
                    }
                },
            )
            .observe(
                move |click: On<PointerClick>,
                      mut model: ResMut<MenuModel>,
                      transition: Res<MenuTransition>,
                      saves: Res<crate::saves::SaveStore>,
                      mut slots: ResMut<super::saves_ui::SaveSlots>| {
                    if click.button != PointerButton::Primary
                        || model.screen != MenuScreen::Main
                        || transition.started
                    {
                        return;
                    }
                    // Disabled entries return `None`: the click does nothing.
                    match model.activate(index) {
                        Some(MenuAction::OpenSaves) => {
                            super::saves_ui::reload(&mut slots, &saves);
                            model.open_saves();
                        }
                        Some(MenuAction::OpenSettings) => model.open_settings(),
                        None => {}
                    }
                },
            )
            .id();

        // Glass highlight along the top edge.
        commands.spawn((
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(1.0),
                right: Val::Px(1.0),
                top: Val::Px(0.0),
                height: Val::Px(1.0),
                ..default()
            },
            BackgroundColor(Color::srgba(1.0, 1.0, 1.0, 0.10)),
            Pickable::IGNORE,
            ChildOf(button),
        ));
        // Selection diamond, just left of the button.
        commands.spawn((
            ButtonMarker(index),
            ImageNode::new(marker.clone()),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(-11.0),
                top: Val::Px(((BUTTON_H - 2.0 - 5.0) / 2.0).floor()),
                width: Val::Px(5.0),
                height: Val::Px(5.0),
                ..default()
            },
            Visibility::Hidden,
            Pickable::IGNORE,
            ChildOf(button),
        ));
        let (img, node) = text_node(&mut images, &SERIF, item.label(), INK);
        commands.spawn((
            ButtonLabel(index),
            img,
            node,
            Pickable::IGNORE,
            ChildOf(button),
        ));
        if !item.enabled() {
            let tag = commands
                .spawn((
                    Node {
                        padding: UiRect::new(
                            Val::Px(3.0),
                            Val::Px(2.0),
                            Val::Px(2.0),
                            Val::Px(1.0),
                        ),
                        border: UiRect::all(Val::Px(1.0)),
                        ..default()
                    },
                    BorderColor::all(TRIM_OFF_ACTIVE),
                    BackgroundColor(Color::srgba(0.04, 0.05, 0.09, 0.35)),
                    Pickable::IGNORE,
                    ChildOf(button),
                ))
                .id();
            let (img, node) = text_node(&mut images, &SANS_SMALL, "YAKINDA", INK_OFF_ACTIVE);
            commands.spawn((img, node, Pickable::IGNORE, ChildOf(tag)));
        }
    }

    // Caption explaining a highlighted disabled entry.
    commands.spawn((
        DisabledHint,
        ImageNode::default(),
        Node {
            margin: UiRect::new(Val::Px(16.0), Val::Px(0.0), Val::Px(9.0), Val::Px(0.0)),
            width: Val::Px(1.0),
            height: Val::Px(1.0),
            ..default()
        },
        Visibility::Hidden,
        Pickable::IGNORE,
        ChildOf(column),
    ));

    // Controls hint, bottom-left.
    let controls = |images: &mut Assets<Image>, text: &str| {
        let bmp = SANS_SMALL.render(text);
        let size = Vec2::new(bmp.width as f32, bmp.height as f32);
        (images.add(bitmap_image(&bmp)), size)
    };
    commands.insert_resource(ControlsImages {
        main: controls(&mut images, "↑↓  Seç      Enter  Onayla"),
        settings: controls(&mut images, "↑↓  Seç      Enter  Değiştir      Esc  Geri"),
        saves: controls(&mut images, super::model::SAVES_HINT),
    });
    let (img, node) = text_node(
        &mut images,
        &SANS_SMALL,
        "↑↓  Seç      Enter  Onayla",
        INK_HINT,
    );
    commands.spawn((
        ControlsHint,
        img,
        Node {
            position_type: PositionType::Absolute,
            left: Val::Px(42.0),
            bottom: Val::Px(18.0),
            ..node
        },
        Pickable::IGNORE,
        ChildOf(root),
    ));

    // Fade overlay: black at first, cleared by the intro fade, black again
    // when "Tek Oyunculu" is activated.
    commands.spawn((
        FadeOverlay,
        Node {
            position_type: PositionType::Absolute,
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..default()
        },
        BackgroundColor(Color::BLACK),
        GlobalZIndex(50),
        Pickable::IGNORE,
        ChildOf(root),
    ));
}

/// The settings panel under the logo, in the same place and style as the
/// main buttons (hidden until "Ayarlar" is chosen).
fn spawn_settings_panel(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    marker: &Handle<Image>,
    settings: &Settings,
    column: Entity,
) {
    let panel = commands
        .spawn((
            SettingsPanel,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(8.0),
                margin: UiRect::left(Val::Px(14.0)),
                display: Display::None,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(column),
        ))
        .id();
    let (img, mut node) = text_node(images, &SERIF, "Ayarlar", INK_ACTIVE);
    node.margin = UiRect::new(Val::Px(2.0), Val::Px(0.0), Val::Px(0.0), Val::Px(2.0));
    commands.spawn((img, node, Pickable::IGNORE, ChildOf(panel)));
    for (index, item) in SettingsItem::ALL.into_iter().enumerate() {
        let button = commands
            .spawn((
                SettingsButton(index),
                Node {
                    width: Val::Px(BUTTON_W),
                    height: Val::Px(BUTTON_H),
                    padding: UiRect::axes(Val::Px(10.0), Val::Px(0.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(GLASS),
                BorderColor::all(TRIM),
                ChildOf(panel),
            ))
            .observe(
                move |_over: On<PointerOver>, mut model: ResMut<MenuModel>| {
                    if model.settings_selected != index {
                        model.settings_selected = index;
                    }
                },
            )
            .observe(
                move |click: On<PointerClick>,
                      mut model: ResMut<MenuModel>,
                      mut settings: ResMut<Settings>,
                      store: Res<SettingsStore>| {
                    if click.button == PointerButton::Primary
                        && model.screen == MenuScreen::Settings
                    {
                        run_settings_action(index, &mut model, &mut settings, &store);
                    }
                },
            )
            .id();
        commands.spawn((
            SettingsMarker(index),
            ImageNode::new(marker.clone()),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(-11.0),
                top: Val::Px(((BUTTON_H - 2.0 - 5.0) / 2.0).floor()),
                width: Val::Px(5.0),
                height: Val::Px(5.0),
                ..default()
            },
            Visibility::Hidden,
            Pickable::IGNORE,
            ChildOf(button),
        ));
        let (img, node) = text_node(images, &SERIF, item.label(settings), INK);
        commands.spawn((
            SettingsLabel(index),
            img,
            node,
            Pickable::IGNORE,
            ChildOf(button),
        ));
    }
}

fn run_settings_action(
    index: usize,
    model: &mut MenuModel,
    settings: &mut Settings,
    store: &SettingsStore,
) {
    match model.settings_activate(index) {
        Some(SettingsAction::ToggleSubtitles) => {
            settings.subtitles = !settings.subtitles;
            store.save(settings);
        }
        Some(SettingsAction::ToggleFpsCounter) => {
            settings.fps_counter = !settings.fps_counter;
            store.save(settings);
        }
        Some(SettingsAction::Back) => model.close_settings(),
        None => {}
    }
}

/// Arrow keys / W-S move the highlight; Enter or Space runs it if enabled.
/// In the settings panel ←/→ also toggle subtitles and Esc goes back.
#[allow(clippy::too_many_arguments)]
pub fn menu_keyboard(
    keys: Res<ButtonInput<KeyCode>>,
    mut model: ResMut<MenuModel>,
    mut transition: ResMut<MenuTransition>,
    mut settings: ResMut<Settings>,
    store: Res<SettingsStore>,
    saves: Res<crate::saves::SaveStore>,
    mut active: ResMut<crate::saves::ActiveSlot>,
    mut slots: ResMut<super::saves_ui::SaveSlots>,
) {
    if transition.started {
        return;
    }
    let up = keys.any_just_pressed([KeyCode::ArrowUp, KeyCode::KeyW]);
    let down = keys.any_just_pressed([KeyCode::ArrowDown, KeyCode::KeyS]);
    let confirm = keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space]);
    match model.screen {
        MenuScreen::Main => {
            if up {
                model.navigate(-1);
            }
            if down {
                model.navigate(1);
            }
            if confirm {
                match model.activate_selected() {
                    Some(MenuAction::OpenSaves) => {
                        super::saves_ui::reload(&mut slots, &saves);
                        model.open_saves();
                    }
                    Some(MenuAction::OpenSettings) => model.open_settings(),
                    None => {}
                }
            }
        }
        MenuScreen::Saves => super::saves_ui::saves_keys(
            &keys,
            &mut model,
            &mut slots,
            &saves,
            &mut active,
            &mut transition,
        ),
        MenuScreen::Settings => {
            if up {
                model.settings_navigate(-1);
            }
            if down {
                model.settings_navigate(1);
            }
            let side = keys.any_just_pressed([
                KeyCode::ArrowLeft,
                KeyCode::ArrowRight,
                KeyCode::KeyA,
                KeyCode::KeyD,
            ]);
            let selected = model.settings_selected;
            if keys.just_pressed(KeyCode::Escape) {
                model.close_settings();
            } else if confirm || (side && SettingsItem::ALL[selected] != SettingsItem::Back) {
                run_settings_action(selected, &mut model, &mut settings, &store);
            }
        }
    }
}

// Panels are switched with `Display` (hidden nodes must not keep their
// layout space, or the settings panel would sit below the main buttons).
type PanelVis<'w, 's> = (
    Query<
        'w,
        's,
        &'static mut Node,
        (
            With<MainButtons>,
            Without<SettingsPanel>,
            Without<SettingsLabel>,
            Without<ControlsHint>,
        ),
    >,
    Query<
        'w,
        's,
        &'static mut Node,
        (
            With<SettingsPanel>,
            Without<MainButtons>,
            Without<SettingsLabel>,
            Without<ControlsHint>,
        ),
    >,
);

type SettingsButtonQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static SettingsButton,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
    ),
>;

type ControlsHintQ<'w, 's> = Query<
    'w,
    's,
    (&'static mut ImageNode, &'static mut Node),
    (With<ControlsHint>, Without<SettingsLabel>),
>;

/// Show the right panel, highlight the settings entry, refresh its labels.
#[allow(clippy::too_many_arguments)]
pub fn refresh_settings_panel(
    model: Res<MenuModel>,
    settings: Res<Settings>,
    controls: Option<Res<ControlsImages>>,
    mut images: ResMut<Assets<Image>>,
    (mut main, mut panel): PanelVis,
    mut buttons: SettingsButtonQ,
    mut labels: Query<(&SettingsLabel, &mut ImageNode, &mut Node), Without<ControlsHint>>,
    mut markers: Query<(&SettingsMarker, &mut Visibility)>,
    mut hint: ControlsHintQ,
) {
    if !model.is_changed() && !settings.is_changed() {
        return;
    }
    let open = model.screen == MenuScreen::Settings;
    let show = |on: bool| if on { Display::Flex } else { Display::None };
    let (main_display, panel_display) = (show(model.screen == MenuScreen::Main), show(open));
    for mut node in &mut main {
        if node.display != main_display {
            node.display = main_display;
        }
    }
    for mut node in &mut panel {
        if node.display != panel_display {
            node.display = panel_display;
        }
    }
    for (b, mut bg, mut border) in &mut buttons {
        let sel = model.settings_selected == b.0;
        bg.0 = if sel { GLASS_ACTIVE } else { GLASS };
        *border = BorderColor::all(if sel { TRIM_ACTIVE } else { TRIM });
    }
    for (m, mut vis) in &mut markers {
        vis.set_if_neq(if model.settings_selected == m.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for (l, mut img, mut node) in &mut labels {
        if settings.is_changed() {
            let bmp = SERIF.render(SettingsItem::ALL[l.0].label(&settings));
            node.width = Val::Px(bmp.width as f32);
            node.height = Val::Px(bmp.height as f32);
            img.image = images.add(bitmap_image(&bmp));
        }
        img.color = if model.settings_selected == l.0 {
            INK_ACTIVE
        } else {
            INK
        };
    }
    if let (Some(controls), Ok((mut img, mut node))) = (controls, hint.single_mut()) {
        let (handle, size) = match model.screen {
            MenuScreen::Main => &controls.main,
            MenuScreen::Settings => &controls.settings,
            MenuScreen::Saves => &controls.saves,
        };
        if img.image != *handle {
            img.image = handle.clone();
            node.width = Val::Px(size.x);
            node.height = Val::Px(size.y);
        }
    }
}

type ButtonQ<'w, 's> = Query<
    'w,
    's,
    (
        &'static MenuButton,
        &'static mut BackgroundColor,
        &'static mut BorderColor,
    ),
>;

pub fn refresh_buttons(
    model: Res<MenuModel>,
    hints: Option<Res<HintImages>>,
    mut buttons: ButtonQ,
    mut labels: Query<(&ButtonLabel, &mut ImageNode), Without<DisabledHint>>,
    mut markers: Query<(&ButtonMarker, &mut Visibility), Without<DisabledHint>>,
    mut hint: Query<(&mut ImageNode, &mut Node, &mut Visibility), With<DisabledHint>>,
) {
    if !model.is_changed() {
        return;
    }
    for (b, mut bg, mut border) in &mut buttons {
        let item = MenuItem::ALL[b.0];
        let sel = model.selected == b.0;
        let (g, t) = match (item.enabled(), sel) {
            (true, false) => (GLASS, TRIM),
            (true, true) => (GLASS_ACTIVE, TRIM_ACTIVE),
            (false, false) => (GLASS_OFF, TRIM_OFF),
            (false, true) => (GLASS_OFF_ACTIVE, TRIM_OFF_ACTIVE),
        };
        bg.0 = g;
        *border = BorderColor::all(t);
    }
    for (l, mut img) in &mut labels {
        let item = MenuItem::ALL[l.0];
        img.color = match (item.enabled(), model.selected == l.0) {
            (true, false) => INK,
            (true, true) => INK_ACTIVE,
            (false, false) => INK_OFF,
            (false, true) => INK_OFF_ACTIVE,
        };
    }
    for (m, mut vis) in &mut markers {
        *vis = if model.selected == m.0 {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
    }
    if let (Some(hints), Ok((mut img, mut node, mut vis))) = (hints, hint.single_mut()) {
        match &hints.0[model.selected] {
            Some((handle, size)) => {
                img.image = handle.clone();
                img.color = INK_HINT;
                node.width = Val::Px(size.x);
                node.height = Val::Px(size.y);
                *vis = Visibility::Inherited;
            }
            None => *vis = Visibility::Hidden,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevy::state::app::StatesPlugin;

    use crate::saves::{ActiveSlot, SaveStore, SlotState};
    use std::sync::atomic::{AtomicUsize, Ordering};

    static DIRS: AtomicUsize = AtomicUsize::new(0);

    fn temp_saves() -> std::path::PathBuf {
        std::env::temp_dir().join(format!(
            "crownwind-menu-{}-{}",
            std::process::id(),
            DIRS.fetch_add(1, Ordering::Relaxed)
        ))
    }

    fn menu_app() -> App {
        let mut app = App::new();
        let dir = temp_saves();
        let _ = std::fs::remove_dir_all(&dir);
        app.add_plugins((MinimalPlugins, StatesPlugin))
            .insert_resource(SaveStore {
                dir: Some(dir),
                persist: true,
            })
            .init_resource::<ActiveSlot>()
            .init_resource::<super::super::saves_ui::SaveSlots>()
            .init_resource::<ButtonInput<KeyCode>>()
            .init_resource::<MenuModel>()
            .init_resource::<MenuTransition>()
            .insert_resource(crate::settings::Settings::default())
            .insert_resource(crate::settings::SettingsStore {
                path: None,
                persist: false,
            })
            .add_systems(Update, menu_keyboard);
        app
    }

    fn press(app: &mut App, key: KeyCode) {
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release_all();
        keys.clear();
        keys.press(key);
        app.update();
        let mut keys = app.world_mut().resource_mut::<ButtonInput<KeyCode>>();
        keys.release(key);
        keys.clear();
    }

    #[test]
    fn keyboard_cannot_start_disabled_entries() {
        let mut app = menu_app();
        press(&mut app, KeyCode::ArrowDown); // Çok Oyunculu
        assert_eq!(app.world().resource::<MenuModel>().selected, 1);
        press(&mut app, KeyCode::Enter);
        assert!(!app.world().resource::<MenuTransition>().started);
        press(&mut app, KeyCode::ArrowDown); // Ayarlar
        assert_eq!(app.world().resource::<MenuModel>().selected, 2);
        press(&mut app, KeyCode::Enter); // opens settings, never starts
        assert!(!app.world().resource::<MenuTransition>().started);
    }

    fn subtitles(app: &App) -> bool {
        app.world()
            .resource::<crate::settings::Settings>()
            .subtitles
    }

    #[test]
    fn keyboard_toggles_subtitles_and_returns() {
        let mut app = menu_app();
        press(&mut app, KeyCode::ArrowUp); // Ayarlar
        press(&mut app, KeyCode::Enter);
        assert_eq!(
            app.world().resource::<MenuModel>().screen,
            super::super::model::MenuScreen::Settings
        );
        press(&mut app, KeyCode::Enter);
        assert!(!subtitles(&app));
        press(&mut app, KeyCode::ArrowRight);
        assert!(subtitles(&app));
        press(&mut app, KeyCode::ArrowDown);
        press(&mut app, KeyCode::ArrowRight);
        assert!(app.world().resource::<Settings>().fps_counter);
        press(&mut app, KeyCode::ArrowDown); // Geri
        press(&mut app, KeyCode::ArrowLeft); // no effect on Geri
        assert!(subtitles(&app));
        press(&mut app, KeyCode::Escape);
        let m = app.world().resource::<MenuModel>();
        assert_eq!(m.screen, super::super::model::MenuScreen::Main);
        assert_eq!(m.selected, 2);
        assert!(!app.world().resource::<MenuTransition>().started);
    }

    #[test]
    fn space_in_settings_does_not_start_game() {
        let mut app = menu_app();
        press(&mut app, KeyCode::ArrowUp);
        press(&mut app, KeyCode::Space); // opens settings
        press(&mut app, KeyCode::Space); // toggles
        assert!(!subtitles(&app));
        press(&mut app, KeyCode::ArrowDown);
        press(&mut app, KeyCode::ArrowDown);
        press(&mut app, KeyCode::Space); // Geri
        assert_eq!(
            app.world().resource::<MenuModel>().screen,
            super::super::model::MenuScreen::Main
        );
        assert!(!app.world().resource::<MenuTransition>().started);
    }

    #[test]
    fn keyboard_starts_single_player() {
        let mut app = menu_app();
        press(&mut app, KeyCode::ArrowUp); // wraps to Ayarlar
        assert_eq!(app.world().resource::<MenuModel>().selected, 2);
        press(&mut app, KeyCode::ArrowDown); // wraps to Tek Oyunculu
        assert_eq!(app.world().resource::<MenuModel>().selected, 0);
        press(&mut app, KeyCode::Enter); // opens Kayıt seç
        press(&mut app, KeyCode::Enter); // empty Kayıt 1 → new game
        assert!(app.world().resource::<MenuTransition>().started);
    }

    #[test]
    fn diamond_is_symmetric() {
        let d = diamond();
        for y in 0..5 {
            for x in 0..5 {
                assert_eq!(d.pixel(x, y), d.pixel(4 - x, y));
            }
        }
    }

    fn store(app: &App) -> SaveStore {
        app.world().resource::<SaveStore>().clone()
    }

    fn screen(app: &App) -> super::super::model::MenuScreen {
        app.world().resource::<MenuModel>().screen
    }

    #[test]
    fn keyboard_new_game_sets_active_slot_and_writes() {
        let mut app = menu_app();
        press(&mut app, KeyCode::Enter); // Tek Oyunculu → Kayıt seç
        assert_eq!(screen(&app), super::super::model::MenuScreen::Saves);
        assert!(!app.world().resource::<MenuTransition>().started);
        press(&mut app, KeyCode::Enter); // Kayıt 1 (empty)
        assert!(app.world().resource::<MenuTransition>().started);
        assert_eq!(
            *app.world().resource::<ActiveSlot>(),
            ActiveSlot {
                slot: Some(1),
                chapter: 1,
                new_game: true
            }
        );
        assert!(matches!(store(&app).load(1), SlotState::Used(_)));
    }

    #[test]
    fn used_slot_plays_without_story() {
        let mut app = menu_app();
        store(&app).write(2, &crate::saves::new_game(5));
        press(&mut app, KeyCode::Enter);
        press(&mut app, KeyCode::ArrowDown);
        press(&mut app, KeyCode::Enter);
        let active = app.world().resource::<ActiveSlot>().clone();
        assert_eq!((active.slot, active.new_game), (Some(2), false));
        assert!(app.world().resource::<MenuTransition>().started);
    }

    #[test]
    fn delete_with_confirmation() {
        let mut app = menu_app();
        store(&app).write(1, &crate::saves::new_game(5));
        press(&mut app, KeyCode::Enter); // open saves (slot 1 highlighted)
        press(&mut app, KeyCode::Delete);
        assert_eq!(app.world().resource::<MenuModel>().confirm_delete, Some(1));
        press(&mut app, KeyCode::Enter); // default "Vazgeç"
        assert!(matches!(store(&app).load(1), SlotState::Used(_)));
        press(&mut app, KeyCode::KeyX);
        press(&mut app, KeyCode::ArrowRight); // → "Sil"
        press(&mut app, KeyCode::Enter);
        assert_eq!(store(&app).load(1), SlotState::Empty);
        assert_eq!(
            app.world()
                .resource::<super::super::saves_ui::SaveSlots>()
                .0[0],
            SlotState::Empty,
            "panel reloads after delete"
        );
        assert!(!app.world().resource::<MenuTransition>().started);
    }

    #[test]
    fn esc_closes_confirm_before_panel() {
        let mut app = menu_app();
        store(&app).write(1, &crate::saves::new_game(5));
        press(&mut app, KeyCode::Enter);
        press(&mut app, KeyCode::Delete);
        press(&mut app, KeyCode::Escape);
        assert_eq!(app.world().resource::<MenuModel>().confirm_delete, None);
        assert_eq!(screen(&app), super::super::model::MenuScreen::Saves);
        press(&mut app, KeyCode::Escape);
        assert_eq!(screen(&app), super::super::model::MenuScreen::Main);
        assert!(matches!(store(&app).load(1), SlotState::Used(_)));
    }
}
