"""Get the pictures in images/ and the sounds ready for the iPhone app.

Usage: python3 tools/app_pics.py   (needs Pillow; run it after changing anything in images/, GitHub does it by itself)
Small versions of the type icons, badges, trainers and items go to app/public/img, the sounds to app/public/sounds, and the
creature pictures to app/public/pics and app/public/shiny. src/pictures.json says which ones there are.
"""
import hashlib
import json
import shutil

from PIL import Image

from sync_images import CREATURE_PX, ROOT, dex_number, pick, plain_name, shrink, type_name

APP = ROOT / "app"
SIZES = {"types": 96, "badges": 150, "trainers": 300, "items": 150}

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

shutil.copytree(ROOT / "godot/sounds", APP / "public/sounds", dirs_exist_ok=True, ignore=shutil.ignore_patterns("*.import"))
(APP / "src/pictures.json").write_text(json.dumps(have, separators=(",", ":")) + "\n")
print({k: len(v) if isinstance(v, list) else (len(v) // 4 if isinstance(v, str) else v) for k, v in have.items()})
