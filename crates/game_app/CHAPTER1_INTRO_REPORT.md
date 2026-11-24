# Chapter I intro — report

Branch: `agent/claude-chapter1-cinematic` (from `main` / v0.1.0-beta).
Design: `crates/game_bevy/docs/2026-11-24-chapter1-cinematic-design.md` ·
Plan: `crates/game_bevy/docs/2026-11-24-chapter1-cinematic-plan.md`

## What changed for the player

- **Tek Oyunculu, first time:** screen fades to black → 9-shot Ken Burns story
  (≈83 s) with subtitles → black → title card (`CROWNWIND / CHAPTER I /
  Rüzgârın Götürdüğü / Windwood Forest / Oynanış başlıyor...`) → game.
- **Skip:** first Space shows `[Space] Hikâyeyi geç` bottom-right for 4 s; Space
  again while it is visible fades to the title card. Skipping counts as seen.
- **Later times:** Tek Oyunculu → title card → game (no story).
- **Ayarlar** is enabled: `Altyazılar: Açık/Kapalı` and `Geri` (↑↓, Enter/Space,
  ←/→ toggles, Esc back, mouse hover/click). Saved immediately.
- Settings file: `~/.config/crownwind/settings.txt` (or `$XDG_CONFIG_HOME`,
  `%APPDATA%` on Windows, `CROWNWIND_SETTINGS_PATH` override).

## Changed paths

- `crates/game_bevy/src/intro/{mod,model,script,ui,placeholder}.rs` (new)
- `crates/game_bevy/src/settings.rs` (new)
- `crates/game_bevy/src/menu/{mod,model,ui,pixel_font,font_data}.rs`
- `crates/game_bevy/src/{lib,view}.rs`
- `crates/game_bevy/tools/menu_art/build_menu_art.py` (`â Â …` glyphs, `--fonts-only`)
- `crates/game_bevy/docs/` (design + plan), this report

## Commits

`a89e11e` design · `28bec99` plan · `f36b873` font · `cd2feb9` settings ·
`bd71232` script · `a188a61` timeline · `9305fa8` skip/title phases ·
`6461db0` intro screen + flow · `d8a1ce4` settings menu · `6385ccf` clippy fix ·
review fixes (shake edge, developer writes, early Space)

## Checks

- `cargo fmt --all -- --check` → clean
- `cargo clippy --workspace --all-targets -- -D warnings` → clean
- `cargo test --workspace` → all pass (game_bevy 110, game_core 97 + 1 ignored, others)
- `cargo check -p game_app` → ok
- Real runs (screenshot capture, Wayland, 1280×720):
  - full forced story: 9 placeholder shots pan/zoom, crossfades, 6→7 black cut,
    subtitles with gold speaker names and wrapping, title card, exits into game;
  - first launch + scripted double Space: hint shown, skip → title → game,
    `chapter1_seen=true` written, world check `1 game camera, 0 menu cameras, 1 player`;
  - second launch: `story skipped (seen)`, title card only, no story images loaded;
  - `subtitles=off`: no text on story frames;
  - settings panel and main menu screenshots.

## Developer switches

`CROWNWIND_FORCE_STORY=1`, `CROWNWIND_SKIP_STORY=1`,
`CROWNWIND_INTRO_FRAMES=<dir>` (+ `_STEP`), `CROWNWIND_INTRO_SPACE_AT=3,4`
(scripted Space presses), `CROWNWIND_SETTINGS_PATH=<file>`. A run with the
menu skipped or any developer switch (screenshot, autostart, menu/intro frames,
forced/skipped story, scripted Space) never writes the player's settings file,
unless `CROWNWIND_SETTINGS_PATH` names an explicit file.

## Story art

The user placed the nine images in `assets/story/` and asked Claude to move
them into the game: they now live in `assets/cinematics/chapter1/shot01–09.png`
(PNG 1672×941; the files arrived in reverse story order: shot01 = 9th file,
shot02 = 8th, shot03 = 7th, shot04 = 5th, shot05 = 3rd, shot06 = 4th,
shot07 = 6th, shot08 = 2nd, shot09 = 1st). The title-card reference
screenshot moved to `crates/game_bevy/docs/title_card_reference.png`.
Framings in `intro/script.rs` are tuned on this art and checked on a full
capture run. Still open for the integrator: an `assets/ASSET_PROVENANCE.md`
entry for the nine images (Codex-owned ledger, not edited here).

## Known limitations

- Framing centres closer to the edge than `0.5/zoom` are clamped (shot 9's
  pull-back ends almost centred).
- No audio (planned for the voice-over release).
- Story length ≈83 s (subtitle reading rule 17 chars/s); constants in
  `intro/model.rs`.
- Subtitle text uses the menu pixel font (`SANS_SMALL`); readable at 2× and up,
  small in windows under 1280×720.
- Mouse clicks on the settings panel were not exercised in a live run (no input
  injection available); keyboard paths are unit-tested.
