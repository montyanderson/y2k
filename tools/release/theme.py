#!/usr/bin/env python3
"""Build y2k for both skin engines from the same layout and public font sources."""
import argparse
import copy
import json
from pathlib import Path
import shutil
import subprocess
import tarfile
import tempfile
from zipfile import ZIP_DEFLATED, ZipFile

ROOT = Path(__file__).resolve().parents[2]
CLASSIC = ROOT / "skins/classic"
FONTS = "font-adobe-100dpi-1.0.4"


def stock_nodes(nodes):
    for node in nodes:
        if node.get("text") == "{row_duration}":
            continue
        if "lines" in node:
            node["lines"] = min(node["lines"], 6)
        for key in ("row", "focused", "elements"):
            if key in node:
                node[key] = list(stock_nodes(node[key]))
        yield node


def stock_manifest(manifest):
    stock = copy.deepcopy(manifest)
    screens = stock["screens"]
    # The stock Storage screen owns the usage charts as well as its actions.
    screens["storage"] = screens.pop("storage_usage")
    del screens["utility"], screens["scrub"]
    for group in (stock["parts"], screens):
        for name, nodes in group.items():
            group[name] = list(stock_nodes(nodes))
    return stock


def write_skin_zip(folder, name, manifest, destination):
    with ZipFile(destination, "w", ZIP_DEFLATED) as archive:
        archive.writestr(f"{name}/skin.json", json.dumps(manifest, ensure_ascii=False, indent=1) + "\n")
        for path in sorted(folder.rglob("*")):
            if path.is_file():
                archive.write(path, Path(name) / path.relative_to(folder))


def build(inputs, output):
    manifest = json.loads((CLASSIC / "skin.json").read_text())
    with tempfile.TemporaryDirectory() as tmp:
        work = Path(tmp)
        skin = work / "y2k"
        fonts = skin / "fonts"
        fonts.mkdir(parents=True)
        shutil.copyfile(ROOT / "LICENSE", skin / "LICENSE.txt")
        shutil.copytree(CLASSIC / "images", skin / "images")
        with tarfile.open(inputs / f"{FONTS}.tar.xz") as archive:
            notice = archive.extractfile(f"{FONTS}/COPYING").read().decode("ascii")
            font_notices = []
            for face, source in (("Regular", "helvR24"), ("Bold", "helvB24")):
                bdf = work / f"{source}.bdf"
                bdf.write_bytes(archive.extractfile(f"{FONTS}/{source}.bdf").read())
                for line in bdf.read_text(encoding="latin-1").splitlines():
                    if line.startswith(("COPYRIGHT ", "NOTICE ")):
                        font_notices.append(line.partition('"')[2].rstrip('"').strip())
                subprocess.run(["java", "-Djava.awt.headless=true", "-jar", inputs / "BitsNPicas.jar",
                                "convertbitmap", "-f", "ttf", "-o", fonts / f"X11-{face}.ttf", bdf],
                               check=True)
            (fonts / "LICENSE-X11.txt").write_text(notice + "\n" + "\n".join(dict.fromkeys(font_notices)) + "\n")
        for font in manifest["fonts"].values():
            preferred = font.pop("preferred_file")
            font["file"] = "fonts/X11-Bold.ttf" if preferred.endswith("-Bold.ttf") else "fonts/X11-Regular.ttf"
        # The firmware has the y2k engine and can use all the layouts.
        output.mkdir(parents=True, exist_ok=True)
        write_skin_zip(skin, "classic", manifest, output / "classic-firmware.zip")
        write_skin_zip(skin, skin.name, stock_manifest(manifest), output / "y2k-theme.zip")


if __name__ == "__main__":
    args = argparse.ArgumentParser(description=__doc__)
    args.add_argument("inputs", type=Path, help="directory containing the verified release inputs")
    args.add_argument("output", type=Path)
    opts = args.parse_args()
    build(opts.inputs.resolve(), opts.output)
