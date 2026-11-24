//! Chapter progress: the active save slot is written when a chapter ends
//! (never at checkpoints).

use bevy::prelude::*;

use crate::GameSim;
use crate::effects::{TOAST_DURATION, Toast};
use crate::saves::{ActiveSlot, SaveStore, SlotState, after_chapter, new_game, now_secs};

/// On the frame the chapter is completed, save the active slot and say so.
pub fn save_on_chapter_end(
    sim: Res<GameSim>,
    active: Res<ActiveSlot>,
    store: Res<SaveStore>,
    mut toast: ResMut<Toast>,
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
    toast.text = if ok {
        format!("Kaydedildi — Kayıt {slot}")
    } else {
        "Kaydedilemedi".to_string()
    };
    toast.remaining = TOAST_DURATION * 1.5;
}

#[cfg(test)]
mod tests {
    use super::*;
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
            app.world().resource::<Toast>().text,
            "",
            "no save while playing"
        );
        set_phase(&mut app, gc::Phase::Completed);
        let SlotState::Used(first) = store.load(2) else {
            panic!("slot 2 not saved")
        };
        assert_eq!((first.chapter, first.completed), (1, 1));
        assert!(first.saved_at > 1);
        assert_eq!(app.world().resource::<Toast>().text, "Kaydedildi — Kayıt 2");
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
        // R replay, finish again: saved again.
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
    fn no_slot_no_save() {
        let dir = temp("none");
        let mut app = app(None, &dir);
        set_phase(&mut app, gc::Phase::Completed);
        assert!(!dir.exists());
        assert_eq!(app.world().resource::<Toast>().text, "");
    }

    #[test]
    fn failed_write_says_so() {
        let dir = temp("fail");
        std::fs::write(&dir, "a file, not a directory").unwrap();
        let mut app = app(Some(3), &dir);
        set_phase(&mut app, gc::Phase::Completed);
        assert_eq!(app.world().resource::<Toast>().text, "Kaydedilemedi");
        let _ = std::fs::remove_file(dir);
    }
}
