#!/usr/bin/env bash
# Cross-compile the player and the FFmpeg bridge together. Only these outputs enter the image.
set -euo pipefail
out=$(realpath -m "$1")
prefix=$(realpath "$2")
export REBORN_BUILD_ID=${3:?expected source commit}
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_LINKER=arm-linux-gnueabihf-gcc
export CC_armv7_unknown_linux_gnueabihf=arm-linux-gnueabihf-gcc AR_armv7_unknown_linux_gnueabihf=arm-linux-gnueabihf-ar
export CFLAGS_armv7_unknown_linux_gnueabihf='-mtune=cortex-a7 -mfpu=neon-vfpv4 -mfloat-abi=hard'
export CARGO_TARGET_ARMV7_UNKNOWN_LINUX_GNUEABIHF_RUSTFLAGS='-C target-cpu=cortex-a7 -C link-arg=-Wl,-z,relro,-z,now'
export PKG_CONFIG_ALLOW_CROSS=1 PKG_CONFIG_LIBDIR="$prefix/lib/pkgconfig:/usr/lib/arm-linux-gnueabihf/pkgconfig:/usr/share/pkgconfig"
mkdir -p "$out"
cargo build --locked --offline --release --target armv7-unknown-linux-gnueabihf --bin reborn --bin rebornctl \
    --message-format=json-render-diagnostics > "$out/cargo.jsonl"
python3 - "$out" <<'PY'
import json, shutil, sys
from pathlib import Path
out = Path(sys.argv[1])
for line in (out / "cargo.jsonl").read_text().splitlines():
    record = json.loads(line)
    if record["reason"] == "build-script-executed" and "/crates/reborn-media#" in record["package_id"]:
        shutil.copy2(Path(record["out_dir"]) / "libreborn_media.so", out)
    if record["reason"] == "compiler-artifact" and record.get("executable"):
        shutil.copy2(record["executable"], out)
PY
for binary in reborn rebornctl libreborn_media.so; do
    arm-linux-gnueabihf-strip --strip-unneeded "$out/$binary"
    readelf -h "$out/$binary" | grep 'hard-float ABI'
done
