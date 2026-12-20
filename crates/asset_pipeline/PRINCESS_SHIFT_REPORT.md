# Crownwind prenses prototipi

Genç yetişkin prensesin silüetini uzun altın saç, ayrı ön tutam ve fildişi
etek belirliyor. Gül pembesi paneller, ince altın şerit ve yeşim renkli
taş taşıyan küçük taç hem ana çizimde hem portrede yer alıyor. Prensle aynı
koyu kontur, sıcak ten tonları ve üstten gelen ışık kullanıldı. Ana çizim,
atlasın 0 numaralı karesi.

| Dosya | Boyut ve işlev |
| --- | --- |
| `assets/characters/princess_debug.png` | 448×48 RGBA atlas. Boşluksuz 14 adet 32×48 kare. |
| `assets/characters/princess_portrait.png` | 96×96 RGBA hikâye portresi. |
| `assets/previews/princess_preview.png` | 592×448 inceleme panosu. Tüm kareler, portre ve prensle aynı ölçekte karşılaştırma. |
| `content/characters/princess_debug.json` | v1 manifest, pivot (16, 44). |
| `crates/asset_pipeline/tools/draw_princess.py` | Python standart kütüphanesiyle yeniden üretim ve denetim. |
| `assets/ASSET_PROVENANCE.md` | Üç görselin kaynak ve lisans kayıtları. |

| Klip | İndeks | FPS | Hareket |
| --- | --- | --- | --- |
| idle | 0–3 | 5 | Nefes, elde küçük değişim ve hafif saç hareketi. |
| wind_idle | 4–7 | 7 | Dört arka saç açıklığı, önden takip eden tutam ve gecikmeli etek ucu. |
| walk | 8–11 | 8 | Dönüşümlü taban teması, kol salınımı ve etek değişimi. |
| reaction | 12–13 | 6 | Kaş ve ağız tepkisiyle el göğse yükselir. |

## Doğrulama

- `cargo fmt --all -- --check` geçti.
- `cargo test --offline --locked -p asset_pipeline` geçti. 8 birim, 4 CLI testi.
- `cargo clippy --offline --locked -p asset_pipeline --all-targets -- -D warnings` geçti.
- `cargo run --offline --locked -p asset_pipeline -- animation content/characters/princess_debug.json assets/characters/princess_debug.png` geçti.
- `python3 -B crates/asset_pipeline/tools/draw_princess.py --check` 14 benzersiz kareyi, ortak taban çizgisini, manifesti ve üç PNG’nin baytlarını doğruladı. Görselleri tekrar üretmek için aynı komutu `--check` olmadan çalıştırın.
- ImageMagick boyutları ve atlas ile portrenin saydamlığını doğruladı. Prens üreticisinin `--check` denetimi geçti.

## Bevy ve hikâye sahneleri

14×1 atlas, 32×48 hücre, sıfır boşluk ve en yakın komşu filtrelemesi kullanın.
Pivot hücrenin sol üstünden (16, 44). Ortalanmış sprite’ı ayak
noktasının 20 piksel üstüne yerleştirin. Manifest FPS değerlerini geçen
süreyle uygulayın. Rüzgâr klibini sahne durumu seçebilir. Tepki klibi son
karede durur. Portreyi ayrı bir UI görseli olarak yükleyin.

Dört kareli yürüyüşte etek adımın çoğunu örter. Adım hızı oyun içinde
sınanmadı. Portre tek bakış açısında. Hikâye sahneleri için aynı yüz ve
taç üzerinden kararlılık, endişe ve rahatlamış bir gülümseme varyantları
önerilir.

Yerel teslim SHA’sı `git log -1 --format=%H -- crates/asset_pipeline/PRINCESS_SHIFT_REPORT.md` ile bulunur.
