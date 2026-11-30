#!/usr/bin/env python3
"""Install the system Helvetica faces into Classic for a personal player build."""
import argparse
from pathlib import Path
from tempfile import TemporaryDirectory

from fontTools.ttLib import TTCollection

FONTS = Path(__file__).resolve().parents[2] / "skins/classic/fonts"
SYSTEM_FONT = Path("/System/Library/Fonts/Helvetica.ttc")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("collection", nargs="?", type=Path, default=SYSTEM_FONT)
    args = parser.parse_args()
    if not args.collection.is_file():
        parser.error(f"Helvetica collection not found at {args.collection}")
    with TTCollection(args.collection) as collection, TemporaryDirectory(dir=FONTS) as temp:
        faces = {font["name"].getDebugName(6): font for font in collection.fonts}
        names = ("Helvetica", "Helvetica-Bold")
        for name in names:
            if name not in faces:
                parser.error(f"{args.collection} is missing the {name} face")
            faces[name].recalcTimestamp = False
            faces[name].save(Path(temp) / f"{name}.ttf")
        for name in names:
            output = FONTS / f"{name}.ttf"
            (Path(temp) / output.name).replace(output)
            print(output)


if __name__ == "__main__":
    main()
