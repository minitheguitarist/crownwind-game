# Chapter I açılış sinematiği, başlık kartı ve Ayarlar — tasarım

Tarih: 2026-11-24 · Dal: `agent/claude-chapter1-cinematic` (`main` / v0.1.0-beta üzerinden)
Sahip: Claude (`crates/game_bevy/**`, `crates/game_app/**`). Görseller `assets/` altına insan/Codex tarafından konur.

## Amaç ve neden

Oyuncu "Tek Oyunculu"ya ilk bastığında, oynanış başlamadan önce Chapter I hikâyesini
(Kael ile Elara'nın ormandaki hayatı, Elara'nın kralın muhafızlarınca götürülmesi, Kael'in
yola çıkışı) dokuz hikâye görseliyle anlatmak. Oyuncunun ikiliye bağlanması ve neden
yola çıktığını bilmesi hedef. Ses/seslendirme sonraki bir sürümde gelecek; bu sürüm
yalnızca görsel + altyazı.

## Hedefler

1. **İlk sefer akışı:** Menü → "Tek Oyunculu" → ekran siyaha kararır → 9 sahnelik Ken Burns
   sinematiği (altyazılı) → siyah → **başlık kartı** → oyun.
2. **Sonraki seferler:** Menü → "Tek Oyunculu" → siyah → başlık kartı → oyun (hikâye yok).
3. **Atlama:** Sinematik sırasında Space'e ilk basış sağ altta `␣ Space  Hikâyeyi geç`
   işaretini gösterir; işaret görünürken ikinci Space basışı hikâyeyi bitirir ve doğrudan
   başlık kartına geçer.
4. **Ayarlar menüsü açılır**; ilk ve tek ayar: **Altyazılar: Açık / Kapalı** (varsayılan Açık).
5. Ayar ve "Chapter I izlendi" bilgisi diske kaydedilir, oyun yeniden açılınca hatırlanır.

## Hedef dışı (bu sürümde yok)

- Müzik, ses efekti, seslendirme (senaryodaki müzik/ses notları ileride kullanılmak üzere
  tabloda yorum olarak durur).
- Senaryonun JSON/`content/` dosyasından okunması (seçilen yol: senaryo Rust kodunda).
- Başka chapter'lar, Çok Oyunculu, başka ayarlar (ses seviyesi, dil vb.).
- Menüden "hikâyeyi tekrar izle" seçeneği (geliştirici ortam değişkeni ile mümkün, aşağıda).

## Kaçınılacaklar (çalışsa bile başarısızlık sayılır)

- Zoom/kaydırma sırasında görsellerde piksel titremesi veya kırpık kenar görünmesi.
- Hikâyenin gizemlerini açığa vuran herhangi bir metin (Kael'in sürgünü, Elara'nın
  saraydan kaçışı, krallıklar arası geçmiş vb.). Altyazılar yalnızca aşağıdaki metindir.
- Menü tuşlarının ya da sinematikteki Space'in oynanışa sızması (ilk karede zıplama gibi).
- Ayar dosyası bozuk/yazılamaz diye oyunun çökmesi.
- Oynanış hızının/zamanlamanın kare hızına bağlı olması (zaman gerçek saniyeyle ilerler).

## Kısıtlar

- Bevy `=0.20.1`, kök `Cargo.toml`/`Cargo.lock` değişmez, yeni kütüphane yok.
- Workspace'te Bevy'nin WebP desteği kapalı → **görseller PNG olmalı**.
- `ImagePlugin::default_nearest()` global; sinematik görselleri ayrıca **lineer
  örnekleme** ile yüklenir (`load_with_settings`, görsel başına sampler).
- `assets/` ve `content/` Claude'a kapalı. Görseller gelene kadar **kodla üretilen yer
  tutucular** kullanılır; gerçek dosya varsa o yüklenir.
- Menüdeki piksel fontlarda (`SERIF`, `SANS_SMALL`) `â`, `Â`, `'` (kesme işareti) ve `…`
  yok; altyazı için bu glifler `font_data.rs`'e eklenir (Claude'un crate'i).

## Yaklaşımlar

1. **Senaryo Rust kodunda, ayarlar küçük metin dosyasında — SEÇİLDİ.** Sahneler, süreler,
   kamera kadrajları ve altyazılar `game_bevy` içinde sabit bir tablo. Zamanlama kuralları
   motor bağımsız ve test edilir. Yeni bağımlılık yok, tamamen Claude'un alanında.
   Bedeli: metni değiştirmek için yeniden derleme.
2. **Senaryo `content/cinematics/chapter1.json` dosyasında.** Yazarlık kolay, ileride
   tekrar kullanılabilir; ama `content/` Codex'in, JSON için kök `Cargo.toml`'a `serde`
   eklemek insan onayı ister. Şimdilik tek chapter olduğu için ağır bulundu; tablo
   sonra JSON'a taşınabilir şekilde tutulur.
3. **Önceden render edilmiş video.** Bevy 0.20'de video oynatma yok; elendi.

## Kullanıcının verdiği kararlar

- Hikâye **yalnızca ilk seferde**; sonra doğrudan başlık kartı.
- Atlama: **Space bir kez → sağ altta "Space · Hikâyeyi geç" işareti; bir kez daha → atla**,
  10. görseldeki gibi başlık kartıyla oyuna giriş.
- Ayarlar sekmesi aktif, ilk ayar **altyazı aç/kapa**.
- Ken Burns anlatımı, 9 görsel, verilen altyazı metni ve sahne sırası.
- Senaryo kodda (yaklaşım 1).

## Uygulama tasarımı

### Uygulama durumu (state) akışı

`AppState` (bugün `MainMenu`, `InGame`) genişler:

```
MainMenu ──(Tek Oyunculu, 0.35 sn siyaha kararma)──► Intro ──► InGame
```

`Intro` tek bir durumdur; içinde saf bir model iki fazı yönetir:
`Story` (yalnızca ilk sefer) → `TitleCard`. Menü bugün `run_transition` ile doğrudan
`InGame`'e geçiyor; bu, `Intro`'ya geçecek şekilde değişir. `CROWNWIND_SKIP_MENU`,
review/autoplay/screenshot koşuları bugünkü gibi doğrudan `InGame` açar (sinematik de atlanır).

`Intro` girişinde, sinematiğin oynayıp oynamayacağına `Settings.chapter1_seen` karar verir.
Oyun dünyası `OnEnter(InGame)`'de kurulduğu için değişmez; `InGame`'e giriş zaten mevcut
siyahtan açılma (`GameFadeIn`) ile olur — bu artık `Intro`'dan gelişte de çalışmalı
(bugün `MenuReady` koşuluna bağlı; koşul "menüden ya da intro'dan gelindi" olacak).

### Modül yapısı

- `crates/game_bevy/src/intro/model.rs` — **saf, test edilen** kurallar:
  zaman çizelgesi, aktif sahne, çapraz geçiş saydamlıkları, Ken Burns kadrajı (pan/zoom +
  yumuşatma), sarsıntı ofseti, aktif altyazı satırı, iki aşamalı Space atlama durumu,
  başlık kartı fazı, altyazı satır kaydırma (piksel genişliği ölçerek).
- `crates/game_bevy/src/intro/script.rs` — Chapter I sahne tablosu (aşağıda).
- `crates/game_bevy/src/intro/mod.rs` — Bevy eklentisi: kamera, görsel sprite'ları,
  altyazı/işaret/başlık kartı UI'si, girdi, yer tutucu üretimi, geliştirici değişkenleri.
- `crates/game_bevy/src/settings.rs` — `Settings` kaynağı, okuma/yazma (saf ayrıştırma
  fonksiyonları test edilir).
- `crates/game_bevy/src/menu/` — Ayarlar paneli ve Ayarlar girişinin açılması.

### Zamanlama kuralları

- Zaman `Time<Real>` ile gerçek saniye olarak ilerler; tüm görsel durum `t`'nin saf
  fonksiyonudur (kare hızından bağımsız).
- Sinematik başında **1.0 sn tam siyah**, sonra ilk sahne 1.0 sn'de siyahtan açılır.
- Ardışık sahneler arası **0.8 sn çapraz geçiş** (bir sonraki sahne üstte belirir).
  İstisnalar: 6→7 **siyahtan geçer** (0.4 sn kararma + 0.3 sn siyah + 0.6 sn açılma),
  9 sonunda **1.5 sn siyaha kararma**.
- Sahne süresi = max(senaryodaki süre, altyazıların okunma süresi toplamı).
  Okunma süresi satır başına `max(1.8 sn, karakter / 14 + 0.6 sn)`, satırlar arası
  0.25 sn boşluk. (Bazı sahnelerde — özellikle 8 — metin, verilen süreye sığmıyor;
  bu kural sahneyi gerektiği kadar uzatır, toplam ~65 sn yerine ~80 sn civarı olabilir.)
- Altyazı satırları sahnenin açılış geçişinden sonra başlar; her satır 0.2 sn içinde
  belirir/kaybolur.

### Ken Burns

- Görsel 16:9 (≈1672×941), pencereyi **tam kaplayacak** şekilde ölçeklenir (gerekirse
  kenarlardan kırpılır, siyah bant yok).
- Her sahnenin başlangıç ve bitiş kadrajı: `(merkez_x, merkez_y)` görselin 0–1
  koordinatlarında ve `zoom` (1.0 = tam görsel, 1.25 = %25 yakın). Ara değerler
  smoothstep ile; kadraj hiçbir zaman görselin dışına taşmaz (model sınırlar).
- Sinematik **pencerenin gerçek çözünürlüğünde**, lineer filtrelemeyle çizilir
  (640×360 tam sayı ölçekleme kuralı burada uygulanmaz) → titreme yok.
- Sahne 6: son 1.2 sn'de hızlı yakınlaşma + deterministik hafif sarsıntı (±6 ekran pikseli,
  azalan), ardından siyaha geçiş.
- Kadraj değerleri senaryodaki kamera notlarından türetilip `script.rs`'te tutulur;
  gerçek görseller gelince göz kararıyla ayarlanır.

### Sahne tablosu (sahne sırası ≠ gönderilen görsel sırası)

| # | Başlık | Süre | Görsel (dosya) | Kamera notu |
|---|---|---|---|---|
| 1 | Her şeyden uzakta | 7 | piknik (`shot01.png`) | dağ evinden ikiliye yavaş yakınlaşma |
| 2 | Küçük mutluluklar | 8 | mutfak (`shot02.png`) | masadan gülen yüzlere kayma |
| 3 | Sıradan bir gün | 7 | balta + sepet, kapı önü (`shot03.png`) | ikili arasında yatay hareket |
| 4 | Son vedalaşma | 6 | Kael ormana yürüyor, Elara kapıda (`shot04.png`) | Kael'den kapıdaki Elara'ya |
| 5 | Ormandaki gölgeler | 6 | ağaç arkasındaki muhafızlar (`shot05.png`) | evden muhafızlara kayma |
| 6 | Paramparça olan huzur | 7 | Elara'nın götürülmesi (`shot06.png`) | yüze hızlı yakınlaşma, sarsıntı, siyah |
| 7 | Sessizliğe dönüş | 7 | Kael odunlarla dönüyor, ev dağınık (`shot07.png`) | yüzden açık kapıya/yerdekilere |
| 8 | Bir söz | 9 | Kael diz çökmüş, çiçek elinde (`shot08.png`) | çiçekten gözlere yakınlaşma |
| 9 | Yolculuğun başlangıcı | 8 | kasvetli ormanda yola çıkış (`shot09.png`) | Kael'den ormana uzaklaşma, siyah |

Gönderilen sırayla eşleşme: shot01=1. görsel, shot02=2., shot03=3., **shot04=5.**,
**shot05=7.**, shot06=6., **shot07=4.**, shot08=8., shot09=9. 10. görsel (başlık kartı
ekranı) dosya değil, kodla çizilir.

Altyazı metni, kullanıcının verdiği "Chapter I — Rüzgârın Götürdüğü" metninin birebir
aynısıdır (anlatıcı paragrafları ayrı satır; diyaloglar `Konuşan: metin`; 7. sahnedeki
`...` kendi satırı olarak kısa bir sessizlik). Gizemler listesindeki hiçbir bilgi metne girmez.

### Altyazı görünümü

- Alt orta, ekran yüksekliğinin ~%8'i kadar yukarıda; yarı saydam koyu şerit (köşeleri
  düz), en fazla 2 satır, genişlik ekranın ~%70'i; uzun metin kelime bazında kaydırılır.
- Menü piksel fontu (`SANS_SMALL`), menüdeki gibi UI ölçeğiyle tam sayı büyütülür.
  `UiScale` bugün yalnızca `MainMenu`'de (`fit_menu_view`) güncelleniyor; aynı kural
  `Intro`'da da çalışmalı (ölçek hesabı paylaşılan bir fonksiyona alınır).
- **Anlatıcı:** isim yok, açık krem renk. **Diyalog:** konuşan adı altın renkte
  (`Elara:`), metin beyaz. Bağırma satırları (`KAEL!`) aynı stilde, ek efekt yok.
- **Altyazı kapalıysa** hiçbir metin gösterilmez (sinematik yine aynı sürede oynar).

### Atlama işareti

- Story fazında Space'e basılınca sağ altta `␣ Space · Hikâyeyi geç` belirir (0.2 sn).
- İşaret **4 sn** görünür kalır, sonra kaybolur; görünürken Space → hikâye 0.5 sn'de
  siyaha kararır ve başlık kartı gelir. İşaret yokken Space yalnızca işareti gösterir.
- Yalnızca Space dinlenir (Enter/Esc/tık sinematikte hiçbir şey yapmaz).
- Space ile tetiklenen geçişte, aynı basışın oynanışa zıplama olarak geçmemesi gerekir
  (başlık kartı + kararma zaten araya girer; ek olarak `InGame`'in ilk karesinde
  "yeni basış" yok sayılır).

### Başlık kartı (10. görsel)

- Siyah zemin üzerinde, kodla çizilir; 640×360 piksel ızgarasında ortalanmış:
  ince altın çizgi + elmaslar + taç ikonu; `C R O W N W I N D` (altın, `SERIF`, harf
  aralıklı); ince ayırıcı çizgi; `CHAPTER I`; `Rüzgârın Götürdüğü` (krem, kalın değil);
  `Windwood Forest` (gri); `Oynanış başlıyor...` (soluk).
- 0.6 sn açılma → 3.0 sn bekleme → 0.6 sn kararma → `InGame` (oyun mevcut fade-in ile açılır).
- Space/Enter ile bekleme kısaltılabilir (kart en az 1.0 sn görünmüş olmalı).
- Altyazı ayarından bağımsız her zaman gösterilir.

### "İzlendi" kaydı

- Story fazı bittiğinde **ya da atlandığında**, başlık kartına geçerken
  `chapter1_seen = true` yazılır (atlayan oyuncuya da bir daha gösterilmez).

### Ayarlar menüsü

- Ana menüdeki "Ayarlar" etkinleşir (`MenuItem::Settings.enabled() == true`,
  `MenuAction::OpenSettings`). Açılınca kamp sahnesi arkada kalır, sol sütunun yerine
  aynı cam/altın stilinde bir panel çıkar:
  - Başlık `Ayarlar`
  - `Altyazılar: Açık` / `Altyazılar: Kapalı` (Enter/tık/←→ değiştirir, anında kaydedilir)
  - `Geri` (Enter/tık; Esc de geri döner)
- Klavye ↑↓ ve fare üzerine gelme, menüdeki mevcut kurallarla aynı. Panel durumu
  `MenuModel` içinde saf olarak tutulur ve test edilir.

### Ayar dosyası

- Yol: `CROWNWIND_SETTINGS_PATH` varsa o; yoksa Linux/macOS'ta
  `$XDG_CONFIG_HOME/crownwind/settings.txt`, o yoksa `$HOME/.config/crownwind/settings.txt`;
  Windows'ta `%APPDATA%\crownwind\settings.txt`.
- Biçim, satır başına `anahtar=değer`:
  ```
  subtitles=on
  chapter1_seen=false
  ```
- Bilinmeyen anahtar/bozuk satır yok sayılır; dosya yoksa/okunamazsa varsayılanlar
  (altyazı açık, izlenmedi). Yazma hatası yalnızca loglanır; oyun devam eder.
- Geliştirici koşuları (`CROWNWIND_SKIP_MENU`, review, autoplay, screenshot) ayar dosyasına
  **yazmaz**.

### Görseller ve yer tutucular

- Beklenen yollar: `assets/cinematics/chapter1/shot01.png` … `shot09.png`
  (PNG, ≈1672×941, sRGB). Yerleştirme ve `ASSET_PROVENANCE.md` kaydı insan/Codex işi.
- Dosya yoksa ya da yüklenemezse o sahne için kodla 1672×941 bir yer tutucu üretilir:
  sahneye özgü iki renkli gradyan + ortada büyük sahne numarası ve başlığı
  (`PLACEHOLDER` etiketiyle). Ken Burns ve altyazılar yer tutucuyla aynen çalışır.
- Sinematik görselleri menü açıkken arka planda önceden yüklenmeye başlar (mevcut
  `GamePreload` gibi); Intro, ilk sahnenin görseli hazır (ya da başarısız → yer tutucu)
  olmadan siyahtan açılmaz.
- Görseller sinematik bitince serbest bırakılır.

### Geliştirici ortam değişkenleri

- `CROWNWIND_FORCE_STORY=1`: `chapter1_seen` ne olursa olsun hikâyeyi oynat.
- `CROWNWIND_SKIP_STORY=1`: hikâyeyi hiç oynatma (başlık kartı yine gelir).
- `CROWNWIND_INTRO_FRAMES=<dizin>`: menü otomatik başlatmayla birlikte intro boyunca
  belli aralıklarla ekran görüntüsü kaydet ve çık (önizleme GIF'i için; `menu_frames`
  ile aynı desen).

### Testler

- `intro/model.rs`: sahne sınırları ve toplam süre; çapraz geçiş saydamlıklarının toplamı;
  6→7 siyah geçişi; kadrajın görsel dışına çıkmaması; aynı `t` → aynı durum (kare hızından
  bağımsız); okunma süresi kuralı; altyazı satır kaydırma; iki aşamalı Space (ilk basış
  işaret, 4 sn sonra sıfırlanma, ikinci basış atlama); başlık kartı fazları ve min süre;
  `seen=true` → Story yok.
- `script.rs`: 9 sahne, sıra, her satırın font gliflerinin tamamı mevcut (eksik glif = test hatası).
- `settings.rs`: ayrıştırma/yazdırma gidiş-dönüş, bozuk girdi, bilinmeyen anahtarlar.
- `menu/model.rs`: Ayarlar etkin, Ayarlar paneli gezinme/toggle/geri.
- Kontroller: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`,
  `cargo test --workspace`, `cargo check -p game_app`; ayrıca intro önizleme kareleri ile
  gözle kontrol.

## Builder'a bırakılanlar

- Kadraj sayıları, renk tonları, panel piksel ölçüleri (yukarıdaki kurallar içinde).
- Yer tutucu görsellerin tam çizimi.
- Sistemlerin Bevy'de nasıl zincirleneceği; menüdeki mevcut desenler izlenir.

## Claude'un verdiği kararlar (kullanıcı değiştirebilir)

1. Sahne süreleri, altyazıyı okumaya yetmediğinde uzatılır (toplam ~80 sn olabilir).
2. Altyazı kapalıyken hiçbir metin gösterilmez (anlatıcı dahil).
3. Atlama işareti 4 sn açık kalır; yalnızca Space ile çalışır.
4. Hikâye atlansa da "izlendi" sayılır.
5. Başlık kartı her "Tek Oyunculu"da gösterilir, Space/Enter ile kısaltılabilir.
6. Altyazılar menünün piksel fontuyla; eksik `â ' …` glifleri eklenir.
7. Menüde "hikâyeyi tekrar izle" yok; yalnızca geliştirici değişkeni.
8. Görseller PNG, `assets/cinematics/chapter1/shotNN.png`, sahne sırasıyla adlandırılır.
