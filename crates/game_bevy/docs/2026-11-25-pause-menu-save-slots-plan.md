# Pause Menu, Return to Menu and Save Slots — Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Esc pause menu (slides in from the left, diagonal edge) with Devam et / Ayarlar / Ana menüye dön; a full game-world teardown so the main menu can be re-entered; three save slots chosen from the main menu, the story playing for a new slot, saving at chapter end, deletable with confirmation.

**Architecture:** Pure, tested models (`saves.rs`, `pause/model.rs`, menu `SavesPanel` rules) with thin Bevy layers. The game world is scoped with `DespawnOnExit(AppState::InGame)` and rebuilt from `ActiveSlot` on every `OnEnter(InGame)`. Pause stays inside `InGame` using `Simulation::paused`.

**Tech Stack:** Rust, Bevy `=0.20.1`, menu pixel fonts (`menu/font_data.rs`), std only (no new crates).

**Spec:** `crates/game_bevy/docs/2026-11-25-pause-menu-save-slots-design.md`

## Global Constraints

- Bevy `=0.20.1`; root `Cargo.toml`/`Cargo.lock`, `assets/`, `content/`, `docs/contracts/` unchanged; no new dependency.
- Only `crates/game_core/**`, `crates/game_bevy/**`, `crates/game_app/**` change.
- UI strings exactly as in the spec (Turkish): `Oyun duraklatıldı`, `Devam et`, `Ayarlar`, `Ana menüye dön`, `Kaydedilmemiş ilerleme kaybolur`, `Kayıt seç`, `Kayıt N`, `Yeni oyun`, `Bozuk kayıt — yalnızca silinebilir`, `Tamamlandı`, `Kayıt N silinsin mi? Bu geri alınamaz.`, `Vazgeç`, `Sil`, `Geri`, `Kaydedildi — Kayıt N`, `Kaydedilemedi`.
- Save files `kayit1.txt`…`kayit3.txt`, keys `chapter`, `completed`, `saved_at` (Unix seconds). Dir priority: `CROWNWIND_SAVES_DIR` → `<parent of CROWNWIND_SETTINGS_PATH>/saves` → `<settings dir>/saves`.
- Developer runs never write/delete saves unless an explicit dir (`CROWNWIND_SAVES_DIR` or `CROWNWIND_SETTINGS_PATH`) is given.
- All animation and timing on `Time<Real>`; nothing depends on frame rate.
- Every new glyph used in UI text must exist in `SANS_SMALL`/`SERIF` (test it).
- No AI attribution lines in commits.
- After each task: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings` (check the exit code, not grep output), `cargo test --workspace`.

## Review Focus

1. **Re-entering the game several times (menu → game → menu → game ×3):** exactly one game camera, one player, one HUD; sim time restarts at 0 → Task 3 `reentry_rebuilds_world_once` (loops 3 times).
2. **Save file half-written / garbage / empty / BOM:** slot shows `Corrupt` (or valid), never panics, never overwritten silently → Task 1 parse tests.
3. **Enter/Space used to pick `Devam et`:** must not become a jump on the next game frame → Task 5 `resume_swallows_keys`.
4. **Deleting while the confirm box is up and the player presses Esc or Enter fast:** Esc cancels, default is `Vazgeç`, only the asked slot is deleted → Task 6 `delete_confirm_defaults_to_cancel`.
5. **Chapter end reached twice in one session (R replay, finish again):** save written each time, no duplicate story, `completed` stays 1 → Task 7 `chapter_end_saves_each_completion`.

---

### Task 1: Save slots model and files (`saves.rs`)

**Files:** Create `crates/game_bevy/src/saves.rs`; modify `crates/game_bevy/src/lib.rs` (`pub mod saves;`, add `saves::SavesPlugin` before `MenuPlugin`).

**Interfaces — Produces:**
```rust
pub const SLOTS: usize = 3;
pub const LAST_CHAPTER: u32 = 1;
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SaveData { pub chapter: u32, pub completed: u32, pub saved_at: u64 }
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SlotState { Empty, Used(SaveData), Corrupt }
pub fn parse_save(text: &str) -> Option<SaveData>        // None = corrupt; strips leading U+FEFF; CRLF ok; chapter missing/0 → None; completed missing → 0; saved_at missing → 0
pub fn serialize_save(d: &SaveData) -> String           // "chapter=1\ncompleted=0\nsaved_at=123\n"
pub fn new_game(now: u64) -> SaveData                   // chapter 1, completed 0
pub fn after_chapter(d: &SaveData, finished: u32, now: u64) -> SaveData  // completed=max, chapter=min(finished+1, LAST_CHAPTER)
pub fn relative_age(now: u64, then: u64) -> String      // "az önce" <60s, "N dakika önce" <1h, "N saat önce" <24h, "dün" <48h, "N gün önce"; then>now → "az önce"
pub fn chapter_label(chapter: u32) -> &'static str      // 1 → "Chapter I · Windwood Forest"
pub fn saves_dir_from(get: impl Fn(&str) -> Option<String>, windows: bool) -> Option<PathBuf>
pub fn may_persist_saves(get: impl Fn(&str) -> Option<String>) -> bool   // settings::may_persist || CROWNWIND_SAVES_DIR set
#[derive(Resource, Debug, Clone)]
pub struct SaveStore { pub dir: Option<PathBuf>, pub persist: bool }
impl SaveStore {
    pub fn path(&self, slot: usize) -> Option<PathBuf>  // slot 1..=3 → dir/kayitN.txt
    pub fn load(&self, slot: usize) -> SlotState
    pub fn load_all(&self) -> [SlotState; SLOTS]
    pub fn write(&self, slot: usize, d: &SaveData) -> bool   // temp file + rename; persist=false → true w/o writing; error → warn!, false
    pub fn delete(&self, slot: usize) -> bool                // persist=false → no-op true
}
pub fn now_secs() -> u64                                  // SystemTime UNIX_EPOCH
/// Slot chosen in the menu; None in menu-skipping runs.
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
pub struct ActiveSlot { pub slot: Option<usize>, pub chapter: u32, pub new_game: bool }
pub struct SavesPlugin;  // inserts SaveStore (persist = initial_state()==MainMenu && may_persist_saves(env)) and ActiveSlot { slot: None, chapter: 1, new_game: false }
```

- [ ] **Step 1: Failing tests** (`saves.rs`):
```rust
#[test] fn round_trip_and_format() {
    let d = SaveData { chapter: 1, completed: 1, saved_at: 1_795_636_200 };
    assert_eq!(parse_save(&serialize_save(&d)), Some(d.clone()));
    assert_eq!(serialize_save(&new_game(5)), "chapter=1\ncompleted=0\nsaved_at=5\n");
}
#[test] fn corrupt_inputs() {
    assert_eq!(parse_save(""), None);
    assert_eq!(parse_save("garbage"), None);
    assert_eq!(parse_save("chapter=0\n"), None);
    assert_eq!(parse_save("chapter=x\n"), None);
    assert_eq!(parse_save("\u{feff}chapter=1\r\ncompleted=1\r\n"), Some(SaveData { chapter: 1, completed: 1, saved_at: 0 }));
}
#[test] fn chapter_end_rule() {
    let d = after_chapter(&new_game(1), 1, 9);
    assert_eq!(d, SaveData { chapter: 1, completed: 1, saved_at: 9 });
    assert_eq!(after_chapter(&d, 1, 10).completed, 1);
}
#[test] fn relative_ages() {
    let n = 1_000_000;
    assert_eq!(relative_age(n, n - 10), "az önce");
    assert_eq!(relative_age(n, n - 5 * 60), "5 dakika önce");
    assert_eq!(relative_age(n, n - 2 * 3600), "2 saat önce");
    assert_eq!(relative_age(n, n - 30 * 3600), "dün");
    assert_eq!(relative_age(n, n - 3 * 86_400), "3 gün önce");
    assert_eq!(relative_age(n, n + 50), "az önce");
}
#[test] fn dir_priority_and_persist() {
    // env(...) helper as in settings.rs tests
    assert_eq!(saves_dir_from(env(&[("CROWNWIND_SAVES_DIR", "/s"), ("HOME", "/h")]), false), Some("/s".into()));
    assert_eq!(saves_dir_from(env(&[("CROWNWIND_SETTINGS_PATH", "/x/set.txt")]), false), Some("/x/saves".into()));
    assert_eq!(saves_dir_from(env(&[("HOME", "/h")]), false), Some("/h/.config/crownwind/saves".into()));
    assert!(!may_persist_saves(env(&[("CROWNWIND_FORCE_STORY", "1")])));
    assert!(may_persist_saves(env(&[("CROWNWIND_FORCE_STORY", "1"), ("CROWNWIND_SAVES_DIR", "/s")])));
}
#[test] fn store_write_load_delete() {
    // temp dir (nested, not existing); persist true
    // load(2) == Empty; write(2, new_game(7)) true; load(2) == Used(..); no "*.tmp" file left in dir
    // write corrupt text directly to kayit3.txt → load(3) == Corrupt
    // delete(2) → Empty; delete(1) on missing file → true
    // persist=false store: write/delete leave files unchanged
    // load_all() has 3 entries in slot order
}
```
- [ ] **Step 2:** `cargo test -p game_bevy --lib saves` → FAIL (missing items).
- [ ] **Step 3:** Implement. `saves_dir_from` reuses `settings::settings_path_from` parent for the default (`.../crownwind/settings.txt` → `.../crownwind/saves`); expose that helper if needed. `write`: write `kayitN.txt.tmp`, then `std::fs::rename`.
- [ ] **Step 4:** → PASS. **Step 5:** Commit `feat(saves): three save slots with chapter progress`.

---

### Task 2: Story follows the slot, not a global flag

**Files:** Modify `crates/game_bevy/src/settings.rs`, `intro/mod.rs`, `menu/mod.rs`, `menu/model.rs` (tests' `Settings` literals).

**Interfaces:** Consumes `ActiveSlot` (Task 1). `Settings` becomes `{ subtitles: bool }` only; `serialize` → `"subtitles=on\n"`; `parse` ignores `chapter1_seen` (unknown key). `intro::story_requested(new_game: bool) -> bool` = `model::story_should_play(!new_game, force, skip)`. `IntroEvent::StoryEnded` no longer touches settings.

- [ ] **Step 1: Failing tests:** in `settings.rs` update `round_trip`/`defaults` to the one-field struct and add
```rust
#[test] fn old_seen_key_is_ignored() { assert_eq!(parse("subtitles=off\nchapter1_seen=true\n"), Settings { subtitles: false }); }
```
in `intro/mod.rs` replace `space_twice_reaches_title_and_marks_seen` with `space_twice_reaches_title` (asserts phase only) and `title_card_leads_into_game` drops the seen assert.
- [ ] **Step 2:** `cargo test -p game_bevy --lib` → FAIL (struct field). **Step 3:** Implement; `setup_intro` reads `Res<ActiveSlot>`; menu `preload_game_art` preloads story art when **any** slot is `Empty` (`SaveStore::load_all`) or `CROWNWIND_FORCE_STORY=1`. **Step 4:** PASS. **Step 5:** Commit `refactor(intro): story plays for a new save slot`.

---

### Task 3: Game world lifecycle (teardown and rebuild)

**Files:** Modify `crates/game_bevy/src/lib.rs`, `world.rs`, `background.rs`, `view.rs`, `hud.rs`, `effects.rs`, `readiness.rs`, `menu/mod.rs`, `review.rs` (only if it spawns entities).

**Interfaces — Produces:**
```rust
// lib.rs
pub fn level_for_chapter(chapter: u32) -> gc::Level          // 1 (and any other) → gc::tutorial_level()
fn build_sim(active: Res<ActiveSlot>, mut commands: Commands)  // OnEnter(InGame), first in the chain: inserts GameSim(Simulation::new(level, MovementConfig::default())); review mode keeps review::review_level()
fn reset_game_resources(mut commands: Commands)               // OnExit(InGame)
impl SceneReady { pub fn reset(&mut self) }                   // readiness.rs: back to Default
```
- Every entity spawned by `world::spawn_level` (incl. `rect_sprite`), `background::spawn_backdrop`, `view::spawn_camera`, `hud::spawn_hud` (all root nodes), `effects` particles/dust, `menu::spawn_game_fade_in` gets `DespawnOnExit(AppState::InGame)`.
- `reset_game_resources` resets: `ArtHandles`, `ArtReady`, `SceneReady` (via `reset`), `Toast`, `ScreenFlash`, `BestTime`, `Guide`; removes `FollowCam`, `ForestOrigin`.
- `GameSim` is no longer inserted in `GamePlugin::build`; `OnEnter(InGame)` systems are `(build_sim, (world::spawn_level, background::spawn_backdrop, view::spawn_camera, hud::spawn_hud)).chain()`; `review::setup_review` stays `.after(world::spawn_level)`. Debug env hooks that read `GameSim` at `PostStartup` (`debug.rs`, `review::apply_review_env`) must still find it when the menu is skipped — `OnEnter(initial state)` runs before `Startup`, so they do; verify with `CROWNWIND_SKIP_MENU=1` run.
- `OnEnter(MainMenu)` adds `reset_menu_flags` first: `MenuReady(false)`, `MenuTransition::default()`, `MenuModel::default()`.
- `log_single_world_once`: `Local<bool>` → reset on `OnExit(InGame)` (use a resource `WorldChecked(bool)`), and count `IntroCamera` in the failure condition.

- [ ] **Step 1: Failing test** (`lib.rs` tests, MinimalPlugins + StatesPlugin + `AssetPlugin` + `ImagePlugin` as needed; if full sprite spawning is impractical headless, register only a probe system that spawns one entity tagged like the real ones plus `build_sim`/`reset_game_resources`):
```rust
#[test] fn reentry_rebuilds_world_once() {
    // for _ in 0..3: set InGame, update×2, assert count of entities with DespawnOnExit<AppState> == first_count,
    //   GameSim.elapsed == 0 right after entering; set MainMenu, update, assert that count == 0 and FollowCam absent
}
#[test] fn level_for_chapter_is_tutorial() { assert_eq!(level_for_chapter(1).bounds(), gc::tutorial_level().bounds()); }
```
- [ ] **Step 2:** → FAIL. **Step 3:** Implement. **Step 4:** PASS + `cargo check -p game_app`.
- [ ] **Step 5: Live check:** `CROWNWIND_SKIP_MENU=1 CROWNWIND_SCREENSHOT=/tmp/cw-skip.png cargo run -p game_app` still produces a normal game screenshot (debug paths intact).
- [ ] **Step 6:** Commit `feat(game): scope the game world to InGame and rebuild it on entry`.

---

### Task 4: Pause model (`pause/model.rs`)

**Files:** Create `crates/game_bevy/src/pause/mod.rs` (module shell), `pause/model.rs`; `lib.rs` `pub mod pause;`.

**Interfaces — Produces:**
```rust
pub const SLIDE_IN: f32 = 0.22; pub const SLIDE_OUT: f32 = 0.16; pub const DIM: f32 = 0.45;
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum PauseItem { Resume, Settings, MainMenu }
impl PauseItem { pub const ALL: [PauseItem; 3]; pub fn label(self) -> &'static str }   // "Devam et", "Ayarlar", "Ana menüye dön"
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub enum PauseScreen { #[default] Main, Settings }
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum PauseEvent { Opened, Resumed, ToMainMenu }
#[derive(bevy::prelude::Resource, Debug, Clone, Default)]
pub struct PauseModel { pub open: bool, pub screen: PauseScreen, pub selected: usize, pub settings_selected: usize, pub slide: f32 /* 0 hidden … 1 shown */, pub leaving: bool }
impl PauseModel {
    pub fn can_open(phase: game_core::Phase) -> bool           // Playing | Completed
    pub fn open(&mut self) -> Option<PauseEvent>               // no-op if open; resets screen/selection
    pub fn press_escape(&mut self, phase: game_core::Phase) -> Option<PauseEvent>  // closed+can_open → Opened; open Main → Resumed; open Settings → back to Main (None)
    pub fn navigate(&mut self, delta: i32)                     // wraps; Settings screen uses settings_selected over menu::model::SettingsItem::ALL
    pub fn confirm(&mut self) -> Option<PauseConfirm>          // Main: Resume→Resumed event, Settings→screen=Settings, MainMenu→leaving=true + ToMainMenu; Settings screen: Subtitles→ToggleSubtitles, Back→Main
    pub fn tick(&mut self, dt: f32)                            // slide toward open?1:0 at 1/SLIDE_IN or 1/SLIDE_OUT per s
    pub fn panel_offset(&self, width: f32) -> f32              // -(1-ease_out(slide))*width
    pub fn dim_alpha(&self) -> f32                             // DIM * ease_out(slide)
    pub fn shows_progress_warning(&self) -> bool               // open && Main && selected == MainMenu
}
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum PauseConfirm { Event(PauseEvent), ToggleSubtitles }
```
- [ ] **Step 1: Failing tests:**
```rust
#[test] fn escape_opens_only_in_play_or_completed() {
    let mut m = PauseModel::default();
    assert_eq!(m.press_escape(Phase::Dying { remaining: 0.3 }), None); assert!(!m.open);
    assert_eq!(m.press_escape(Phase::Completed), Some(PauseEvent::Opened)); assert!(m.open);
    assert_eq!(m.press_escape(Phase::Completed), Some(PauseEvent::Resumed)); assert!(!m.open);
}
#[test] fn settings_sub_screen_escape_goes_back() { /* open, navigate(1), confirm → screen Settings; press_escape → screen Main, still open */ }
#[test] fn confirm_items() { /* Resume → Event(Resumed) & closed; MainMenu → Event(ToMainMenu) & leaving; Settings screen confirm on Subtitles → ToggleSubtitles; Back → Main */ }
#[test] fn slide_is_time_based() { /* open; tick(SLIDE_IN/2) ≈ half; any split of SLIDE_IN into 1/30, 1/144 steps reaches 1.0; panel_offset(200) == -200 when closed, 0 when shown; dim_alpha 0..DIM */ }
#[test] fn warning_only_on_main_menu_item() { /* selected 2 on Main → true; other items or Settings screen → false */ }
#[test] fn labels_have_glyphs() { /* all PauseItem labels, "Oyun duraklatıldı", "Kaydedilmemiş ilerleme kaybolur", hint line in SERIF/SANS_SMALL */ }
```
- [ ] **Step 2:** FAIL. **Step 3:** Implement (`ease_out(x) = 1 - (1-x)^3`). **Step 4:** PASS. **Step 5:** Commit `feat(pause): pause menu rules`.

---

### Task 5: Pause menu screen and wiring

**Files:** Modify `pause/mod.rs` (plugin + systems), create `pause/ui.rs`; modify `lib.rs` (`control_keys`: Esc removed — R only and ignored while paused; `pause_on_focus_loss` → opens the menu; add `PausePlugin`), `hud.rs` (remove `PausePanel`; victory hint `R  Tekrar oyna      Esc  Menü`, `Course complete!`/`Press R…` copy unchanged otherwise), `debug.rs` (`CROWNWIND_PAUSED=1` opens the pause menu), `menu/ui.rs` (extract shared settings-row rendering if useful).

**Interfaces — Produces:**
```rust
pub struct PausePlugin;   // init PauseModel; OnEnter(InGame) reset model; Update (run_if InGame): pause_input, pause_animate, pause_apply_sim, pause_ui_refresh, pause_leave; OnExit(InGame) reset
pub fn diagonal_panel(width_top: u32, width_bottom: u32, height: u32) -> Bitmap  // ui.rs: fill GLASS_ACTIVE-like rgba, 1px gold line along the slanted right edge
```
- Behaviour: `Opened` → `sim.set_paused(true)`; `Resumed` → `set_paused(false)` and `ButtonInput::<KeyCode>::clear()` (same as `intro::swallow_pressed_keys`); `ToggleSubtitles` → flip `Settings.subtitles` + `SettingsStore::save`; `ToMainMenu` → a black full-screen node fades 0→1 over `menu::FADE_OUT` (`Time<Real>`), then `NextState(AppState::MainMenu)`.
- Layout (640×360 units, `UiScale` from `view::ui_scale_for`, same as menu): dim overlay full screen `rgba(0,0,0,dim_alpha)`; panel node `left = panel_offset(230)`, top 0, height 100%, width 230, `ImageNode(diagonal_panel(230,190,360))`; inner column `left 24, top 62`: title `Oyun duraklatıldı` (SERIF, gold) margin-bottom 18, three buttons in the main-menu button style (`BUTTON_W×BUTTON_H`, glass/trim colors, gold diamond marker), the warning line (SANS_SMALL, dim) under `Ana menüye dön` when `shows_progress_warning`, bottom hint `↑↓ Seç   Enter Onayla   Esc Devam` (SANS_SMALL) at `bottom 18`. Settings screen swaps the three buttons for `Altyazılar: …` / `Geri` with the same visuals. Mouse: hover selects, left click confirms. UI entities carry `DespawnOnExit(AppState::InGame)`, `GlobalZIndex(80)`.
- [ ] **Step 1: Failing tests** (`pause/mod.rs`, app with MinimalPlugins + StatesPlugin, `GameSim` with `gc::tutorial_level()`, `Settings`, `SettingsStore{persist:false}`, state `InGame`):
```rust
#[test] fn esc_pauses_and_resumes_sim() { /* press Esc → model.open && sim.is_paused(); press Esc → !paused */ }
#[test] fn resume_swallows_keys() { /* open; press Space+Enter together on Resume → after update, ButtonInput just_pressed(Space) is false for the frame gameplay runs */ }
#[test] fn main_menu_item_leaves_to_menu() { /* open, navigate to MainMenu, Enter, run updates for FADE_OUT+0.1 s (ManualDuration) → State == MainMenu */ }
#[test] fn r_does_nothing_while_paused() { /* sim.elapsed before/after R while open unchanged & still paused */ }
#[test] fn diagonal_panel_shape() { /* width 230, height 360; top row opaque up to x≈229, bottom row opaque up to ≈189 then transparent; gold pixels on the edge */ }
```
- [ ] **Step 2:** FAIL. **Step 3:** Implement. **Step 4:** PASS.
- [ ] **Step 5: Visual check:** `CROWNWIND_SKIP_MENU=1 CROWNWIND_PAUSED=1 CROWNWIND_SCREENSHOT=<scratch>/pause.png CROWNWIND_SCREENSHOT_AT=2.5 cargo run -p game_app` → panel left, diagonal edge, dimmed game, Turkish labels. Also capture with a temporary, reverted patch selecting `Ana menüye dön` to see the warning line.
- [ ] **Step 6:** Commit `feat(pause): sliding pause menu with settings and return to menu`.

---

### Task 6: Save slot panel in the main menu

**Files:** Modify `menu/model.rs`, `menu/ui.rs`, `menu/mod.rs`.

**Interfaces — Consumes:** `SaveStore`, `SlotState`, `ActiveSlot`, `relative_age`, `chapter_label`, `now_secs` (Task 1). **Produces:**
```rust
// menu/model.rs
pub enum MenuAction { StartSinglePlayer /* now: open saves */, OpenSettings }   // StartSinglePlayer renamed OpenSaves
pub enum MenuScreen { Main, Settings, Saves }
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum SavesAction { Play { slot: usize, new_game: bool }, AskDelete(usize), Back }
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum ConfirmChoice { Cancel, Delete }
// MenuModel fields: saves_selected: usize (0..=3, 3 = Geri), confirm_delete: Option<usize>, confirm_choice: ConfirmChoice
impl MenuModel {
    pub fn open_saves(&mut self); pub fn close_saves(&mut self)            // close → Main, selected 0
    pub fn saves_navigate(&mut self, delta: i32)
    pub fn saves_activate(&self, slots: &[SlotState; 3]) -> Option<SavesAction>   // Empty→Play new; Used→Play old; Corrupt→None; Geri→Back
    pub fn saves_delete_key(&mut self, slots: &[SlotState; 3])            // Used/Corrupt selected → confirm_delete = Some(n), choice Cancel
    pub fn confirm_navigate(&mut self); pub fn confirm_escape(&mut self)  // toggle choice; escape → confirm_delete None
    pub fn confirm_accept(&mut self) -> Option<usize>                    // Delete → Some(slot) & close; Cancel → None & close
}
pub fn slot_lines(index: usize, state: &SlotState, now: u64) -> (String, String)
// ("Kayıt 1","Yeni oyun") | ("Kayıt 1","Chapter I · Windwood Forest · 2 saat önce") | completed≥1 → second line prefixed "Tamamlandı · " | Corrupt → ("Kayıt 1","Bozuk kayıt — yalnızca silinebilir")
```
- UI: `MenuScreen::Saves` panel in the same column as Settings: title `Kayıt seç`, three two-line buttons (width ≈ 300, height ≈ 34), each Used/Corrupt with a small `Sil` button at its right edge (click → AskDelete), then `Geri`. Confirm box centered over the panel: text, `[Vazgeç] [Sil]`, `Vazgeç` highlighted by default. Keys: ↑↓, Enter/Space, `Delete`/`X`, Esc (closes confirm first, else back), ←/→ in confirm. Controls hint for Saves: `↑↓ Seç   Enter Oyna   Del Sil   Esc Geri`. Slots are (re)loaded from `SaveStore` when the panel opens and after a delete.
- Dev switch `CROWNWIND_SLOT=<1..3>`: when `CROWNWIND_MENU_AUTOSTART` fires, play that slot (same path as Enter on it) instead of stopping at the Saves panel; documented in `menu/mod.rs` module docs. Test: `autostart_with_slot_plays_it`.
- Play: `new_game` → `store.write(slot, &new_game(now_secs()))`; set `ActiveSlot { slot: Some(n), chapter: data.chapter, new_game }`; then `request_start` (existing fade → Intro).
- [ ] **Step 1: Failing tests** (model + ui app tests like the existing ones; `SaveStore` on a temp dir):
```rust
#[test] fn single_player_opens_saves() { /* activate(0) == Some(OpenSaves); open_saves → screen Saves, saves_selected 0 */ }
#[test] fn slot_actions() { /* [Empty, Used, Corrupt]: 0→Play{0,new:true}, 1→Play{1,new:false}, 2→None, 3→Back */ }
#[test] fn delete_confirm_defaults_to_cancel() { /* select Used slot, delete key → confirm Some(1), choice Cancel; confirm_accept → None; delete key again, confirm_navigate → Delete; accept → Some(1); Empty slot delete key → no confirm */ }
#[test] fn slot_lines_text() { /* the four label cases incl. "Tamamlandı · Chapter I · Windwood Forest · 2 saat önce" */ }
#[test] fn keyboard_new_game_sets_active_slot_and_writes() { /* app: Enter on Tek Oyunculu, Enter on Kayıt 1 (empty) → transition.started, ActiveSlot{Some(1),1,true}, file kayit1.txt exists */ }
#[test] fn esc_closes_confirm_before_panel() { /* in confirm, Esc → confirm None, screen still Saves; Esc → Main */ }
#[test] fn saves_labels_have_glyphs() { /* every fixed string + "—" + digits */ }
```
- [ ] **Step 2:** FAIL. **Step 3:** Implement. **Step 4:** PASS.
- [ ] **Step 5: Visual check:** temporary reverted patch opening the Saves screen (as done for Settings), with a saves dir holding one Used (completed=1) and one Corrupt file; screenshot via `CROWNWIND_MENU_FRAMES`.
- [ ] **Step 6:** Commit `feat(menu): save slot panel with delete confirmation`.

---

### Task 7: Save at chapter end

**Files:** Modify `lib.rs` (or new `crates/game_bevy/src/progress.rs`), `effects.rs` toast use.

**Interfaces:** Consumes `ActiveSlot`, `SaveStore`, `after_chapter`, `now_secs`. Produces `fn save_on_chapter_end(sim: Res<GameSim>, active: Res<ActiveSlot>, store: Res<SaveStore>, mut toast: ResMut<Toast>, mut last: Local<bool>)` in the InGame Update chain after `simulate`: on the frame `sim.reached_goal()` turns true (edge), if `active.slot` is `Some(n)`: load current data (Used, else `new_game`), write `after_chapter(&d, active.chapter, now)`, toast `Kaydedildi — Kayıt N` (or `Kaydedilemedi`), `TOAST_DURATION * 1.5`. `Local` resets when the goal is no longer reached (R replay).

- [ ] **Step 1: Failing tests:**
```rust
#[test] fn chapter_end_saves_each_completion() {
    // app with GameSim whose phase is forced to Completed (use a test helper on Simulation or a tiny level), ActiveSlot{Some(2),1,false}, SaveStore temp dir persist=true:
    // update → kayit2.txt has completed=1; toast text "Kaydedildi — Kayıt 2"; set phase Playing (restart_level), update, Completed again → saved_at updated, completed still 1
}
#[test] fn no_slot_no_save() { /* ActiveSlot slot None → no file, no toast */ }
```
If `game_core::Simulation` has no way to force `Completed`, add `#[cfg(any(test, feature = "test-util"))]`-free public helper `pub fn force_complete(&mut self)` documented "test/debug only" in `game_core` (Claude-owned), with its own unit test.
- [ ] **Step 2:** FAIL. **Step 3:** Implement. **Step 4:** PASS. **Step 5:** Commit `feat(saves): save the slot at chapter end`.

---

### Task 8: End-to-end checks and report

**Files:** Create `crates/game_app/PAUSE_AND_SAVES_REPORT.md`.

- [ ] **Step 1:** fmt / clippy (exit code) / `cargo test --workspace` / `cargo check -p game_app` all clean.
- [ ] **Step 2:** Live runs with `CROWNWIND_SAVES_DIR=<scratch>/saves CROWNWIND_SETTINGS_PATH=<scratch>/s.txt` (explicit dirs → writes allowed):
  - with `CROWNWIND_MENU_AUTOSTART=0.3 CROWNWIND_SLOT=1 CROWNWIND_INTRO_SPACE_AT=2,2.5` a scripted run covers: new slot → story (scripted skip) → game → `CROWNWIND_PAUSED`-style open of pause → Ana menüye dön → menu again. Verify logs: world check passes on each entry, `kayit1.txt` exists with `chapter=1`.
  - second run with the same slot: no story, title card only.
- [ ] **Step 3:** Report: what changed, paths, commits, checks, dev switches, rulings, known limits (chapter end = level goal; one chapter only).
- [ ] **Step 4:** Commit `docs: pause menu and save slots report`.
