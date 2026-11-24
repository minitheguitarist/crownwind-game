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

## Needed for integration (human / Codex — `assets/` is not Claude's)

Add the story art as PNG (the workspace has no WebP support), ≈1672×941, sRGB:

| file | image sent in chat |
|---|---|
| `assets/cinematics/chapter1/shot01.png` | 1 — picnic |
| `shot02.png` | 2 — kitchen |
| `shot03.png` | 3 — axe and basket at the door |
| `shot04.png` | **5** — Kael walks off, Elara at the door |
| `shot05.png` | **7** — guards watching from the trees |
| `shot06.png` | 6 — Elara taken |
| `shot07.png` | **4** — Kael returns, house wrecked |
| `shot08.png` | 8 — Kael kneeling with the flower |
| `shot09.png` | 9 — Kael sets out, dark forest |

…and an `assets/ASSET_PROVENANCE.md` entry. Until then each shot shows a
labelled placeholder (and Bevy logs "Path not found" once per shot).

## Known limitations

- Framings are first estimates; tune `CHAPTER1` framings in
  `intro/script.rs` once the real images are in. Framing centres closer to the
  edge than `0.5/zoom` are clamped, so some pans are gentler than written.
- No audio (planned for the voice-over release).
- Story length ≈83 s (subtitle reading rule 17 chars/s); constants in
  `intro/model.rs`.
- Subtitle text uses the menu pixel font (`SANS_SMALL`); readable at 2× and up,
  small in windows under 1280×720.
- Mouse clicks on the settings panel were not exercised in a live run (no input
  injection available); keyboard paths are unit-tested.
