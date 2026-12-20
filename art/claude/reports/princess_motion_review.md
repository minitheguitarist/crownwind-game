# Princess V4 — Hareket Temizlik Pası (review)

Tarih: 2026-11-22 · Kapsam: `walk`, `wind_idle`, `reaction` · `idle`'a dokunulmadı · Durum: **v1 onaylandı; v2 (üst gövde + reaction bölünmesi) onay bekliyor**

## 1. Yöntem ve araçlar
Prensle aynı iş akışı kullanıldı. Kareler Python ile işlendi (`work/pbuild.py`), Aseprite MCP ile (`batch`, `paste_image`, `add_tag`, `set_frame_duration`, `export_gif`, `export_spritesheet`) düzenlenebilir dosyaya dönüştürüldü. Bu pasta yeni boyama yok. Yüz, saç rengi, çiçek ve elbise atlastaki pikseller; değişen yalnızca konum, zamanlama ve hareket.

## 2. Orijinal prenses animasyonunda bulunanlar (ölçümle)
1. **Walk'ta üst gövde tamamen donuk.** 6 karenin hepsinde y0–35 satırları (baş, saç, omuzlar) ve y60–71 (etek ortası) piksel piksel aynı. Değişen yalnızca kollar (y36–59) ve etek ucu/ayaklar (y72–87). Dikey hareket yok (baş hep y5), saç ve kurdeleler yürürken hiç oynamıyor.
2. **Ayaklar yanlış yöne kayıyor.** Basan ayak #10→#11'de 2 px *ileri* kayıyor (yerinde yürüyüşte geri gitmesi gerekir). #11 ve #12 ayak bölgesinde birebir aynı (takılma). Adım genişliği ~2 px, yani pratikte adım atılmıyor.
3. **Wind_idle zayıf.** Saç ve kurdelede değişim var ama genliği küçük ve dalga ilerlemiyor; rüzgâr hissi az.
4. **Reaction #17–#19'da delik.** Kol ile saç arasında 1–2 px genişliğinde şeffaf yarık var (x28–29, y40–49) ve (45,47)'de tek piksel boşluk. Oyunda arka plan bu yarıktan görünüyor (önizlemede gri-mavi çizgi).
5. Ön ayak tabanı y86'da, arka ayak y87'de; pivot y88 için basan ayak tutarsız.

## 3. Yapılanlar (`work/princess_v4_review.aseprite`)
- **Walk (6 kare, 111 ms):**
  - Ayak döngüsü yeniden kuruldu. Basan ayak her karede ~4 px *geri* gidiyor (+5 → +1 → −3). Salınan ayak 1–2 px kalkıp eteğin altından öne geliyor. İki ayak 3 kare arayla. Ön ayak tabanı y87'ye indirildi.
  - Gövdeye 2 px dikey hareket eklendi: temasta aşağı, geçişte yukarı (baş y6 → y4 → y5). Etek ucu ve ayaklar zeminde sabit kalıyor; dikiş etek ortasında 1 satırla görünmeden kapatılıyor.
  - Etek alt kısmı ileri bacağa doğru ±1 px eğiliyor.
  - Saç ve kurdelelerde gövdenin arkasından uca doğru ilerleyen dalga var (genlik ~1.6 px, uçlarda daha fazla). Gövdeye 4 px'lik yumuşak geçişle bağlı, kopma yok. Baş ve yüz hareket etmiyor.
  - Kolların çizili salınımı korundu.
- **Wind_idle (6 kare, 143 ms):** mevcut çizime ek olarak saç ve kurdelelerde ilerleyen dalga (genlik 1.6, uçlarda 1.6×). Uçlar kare kenarına (x=0) değmiyor.
- **Reaction (4 kare, 143 ms, tek sefer):** #17–#19'daki şeffaf yarıklar ve tek piksellik delikler koyu kontur rengiyle (45,29,33) dolduruldu. Kol artık saçtan net bir çizgiyle ayrılıyor, arka plan görünmüyor.
- Dosya yapısı: `review` + gizli `original_ref` katmanı; tag'ler `walk`, `wind_idle`, `reaction` (tek sefer).

## 3b. Düzeltme — kol bozulması (kullanıcı geri bildirimi)
Hareketli izlemede 3. karede (walk #3, wind_idle #3) kolda bozulma görüldü. İki neden vardı:
1. **Dalga maskesi kolu da kapsıyordu.** Kabarık kol ve el x29–32 (el x23–26), y44–52 aralığında, yani dalganın "saç" kabul ettiği x<34 bölgesine taşıyor. Dalga en güçlü fazdayken (3. kare) kolu yana kaydırıyordu.
2. **Walk'ta kol iki kareden birleştiriliyordu.** x≥34 kısmı o fazın karesinden, x<34 kısmı #10'dan geliyordu ve kolun iki yarısı uyuşmuyordu.

Yapılanlar: her karede kol + el ayrı bir koruma maskesiyle bulunuyor (krem kol pikselleri, 2 px genişletme, ele bitişik ten tonları). Dalga bu piksellere dokunmuyor ve kol pikselleri saça bulaşmıyor. Walk'ta üst gövdenin tamamı (y<72) aynı fazın orijinal karesinden alınıyor. Doğrulama: 16 karenin hepsinde kol bölgesinde **0 piksel değişiklik** var (walk'ta kol sadece bob ile bütün halinde ±1 px hareket ediyor).

## 4. Hâlâ açık olanlar
- **Reaction kol şekli:** delikler kapandı ama #17–#18'deki kolun kendisi (göğse götürülmüş el / beyaz kol bloğu) belirsiz okunuyor. Kolun elle yeniden çizilmesi gerekiyor; otomatik düzeltilemez.
- **Walk ayakları:** sadece botların uçları görünüyor, gerçek bacak hareketi eteğin altında. Okunurluk için etek önünün adımla daha belirgin itilmesi (diz çıkıntısı) elle çizilebilir.
- **Saç dalgası:** yatay kaydırma tabanlı. Bukle şekilleri korunuyor ama uçlarda bazı karelerde 1 px'lik "çift piksel" uzamaları var. Dikey sekme (bob'a gecikmeli tepki) yok.
- **Idle:** dokunulmadı. Nefes alma için 1 px'lik gövde hareketi istenirse aynı yöntemle eklenebilir.
- Kalça salınımı profil görünümde anlamlı olmadığı için eklenmedi.

## 4b. v2 — üst gövde hareketi ve reaction bölünmesi (kullanıcı geri bildirimi)
**Teşhis:**
1. Walk ve wind_idle'da baş ve gövde katıydı; hareket yalnızca saçta, ayaklarda ve 1 px bob'daydı.
2. **Reaction'da beden ikiye bölünüyordu:** orijinal #17–#19'da ön kolun bele çaprazlandığı yerde (46,46)'dan (27,54)'e uzanan, yer yer 8 px genişliğinde **şeffaf çapraz bir boşluk** var. v1 sadece 2 px'e kadar yarıkları kapattığı için bu boşluk açık kalmıştı; arka plan içinden göründüğü için beden karından ikiye bölünmüş gibi okunuyordu.

**Yapılanlar** (`work/pbuild2.py`; v1 gizli `review_v1` katmanında):
- **Eğilme alanı:** baş bloğu (y≤28) bir bütün olarak hareket ediyor, yüz bozulmuyor. Gövde satırları bele (y60) doğru kademeli olarak sıfıra iniyor, etek sabit kalıyor.
- **Walk:** gövde ileri-geri salınıyor (adımda 1 px öne). Baş, gövdenin iniş-kalkışını 1 kare gecikmeyle takip ediyor.
- **Wind_idle:** yavaş nefes (göğüs 1 px yukarı) ve hafif baş salınımı.
- **Reaction:** iç boşluklar gövdenin kendi rengiyle dolduruldu; kolun alt kenarına 1 px kontur eklendi. Artık bir "irkilme" vuruşu var: 2. karede baş 2 px geri ve 2 px yukarı, gövde 1 px yükseliyor, saç savruluyor; 3. karede tutuluyor; 4. karede yerine oturuyor.
- Son kontrol: 16 karenin hiçbirinde gövde içinde şeffaf delik kalmadı (otomatik sayım = 0).

**Hareket ölçümü sonrası düzeltme:** v2'nin ilk halinde baş gecikmesi gövde hareketini iptal ediyordu (walk'ta baş 1 px). Gecikme artık sadece boyna uygulanıyor ve gövde inişi 2 px'e çıkarıldı. Ölçüm: yüz 2 px, gövde 3 px, baş gövdeyi 1 kare geriden takip ediyor. Ayrıntılar: `reports/motion_analysis.md`.

**Açık kalanlar:** reaction'daki kolun çizimi hâlâ orijinal (göğse götürülmüş el); kol şekli elle yeniden çizilirse jest daha net okunur.

## 5. Çıktılar
- `work/princess_v4_review.aseprite` (düzenlenebilir; `review` + gizli `original_ref`)
- `exports/princess_walk_review.gif`, `princess_wind_idle_review.gif`, `princess_reaction_review.gif` (3x)
- `exports/princess_walk_before_after.png`, `princess_wind_idle_before_after.png`, `princess_reaction_before_after.png`
- `exports/princess_motion_review_summary.png`
- Betikler: `work/pbuild.py`, `work/make_princess_sheets.py`, `work/pseg.py`

`input/` dosyaları değişmedi (md5 doğrulandı). Oyun koduna, Git'e ve kanonik varlıklara dokunulmadı.
