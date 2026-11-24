# Codex FIRST SHIFT raporu

Çalışma dizini `/home/smurat/Projects/crownwind-codex`, dal `agent/codex-assets`. Başlangıçta çalışma ağacı temizdi.

## Teslim

| Değişen dosya | İçerik |
| --- | --- |
| `crates/asset_pipeline/src/main.rs` | İçerik dizinlerini veya belirtilen tek dosyayı doğrulayan CLI. Hatalarda dosya yolunu ve nedeni bildirir. |
| `crates/asset_pipeline/src/manifest.rs` | Sabit v1 şemalarının alan, tür ve aralık denetimleri. Klip içinde yinelenen indeksleri, sınır dışındaki geometriyi ve katı karoda doğmayı yakalar. Altı birim testi içerir. |
| `crates/asset_pipeline/tests/cli.rs` | İki örneği, toplu taramayı, tanıları ve çıkış kodlarını sınayan üç entegrasyon testi. |
| `content/README.md` | Kullanım, sayı gösterimi ve karo sınırları. |
| `content/characters/prince_debug.json` | Dört hareket durumu ve 13 hücre için özgün geçici animasyon planı. |
| `content/levels/wind_steps.json` | 16 piksel karolarla 30×12 boyutunda özgün deneme parkuru. |
| `assets/ART_SPEC.md` | Palet, silüet, pivot, saç ve pelerin hareketi, kaynak ve lisans kaydı. |
| `docs/reports/codex-first-shift.md` | Bu teslim raporu. |

## Kontroller

| Komut | Sonuç |
| --- | --- |
| `cargo fmt --all -- --check` | Geçti. |
| `cargo test --offline --locked -p asset_pipeline` | 6 birim ve 3 CLI testi geçti. |
| `cargo clippy --offline --locked -p asset_pipeline --all-targets -- -D warnings` | İlk turdaki gereksiz kapanış düzeltildi. Son tur uyarısız geçti. |

Kapsam tek karoluk doğma noktasını denetler. Oyuncu hitbox boyutu ve parkurun oynanabilirliği daha sonraki oyun entegrasyonunda sınanacak. Animasyon görselleri henüz çizilmedi. Tamsayı alanları u64 aralığını, ondalık ve üslü gösterimler serde_json kayan nokta hassasiyetini kullanır.

## Yerel commit ve entegrasyon

Commit SHA’sı yok. Dosyalara yazma başarılı oldu. `git add`, bağlı çalışma ağacının indeks kilidini oluştururken `Read-only file system` hatası verdi. Kilit yolu `/home/smurat/Projects/crownwind-game/.git/worktrees/crownwind-codex/index.lock`. FIRST SHIFT yetki yükseltmeye izin vermiyor.

Git çalışma ağacı üstverisine yazılabilen bir oturumda, bu çalışma dizininde ve `agent/codex-assets` dalında yerel commit için:

```sh
git add -- assets/ART_SPEC.md content/README.md content/characters/prince_debug.json content/levels/wind_steps.json crates/asset_pipeline/src/main.rs crates/asset_pipeline/src/manifest.rs crates/asset_pipeline/tests/cli.rs docs/reports/codex-first-shift.md
git diff --cached --check
git commit -m "Validate Crownwind animation and level manifests"
```

Entegratör yerel commit'i inceledikten sonra entegrasyon dalında çalışma alanının testlerini çalıştırabilir. Oyun yükleyicisi bağlanırken seviye örneğinin sol üst başlangıç ve aşağı doğru artan y ekseni kuralı doğrulanmalı.

## Türkçe ses seçmeleri · 24 Kasım 2026

[CUDA dinleme paneli](../../crates/asset_pipeline/voice_lab/.local/runs/cuda-2026-11-24/index.html) · [CPU dinleme paneli](../../crates/asset_pipeline/voice_lab/.local/runs/comparison-2026-11-24/index.html) · [Kurulum, yeniden üretim ve çıktı düzeni](../../crates/asset_pipeline/voice_lab/README.md)

### Teslim

- `crates/asset_pipeline/voice_lab/setup.sh` sabit model revizyonlarını ve Python paketlerini proje içindeki izole 3.12 ortamlarına kurar. `dialogue.json` 14 repliği, ses profillerini ve kullanılan model parametrelerini içerir.
- `generate.py` her model, karakter, profil ve duygu için paketlerin orijinal PCM WAV dışa aktarımını, eşitlenmiş kopyayı ve ölçümleri yazar. `panel.py` ile `panel.html` çevrimdışı çalışan, filtrelenebilir dinleme sayfasını üretir.
- Seslen 19 replik ve 12 ad testi, Pocket 22 replik ve 16 ad testi üretti. CUDA ve CPU panellerinin her birinde 69 özgün üretim ve 69 eşitlenmiş kopya var. Kayıtlar, model ve sanal ortamlar Git dışında yerel `.local/` dizinindedir.
- Kael ve Elara için özgün ve heceli girişler ayrı kaydedildi. Seslen’in sesbilgisel ön işleminde örneğin `Kael` → `kaˈel`, `Ka-el` → `ˈka ˈel` elde edildi. Pocket ön işlemcisi iki yazımı ayrı girdi olarak tuttu. Bu denetim girdinin değiştiğini doğrular. İşitilen telaffuz, doğallık ve dramatik ton için değerlendirme dinleme panelinde yapılır.

### Yerel ölçümler

Fedora 45 x86-64, AMD Ryzen 9 8945HS, 14 GiB işletim sistemine görünür RAM, RTX 4060 Laptop 8.188 MiB, NVIDIA 620.70.06. Kurulu CPython 3.12.16, uv 0.13.7 ve FFmpeg 9.0.2 kullanıldı. Seslen 0.3.16, ONNX Runtime 1.32.0, NumPy 2.5.5, turkce-vurgu 0.1.9 ve turkce-normalize 0.1.11 ile çalıştı. Pocket Turkish 0.1.0, Pocket TTS 3.3.0 ve PyTorch 2.12.1 kullanır. Her ortamın tam paket listesi yerelde `.local/*-versions.txt` dosyalarına kaydedilir.

| Model ve çalışma biçimi | Model boyutu | Yükleme | Tepe süreç RAM’i | Örneklenen tepe süreç VRAM’i | Üretim toplam / medyan | Toplam WAV / gerçek zaman oranı |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| Seslen CPU, 4 iş parçacığı | 325,74 MB | 0,81 sn | 517 MiB | Ayrılmadı | 20,69 / 0,595 sn | 78,55 sn / 0,263 |
| Seslen CUDA, 4 CPU iş parçacığı | 325,74 MB | 4,98 sn | 1.684 MiB | 922 MiB | 10,04 / 0,161 sn | 78,55 sn / 0,128 |
| Pocket CPU, 1 iş parçacığı | 438,34 MB + 1,11 MB ses referansı | 21,79 sn | 1.207 MiB | Ayrılmadı | 40,52 / 0,854 sn | 98,66 sn / 0,411 |
| Pocket CUDA, 1 CPU iş parçacığı | 438,34 MB + 1,11 MB ses referansı | 8,14 sn | 1.603 MiB | 818 MiB | 8,95 / 0,196 sn | 98,42 sn / 0,091 |

Yükleme süresine Python paketlerinin ilk içe aktarımı dâhil. Üretim süresi WAV yazma ve eşitleme işlemlerini dışarıda bırakır. RAM, Linux süreç RSS tepesidir. VRAM, yükleme ve her üretim sonrası `nvidia-smi` ile örneklenen süreç belleğidir ve CUDA bağlamını içerir. Gerçek zaman oranı toplam üretim süresinin WAV süresine bölümüdür. Replik bazındaki ölçümler panel klasöründe ilgili modelin `metrics.json` dosyasındadır.

Seslen CUDA ilk replikte 4,263 sn, sonraki repliklerde 0,047–1,456 sn sürdü. ONNX Runtime iki ağda CUDA sağlayıcısını bağladı ve ağlar arası veri kopyalama düğümleri için uyarı verdi. Pocket CUDA’da PyTorch model tepesinde 605 MiB etkin bellek ayırdı ve 678 MiB önbelleğe aldı.

### Lisanslar

| Model | Yazılım | Ağırlıklar ve sesler |
| --- | --- | --- |
| Seslen TTS · Mehmet Veysel Delibaş | MIT | Ağırlıklar ve hazır sesler CC BY-SA 4.0. Yayıncı, dinleyiciye kaydın yapay zekâ ürünü olduğunun bildirilmesini ister. Gerçek kişiyi taklit, dolandırıcılık ve dezenformasyon yasaktır. |
| Pocket TTS Turkish · Khaled Moawad, Ammar Rashed ve Ekrem Çetinkaya | Türkçe Python paketi Apache-2.0 | Ağırlıklar CC BY 4.0. Temel Kyutai Pocket TTS ağırlıkları da CC BY 4.0. Model kartı, gerçek kişi sesi klonlama için açık rıza ister. Bu seçmelerde hazır sentetik profiller kullanıldı. |

CC BY ve CC BY-SA ticari kullanıma izin verir. Lisanslı materyal paylaşıldığında üretici atfı, lisans bağlantısı ve değişiklik kaydı gerekir. CC BY-SA, lisanslı materyalin dağıtılan uyarlamalarına aynı veya uyumlu lisans şartını ekler. Seçilen WAV’lar ileride yayımlanacaksa koşullar, ağırlıkların lisansından ses çıktısına otomatik sonuç çıkarılmadan ilgili kullanım ve dağıtım için teyit edilmeli. [Seslen kodu ve kullanım şartları](https://github.com/seslen-tr/seslen-tts#lisans-ve-kullanım-koşulları) · [Seslen model dosyaları](https://huggingface.co/seslen-tr/seslen-tts/tree/main) · [Pocket model kartı](https://huggingface.co/wite-tech/pocket-tts-turkish) · [Pocket paket lisansı](https://pypi.org/project/pocket-tts-turkish/) · [CC BY-SA 4.0](https://creativecommons.org/licenses/by-sa/4.0/) · [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/)

### Kontroller, sorunlar ve sonraki adım

- `UV_OFFLINE=1 bash setup.sh all`, `UV_OFFLINE=1 bash setup.sh seslen-cuda` ve `UV_OFFLINE=1 bash setup.sh pocket-cuda` önbellekten tamamlandı. İki CPU ortamı ve Pocket CUDA ortamı `uv pip check` doğrulamasından geçti. Seslen CUDA’da CPU ORT dağıtımının yerini aynı Python içe aktarımını sağlayan GPU ORT dağıtımı aldı. Başarılı 31 WAV üretimi çalışma zamanı doğrulamasıdır.
- `bash -n setup.sh`, `python3 -m py_compile generate.py panel.py`, `python3 -m json.tool dialogue.json` ve `git diff --check` geçti.
- Zen yerel dosya modunda her panelde 138 WAV’ın meta verisini açtı. Karakter ve model filtreleri, Pocket komutan filtresindeki boş durum ve her modelden bir sesin oynatımının ilerlemesi doğrulandı.
- Orijinal ve eşitlenmiş dosyalar 24 kHz, mono, 16 bit PCM. CPU kopyaları −20,43 ile −19,95 LUFS, CUDA kopyaları −21,04 ile −19,76 LUFS arasında. En yüksek ölçülen tepe −1,50 dBTP. Tepe sınırı CPU’da üç, CUDA’da yedi kayıtta hedef kazancı kısıtladı.
- İlk FFmpeg ölçümünde JSON alan adından sonra gelen boşluk ayrıştırmayı durdurdu. Ayrıştırıcı düzeltildi ve iki model yeni bir çıktı klasörüne baştan üretildi. İlk denemedeki dışa aktarımlar kendi klasöründe kaldı.
- Kısıtlı çalışma ortamı NVIDIA aygıtlarını göstermedi. Ana oturumda `nvidia-smi` sürücü ve kart erişimini doğruladı. PyTorch CUDA’nın ilk kurulumunda `pypi.nvidia.com` üzerindeki NVTX indirmesi zaman aşımına uğradı. Kurulum yolu, resmî PyTorch tekerini doğrudan ve CUDA bağımlılıklarını PyPI üzerinden alacak biçimde değiştirildi.
- Sonraki adım kullanıcının karakter profillerini ve ad telaffuzlarını dinleyerek seçmesi. Depo değişiklikleri ses seçmesi araçları ve bu raporla sınırlı.

Yerel commit kimliği [commit.txt](../../crates/asset_pipeline/voice_lab/.local/commit.txt) dosyasında kaydedilir. Git geçmişinden `git log -1 --format=%H -- crates/asset_pipeline/voice_lab` ile alınabilir.
