# Crownwind — PixelLab ile Ana Karakter Animasyonları (Rapor)

Tarih: 2026-11-22 · Çalışma alanı: `/home/smurat/Projects/crownwind-art-review/claude`
Durum: **Görsel onaya hazır. Oyuna entegre edilmedi.** Oyun depolarına (`crownwind-game`, `-claude`, `-codex`, `-integration`) dokunulmadı. Mevcut dosyalar silinmedi ve üzerlerine yazılmadı.

---

## 1. PixelLab MCP üzerinden gerçekten kullanılan araçlar

| Araç | Ne için | Maliyet |
|---|---|---|
| `get_balance`, `list_projects`, `list_characters` | Hesap ve kota doğrulama | ücretsiz |
| `search_help` | Araç yetenekleri, fiyatlar, deneme hesabı kısıtları | ücretsiz |
| `get_upload_url` | Yerel PNG'leri `upload:<id>` olarak yükleme | ücretsiz |
| `unzoom_image` | Karakter sayfası kırpımlarının gerçek piksel ızgarasını bulma (deneme) | 2 × 0,1 |
| `save_to_asset` (`gallery:new`) | Anchor'ları PixelLab galerisine kalıcı kaydetme | ücretsiz |
| `animate_image` | İlk idle ve run denemeleri (sonradan elendi) | 2 × 1 |
| `animate_image_pixminimax` | Tüm nihai animasyonlar | 14 × 1 |
| `wait_for_jobs` | İş takibi | ücretsiz |

Aseprite tarafında MCP yerine aynı Aseprite ikilisi (`/home/smurat/Tools/aseprite/build/bin/aseprite -b … --save-as`) ile `.aseprite` kaynak dosyaları oluşturuldu. Kırpma, hizalama, sheet, GIF ve JSON adımları Python/Pillow ile yapıldı (`work/*.py`). **Hiçbir kare elle çizilmedi ya da başka bir üretim aracıyla üretilmedi.** Tüm animasyon kareleri PixelLab çıktısıdır. Yerel adımlar yalnızca piksel kaydırma ve paketleme yapar.

## 2. Oluşturulan anchor'lar

| Anchor | Yerel dosya | PixelLab galeri kimliği |
|---|---|---|
| `CROWN_PRINCE_ANCHOR_V1` | `exports/prince/CROWN_PRINCE_ANCHOR_V1.png` (64×96) | `gallery:1b25548a-11ba-482b-95fc-e8804071a2cb` |
| `CROWN_PRINCESS_ANCHOR_V1` | `exports/princess/CROWN_PRINCESS_ANCHOR_V1.png` (64×96) | `gallery:9f57daba-2c8e-4597-94a5-3995a42fa656` |

96×96 animasyon tuvaline yerleştirilmiş sürümleri: `work/pixellab/prince_anchor_96.png` ve `work/pixellab/princess_anchor_96.png`.

**Nasıl yapıldı:**
1. Onaylı sayfalar `input/approved/` altına kopyalandı.
2. Yalnızca **soldaki oyun içi figür** kırpıldı (`work/crop_ingame.py`). Ortadaki ara sahne figürü, sağdaki portre, palet ve çerçeve dahil edilmedi.
3. Arka plan kenardan taşma dolgusuyla (flood fill) şeffaf yapıldı.
4. Kaynak, yaklaşık 4,5 px'lik sahte piksel ızgarasına sahip. Görüntü bulanıklaştırılmadan **blok modu örneklemesi** ile 85 px boya indirildi: her bloğun baskın rengi alındı (`work/make_anchor_ref.py`).
5. Ayak tabanı y=88'e oturtuldu. Hale ve zemin gölgesi temizlendi (`work/clean_anchor_ref.py`).

**Kalıcı anchor hakkında dürüst not:** PixelLab'de "sabit karakter kimliği" veren tek araç `create_character`. Ancak:
- `v3` modu referansı **önden (south) bakan** görsel olarak bekliyor. Bizim sprite'larımız sağa bakıyor, bu yüzden uygun değil.
- `pro` modu her yöne bakan referansı kabul ediyor, fakat 8 yön üretiyor ve 10–25 üretim tutuyor. Deneme bütçesinin yarısı bu adıma giderdi, bu yüzden kullanılmadı.

Bunun yerine **tutarlılık, anchor görselinin her animasyonun ilk karesi (ya da ilk/son karesi) olarak verilmesiyle** sağlandı. Anchor dosyaları ve galeri kayıtları yeniden kullanılabilir referanslardır. Gelecekte metinle yeniden tanımlamaya gerek kalmadan aynı görsel başlangıç karesi olarak verilebilir.

## 3. Referans tutarlılığı nasıl sağlandı

- Her animasyon anchor'dan ya da anchor'dan türemiş bir anahtar kareden başladı.
- Döngülerde **ilk kare = son kare** sabitlendi (`last_frame_url`). Böylece döngü başına dönerken sıçrama oluşmuyor.
- Zincirleme yapı kullanıldı. Zıplamanın tepe karesi düşüşün başlangıcı oldu. Düşüş karesi inişin başlangıcı, anchor ise inişin bitişi oldu.
- Her çağrıda aynı `subject_description` (kıyafet kilidi), `direction=east` ve `view=side` verildi.
- Bozuk çıkan sonucun üzerine yeni hareket kurulmadı. İyi kare seçilip ondan yeniden üretildi (bkz. §8).

## 4. Rotate / pose araçları

- **Rotate** `create_character(mode="pro")` ile mevcut. Pahalı olduğu ve oyun yalnızca sağ yön (+ yatay çevirme) kullandığı için kullanılmadı.
- **Poz/iskelet** aracı `animate_with_skeleton_v3`, PixelLab yardımına göre **deneme hesabında kapalı**. Kullanılmadı.
- Poz kontrolü pixminimax'ın `initial_pose` alanı ve sabit ilk/son kare ile sağlandı.

## 5. Inpainting

- `inpaint_image` mevcut, ancak PixelLab yardımına göre **Tier 1+ gerektiriyor. Deneme hesabında kullanılamıyor.** Bu yüzden **kullanılmadı.**
- Yerel bölgesel düzeltme yerine sorunlu kareler elendi ya da iyi bir kare sabitlenerek yeniden üretildi.
- Ücretsiz `pixelart_workbench edit` (piksel düzeyinde düzenleme) ileride küçük düzeltmeler için kullanılabilir. Bu turda gerekmedi.

## 6. Üretilen animasyonlar

Hücre **96×96**, pivot **(48, 88)**, sağa bakan, tam şeffaf arka plan (yarı saydam piksel yok).

| Animasyon | Prens kare / fps | Prenses kare / fps | Not |
|---|---|---|---|
| idle | 4 / 6, döngü | 4 / 6, döngü | ilk = son kare anchor |
| run | 8 / 12, döngü | 8 / 12, döngü | iki adım, iki havada kalma anı |
| jump (kalkış + yükselme) | 5 / 12, tek sefer | 5 / 12, tek sefer | çömelme, çömelme, itiş, yükselme, yükselme |
| air (tepe) | 2 / 6, döngü | 2 / 6, döngü | tepe noktasında asılı kalma |
| fall | 4 / 10, döngü | 3 / 8, döngü | pelerin/saç yukarı ve geriye savruluyor |
| landing | 4 / 12, tek sefer | 4 / 12, tek sefer | temas, diz bükülmesi, toparlanma, anchor |

**Neden 64×96 değil?** Eski manifestler (`input/prince_v3.json`, `input/princess_v4.json`) 64×96 hücre ve (32,88) pivot kullanıyor. 64 px genişlikte yapılan koşu denemesinde (`previews/_raw_prince_run_v2_pmm_x4.png`) pelerin ve yumruk tuvalden taştı. Bu yüzden genişlik 96'ya çıkarıldı. Karakter ölçeği değişmedi: figür yine 85 px boyunda ve ayak y=88'de. Motor tarafında yalnızca hücre genişliği ve pivot x değeri değişiyor (32 → 48). Bu bir **onay kararı**: 64×96 şartı kesinse, idle ve landing gibi dar animasyonlar kırpılabilir. Ancak run, fall ve air pelerin ile saç kesilmeden 64 px'e sığmaz.

## 7. Çıktı dosyaları (tam yollar)

Kök: `/home/smurat/Projects/crownwind-art-review/claude/`

**Prens:** `exports/prince/`
- `CROWN_PRINCE_ANCHOR_V1.png`
- `prince_idle.png`, `prince_run.png`, `prince_jump.png`, `prince_air.png`, `prince_fall.png`, `prince_landing.png`
- `prince_animations.json`: kare sayısı, fps, süre (ms), döngü, pivot, ayak taban y değerleri, PixelLab iş kimlikleri, ham kare kaynakları ve y kaydırmaları

**Prenses:** `exports/princess/`, aynı yapı (`princess_*.png`, `princess_animations.json`)

**Önizlemeler:** `previews/`
- `{prince,princess}_{idle,run,jump,air,fall,landing}.gif`: gerçek oynatma hızında, 3×, koyu zemin, y=88 zemin çizgisi
- `prince_review_board.png`, `princess_review_board.png`: onaylı referans, anchor ve tüm animasyonlar yan yana
- `CROWN_*_ANCHOR_V1_x6.png`: büyütülmüş anchor
- `_raw_*_x4.png`: her PixelLab işinin ham çıktısı, elenenler dahil

**Aseprite kaynakları:** `work/aseprite/{prince,princess}_{idle,run,jump,air,fall,landing}.aseprite`

**Tekil kareler:** `work/frames/{prince,princess}/`
**Ham PixelLab çıktıları:** `work/pixellab/raw/<iş adı>/f00..fNN.png` (+ `job.json`)
**Betikler:** `work/crop_ingame.py`, `work/make_anchor_ref.py`, `work/clean_anchor_ref.py`, `work/fetch_frames.py`, `work/build_exports.py`, `work/make_review.py`

**PixelLab sunucu tarafı iş kimlikleri (nihai):**

| | Prens | Prenses |
|---|---|---|
| idle | `aac8db7f-9ccc-4e2b-9cba-d93bc566517f` | `66827fb0-c599-4081-8e80-c728594f626c` |
| run (döngü) | `adc4e8f5-f5d9-4f29-bcf4-467c9dd694c4` | `8a294bec-6d61-4ad4-9b8c-4b12448747cd` |
| run (giriş, anahtar kare kaynağı) | `8cf7bccb-7b30-4ff2-863e-c3e82c777273` | `696674c7-9f08-48aa-93ae-dd2d489e3945` |
| jump + air | `97baf941-0ad6-486a-be42-7bfeefc4dc63` | `15ecfb74-d3fa-44fc-9454-1567db2b2407` |
| fall | `a9287831-4cd4-4554-a4f8-87aeee432611` | `188d33f4-a8c2-45c5-95dc-ac718a5a5c28` |
| landing | `262516f7-8cf9-4f08-8ea5-d8de1d08f014` | `43084762-ccc1-4d32-82b2-82fd93cdf241` |

Elenen işler: prens idle v1 `503975e6-…`, run v1 `d405ac02-…`, run 64px `4b372473-…`, fall v1 `731e4e8d-…`.

## 8. Gerçekleştirilen görsel kalite kontrolleri

Her iş sonrası ham kareler 4× büyütülerek incelendi. Nihai sheet'ler referansla aynı panoda karşılaştırıldı.

**Elenen sonuçlar:**
- **Prens idle v1** (`animate_image`): 5–6. karelerde baş arkaya dönüyor, gözler kapanıyor ve saç değişiyordu (`previews/_idle_heads.png`). Yüz kayması olduğu için reddedildi. Pixminimax ile ilk = son kare sabitlenerek yeniden üretildi.
- **Prens run v1** (`animate_image`): bacaklar neredeyse ayrılmıyordu ve hareket yürüyüş gibi görünüyordu. Bu, Codex'teki sorunun tekrarıydı ve reddedildi.
- **Prens run 64px**: koşu iyiydi, ancak pelerin tuvalden taşıyordu. Bu yüzden 96 px'e geçildi.
- **Prens fall v1**: 2–4. karelerde gövde kameraya döndü ve yan görünüm bozuldu. Yalnızca iyi olan 1. kare alındı ve ilk = son kare sabitlenerek döngü yeniden üretildi.

**Kabul edilenlerde kontrol listesi:**
- Yüz kimliği: tüm karelerde yan profil, göz ve burun çizgisi korunuyor. ✔
- Saç modeli: prensin kestane dalgalı saçı ve prensesin uzun altın dalgalı saçı korunuyor. Çiçek ve kurdele çoğu karede görünür. ✔
- Kıyafet: gece mavisi tunik, altın düğmeler, zırhlı eldivenler ve bordo pelerin korunuyor. Pembe-krem elbise ve kuşak korunuyor. ✔
- Uzuv uzunlukları: belirgin kopma ya da uzama görülmedi. ✔
- Koşu: geniş adım, yüksek diz, iki havada kalma anı (ayak tabanı y=83), karşılıklı kol salınımı. Açıkça koşu gibi görünüyor. ✔
- Havada duruş ve düşüş yönü: tepede diz toplanmış. Düşüşte bacaklar aşağı uzanıyor, pelerin ve saç yukarı-geri savruluyor, eller havaya kalkmıyor. ✔
- Pelerin ve elbise harekete tepki veriyor: koşuda geriye akıyor, kalkışta gecikmeli, inişte öne savruluyor. ✔
- Döngü sıçraması: idle, run ve fall'da ilk = son kare sabit. İniş anchor'da bitiyor ve idle'a kesintisiz geçiyor. ✔
- Teknik: tüm sheet'ler RGBA, tam şeffaf, yarı saydam piksel yok, kare içerikleri tuvalden kesilmiyor (betikle doğrulandı). Zemine basan karelerde ayak tabanı y=88. ✔
- Kambur duruş: görülmedi. Koşu ve zıplamada sırt düz. ✔

## 9. Hâlâ düzeltilmesi gereken sorunlar

1. ~~Prenses renkleri referanstan soluk.~~ **v2'de düzeltildi** (bkz. §11).
2. ~~Prenses etek ucunda gri-yeşil piksel şeridi.~~ **v2'de düzeltildi** (bkz. §11).
3. **Anchor ile üretilmiş kareler arasında doku farkı.** Anchor (idle ve landing'in son karesi) üretilmiş karelerden biraz daha "gürültülü". Oyun hızında fark edilmesi zor, ancak yakından görünür.
4. **Prenses koşusunun 3–4. karelerinde** elbise tonu bir kademe koyulaşıyor.
5. **Prens jump'ın 4. karesinde** ayak 1 px zeminin altına iniyor. Havada olduğu için önemsiz, istenirse 1 px kaydırılır.
6. **Fall ve landing ayak hizası:** prensin düşüş karelerinde ayak tabanı y=88–90. Saçın kesilmemesi için fazla yukarı kaydırılmadı. Havada olduğu için motor tarafında sorun yaratmamalı.
7. **Hücre boyutu kararı (96×96 ve pivot 48,88)** onayınızı bekliyor (bkz. §6).
8. Koşudaki ayak kayması oyun hızına (260 px/s) göre ölçülmedi. Entegrasyon aşamasında fps ve hız eşlemesi test edilmeli.

## 10. Kullanım ve kredi durumu (doğrulanmış)

`get_balance` ile:
- Görev öncesi: 37 / 40 üretim kalan (deneme aboneliği, kredi $0,00)
- Görev sonrası: **20,80 / 40 kalan. Bu görevde 16,2 üretim harcandı.**
  - `animate_image_pixminimax` 14 × 1 = 14
  - `animate_image` 2 × 1 = 2 (elenen denemeler)
  - `unzoom_image` 2 × 0,1 = 0,2
- Deneme hesabı aynı anda tek iş çalıştırabiliyor (doğrulandı: ikinci paralel iş "rate limit 1/1" hatası verdi).
- Deneme hesabında kapalı olanlar (PixelLab yardımına göre): `inpaint_image`, `animate_with_skeleton_v3`.
- Yüklemeler (`upload:<id>`) 3 gün saklanıyor. Kalıcı referans olarak galeri kayıtları ve yerel dosyalar kullanılmalı.

## 11. Prenses renk düzeltmesi — v2 (onay sonrası ek tur)

**Sorun:** v1 anchor küçültülürken renkler soluklaştı. Saç bej-şeftaliye kaydı, turkuaz kurdele ve göz gri-yeşile döndü, etek ucunda gri-yeşil bir şerit kaldı.

**Bulgu:** PixelLab, prensesin tüm karelerinde aynı 40 renklik paleti koruyor. Tek gri-yeşil ton (`#69726d`) hem kurdelede, hem gözde, hem de etek ucunda kullanılıyor.

**Yöntem (`work/princess_recolor.py`):** Hiçbir kareyi yeniden üretmedim, **kredi harcanmadı**. Piksel konumları ve hareket aynen korundu. Yalnızca renkler değişti ve 26 karenin hepsine aynı renk tablosu uygulandı (`work/princess_v2_lut.json`):
- Tonu koruyarak doygunluğu artırdım: saç ×1,45, diğer renkler ×1,15. Saç tonunu ayrıca 7° sarıya döndürdüm, onaylı sayfadaki altın sarıya yaklaştı.
- `#69726d`: figürün üst %30'unda (kurdele ve göz) onaylı paletteki turkuaza (`#58979b`), altta (etek ucu) koyu güle (`#8f4a45`) çevrildi.
- Koyu mavimsi `#2e252a`: üstte koyu turkuaza (`#356d73`, kurdele gölgesi), altta koyu gül kontura (`#46201f`) çevrildi.
- İlk deneme olan Lab kantil eşlemesi turkuazı tamamen yok ettiği için reddedildi.

**v2 dosyaları** (v1 dosyaları korundu):
- Anchor: `exports/princess/CROWN_PRINCESS_ANCHOR_V2.png`, PixelLab galerisi `gallery:e87aba71-9769-4b5d-a747-1a5bca87fce1`
- Sheet'ler: `exports/princess/princess_{idle,run,jump,air,fall,landing}_v2.png`
- Metadata: `exports/princess/princess_animations_v2.json` (kare, fps ve pivot değerleri v1 ile aynı)
- GIF: `previews/princess_*_v2.gif`
- Aseprite: `work/aseprite/princess_*_v2.aseprite`
- Kareler: `work/frames/princess_v2/`
- Karşılaştırma: `previews/princess_recolor_v1_vs_v2.png` (referans, v1, v2) ve `previews/princess_review_board_v2.png`

**Kalan küçük farklar:** Saç referanstan bir kademe daha turuncu. Kurdele, havadaki birkaç karede saçın arkasında kalıp kısmen görünüyor. **Oyunda kullanılması önerilen sürüm v2.**
