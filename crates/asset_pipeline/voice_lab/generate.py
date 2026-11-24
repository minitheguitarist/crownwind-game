"""Generate the Crownwind audition set from local, pinned model files."""
import argparse
import importlib.metadata
import json
import math
import os
from pathlib import Path
import re
import resource
import subprocess
import time
import wave

ROOT = Path(__file__).resolve().parent
MODELS = ROOT / ".local/models"
TARGET_LUFS = -20.0
PEAK_LIMIT_DBTP = -1.5
VOICE_LABELS = {
    "kael": "Kael", "elara": "Elara", "anlatici": "Anlatıcı", "komutan": "Muhafız komutanı"
}
MODEL_LABELS = {"seslen": "Seslen TTS", "pocket": "Pocket TTS Turkish"}
MODEL_FILES = {
    "seslen": ("metin.onnx", "ses.onnx", "stiller.npz", "sesler.json", "semboller.json"),
    "pocket": ("config.yaml", "model.safetensors", "tokenizer.model"),
}


def plan():
    data = json.loads((ROOT / "dialogue.json").read_text(encoding="utf-8"))
    for character, line_list in data["dialogue"].items():
        lines = [
            (f"replik-{n:02}", text, direction, seslen, pocket)
            for n, (text, direction, seslen, pocket) in enumerate(line_list, 1)
        ]
        if character in ("kael", "elara"):
            lines.extend(
                (key, text, "Ad telaffuzu · soru", ["merak", 0.5], None)
                for key, text in data["pronunciation"].items()
            )
        for key, text, direction, seslen, pocket in lines:
            for model, voices in data["voices"][character].items():
                tone = seslen[0] if model == "seslen" else pocket
                intensity = seslen[1] if model == "seslen" else None
                for voice in voices:
                    folder = f"{model}/{character}/{voice}/{tone or 'notr'}"
                    yield dict(
                        model=model, character=character, voice=voice, key=key,
                        text=text, direction=direction, tone=tone, intensity=intensity,
                        original=f"{folder}/{key}.original.wav",
                        matched=f"{folder}/{key}.esitlenmis.wav",
                    )


def ffmpeg(*args):
    return subprocess.run(
        ["ffmpeg", "-nostdin", "-hide_banner", *map(str, args)],
        check=True, stdout=subprocess.DEVNULL, stderr=subprocess.PIPE, text=True,
    ).stderr


def loudness(path):
    log = ffmpeg(
        "-i", path, "-af", "apad=whole_dur=0.4,loudnorm=print_format=json",
        "-f", "null", "-",
    )
    result = re.search(r'\{\s*"input_i"\s*:.*?\}', log, re.DOTALL)
    if result is None:
        raise ValueError(f"FFmpeg ses yüksekliği ölçümünü döndürmedi: {path}")
    data = json.loads(result[0])
    integrated, peak = float(data["input_i"]), float(data["input_tp"])
    if not all(map(math.isfinite, (integrated, peak))):
        raise ValueError(f"Ses yüksekliği ölçülemedi: {path}")
    return integrated, peak


def wav_shape(path):
    with wave.open(str(path)) as wav:
        return wav.getnchannels(), wav.getframerate(), wav.getnframes()


def process_vram_mib():
    """Sample this process's VRAM, including the CUDA context, via the driver."""
    try:
        sample = subprocess.run(
            ["nvidia-smi", "--query-compute-apps=pid,used_gpu_memory",
             "--format=csv,noheader,nounits"],
            check=True, capture_output=True, text=True, timeout=2,
        )
    except (OSError, subprocess.SubprocessError):
        return None
    values = []
    for line in sample.stdout.splitlines():
        pid, _, mib = line.partition(",")
        if pid.strip() == str(os.getpid()) and mib.strip().isdecimal():
            values.append(int(mib))
    return sum(values) if values else None


def match_loudness(original, matched):
    before, peak = loudness(original)
    gain = min(TARGET_LUFS - before, PEAK_LIMIT_DBTP - peak)
    ffmpeg(
        "-n", "-i", original, "-af", f"volume={gain:.5f}dB",
        "-c:a", "pcm_s16le", matched,
    )
    after, new_peak = loudness(matched)
    if new_peak > PEAK_LIMIT_DBTP + 0.05:
        raise ValueError(f"Tepe sınırı aşıldı: {matched}")
    if wav_shape(original) != wav_shape(matched):
        raise ValueError(f"Kanal, örnekleme hızı veya süre değişti: {matched}")
    return dict(
        original_lufs=before, matched_lufs=after, matched_dbtp=new_peak,
        gain_db=round(gain, 3), peak_limited=gain < TARGET_LUFS - before,
    )


def load_seslen(directory, threads, device):
    from seslen_tts import Seslen, wav_yaz

    if device == "cuda":
        import onnxruntime as ort

        ort.preload_dlls(directory="")
    model = Seslen(klasor=str(directory), is_parcacigi=threads, denetim=False)
    if device == "cuda":
        # The upstream constructor hard-codes CPU for both graph sessions.
        for session in (model.model.metin, model.model.ses):
            session.set_providers([
                ("CUDAExecutionProvider", {"cudnn_conv_algo_search": "HEURISTIC"}),
                "CPUExecutionProvider",
            ])
            if session.get_providers()[0] != "CUDAExecutionProvider":
                raise RuntimeError("Seslen ONNX oturumuna CUDA sağlayıcısı bağlanamadı.")
            session.disable_fallback()

    def synthesize(clip):
        return model.tum(
            clip["text"], ses=clip["voice"], ton=clip["tone"], yogunluk=clip["intensity"]
        )

    def write(path, samples):
        wav_yaz(str(path), samples)

    return synthesize, write


def load_pocket(directory, threads, device):
    import torch
    from pocket_tts_turkish import TurkishTTS, save_wav

    torch.set_num_threads(threads)
    model = TurkishTTS.from_pretrained(directory, device=device)

    def synthesize(clip):
        return model.generate(clip["text"], voice=clip["voice"], emotion=clip["tone"], seed=42)

    def write(path, samples):
        save_wav(str(path), samples, model.sample_rate)

    return synthesize, write


def run(model_name, output, threads, device):
    os.environ.update(
        HF_HOME=str(ROOT / ".local/cache/hf"), HF_HUB_OFFLINE="1",
        HF_HUB_DISABLE_IMPLICIT_TOKEN="1", SESLEN_TTS_INDIRME="0",
    )
    directory = MODELS / model_name
    clips = [clip for clip in plan() if clip["model"] == model_name]
    model_bytes = sum((directory / name).stat().st_size for name in MODEL_FILES[model_name])
    voice_bytes = (
        sum((directory / "voices" / f"{voice}.wav").stat().st_size
            for voice in {clip["voice"] for clip in clips})
        if model_name == "pocket" else 0
    )
    (output / model_name).mkdir(parents=True)
    start = time.perf_counter()
    pocket_cuda = model_name == "pocket" and device == "cuda"
    if pocket_cuda:
        import torch

        if not torch.cuda.is_available():
            raise RuntimeError("Bu ortamda Pocket için CUDA erişimi yok.")
        torch.cuda.reset_peak_memory_stats()
    if model_name == "seslen":
        synthesize, write = load_seslen(directory, threads, device)
    else:
        synthesize, write = load_pocket(directory, threads, device)
    if pocket_cuda:
        torch.cuda.synchronize()
    load_seconds = time.perf_counter() - start
    vram_samples = [process_vram_mib()] if device == "cuda" else []
    for clip in clips:
        original, matched = (output / clip[k] for k in ("original", "matched"))
        original.parent.mkdir(parents=True, exist_ok=True)
        start = time.perf_counter()
        audio = synthesize(clip)
        if pocket_cuda:
            torch.cuda.synchronize()
        clip["synthesis_seconds"] = round(time.perf_counter() - start, 6)
        if device == "cuda":
            vram_samples.append(process_vram_mib())
        write(original, audio)
        channels, sample_rate, frames = wav_shape(original)
        if (channels, sample_rate) != (1, 24000) or frames <= 0:
            raise ValueError(f"Beklenen çıktı 24 kHz mono PCM: {original}")
        clip["duration_seconds"] = frames / sample_rate
        clip.update(match_loudness(original, matched))
        print(f"{original.relative_to(output)} · {clip['synthesis_seconds']:.3f} sn", flush=True)

    metrics = dict(
        package=importlib.metadata.version(
            "seslen-tts" if model_name == "seslen" else "pocket-tts-turkish"
        ),
        device=device, threads=threads, model_bytes=model_bytes,
        voice_reference_bytes=voice_bytes, load_seconds=round(load_seconds, 6),
        peak_rss_kib=resource.getrusage(resource.RUSAGE_SELF).ru_maxrss, clips=clips,
    )
    if pocket_cuda:
        metrics["gpu"] = torch.cuda.get_device_name()
        metrics["vram_peak_allocated_bytes"] = torch.cuda.max_memory_allocated()
        metrics["vram_peak_reserved_bytes"] = torch.cuda.max_memory_reserved()
    if device == "cuda":
        metrics["vram_peak_sampled_mib"] = max(
            (value for value in vram_samples if value is not None), default=None
        )
    (output / model_name / "metrics.json").write_text(
        json.dumps(metrics, ensure_ascii=False, indent=2) + "\n", encoding="utf-8"
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("model", choices=MODEL_LABELS)
    parser.add_argument("output", type=Path, help="Destination for this audition run")
    parser.add_argument("--threads", type=int)
    parser.add_argument("--device", choices=("cpu", "cuda"), default="cpu")
    args = parser.parse_args()
    threads = args.threads
    if threads is None:
        threads = 4 if args.model == "seslen" else 1
    if threads < 1:
        parser.error("--threads must be positive")
    run(args.model, args.output.resolve(), threads, args.device)
