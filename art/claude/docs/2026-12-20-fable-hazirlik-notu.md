# Fable için hazırlık notu — Crownwind görsel tutarlılık turu

Tarih: 2026-12-20. Bu notu Opus hazırladı; amaç, Fable'ın projenin içinden geçip görsel birliği değerlendirmesi.

## GÜNCEL: proje tek klasörde (2026-12-20)
Her şey `~/Projects/crownwind-game` içinde, `main` dalında birleştirildi ve GitHub'a (`minitheguitarist/crownwind-game`, public) gönderildi: Codex'in tutorial/Ashbrook işi (Claude sinematik dalını içeriyor), Codex karakter çalışmaları + ses laboratuvarı, prens konsept referansları ve eski `crownwind-art-review` klasörü artık `art/` altında. Derleme + 274 test geçti. Aşağıdaki dal tablosu tarihsel bilgidir; çalışma için `crownwind-game` / `main` kullan. Push için `git push --ipv4` gerekebilir (IPv6 yolu bozuk).

## Kullanıcının isteği (özet)
- Eski görseller (özellikle prens) ile yeni üretilenler (Ashbrook NPC'leri) arasında stil farkı çok büyük; **tek bir tipe** indirilmeli.
- Kullanıcıya göre yeni üretilenler daha güzel, **ama prensin onaylı tasarımı (fotoğraflardaki/menüdeki hali) kaybolmamalı**.
- Oyun genel olarak (harita, arka plan, modeller) kopuk duruyor.
- Sıra: 1) Tüm görselleri elden geçir (harita, arka plan, karakterler, UI) 2) Yerel modellerle neyin test edilebileceğini belirle — özellikle **referans alma** (bir görseli referans verip aynı stilde üretme) hangi modelde ne kadar iyi.

## Depolar ve dallar (hepsi aynı git deposunun worktree'leri)

| Klasör | Dal | Son iş | Not |
| --- | --- | --- | --- |
| `~/Projects/crownwind-codex/.tutorial-worktree` | `codex/chapter-one-tutorial` | 2026-12-03 | **En güncel.** Ashbrook köyü, NPC'ler, diyalog. `assets/environment/ashbrook/`, `assets/dialogue/`, `content/dialogue/` **commit edilmemiş (untracked)** — kaybolma riski var. |
| `~/Projects/crownwind-game` | `agent/claude-chapter1-cinematic` | 2026-11-25 | Bölüm 1 sinematiği, kayıt slotları, duraklatma menüsü |
| `~/Projects/crownwind-integration` | `integration/m3-pixellab-heroes` | 2026-11-23 | v0.1.0-beta: PixelLab prens/prenses, menü kamp sahnesi |
| `~/Projects/crownwind-codex` | `agent/codex-character-rebuild` | 2026-11-24 | Kahraman atlas çalışmaları, Türkçe ses denemesi |
| `~/Projects/crownwind-claude` | `agent/claude-gameplay` | 2026-11-22 | Eski oynanış vardiyası |
| `~/Projects/crownwind-art-review/claude/` | (git değil) | — | Claude'un sanat çalışma alanı; Aseprite MCP buraya bağlı. Prens/prenses PixelLab dışa aktarımları `exports/` altında |

Sahiplik kuralları: `docs/agent-boundaries.md` — `assets/**` Codex'e ait; Claude üretimleri bu çalışma alanına koyar, oyuna aktarımı insan yapar.

## Görsel envanter (ilk bakış)

| Grup | Dosyalar | Ölçü | Köken |
| --- | --- | --- | --- |
| Prens / prenses (oyuncu) | `assets/characters/prince_m3.png`, `princess_m3.png` | 96×96 kareler, pivot (48,88) | PixelLab, onaylı karakter sayfasından |
| Menü kamp sahnesi | `assets/menu/*` | 640×360 | Kullanıcının verdiği illüstrasyon + Claude animasyon parçaları — **en kaliteli referans** |
| Bölüm 1 sinematiği | `assets/cinematics/chapter1/shot01–09.png` | 1672×941 | (köken: ASSET_PROVENANCE) |
| Windwood ortamı | `assets/environment/windwood/` (tiles 176×16, sky/forest 480×270) | 16 px karo | Codex prosedürel, sade |
| Ashbrook köyü | `assets/environment/ashbrook/` — 6 NPC (alden, borin, edric, gareth, martha, rowan): `*-actor.png` 960×96 (10 kare), `*.png` ~34×66, `*-portrait.png` 64×64, `*-talk.png` 264×88; evler, iç mekânlar (640×360 odalar) | karışık | Codex, Aralık 2026 |
| Diyalog | `assets/dialogue/prince-speaking.png`, `assets/previews/dialogue-concepts/*` | — | Codex |
| Sanat yönü yakalamaları | `assets/prototypes/art_direction/captures/Referans-0..3.png` | 2133×1200 | Prens + NPC + ev yan yana — **tutarsızlığı en iyi gösteren görseller** |

İlk gözlem (Opus): prens daha büyük kafalı/anime oranlı ve doygun renkli; NPC'ler daha gerçekçi oranlı, soluk; arka plan ve zemin karakterlerden belirgin şekilde kaba piksel yoğunluğunda (farklı piksel ölçeği). Tek tipe inmek için önce **ortak piksel ölçeği, oran (kafa/boy), palet ve ışık** kararı gerekiyor.

## Yerel araçlar

- ComfyUI: `~/Tools/ComfyUI/baslat.sh` → http://127.0.0.1:8188 (`--lowvram`). GPU: RTX 4060 8 GB, RAM 14 GB.
- Modeller (`~/Tools/ComfyUI/models/`): Z-Image Turbo INT8, FLUX.2 klein 4B FP8 (referanslı düzenleme), ortak Qwen3-4B FP8 metin kodlayıcı, iki VAE. Hepsi Apache 2.0.
- Arka plan silme: ComfyUI-RMBG (BiRefNet). Eklenti yöneticisi: ComfyUI-Manager.
- Aseprite MCP (piksel düzeltme, sprite sheet).
- İsteğe bağlı: FLUX 3 Image Klein INT8 (HF'de kilitli; kullanıcının giriş + lisans onayı gerekir).
- Plan taslağı: `2026-12-20-yerel-2d-uretim-plani.md` (aynı klasör).

### Kurulum durumu (2026-12-20, doğrulandı)
- ComfyUI çalışıyor (arka planda açık bırakıldı; kapalıysa `~/Tools/ComfyUI/baslat.sh`). Manager ve RMBG düğümleri hatasız yükleniyor.
- Duman testi (1280×720, seed 42, aynı istem): Z-Image Turbo 8 adım **22 sn**, FLUX.2 klein 4 adım **14 sn**. Çıktılar: `~/Tools/ComfyUI/output/smoke/`. Klein belirgin şekilde daha atmosferik (sis, derinlik, ışık) ve menü kamp sahnesine daha yakın; Z-Image daha düz/"karo" görünümlü.
- Bellek: üretim sırasında RAM ~12/14 GB'a çıkıyor. Modelleri boşaltmak için: `curl -X POST http://127.0.0.1:8188/free -H 'Content-Type: application/json' -d '{"unload_models":true,"free_memory":true}'`.
- API ile çalıştırma örneği: `~/Tools/ComfyUI/claude-araclar/run_wf.py` (UNETLoader + CLIPLoader `lumina2`/`flux2` + KSampler, cfg 1).
- ComfyUI'nin bu sürümünde **TRELLIS.2 yerleşik** (`EmptyTrellis2LatentStructure` vb.) — 3D aşamasında ek düğüm gerekmeyebilir.
- BiRefNet modeli henüz indirilmedi; ilk kullanımda RMBG düğümü kendisi indirir.
- **Ağ uyarısı:** bu makinede PyPI'ye IPv6 yolu bozuk (IPv4 11 MB/s, IPv6 54 KB/s). `uv pip`/`pip` takılırsa `~/Tools/ComfyUI/claude-araclar/pip4.py` (IPv4'e zorlayan pip sarmalayıcısı) ile kur: `.venv/bin/python claude-araclar/pip4.py install ...`. Hugging Face indirmeleri normal hızda.
- **Risk:** Ashbrook görselleri `.tutorial-worktree` içinde untracked; kullanıcı commit/yedek kararını vermeli. Hiçbir dosyaya dokunulmadı.

## Test edilmesi önerilenler
1. **Referans sadakati:** prensin onaylı karesini (ör. `prince_m3.png` ilk kare veya menü illüstrasyonu) FLUX.2 klein'a referans verip aynı stilde (a) farklı poz, (b) yeni NPC üretmek. Yüz/kostüm/palet ne kadar korunuyor?
2. **Stil aktarımı:** Rowan/Gareth'i prensin stiline (veya tersine) çevirmek; hangi yön daha iyi sonuç veriyor?
3. **Ortam:** menü kamp sahnesi stilinde Windwood/Ashbrook arka plan katmanı (Z-Image ile konsept, klein ile stil eşleme).
4. Karşılaştırma için aynı görevler FLUX 3 Image Klein açılırsa onunla da.
