# Prens ve Prenses Sprite'ları — Uygulama Planı

> **Ajan çalışanlar için:** ZORUNLU ALT BECERİ: görevleri sırayla uygulamak için superpowers:subagent-driven-development (önerilen) ya da superpowers:executing-plans kullanın. Adımlar `- [ ]` ile izlenir.

**Hedef:** Prens (idle, run = hızlı yürüme, jump, fall) ve prenses (idle, wind_idle, reaction) için katmanlı, bükülmeyen sprite'lar; atlas + manifest + portre + test sayfası.

**Mimari:** Referans görselden temiz ana sprite çıkarılır. Sabit parçalar (baş+gövde, botlar, eldivenler) yalnızca taşınır. Bağlantı parçaları (pantolon, kol) her karede yeniden çizilir. Her karakter, klip adından kare listesine giden bir sözlük üretir. Dışa aktarım ve otomatik kontroller ortak modüllerde yaşar.

**Teknoloji:** Python 3 + Pillow + NumPy, `unittest` (pytest kurulu değil), Aseprite MCP (`batch`, `export_gif`, `export_spritesheet`).

**Spec:** `docs/2026-11-22-character-sprites-design.md`

## Genel Kısıtlar
- Kare 64×96, pivot (32,88): ayak tabanı satır 87, hiçbir piksel y ≥ 88'de değil. Pivot değeri `common.PIVOT = (32, 88)` sabitinde tek yerde durur (oyun 89 varsayıyor; aktarımda Codex ile doğrulanacak).
- Prens boyu ≈80 px. Karakter başına ≤32 renk, tek kontur rengi `OUTLINE = (43,29,36)`.
- Hiçbir parça döndürülmez veya bükülmez; yalnızca tam sayı kaydırma.
- Baş gövdeye kilitli. Yüz bloğu tüm karelerde piksel piksel aynı.
- Manifest şeması: `{schema_version:1, character_id, frame_width:64, frame_height:96, pivot:{x,y}, animations:{name:{frames,fps,loop}}}`.
- Klip adları: prens `idle, run, jump, fall`; prenses `idle, wind_idle, reaction`.
- Yalnızca `/home/smurat/Projects/crownwind-art-review/claude` içine yazılır; `input/` salt okunur; oyun kodu, Codex dalı ve Git'e dokunulmaz.
- Her görev sonunda kullanıcı onayı (test sayfası) alınmadan bir sonraki göreve geçilmez.
- Çalışma alanı Git deposu değil: "commit" adımı yok; her görev çıktısı `exports/` ve `work/` altında kalır.

## Review Focus
1. **Oyun hızına göre ayak kayması:** oyunda `max_run_speed = 130` birim/s ve `PIXELS_PER_UNIT = 2`, 64×96 kare 32×48 birimde çiziliyor. Yani karakter **≈260 doku pikseli/s** gidiyor. Kayma olmaması için basan ayağın kare başına 260/fps px geri gitmesi gerekir (12 fps'te ≈21.7 px). Bu bir yürüme adımı için çok büyük. Task 2, ölçülen kayma oranını raporlar ve kullanıcıya iki seçenek sunar: (a) yürüme hızını oyunda düşürmek (oynanış işi, ayrı), (b) kaymayı kabul etmek. Test: `test_run_slide_ratio_reported`.
2. **Ayakların yönü:** uzak bacak, yakın botun koyu kopyası olmalı; iki ayak aynı yöne baksın. Test: `test_far_boot_is_profile_copy`.
3. **Artık parça / fazladan bacak:** diz altında ≤2 parça. Test: `test_no_extra_leg_blobs` (prens tüm klipleri).
4. **Prenses düşük çözünürlüklü referans:** yüz bloğu her karede aynı ve iç delik 0. Test: `test_princess_face_locked`, `test_no_interior_holes`.
5. **Kenara taşma:** kol veya pelerin x=0/63, y=0'a değmesin (zıplamada kollar yukarıda). Test: `test_edges_clear` tüm kliplerde.

---

## Dosya yapısı
```
work/sprites/common.py      # IO, over/shift/take, thick_line, sabitler (PIVOT, OUTLINE, FRAME)
work/sprites/extract.py     # referanstan ana sprite (spike/extract.py + clean.py birleşimi)
work/sprites/checks.py      # otomatik kontroller
work/sprites/prince.py      # prens rig + klipler
work/sprites/princess.py    # prenses rig + klipler
work/sprites/export.py      # atlas/manifest/GIF/aseprite batch op listesi/test sayfası
work/sprites/tests/test_*.py
exports/<char>_atlas.png, exports/<char>.json, exports/<char>_<clip>.gif,
exports/<char>_player.html, exports/<char>_portrait.png, reports/<char>_notes.md
```

---

### Task 1: Ortak çekirdek, çıkarma ve kontroller

**Files:** Create `work/sprites/common.py`, `extract.py`, `checks.py`, `tests/test_checks.py`

**Interfaces — Produces:**
- `common.FRAME = (64, 96)`, `PIVOT = (32, 88)`, `SOLE_ROW = 87`, `OUTLINE = (43,29,36,255)`
- `common.load(path) -> np.ndarray` (H×W×4 int), `save(arr, path)`, `over(base, top)`, `shift(arr, dx, dy)`, `take(arr, mask)`, `thick_line(img, p0, p1, width, cols) -> img`
- `extract.extract_master(ref: str, crop: tuple[int,int,int,int], height: int, colors: int = 32) -> np.ndarray`: 64×96 kare, tabanı `SOLE_ROW` satırında (spike'taki flood-fill arka plan, blok merkezi örnekleme, MAXCOVERAGE palet, iç delik doldurma, kontur).
- `checks.face_offsets(frames, box) -> list[tuple[int,int,int]]` (dx, dy, artık piksel), `leg_blobs(frame, region) -> int`, `ground_ok(frame) -> bool`, `edges_clear(frame) -> bool`, `interior_holes(frame, region) -> int`, `slide_ratio(frames, fps, ground_speed_px_s) -> float` (basan ayak kare başı geri hareketi × fps / zemin hızı; 1.0 = kaymasız).

- [ ] **Step 1: Testleri yaz** (`tests/test_checks.py`, `unittest`)
  - `test_extract_prince_master_size`: `extract_master('input/refs/design_study.webp',(40,130,252,445),80)` → shape (96,64,4); en alt opak satır 87; opak yükseklik 80±1; renk sayısı ≤32.
  - `test_face_offsets_identity`: aynı kare ×3 → tümü `(0,0,0)`.
  - `test_leg_blobs_counts_two`: iki ayrık 5×5 kare çizilmiş boş kare → 2.
  - `test_ground_ok_rejects_row_88`: y=88'e piksel → False.
  - `test_edges_clear_rejects_x0`: x=0'a piksel → False.
  - `test_interior_holes_detects_hole`: dolu 10×10 karede 1 şeffaf piksel → 1.
  - `test_slide_ratio_perfect`: basan ayak kare başı 5 px geri, fps 10, zemin 50 px/s → 1.0 ±0.05.
- [ ] **Step 2:** `python3 -m unittest discover -s work/sprites/tests -v` → FAIL (modüller yok).
- [ ] **Step 3:** Modülleri yaz. `extract`/`clean` mantığını `spike/` dosyalarından taşı; spike'a dokunma.
- [ ] **Step 4:** Aynı komut → 7 test PASS.

### Task 2: Prens rig — idle ve run (hızlı yürüme)

**Files:** Create `work/sprites/prince.py`, `tests/test_prince.py`

**Interfaces — Consumes:** Task 1. **Produces:** `prince.build(master: np.ndarray) -> dict[str, list[np.ndarray]]` (anahtarlar şimdilik `idle`, `run`), `prince.CLIP_FPS = {'idle':5, 'run':<ölçülen>, 'jump':10, 'fall':8}`, `prince.CLIP_LOOP = {'idle':True,'run':True,'jump':False,'fall':True}`, `prince.FACE_BOX = (10,24,36,52)` (y0,y1,x0,x1).

Rig, `spike/rig2.py`'nin kurallarını aynen taşır: baş+gövde kilitli, uzak bot = yakın botun ×0.8 kopyası, uyluk 8 px, baldır 7 px, diz bükümü, ortak eksen 42, kollar eldiven sabit + kol her karede çizilir, pelerin kenarında biter (`CAPE[(y>=80)&(x>=30)]=0`, `FRONT_BOOT[x<44]=0`). Run = spike yürüyüşü; gövde 1 px öne, kol salınımı ±4 px, adım genişliği `STRIDE` parametresi.

- [ ] **Step 1: Testleri yaz**
  - `test_clip_lengths`: idle 4, run 6.
  - `test_face_locked`: her klipte `face_offsets(... , FACE_BOX)` artık pikselleri hep 0; baş ve gövde kayması eşit.
  - `test_no_extra_leg_blobs`: tüm karelerde `leg_blobs(f,(70,88,34,64)) <= 2`.
  - `test_ground_and_edges`: tüm karelerde `ground_ok` ve `edges_clear` True.
  - `test_far_boot_is_profile_copy`: run'da uzak bot pikselleri, yakın bot maskesinin ±kayma ile aynı şekli (opaklık maskesi eşit).
  - `test_run_slide_ratio_reported`: `slide_ratio(run, CLIP_FPS['run'], 260)` hesaplanır ve `reports/prince_notes.md` içine yazılır (assert: dosyada `kayma oranı` satırı var).
- [ ] **Step 2:** Testleri çalıştır → FAIL.
- [ ] **Step 3:** `prince.build` yaz; `STRIDE` ve `CLIP_FPS['run']` değerlerini, `slide_ratio`'yu 1.0'a en yakın ve okunur kalacak şekilde seç (fps ≤ 14, basan ayak kare başı ≤ 8 px). Ulaşılan oranı raporla.
- [ ] **Step 4:** Testler PASS.
- [ ] **Step 5:** Task 5'in `export.write_player` fonksiyonu hazır olmadığı için `spike/make_player.py` kalıbıyla `exports/prince_player.html` üret. Kullanıcıya göster, kayma oranını ve iki seçeneği (oyunda hızı düşürmek / kaymayı kabul etmek) sun. **Onay bekle.**

### Task 3: Prens jump ve fall

**Files:** Modify `work/sprites/prince.py`; Create `work/sprites/parts/prince_*.png` (yeni elle hazırlanmış parçalar); Modify `tests/test_prince.py`

**Interfaces — Produces:** `build()` artık `jump` (3 kare) ve `fall` (2 kare) döndürür. Yeni parçalar: `parts/prince_legs_tuck.png` (dizler toplanmış iki bacak, 64×96 kareye hizalı), `parts/prince_legs_hang.png` (aşağı sarkan), `parts/prince_arm_up_near.png`, `parts/prince_arm_up_far.png`.

Parçalar: önce kullanıcıdan (veya kullanıcı aracılığıyla ChatGPT'den) tek poz referansı istenir. Parçalar ana sprite paletinden, elle `draw_pixels` / Python ile çizilir; döndürme yok. Pelerin jump'ta aşağı-geride, fall'da yukarı (pelerin katmanı için 2 elle hazırlanmış hal: `parts/prince_cape_up.png`).

- [ ] **Step 1: Testleri genişlet**
  - `test_clip_lengths`: jump 3, fall 2.
  - `test_face_locked`, `test_no_extra_leg_blobs`, `test_edges_clear`, `test_no_interior_holes` artık 4 klibin hepsinde.
  - `test_jump_phases_differ`: jump karelerinin bacak bölgesi (y60-88) ikili farklı (≥40 piksel fark).
- [ ] **Step 2:** FAIL. **Step 3:** Parçaları hazırla, `build` güncelle. **Step 4:** PASS.
- [ ] **Step 5:** Test sayfasında jump → fall yay testi ile göster. **Onay bekle.**

### Task 4: Prenses ana sprite ve klipler

**Files:** Create `work/sprites/princess.py`, `parts/princess_*.png`, `tests/test_princess.py`

**Interfaces — Consumes:** Task 1. **Produces:** `princess.build(master) -> dict` (`idle` 4, `wind_idle` 4–6, `reaction` 3), `princess.CLIP_FPS = {'idle':5,'wind_idle':7,'reaction':7}`, `CLIP_LOOP = {'idle':True,'wind_idle':True,'reaction':False}`, `princess.FACE_BOX`.

Ana sprite: `extract_master('input/refs/princess_variants.webp', <en alt panel kırpımı ≈(130,690,340,1010)>, height=76)`. Referans düşük çözünürlüklü; yüz ve saç `parts/princess_face_fix.png` ile elle düzeltilir. Saç ve kurdele için 2–3 elle hazırlanmış "rüzgâr hali" (`parts/princess_hair_wind_{0,1,2}.png`). Reaction için göğse kalkan kol parçası (`parts/princess_arm_chest.png`).

- [ ] **Step 1: Testleri yaz** — `test_princess_face_locked`, `test_no_interior_holes` (gövde bölgesi), `test_ground_and_edges`, `test_clip_lengths`, `test_palette_le_32`.
- [ ] **Step 2:** FAIL.
- [ ] **Step 3:** Önce yalnızca ana sprite + katmanlar; kullanıcıya göster, **onay bekle** (en riskli adım). Sonra klipler.
- [ ] **Step 4:** PASS. **Step 5:** Test sayfası, **onay bekle.**

### Task 5: Dışa aktarım, portreler, notlar

**Files:** Create `work/sprites/export.py`, `tests/test_export.py`, `work/sprites/build_all.py`

**Interfaces — Produces:** `export.write_atlas(clips: dict, order: list[str], fps: dict, loop: dict, character_id: str, png: str, json_path: str) -> dict` (manifesti döndürür), `export.aseprite_ops(clips, order, fps, frame_dir) -> list[dict]` (MCP `batch` için), `export.write_player(...)`, `export.crop_portrait(ref, box, out, size=192)`.

- [ ] **Step 1: Testleri yaz**
  - `test_manifest_schema`: anahtarlar tam olarak şemadakiler; `frame_width==64`, `frame_height==96`, `pivot=={'x':32,'y':88}`; kare indeksleri atlas sırasıyla ardışık.
  - `test_atlas_roundtrip`: atlas'tan kesilen her kare, klipteki kareyle birebir aynı.
  - `test_clip_names_match_game`: prens manifest klipleri ⊇ `{'idle','run','jump','fall'}`.
- [ ] **Step 2:** FAIL. **Step 3:** Yaz. **Step 4:** PASS.
- [ ] **Step 5:** `python3 work/sprites/build_all.py` → `exports/` altında her iki karakter için atlas, json, PNG kareleri. Ardından MCP `batch` ile `work/prince.aseprite` ve `work/princess.aseprite` (tag'li), `export_gif` ile klip başına GIF.
- [ ] **Step 6:** Portreler: `design_study.webp` prens portresi ve `princess_variants.webp` alt panel portresi → `exports/<char>_portrait.png` 192×192.
- [ ] **Step 7:** `reports/prince_notes.md`, `reports/princess_notes.md`: Türkçe kısa not, tüm kontrol sonuçları, kayma oranı, açık konular, aktarım için Codex notu (pivot 88 ↔ 89 doğrulanacak). **Son onay bekle.**
