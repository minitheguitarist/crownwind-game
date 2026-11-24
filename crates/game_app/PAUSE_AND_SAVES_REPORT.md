# Pause menu, return to menu, save slots — report

Branch: `agent/claude-chapter1-cinematic`.
Design: `crates/game_bevy/docs/2026-11-25-pause-menu-save-slots-design.md` ·
Plan: `crates/game_bevy/docs/2026-11-25-pause-menu-save-slots-plan.md`

## What the player gets

- **Tek Oyunculu → Kayıt seç** panel (in the main menu, same style as Ayarlar):
  `Kayıt 1/2/3` with `Yeni oyun`, `Chapter I · Windwood Forest · 2 saat önce`
  (prefixed `Tamamlandı ·` once finished) or `Bozuk kayıt — yalnızca silinebilir`, and `Geri`.
  - Empty slot → save file created → story → title card → game.
  - Used slot → title card → chapter start (no story).
  - `Delete`/`X` or the `Sil` button → `Kayıt N silinsin mi? Bu geri alınamaz.`
    `[Vazgeç] [Sil]`, `Vazgeç` by default, Esc cancels.
- **Esc in game** (also on the chapter-complete screen, and on window focus loss):
  game stops, dims, and a dark glass panel with a gold diagonal edge slides in from the left:
  `Oyun duraklatıldı` / `Devam et` / `Ayarlar` / `Ana menüye dön`
  (`Kaydedilmemiş ilerleme kaybolur` under the last one while highlighted). Ayarlar shows
  the subtitle toggle in place. `R` is ignored while paused; the key that resumes never jumps.
- **Ana menüye dön** fades to black, removes the whole game world and opens the main
  menu; playing again rebuilds everything from the chosen slot.
- **Chapter end** (reaching the level goal) saves the active slot:
  `Kaydedildi — Kayıt N` (or `Kaydedilemedi`). Chapter I finished → slot shows
  `Tamamlandı` and replays Chapter I until Chapter II exists.
- Victory panel hint: `R  Tekrar oyna      Esc  Menü`. The old English "Paused" panel is gone.

## Files

- New: `crates/game_bevy/src/{saves,lifecycle,progress}.rs`, `src/pause/{mod,model,ui}.rs`,
  `src/menu/saves_ui.rs`.
- Changed: `src/{lib,settings,view,hud,world,background,effects}.rs`,
  `src/intro/mod.rs`, `src/menu/{mod,model,ui}.rs`.

Save files: `~/.config/crownwind/saves/kayit1.txt` … `kayit3.txt`
(`chapter=`, `completed=`, `saved_at=` Unix seconds); written via temp file + rename.

## Checks

- `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace` (game_bevy 150, game_core 97 + 1 ignored, others), `cargo check -p game_app`: clean.
- Live runs (`CROWNWIND_SAVES_DIR` scratch dir):
  - new game in slot 1 → slot file `chapter=1 completed=0` written → story (scripted skip) →
    game, world check `1 game camera, 0 menu cameras, 0 intro cameras, 1 player`;
  - same slot again → `story skipped (saved game)` → game, world check passes;
  - screenshots: pause menu, pause warning line, save panel (used/empty/corrupt), delete prompt,
    normal game with menu skipped.
- Re-entering the game three times is covered by a headless test that runs the real
  world-building systems (no growth, no game entities left after leaving).

## Developer switches

`CROWNWIND_MENU_AUTOSTART=<s>` now opens Kayıt seç once per run; add
`CROWNWIND_SLOT=<1..3>` to play that slot. `CROWNWIND_SAVES_DIR=<dir>` (or
`CROWNWIND_SETTINGS_PATH`) points saves elsewhere and allows writing in developer runs;
otherwise developer runs never write or delete saves. `CROWNWIND_PAUSED=1` opens the pause menu.

## Known limits

- Chapter end = the level goal; Chapter I is one level.
- "Ana menüye dön" and mouse clicks in the new panels were verified by unit tests and
  screenshots, not by a live key/mouse run (no input injection on Wayland) — please try them.
- Bug found and fixed on the way: the game view did not refit when the game camera was rebuilt
  with an unchanged window size (would have shown a wrong viewport after returning from the menu).
