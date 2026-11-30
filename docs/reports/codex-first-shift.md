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
