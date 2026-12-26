"""Copy the pictures in images/ into the Godot project, resized for the game.

Usage: python3 tools/sync_images.py   (needs Pillow: pip install pillow)
Run it after changing anything in images/, before opening or exporting the Godot project.
The website and phone builds on GitHub run it by themselves.

images/creatures  -> godot/pics/0001.webp ...   first number in the name = Pokédex number (1 to 1025)
images/shiny      -> godot/shiny/0001.webp ...  the same, for shiny creatures
images/types      -> godot/types/fire.png ...   file name = type name
images/badges     -> godot/badges/boulder.png   optional: "Boulder Badge.png" and "boulder.png" both work
images/trainers   -> godot/trainers/brock.png   optional: gym leaders, Elite Four members and Champions by name
images/items      -> godot/items/lifeorb.png    optional: held items, key items and berries by name
images/other      -> godot/other/trainer.png    only trainer.png is used so far

If two files are for the same creature or type, a newly added PNG/JPG beats an existing WebP,
so dropping 25.png next to 0025.webp is enough to replace it.
"""
import re
import shutil
import sys
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
EXTS = {".png", ".jpg", ".jpeg", ".webp"}
TYPES = ("normal fire water electric grass ice fighting poison ground flying psychic bug rock ghost dragon "
         "dark steel fairy stellar").split()
CREATURE_PX = 384
TYPE_PX = 256


def fresh(folder: Path, pattern: str) -> Path:
    folder.mkdir(parents=True, exist_ok=True)
    for f in folder.glob(pattern):
        f.unlink()
    return folder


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
    """Same as Badge.file_key in godot/scripts/badge.gd: 'Lt. Surge' -> 'ltsurge', 'Boulder Badge' -> 'boulder'."""
    return re.sub(r"[^a-z0-9]", "", f.stem.lower().replace("é", "e").replace("e\u0301", "e").replace("badge", "")) or None


def shrink(im: Image.Image, px: int) -> Image.Image:
    im = im.convert("RGBA")
    box = im.getchannel("A").point(lambda a: 255 if a > 8 else 0).getbbox()
    if box:
        im = im.crop(box)
    s = px / max(im.size)
    return im.resize((max(1, round(im.width * s)), max(1, round(im.height * s))), Image.LANCZOS) if s < 1 else im


def main() -> int:
    creatures, odd1 = pick(ROOT / "images/creatures", dex_number)
    shinies, odd4 = pick(ROOT / "images/shiny", dex_number)
    for found, folder in ((creatures, "godot/pics"), (shinies, "godot/shiny")):
        out = fresh(ROOT / folder, "*.webp")
        for n, f in found.items():
            dst = out / f"{n:04d}.webp"
            if f.suffix.lower() == ".webp" and max(Image.open(f).size) <= CREATURE_PX:
                shutil.copyfile(f, dst)  # already the right size: keep it exactly
            else:
                shrink(Image.open(f), CREATURE_PX).save(dst, "WEBP", quality=88, method=4)
    types, odd2 = pick(ROOT / "images/types", type_name)
    out = fresh(ROOT / "godot/types", "*.png")
    for name, f in types.items():
        shrink(Image.open(f), TYPE_PX).save(out / f"{name}.png")
    odd3 = []
    for kind in ("badges", "trainers", "items"):
        src = ROOT / "images" / kind
        found, odd = pick(src, plain_name) if src.is_dir() else ({}, [])
        odd3 += odd
        out = fresh(ROOT / "godot" / kind, "*.png")
        for name, f in found.items():
            shrink(Image.open(f), CREATURE_PX if kind == "trainers" else TYPE_PX).save(out / f"{name}.png")
    # Optional picture for the Trainer, the first hero
    out = fresh(ROOT / "godot/other", "*.png")
    for f in sorted((ROOT / "images/other").glob("*")):
        if f.stem.lower() == "trainer" and f.suffix.lower() in EXTS:
            shrink(Image.open(f), TYPE_PX).save(out / "trainer.png")
    print(f"{len(creatures)} creatures, {len(shinies)} shinies and {len(types)} types copied into the game")
    for name in odd1 + odd2 + odd3 + odd4:
        print(f"skipped (name not recognised): {name}")
    return 0 if creatures and types else 1


if __name__ == "__main__":
    sys.exit(main())
