# Chapter I Intro — Uygulama Planı

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** "Tek Oyunculu" → (yalnızca ilk sefer) 9 sahnelik Ken Burns sinematiği + altyazı, iki aşamalı Space ile atlama → başlık kartı → oyun; Ayarlar menüsünde altyazı aç/kapa; ayarlar diske kaydedilir.

**Architecture:** Yeni `AppState::Intro` (MainMenu ile InGame arası). Tüm zamanlama/kadraj/atlama kuralları `game_bevy/src/intro/model.rs` içinde motor bağımsız saf kod; senaryo `intro/script.rs` sabit tablosu; Bevy katmanı `intro/mod.rs` yalnızca modelin çıktısını sprite/UI'ye uygular. Ayarlar `settings.rs` (anahtar=değer dosyası, bağımlılık yok).

**Tech Stack:** Rust, Bevy `=0.20.1`, mevcut piksel font (`menu/pixel_font.rs`, `menu/font_data.rs`), Python+PIL (yalnızca font üretimi).

**Spec:** `crates/game_bevy/docs/2026-11-24-chapter1-cinematic-design.md`

## Global Constraints

- Bevy `=0.20.1`; kök `Cargo.toml`, `Cargo.lock`, `assets/`, `content/`, `docs/contracts/` değişmez; yeni crate bağımlılığı yok.
- Yalnızca `crates/game_core/**`, `crates/game_bevy/**`, `crates/game_app/**`, `docs/reports/claude-first-shift.md` değişir.
- Görseller PNG: `cinematics/chapter1/shot01.png` … `shot09.png` (asset köküne göre). Yoksa kodla yer tutucu.
- Sinematik görselleri lineer örneklemeyle yüklenir (global varsayılan nearest).
- Tüm zaman `Time<Real>` gerçek saniyesi; görsel durum zamanın saf fonksiyonu.
- Altyazı metni tasarım belgesindeki/kullanıcının verdiği metinle birebir aynı; gizemleri açan ek metin yok.
- Commit mesajlarına AI co-author/"Generated with" satırı eklenmez.
- Her görevin sonunda: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace` (komutlar repo kökünden).

## Review Focus

1. **Pencere oranı 16:9 değil (ör. 1280×1024, ultra geniş):** görsel yine pencereyi tamamen kaplamalı, siyah kenar ya da görsel dışı alan görünmemeli → Task 4 `layer_rect_covers_view_for_any_aspect` testi.
2. **Sinematik görseli yüklenemedi / dosya yok:** sinematik takılmadan yer tutucuyla oynamalı → Task 6 `pick_image_falls_back_on_failure` testi.
3. **Ayar dosyası bozuk, boş, CRLF satır sonlu veya dizini yok:** varsayılanlar, çökme yok; dizin yoksa oluşturulur → Task 2 testleri.
4. **Space menüde basılı tutulurken Intro başlar / başlık kartında Space'e basılıp oyuna girilir:** basılı tutmak işareti göstermemeli (yalnızca yeni basış), oyunun ilk karesinde zıplama olmamalı → Task 5 `held_space_does_not_count` ve Task 6 `entering_game_swallows_pressed_keys` testleri.
5. **İşaret görünürken süre dolmak üzereyken Space (4.0 sn sınırı):** sınırın tam üstünde davranış tutarlı (≤ 4.0 sn → atla) → Task 5 `skip_on_hint_boundary` testi.

---

### Task 1: Eksik font glifleri (`â Â ' …`) ve `wrap`

**Files:**
- Modify: `crates/game_bevy/tools/menu_art/build_menu_art.py` (CHARSET ≈ satır 547; `__main__` ≈ satır 681)
- Modify (regenerate): `crates/game_bevy/src/menu/font_data.rs`
- Modify: `crates/game_bevy/src/menu/pixel_font.rs`

**Interfaces:**
- Produces: `PixelFont::wrap(&self, text: &str, first_max: u32, max: u32) -> Vec<String>` — kelime bazlı satır kaydırma; ilk satır `first_max`, sonrakiler `max` piksel. Tek kelime sınırdan uzunsa kendi satırına konur (bölünmez).

- [ ] **Step 1: Failing tests** (`pixel_font.rs` tests):
```rust
#[test]
fn subtitle_glyphs_exist() {
    for ch in ['â', 'Â', '\'', '…'] {
        assert!(SANS_SMALL.glyph(ch).is_some(), "SANS_SMALL {ch:?}");
        assert!(SERIF.glyph(ch).is_some(), "SERIF {ch:?}");
    }
}
#[test]
fn wrap_respects_widths() {
    let lines = SANS_SMALL.wrap("Dünyanın unuttuğu bir ormanda, iki insan kendilerine küçük bir dünya kurmuştu.", 120, 200);
    assert!(lines.len() >= 2);
    assert!(SANS_SMALL.measure(&lines[0]) <= 120);
    for l in &lines[1..] { assert!(SANS_SMALL.measure(l) <= 200); }
    assert_eq!(lines.join(" "), "Dünyanın unuttuğu bir ormanda, iki insan kendilerine küçük bir dünya kurmuştu.");
    assert_eq!(SANS_SMALL.wrap("", 100, 100), Vec::<String>::new());
    assert_eq!(SANS_SMALL.wrap("Uzuuuuuuuuuunkelime", 5, 5), vec!["Uzuuuuuuuuuunkelime".to_string()]);
}
```
- [ ] **Step 2:** `cargo test -p game_bevy pixel_font` → FAIL (glif yok, `wrap` yok).
- [ ] **Step 3:** CHARSET'e `"âÂ'…"` ekle (`'` zaten 33–126 aralığında; yalnızca `âÂ…` eklenecek — testte `'` de doğrulanır). Script'e `--fonts-only` bayrağı ekle: `if "--fonts-only" in sys.argv: write_font_data(); sys.exit(0)` (`main()`'den önce; `assets/` altına hiçbir şey yazmaz). Çalıştır: `python3 crates/game_bevy/tools/menu_art/build_menu_art.py --fonts-only` (repo kökünden). `git diff --stat` yalnızca `font_data.rs` ve script'i göstermeli.
- [ ] **Step 4:** `wrap`'ı yaz. `cargo test -p game_bevy pixel_font` → PASS.
- [ ] **Step 5:** Commit `feat(font): subtitle glyphs and word wrap`.

---

### Task 2: Ayarlar (`settings.rs`)

**Files:**
- Create: `crates/game_bevy/src/settings.rs`
- Modify: `crates/game_bevy/src/lib.rs` (`mod settings;` + plugin ekle)

**Interfaces:**
- Produces:
```rust
#[derive(Resource, Debug, Clone, PartialEq, Eq)]
pub struct Settings { pub subtitles: bool, pub chapter1_seen: bool }   // Default: true, false
pub fn parse(text: &str) -> Settings
pub fn serialize(s: &Settings) -> String          // "subtitles=on\nchapter1_seen=false\n"
pub fn settings_path_from(get: impl Fn(&str) -> Option<String>, windows: bool) -> Option<PathBuf>
#[derive(Resource, Debug, Clone)]
pub struct SettingsStore { pub path: Option<PathBuf>, pub persist: bool }
impl SettingsStore { pub fn load(&self) -> Settings; pub fn save(&self, s: &Settings) }  // save: persist=false → no-op; hata → warn!, panik yok; üst dizini create_dir_all
pub struct SettingsPlugin;  // Startup'tan önce (build içinde) Settings + SettingsStore ekler
```
- Kurallar: değerler `on|true|1` → true, `off|false|0` → false (büyük/küçük harf duyarsız, boşluklar kırpılır); bilinmeyen anahtar, `=`'siz satır, `#` yorum yok sayılır. Yol önceliği: `CROWNWIND_SETTINGS_PATH` → (windows) `APPDATA\crownwind\settings.txt` → `XDG_CONFIG_HOME/crownwind/settings.txt` → `HOME/.config/crownwind/settings.txt` → `None`. Plugin'de `persist = menu::initial_state() == AppState::MainMenu && std::env::var("CROWNWIND_INTRO_FRAMES").is_err()`.

- [ ] **Step 1: Failing tests:**
```rust
#[test] fn defaults() { assert_eq!(Settings::default(), Settings { subtitles: true, chapter1_seen: false }); }
#[test] fn round_trip() {
    for s in [Settings { subtitles: false, chapter1_seen: true }, Settings::default()] {
        assert_eq!(parse(&serialize(&s)), s);
    }
    assert_eq!(serialize(&Settings::default()), "subtitles=on\nchapter1_seen=false\n");
}
#[test] fn tolerant_parse() {
    assert_eq!(parse(""), Settings::default());
    assert_eq!(parse("garbage\n=\nfoo=bar\nsubtitles = OFF \r\nchapter1_seen=1\r\n"),
               Settings { subtitles: false, chapter1_seen: true });
    assert_eq!(parse("subtitles=maybe"), Settings::default());
}
#[test] fn path_priority() {
    let env = |m: &'static [(&'static str, &'static str)]| move |k: &str| m.iter().find(|(a, _)| *a == k).map(|(_, v)| v.to_string());
    assert_eq!(settings_path_from(env(&[("CROWNWIND_SETTINGS_PATH", "/x/s.txt"), ("HOME", "/h")]), false), Some("/x/s.txt".into()));
    assert_eq!(settings_path_from(env(&[("XDG_CONFIG_HOME", "/c"), ("HOME", "/h")]), false), Some("/c/crownwind/settings.txt".into()));
    assert_eq!(settings_path_from(env(&[("HOME", "/h")]), false), Some("/h/.config/crownwind/settings.txt".into()));
    assert_eq!(settings_path_from(env(&[]), false), None);
}
#[test] fn store_saves_and_loads_in_new_dir() {
    let dir = std::env::temp_dir().join(format!("crownwind-settings-{}", std::process::id())).join("nested");
    let store = SettingsStore { path: Some(dir.join("settings.txt")), persist: true };
    let s = Settings { subtitles: false, chapter1_seen: true };
    store.save(&s);
    assert_eq!(store.load(), s);
    let off = SettingsStore { persist: false, ..store.clone() };
    off.save(&Settings::default());
    assert_eq!(store.load(), s);       // persist=false yazmadı
    let _ = std::fs::remove_dir_all(dir.parent().unwrap());
}
```
- [ ] **Step 2:** `cargo test -p game_bevy settings` → FAIL.
- [ ] **Step 3:** Uygula; `lib.rs`'te `GamePlugin::build` içinde `MenuPlugin`'den önce `.add_plugins(settings::SettingsPlugin)`.
- [ ] **Step 4:** `cargo test -p game_bevy settings` → PASS.
- [ ] **Step 5:** Commit `feat(settings): persisted subtitles and story-seen flags`.

---

### Task 3: Senaryo tablosu (`intro/script.rs`)

**Files:**
- Create: `crates/game_bevy/src/intro/script.rs`, `crates/game_bevy/src/intro/mod.rs` (bu görevde yalnızca `pub mod script; pub mod model;` iskeleti), `crates/game_bevy/src/intro/model.rs` (boş)
- Modify: `crates/game_bevy/src/lib.rs` (`pub mod intro;`)

**Interfaces:**
- Produces:
```rust
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Speaker { Narrator, Kael, Elara, Guard, Commander }
impl Speaker { pub fn name(self) -> Option<&'static str> }  // None, "Kael", "Elara", "Muhafız", "Komutan"
pub struct Line { pub speaker: Speaker, pub text: &'static str }
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Framing { pub cx: f32, pub cy: f32, pub zoom: f32 }  // görsel 0–1 koordinatı, zoom ≥ 1
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Exit { Crossfade, ThroughBlack, ToBlack }
pub struct Shot {
    pub title: &'static str, pub image: &'static str, pub min_secs: f32,
    pub from: Framing, pub to: Framing, pub exit: Exit, pub punch_in: bool,
    pub lines: &'static [Line],
}
pub const CHAPTER1: &[Shot];
pub const TITLE_CARD: [&str; 5] = ["C R O W N W I N D", "CHAPTER I", "Rüzgârın Götürdüğü", "Windwood Forest", "Oynanış başlıyor..."];
```
- Değerler (kadrajlar başlangıç tahmini, gerçek görselle ayarlanacak):

| # | title | image | min | from (cx,cy,z) | to | exit | punch |
|---|---|---|---|---|---|---|---|
| 1 | Her şeyden uzakta | shot01 | 7 | .70,.45,1.15 | .30,.45,1.35 | Crossfade | – |
| 2 | Küçük mutluluklar | shot02 | 8 | .50,.75,1.25 | .45,.30,1.30 | Crossfade | – |
| 3 | Sıradan bir gün | shot03 | 7 | .30,.45,1.20 | .62,.45,1.20 | Crossfade | – |
| 4 | Son vedalaşma | shot04 | 6 | .68,.50,1.25 | .22,.40,1.30 | Crossfade | – |
| 5 | Ormandaki gölgeler | shot05 | 6 | .68,.45,1.25 | .25,.50,1.25 | Crossfade | – |
| 6 | Paramparça olan huzur | shot06 | 7 | .50,.50,1.05 | .55,.30,1.45 | ThroughBlack | ✓ |
| 7 | Sessizliğe dönüş | shot07 | 7 | .25,.35,1.30 | .70,.60,1.20 | Crossfade | – |
| 8 | Bir söz | shot08 | 9 | .55,.45,1.10 | .55,.32,1.45 | Crossfade | – |
| 9 | Yolculuğun başlangıcı | shot09 | 8 | .45,.40,1.35 | .60,.45,1.00 | ToBlack | – |

`image` tam yolu `"cinematics/chapter1/shot0N.png"`.
- Satırlar (birebir; `Narrator` = anlatıcı paragrafı):
  1. N "Dünyanın unuttuğu bir ormanda, iki insan kendilerine küçük bir dünya kurmuştu." · N "Kael ve Elara'nın sahip olduğu pek az şey vardı. Ama birbirlerine sahiptiler."
  2. Elara "Kael, elmaları biraz daha küçük doğraman gerekiyor." · Kael "Bu bir yemek hazırlığı mı, yoksa yetenek sınavı mı?" · Elara "İkisi de. Ve şu an pek iyi gitmiyorsun."
  3. Elara "Bu gece hava soğuyacak gibi. Biraz daha odun getirebilir misin?" · Kael "Elbette. Döndüğümde yemeğimiz hazır olur mu?" · Elara "Belki... Yeterince hızlı dönersen."
  4. Elara "Çok uzaklaşma, olur mu?" · Kael "Merak etme. Hava kararmadan yanında olurum."
  5. Guard "Komutanım... Sonunda onları bulduk." · Commander "Adam uzaklaşana kadar bekleyin. Kralın emrini unutmayın."
  6. Commander "Bizimle geliyorsunuz. Kralın kesin emri." · Elara "Hayır! Bırakın beni! Ben hiçbir yere gitmiyorum!" · Elara "KAEL!"
  7. Kael "Elara? Döndüm!" · N "..." · Kael "Elara...?" · Kael "ELARA!"
  8. N "Geçmişinden kaçabileceğini düşünmüştü." · N "Bir zamanlar kaybettiği her şeyi geride bırakmıştı. Şimdi ise geriye kalan tek şey de ondan alınmıştı." · Kael "Bu kez seni kaybetmeyeceğim."
  9. N "O gün Kael, ardında yalnızca bir ev bırakmadı." · N "Bir daha geri dönemeyeceği bir hayatı geride bıraktı." · Kael "Dayan Elara. Geliyorum."

- [ ] **Step 1: Failing tests:**
```rust
#[test] fn nine_shots_in_story_order() {
    assert_eq!(CHAPTER1.len(), 9);
    assert_eq!(CHAPTER1[0].title, "Her şeyden uzakta");
    assert_eq!(CHAPTER1[8].title, "Yolculuğun başlangıcı");
    let total: f32 = CHAPTER1.iter().map(|s| s.min_secs).sum();
    assert_eq!(total, 65.0);
    for (i, s) in CHAPTER1.iter().enumerate() { assert_eq!(s.image, format!("cinematics/chapter1/shot{:02}.png", i + 1)); }
    assert_eq!(CHAPTER1[5].exit, Exit::ThroughBlack); assert!(CHAPTER1[5].punch_in);
    assert_eq!(CHAPTER1[8].exit, Exit::ToBlack);
    assert_eq!(CHAPTER1.iter().map(|s| s.lines.len()).sum::<usize>(), 25);
}
#[test] fn every_character_is_renderable() {
    use crate::menu::font_data::{SANS_SMALL, SERIF};   // font_data `pub(crate) mod` yapılır
    for s in CHAPTER1 { for l in s.lines {
        for ch in l.text.chars().chain(l.speaker.name().unwrap_or("").chars()).filter(|c| *c != ' ') {
            assert!(SANS_SMALL.glyph(ch).is_some(), "{ch:?} in {:?}", l.text);
        }}}
    for t in TITLE_CARD { for ch in t.chars().filter(|c| *c != ' ') { assert!(SERIF.glyph(ch).is_some() && SANS_SMALL.glyph(ch).is_some(), "{ch:?}"); } }
}
#[test] fn framings_are_sane() {
    for s in CHAPTER1 { for f in [s.from, s.to] { assert!(f.zoom >= 1.0 && (0.0..=1.0).contains(&f.cx) && (0.0..=1.0).contains(&f.cy)); } }
}
```
- [ ] **Step 2:** `cargo test -p game_bevy intro::script` → FAIL.
- [ ] **Step 3:** Tabloyu yaz; `menu/mod.rs`'te `mod font_data;` → `pub(crate) mod font_data;`.
- [ ] **Step 4:** → PASS.
- [ ] **Step 5:** Commit `feat(intro): Chapter I script table`.

---

### Task 4: Zaman çizelgesi ve Ken Burns (`intro/model.rs`, 1. kısım)

**Files:** Modify: `crates/game_bevy/src/intro/model.rs`

**Interfaces:**
- Consumes: Task 3 `Shot`, `Framing`, `Exit`.
- Produces:
```rust
pub const LEAD_IN_BLACK: f32 = 1.0; pub const FIRST_FADE: f32 = 1.0; pub const CROSSFADE: f32 = 0.8;
pub const BLACK_OUT: f32 = 0.4; pub const BLACK_HOLD: f32 = 0.3; pub const BLACK_IN: f32 = 0.6; pub const END_FADE: f32 = 1.5;
pub const READ_CPS: f32 = 14.0; pub const READ_MIN: f32 = 1.8; pub const READ_PAD: f32 = 0.6;
pub const LINE_GAP: f32 = 0.25; pub const LINE_FADE: f32 = 0.2; pub const LINE_TAIL: f32 = 0.4;
pub const PUNCH_SECS: f32 = 1.2; pub const PUNCH_ZOOM: f32 = 1.25; pub const SHAKE_PX: f32 = 6.0;
pub fn reading_secs(text: &str) -> f32               // max(READ_MIN, chars/READ_CPS + READ_PAD)
pub struct ShotSpan { pub start: f32, pub end: f32, pub lines: Vec<(f32, f32)> }  // mutlak saniye
pub struct Timeline { pub spans: Vec<ShotSpan>, pub total: f32 }
pub struct Layer { pub shot: usize, pub alpha: f32, pub framing: Framing }
pub struct StoryFrame { pub layers: Vec<Layer>, pub black: f32, pub subtitle: Option<(usize, usize, f32)>, pub shake: (f32, f32) }
impl Timeline { pub fn build(shots: &[Shot]) -> Timeline; pub fn sample(&self, shots: &[Shot], t: f32) -> StoryFrame }
pub fn clamp_framing(f: Framing) -> Framing          // zoom ≥ 1; cx,cy ∈ [0.5/zoom, 1-0.5/zoom]
pub fn layer_rect(view: (f32, f32), image: (f32, f32), f: Framing) -> ((f32, f32), (f32, f32))  // (sprite boyutu, sprite merkez ofseti) dünya biriminde; görüntü alanı = view, merkez (0,0)
```
- Yerleşim algoritması (build): `cursor = LEAD_IN_BLACK`. Her shot için `entry` = ilk shot `FIRST_FADE`, önceki `ThroughBlack` ise `BLACK_IN`, değilse `CROSSFADE`. `need = entry + Σ reading_secs + LINE_GAP*(n-1) + LINE_TAIL`; `dur = max(min_secs, need)`; `start = cursor`, `end = start + dur`. Satırlar `start + entry`'den başlayıp ardışık (`reading_secs` + `LINE_GAP`). Sonraki `cursor`: `Crossfade` → `end - CROSSFADE`; `ThroughBlack` → `end + BLACK_HOLD`; `ToBlack` (son) → yok. `total = son.end`.
- Sample: Kadraj ilerlemesi `p = smoothstep((t-start)/(end-start))`, `clamp_framing(lerp(from,to,p))`; `punch_in` → son `PUNCH_SECS`'te zoom ×`(1 + (PUNCH_ZOOM-1)*q)` ve sarsıntı `SHAKE_PX*(1-q)` genlikli deterministik (`sin(t*53), cos(t*47)`), `q` = o aralıktaki ilerleme. Katman alfası: ilk shot `[start, start+FIRST_FADE]` 0→1; Crossfade girişli shot `[start, start+CROSSFADE]` 0→1 (alttaki önceki shot alfa 1 kalır, üstteki belirir). `black`: `t < LEAD_IN_BLACK` → 1; ThroughBlack shot'un `[end-BLACK_OUT, end]` 0→1, `[end, end+BLACK_HOLD]` 1, sonraki shot `[start, start+BLACK_IN]` 1→0; ToBlack `[end-END_FADE, end]` 0→1; `t ≥ total` → 1. Altyazı alfası satır aralığında `LINE_FADE` ile giriş/çıkış.

- [ ] **Step 1: Failing tests:**
```rust
#[test] fn reading_time_rule() { assert_eq!(reading_secs("..."), READ_MIN); assert!((reading_secs(&"a".repeat(140)) - 10.6).abs() < 1e-4); }
#[test] fn spans_cover_story_and_stretch_for_text() {
    let tl = Timeline::build(CHAPTER1);
    assert_eq!(tl.spans.len(), 9);
    assert_eq!(tl.spans[0].start, LEAD_IN_BLACK);
    for (s, shot) in tl.spans.iter().zip(CHAPTER1) {
        assert!(s.end - s.start >= shot.min_secs - 1e-4);
        assert_eq!(s.lines.len(), shot.lines.len());
        for w in s.lines.windows(2) { assert!(w[1].0 >= w[0].1 + LINE_GAP - 1e-4); }
        assert!(s.lines.last().unwrap().1 <= s.end - LINE_TAIL + 1e-4);
    }
    assert!(tl.spans[7].end - tl.spans[7].start > 9.0);   // 8. sahne uzar
    assert!((tl.spans[6].start - (tl.spans[5].end + BLACK_HOLD)).abs() < 1e-4);
    assert!((tl.spans[1].start - (tl.spans[0].end - CROSSFADE)).abs() < 1e-4);
    assert!(tl.total > 65.0 && tl.total < 100.0);
}
#[test] fn black_at_edges_and_through_black_cut() {
    let tl = Timeline::build(CHAPTER1);
    assert_eq!(tl.sample(CHAPTER1, 0.5).black, 1.0);
    assert_eq!(tl.sample(CHAPTER1, tl.total + 0.1).black, 1.0);
    let mid = tl.spans[5].end + BLACK_HOLD * 0.5;
    let f = tl.sample(CHAPTER1, mid);
    assert_eq!(f.black, 1.0);
    assert!(tl.sample(CHAPTER1, (tl.spans[2].start + tl.spans[2].end) / 2.0).black == 0.0);
}
#[test] fn crossfade_has_two_layers_top_rising() {
    let tl = Timeline::build(CHAPTER1);
    let t = tl.spans[1].start + CROSSFADE / 2.0;
    let f = tl.sample(CHAPTER1, t);
    assert_eq!(f.layers.iter().map(|l| l.shot).collect::<Vec<_>>(), vec![0, 1]);
    assert_eq!(f.layers[0].alpha, 1.0);
    assert!(f.layers[1].alpha > 0.3 && f.layers[1].alpha < 0.7);
    assert!(tl.sample(CHAPTER1, tl.spans[3].start + CROSSFADE + 0.5).layers.len() == 1);
}
#[test] fn same_time_same_frame() { let tl = Timeline::build(CHAPTER1); let a = tl.sample(CHAPTER1, 23.456); let b = tl.sample(CHAPTER1, 23.456); assert_eq!(format!("{a:?}"), format!("{b:?}")); }   // StoryFrame/Layer Debug derive
#[test] fn shake_only_during_punch_in() {
    let tl = Timeline::build(CHAPTER1);
    assert_eq!(tl.sample(CHAPTER1, tl.spans[5].start + 1.0).shake, (0.0, 0.0));
    let f = tl.sample(CHAPTER1, tl.spans[5].end - PUNCH_SECS * 0.8);
    assert!(f.shake.0.abs() + f.shake.1.abs() > 0.0 && f.shake.0.abs() <= SHAKE_PX && f.shake.1.abs() <= SHAKE_PX);
}
#[test] fn subtitle_follows_lines() {
    let tl = Timeline::build(CHAPTER1);
    let (a, b) = tl.spans[1].lines[2];
    assert_eq!(tl.sample(CHAPTER1, (a + b) / 2.0).subtitle.map(|s| (s.0, s.1, s.2)), Some((1, 2, 1.0)));
    assert_eq!(tl.sample(CHAPTER1, 0.5).subtitle, None);
}
#[test] fn clamp_keeps_view_inside_image() {
    let f = clamp_framing(Framing { cx: 0.0, cy: 1.0, zoom: 0.5 });
    assert_eq!(f.zoom, 1.0); assert_eq!((f.cx, f.cy), (0.5, 0.5));
    let g = clamp_framing(Framing { cx: 0.0, cy: 0.9, zoom: 2.0 });
    assert_eq!((g.cx, g.cy), (0.25, 0.75));
}
#[test] fn layer_rect_covers_view_for_any_aspect() {
    for view in [(1920.0, 1080.0), (1280.0, 1024.0), (3440.0, 1440.0), (800.0, 1200.0)] {
        for f in [Framing { cx: 0.5, cy: 0.5, zoom: 1.0 }, Framing { cx: 0.0, cy: 0.0, zoom: 1.4 }, Framing { cx: 1.0, cy: 1.0, zoom: 1.4 }] {
            let ((w, h), (ox, oy)) = layer_rect(view, (1672.0, 941.0), clamp_framing(f));
            assert!(ox - w / 2.0 <= -view.0 / 2.0 + 1e-3 && ox + w / 2.0 >= view.0 / 2.0 - 1e-3, "{view:?} {f:?}");
            assert!(oy - h / 2.0 <= -view.1 / 2.0 + 1e-3 && oy + h / 2.0 >= view.1 / 2.0 - 1e-3, "{view:?} {f:?}");
        }
    }
}
```
`layer_rect`: `cover = max(view.w/img.w, view.h/img.h) * zoom`; boyut = img*cover; ofset = `((0.5 - cx) * w, (cy - 0.5) * h)` (cy aşağı doğru, dünya y yukarı), sonra ofset, kenarlar view'ı kaplayacak şekilde kırpılır (oran farklı pencerede clamp_framing tek başına yetmez).
- [ ] **Step 2:** `cargo test -p game_bevy intro::model` → FAIL.
- [ ] **Step 3:** Uygula.
- [ ] **Step 4:** → PASS.
- [ ] **Step 5:** Commit `feat(intro): timeline, Ken Burns framing and crossfades`.

---

### Task 5: Fazlar, atlama ve başlık kartı (`intro/model.rs`, 2. kısım)

**Files:** Modify: `crates/game_bevy/src/intro/model.rs`

**Interfaces:**
- Produces:
```rust
pub const HINT_SECS: f32 = 4.0; pub const HINT_FADE: f32 = 0.2; pub const SKIP_FADE: f32 = 0.5;
pub const TITLE_IN: f32 = 0.6; pub const TITLE_HOLD: f32 = 3.0; pub const TITLE_OUT: f32 = 0.6; pub const TITLE_MIN: f32 = 1.0;
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum Phase { Story, SkipFade, TitleCard, Done }
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum IntroEvent { StoryEnded, EnterGame }
pub fn story_should_play(seen: bool, force: bool, skip: bool) -> bool    // !skip && (force || !seen)
#[derive(bevy::prelude::Resource, Debug, Clone)]
pub struct IntroModel { pub phase: Phase, pub story_t: f32, pub phase_t: f32, pub hint_shown_at: Option<f32>, /* + SkipFade başlangıç siyahı */ }
impl IntroModel {
    pub fn new(play_story: bool) -> Self            // false → phase TitleCard
    pub fn tick(&mut self, dt: f32, story_total: f32) -> Vec<IntroEvent>
    pub fn press_space(&mut self)                   // yalnızca yeni basışta çağrılır
    pub fn press_enter(&mut self)
    pub fn hint_alpha(&self) -> f32
    pub fn skip_black(&self, story_black: f32) -> f32   // SkipFade: story_black'ten 1'e doğrusal
    pub fn title_alpha(&self) -> f32                    // TitleCard dışında 0
}
```
- Kurallar: `Story`'de Space: işaret yok/süresi dolmuşsa `hint_shown_at = Some(story_t)`; işaret görünürken (`story_t - shown ≤ HINT_SECS`) → `SkipFade`. `story_t ≥ total` → `StoryEnded` olayı + `TitleCard`. `SkipFade` `SKIP_FADE` sonra → `StoryEnded` + `TitleCard`. `TitleCard`: `phase_t ≥ TITLE_IN+TITLE_HOLD+TITLE_OUT` → `EnterGame` + `Done`. Space/Enter TitleCard'da, `phase_t ≥ TITLE_MIN` ise `phase_t`'yi fade-out başlangıcına (`TITLE_IN+TITLE_HOLD`) ileri alır (zaten daha ilerideyse dokunmaz). Enter Story'de etkisiz. `Done`'da her şey etkisiz, olay tekrar üretilmez. `hint_alpha`: gösterimden sonra `HINT_FADE` ile 0→1, `HINT_SECS - HINT_FADE`'den sonra 1→0.

- [ ] **Step 1: Failing tests** (`tick` ile zaman ilerletmek için `fn run(m, secs) -> Vec<IntroEvent>` yardımcı: 1/60 adımlar):
```rust
#[test] fn decide_story() { assert!(story_should_play(false, false, false)); assert!(!story_should_play(true, false, false)); assert!(story_should_play(true, true, false)); assert!(!story_should_play(false, true, true)); }
#[test] fn first_space_shows_hint_second_skips() {
    let mut m = IntroModel::new(true); run(&mut m, 5.0, 80.0);
    m.press_space(); assert_eq!(m.phase, Phase::Story); run(&mut m, 0.3, 80.0); assert_eq!(m.hint_alpha(), 1.0);
    m.press_space(); assert_eq!(m.phase, Phase::SkipFade);
    let ev = run(&mut m, SKIP_FADE + 0.05, 80.0); assert_eq!(ev, vec![IntroEvent::StoryEnded]); assert_eq!(m.phase, Phase::TitleCard);
}
#[test] fn hint_expires() {
    let mut m = IntroModel::new(true); m.press_space(); run(&mut m, HINT_SECS + 0.1, 80.0);
    assert_eq!(m.hint_alpha(), 0.0); m.press_space(); assert_eq!(m.phase, Phase::Story); assert!(m.hint_alpha() < 1.0);
}
#[test] fn skip_on_hint_boundary() { let mut m = IntroModel::new(true); m.press_space(); run(&mut m, HINT_SECS - 1.0 / 120.0, 80.0); m.press_space(); assert_eq!(m.phase, Phase::SkipFade); }
#[test] fn natural_end_then_title_then_game() {
    let mut m = IntroModel::new(true);
    let ev = run(&mut m, 10.1, 10.0); assert_eq!(ev, vec![IntroEvent::StoryEnded]);
    let ev = run(&mut m, TITLE_IN + TITLE_HOLD + TITLE_OUT + 0.1, 10.0); assert_eq!(ev, vec![IntroEvent::EnterGame]); assert_eq!(m.phase, Phase::Done);
    assert!(run(&mut m, 5.0, 10.0).is_empty());
}
#[test] fn no_story_goes_straight_to_title_without_story_event() {
    let mut m = IntroModel::new(false); assert_eq!(m.phase, Phase::TitleCard);
    assert_eq!(run(&mut m, 5.0, 80.0), vec![IntroEvent::EnterGame]);
}
#[test] fn title_can_be_shortened_after_min() {
    let mut m = IntroModel::new(false); run(&mut m, 0.5, 0.0); m.press_enter();
    assert!(m.phase_t < TITLE_IN + TITLE_HOLD);              // TITLE_MIN'den önce etkisiz
    run(&mut m, 0.6, 0.0); m.press_space(); assert!((m.phase_t - (TITLE_IN + TITLE_HOLD)).abs() < 1e-4);
    assert_eq!(run(&mut m, TITLE_OUT + 0.05, 0.0), vec![IntroEvent::EnterGame]);
}
#[test] fn enter_does_nothing_in_story() { let mut m = IntroModel::new(true); m.press_enter(); assert_eq!(m.phase, Phase::Story); assert_eq!(m.hint_shown_at, None); }
```
- [ ] **Step 2:** → FAIL. **Step 3:** Uygula. **Step 4:** `cargo test -p game_bevy intro::model` → PASS.
- [ ] **Step 5:** Commit `feat(intro): two-step skip, title card phases`.

---

### Task 6: Intro ekranı (Bevy katmanı) ve menü → Intro → oyun akışı

**Files:**
- Modify: `crates/game_bevy/src/intro/mod.rs`; Create: `crates/game_bevy/src/intro/ui.rs`, `crates/game_bevy/src/intro/placeholder.rs`
- Modify: `crates/game_bevy/src/menu/mod.rs` (`AppState::Intro` eklenir; `run_transition` → `AppState::Intro`; `preload_game_art` sinematik görsellerini de önyükler), `crates/game_bevy/src/view.rs` (`ui_scale_for(physical: UVec2, scale_factor: f32) -> f32` — `fit_menu_view`'daki hesap buraya taşınır, menü de bunu kullanır), `crates/game_bevy/src/lib.rs` (`IntroPlugin` ekle; `OnEnter(InGame)`'e `swallow_pressed_keys`)

**Interfaces:**
- Consumes: Task 2 `Settings`, `SettingsStore`; Task 3 `CHAPTER1`, `TITLE_CARD`, `Speaker`; Task 4 `Timeline`, `StoryFrame`, `layer_rect`; Task 5 `IntroModel`, `IntroEvent`, `story_should_play`; Task 1 `PixelFont::wrap`.
- Produces:
```rust
// intro/mod.rs
pub struct IntroPlugin;
#[derive(Resource, Default)] pub struct IntroArt { pub shots: Vec<Handle<Image>>, pub placeholders: Vec<Handle<Image>> }
pub fn pick_image(state: Option<bevy::asset::LoadState>) -> ImageChoice   // Loaded → Real, Failed/None → Placeholder, Loading/NotLoaded → Wait
#[derive(Debug, PartialEq, Eq)] pub enum ImageChoice { Real, Placeholder, Wait }
pub fn swallow_pressed_keys(keys: ResMut<ButtonInput<KeyCode>>)   // keys.clear()
// intro/placeholder.rs
pub fn placeholder_bitmap(index: usize, title: &str) -> Bitmap   // 836×470, gradyan + "SAHNE N — başlık" + "PLACEHOLDER" (3× büyütülmüş SERIF)
// intro/ui.rs
pub fn title_ornament() -> Bitmap                                // ~220×24, altın çizgi+elmaslar+taç
```
- Davranış:
  - Görseller `assets.load_with_settings(path, |s: &mut ImageLoaderSettings| s.sampler = ImageSampler::linear())`; `preload_game_art` (menü) `!settings.chapter1_seen` ise yükler ve `IntroArt`'a koyar; `OnEnter(Intro)` eksikse yükler. Yer tutucular `OnEnter(Intro)`'da `placeholder_bitmap` → `Image` (lineer sampler).
  - Model `IntroModel::new(story_should_play(settings.chapter1_seen, env("CROWNWIND_FORCE_STORY")=="1", env("CROWNWIND_SKIP_STORY")=="1"))`. Story fazında ilk shot için `pick_image != Wait` olana veya 3 sn geçene kadar `tick` çağrılmaz (siyah bekler).
  - Kamera: `Camera2d` + `ScalingMode::WindowSize` (1 dünya birimi = 1 mantıksal piksel), `DespawnOnExit(AppState::Intro)`. İki sprite (alt/üst katman) her karede `StoryFrame`'den güncellenir: `image` (`pick_image`'a göre gerçek/yer tutucu), `color.alpha`, `custom_size` ve `translation` = `layer_rect(window.size, image.size, framing)` + `shake`.
  - UI (`UiTargetCamera`, `UiScale = ui_scale_for(...)`, 640×360 tasarım birimi):
    - Siyah örtü (`GlobalZIndex(60)`): Story'de `frame.black`, SkipFade'de `skip_black`, TitleCard'da `1 - 0` (kart siyah zemin üzerinde; örtü kartın altında, kart `GlobalZIndex(70)` ve alfa `title_alpha`).
    - Altyazı (`settings.subtitles` ise): alt orta, `bottom: 28`, max genişlik 448, `rgba(0,0,0,0.45)` şerit, padding 6×4, satırlar `SANS_SMALL.wrap(text, 448 - isim_genişliği - 4, 448)` en fazla 2 satır (fazlası son satıra eklenmez; test Task 3'te metin uzunluğu ≤2 satır garanti eder — ekle: `every_line_fits_two_rows`). İsim altın `rgb(0.97,0.81,0.48)`, metin beyaz `INK`; anlatıcı krem `rgb(0.93,0.88,0.76)`. Bitmap'ler yalnızca `(shot,line)` değişince yeniden üretilir; alfa `subtitle.2`.
    - İşaret: sağ alt `right: 16, bottom: 14`; çerçeveli tuş kutusu "Space" + boşluk + "Hikâyeyi geç" (`SANS_SMALL`), alfa `hint_alpha`.
    - Başlık kartı: ortalanmış sütun — `title_ornament`, `TITLE_CARD[0]` SERIF altın, 1 px ayırıcı çizgi (genişlik 300, altın alfa .35), `TITLE_CARD[1]` SANS_SMALL krem, `TITLE_CARD[2]` SERIF krem, `TITLE_CARD[3]` SANS_SMALL gri, 20 px boşluk, `TITLE_CARD[4]` SANS_SMALL soluk.
  - Girdi: `keys.just_pressed(Space)` → `press_space`; `Enter|NumpadEnter` just_pressed → `press_enter`.
  - Olaylar: `StoryEnded` → `settings.chapter1_seen = true; store.save(&settings)`; `EnterGame` → `next.set(AppState::InGame)`.
  - `OnExit(Intro)`: `IntroArt`, `IntroModel` kaldırılır (görseller serbest kalır).
  - `swallow_pressed_keys`, `OnEnter(AppState::InGame)` sistemlerinin ilkidir. Mevcut `spawn_game_fade_in` değişmez (`MenuReady` true kalır).
  - Geliştirici: `CROWNWIND_INTRO_FRAMES=<dir>` (+ `CROWNWIND_INTRO_FRAMES_STEP`, varsayılan 0.5): Intro boyunca `intro_NNNN.png` kaydeder, `EnterGame`'de çıkar (`menu_frames` deseni). Modül belgesine üç Intro değişkeni yazılır.

- [ ] **Step 1: Failing tests:**
```rust
// intro/mod.rs
#[test] fn pick_image_falls_back_on_failure() {
    use bevy::asset::LoadState;
    assert_eq!(pick_image(Some(LoadState::Loaded)), ImageChoice::Real);
    assert_eq!(pick_image(Some(LoadState::Failed(std::sync::Arc::new(bevy::asset::AssetLoadError::MissingAssetLoader { loader_name: None, asset_type_id: None, extension: None, asset_path: None })))), ImageChoice::Placeholder); // derlenmezse en basit Failed kurucusunu kullan
    assert_eq!(pick_image(None), ImageChoice::Placeholder);
    assert_eq!(pick_image(Some(LoadState::Loading)), ImageChoice::Wait);
}
#[test] fn entering_game_swallows_pressed_keys() {
    // MinimalPlugins+StatesPlugin app, ButtonInput<KeyCode>; Space press → OnEnter(InGame) ile swallow → just_pressed(Space) false
}
#[test] fn held_space_does_not_count() {
    // Intro girdi sistemi ile app: Space basılı (press + clear ile just_pressed silinmiş) → birkaç update → IntroModel.hint_shown_at == None
}
#[test] fn space_twice_reaches_title_and_marks_seen() {
    // app: Settings default, SettingsStore{persist:false}, IntroModel::new(true), girdi+tick sistemleri; Space, update, Space, ~0.6 sn update →
    // phase == TitleCard ve Settings.chapter1_seen == true
}
// intro/placeholder.rs
#[test] fn placeholder_is_sized_and_not_flat() { let b = placeholder_bitmap(2, "Sıradan bir gün"); assert_eq!((b.width, b.height), (836, 470)); assert_ne!(b.pixel(0, 0), b.pixel(835, 469)); }
// intro/script.rs (ek)
#[test] fn every_line_fits_two_rows() { for s in CHAPTER1 { for l in s.lines { let name = l.speaker.name().map(|n| SANS_SMALL.measure(&format!("{n}:")) + 4).unwrap_or(0); assert!(SANS_SMALL.wrap(l.text, 448 - name, 448).len() <= 2, "{}", l.text); } } }
// view.rs
#[test] fn ui_scale_matches_menu_rule() { assert_eq!(ui_scale_for(UVec2::new(1920, 1080), 1.0), 3.0); assert_eq!(ui_scale_for(UVec2::new(1280, 720), 2.0), 1.0); }
```
(Uygulama testleri `menu/ui.rs`'deki `menu_app`/`press` desenini izler; zamanı ilerletmek için `TimeUpdateStrategy::ManualDuration(Duration::from_millis(16))`.)
- [ ] **Step 2:** `cargo test -p game_bevy intro view` → FAIL.
- [ ] **Step 3:** Uygula.
- [ ] **Step 4:** Testler → PASS; `cargo check -p game_app`.
- [ ] **Step 5: Görsel kontrol** (repo kökünden, eski ayar dosyasını etkilememek için):
```bash
CROWNWIND_SETTINGS_PATH=/tmp/cw-intro.txt CROWNWIND_MENU_AUTOSTART=0.5 CROWNWIND_FORCE_STORY=1 CROWNWIND_INTRO_FRAMES=/tmp/cw-intro cargo run -p game_app
```
Beklenen: `/tmp/cw-intro/intro_*.png` — siyah başlangıç, yer tutucu sahneler kayıyor/yakınlaşıyor, altyazılar alt ortada, 6→7 siyah geçiş, başlık kartı. Ayrıca elle: Space bir kez → sağ altta işaret; tekrar → başlık kartı. Kareleri gözle kontrol et.
- [ ] **Step 6:** Commit `feat(intro): Chapter I cinematic screen, title card and flow`.

---

### Task 7: Ayarlar menüsü

**Files:**
- Modify: `crates/game_bevy/src/menu/model.rs`, `crates/game_bevy/src/menu/ui.rs`, `crates/game_bevy/src/menu/mod.rs` (sistem kaydı)

**Interfaces:**
- Consumes: Task 2 `Settings`, `SettingsStore`.
- Produces:
```rust
pub enum MenuAction { StartSinglePlayer, OpenSettings }
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)] pub enum MenuScreen { #[default] Main, Settings }
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum SettingsItem { Subtitles, Back }
impl SettingsItem { pub const ALL: [SettingsItem; 2]; pub fn label(self, s: &Settings) -> &'static str }  // "Altyazılar: Açık" | "Altyazılar: Kapalı" | "Geri"
#[derive(Debug, Clone, Copy, PartialEq, Eq)] pub enum SettingsAction { ToggleSubtitles, Back }
// MenuModel'e alanlar: pub screen: MenuScreen, pub settings_selected: usize
impl MenuModel { pub fn open_settings(&mut self); pub fn close_settings(&mut self); pub fn settings_navigate(&mut self, delta: i32); pub fn settings_activate(&self, index: usize) -> Option<SettingsAction> }
```
- Kurallar: `MenuItem::Settings.enabled() == true`, `disabled_hint() == None`; `activate(2) == Some(OpenSettings)`. `open_settings` → `screen = Settings, settings_selected = 0`; `close_settings` → `screen = Main, selected = 2`. Settings ekranında: ↑↓/W-S gezinir (sarar); Enter/Space → `settings_activate`; Subtitles üzerinde ←/→/A-D de toggle; Esc → Back. Toggle: `settings.subtitles = !settings.subtitles; store.save(&settings)`. Fare: hover seçer, sol tık etkinleştirir (ana menü butonlarıyla aynı desen).
- UI: Ana menü sol sütunundaki buton grubu + ipucu `MenuScreen::Settings`'te gizlenir; aynı yerde aynı ölçülerde (`BUTTON_W×BUTTON_H`, cam/altın renkler) panel: üstte `Ayarlar` başlığı (SERIF, altın), altında iki buton. Alt sol kontrol ipucu Settings'te `"↑↓  Seç   Enter  Değiştir   Esc  Geri"`. Subtitles etiketi `settings.is_changed()` olunca yeniden render edilir.

- [ ] **Step 1: Failing tests** (`model.rs`; mevcut `three_entries_in_order_only_single_player_enabled` ve `disabled_entries_never_activate` güncellenir):
```rust
#[test] fn three_entries_settings_enabled() {
    let enabled: Vec<_> = MenuItem::ALL.iter().map(|i| i.enabled()).collect();
    assert_eq!(enabled, [true, false, true]);
    assert_eq!(MenuModel::default().activate(2), Some(MenuAction::OpenSettings));
    assert_eq!(MenuModel::default().activate(1), None);
}
#[test] fn settings_screen_navigation() {
    let mut m = MenuModel::default(); m.open_settings();
    assert_eq!((m.screen, m.settings_selected), (MenuScreen::Settings, 0));
    assert_eq!(m.settings_activate(0), Some(SettingsAction::ToggleSubtitles));
    m.settings_navigate(1); assert_eq!(m.settings_activate(m.settings_selected), Some(SettingsAction::Back));
    m.settings_navigate(1); assert_eq!(m.settings_selected, 0);
    m.close_settings(); assert_eq!((m.screen, m.selected), (MenuScreen::Main, 2));
}
#[test] fn subtitle_labels() {
    assert_eq!(SettingsItem::Subtitles.label(&Settings { subtitles: true, chapter1_seen: false }), "Altyazılar: Açık");
    assert_eq!(SettingsItem::Subtitles.label(&Settings { subtitles: false, chapter1_seen: false }), "Altyazılar: Kapalı");
    assert_eq!(SettingsItem::Back.label(&Settings::default()), "Geri");
}
```
`ui.rs` tests (`menu_app` + `Settings` + `SettingsStore{persist:false}`):
```rust
#[test] fn keyboard_toggles_subtitles_and_returns() {
    // ArrowDown ×2 (Ayarlar), Enter → screen Settings; Enter → subtitles false; ArrowRight → true; Escape → screen Main, selected 2; transition.started == false
}
#[test] fn space_in_settings_does_not_start_game() { /* Settings'te Space → toggle, MenuTransition.started false */ }
```
- [ ] **Step 2:** → FAIL. **Step 3:** Uygula. **Step 4:** `cargo test -p game_bevy menu` → PASS.
- [ ] **Step 5: Görsel kontrol:** `CROWNWIND_SETTINGS_PATH=/tmp/cw-intro.txt cargo run -p game_app` → Ayarlar'a gir, altyazıyı kapat, çık; `cat /tmp/cw-intro.txt` → `subtitles=off`. Tek Oyunculu → (izlendi ise) doğrudan başlık kartı.
- [ ] **Step 6:** Commit `feat(menu): settings screen with subtitles toggle`.

---

### Task 8: Son kontroller ve rapor

**Files:**
- Create: `crates/game_app/CHAPTER1_INTRO_REPORT.md`

- [ ] **Step 1:** Repo kökünden: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace`, `cargo check -p game_app` → hepsi temiz.
- [ ] **Step 2:** Uçtan uca elle senaryo (temiz ayar dosyasıyla `CROWNWIND_SETTINGS_PATH=/tmp/cw-e2e.txt`): ilk açılış → hikâye oynar; ortada Space×2 → başlık kartı → oyun, ilk karede zıplama yok; oyunu kapat-aç → Tek Oyunculu → doğrudan başlık kartı; altyazı kapalıyken `CROWNWIND_FORCE_STORY=1` → metin yok. Pencereyi yeniden boyutlandır (ör. 1280×1024) → görsel kaplıyor.
- [ ] **Step 3:** Raporu yaz: değişen yollar, test sonuçları, commit SHA'ları, bilinen sınırlar (yer tutucu görseller; kadrajlar gerçek görselle ayarlanacak; ses yok), **entegrasyon için gerekenler**: insan/Codex'in `assets/cinematics/chapter1/shot01–09.png` (PNG, ≈1672×941, eşleme: shot01=görsel 1, shot02=2, shot03=3, shot04=5, shot05=7, shot06=6, shot07=4, shot08=8, shot09=9) ve `ASSET_PROVENANCE.md` kaydı eklemesi.
- [ ] **Step 4:** Commit `docs: Chapter I intro report`.
