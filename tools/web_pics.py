"""Copy creature pictures next to the web build, named by Pokédex number, with a manifest.

Usage: python3 tools/web_pics.py godot/pics export/web/pics   (and the same for godot/shiny)
The game (godot/scripts/pics.gd) reads pics/manifest.json and downloads each picture when needed.
Rules match pics.gd: the first number in the name is the Pokédex number (1 to 1025); if two files
share a number, the one named with just the number wins.
"""
import json
import re
import shutil
import sys
from pathlib import Path

EXTS = {".png", ".webp", ".jpg", ".jpeg"}
src, dst = Path(sys.argv[1]), Path(sys.argv[2])
dst.mkdir(parents=True, exist_ok=True)
chosen = {}  # number -> (plain, path)
for f in sorted(src.iterdir()):
    if f.suffix.lower() not in EXTS:
        continue
    m = re.search(r"(\d{1,4})", f.name)
    if not m or not 1 <= int(m.group(1)) <= 1025:
        continue
    n = int(m.group(1))
    plain = re.fullmatch(r"\D*0*\d+\.\w+", f.name) is not None
    if n not in chosen or (plain and not chosen[n][0]):
        chosen[n] = (plain, f)
manifest = {}
for n, (_, f) in sorted(chosen.items()):
    name = f"{n:04d}{f.suffix.lower()}"
    shutil.copyfile(f, dst / name)
    manifest[str(n)] = name
(dst / "manifest.json").write_text(json.dumps(manifest, separators=(",", ":")))
print(f"{len(manifest)} pictures copied to {dst}")
