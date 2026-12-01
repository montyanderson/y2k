#!/usr/bin/env bash
set -euo pipefail
tools=$(cd "$(dirname "$0")" && pwd)
mkdir -p "$1"
cd "$1"
urls=(
    https://www.x.org/releases/individual/font/font-adobe-100dpi-1.0.4.tar.xz
    https://github.com/kreativekorp/bitsnpicas/releases/download/v2.2.2/BitsNPicas.jar
    https://ffmpeg.org/releases/ffmpeg-9.0.2.tar.xz
    https://github.com/SchulzCode/Y2Linux/releases/download/baseline-296/Y2Linux-1.0.0-beta.9.3.44-first-install.zip
)
for url in "${urls[@]}"; do
    curl --fail --location --retry 3 --output "${url##*/}" "$url"
done
sha256sum --check "$tools/inputs.sha256"
