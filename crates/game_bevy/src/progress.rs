//! Chapter progress: the active save slot is written when a chapter ends
//! (never at checkpoints).

use bevy::prelude::*;

use crate::GameSim;
use crate::effects::TOAST_DURATION;
use crate::menu::font_data::SANS_SMALL;
use crate::menu::ui::bitmap_image;
use crate::pause::ui::U;
use crate::saves::{ActiveSlot, SaveStore, SlotState, after_chapter, new_game, now_secs};

/// Save message, drawn with the menu pixel font (the HUD font has no
/// Turkish letters).
#[derive(Resource, Default, Debug)]
pub struct SaveNotice {
    pub text: String,
    pub remaining: f32,
}

/// On the frame the chapter is completed, save the active slot and say so.
pub fn save_on_chapter_end(
    sim: Res<GameSim>,
    active: Res<ActiveSlot>,
    store: Res<SaveStore>,
    mut notice: ResMut<SaveNotice>,
    mut was_done: Local<bool>,
) {
    let done = sim.0.reached_goal();
    let just_finished = done && !*was_done;
    *was_done = done;
    let (true, Some(slot)) = (just_finished, active.slot) else {
        return;
    };
    // The slot being played is the player's: a missing (or damaged) file
    // is rewritten from a fresh start rather than left behind.
    let base = match store.load(slot) {
        SlotState::Used(d) => d,
        SlotState::Empty | SlotState::Corrupt => new_game(now_secs()),
    };
    let ok = store.write(slot, &after_chapter(&base, active.chapter, now_secs()));
    notice.text = if ok {
        format!("Kaydedildi — Kayıt {slot}")
    } else {
        "Kaydedilemedi".to_string()
    };
    notice.remaining = TOAST_DURATION * 1.5;
}

#[derive(Component)]
pub struct SaveNoticeNode;

/// Top-centre slot for the save message (part of the game world).
pub fn spawn_save_notice(mut commands: Commands, mut notice: ResMut<SaveNotice>) {
    *notice = SaveNotice::default();
    let lane = commands
        .spawn((
            DespawnOnExit(crate::AppState::InGame),
            Node {
                position_type: PositionType::Absolute,
                width: Val::Percent(100.0),
                top: Val::Px(96.0),
                justify_content: JustifyContent::Center,
                ..default()
            },
            GlobalZIndex(70),
        ))
        .id();
    commands.spawn((
        SaveNoticeNode,
        ImageNode::default(),
        Node {
            width: Val::Px(0.0),
            height: Val::Px(0.0),
            ..default()
        },
        Visibility::Hidden,
        ChildOf(lane),
    ));
}

/// Draw the message with the menu pixel font and fade it out.
pub fn show_save_notice(
    time: Res<Time>,
    mut notice: ResMut<SaveNotice>,
    mut images: ResMut<Assets<Image>>,
    mut node: Query<(&mut ImageNode, &mut Node, &mut Visibility), With<SaveNoticeNode>>,
    mut shown: Local<String>,
) {
    let Ok((mut img, mut layout, mut vis)) = node.single_mut() else {
        return;
    };
    if notice.remaining <= 0.0 {
        vis.set_if_neq(Visibility::Hidden);
        return;
    }
    notice.remaining -= time.delta_secs();
    if *shown != notice.text || img.image == Handle::default() {
        let bmp = SANS_SMALL.render(&notice.text);
        layout.width = Val::Px(bmp.width as f32 * U * 1.5);
        layout.height = Val::Px(bmp.height as f32 * U * 1.5);
        img.image = images.add(bitmap_image(&bmp));
        shown.clone_from(&notice.text);
    }
    img.color = Color::srgb(0.98, 0.86, 0.55).with_alpha((notice.remaining / 0.5).clamp(0.0, 1.0));
    vis.set_if_neq(Visibility::Inherited);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::effects::Toast;
    use game_core as gc;

    fn app(slot: Option<usize>, dir: &std::path::Path) -> App {
        let mut app = App::new();
        app.add_plugins(MinimalPlugins)
            .insert_resource(GameSim(gc::Simulation::new(
                gc::tutorial_level(),
                gc::MovementConfig::default(),
            )))
            .insert_resource(ActiveSlot {
                slot,
                chapter: 1,
                new_game: false,
            })
            .insert_resource(SaveStore {
                dir: Some(dir.to_path_buf()),
                persist: true,
            })
            .init_resource::<Toast>()
            .init_resource::<SaveNotice>()
            .add_systems(Update, save_on_chapter_end);
        app
    }

    fn set_phase(app: &mut App, phase: gc::Phase) {
        app.world_mut().resource_mut::<GameSim>().0.phase = phase;
        app.update();
    }

    fn temp(name: &str) -> std::path::PathBuf {
        let d =
            std::env::temp_dir().join(format!("crownwind-progress-{}-{name}", std::process::id()));
        let _ = std::fs::remove_dir_all(&d);
        d
    }

    #[test]
    fn chapter_end_saves_each_completion() {
        let dir = temp("each");
        let mut app = app(Some(2), &dir);
        let store = app.world().resource::<SaveStore>().clone();
        store.write(2, &new_game(1));
        app.update();
        assert_eq!(
            app.world().resource::<SaveNotice>().text,
            "",
            "no save while playing"
        );
        set_phase(&mut app, gc::Phase::Completed);
        let SlotState::Used(first) = store.load(2) else {
            panic!("slot 2 not saved")
        };
        assert_eq!((first.chapter, first.completed), (2, 1));
        assert!(first.saved_at > 1);
        assert_eq!(
            app.world().resource::<SaveNotice>().text,
            "Kaydedildi — Kayıt 2"
        );
        // Staying on the completed screen does not save again.
        std::fs::write(
            store.path(2).unwrap(),
            "chapter=1\ncompleted=1\nsaved_at=5\n",
        )
        .unwrap();
        app.update();
        assert_eq!(
            store.load(2),
            SlotState::Used(crate::saves::SaveData {
                chapter: 1,
                completed: 1,
                saved_at: 5
            })
        );
        // A subsequent completion: saved again.
        set_phase(&mut app, gc::Phase::Playing);
        set_phase(&mut app, gc::Phase::Completed);
        let SlotState::Used(again) = store.load(2) else {
            panic!()
        };
        assert!(again.saved_at > 5);
        assert_eq!(again.completed, 1);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn missing_slot_file_is_recreated_at_chapter_end() {
        let dir = temp("missing");
        let mut app = app(Some(1), &dir);
        set_phase(&mut app, gc::Phase::Completed);
        let store = app.world().resource::<SaveStore>().clone();
        assert!(matches!(store.load(1), SlotState::Used(d) if d.completed == 1));
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn save_messages_do_not_use_the_hud_font() {
        let dir = temp("font");
        let mut app = app(Some(1), &dir);
        set_phase(&mut app, gc::Phase::Completed);
        assert_eq!(app.world().resource::<Toast>().text, "");
        assert!(app.world().resource::<SaveNotice>().remaining > 0.0);
        let _ = std::fs::remove_dir_all(dir);
    }

    #[test]
    fn no_slot_no_save() {
        let dir = temp("none");
        let mut app = app(None, &dir);
        set_phase(&mut app, gc::Phase::Completed);
        assert!(!dir.exists());
        assert_eq!(app.world().resource::<SaveNotice>().text, "");
    }

    #[test]
    fn failed_write_says_so() {
        let dir = temp("fail");
        std::fs::write(&dir, "a file, not a directory").unwrap();
        let mut app = app(Some(3), &dir);
        set_phase(&mut app, gc::Phase::Completed);
        assert_eq!(app.world().resource::<SaveNotice>().text, "Kaydedilemedi");
        let _ = std::fs::remove_file(dir);
    }
}
