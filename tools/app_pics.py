"""Get the pictures in images/ ready for the app.

Usage: python3 tools/app_pics.py   (needs Pillow; run it after changing anything in images/, GitHub does it by itself)
Small versions of the type icons, badges, trainers and items go to app/public/img, and the creature pictures to app/public/pics and app/public/shiny. src/pictures.json says which ones there are.

images/creatures and images/shiny: the first number in the name is the Pokédex number (1 to 1025)
images/types: the name of the type. images/badges, trainers, items: by name; "Boulder Badge.png" and "boulder.png" both work
images/other: only trainer.png is used so far
If two files are for the same thing, a newly added PNG or JPG beats an existing WebP.
"""
import hashlib
import json
import re
import shutil
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
EXTS = {".png", ".jpg", ".jpeg", ".webp"}
TYPES = ("normal fire water electric grass ice fighting poison ground flying psychic bug rock ghost dragon "
         "dark steel fairy stellar").split()
CREATURE_PX = 384

APP = ROOT / "app"
SIZES = {"types": 96, "badges": 150, "trainers": 300, "items": 150}


def pick(folder: Path, key):
    """One file per key; PNG/JPG beats WebP. Returns ({key: path}, [files that match nothing])."""
    chosen, unknown = {}, []
    for f in sorted(folder.iterdir()):
        if f.name.startswith(".") or f.name.lower() == "readme.md" or f.is_dir():
            continue
        k = key(f) if f.suffix.lower() in EXTS else None
        if k is None:
            unknown.append(f.name)
        elif k not in chosen or (chosen[k].suffix.lower() == ".webp" and f.suffix.lower() != ".webp"):
            chosen[k] = f
    return chosen, unknown


def dex_number(f: Path):
    m = re.search(r"\d{1,4}", f.name)
    return int(m.group()) if m and 1 <= int(m.group()) <= 1025 else None


def type_name(f: Path):
    return f.stem.lower() if f.stem.lower() in TYPES else None


def plain_name(f: Path):
    """The same as `key` in app/src/lib/pics.ts: 'Lt. Surge' -> 'ltsurge', 'Boulder Badge' -> 'boulder'."""
    return re.sub(r"[^a-z0-9]", "", f.stem.lower().replace("é", "e").replace("e\u0301", "e").replace("badge", "")) or None


def shrink(im: Image.Image, px: int) -> Image.Image:
    im = im.convert("RGBA")
    box = im.getchannel("A").point(lambda a: 255 if a > 8 else 0).getbbox()
    if box:
        im = im.crop(box)
    s = px / max(im.size)
    return im.resize((max(1, round(im.width * s)), max(1, round(im.height * s))), Image.LANCZOS) if s < 1 else im


have = {}
shutil.rmtree(APP / "public/img", ignore_errors=True)
for kind, px in SIZES.items():
    src, out = ROOT / "images" / kind, APP / "public/img" / kind
    out.mkdir(parents=True)
    found = pick(src, type_name if kind == "types" else plain_name)[0] if src.is_dir() else {}
    for name, f in found.items():
        shrink(Image.open(f), px).save(out / f"{name}.webp", "WEBP", quality=88, method=4)
    have[kind] = sorted(found)
trainer = [f for f in sorted((ROOT / "images/other").glob("*")) if f.stem.lower() == "trainer"]
if trainer:
    shrink(Image.open(trainer[0]), 200).save(APP / "public/img/trainer.webp", "WEBP", quality=88)
have["trainer"] = bool(trainer)

# Four letters per creature that change when its picture does, so phones fetch the new one
for kind, folder in (("creatures", "pics"), ("shiny", "shiny")):
    out = APP / "public" / folder
    out.mkdir(parents=True, exist_ok=True)
    marks = ["0000"] * 1025
    for n, f in pick(ROOT / "images" / kind, dex_number)[0].items():
        mark = hashlib.sha256(f.read_bytes()).hexdigest()[:4]
        marks[n - 1] = mark
        dst = out / f"{n:04d}.webp"
        if f.suffix.lower() == ".webp" and max(Image.open(f).size) <= CREATURE_PX:
            shutil.copyfile(f, dst)
        else:
            shrink(Image.open(f), CREATURE_PX).save(dst, "WEBP", quality=88, method=4)
    have[folder] = "".join(marks)

(APP / "src/pictures.json").write_text(json.dumps(have, separators=(",", ":")) + "\n")
print({k: len(v) if isinstance(v, list) else (len(v) // 4 if isinstance(v, str) else v) for k, v in have.items()})
