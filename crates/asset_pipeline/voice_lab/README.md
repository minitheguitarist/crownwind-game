# Crownwind Türkçe ses seçmeleri

Hazır [CUDA karşılaştırma panelini](.local/runs/cuda-2026-11-24/index.html) tarayıcıda açın. Filtrelerden karakter ve model seçilebilir. Her repliğin altında ses profilleri, gerçek model ayarları ve iki WAV sürümü yan yana görünür. İlk üretimdeki kayıtlar [CPU panelinde](.local/runs/comparison-2026-11-24/index.html) duruyor.

## Yerel kurulum

Fedora x86-64 için `uv`, kurulu CPython 3.12, `curl` ve `ffmpeg` kullanılır. İlk kurulum, Python paketleri ve sabit model revizyonları için internet bağlantısı ister. Üretim, model ağırlıklarını doğrudan yerel klasörlerden yükler. Sanal ortamlar, önbellekler, model dosyaları ve üretilen sesler bu klasörün altındaki `.local/` içinde tutulur. Bu dizin Git dışında kalır.

Kurulumu depo kökünden başlatın.

```bash
cd crates/asset_pipeline/voice_lab
bash setup.sh all
```

CPU üzerinde yeni bir kayıt oturumu açmak için şunları çalıştırın.

```bash
run=.local/runs/cpu-yeni
.local/seslen/bin/python generate.py seslen "$run"
.local/pocket/bin/python generate.py pocket "$run"
python3 panel.py "$run"
xdg-open "$run/index.html"
```

## NVIDIA RTX üzerinde üretim

CUDA ortamları aynı ağırlıkları kullanır. Linux x86-64 için CUDA 13 uyumlu NVIDIA sürücüsü gerekir. Pocket, PyTorch CUDA ile çalışır. Seslen’in resmî kurucusu CPU sağlayıcısını sabitler. Buradaki CUDA seçeneği, Seslen’in iki ONNX oturumuna ONNX Runtime’ın CUDA sağlayıcısını bağlar. ONNX Runtime, CUDA’da karşılığı olmayan düğümleri CPU’da çalıştırabilir. Seslen CUDA ortamına yalnızca GPU ORT dağıtımı kurulur. Seslen’in paket meta verisi CPU dağıtımını adla istediği için `uv pip check` bu ortamda o dağıtımı eksik raporlayabilir.

```bash
bash setup.sh pocket-cuda
bash setup.sh seslen-cuda
run=.local/runs/cuda-yeni
.local/pocket-cuda/bin/python generate.py pocket "$run" --device cuda
.local/seslen-cuda/bin/python generate.py seslen "$run" --device cuda
python3 panel.py "$run"
xdg-open "$run/index.html"
```

Her üretim mevcut model klasörünün üzerine yazmayı reddeder. Yeni bir deneme için farklı bir oturum adı kullanın.

## Replikler ve WAV dosyaları

`dialogue.json` replikleri, ses profillerini, oyunculuk hedeflerini ve modellerin desteklediği tonları içerir. Duygu etiketleri oyunculuk hedefinin en yakın erişilebilir karşılığı olarak seçildi. Örneğin Elara’nın korkuyla direndiği replikte Seslen `kizgin`, Pocket `kızgın` kullanır. Kael’in “Dayan Elara” repliği Pocket’ta etiketsiz üretilir. Kael ve Elara adları her başrol sesiyle özgün ve heceli yazımla aynı soru içinde denenir. Pocket için komutan profili seçilmediği için bu rol Seslen’deki `serdar` ile dinlenebilir.

WAV yolu `model/karakter/ses_profili/duygu/replik.original.wav` biçimindedir. Paketlerin orijinal WAV dışa aktarımı 24 kHz, tek kanallı, 16 bit PCM’dir. Seslen’in `wav_yaz` işlevi kendi tepe ölçeklemesini uygular. `*.esitlenmis.wav` kopyalarında yalnızca sabit kazanç uygulanır. Hedef −20 LUFS, tepe sınırı −1,5 dBTP’dir. Tepe sınırı kazancı kısıtlarsa panel ölçülen LUFS değerini gösterir. Orijinal ve eşitlenmiş kopyanın örnek sayısı aynıdır.

Her model klasöründeki `metrics.json`, replik başına üretim ve WAV sürelerini, dBTP, LUFS ve kazancı içerir. Model yükleme ve süreç RAM tepesi ayrı kaydedilir. CUDA’da işlem VRAM’i yükleme ve her replik sonrası `nvidia-smi` ile örneklenir. Pocket ayrıca PyTorch bellek ayırıcısının tepe değerlerini kaydeder.

Lisanslar ve bu makinedeki doğrulama sonuçları [Codex raporunda](../../../docs/reports/codex-first-shift.md#türkçe-ses-seçmeleri--24-kasım-2026) yer alır.
