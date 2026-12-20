"""Render a self-contained local HTML audition panel for a generation run."""
import argparse
from collections import defaultdict
from html import escape
import json
from pathlib import Path
from urllib.parse import quote

from generate import MODEL_LABELS, ROOT, VOICE_LABELS, plan


def player(root, clip, key, label):
    relative_path = clip[key]
    if not (root / relative_path).is_file():
        return f"<p>{label} bekleniyor</p>"
    url = quote(relative_path)
    voice = escape(clip["voice"])
    return (
        f'<label>{label}<audio controls preload="none" '
        f'aria-label="{voice} · {label}" src="{url}"></audio></label>'
    )


def render(root):
    groups = defaultdict(list)
    measurements = {}
    for model in MODEL_LABELS:
        entry = root / model / "metrics.json"
        if entry.is_file():
            data = json.loads(entry.read_text(encoding="utf-8"))
            measurements.update({
                clip["original"]: {**clip, "device": data["device"]}
                for clip in data["clips"]
            })

    for expected in plan():
        clip = measurements.get(expected["original"], expected)
        key = clip["character"], clip["key"], clip["text"], clip["direction"]
        tone = clip["tone"] or "Nötr (etiket yok)"
        if clip["intensity"] is not None:
            tone += f' · yoğunluk {clip["intensity"]:.2f}'
        if "matched_lufs" in clip:
            tone += f' · {clip["matched_lufs"]:.1f} LUFS'
            if clip["peak_limited"]:
                tone += " (tepe sınırı)"
        model = clip["model"]
        device = f' · {clip["device"].upper()}' if "device" in clip else ""
        groups[key].append(
            f'<div class="take" data-model="{model}">'
            f'<h3>{escape(clip["voice"])} <small>{MODEL_LABELS[model]}{device}</small></h3>'
            f'<p>{escape(tone)}</p>'
            f'{player(root, clip, "matched", "Eşitlenmiş")}'
            f'{player(root, clip, "original", "Orijinal")}</div>'
        )

    sections = []
    for (character, _, text, direction), takes in groups.items():
        sections.append(
            f'<section data-character="{character}"><header><p>{VOICE_LABELS[character]}'
            f' · {escape(direction)}</p><h2>{escape(text)}</h2></header>'
            f'<div class="takes">{"".join(takes)}</div></section>'
        )
    template = (ROOT / "panel.html").read_text(encoding="utf-8")
    (root / "index.html").write_text(
        template.replace("<!-- SAMPLES -->", "\n".join(sections)), encoding="utf-8"
    )


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path)
    args = parser.parse_args()
    args.output.mkdir(parents=True, exist_ok=True)
    render(args.output)
