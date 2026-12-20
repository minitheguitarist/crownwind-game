# Crownwind — yerel 2D üretim planı (taslak)

Tarih: 2026-12-20 · Durum: kurulum tamamlanıyor, üretim henüz başlamadı (GPU başka modelle dolu).

## Araçlar (yerel, ücretsiz)

| Araç | Yer | Lisans | Rolü |
| --- | --- | --- | --- |
| ComfyUI | `~/Tools/ComfyUI` (`./baslat.sh`, http://127.0.0.1:8188, `--lowvram`) | GPL-3 | Üretim arayüzü / iş akışları |
| Z-Image Turbo (INT8) | `models/diffusion_models/z_image_turbo_int8_convrot.safetensors` | Apache 2.0 | Hızlı, boyalı sahne ve konsept üretimi |
| FLUX.2 klein 4B (FP8) | `models/diffusion_models/flux-2-klein-4b-fp8.safetensors` | Apache 2.0 | Referans görselle düzenleme / tutarlı varyasyon |
| Qwen3-4B metin kodlayıcı (FP8, ortak) | `models/text_encoders/qwen_3_4b_fp8_mixed.safetensors` | Apache 2.0 | İki model için ortak |
| ComfyUI-RMBG (BiRefNet) | `custom_nodes/ComfyUI-RMBG` | GPL-3 düğüm, BiRefNet MIT | Arka plan silme → şeffaf PNG |
| Aseprite + Aseprite MCP | `~/Tools/aseprite` | — | Claude'un piksel temizliği, kare düzeni, sprite sheet |
| (İsteğe bağlı) FLUX 3 Image Klein INT8 | HF'de kilitli; kullanıcı girişi + lisans onayı gerekir | FLUX Kommunity (ticari: <5M$ gelir) | Daha yeni/kaliteli, sonra değerlendirilecek |

Çıktı lisansı: Apache 2.0 modellerin çıktıları projeye serbestçe girer. Her dosya `assets/ASSET_PROVENANCE.md` biçiminde kaynak/model/tarih notuyla teslim edilir.

## Çalışma kuralları

- `crownwind-game/assets/**` Codex'e ait; Claude oraya yazmaz. Üretim bu çalışma alanında (`crownwind-art-review/claude/`) yapılır, oyuna aktarımı insan/entegratör yapar.
- Hedef ölçüler ART_SPEC'ten: 640×360 iç çözünürlük, 16×16 karo, karakter kareleri 96×96 (pivot 48,88), en yakın komşu (nearest) ölçekleme.
- Palet kilidi: üretilen her görsel küçültüldükten sonra proje paletine (ART_SPEC + Windwood renkleri) indirgenir; yarı saydam kenarlar temizlenir. Bunun için küçük bir `palet_kilidi.py` aracı yazılacak.
- Yapay zekâ kareler arası tutarlılıkta zayıf: ana poz/anahtar kareler modelden, ara kareler ve düzeltmeler Aseprite'ta.

## Ortak boru hattı

1. Konsept: Z-Image Turbo ile yüksek çözünürlükte, menü sahnesinin stilini tarif eden istem (`camp_base.png` referans).
2. Tutarlılık: FLUX.2 klein ile onaylı görseli referans verip varyasyon/poz üretmek.
3. Arka plan silme (BiRefNet) → şeffaf PNG.
4. Hedef ölçüye küçültme + palet kilidi.
5. Aseprite MCP ile piksel temizliği, kare düzeni, önizleme GIF'i.
6. Önizleme ve onay → `exports/` altına teslim + köken notu.

## Kategoriler (ilk tur)

### 1. Karakter + animasyon
- Hedef: Windwood için 1–2 özgün düşman (ör. diken böceği, rüzgâr ruhu) ve 1 NPC; 96×96 kareler.
- Akış: konsept sayfası → onay → klein ile yan profil pozları (idle, yürüme anahtar kareleri, saldırı, ölüm) → Aseprite'ta ara kareler.
- Risk: kareler arası yüz/palet kayması. Çözüm: tek bir "usta kare" üzerinden düzenleme + palet kilidi.

### 2. Arka plan / parallax (Windwood)
- Hedef: menü sahnesi kalitesinde, mevcut sade plakaların yerini alabilecek katmanlar: gökyüzü, uzak dağlar, orta çam bandı, yakın yapraklar/çalı.
- Genişlik: yatay kaydırma için 640×360'tan geniş (ör. 1280×360), yatayda kesintisiz döşenebilir (offset + doldurma ile dikiş kapatma).
- Kontrast: oynanabilir alanın önünde düşük kontrast; prens okunur kalmalı.

### 3. Tileset / platform
- Model 16 px ızgarayı tam tutturamaz. Yaklaşım: modelden malzeme dokusu (yosunlu taş, kök, toprak, dikenler) → Claude 16×16 karolara böler, kenar/köşe varyantlarını Aseprite'ta üretir.
- Mevcut 11 karolu atlasın sırası/şeffaflık kuralları korunur; daha zengin bir "v2" atlas önerilir.

### 4. UI, ikon, eşya
- Toplanabilirler (iksir, rüzgâr tüyü, anahtar), dört savaş yolu ikonu (asa, büyü eldiveni, kılıç-kalkan, çift hançer), checkpoint sancağı, menü çerçevesi/buton.
- 512 px üretim → 16/24/32 px'e küçültme → palet kilidi → elle düzeltme. En kolay kategori; ilk deneme için uygun.

## Önerilen sıra
1. UI/ikon (hızlı kazanım, boru hattını test eder)
2. Parallax katmanları (görsel etkisi en büyük)
3. Tileset v2
4. Düşman/NPC + animasyon (en zor, en çok elle iş)

## Açık sorular
- Düşman/NPC fikirleri ve Windwood dışındaki bölgeler (hikâye notu yok).
- Parallax plakalarının ölçüsü ve katman sayısı: oyun kodundaki kamera faktörleri (0.15 / 0.4) korunacak mı?
- FLUX 3 Image Klein için HF hesabı açılıp lisans onaylanacak mı?
