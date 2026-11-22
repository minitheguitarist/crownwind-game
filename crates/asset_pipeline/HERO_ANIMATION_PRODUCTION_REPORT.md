# Crownwind kahraman animasyonları

| Dosya | Boyut ve kullanım |
| --- | --- |
| `assets/characters/prince_v3_atlas.png` | 1280×96 RGBA. 20 kare. |
| `assets/characters/princess_v4_atlas.png` | 1280×96 RGBA. 20 kare. |
| `content/characters/prince_v3.json`, `content/characters/princess_v4.json` | v1 manifestler. Klip indeksleri, FPS, döngü ve pivot. |
| `assets/characters/prince_v3_animation_source.png` | 64×96 RGBA. Onaylı prens paftasından ayrılan yerel üretim kaynağı. |
| `assets/previews/hero_animation_preview.png` | 737×929. 40 kare, 1× ölçekte. |
| `assets/previews/hero_windwood_preview.png` | 480×270. Koşu ve rüzgârda bekleme pozları, 1× ölçekte. |

| Kahraman | Klip | İndeksler | FPS | Döngü |
| --- | --- | --- | --- | --- |
| Prens | idle | 0–3 | 5 | Evet |
| Prens | run | 4–11 | 12 | Evet |
| Prens | jump | 12–15 | 10 | Hayır |
| Prens | fall | 16–19 | 8 | Evet |
| Prenses | idle | 0–3 | 5 | Evet |
| Prenses | wind_idle | 4–9 | 7 | Evet |
| Prenses | walk | 10–15 | 9 | Evet |
| Prenses | reaction | 16–19 | 7 | Hayır |

Prens, son onaylı paftanın tam boy çiziminden üretildi. Koşu, zıplama ve
düşüş pozları eklem noktalarıyla ayrı konumlandırılan bacak ve eldiven
parçalarını kullanıyor. Yüz gövdeyle birlikte hareket ediyor. Saçın arka
uçları ve pelerin kıvrımları ayrı hareket ediyor. Prenses, onaylı konseptten
üretilen `princess_v3_master.png` üzerinden çalışıyor. Saçın arka kütlesi,
etek ve ayakkabılar ayrı katmanlar. Tepki klibinde omuz ve kol da hareket
ediyor. Portre eşleşmeleri için mevcut `prince_v3_portrait.png` ve
`princess_v3_portrait.png` kullanılabilir.

## Bevy için

Her atlas 20×1 ızgara, 64×96 hücre ve sıfır boşluk kullanıyor. Yakın komşu
filtrelemesiyle çizilecek. Ortak pivot hücrenin sol üstünden (32, 88).
Ortalanmış bir sprite’ı ayak noktasından 40 piksel yukarı yerleştirin.
Koşunun temas karelerinde taban 87. satırda, uçuş karelerinde yukarıda.
Klipleri geçen süreyle yürütün. Döngüsüz klipler durum değişimine kadar
son kareyi tutabilir. Zıplama yüksekliği ve çarpışmalar oyun fiziğine ait.

## Yeniden üretim ve doğrulama

Python 3 ve Pillow ile `python3 -B crates/asset_pipeline/tools/draw_hero_animations.py`
komutu atlasları, manifestleri ve önizlemeleri üretir. `--check` ekleyerek
bayt karşılaştırması yapın. Kaynak prens PNG’sini onaylı 1448×1086 paftadan
yeniden üretmek için `--approved-sheet /pafta/yolu.png` ekleyin. Bu seçenek
de bayt eşleşmesiyle doğrulandı. Paftanın SHA-256 özeti
`232d54458fcbfc3d69c372527de361f85806557bb478baf912a9195055285ae2`.

- Üretici 40 görünür karenin benzersizliğini, sınırlarını, alfa kanalını ve temas satırlarını doğruladı.
- ImageMagick PNG boyutlarını ve saydamlığı doğruladı. İki önizleme ve koşu karelerinin büyütülmüş kesiti görsel olarak incelendi.
- `cargo fmt --all -- --check` ve `cargo clippy --offline --locked -p asset_pipeline --all-targets -- -D warnings` geçti.
- `cargo test --offline --locked -p asset_pipeline` 13 testte geçti. Yeni CLI testi iki üretim manifestini kendi atlaslarına karşı denetliyor.

Koşu temposunun dünya hızına uyumu ve oyun kamerasındaki okunabilirlik Bevy
entegrasyonunda sınanacak. Prensesin uzun eteği adımların büyük kısmını örtüyor.
Yerel teslim SHA’sı `git log -1 --format=%H -- crates/asset_pipeline/HERO_ANIMATION_PRODUCTION_REPORT.md` ile bulunur.
