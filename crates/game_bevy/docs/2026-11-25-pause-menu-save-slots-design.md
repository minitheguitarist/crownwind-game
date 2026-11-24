# Duraklatma menüsü, ana menüye dönüş ve kayıt yuvaları — tasarım

Tarih: 2026-11-25 · Dal: `agent/claude-chapter1-cinematic` üzerinde devam (Chapter I intro'nun üstüne).
Sahip: Claude (`crates/game_core/**`, `crates/game_bevy/**`, `crates/game_app/**`).
Önceki tasarım: `2026-11-24-chapter1-cinematic-design.md` (intro, başlık kartı, Ayarlar).

## Amaç ve neden

Oyun yazılırken oyuncunun (ve geliştiricinin) oyunu durdurup ayarlara bakabilmesi, ana menüye
dönebilmesi ve ilerlemesini üç ayrı kayıtta tutabilmesi. Hikâye her **yeni kayıtla** bir kez
oynar. Kayıt yalnızca **chapter sonunda** alınır; kontrol noktalarında kayıt olmaması oyunun
zorluğunu korumak için bilinçli bir karardır.

## Hedefler

1. **Duraklatma menüsü:** Oyunda Esc → oyun durur, soldan çapraz kenarlı panel animasyonla
   kayarak gelir: başlık `Oyun duraklatıldı`; seçenekler `Devam et`, `Ayarlar`, `Ana menüye dön`.
2. **Ana menüye dönüş:** Oyun dünyası tamamen kaldırılır, ana menü (kamp sahnesi) yeniden açılır;
   tekrar oynanınca dünya seçilen kayda göre sıfırdan kurulur.
3. **Kayıt yuvaları:** "Tek Oyunculu" → kayıt seçme paneli (`Kayıt 1/2/3`). Boş yuva → yeni oyun
   (hikâye → başlık kartı → oyun). Dolu yuva → başlık kartı → kayıttaki chapter'ın başı.
4. **Chapter sonunda otomatik kayıt** seçili yuvaya.
5. **Kayıt silme** (onaylı), yeniden başlamak için.

## Hedef dışı

- Chapter ortasında / kontrol noktalarında kayıt, "kaydet ve çık", elle kaydetme.
- Kayıtta süre, ölüm sayısı, envanter vb. (yalnızca chapter ilerlemesi + tarih).
- Chapter II içeriği; birden fazla bölümlü chapter mantığı (şimdilik Chapter I = tek bölüm).
- Gamepad, kayıtların bulut senkronu, kayıt adlandırma.
- Duraklatma menüsünde yeni ayarlar (Ayarlar paneli olduğu gibi yeniden kullanılır).

## Kaçınılacaklar

- Ana menüye dönüp tekrar girince eski dünyanın parçalarının (ikinci kamera, ikinci oyuncu,
  eski HUD, eski sim durumu) kalması. Mevcut `world check` (1 oyun kamerası, 0 menü kamerası,
  1 oyuncu) her girişte geçmeli.
- Duraklatmadan devam edince oyuncunun zıplaması / Esc'nin hem kapatıp hem açması.
- Bir yuvayı silerken yanlış yuvanın silinmesi; onaysız silme.
- Kayıt dosyası bozuk/eksik diye çökme; bozuk dosyanın sessizce "boş" sayılıp üzerine yazılması
  (bkz. Kayıt dosyası).
- Geliştirici koşularının (ekran görüntüsü, autostart, review vb.) oyuncunun gerçek kayıtlarına yazması.

## Kısıtlar

- Bevy `=0.20.1`, kök `Cargo.toml` değişmez, yeni bağımlılık yok.
- UI menünün mevcut diliyle: 640×360 tasarım birimi, menü piksel fontları (`SERIF`, `SANS_SMALL`),
  cam/altın renkler (`menu/ui.rs`), `ui_scale_for` ölçeği.
- Kurallar motor bağımsız saf modellerde (test edilir); Bevy katmanı yalnızca uygular.

## Yaklaşımlar

1. **Seçilen:** Kayıt seçimi ana menü içinde bir panel (Ayarlar paneli gibi); duraklatma
   `Simulation`'ın mevcut `paused` bayrağı + yeni menü modeli; ana menüye dönüş için oyun
   dünyasındaki tüm varlıklar `DespawnOnExit(AppState::InGame)` ile işaretlenir ve oyun kaynakları
   `OnExit(InGame)`'de sıfırlanır; kayıtlar `anahtar=değer` metin dosyaları.
2. Duraklatmayı ayrı `AppState` yapmak — elendi: `InGame`'den çıkış dünyayı silerdi.
3. Kayıt seçimini ayrı bir ekran/AppState yapmak — elendi: kamp sahnesi her seferinde kapanıp
   yüklenirdi; panel daha hafif ve Ayarlar ile tutarlı.
4. Kayıtları JSON/serde ile tutmak — elendi: kök `Cargo.toml` değişikliği gerekir, 3–4 alan için gereksiz.

## Kullanıcının verdiği kararlar

- Esc ile açılan, sola yaslı, çapraz kenarlı, animasyonla gelen duraklatma paneli; içerik
  `Oyun duraklatıldı / Devam et / Ayarlar / Ana menüye dön`.
- Tek Oyunculu → 3 kayıt (`Kayıt 1`, `Kayıt 2`, `Kayıt 3`), en fazla 3.
- Yeni (ilk kez başlatılan) kayıtta hikâye oynar.
- Kayıt yalnızca chapter sonunda alınır (kontrol noktalarında değil).
- Kayıtlar silinebilir.
- Chapter I bitmiş bir kayıt seçilince Chapter I baştan oynanır (Chapter II gelene kadar).

## Uygulama tasarımı

### Akış

```
MainMenu ─ Tek Oyunculu → [Kayıt paneli] ─ boş yuva  → (kayıt oluşturulur) → Intro(hikâye+kart) → InGame
                                       └─ dolu yuva → Intro(yalnızca kart)            → InGame
InGame ─ Esc → [Duraklatma paneli] ─ Devam et      → oyun sürer
                                   ├─ Ayarlar       → Ayarlar paneli (Geri → duraklatma paneli)
                                   └─ Ana menüye dön → (kararma) → MainMenu
InGame ─ hedefe ulaşıldı (chapter sonu) → seçili yuvaya kayıt + "Kaydedildi" bildirimi
```

### Kayıt modeli (`crates/game_bevy/src/saves.rs`, saf + dosya katmanı)

- `SlotId` 1–3. `SaveData { chapter: u32 /* oynanacak chapter, 1'den başlar */, completed: u32
  /* bitirilmiş en yüksek chapter, 0 = hiç */, saved_at: u64 /* Unix saniye (UTC) */ }`.
  Yerel saat dilimi std ile okunamadığı (ve yeni bağımlılık olmadığı) için tarih **göreli**
  gösterilir: `az önce` (<1 dk), `N dakika önce`, `N saat önce`, `dün`, `N gün önce` —
  saf fonksiyon `relative_age(now_secs, saved_secs) -> String`, test edilir.
- Dosyalar: `<dizin>/kayit1.txt` … `kayit3.txt`. Dizin önceliği: `CROWNWIND_SAVES_DIR` →
  `CROWNWIND_SETTINGS_PATH` verilmişse o dosyanın yanındaki `saves/` → normal ayar dizini +
  `/saves` (`~/.config/crownwind/saves`, `%APPDATA%\crownwind\saves`). Biçim:
  ```
  chapter=1
  completed=0
  saved_at=1795636200
  ```
- **Yuva durumu:** dosya yok → `Empty`; okunup ayrıştırılabildi → `Used(SaveData)`;
  dosya var ama ayrıştırılamıyor → `Corrupt`. `Corrupt` yuva listede "Bozuk kayıt" olarak
  görünür, oynanamaz, yalnızca silinebilir (sessizce üzerine yazılmaz).
- **Ne zaman yazılır:**
  - Boş yuva seçilince, hikâye başlamadan: `chapter=1, completed=0` (oyuncu Chapter I bitmeden
    çıksa bile yuva dolu görünür ve tekrar girince hikâye yeniden oynamaz).
  - Chapter sonunda (bkz. aşağı): `completed = max(completed, bitirilen)`,
    `chapter = min(bitirilen + 1, SON_CHAPTER)`; `SON_CHAPTER = 1` olduğu için Chapter I bitince
    `chapter=1, completed=1` (kullanıcı kararı: Chapter I baştan).
- Yazma: geçici dosyaya yaz + yeniden adlandır (yarım yazılmış kayıt kalmasın). Hata → `warn!`,
  oyun sürer, "Kaydedilemedi" bildirimi.
- Geliştirici koşuları kayıt **yazmaz/silmez**; okuma serbest. Kural `settings::may_persist` ile
  aynıdır, ek olarak `CROWNWIND_SAVES_DIR` de "açık dizin" sayılır (verilmişse yazmaya izin var).
  Menüyü gösteren geliştirici koşularında (ör. `CROWNWIND_FORCE_STORY`) yuva seçilebilir,
  `ActiveSlot` = `Some(n)`, ama yazmalar no-op olur (boş yuva boş kalır).
  Menü atlanan koşular (`CROWNWIND_SKIP_MENU`, review, autoplay, screenshot) yuva seçmeden doğrudan
  Chapter I oynar ve hiç kayıt yazmaz.
- Eski `settings.txt` içindeki `chapter1_seen` anahtarı artık okunmaz/yazılmaz (bilinmeyen anahtar
  olarak yok sayılır); `Settings` yalnızca `subtitles` tutar. Hikâyenin oynayıp oynamayacağını
  seçilen yuvanın yeni olup olmadığı belirler (`CROWNWIND_FORCE_STORY` / `CROWNWIND_SKIP_STORY` yine geçerli).

### Etkin oyun kaynağı

- `ActiveSlot(Option<SlotId>)` kaynağı: menüden seçilen yuva; menü atlanan koşularda `None`.
- `GameSim` artık `OnEnter(InGame)`'de **yeniden oluşturulur** (bugün build'de bir kez):
  `Simulation::new(chapter_level(save.chapter), ...)`. `chapter_level(1) = gc::tutorial_level()`
  (review modunda bugünkü gibi review seviyesi).

### Kayıt seçme paneli (ana menü)

- "Tek Oyunculu" artık doğrudan başlatmaz; `MenuScreen::Saves` panelini açar (Ayarlar paneliyle
  aynı yerde, aynı stil; ana butonlar gizlenir).
- Panel: başlık `Kayıt seç`; üç geniş buton (Ayarlar butonlarından daha geniş, iki satırlı):
  - Boş: `Kayıt 1` + alt satır `Yeni oyun`.
  - Dolu: `Kayıt 1` + alt satır `Chapter I · Windwood Forest · 2 saat önce`;
    `completed ≥ 1` ise başta küçük altın `✓` yerine metin `Tamamlandı ·` (fontta ✓ yok).
  - Bozuk: `Kayıt 1` + `Bozuk kayıt — yalnızca silinebilir`.
  - Altında `Geri`.
- Klavye: ↑↓ seç, Enter/Space oyna, `Delete` (veya `X`) seçili dolu/bozuk yuvayı silmeye sor,
  Esc geri. Fare: hover seçer, sol tık oynar; her dolu/bozuk yuvanın sağında küçük `Sil` düğmesi.
- **Silme onayı:** panelin üstünde küçük bir kutu: `Kayıt 2 silinsin mi? Bu geri alınamaz.`
  `[Vazgeç] [Sil]` — varsayılan seçim `Vazgeç`; Esc = Vazgeç. Onaylanınca dosya silinir, yuva Boş olur.
- Oyna: boş yuva → yuva dosyası oluşturulur → mevcut menü→Intro kararması; dolu yuva → aynı
  kararma; Intro'ya hikâye oynayıp oynamayacağı (`yeni_yuva`) ve chapter bilgisi geçer.

### Intro değişikliği

- `story_should_play(seen, force, skip)` girdisi `seen = !yeni_yuva` olur. Başlık kartı metni chapter'a
  göre seçilir (şimdilik yalnızca Chapter I kartı).
- `StoryEnded` olayı artık `settings.chapter1_seen` yazmaz (yuva zaten oluşturuldu).

### Duraklatma menüsü (`crates/game_bevy/src/pause/`)

- **Açma/kapama:** Esc (yalnızca yeni basış) — `Playing` sırasında açar; menü açıkken Esc =
  `Devam et` (Ayarlar alt panelindeyken Esc = Ayarlar'dan geri). Pencere odağı kaybolunca menü
  açılır (bugünkü otomatik duraklatmanın yerine). Esc menüyü `Playing` **ve** chapter bitti
  (`Completed`) ekranında açar — chapter bitince ana menüye dönüş yolu budur; ölüm animasyonu
  sırasında açmaz. `R` (yeniden başlat) menü açıkken çalışmaz. Zafer paneline ipucu satırı eklenir:
  `R  Tekrar oyna      Esc  Menü`.
- Açıkken `sim.set_paused(true)`; kapanınca `false`. Devam edince basılı tuşlar yutulur
  (`swallow_pressed_keys` gibi) — Enter/Space ile seçilen `Devam et` zıplamaya dönüşmez.
- **Görünüm:** Arkadaki oyun `rgba(0,0,0,0.45)` ile kararır. Sol tarafta, tam yükseklikte, sağ kenarı
  çapraz kesik koyu cam panel (menünün cam rengi, altın 1 px kenar çizgisi çapraz kenar boyunca).
  Panel genişliği üstte ~230, altta ~190 tasarım birimi (çapraz kenar ~40 birim eğim). Çapraz kenar,
  kodla üretilen bir bitmap (panel dolgusu + altın kenar) ile çizilir (Bevy UI'de eğik kenar yok).
  İçerik sola yaslı, ana menüdeki sütunla aynı sol boşluk (24) ve buton ölçüleri:
  başlık `Oyun duraklatıldı` (SERIF, altın), 3 buton, altta ipucu `↑↓ Seç   Enter Onayla   Esc Devam`.
- **Animasyon:** açılışta panel soldan kayar (x: −panel genişliği → 0, 0.22 sn, ease-out), karartma
  0 → 0.45 aynı sürede; kapanışta tersi 0.16 sn. Animasyon gerçek zamanla (`Time<Real>`), oyun durmuşken de çalışır.
- **Ayarlar:** paneli yerinde Ayarlar içeriğine çevirir (aynı model/etiketler: `Altyazılar: Açık/Kapalı`, `Geri`).
  Kod ana menüdeki Ayarlar paneliyle paylaşılır (ortak bileşen).
- **Ana menüye dön:** onay sorulmaz ama butonun altında soluk ipucu
  `Kaydedilmemiş ilerleme kaybolur` (yalnızca bu buton seçiliyken). Seçilince ekran 0.35 sn'de
  kararır → `AppState::MainMenu`.
- Eski HUD `PausePanel` ("Paused" + kontrol tablosu) kaldırılır; kontrol tablosu zaten oyun içi
  rehberde (`Guide`) ve ana menüde var. (Builder: kontrol tablosunu duraklatma panelinin altına
  küçük olarak koymak serbesttir; zorunlu değil.)

### Ana menüye dönüş (dünya yaşam döngüsü)

- `OnEnter(InGame)`'de oluşturulan **her** varlık (seviye, arka plan, oyun kamerası, oyuncu,
  prenses, kontrol noktaları, HUD, efekt/partiküller, duraklatma UI'si) `DespawnOnExit(AppState::InGame)` taşır.
- `OnExit(InGame)`'de sıfırlanan kaynaklar: `ArtReady`, `ArtHandles`, `SceneReady`, `FollowCam`,
  `ForestOrigin`, `Toast`, `ScreenFlash`, `BestTime`, `Guide`, duraklatma modeli; `GameSim`
  bir sonraki `OnEnter(InGame)`'de yeniden kurulur. (Builder: tam liste koddan çıkarılır; ölçüt
  "ikinci girişte her şey ilk girişteki gibi".)
- `MainMenu`'ye girişte menü bugünkü gibi kurulur (kamp sahnesi, fade-in); `MenuReady`,
  `MenuTransition`, `MenuModel` sıfırlanır; menü kayıt paneli değil ana butonlarla açılır.
- `log_single_world_once` her `InGame` girişinde yeniden çalışır ve `IntroCamera`'yı da sayar.

### Chapter sonu ve kayıt

- Chapter sonu = `sim.phase` `Completed`'a geçtiği ilk kare (bugün seviyenin hedefi). Kayıt bir kez
  yazılır; HUD'daki mevcut zafer paneli kalır, toast: `Kaydedildi — Kayıt N`.
- Zafer panelinden `R` ile yeniden oynama bugünkü gibi çalışır (yeni kayıt yazmaz; tekrar bitirince
  tekrar yazar — idempotent).

### Testler (saf modeller)

- `saves.rs`: ayrıştır/yazdır gidiş-dönüş; bozuk/boş/CRLF/BOM içerik → `Corrupt` ya da alan
  varsayılanı (kurallar: `chapter` yoksa veya 0 ise `Corrupt`); dizin yoksa oluşturma; geçici dosya
  + yeniden adlandırma; `may_persist=false` iken yazma/silme no-op; chapter sonu güncellemesi
  (`SON_CHAPTER=1` → `chapter=1, completed=1`).
- Kayıt paneli modeli: gezinme (3 yuva + Geri), boş/dolu/bozuk için eylemler (Oyna, Sil-sor,
  bozukta Oyna yok), silme onayı (varsayılan Vazgeç, Esc = Vazgeç), etiket metinleri.
- Duraklatma modeli: Esc aç/kapat, alt panel Esc davranışı, `Phase` koşulu, animasyon ilerlemesi
  (gerçek zaman, kare hızından bağımsız), Ana menüye dön → çıkış olayı.
- Uygulama testi (MinimalPlugins + StatesPlugin): `InGame → MainMenu → InGame` sonrası
  `DespawnOnExit` işaretli varlık sayısı ilk girişle aynı; `GameSim` yeniden kurulmuş (süre 0).

## Builder'a bırakılanlar

- Panel piksel ölçüleri, çapraz kenar bitmap'inin çizimi, renk tonları (mevcut menü paleti içinde).
- Sıfırlanacak kaynakların tam listesi (ölçüt yukarıda).
- Kayıt paneli buton yerleşimi, `Sil` düğmesinin tam yeri.

## Claude'un verdiği kararlar (kullanıcı değiştirebilir)

1. Kayıt seçimi ana menü içinde panel; duraklatma ayrı state değil.
2. Yuva, boş yuva seçilince hemen oluşturulur (hikâye bitmeden çıkılsa bile dolu görünür).
3. `chapter1_seen` ayarı kalkar; hikâye yeni yuvaya bağlı.
4. Bozuk kayıt "Bozuk kayıt" görünür, yalnızca silinebilir.
5. "Ana menüye dön"de onay yok; ilerleme kaybı ipucu olarak yazılır.
6. Pencere odağı kaybolunca duraklatma menüsü açılır.
7. Eski "Paused" paneli kaldırılır.
8. Kayıtta yalnızca chapter, tamamlanan chapter ve tarih tutulur.
9. Kayıt yeri `~/.config/crownwind/saves/kayit1..3.txt`.
10. Silme: Delete/X tuşu veya `Sil` düğmesi + onay kutusu (varsayılan Vazgeç).
11. Kayıt tarihi göreli gösterilir (`2 saat önce`); dosyada Unix saniye (yeni bağımlılık yok).
12. Chapter bitti ekranında Esc duraklatma menüsünü açar (ana menüye dönüş yolu).
13. Geliştirici koşularında yuva seçilebilir ama yazılmaz; `CROWNWIND_SAVES_DIR` /
    `CROWNWIND_SETTINGS_PATH` açık dizin sayılır ve yazmaya izin verir.
