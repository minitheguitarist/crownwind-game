# Crownwind prens tasarım çalışması

| Dosya | Boyut |
| --- | --- |
| `assets/characters/prince_v3_master.png` | 64×96, saydam |
| `assets/characters/prince_v3_portrait.png` | 192×192, saydam |
| `assets/previews/prince_v3_study.png` | 790×620, prenses karşılaştırması, 1× Windwood görünümü ve eldiven yakın planı |

Üç konsept çizimi incelendi. Yeni çizimde katmanlı kestane saç, iki
gözü de görünen üç çeyrek yüz, gece mavisi tunik, fildişi kol ve yaka,
eskitilmiş altın bağlantılar ve diz altına inen bordo pelerin kullanıldı.
Koyu metal eldivenlerde ayrı bilek, önkol ve parmak plakaları var.
Görseller özgün piksel şekillerinden çizildi. Küçük yüzde yeni portrenin
kafa çizimi kullanıldı ve göz vurguları tek tek işlendi. Konsept
paftaları görsel yönü belirledi.

Ayak pivotu sol üstten (32, 88). Tabanlar prensesle aynı 87. piksel
satırında bitiyor. Windwood önizlemesi 480×270 sahneyi doğal ölçekte
gösteriyor. Karşılaştırmayı açıp yüz, saç, pelerin silüeti ve eldiven
plakaları görsel olarak incelendi. Doğal ölçekte metal plakalar ayrı
kümeler olarak okunuyor. İnce dikişler ve parmak eklemleri büyütmede
daha rahat görülüyor. Bu teslim tek sabit poz.

## Yeniden üretim ve denetim

Python 3 ve mevcut Pillow ile çalıştırın.

```sh
python3 -B crates/asset_pipeline/tools/draw_prince_study.py
python3 -B crates/asset_pipeline/tools/draw_prince_study.py --check
```

Üç PNG bayt düzeyinde eşleşti. ImageMagick boyut ve saydamlık
durumlarını doğruladı. Betik ortak taban çizgisini denetledi.
`cargo fmt --all -- --check`, `cargo test --offline --locked -p asset_pipeline`
(12 test) ve `cargo clippy --offline --locked -p asset_pipeline --all-targets -- -D warnings`
geçti. Yerel teslim SHA’sı
`git log -1 --format=%H -- crates/asset_pipeline/PRINCE_STUDY_REPORT.md` ile bulunur.
