#!/usr/bin/env bash
# Start from the official clean system. Work only on a loop-mounted copy in a private directory.
set -euo pipefail
tools=$(cd "$(dirname "$0")" && pwd)
base=$(realpath "$1")
player=$(realpath "$2")
out=$(realpath "$3")
revision=${4:?expected source commit}
[[ $revision =~ ^[0-9a-f]{40}$ ]]
archive=Y2Linux-1.0.0-beta.9.3.44-first-install.zip
(cd "$base" && grep -F "  $archive" "$tools/inputs.sha256" | sha256sum -c -)
work=$(mktemp -d)
root="$work/root"
mkdir "$root"
cleanup() {
    if mountpoint -q "$root/tmp"; then sudo umount "$root/tmp"; fi
    if mountpoint -q "$root"; then sudo umount "$root"; fi
    rm -rf "$work"
}
trap cleanup EXIT
cd "$work"
scatter=MT6582_preserve_data_scatter.txt
for file in BOOTIMG.img Y2ROOT.img "$scatter"; do
    unzip -p "$base/$archive" "${archive%.zip}/$file" > "$file"
done
python3 - "$scatter" <<'PY'
import re, sys
from pathlib import Path
text = Path(sys.argv[1]).read_text()
selected = []
for block in text.split("- partition_index:")[1:]:
    fields = dict(re.findall(r"^\s*(\w+):\s*(\S+)", block, re.M))
    if fields["is_download"] == "true":
        selected.append((fields["partition_name"], fields["file_name"]))
if selected != [("BOOTIMG", "BOOTIMG.img"), ("ANDROID", "Y2ROOT.img")]:
    raise SystemExit(f"unexpected partition selection: {selected}")
PY
sudo mount -o loop,rw Y2ROOT.img "$root"
sudo mount -t tmpfs tmpfs "$root/tmp"
sudo install -m 0755 "$(command -v qemu-arm-static)" "$root/tmp/"
sudo unzip -q "$out/y2k-theme.zip" -d "$root/tmp/stock-skins"
sudo mount -o remount,ro "$root"
sudo python3 "$tools/check-player.py" "$root" y2k
sudo mount -o remount,rw "$root"
sudo install -m 0755 "$player/reborn" "$player/rebornctl" "$root/usr/bin/"
sudo install -m 0755 "$player/libreborn_media.so" "$root/usr/lib/reborn/"
sudo unzip -oq "$out/classic-firmware.zip" -d "$root/usr/share/reborn/skins"
# Upstream's app credentials belong to its distribution. A fork uses its own Last.fm registration.
sudo rm -f "$root/usr/share/reborn/lastfm-api.json"
sudo python3 - "$root/etc/y2linux/versions.json" "$revision" <<'PY'
import json, sys
from pathlib import Path
path = Path(sys.argv[1])
versions = json.loads(path.read_text())
if versions["reborn_source_commit"] != "1448fc72fffb9faee2a69d33672ab8e5f293ea8a":
    raise SystemExit("unexpected Reborn base revision")
versions["reborn_source_commit"] = sys.argv[2]
path.write_text(json.dumps(versions, indent=2) + "\n")
PY
sudo mount -o remount,ro "$root"
sudo python3 "$tools/check-player.py" "$root" classic "$revision"
sudo umount "$root/tmp"
sudo umount "$root"
e2fsck -fn Y2ROOT.img
cp "$tools/INSTALL.txt" INSTALL.txt
echo "y2k source commit: $revision" >> INSTALL.txt
mkdir licenses
for file in source-notice.md kernel-COPYING Buildroot-COPYING; do
    unzip -p "$base/$archive" "${archive%.zip}/metadata/$file" > "licenses/$file"
done
sha256sum BOOTIMG.img Y2ROOT.img "$scatter" INSTALL.txt licenses/* > SHA256SUMS
zip -q -4 y2k-preserve-data.zip BOOTIMG.img Y2ROOT.img "$scatter" INSTALL.txt SHA256SUMS licenses/*
unzip -tq y2k-preserve-data.zip
mv y2k-preserve-data.zip "$out/"
(cd "$out" && sha256sum y2k-theme.zip y2k-preserve-data.zip > SHA256SUMS)
