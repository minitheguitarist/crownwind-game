//! Save slot panel in the main menu ("Kayıt seç") and the delete prompt.

use bevy::prelude::*;

use crate::saves::{SLOTS, SlotState};

/// Slot states shown in the panel (reloaded when it opens and after deletes).
#[derive(Resource, Debug, Clone)]
pub struct SaveSlots(pub [SlotState; SLOTS]);

impl Default for SaveSlots {
    fn default() -> Self {
        Self(std::array::from_fn(|_| SlotState::Empty))
    }
}

use super::model::{MenuModel, SavesAction};
use super::{MenuTransition, request_start};
use crate::saves::{ActiveSlot, SaveStore, new_game, now_secs};

pub fn reload(slots: &mut SaveSlots, store: &SaveStore) {
    slots.0 = store.load_all();
}

/// Start playing slot `slot` (1-based): a new game creates its save first.
pub fn play_slot(
    slot: usize,
    is_new: bool,
    slots: &SaveSlots,
    store: &SaveStore,
    active: &mut ActiveSlot,
    transition: &mut MenuTransition,
) {
    let chapter = match &slots.0[slot - 1] {
        SlotState::Used(d) => d.resume_chapter(),
        _ => 1,
    };
    if is_new && !store.write(slot, &new_game(now_secs())) {
        warn!("slot {slot}: new game could not be saved; playing anyway");
    }
    *active = ActiveSlot {
        slot: Some(slot),
        chapter,
        new_game: is_new,
    };
    request_start(transition);
}

/// Keyboard on the "Kayıt seç" panel (and its delete prompt).
pub fn saves_keys(
    keys: &ButtonInput<KeyCode>,
    model: &mut MenuModel,
    slots: &mut SaveSlots,
    store: &SaveStore,
    active: &mut ActiveSlot,
    transition: &mut MenuTransition,
) {
    let confirm = keys.any_just_pressed([KeyCode::Enter, KeyCode::NumpadEnter, KeyCode::Space]);
    let escape = keys.just_pressed(KeyCode::Escape);
    if model.confirm_delete.is_some() {
        if escape {
            model.confirm_escape();
        } else if confirm {
            if let Some(slot) = model.confirm_accept() {
                store.delete(slot);
                reload(slots, store);
            }
        } else if keys.any_just_pressed([
            KeyCode::ArrowLeft,
            KeyCode::ArrowRight,
            KeyCode::ArrowUp,
            KeyCode::ArrowDown,
            KeyCode::KeyA,
            KeyCode::KeyD,
            KeyCode::KeyW,
            KeyCode::KeyS,
        ]) {
            model.confirm_navigate();
        }
        return;
    }
    if escape {
        model.close_saves();
        return;
    }
    if keys.any_just_pressed([KeyCode::ArrowUp, KeyCode::KeyW]) {
        model.saves_navigate(-1);
    }
    if keys.any_just_pressed([KeyCode::ArrowDown, KeyCode::KeyS]) {
        model.saves_navigate(1);
    }
    if keys.any_just_pressed([KeyCode::Delete, KeyCode::KeyX]) {
        model.saves_delete_key(&slots.0);
    } else if confirm {
        match model.saves_activate(&slots.0) {
            Some(SavesAction::Play { slot, new_game }) => {
                play_slot(slot, new_game, slots, store, active, transition)
            }
            Some(SavesAction::Back) => model.close_saves(),
            None => {}
        }
    }
}

// --- Panel UI ---------------------------------------------------------------

use bevy::picking::events::{PointerClick, PointerOver};
use bevy::picking::pointer::PointerButton;

use super::font_data::{SANS_SMALL, SERIF};
use super::model::{ConfirmChoice, MenuScreen, SAVES_TITLE, confirm_text, slot_lines};
use super::ui::{
    BUTTON_H, BUTTON_W, GLASS, GLASS_ACTIVE, INK, INK_ACTIVE, INK_HINT, TRIM, TRIM_ACTIVE,
    bitmap_image, text_node,
};

const SLOT_W: f32 = 300.0;
const SLOT_H: f32 = 38.0;
const DANGER: Color = Color::srgb(0.93, 0.55, 0.45);
const BOX: Color = Color::srgba(0.04, 0.05, 0.10, 1.0);

#[derive(Component)]
pub struct SavesPanel;
/// Entry `i` of the panel: slots 0..SLOTS, then "Geri".
#[derive(Component, Clone, Copy)]
pub struct SlotButton(pub usize);
#[derive(Component)]
pub struct SlotTitle(pub usize);
#[derive(Component)]
pub struct SlotDetail(pub usize);
#[derive(Component)]
pub struct SlotMarker(pub usize);
#[derive(Component)]
pub struct DeleteButton(pub usize);
#[derive(Component)]
pub struct ConfirmBox;
#[derive(Component)]
pub struct ConfirmText;
#[derive(Component, Clone, Copy)]
pub struct ConfirmButton(pub ConfirmChoice);

#[allow(clippy::type_complexity)]
fn slot_click(
    index: usize,
) -> impl FnMut(
    On<PointerClick>,
    ResMut<MenuModel>,
    ResMut<SaveSlots>,
    Res<SaveStore>,
    ResMut<ActiveSlot>,
    ResMut<MenuTransition>,
) {
    move |click, mut model, slots, store, mut active, mut transition| {
        if click.button != PointerButton::Primary
            || model.screen != MenuScreen::Saves
            || model.confirm_delete.is_some()
            || transition.started
        {
            return;
        }
        model.saves_selected = index;
        match model.saves_activate(&slots.0) {
            Some(SavesAction::Play { slot, new_game }) => {
                play_slot(slot, new_game, &slots, &store, &mut active, &mut transition)
            }
            Some(SavesAction::Back) => model.close_saves(),
            None => {}
        }
    }
}

fn entry(commands: &mut Commands, parent: Entity, index: usize, width: f32, height: f32) -> Entity {
    commands
        .spawn((
            SlotButton(index),
            Node {
                width: Val::Px(width),
                height: Val::Px(height),
                padding: UiRect::axes(Val::Px(10.0), Val::Px(0.0)),
                border: UiRect::all(Val::Px(1.0)),
                flex_direction: FlexDirection::Column,
                justify_content: JustifyContent::Center,
                row_gap: Val::Px(2.0),
                ..default()
            },
            BackgroundColor(GLASS),
            BorderColor::all(TRIM),
            ChildOf(parent),
        ))
        .observe(
            move |_over: On<PointerOver>, mut model: ResMut<MenuModel>| {
                if model.screen == MenuScreen::Saves && model.confirm_delete.is_none() {
                    model.saves_selected = index;
                }
            },
        )
        .observe(slot_click(index))
        .id()
}

pub fn spawn_saves_panel(
    commands: &mut Commands,
    images: &mut Assets<Image>,
    marker: &Handle<Image>,
    column: Entity,
) {
    let panel = commands
        .spawn((
            SavesPanel,
            Node {
                flex_direction: FlexDirection::Column,
                row_gap: Val::Px(6.0),
                margin: UiRect::left(Val::Px(14.0)),
                display: Display::None,
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(column),
        ))
        .id();
    let (img, mut node) = text_node(images, &SERIF, SAVES_TITLE, INK_ACTIVE);
    node.margin = UiRect::new(Val::Px(2.0), Val::Px(0.0), Val::Px(0.0), Val::Px(2.0));
    commands.spawn((img, node, Pickable::IGNORE, ChildOf(panel)));
    for index in 0..=SLOTS {
        let is_back = index == SLOTS;
        let button = if is_back {
            entry(commands, panel, index, BUTTON_W, BUTTON_H)
        } else {
            entry(commands, panel, index, SLOT_W, SLOT_H)
        };
        commands.spawn((
            SlotMarker(index),
            ImageNode::new(marker.clone()),
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(-11.0),
                top: Val::Px(((if is_back { BUTTON_H } else { SLOT_H } - 2.0 - 5.0) / 2.0).floor()),
                width: Val::Px(5.0),
                height: Val::Px(5.0),
                ..default()
            },
            Visibility::Hidden,
            Pickable::IGNORE,
            ChildOf(button),
        ));
        let title = if is_back {
            "Geri".to_string()
        } else {
            format!("Kayıt {}", index + 1)
        };
        let (img, node) = text_node(images, &SERIF, &title, INK);
        commands.spawn((
            SlotTitle(index),
            img,
            node,
            Pickable::IGNORE,
            ChildOf(button),
        ));
        if is_back {
            continue;
        }
        let (img, node) = text_node(images, &SANS_SMALL, "", INK_HINT);
        commands.spawn((
            SlotDetail(index),
            img,
            node,
            Pickable::IGNORE,
            ChildOf(button),
        ));
        // "Sil" at the right edge (only shown for used/corrupt slots).
        let del = commands
            .spawn((
                DeleteButton(index),
                Node {
                    position_type: PositionType::Absolute,
                    right: Val::Px(6.0),
                    top: Val::Px(((SLOT_H - 2.0 - 14.0) / 2.0).floor()),
                    padding: UiRect::new(Val::Px(4.0), Val::Px(3.0), Val::Px(2.0), Val::Px(1.0)),
                    border: UiRect::all(Val::Px(1.0)),
                    ..default()
                },
                BackgroundColor(Color::srgba(0.10, 0.04, 0.04, 0.5)),
                BorderColor::all(DANGER.with_alpha(0.6)),
                Visibility::Hidden,
                ChildOf(button),
            ))
            .observe(
                move |click: On<PointerClick>,
                      mut model: ResMut<MenuModel>,
                      slots: Res<SaveSlots>| {
                    if click.button == PointerButton::Primary
                        && model.screen == MenuScreen::Saves
                        && model.confirm_delete.is_none()
                    {
                        model.saves_selected = index;
                        model.saves_delete_key(&slots.0);
                    }
                },
            )
            .id();
        let (img, node) = text_node(images, &SANS_SMALL, "Sil", DANGER);
        commands.spawn((img, node, Pickable::IGNORE, ChildOf(del)));
    }

    // Delete prompt, over the slot list.
    let prompt = commands
        .spawn((
            ConfirmBox,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(0.0),
                top: Val::Px(30.0),
                width: Val::Px(SLOT_W),
                padding: UiRect::all(Val::Px(10.0)),
                border: UiRect::all(Val::Px(1.0)),
                flex_direction: FlexDirection::Column,
                align_items: AlignItems::Center,
                row_gap: Val::Px(10.0),
                display: Display::None,
                ..default()
            },
            BackgroundColor(BOX),
            BorderColor::all(TRIM_ACTIVE),
            GlobalZIndex(40),
            ChildOf(panel),
        ))
        .id();
    let (img, node) = text_node(images, &SANS_SMALL, &confirm_text(1), INK);
    commands.spawn((ConfirmText, img, node, Pickable::IGNORE, ChildOf(prompt)));
    let row = commands
        .spawn((
            Node {
                column_gap: Val::Px(12.0),
                ..default()
            },
            Pickable::IGNORE,
            ChildOf(prompt),
        ))
        .id();
    for choice in [ConfirmChoice::Cancel, ConfirmChoice::Delete] {
        let label = if choice == ConfirmChoice::Cancel {
            "Vazgeç"
        } else {
            "Sil"
        };
        let b = commands
            .spawn((
                ConfirmButton(choice),
                Node {
                    width: Val::Px(90.0),
                    height: Val::Px(BUTTON_H),
                    border: UiRect::all(Val::Px(1.0)),
                    justify_content: JustifyContent::Center,
                    align_items: AlignItems::Center,
                    ..default()
                },
                BackgroundColor(GLASS),
                BorderColor::all(TRIM),
                ChildOf(row),
            ))
            .observe(move |_o: On<PointerOver>, mut model: ResMut<MenuModel>| {
                if model.confirm_delete.is_some() && model.confirm_choice != choice {
                    model.confirm_choice = choice;
                }
            })
            .observe(
                move |click: On<PointerClick>,
                      mut model: ResMut<MenuModel>,
                      mut slots: ResMut<SaveSlots>,
                      store: Res<SaveStore>| {
                    if click.button != PointerButton::Primary || model.confirm_delete.is_none() {
                        return;
                    }
                    model.confirm_choice = choice;
                    if let Some(slot) = model.confirm_accept() {
                        store.delete(slot);
                        reload(&mut slots, &store);
                    }
                },
            )
            .id();
        let (img, node) = text_node(
            images,
            &SERIF,
            label,
            if choice == ConfirmChoice::Delete {
                DANGER
            } else {
                INK
            },
        );
        commands.spawn((img, node, Pickable::IGNORE, ChildOf(b)));
    }
}

fn set_text(
    images: &mut Assets<Image>,
    font: &super::pixel_font::PixelFont,
    text: &str,
    img: &mut ImageNode,
    node: &mut Node,
) {
    let bmp = font.render(text);
    node.width = Val::Px(bmp.width as f32);
    node.height = Val::Px(bmp.height as f32);
    img.image = images.add(bitmap_image(&bmp));
}

/// Show the panel, refresh slot texts, highlight, and the delete prompt.
#[allow(clippy::too_many_arguments, clippy::type_complexity)]
pub fn refresh_saves_panel(
    model: Res<MenuModel>,
    slots: Res<SaveSlots>,
    mut images: ResMut<Assets<Image>>,
    mut panel: Query<
        &mut Node,
        (
            With<SavesPanel>,
            Without<ConfirmBox>,
            Without<SlotDetail>,
            Without<ConfirmText>,
        ),
    >,
    mut prompt: Query<
        &mut Node,
        (
            With<ConfirmBox>,
            Without<SavesPanel>,
            Without<SlotDetail>,
            Without<ConfirmText>,
        ),
    >,
    mut prompt_text: Query<
        (&mut ImageNode, &mut Node),
        (
            With<ConfirmText>,
            Without<SlotDetail>,
            Without<SlotTitle>,
            Without<SavesPanel>,
            Without<ConfirmBox>,
        ),
    >,
    mut details: Query<
        (&SlotDetail, &mut ImageNode, &mut Node),
        (
            Without<SlotTitle>,
            Without<SavesPanel>,
            Without<ConfirmBox>,
            Without<ConfirmText>,
        ),
    >,
    mut titles: Query<(&SlotTitle, &mut ImageNode), (Without<SlotDetail>, Without<ConfirmText>)>,
    mut buttons: Query<
        (&SlotButton, &mut BackgroundColor, &mut BorderColor),
        (Without<ConfirmButton>, Without<DeleteButton>),
    >,
    mut confirm_buttons: Query<
        (&ConfirmButton, &mut BackgroundColor, &mut BorderColor),
        (Without<SlotButton>, Without<DeleteButton>),
    >,
    mut markers: Query<(&SlotMarker, &mut Visibility), Without<DeleteButton>>,
    mut deletes: Query<(&DeleteButton, &mut Visibility), Without<SlotMarker>>,
) {
    if !model.is_changed() && !slots.is_changed() {
        return;
    }
    let open = model.screen == MenuScreen::Saves;
    let show = |on: bool| if on { Display::Flex } else { Display::None };
    for mut node in &mut panel {
        if node.display != show(open) {
            node.display = show(open);
        }
    }
    if !open {
        return;
    }
    // Slots are reloaded every time the panel opens, so texts are fresh.
    if slots.is_changed() {
        let now = now_secs();
        for (d, mut img, mut node) in &mut details {
            let (_, text) = slot_lines(d.0, &slots.0[d.0], now);
            set_text(&mut images, &SANS_SMALL, &text, &mut img, &mut node);
            img.color = if slots.0[d.0] == SlotState::Corrupt {
                DANGER
            } else {
                INK_HINT
            };
        }
        for (d, mut vis) in &mut deletes {
            vis.set_if_neq(if slots.0[d.0] == SlotState::Empty {
                Visibility::Hidden
            } else {
                Visibility::Inherited
            });
        }
    }
    let selected = model.saves_selected;
    for (b, mut bg, mut border) in &mut buttons {
        let on = b.0 == selected;
        bg.0 = if on { GLASS_ACTIVE } else { GLASS };
        *border = BorderColor::all(if on { TRIM_ACTIVE } else { TRIM });
    }
    for (t, mut img) in &mut titles {
        img.color = if t.0 == selected { INK_ACTIVE } else { INK };
    }
    for (m, mut vis) in &mut markers {
        vis.set_if_neq(if m.0 == selected {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        });
    }
    for mut node in &mut prompt {
        let d = show(model.confirm_delete.is_some());
        if node.display != d {
            node.display = d;
        }
    }
    if let (Some(slot), Ok((mut img, mut node))) = (model.confirm_delete, prompt_text.single_mut())
    {
        set_text(
            &mut images,
            &SANS_SMALL,
            &confirm_text(slot),
            &mut img,
            &mut node,
        );
    }
    for (c, mut bg, mut border) in &mut confirm_buttons {
        let on = c.0 == model.confirm_choice;
        bg.0 = if on { GLASS_ACTIVE } else { GLASS };
        *border = BorderColor::all(if on { TRIM_ACTIVE } else { TRIM });
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn prompt_shows_when_a_delete_is_pending() {
        let mut app = App::new();
        app.add_plugins((
            MinimalPlugins,
            AssetPlugin::default(),
            bevy::image::ImagePlugin::default(),
        ))
        .init_resource::<MenuModel>()
        .init_resource::<SaveSlots>()
        .add_systems(Update, refresh_saves_panel);
        let column = app.world_mut().spawn(Node::default()).id();
        app.world_mut()
            .run_system_cached_with(
                |In(column): In<Entity>,
                 mut commands: Commands,
                 mut images: ResMut<Assets<Image>>| {
                    let marker = images.add(Image::default());
                    spawn_saves_panel(&mut commands, &mut images, &marker, column);
                },
                column,
            )
            .unwrap();
        {
            let mut m = app.world_mut().resource_mut::<MenuModel>();
            m.open_saves();
            m.confirm_delete = Some(2);
        }
        app.update();
        let mut q = app.world_mut().query_filtered::<&Node, With<ConfirmBox>>();
        assert_eq!(q.single(app.world()).unwrap().display, Display::Flex);
        app.world_mut().resource_mut::<MenuModel>().confirm_escape();
        app.update();
        let mut q = app.world_mut().query_filtered::<&Node, With<ConfirmBox>>();
        assert_eq!(q.single(app.world()).unwrap().display, Display::None);
    }
}
