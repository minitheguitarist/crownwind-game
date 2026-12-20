# Prens V3 hareket pozları

`assets/characters/` altındaki dört saydam PNG, 64×96 hücre ve sol üstten
(32, 88) pivot kullanıyor.

| Dosya | Hareket |
| --- | --- |
| `prince_v3_key_run_contact.png` | Gövde öne eğik. Ön ayak yüklü, arka bacak geride, ters kol salınımı ve geriye açılan pelerin. |
| `prince_v3_key_jump_takeoff.png` | Bir taban ayrılmak üzere zeminde. Öndeki diz ve yumruk yukarı yöneliyor, pelerin aşağıda kalıyor. |
| `prince_v3_key_jump_apex.png` | İki diz gövdeye çekiliyor. Kollar kompakt, ayaklar havada ve pelerin geriden geliyor. |
| `prince_v3_key_fall.png` | Kollar denge için açık. Ayaklar inişe uzanıyor, pelerin yukarı kıvrılıyor. |

`assets/previews/prince_v3_keypose_comparison.png` önceki atlasın 12, 14,
16 ve 18 numaralı karelerini dört yeni pozla karşılaştırıyor. 610×794
panoda renkli kareler ve silüetleri 1× ölçekte, ortak taban çizgisinde.
Son pano görsel olarak incelendi.

Yüz ve saç için onaylı kaynak pikselleri taşındı. Tunik tek parça olarak
kalçadan omuza eğildi. Kollar, botlar, zırh plakaları ve pelerin pozlara
göre yeniden çizildi. Uzuvlar ortak eklem uzunluklarını kullanıyor.
Çakışan uzuvlar tepe noktasında ve düşüşte derinlik nedeniyle kısmen
örtülüyor. 1× ölçekte eldiven plakaları ve altın biyeler poz çalışmasına
uygun biçimde sade. Bu kareler geçiş zamanlaması ve oyun içinde görüş
açısı değerlendirilmeden önce görsel onaya sunuluyor.

Python 3 ve Pillow ile `python3 -B crates/asset_pipeline/tools/draw_prince_keyposes.py`
komutu beş görseli üretir. `--check` ile piksel eşleşmesi, dört ayrı alfa
silüeti, saydamlık, hücre sınırları ve duruşa göre taban hizası doğrulandı.
ImageMagick boyutları ve saydamlığı doğruladı. `cargo fmt --all -- --check`,
`cargo test --offline --locked -p asset_pipeline` (13 test) ve
`cargo clippy --offline --locked -p asset_pipeline --all-targets -- -D warnings` geçti.

Yerel teslim SHA’sı `git log -1 --format=%H -- crates/asset_pipeline/PRINCE_KEYPOSE_REPORT.md` ile bulunur.
