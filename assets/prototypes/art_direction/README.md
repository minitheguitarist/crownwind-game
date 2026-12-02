# Ashbrook sanat incelemesi

A, B ve C üretim bekliyor. 4, mevcut oyun varlıklarının aynı kadrajda yeniden sahnelenmiş referansıdır. Bu klasör kendi Cargo çalışma alanını kullanır.

```sh
cd /home/smurat/Projects/crownwind-codex/.tutorial-worktree
CARGO_TARGET_DIR="$PWD/target" cargo run --offline --manifest-path assets/prototypes/art_direction/viewer/Cargo.toml
```

1, 2, 3 ve 4 set seçer. Eksik bir set seçilirse pencere başlığı durumu bildirir. Tab normal kamera, karakter yakın planı, ev ölçeği ve figürsüz çevre arasında geçer. F12 görünümü captures klasörüne yazar. Referansın dört çekimini otomatik almak için komutun sonuna `-- --capture-reference` eklenir.

## Ortak ölçüler

Oyun 640 × 360 render pikselini 320 × 180 dünya birimine eşler. İnceleme ortamında bir sahne birimi bir render pikselidir. Normal görünüm 1280 × 720 pencerede tam 2× büyütülür. Karakter ve ev yakın planları sırasıyla 4× ve 3× büyütülür. Bütün sprite'lar nearest-neighbor örneklenir. Aynı üç ayak hizası, cephe ve ışık yönü bütün setler için sabittir.

Her setin kendi klasöründe PNG adları: prince, rowan, borin (96 × 96 şeffaf hücre, ayaklar alt kenarda), mountains ve forest (640 × 360, orman şeffaf), house (292 × 190, eşik alt kenara yakın), road ve ground (32 × 32, kesintisiz üst yüzey ve toprak kesiti), flora ve decor (32 × 32 şeffaf). Bunlar üretim hedefleridir. Küçük nesnelerin kendi hücrelerinde boşluk bırakılır.

## PixelLab üretim planı

Her sette ilk stil referansı üretildikten sonra diğer varlıklara aynı anatomik oranlar, sol üstten sıcak akşam ışığı ve soğuk gölge rampası uygulanır. Prens için characters/prince_m3.png ilk karesi, oduncu ve demirci için environment/ashbrook/{rowan,borin}-actor.png ilk kareleri kimlik referanslarıdır. Her üçü sağa bakan üç çeyrek yan görünüşte durur. Sarayın lacivert-altın kumaşı, yıpranmış yosun yeşili kapüşon ve demirci önlüğü farklı sosyal konumları anlatır.

| Set | Referans ve başlangıç talimatı | Çevreye aktarım |
|---|---|---|
| A | Prensi temel al. Yaklaşık 5 kafa boyu, belirgin gözler, keskin saç ve kıyafet kümeleri, üç tonlu temiz hacimler. Rowan yetişkin ve ince, Borin geniş omuzlu. | Onarılmış eğri saçaklar, net yaprak kümeleri, leylak dağlar, amber pencere. |
| B | Rowan’ı temel al. Yaklaşık 7 kafa boyu, doğal çene ve eller, ölçülü kumaş kıvrımları, düşük doygunluk. Genç prensin kızıl saçı ve kırmızı pelerini belirgin kalmalı. | Eskimiş kireç sıva ve meşe, sisli arduvaz sırtlar, pencere ışığına karşı okunur koyu cephe. |
| C | Prensin saç ve pelerin silüetiyle Rowan’ın doğal kumaş hacmini birleştir. Yaklaşık 6 kafa boyu, okunur kaş ve burun, dört tonlu kumaş, seçici kontur. | Aynı seçici kenarlar, mürdüm gölgeler, bakır vurgular ve dağılan sis katmanları. |

Mevcut sky ve forest plakaları 480 × 270, mevcut zemin atlası 176 × 16'dır. Referans modunda eski piksel yoğunluğu özellikle korunur. Üretim başladığında gerçekleşen araç, istem, seed, kaynak referansı, çıktı boyutu ve görsel inceleme sonucu her set için ayrıca kaydedilmelidir.
