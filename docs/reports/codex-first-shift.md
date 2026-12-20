# Codex FIRST SHIFT raporu

Çalışma dizini `/home/smurat/Projects/crownwind-codex`, dal `agent/codex-assets`. Başlangıçta çalışma ağacı temizdi.

## Teslim

| Değişen dosya | İçerik |
| --- | --- |
| `crates/asset_pipeline/src/main.rs` | İçerik dizinlerini veya belirtilen tek dosyayı doğrulayan CLI. Hatalarda dosya yolunu ve nedeni bildirir. |
| `crates/asset_pipeline/src/manifest.rs` | Sabit v1 şemalarının alan, tür ve aralık denetimleri. Klip içinde yinelenen indeksleri, sınır dışındaki geometriyi ve katı karoda doğmayı yakalar. Altı birim testi içerir. |
| `crates/asset_pipeline/tests/cli.rs` | İki örneği, toplu taramayı, tanıları ve çıkış kodlarını sınayan üç entegrasyon testi. |
| `content/README.md` | Kullanım, sayı gösterimi ve karo sınırları. |
| `content/characters/prince_debug.json` | Dört hareket durumu ve 13 hücre için özgün geçici animasyon planı. |
| `content/levels/wind_steps.json` | 16 piksel karolarla 30×12 boyutunda özgün deneme parkuru. |
| `assets/ART_SPEC.md` | Palet, silüet, pivot, saç ve pelerin hareketi, kaynak ve lisans kaydı. |
| `docs/reports/codex-first-shift.md` | Bu teslim raporu. |

## Kontroller

| Komut | Sonuç |
| --- | --- |
| `cargo fmt --all -- --check` | Geçti. |
| `cargo test --offline --locked -p asset_pipeline` | 6 birim ve 3 CLI testi geçti. |
| `cargo clippy --offline --locked -p asset_pipeline --all-targets -- -D warnings` | İlk turdaki gereksiz kapanış düzeltildi. Son tur uyarısız geçti. |

Kapsam tek karoluk doğma noktasını denetler. Oyuncu hitbox boyutu ve parkurun oynanabilirliği daha sonraki oyun entegrasyonunda sınanacak. Animasyon görselleri henüz çizilmedi. Tamsayı alanları u64 aralığını, ondalık ve üslü gösterimler serde_json kayan nokta hassasiyetini kullanır.

## Yerel commit ve entegrasyon

Commit SHA’sı yok. Dosyalara yazma başarılı oldu. `git add`, bağlı çalışma ağacının indeks kilidini oluştururken `Read-only file system` hatası verdi. Kilit yolu `/home/smurat/Projects/crownwind-game/.git/worktrees/crownwind-codex/index.lock`. FIRST SHIFT yetki yükseltmeye izin vermiyor.

Git çalışma ağacı üstverisine yazılabilen bir oturumda, bu çalışma dizininde ve `agent/codex-assets` dalında yerel commit için:

```sh
git add -- assets/ART_SPEC.md content/README.md content/characters/prince_debug.json content/levels/wind_steps.json crates/asset_pipeline/src/main.rs crates/asset_pipeline/src/manifest.rs crates/asset_pipeline/tests/cli.rs docs/reports/codex-first-shift.md
git diff --cached --check
git commit -m "Validate Crownwind animation and level manifests"
```

Entegratör yerel commit'i inceledikten sonra entegrasyon dalında çalışma alanının testlerini çalıştırabilir. Oyun yükleyicisi bağlanırken seviye örneğinin sol üst başlangıç ve aşağı doğru artan y ekseni kuralı doğrulanmalı.

## Bölüm I öğreticisi · 29 Kasım 2026

Son Claude sürümü `2eb76da` temel alındı. Uygulama commit’i `eb09569`, dal `codex/chapter-one-tutorial`.

- `crates/game_bevy/src/hud.rs` içindeki sayaç ve sabit kontrol tablosu kaldırıldı.
- `crates/game_bevy/src/tutorial/mod.rs` hareket, değişken yükseklikte zıplama ve ilk duvara yaklaşınca açılan duvar sıçraması kartlarını yönetir. Enter veya sayısal Enter her basışta bir adım ilerletir. Oyuncu kartı okurken dünya simülasyonu bekler.
- `crates/game_bevy/src/tutorial/copy.rs` Türkçe ve İngilizce metinleri içerir. Varsayılan Türkçedir. İngilizce için `CROWNWIND_LANGUAGE=en` kullanılabilir. Oyun içinden dil seçimi bu teslimatın dışındadır.
- `crates/game_bevy/src/lib.rs`, `lifecycle.rs` ve `review.rs` içindeki oyun döngüsü, bölüm geçişleri ve görsel inceleme modu yeni öğreticiye uyarlandı.
- `cargo fmt --all -- --check`, `git diff --check`, `cargo build --offline --locked -p game_app` ve `cargo clippy --offline --locked --workspace --all-targets -- -D warnings` başarılı.
- `cargo test --offline --locked --workspace` sonucunda 266 test geçti. Bir tanılama testi varsayılan olarak atlandı. İlk kartın Türkçe görünümü oyun içi ekran görüntüsüyle incelendi. Enter geçişleri ve duvar kartının tetiklenmesi otomatik testte doğrulandı.
- Oynanabilir derleme bu dalın çalışma klasöründe `target/debug/game_app` olarak hazır. Entegrasyon için bu dalın Bölüm I başlangıcını ve ilk duvar geçişini oynayarak inceleyin.

## FPS sayacı · 29 Kasım 2026

`aa6d2fa` commit’i ana menü ve duraklatma ayarlarına “FPS sayacı” seçeneğini ekler. Normal oturumda tercih kaydedilir. Eski ayar dosyalarında ve ilk açılışta sayaç kapalıdır. Açıldığında oyun penceresinin sağ üstünde, son yarım saniyedeki çizim karelerinin gerçek zamana oranı gösterilir.

Değişen kaynaklar `crates/game_bevy/src/` altında `fps.rs`, `lib.rs`, `menu/model.rs`, `menu/ui.rs`, `pause/mod.rs`, `pause/model.rs` ve `settings.rs`.

`cargo test --offline --locked --workspace` ile 267 test geçti, bir tanılama testi atlandı. `cargo fmt --all -- --check`, `git diff --check`, `cargo clippy --offline --locked --workspace --all-targets -- -D warnings` ve `cargo build --offline --locked -p game_app` başarılı. Oyun içi ekran görüntüsünde sağ üstte “FPS 65” görüldü. Sayaç yaklaşık bir değer gösterir. Entegrasyon için öğretici dalındaki bu commit dahildir.

## Normal menü açılışı · 29 Kasım 2026

`bb34925` ile `crates/game_bevy/src/tutorial/mod.rs` içindeki oynanış koşulu, bölüme özel Guide kaynağının ana menüde bulunmamasını ele alır. Bölüm giriş ve çıkışlarında aynı hatayı yakalayan regresyon testi eklendi.

`cargo test --offline --locked --workspace` ile 268 test geçti, bir tanılama testi atlandı. `cargo fmt --all -- --check`, `git diff --check`, `cargo build --offline --locked -p game_app` ve `cargo clippy --offline --locked --workspace --all-targets -- -D warnings` başarılı. Normal masaüstü açılışı ve ayrı bir menü ekran görüntüsü doğrulandı. Düzeltme yerel öğretici dalına kaydedildi; entegrasyonda bu commit de alınmalı.

## Bölüm I kapanışı · 30 Kasım 2026

Commit `73d4bd9`. Değişiklikler `crates/game_bevy/src/{world,view,animation,hud,effects}.rs` içinde. Kamera son konumunda kalır, prens sağa yürüyüp kadrajdan çıkar ve ardından Türkçe bölüm kartı görünür. Hedefteki prenses ve süre paneli kaldırıldı. Yürüyüş sunum katmanındadır; kayıt mevcut hedef olayında yapılır.

`cargo build --offline -p game_app`, `cargo test --offline --workspace` (266 geçti, bir tanılama testi atlandı), `cargo fmt --all -- --check`, `git diff --check` ve `cargo clippy --offline --workspace --all-targets -- -D warnings` başarılı. Otomatik oynanış sonunda oyun içi görüntüde boş çıkış platosu ve Türkçe kart doğrulandı. Entegrasyonda öğretici dalının bu commit'i de alınmalı.

## Konuşma barı taslakları · 30 Kasım 2026

`assets/previews/dialogue-concepts/` altında üç PNG ve üç hareketli GIF taslağı, iki portre ve iki kare şeridi hazırlandı. İlk iki kullanıcı referansının sağdaki portreleri ve Crownwind'in ilk sinematik sahnesi kullanıldı. PixelLab üretimleri prens için `adbc507b-da19-44ee-b5c2-5ce23625413e`, prenses için `d0cfe593-6ee4-44ff-9fe4-d0bedcf77639`. Her biri 144×116 boyutunda bir giriş ve dört üretilen kare içeriyor. Üç GIF için ImageMagick identify beş kare doğruladı. Bunlar örnek replik içeren tasarım önizlemeleridir. Oyuna bağlama adımı kullanıcı seçimini bekliyor.

## Parkur üzerinde konuşma barları

İkinci kontrol noktasında oyun içi görüntü alındı. Pencerenin boş kenarları kırpıldı ve üç animasyonlu yerleşim assets/previews/dialogue-concepts/parkur/ içine kaydedildi. Üç GIF'in ilk kareleri birlikte görsel olarak kontrol edildi. Oyun kodu değişmedi. Entegrasyon, yerleşim seçimine bağlıdır.

## Beş konuşma senaryosu · 30 Kasım 2026

assets/previews/dialogue-concepts/sahneler/ altında beş animasyonlu taslak hazırlandı. GIF kare sayıları Pillow ile 34, 34, 68, 102 ve 136 olarak kontrol edildi. Prens ve prenses mevcut animasyonları, izci ve fenerci özgün geçici çizimleri kullanır. Hareket ve giriş-çıkış zamanlaması önizleme için canlandırılmıştır. Oyuna entegrasyon kullanıcı onayını bekler.

## Prensin açılış konuşması · 30 Kasım 2026

Bölüm I başlangıcında dört zamanlanmış replik ve ardından ilk öğretici kartı. Hareket serbest, duraklama sırasında replik süresi korunuyor. Kaynaklar crates/game_bevy/src/lib.rs, tutorial/{mod,opening,copy}.rs (game_bevy/src altında) ve assets/dialogue/prince-speaking.png. İlk replik oyunda görsel olarak, dört replikten ilk derse geçiş otomatik testte doğrulandı. cargo build --offline --locked -p game_app, cargo test -j 1 --offline --locked --workspace (267 geçti, bir tanılama testi atlandı), cargo clippy --offline --locked --workspace --all-targets -- -D warnings başarılı. Otomatik onay incelemesi game_bevy sahipliği nedeniyle commit'i reddetti. Değişiklikler yerel çalışma kopyasında hazır.

## Bölüm II geçişi · 2 Aralık 2026

Prens çıktıktan sonra dolan üç saniyelik çizgi, Esc ile ana menüye dönüş ve süre sonunda oynanabilir geçici Bölüm II başlangıcı eklendi. Eski tamamlanmış kayıtlar buradan devam eder. R ile yeniden başlatma kaldırıldı. Önceki sohbet barı ve portre büyütmesi de aynı yerel derlemede bulunur.

Değişen geçiş kaynakları crates/game_bevy/src altında hud.rs, lib.rs, lifecycle.rs, saves.rs, progress.rs, pause/mod.rs ve menu/{mod,model,saves_ui}.rs. cargo build --offline --locked -p game_app, cargo test --offline --locked -j1 --workspace (269 geçti, bir tanılama testi atlandı), cargo clippy --offline --locked --workspace --all-targets -- -D warnings başarılı. Otomatik oynanışta ilk parkur tamamlandı ve ikinci sahnenin yüklendiği gözlendi. Üçüncü saniyede Esc önceliği ayrıca test edildi. Bölüm II mekanikleri sonraki işe bırakıldı. Önceki game_bevy commit işlemi sahiplik nedeniyle reddedildiğinden çalışma klasöründe commit edilmeden teslim edildi.

## Ashbrook Phase 1 · ilk dış mekân çalışması

Bevy 0.20.1 ve mevcut Bölüm I → II geçişi kullanıldı. lifecycle.rs, ashbrook.rs, background.rs, hud.rs ve lib.rs, Bölüm II'nin geçici açıklığını 2240 birimlik yürüyüş güzergâhına dönüştürüyor. Mevcut iki arka plan katmanı Bölüm II'de akşam renkleriyle çiziliyor. PixelLab dış görünüşleri assets/environment/ashbrook/ altında: cottage.png (21fe43e2-eb35-4b6d-b003-0043119d257a), forge.png (ef84f0d9-19b4-4d71-af61-623aeeaa6bb3), inn.png (93e43d1d-3415-484f-9962-2422cba0746d). PNG'ler araç çıktısında görsel olarak incelendi. Altı NPC ve her biri için iki yanıt content/dialogue/ashbrook.tr.tsv dosyasında.

cargo test --offline --locked -p game_core: 97 geçti, bir tanılama testi atlandı. cargo check --offline --locked -p game_app, cargo fmt --all -- --check ve git diff --check başarılı. Oyun içi yeni ekran görüntüsü, tam çalışma alanı testleri ve performans ölçümü bu aşamada doğrulanmadı.

M2.1 denetimi ve M2.2 dış ortamının ilk kısmı hazır. Kuyu ve oduncu alanı, kapılar ve iç mekânlar, NPC sprite ve davranışları, diyalog verisinin arayüze bağlanması ve han konaklaması bekliyor. Çalışma kopyasında önceki commit edilmemiş değişiklikler de var. Bu kesit için commit oluşturulmadı.

## Külpınar kapıları, sakinleri ve han

- ashbrook.rs dış yapılara kuyu ve kulübeyi ekliyor. İki ev, demirci, kulübe ve han kapıları aynı kararmalı geçişi kullanıyor. Çıkışta dış harita ve kapı konumu geri yükleniyor. view.rs iç mekân kamerasını sabit oda sınırlarına sıkıştırıyor.
- ashbrook/dialogue.rs, content/dialogue/ashbrook.tr.tsv içinden altı NPC ve iki soru yüklüyor. E, yön tuşları, Enter, 1/2, fare ve Escape bağlandı. Hancı ikinci sorusunun ardından konaklama teklif ediyor. Dinlenme bilgisi bölüm oturumunda tutuluyor.
- PixelLab çizimleri assets/environment/ashbrook/ altında. Kulübe 74637980-ec23-4588-b744-97435df01b5f, ev içi 48bdd272-33c6-4993-8176-91266ce797c6, demirci içi 1f8bd0e1-a823-4320-a366-ca1867a2118d, han içi 6573e758-f5a3-4f9d-859d-d1637e8d47cd, kulübe içi 1eb17847-1bba-49ea-95d0-5faabe764800, kuyu c40205f5-a7dc-43aa-bf49-560312a0c832, NPC sayfası 833105ba-c1a2-48db-b5ee-901492e939aa.
- Kayıttan Külpınar'a giriş ve muhafızın görünümü gerçek oyun penceresinde doğrulandı. Görüntü /tmp/ashbrook-gareth.png. Kapı dönüşü ve altı NPC'nin soru verileri için testler eklendi.
- NPC kare animasyonları, kalıcı konaklama durumu, kapsamlı kapı/diyalog görsel kontrolleri ve ayrı performans karşılaştırması açık. İki ev tek iç mekân çizimini paylaşıyor. Değişiklikler yerel çalışma kopyasında.
- Son doğrulama: cargo test --offline --locked -j1 --workspace 271 geçti, sıfır başarısız, bir mevcut tanılama testi atlandı. cargo build --offline --locked -p game_app ve cargo clippy --offline --locked -p game_bevy --all-targets -- -D warnings başarılı. Biçim ve diff doğrulaması geçti. Uygulama commit'i oluşturulmadı.

## Külpınar diyalog ve ölçek düzeltmesi

- crates/game_bevy/src/dialogue_style.rs ve tutorial/opening.rs mevcut prens barının çerçeve, renk ve madalyon düzenini NPC konuşmalarıyla paylaşır. ashbrook/dialogue.rs soru seçimini açık barın içine alır. Seçilen soru solda prensin animasyonlu portresiyle, yanıt sağda NPC portresiyle görünür. Altı yeni madalyon assets/environment/ashbrook/ içinde mevcut PixelLab karakter çizimlerinden kırpıldı.
- ashbrook.rs dış yapılarda temel ve kapı eşiklerini zeminle hizalar. İç çizimler kendi en-boy oranında küçültülür ve her görselin taban satırı yürüyüş çizgisine sabitlenir. view.rs oda kamerasını sabitler. lib.rs oda içinde hareketi yürüme temposunda tutar.
- Gerçek oyun görüntülerinde muhafızın soru seçenekleri (/tmp/ashbrook-fix-qa/real-question.png), prensin seçilen sorusu (/tmp/ashbrook-fix-qa/final-question.png) ve ev içindeki hareket (/tmp/ashbrook-fix-qa/final-house.png) görüldü. Görsel testte gerçek giriş sistemine geçici E, 1 ve D girdileri verildi. Son derleme bu test sürücüsü çıkarılarak alınır. Fare akışı ve dört modelin tüm iç mekânları ayrı ayrı görsel olarak incelenmedi.
- Önceki yerel Phase 1 değişiklikleriyle birlikte çalışma kopyasında. Bu düzeltme için ayrı commit oluşturulmadı.
- Son kontroller: cargo fmt --all -- --check, git diff --check, cargo clippy --offline --locked --workspace --all-targets -- -D warnings ve cargo build --offline --locked -p game_app geçti. cargo test --offline --locked -j1 --workspace sonucunda 271 test geçti, bir mevcut tanılama testi atlandı.

### Ashbrook dialogue, actors and room scale revision

Changed crates/game_bevy/src/ashbrook.rs, crates/game_bevy/src/ashbrook/dialogue.rs,
crates/game_bevy/src/lib.rs, assets/environment/ashbrook/{*-actor.png,*-talk.png,*-room.png}
and assets/ASSET_PROVENANCE.md. Right NPC speech times Unicode characters at
0.08 s each, then dims while the left Prince panel accepts questions. Six
villagers use new actor and portrait atlases. Gareth and Rowan have separate
four-pose walking cycles, all six use idle and speaking frames. The four
full-view room backgrounds share the collision floor. Inn wake-up reconstructs a
grounded player at the bed inside the collision boundaries.

Verified cargo fmt --all -- --check, cargo clippy --offline --workspace
--all-targets -- -D warnings, cargo test --offline --workspace (273 passed,
one ignored), git diff --check. Built the normal game_app after removing the
temporary screenshot input driver. Captured the house, inn and two simultaneous
dialogue panels in-engine. The regression test advances 120 frames after waking.
Forge and cabin were checked as source art, not captured in-game in this pass.
No commit SHA. The runtime edits depend on the preceding uncommitted Ashbrook
integration, and staging that integration was previously declined. Integration
step: review and commit the linked Ashbrook worktree changes together.

NPC motion follow-up: revised six actor atlases and six talk medallions in
assets/environment/ashbrook. Idle frames use local cloth shading and speech
uses local mouth pixels. Compared alpha bounds across the edited frames and
verified identical lower-body pixels throughout all six speech cycles. Static
prince/Rowan comparison and Rowan animated proof exported to /tmp. No engine
change, in-game playback check or commit in this pass. Review style direction
before replacing playable character art.

### Art direction comparison, isolated reference stage

Added assets/prototypes/art_direction/{README.md,viewer,captures}. The viewer
uses Bevy 0.20.1 in its own workspace and reads production art without changing
it. Keys 1–4 select complete sets, Tab changes the framing and F12 captures it.
The current-art reference stage has three actors under the comparison camera.
Ran the normal game executable with an isolated screenshot request. Separate
viewer cargo build, fmt and clippy checks passed. Captures are under the
prototype directory. PixelLab capability and balance checks succeeded before
the MCP was removed from the session. Plugin discovery returned no matching
PixelLab plugin. No generation job was submitted. A/B/C art, comparative
renders and visual assessments await restoration of that MCP. No style selected.

## Türkçe ses seçmeleri · 24 Kasım 2026

[CUDA dinleme paneli](../../crates/asset_pipeline/voice_lab/.local/runs/cuda-2026-11-24/index.html) · [CPU dinleme paneli](../../crates/asset_pipeline/voice_lab/.local/runs/comparison-2026-11-24/index.html) · [Kurulum, yeniden üretim ve çıktı düzeni](../../crates/asset_pipeline/voice_lab/README.md)

### Teslim

- `crates/asset_pipeline/voice_lab/setup.sh` sabit model revizyonlarını ve Python paketlerini proje içindeki izole 3.12 ortamlarına kurar. `dialogue.json` 14 repliği, ses profillerini ve kullanılan model parametrelerini içerir.
- `generate.py` her model, karakter, profil ve duygu için paketlerin orijinal PCM WAV dışa aktarımını, eşitlenmiş kopyayı ve ölçümleri yazar. `panel.py` ile `panel.html` çevrimdışı çalışan, filtrelenebilir dinleme sayfasını üretir.
- Seslen 19 replik ve 12 ad testi, Pocket 22 replik ve 16 ad testi üretti. CUDA ve CPU panellerinin her birinde 69 özgün üretim ve 69 eşitlenmiş kopya var. Kayıtlar, model ve sanal ortamlar Git dışında yerel `.local/` dizinindedir.
- Kael ve Elara için özgün ve heceli girişler ayrı kaydedildi. Seslen’in sesbilgisel ön işleminde örneğin `Kael` → `kaˈel`, `Ka-el` → `ˈka ˈel` elde edildi. Pocket ön işlemcisi iki yazımı ayrı girdi olarak tuttu. Bu denetim girdinin değiştiğini doğrular. İşitilen telaffuz, doğallık ve dramatik ton için değerlendirme dinleme panelinde yapılır.

### Yerel ölçümler

Fedora 45 x86-64, AMD Ryzen 9 8945HS, 14 GiB işletim sistemine görünür RAM, RTX 4060 Laptop 8.188 MiB, NVIDIA 620.70.06. Kurulu CPython 3.12.16, uv 0.13.7 ve FFmpeg 9.0.2 kullanıldı. Seslen 0.3.16, ONNX Runtime 1.32.0, NumPy 2.5.5, turkce-vurgu 0.1.9 ve turkce-normalize 0.1.11 ile çalıştı. Pocket Turkish 0.1.0, Pocket TTS 3.3.0 ve PyTorch 2.12.1 kullanır. Her ortamın tam paket listesi yerelde `.local/*-versions.txt` dosyalarına kaydedilir.

| Model ve çalışma biçimi | Model boyutu | Yükleme | Tepe süreç RAM’i | Örneklenen tepe süreç VRAM’i | Üretim toplam / medyan | Toplam WAV / gerçek zaman oranı |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Seslen CPU, 4 iş parçacığı | 325,74 MB | 0,81 sn | 517 MiB | Ayrılmadı | 20,69 / 0,595 sn | 78,55 sn / 0,263 |
| Seslen CUDA, 4 CPU iş parçacığı | 325,74 MB | 4,98 sn | 1.684 MiB | 922 MiB | 10,04 / 0,161 sn | 78,55 sn / 0,128 |
| Pocket CPU, 1 iş parçacığı | 438,34 MB + 1,11 MB ses referansı | 21,79 sn | 1.207 MiB | Ayrılmadı | 40,52 / 0,854 sn | 98,66 sn / 0,411 |
| Pocket CUDA, 1 CPU iş parçacığı | 438,34 MB + 1,11 MB ses referansı | 8,14 sn | 1.603 MiB | 818 MiB | 8,95 / 0,196 sn | 98,42 sn / 0,091 |

Yükleme süresine Python paketlerinin ilk içe aktarımı dâhil. Üretim süresi WAV yazma ve eşitleme işlemlerini dışarıda bırakır. RAM, Linux süreç RSS tepesidir. VRAM, yükleme ve her üretim sonrası `nvidia-smi` ile örneklenen süreç belleğidir ve CUDA bağlamını içerir. Gerçek zaman oranı toplam üretim süresinin WAV süresine bölümüdür. Replik bazındaki ölçümler panel klasöründe ilgili modelin `metrics.json` dosyasındadır.

Seslen CUDA ilk replikte 4,263 sn, sonraki repliklerde 0,047–1,456 sn sürdü. ONNX Runtime iki ağda CUDA sağlayıcısını bağladı ve ağlar arası veri kopyalama düğümleri için uyarı verdi. Pocket CUDA’da PyTorch model tepesinde 605 MiB etkin bellek ayırdı ve 678 MiB önbelleğe aldı.

### Lisanslar

| Model | Yazılım | Ağırlıklar ve sesler |
| --- | --- | --- |
| Seslen TTS · Mehmet Veysel Delibaş | MIT | Ağırlıklar ve hazır sesler CC BY-SA 4.0. Yayıncı, dinleyiciye kaydın yapay zekâ ürünü olduğunun bildirilmesini ister. Gerçek kişiyi taklit, dolandırıcılık ve dezenformasyon yasaktır. |
| Pocket TTS Turkish · Khaled Moawad, Ammar Rashed ve Ekrem Çetinkaya | Türkçe Python paketi Apache-2.0 | Ağırlıklar CC BY 4.0. Temel Kyutai Pocket TTS ağırlıkları da CC BY 4.0. Model kartı, gerçek kişi sesi klonlama için açık rıza ister. Bu seçmelerde hazır sentetik profiller kullanıldı. |

CC BY ve CC BY-SA ticari kullanıma izin verir. Lisanslı materyal paylaşıldığında üretici atfı, lisans bağlantısı ve değişiklik kaydı gerekir. CC BY-SA, lisanslı materyalin dağıtılan uyarlamalarına aynı veya uyumlu lisans şartını ekler. Seçilen WAV’lar ileride yayımlanacaksa koşullar, ağırlıkların lisansından ses çıktısına otomatik sonuç çıkarılmadan ilgili kullanım ve dağıtım için teyit edilmeli. [Seslen kodu ve kullanım şartları](https://github.com/seslen-tr/seslen-tts#lisans-ve-kullanım-koşulları) · [Seslen model dosyaları](https://huggingface.co/seslen-tr/seslen-tts/tree/main) · [Pocket model kartı](https://huggingface.co/wite-tech/pocket-tts-turkish) · [Pocket paket lisansı](https://pypi.org/project/pocket-tts-turkish/) · [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)

### Kontroller, sorunlar ve sonraki adım

- `UV_OFFLINE=1 bash setup.sh all`, `UV_OFFLINE=1 bash setup.sh seslen-cuda` ve `UV_OFFLINE=1 bash setup.sh pocket-cuda` önbellekten tamamlandı. İki CPU ortamı ve Pocket CUDA ortamı `uv pip check` doğrulamasından geçti. Seslen CUDA’da CPU ORT dağıtımının yerini aynı Python içe aktarımını sağlayan GPU ORT dağıtımı aldı. Başarılı 31 WAV üretimi çalışma zamanı doğrulamasıdır.
- `bash -n setup.sh`, `python3 -m py_compile generate.py panel.py`, `python3 -m json.tool dialogue.json` ve `git diff --check` geçti.
- Zen yerel dosya modunda her panelde 138 WAV’ın meta verisini açtı. Karakter ve model filtreleri, Pocket komutan filtresindeki boş durum ve her modelden bir sesin oynatımının ilerlemesi doğrulandı.
- Orijinal ve eşitlenmiş dosyalar 24 kHz, mono, 16 bit PCM. CPU kopyaları −20,43 ile −19,95 LUFS, CUDA kopyaları −21,04 ile −19,76 LUFS arasında. En yüksek ölçülen tepe −1,50 dBTP. Tepe sınırı CPU’da üç, CUDA’da yedi kayıtta hedef kazancı kısıtladı.
- İlk FFmpeg ölçümünde JSON alan adından sonra gelen boşluk ayrıştırmayı durdurdu. Ayrıştırıcı düzeltildi ve iki model yeni bir çıktı klasörüne baştan üretildi. İlk denemedeki dışa aktarımlar kendi klasöründe kaldı.
- Kısıtlı çalışma ortamı NVIDIA aygıtlarını göstermedi. Ana oturumda `nvidia-smi` sürücü ve kart erişimini doğruladı. PyTorch CUDA’nın ilk kurulumunda `pypi.nvidia.com` üzerindeki NVTX indirmesi zaman aşımına uğradı. Kurulum yolu, resmî PyTorch tekerini doğrudan ve CUDA bağımlılıklarını PyPI üzerinden alacak biçimde değiştirildi.
- Sonraki adım kullanıcının karakter profillerini ve ad telaffuzlarını dinleyerek seçmesi. Depo değişiklikleri ses seçmesi araçları ve bu raporla sınırlı.

Yerel commit kimliği [commit.txt](../../crates/asset_pipeline/voice_lab/.local/commit.txt) dosyasında kaydedilir. Git geçmişinden `git log -1 --format=%H -- crates/asset_pipeline/voice_lab` ile alınabilir.
