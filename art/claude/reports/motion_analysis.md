# Hareket Analizi — Prens V3 ve Prenses V4 (önce / sonra)

Tarih: 2026-11-22 · Kapsam: onay bekleyen son sürümler (prens v3, prenses v2) ve atlastaki orijinaller
Grafikler: `exports/motion_analysis_prince.png`, `exports/motion_analysis_princess.png` · Ham veri: `work/motion_analysis.json` · Betik: `work/motion_report.py`

## Neden bu rapor
Animasyonu gerçek zamanlı izleyemiyorum; kareleri durağan görüntü olarak görüyorum. Tek kareye bakarak bulunamayan "hareket" hatalarını (kasıntılık, titreme, sıçrama) yakalamak için hareketi sayıya döktüm. Bu rapor kullanıcının izleyerek yaptığı kontrolün yerini tutmaz, ondan önce bariz olanları yakalamak içindir.

## Ölçümler ne anlatıyor
| Ölçüm | Nasıl | Neyi yakalar |
|---|---|---|
| Yüz / gövde kayması | Yüz (y8–26) ve göğüs bloğu ilk karede referans alınıp her karede birebir piksel eşleşmesiyle aranıyor | Düz çizgi = o parça hiç hareket etmiyor (**kasıntı**) |
| Yüz pikseli değişimi | Ardışık iki karede yüz bloğunun kaymasını çıkarıp kalan farklı pikseller (%) | Yüksek değer = yüz her karede yeniden çiziliyor; hareket halinde **titreme / kaynama** |
| Sıçrama | Bir parçanın tek karede ≥4 px yer değiştirmesi | Ara karesi eksik **ani zıplamalar** |
| Döngü dikişi | Son→ilk kare farkı / ortalama kare farkı | ≫1 = döngü başa dönerken **tıklama** |
| Ayak kayması | En alt satırdaki (zemine değen) piksellerin x konumu | Basan ayağın hızı ve düzgünlüğü |
| Gecikme | Yüzün dikey hareketi ile gövdeninki arasındaki korelasyon kayması | Baş gövdeyi gerçekten geriden takip ediyor mu |

Güvenilirlik notu: baş döndürülen karelerde (prens jump v3) yüz pikselleri %80'in üzerinde değiştiği için birebir eşleşme zayıf; o karelerdeki konum sayıları yaklaşık.

## Bulgular — Prens

| Animasyon | Sürüm | Yüz dikey | Yüz yatay | Gövde dikey | Yüz pikseli değişimi | Sıçrama | Döngü dikişi |
|---|---|---|---|---|---|---|---|
| run | önce | 2 px | 0 | 2 px | %0 | – | 1.02 |
| run | sonra | **5 px** | 1 px | 5 px | **%27–54 (6/8 karede)** | – | 1.07 |
| jump | önce | 6 px | 0 | 6 px | %0 | 1→2: 4 px | – |
| jump | sonra | 7 px | 8 px | 3 px | **%18–100** | **1→2: 10.6 px / 90 ms** | – |
| fall | önce | 1 px | 0 | 1 px | %0 | – | 0.48 |
| fall | sonra | **0 px** | 1 px | **0 px** | %5–7 | – | 1.23 |

1. **Fall hâlâ donuk (v3'te çözülmedi).** Dört karelik düşüş döngüsünde yüz ve gövde 0 px hareket ediyor; sadece pelerin ve kol dalgalanıyor. Kullanıcının "kasıntı" şikâyeti düşüşte hâlâ geçerli.
2. **Koşuda yüz "kaynıyor".** Dikey hareket artık sağlıklı (±3 px), ama baş her karede 2–5° döndürüldüğü için yüz pikselleri kayma çıkarıldıktan sonra bile her karede %27–54 değişiyor. Oyunda yüz titreşiyormuş gibi görünür. Orijinalde bu değer %0'dı. **Benim eklediğim bir hata.**
3. **Zıplamada hazırlık→kalkış arası 10.6 px ani sıçrama.** Baş 90 ms'lik tek karede ~11 px yer değiştiriyor (gövde 16° öne eğikken −5° geriye açılıyor). Hızlı bir kalkış için kabul edilebilir sınırın üstünde; ya açı farkı küçültülmeli ya da ara poz gerekir.
4. **Baş–gövde gecikmesi çalışmıyor.** Koşuda baş, gövdeyi geriden takip etsin diye tasarlandı, ama ölçülen gecikme 0 kare. Baş gövdeyle aynı anda hareket ediyor.
5. **Koşu ayak kayması asimetrik.** Ön bacak basarken ayak kare başına 8 ve 7 px geri gidiyor; arka bacak basarken 3 ve 1 px. Sabit oyun hızında bir bacak kayar, diğeri takılır.
6. Orijinal fall döngüsünün dikişi 0.48: son kare ilk kareye çok benziyor, yani döngüde bir kare "bekliyor". v3'te 1.23, normal.

## Bulgular — Prenses

| Animasyon | Sürüm | Yüz dikey | Yüz yatay | Gövde dikey | Yüz pikseli değişimi | Sıçrama | Döngü dikişi |
|---|---|---|---|---|---|---|---|
| walk | önce | 0 | 0 | 0 | %0 | – | **1.94** |
| walk | sonra | **1 px** | 1 px | 1 px | %0 | – | 0.99 |
| wind_idle | önce | 0 | 0 | 0 | %0 | – | 0.53 |
| wind_idle | sonra | 1 px | 1 px | 1 px | %0 | – | 0.54 |
| reaction | önce | 1 px | 0 | 1 px | %0 | – | – |
| reaction | sonra | 4 px | 2 px | 3 px | %0 | 1→2: 4.5 px / 143 ms (irkilme, kasıtlı) | – |

1. **Walk'ta baş hâlâ neredeyse sabit, üstelik v1'den geriye gitti.** v1'de baş 2 px iniyordu; v2'de sadece 1 px ve yalnızca yukarı. Nedeni: baş gecikmesini ±1 px'e kırptığım için gövdenin iniş-kalkışını iptal ediyor. **Benim eklediğim bir hata.** Prenses yürüyüşünün hâlâ kasıntı görünmesinin ana nedeni bu.
2. **Gövde salınımı da 1 px.** 64×96 karede 1 px zor fark edilir. Gövde ve baş hareketi en az 2–3 px olmalı.
3. Prensesin yüzü hiçbir karede bozulmuyor (%0): yüz tek parça taşındığı için titreme yok. Bu yaklaşım doğru; prense de uygulanmalı.
4. Orijinal walk döngüsünde dikiş 1.94: döngü başa dönerken belirgin bir tıklama vardı. v2'de düzeldi (0.99).
5. Yürüyüşte basan ayak her karede ~4 px düzgün geri gidiyor (43→39→35→33→29→25). Ayak kayması dengeli.
6. Reaction'ın irkilme vuruşu ölçülebilir durumda (baş 4 px yukarı). Şeffaf bölünme kapandı (iç delik sayısı 0).

## Düzeltme sonrası (aynı ölçüm, 2026-11-22)
Önerilen beş düzeltme uygulandı ve ölçüm yeniden çalıştırıldı. Ölçümün kendisi de iyileştirildi: titreme ölçümünde arama aralığı ±10 px yapıldı ve yüz kutusundan çene/yaka çıkarıldı. Önceki "%100 titreme" değerleri kısmen ölçüm hatasıydı; jump'ta yüz zaten birebir aynıydı.

| | Önce (atlas) | Düzeltme öncesi (sonra) | **Düzeltme sonrası** | Hedef |
|---|---|---|---|---|
| Prens run — yüz titremesi (en çok) | %0 | %54 | **%0** | %0 |
| Prens run — baş gövdeyi takip | – | 0 kare | **1 kare** (r=0.84) | 1 kare |
| Prens run — yüz / gövde dikey | 2 / 2 px | 5 / 5 px | **3 / 5 px** | ≥3 px |
| Prens jump — hazırlık→kalkış sıçraması | 4 px | 10.6 px | **5.7 px** | ~6 px |
| Prens fall — yüz / gövde hareketi | 1 / 1 px | 0 / 0 px | **2 / 2 px** (+ yatay 3/2 px) | >0 |
| Prenses walk — yüz / gövde dikey | 0 / 0 px | 1 / 1 px | **2 / 3 px** | 2–3 px |
| Prenses walk — baş gövdeyi takip | – | 0 kare | **1 kare** (r=0.65) | 1 kare |
| Prenses wind_idle — nefes | 0 px | 1 px | **1 px** | 1 px |
| Prenses yüz titremesi | %0 | %0 | **%0** | %0 |

Yapılanlar:
1. Prensin başı artık hiç döndürülmüyor, yalnızca bütün olarak taşınıyor. Yüz her karede piksel piksel aynı. Gövde eğildiğinde baş öne-aşağı kayıyor, en eğik karelerde 1 px geride duruyor.
2. Baş gecikmesi sabit tablo yerine gövdenin bir önceki karedeki yüksekliğinden hesaplanıyor (yarım genlik). Böylece boyun 4 px uzayıp kısalmıyor.
3. Prenses walk: gövde inişi 2 px'e çıkarıldı (temas 2 px aşağı, geçiş 1 px yukarı). Baş gecikmesi artık sadece boyna uygulanıyor; daha önce gövdeye de yayılıp hareketi iptal ediyordu.
4. Prens fall: gövde ±3° sallanıyor, beden ±1 px iniş-kalkış yapıyor, baş bir kare geriden takip ediyor.
5. Prens jump: hazırlık eğimi 16°→7°, kalkış −5°→0°; hazırlık çömelmesi derinleştirildi (yüz hazırlıkta en alçak noktada).
6. Koşu ayakları: arka bacak, ön bacağın bastığı yere basacak şekilde kaydırılıyor (±4 px sınırla). Arka bacak kayması 3/1 px'ten 3/3 px'e çıktı; ön bacak 8/7 px. **Tam eşitlenemedi**, çünkü arka bacağın çizimi daha kısa. Elle düzeltme gerekiyor.

## Ölçemediğim şeyler
- Hareketin "hissi" ve ritmi: bir kare fazla mı bekliyor, pozlar arası geçiş doğal mı?
- Silüetin hareket halinde okunurluğu ve kolun "tuğla" gibi görünmesi; bunlar ancak izlenerek değerlendirilebilir.
- Oyun içi hız: ayak kaymasının tamamen yok olup olmadığı oyunun yürüme/koşu hızına bağlı.

## Önerilen düzeltmeler (öncelik sırasıyla)
1. **Prens yüz titremesi:** başı döndürmeyi bırakmak, yalnızca bütün olarak taşımak (prensesteki gibi). Baş eğimi gerekirse sadece 1 px kaydırma ile verilmeli.
2. **Prenses walk:** gecikme kırpmasını kaldırmak; gövde salınımını 2 px, başı gövdeyi 1 kare geriden takip eder hale getirmek (toplam 2–3 px).
3. **Prens fall:** gövdeye ±2°, başa ±1 px salınım ekleyerek düşüş döngüsünü canlandırmak.
4. **Prens jump:** hazırlık eğimini 16°→10°, kalkışı −5°→0° yaparak 10.6 px sıçramayı ~6 px'e indirmek.
5. **Prens koşu ayakları:** arka bacağın basma açılarını ayarlayıp iki tarafın kayma hızını eşitlemek (hedef: her iki bacakta ~6 px/kare).
6. Her düzeltmeden sonra bu raporu yeniden çalıştırmak: `python3 work/motion_report.py <kare klasörü>`.
