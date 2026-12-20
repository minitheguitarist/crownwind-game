# Prince V3 — Hareket İncelemesi ve Düzeltme Pası (review)

Tarih: 2026-11-22 · Kapsam: yalnızca prensin `run` / `jump` / `fall` animasyonları · Durum: **v2 onaylandı; v3 (üst gövde) onay bekliyor**

## 1. MCP erişimi — ne çalıştı
Aseprite MCP sunucusu (`aseprite`) bağlı; 33 araç mevcut. Kullanılanlar ve sonuçları:

| Araç | Sonuç |
|---|---|
| `batch` (create_sprite, add_frame, add_layer, paste_image, set_frame_duration, add_tag) | ✅ Atlaslar 20 kare, tag'li ve süreli `.aseprite` dosyalarına dönüştürüldü |
| `render_preview` (tag, onion skin) | ✅ Kareler ve onion-skin önizlemesi |
| `export_gif` (tag + layer + scale) | ✅ GIF'ler, kare süreleri doğru (GIF 10 ms'ye yuvarladığı için 83 ms → 80 ms) |
| `export_spritesheet` (layer bazlı) | ✅ Gizli `original_ref` katmanı da dışa aktarılabildi |

Sınırlar: Lua kapalı (`ASEPRITE_ALLOW_LUA=false`); MCP'de döndürme/bükme/seçimle taşıma aracı yok. Bu yüzden parçaların ayrılması ve pelerin bükme işi Python/PIL ile yapıldı (`work/build.py`), sonuç kareler MCP ile Aseprite'a yerleştirilip oradan dışa aktarıldı. "Oynatma hızında izleme"yi gerçek zamanlı yapamıyorum: zamanlamayı manifest fps değerleri, kare kare ölçümler (baş yüksekliği, ayak teması, kareler arası piksel farkı) ve onion-skin ile değerlendirdim. GIF'lerin ekranda bir kez de insan gözüyle izlenmesi gerekiyor.

## 2. İncelenen dosyalar
- `input/prince_v3_atlas.png` + `prince_v3.json` (20 kare, 64×96, pivot 32,88; idle 5fps, run 12fps, jump 10fps, fall 8fps)
- `input/princess_v4_atlas.png` + `princess_v4.json` (idle, wind_idle, walk, reaction)
- Referanslar: `prince_v3_master`, `_animation_source`, `_portrait`, `_key_run_contact`, `_key_jump_takeoff`, `_key_jump_apex`, `_key_fall`
- Düzenlenebilir kopyalar: `work/prince_v3_original.aseprite`, `work/princess_v4_original.aseprite`

`input/` dosyalarına dokunulmadı.

## 3. Orijinal prens animasyonunun sorunları
1. **Üst gövde donuk.** Tüm run/jump/fall karelerinde baş, gövde, kollar ve pelerin idle karesinin neredeyse aynısı; baş tepesi x=39'da hiç kaymıyor. Değişen sadece bacaklar. Sonuç: koşu "yapıştırılmış bacaklı yürüyüş" gibi görünüyor, öne eğilme yok.
2. **Kol salınımı yok.** Eldivenler her karede sabit; 12 fps koşuda en çok göze batan eksik bu.
3. **Jump ve fall birbirinden ayırt edilemiyor.** #12–#19 karelerinin hepsi dik duran bir yürüme pozu. Hazırlık çömelmesi, kalkış itişi, havada toplanma ve düşüş pozu yok. Hareket sadece kare içinde 4–6 px yukarı kayma.
4. **Pelerin tepki vermiyor.** Koşuda, zıplamada ve düşüşte pelerin aynı şekilde aşağı sarkıyor. Düşüşte rüzgârla yukarı kalkması gerekirken hiç kalkmıyor.
5. **Anahtar pozlar atlasa taşınmamış.** `key_jump_takeoff`, `key_jump_apex` ve `key_fall` doğru dinamiği gösteriyor (kollar açık, pelerin uçuşuyor) ama anatomileri kırık: kollar blok şerit gibi, gövde stil olarak tutarsız. Atlas bu pozları hiç kullanmamış.
6. **Kambur görüntüsü.** Sırttaki pelerin omuzluğu ile dik gövde birleşince profilde kambur gibi okunuyor. Öne eğilme olmadığı için daha da belirginleşiyor.
7. **Ayak kayması.** Koşu bacak döngüsü kabul edilebilir. Ancak gövde sabit kaldığı için temas karelerinde ayak zeminde geriye "sürünüyor" gibi görünüyor (#4→#5 ve #8→#9). Dikey zıplama 2 px ile çok zayıf.
8. Küçük artefakt: #5'te pelerin astarında 2 piksellik delik var (y62–63).

## 4. Review pasında yapılanlar (`work/prince_v3_review.aseprite`)
Kimlik korundu: yüz, kestane saç, mavi kıyafet, eldivenler ve bordo pelerin **idle karesindeki onaylı çizimden** alındı. Yeni boyama yok, oranlar aynı.

- **Parçalara ayırma:** idle karesinden pelerin maskesi (elle tanımlı kesim hattı) ve üst gövde çıkarıldı. Her atlas karesinden yalnızca bacaklar renk kümesiyle ayrıldı ve başa göre hizalandı.
- **Koşu (8 kare, 83 ms):** baş ve göğüs 1 px öne alındı (dik, öne eğik omurga; kambur hissi azaldı). Çökme karesinde gövde 1 px aşağı, uçuş karesinde 2 px yukarı (temas kareleri zemin çizgisine sabitlendi). Ön kol bacakların tersine ±2 px salınıyor. Pelerin omuz pivotundan ~25–43° geriye açılıyor; uca doğru artan bükülme ve faz gecikmeli dalga var.
- **Zıplama (4 kare, 90/60/100/140 ms):** *hazırlık* (bacaklar 4 px çömelmiş, pelerin öne düşüyor) → *kalkış* (60 ms, uzun itiş adımı, kol yukarı, pelerin aşağı/geride) → *yükseliş* (bacaklar toplanıyor, pelerin hafif açılıyor) → *tepe* (140 ms asılı kalma, bacaklar toplu, pelerin yatay). Her fazın siluet ve zamanlaması artık farklı.
- **Düşüş (4 kare döngü, 100 ms):** gövde hafif geride, ön kol 5–6 px yukarıda (denge), pelerin rüzgârla yukarı-geriye kalkıyor; kısalmış (perspektif) ve dalgalı. Jump'tan açıkça ayırt ediliyor.
- Dosya yapısı: `review` katmanı + gizli `original_ref` katmanı (aynı karede önce/sonra), tag'ler `run`, `jump` (tek sefer), `fall`.

## 5. Daha fazla çalışma gereken kareler (v1 durumu — v2'de büyük kısmı ele alındı, bkz. §7)
Bu bir **yön/zamanlama kanıtı**; temiz final değil. Elle temizlik gerekiyor:
- **Tüm pelerin kareleri:** döndürme nearest-neighbour ile yapıldı. Kenarlarda tırtık, kopuk tek pikseller ve ince dış hat var. Özellikle run 3–4 ve 7–8, jump `tepe`, fall A–D. Omuz–pelerin birleşiminde 1 px dikiş var.
- **Fall A / jump `tepe`:** pelerin ucu kare kenarına (x=0) değiyor. Ya pelerin kısaltılmalı ya da canvas genişliği tartışılmalı.
- **Jump `hazırlık`:** kalça hizasında koyu yatay dikiş çizgisi. Çömelme satır silerek yapıldığı için diz bükülmesi gerçek değil; bacakların elle yeniden çizilmesi gerekiyor.
- **Jump `tepe` ve fall:** bacaklar mevcut koşu/jump karelerinden alındı. Gerçek "diz toplanmış" tepe pozu ve "aşağı sarkan, bir bacak önde" düşüş pozu çizilmeli.
- **Arka kol:** hareketsiz. Koşuda ön kolla zıt salınım için arka eldiven yeniden çizilmeli (pelerinin önünde durduğu için otomatik kaydırılamadı).
- **Koşu bacakları:** orijinal döngü korundu. Ayak kaymasını tamamen gidermek için temas karelerinde ayak konumu oyun içi hızla eşleştirilmeli (oyun koşu hızı bilinmeden kesinleştirilemez).
- Bacaklardan pelerin astarı kırıntıları birkaç karede (run 2, 4, 6) hâlâ seçiliyor.

## 6. Prenses için ileride temizlik gerekiyor mu?
**Evet, ama prensten daha hafif.** Gözlemler:
- `walk` (6 kare): üst gövde ve saç neredeyse sabit, elbise etek ucu ve ayaklar çok az değişiyor. Yürüyüşte dikey bob ve kalça salınımı yok, kayıyormuş gibi görünüyor.
- `idle` ve `wind_idle`: saç ve kurdele dalgası var ama genlik düşük. Kareler arası fark çok küçük olduğu için rüzgâr hissi zayıf.
- `reaction` (#17–#19): kol pozisyonu değişiyor ama kolda açık renk kopuk pikseller ve şekil bozulması var (anatomi temizliği gerekiyor).
- Yüz, renk paleti ve siluet tutarlı; kimlik sorunu yok.

Öneri: prens onaylandıktan sonra prenses için ayrı bir "walk bob + saç/elbise ikincil hareket + reaction kol temizliği" pası.

## 7. Temizlik pası (v2) — yön onayından sonra, 2026-11-22
Yön onaylandıktan sonra §5'teki liste üzerinden çalışıldı. Betik: `work/build2.py`. v1 kareleri `work/review_frames_v1/` klasöründe ve `.aseprite` dosyasında gizli `review_v1` katmanında duruyor.

**Yapılanlar**
- **Pelerin kenarları:** döndürme artık 4×4 süper örneklemeli (16 örnek, çoğunluk oyu). Tek piksellik kırıntılar temizleniyor (despeckle). Tırtık ve delikler belirgin biçimde azaldı.
- **Kenara taşma:** pelerin ölçeği, kare kenarına (x=0, y=0) değmeyecek şekilde otomatik küçültülüyor. Tüm karelerde 1 px pay var.
- **Omuz/kalça dikişleri:** gövde bandında (y28–70) 1–3 px'lik yatay boşluklar komşu pikselle kapatılıyor.
- **Bacak rig'i (en büyük değişiklik):** idle karesindeki temiz bacaklar uyluk + baldır olarak ikiye ayrıldı (kalça y63, diz y74). Artık gerçek diz bükülmesi var.
  - *Koşu:* atlas bacakları tamamen bırakıldı. 8 karelik yeni döngü kuruldu (temas → çökme → geçiş → itiş, diğer bacak 4 kare kaydırmalı). Basan ayak her temas karesinde zemin çizgisinde. Diğer ayak en az 2 px yukarıda tutuluyor, zemine gömülme yok. Uçuş karelerinde gövde +2 px yukarıda. Atlas bacaklarından gelen astar kırıntıları bu yüzden tamamen gitti.
  - *Zıplama:* hazırlık (iki diz öne, ayaklar gövde altında; satır silme yöntemi kaldırıldı), kalkış (arka bacak geriye uzanmış itiş, ön diz yukarı), yükseliş (ön diz yukarı, arka bacak geride), tepe (iki bacak toplu).
  - *Düşüş:* bacaklar aşağı sarkıyor, ön bacak hafif önde. Kareler arasında ±2° salınım var.
- **Arka kol:** koşuda ön kolun tersine ±1 px, zıplama ve düşüşte 1–2 px yukarı hareket ediyor.
- **Düşüşte ön kol:** 6 px yerine 2–3 px kaldırılıyor. Tunik kenarındaki çentik kayboldu.

**Hâlâ açık olanlar**
- Koşuda gövde salınımı iki bacak arasında simetrik değil: baş y4–9 arasında, B bacağının çökme karesi (#6) 2 px fazla aşağıda. Ön botun arka bottan uzun çizilmiş olması bunu yaratıyor. Hedef ±2 px.
- Basan ayak kare başına ~5–8 px geri kayıyor (12 fps'te ~60–95 px/s, 1x ölçekte). Ayak kaymasının tamamen bitmesi için oyunun koşu hızıyla eşleştirilmeli. B bacağının adımı A'dan biraz kısa.
- Uyluk ve baldır katı parçalar olarak döndürülüyor. Diz bölgesinde sınırlı da olsa kopukluk var, botun burnu bükülmüyor (ayak bileği yok). En çok koşu #5–#6 ve hazırlık karesinde görünüyor.
- Düşüş pelerini küçük ve ucu hâlâ parçalı. 64 px genişliğe sığdırmak için %50 kısaltılıyor. Elle yeniden çizilmeli.
- Ön kol katı blok olarak kaydırılıyor; dirsek bükülmesi yok.
- Kalça bölgesinde, arka tarafta birkaç karede 1 px'lik koyu dikiş kalıntısı olabilir.

**Değerlendirme:** Hareket kalitesi (anatomi, fazların okunurluğu, pelerin tepkisi) v1'e göre belirgin biçimde iyi. Kalan işler elle piksel düzeltmesi (diz, ayak bileği, düşüş pelerini). Otomatik rig'in sınırına gelindi; bundan sonrası için Aseprite'ta doğrudan kare kare çizim öneriyorum.

## 8. v3 — üst gövde hareketi (kullanıcı geri bildirimi: "üst gövde ve kafa sabit, kasıntı duruyor")
**Teşhis:** v2'de bacaklar tamamen yeniden kurgulanmıştı ama baş, gövde ve kollar idle karesinin 1–2 px kaydırılmış kopyasıydı. Hareketli izlemede karakter belden aşağısı yürüyen bir manken gibi duruyordu.

**Yapılanlar** (`work/build3.py`; v2 gizli `review_v2` katmanında):
- Üst gövde ayrı parçalara bölündü: **gövde** (kalça pivotu 39,60), **baş** (boyun noktası 39,26), **ön kol: üst kol + ön kol, dirsek eklemli** (omuz 47,38 · dirsek 48,48), **arka kol** (omuz 31,40). Pelerin, gövdenin omuz noktasını takip ediyor.
- **Koşu:** gövde 6°–11° öne eğiliyor; temasta az, itişte çok. Baş eğime karşı hafif dengeleniyor ve gövdenin iniş hareketini 1 kare gecikmeyle takip ediyor (baş y5–10 arası canlı salınım). Ön kol ön bacağın tersine ~±25°, arka kol tersine sallanıyor.
- **Zıplama:**
  - *Hazırlık:* gövde 16° öne katlanıyor, baş aşağı, kollar geride.
  - *Kalkış:* gövde −5° geriye açılıyor, baş yukarı, kollar öne-yukarı savruluyor.
  - *Yükseliş/tepe:* kollar önde, dirsek bükük; tepede gövde hafif kıvrılıyor.
- **Düşüş:** gövde hafif geride, baş aşağı (zemine bakıyor), ön kol öne açık ve dirsekten yukarı bükük, arka kol yukarıda; kareler arasında ±5° salınım.
- Kollar kenara taşarsa açı otomatik 5°'lik adımlarla küçültülüyor.
- Kolların kalktığı yerde açılan delikler aynı satırdaki tunik mavisiyle kapatılıyor. Arka eldivenin altına pelerin dokusu eklendi (kontur ile).

**Açık kalanlar:**
- Kol döndürmesi katı blok olduğu için büyük açılarda eldiven hafif "tuğla" gibi görünüyor.
- Tepe karesinde arka eldivenin altındaki pelerin yaması düz renkli.
- Koşu karesi 8'de ön yumruğun 2 pikseli kare kenarına (x63) değiyor.
- (Düzeltildi) Baş döndürmesi yüzde titremeye yol açıyordu; artık baş yalnızca taşınıyor. Ayrıntılar ve ölçümler: `reports/motion_analysis.md`.
- Koşuda iki bacağın kayma hızı hâlâ eşit değil (ön 8/7 px, arka 3/3 px).

## Çıktılar
- `work/prince_v3_review.aseprite` (düzenlenebilir; görünür `review` = v2, gizli `review_v1` ve `original_ref`)
- `exports/prince_run_review.gif`, `prince_jump_review.gif`, `prince_fall_review.gif` (3x)
- `exports/prince_run_before_after.png`, `prince_jump_before_after.png`, `prince_fall_before_after.png`
- `exports/prince_motion_review_summary.png`
- Yeniden üretim betikleri: `work/build2.py` (v2), `work/build.py` (v1), `work/make_sheets.py` (+ `seg.py`, `mask3.py`, `legs.py`)

Kanonik varlıklara, oyun koduna ve Git'e dokunulmadı. Final paket ve entegrasyon başlatılmadı.
