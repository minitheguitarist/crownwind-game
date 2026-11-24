#!/usr/bin/env bash
set -euo pipefail
cd -- "$(dirname -- "${BASH_SOURCE[0]}")"

export UV_CACHE_DIR="$PWD/.local/cache/uv"
export UV_PYTHON_DOWNLOADS=never
export UV_NO_PROGRESS=1

prepare() {
    local model=$1
    if [[ ! -x ".local/$model/bin/python" ]]; then
        uv venv --python 3.12 ".local/$model"
    fi
}

download() {
    local base=$1 dest=$2
    shift 2
    local file
    for file in "$@"; do
        if [[ ! -s "$dest/$file" ]]; then
            mkdir -p -- "$(dirname -- "$dest/$file")"
            curl --disable --fail --location --silent --show-error --retry 3 --max-time 240 \
                "$base/$file" -o "$dest/$file.part"
            mv -- "$dest/$file.part" "$dest/$file"
        fi
    done
}

seslen() {
    local environment=$1
    prepare "$environment"
    local python=".local/$environment/bin/python"
    if [[ "$environment" == seslen-cuda ]]; then
        uv pip install --python "$python" --index-url https://pypi.org/simple \
            --no-deps 'seslen-tts==0.3.16'
        uv pip install --python "$python" --index-url https://pypi.org/simple \
            'onnxruntime-gpu[cuda,cudnn]==1.32.0' 'numpy==2.5.5' \
            'huggingface-hub==2.4.0' 'turkce-vurgu[tam]==0.1.9'
    else
        uv pip install --python "$python" --index-url https://pypi.org/simple 'seslen-tts==0.3.16'
    fi
    download https://huggingface.co/seslen-tr/seslen-tts/resolve/1fcd8654817378f99ebcb79ca79e6187ea06404f \
        .local/models/seslen metin.onnx ses.onnx stiller.npz sesler.json semboller.json
    uv pip freeze --python "$python" > ".local/$environment-versions.txt"
}

pocket() {
    local environment=$1 variant=$2
    prepare "$environment"
    local python=".local/$environment/bin/python"
    if [[ "$variant" == cu130 ]]; then
        uv pip install --python "$python" --index-url https://pypi.org/simple \
            'https://download.pytorch.org/whl/cu130/torch-2.12.1%2Bcu130-cp312-cp312-manylinux_2_28_x86_64.whl' \
            'pocket-tts-turkish==0.1.0' 'pocket-tts==3.3.0'
    else
        uv pip install --python "$python" --index-url https://download.pytorch.org/whl/cpu 'torch==2.12.1+cpu'
        uv pip install --python "$python" --index-url https://pypi.org/simple \
            'pocket-tts-turkish==0.1.0' 'pocket-tts==3.3.0'
    fi
    download https://huggingface.co/wite-tech/pocket-tts-turkish/resolve/fcbd37c74dc127be846face0ff36062e9a939f7b \
        .local/models/pocket config.yaml model.safetensors tokenizer.model \
        voices/male_1.wav voices/male_2.wav voices/male_3.wav voices/female_2.wav voices/female_3.wav
    uv pip freeze --python "$python" > ".local/$environment-versions.txt"
}

case "${1:-all}" in
    all) seslen seslen; pocket pocket cpu ;;
    seslen) seslen seslen ;;
    seslen-cuda) seslen seslen-cuda ;;
    pocket) pocket pocket cpu ;;
    pocket-cuda) pocket pocket-cuda cu130 ;;
    *) printf 'Kullanım: bash setup.sh [all|seslen|pocket|seslen-cuda|pocket-cuda]\n' >&2; exit 2 ;;
esac
