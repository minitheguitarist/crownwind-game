# Crownwind M2 kahraman tasarımları

| Dosya | Boyut |
| --- | --- |
| `assets/characters/princess_v3_master.png` | 64×96, saydam |
| `assets/characters/prince_v2_master.png` | 64×96, saydam |
| `assets/characters/princess_v3_portrait.png` | 192×192, saydam |
| `assets/characters/prince_v2_portrait.png` | 192×192, saydam |
| `assets/previews/hero_scale_comparison.png` | 816×530, onaylı konsept ve iki kahraman |
| `assets/previews/hero_windwood_mockup.png` | 480×270, Windwood’da 1× ölçek |

Ortak ayak pivotu hücrenin sol üstünden (32, 88). İki sprite da en alt
opak pikselini 87. satırda çiziyor. Hücre merkezi kullanılırsa sprite
merkezi ayak çizgisinden 40 piksel yukarıda. Önizleme 16×16 Windwood
karolarıyla bu ayak noktasını kullanıyor.

Prensesin çizimleri onaylı konseptin tam boy ve yakın plan bölgelerini
kullanıyor. Betik zemin rengini ayırıyor, sınırlı palete indiriyor ve sert
piksel kenarları için alfa kanalını eşikliyor. Böylece altın saç, turkuaz
göz, çiçek ve kurdele onaylı yüzde ve silüette kalıyor. Prens yeni bir
piksel çizimi. Kestane saç, bordo-mor pelerin, açık mavi ve fildişi tunik,
bronz toka ve deri botlar kullanıyor. İki ölçekte ortak yüz çizimiyle
bakış ve saç çizgisi tutarlı. Portrede ek saç, ten ve kumaş kümeleri var.
Sıcak ten tonları ve altın vurgular iki karakterde de Windwood’un soğuk
yeşilleri önünde okunuyor.

## Yeniden üretim

Python 3 ve mevcut Pillow 12.3.0 ile çalıştırın. Onaylı konsepti yerel
konumundan verin. Kaynak SHA-256
`a820a0a45d4626220cc663c14d4b08fb4fca6bd0a4d57435d60bd14699133d1e`.

```sh
python3 -B crates/asset_pipeline/tools/draw_hero_rebuild.py /path/to/crownwind_princess_approved_concept.png
python3 -B crates/asset_pipeline/tools/draw_hero_rebuild.py /path/to/crownwind_princess_approved_concept.png --check
```

## Doğrulama ve sınırlar

- Altı PNG bayt düzeyinde yeniden üretildi. ImageMagick boyutları ve opaklık durumunu doğruladı. Betik iki taban çizgisini ve saydamlığı denetledi.
- İki önizleme görsel olarak incelendi. Kahramanların ayak hizası ve 1× sahne kontrastı kontrol edildi.
- `cargo fmt --all -- --check`, `cargo test --offline --locked -p asset_pipeline` (12 test) ve `cargo clippy --offline --locked -p asset_pipeline --all-targets -- -D warnings` geçti.

Prensin portresi profilden, prensesinki üç çeyrek açıdan. Yakın planda
prensesin kaynak çizimi daha yoğun detay taşıyor. İki kahramanın yeni
hücreleri statik tasarım onayı için. Bevy’ye bağlamadan önce 64×96 sanatın
kamera ve çarpışma ölçeğiyle ilişkisi oyun içinde sınanmalı.

Yerel teslim SHA’sı `git log -1 --format=%H -- crates/asset_pipeline/M2_CHARACTER_REBUILD_REPORT.md` ile bulunur.
