# Crownwind — Prens ve Prenses Sprite'ları: Tasarım

Tarih: 2026-11-22 · Durum: **onay bekliyor** (kullanıcı cevapları işlendi: koşu yok/hızlı yürüme; proje bağlamı) · Çalışma alanı: `/home/smurat/Projects/crownwind-art-review/claude`

## 0. Proje bağlamı
Crownwind: Rust + Bevy 0.20.1, 2D fantastik platform macerası. 640×360 sanal çözünürlük, 64×96 karakter sprite'ları, 32×32 tile. Chapter 1 (Windwood): prens tek başına; hareket, zıplama, duvar kullanımı. Savaş yok. Bu çalışma yalnızca `crownwind-art-review/claude` içinde yapılır. Oyun koduna, Codex dalına ve Git'e dokunulmaz; aktarım Codex ve entegrasyon akışıyla, ayrıca ve kullanıcı onayıyla yapılır.

## 1. Amaç ve neden
Prens ve prenses için **akılda kalan, güzel görünen** oyun sprite'ları üretmek. Animasyonlar **basit ve temiz** olacak; mükemmel hareket hedeflenmiyor. Ölçü şu: oyunda bakan biri karakterleri tasarımlarıyla hatırlamalı ve hareket gözü rahatsız etmemeli.

Eski yol (V3/V4 atlaslarını bükerek oynatmak) bırakıldı. Boyalı tek resmi döndürmek, bükmek ve kesmek kopan bacak, delik, sallanan boyun ve "tavuk gibi" hareket üretti. Yeni yol prens denemesinde (`spike/`) doğrulandı: bekleme ve yürüme, kullanıcı tarafından "tamam" denilerek onaylandı.

## 2. Hedefler / Hedef olmayanlar / Başarısızlık sayılanlar
**Hedefler**
- Prens ve prenses için referans görsellere sadık ana sprite (yüz, saç, renkler, kıyafet).
- Her karakter için kısa, oyunda yeterli bir animasyon seti (bkz. §6).
- Codex'in oyuna bağlayabileceği çıktı: atlas PNG + manifest JSON (eski şema ile aynı, bkz. §8).
- Diyalog için portreler.

**Hedef olmayanlar**
- Akıcı, çok kareli, "AAA" animasyon.
- Oyun koduna dokunmak, entegrasyon yapmak, Git işlemi (Codex'in işi, ayrı adım).
- Yeni karakter tasarımı. Tasarım referanslarda var, yeniden yorumlanmıyor.

**Başarısızlık sayılanlar** (teknik olarak çalışsa bile kabul edilmez)
- Yüzün karelerde bozulması veya titremesi.
- Başın gövdeden ayrı zıplaması.
- Fazladan bacak/kol hissi veren artık parçalar, gövdede delik.
- Bir ayağın yana, diğerinin ileri bakması.
- Kare kenarına taşma, zemin çizgisinin altına sarkma.

## 3. Kısıtlar
- Kare 64×96 px, pivot (32,88): ayak tabanı y=87. Eski manifest ile aynı, oyun tarafı değişmesin diye.
- Karakter boyu ≈80 px (prens). Prenses, design study'deki ikili sahnedeki oranı korur (prensten biraz kısa).
- Palet: karakter başına ≤32 renk, tek koyu kontur rengi.
- `input/` salt okunur. Çıktılar `work/`, `exports/`, `reports/` altında; denemeler `spike/` altında kalır.
- Araçlar: Claude + Aseprite MCP (üretim), ChatGPT görsel üretimi (yalnızca poz referansı), Codex (oyuna aktarım, ayrı adım).

## 4. Yaklaşımlar
| Yol | Özü | Artı | Eksi |
|---|---|---|---|
| **A. Katmanlı sprite (seçilen)** | Referanstan temiz ana sprite → sabit parçalar (baş+gövde, botlar, eldivenler) + her karede yeniden çizilen bağlantılar (pantolon, kol) | Yüz hiç bozulmaz, tutarlı, hızlı tekrar edilebilir, denemede çalıştı | Hareket sade; bükülen dirsek/bilek ve büyük poz değişimi için ek parça çizmek gerekir |
| B. Her pozu yapay zekâya ürettirmek | ChatGPT'den kare kare görsel | Detaylı pozlar | Kareler arası yüz/kıyafet tutarsızlığı, çok temizlik |
| C. Pixel artist anahtar pozları | Sanatçı çizer, Claude ara kare + aktarım | En kaliteli | Dışarıdan iş ve maliyet |

Kullanıcı A'yı seçti. B yalnızca yardımcı olarak kalıyor: zıplama ve düşüş gibi yeni parça gerektiren pozlarda **tek poz referansı** olarak kullanılacak, kare olarak değil.

## 5. Yöntem (denemeden çıkan kurallar)
1. **Ana sprite çıkarma** (`spike/extract.py`, `spike/clean.py`): kağıt arka planı kenardan taşma doldurmayla (flood fill) ayır; blok merkezinden örnekle; ≤32 renge indir; iç delikleri kapat; tek kontur.
2. **Parçalara ayırma:** baş+gövde tek blok; pelerin; iki bot; iki eldiven. Parça maskeleri koordinatla tanımlanır ve **her parça ayrı çizdirilerek kontrol edilir** (fazladan bacak hatası bu kontrolle bulundu).
3. **Kurallar**
   - Hiçbir şey döndürülmez, bükülmez; parçalar yalnızca taşınır.
   - Baş gövdeye kilitli; gecikme yok.
   - Pantolon (uyluk 8 px, baldır 7 px, diz bükümlü) ve kolun eldiven üstü kısmı her karede yeniden çizilir.
   - Uzak bacak, yakın botun bir ton koyu kopyasıdır (iki ayak aynı yöne bakar). Bekleme referans duruşu korur.
   - Bacakların arkasına "gizli" dolgu boyanmaz; pelerin kendi kenarında biter.
   - Bacaklar kalçanın altındaki ortak eksen etrafında hareket eder.
4. **Otomatik kontroller** (her teslimden önce):
   - Yüz bloğu tüm karelerde piksel piksel aynı (kaymaya göre).
   - Diz altında iki bottan fazla parça yok.
   - Basan ayak y=87'de, hiçbir parça y≥88'de değil.
   - Kare kenarına (x=0/63, y=0) değen piksel yok.
   - Gövde içinde şeffaf delik yok.
5. **İnsan kontrolü:** her animasyon test sayfasında oynatılır; kullanıcı onayı olmadan sonraki animasyona geçilmez.

## 6. Animasyon seti
### Oyunun bugünkü durumu (kaynak koddan, salt okunur kontrol)
`crownwind-integration` (`integration/m2-visual-scale`, `e550877`), `crates/game_bevy/src/animation.rs`:
- Prensin animasyon durumları: **idle, run, jump, fall**. Ayrı bir `walk` durumu yok. `run`, yatay hız 20 px/s'yi geçince başlıyor; döngü, hız düşünce en fazla yarı hıza kadar yavaşlatılıyor.
- `max_run_speed = 130` (oyun birimi/s). Duvardan kayma ve duvar zıplaması mekanikleri var (`game_core/movement.rs`), ama bunlar için animasyon durumu yok.
- 64×96 kareler için oyunda pivot (32, 89) varsayılıyor (taban satırı 89). Eski manifestte (32, 88) vardı. **Kesin değer aktarımda Codex ile doğrulanacak.**

### Prens (ana oynanabilir karakter)
Kullanıcı kararı: şimdilik koşu yok, **hızlı yürüme** var. Oyun kodu değişmesin diye bu klip manifestte `run` adıyla teslim edilir.
| Klip (manifest adı) | Kare | Yöntem notu |
|---|---|---|
| idle | 4 × 220 ms | **hazır (deneme)** |
| run (= hızlı yürüme) | 6, ~10–12 fps | denemedeki yürüme; adım boyu ve kare hızı, basan ayağın kayması oyun hızıyla (130 birim/s) eşleşecek şekilde ayarlanır. Gövde 1 px öne eğik, kollar daha geniş salınım. |
| jump | 2–3, döngüsüz | yeni parçalar: dizleri toplanmış bacaklar, yukarı kalkmış kol. ChatGPT'den 1 poz referansı. |
| fall | 2, döngüsüz | yeni parçalar: aşağı sarkan bacaklar, kollar dengede, pelerin yukarı. |
| wall_slide (ileride) | 1–2 | oyunda mekanik var ama animasyon durumu yok. Sprite hazırlanabilir; oyuna bağlamak ayrı bir oynanış işi. |

İniş (land) oyunda ayrı bir durum olmadığı için bu turda yok.

### Prenses
Chapter 1'de prenses oynanışta yok: açılışta kaçırılıyor, sonrasında iz ve kurdele olarak görünüyor. Bu yüzden öncelik **portre ve sinematik pozları**.
| Klip | Kare | Yöntem notu |
|---|---|---|
| idle | 4 | gövde 1 px nefes, baş gövdeye kilitli |
| wind_idle | 4–6 | saç ve kurdele için 2–3 elle hazırlanmış "rüzgâr hali" (bükme yok). Açılış sahnesindeki rüzgâr için. |
| reaction | 3 | yeni parça: göğse kalkan kol; baş ve gövde birlikte irkilir (kaçırılma anı) |
| walk | ileride | Chapter 1'de gerekmiyor |

Not: prensesin referansı prensinkinden daha düşük çözünürlükte (blok başına daha az detay). Ana sprite çıkarılırken yüz ve saç elle temizlenecek. Bu en riskli adım; ilk teslim bu olacak.

## 7. Portreler
Diyalog için 192×192 portreler, `design_study.webp` (prens ve prenses portresi) ve `princess_variants.webp` (prenses yakın plan) içinden kırpılıp palete oturtulur. Animasyon yok.

## 8. Çıktılar ve şema
Karakter başına:
- `work/<char>.aseprite`: katmanlar (`body`, `cape`/`hair`, `legs`, `arms`), animasyon tag'leri, kare süreleri.
- `exports/<char>_atlas.png`: yatay şerit, 64×96 kareler.
- `exports/<char>.json`: eski şema ile aynı:
  `{schema_version:1, character_id, frame_width:64, frame_height:96, pivot:{x:32,y:88}, animations:{name:{frames:[…], fps, loop}}}`.
- `exports/<char>_<anim>.gif`, `exports/<char>_player.html` (test sayfası), `reports/<char>_notes.md` (Türkçe kısa not + otomatik kontrol sonuçları).
- `exports/<char>_portrait.png`.

## 9. Sıra
1. Denemedeki prens rig'ini `work/` altına temiz bir üretim betiğine taşı (idle, hızlı yürüme = `run`). Adımı oyun hızına göre ayarla → onay.
2. Prens jump/fall (ChatGPT poz referansı ile ek parçalar) → onay.
3. Prenses ana sprite + katmanlar → onay (en riskli adım).
4. Prenses idle, wind_idle, reaction → onay.
6. Portreler, atlas, manifest, test sayfası, notlar → son onay.
7. (Ayrı iş, bu tasarımın dışında) Codex ile oyuna aktarım.

## 10. Yapanın karar vereceği konular
- Parça maskelerinin tam koordinatları, palet renkleri, adım uzunlukları (kontroller geçtiği sürece).
- Hızlı yürümenin kare hızı (10–12 fps), ayak kayması ölçümüne göre.
- Prensesin wind_idle'ı için saç hali sayısı (2 veya 3).
