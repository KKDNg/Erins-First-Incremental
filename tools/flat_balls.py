"""Turn shaded pictures of balls into flat, 2D ones: every part gets one colour, with a dark outline around the ball.

Usage: python3 tools/flat_balls.py <folder with the shaded pictures>   (needs opencv-python; writes to images/items)
"""
import sys
from pathlib import Path

import cv2
import numpy as np

OUT = Path(__file__).resolve().parent.parent / "images/items"
UP = 6
WHITE, DARK = (250, 250, 250), (34, 34, 42)
# For every ball: colours in the shaded picture (RGB), and the one flat colour they become
PARTS = {
    "Poke Ball": [((255, 58, 30), "a"), ((207, 2, 56), "a"), ((255, 130, 70), "a")],
    "Great Ball": [((46, 54, 255), "a"), ((20, 60, 200), "a"), ((255, 61, 43), "b"), ((174, 2, 53), "b")],
    "Ultra Ball": [((254, 231, 56), "b"), ((231, 183, 80), "b"), ((40, 62, 90), "d")],
    "Master Ball": [((171, 64, 243), "a"), ((115, 24, 242), "a"), ((252, 89, 148), "b"), ((255, 150, 195), "b")],
}
FLAT = {"Poke Ball": {"a": (230, 57, 53)}, "Great Ball": {"a": (47, 105, 214), "b": (230, 57, 53)}, "Ultra Ball": {"b": (250, 206, 50)}, "Master Ball": {"a": (126, 63, 190), "b": (240, 98, 160)}}


def lab(rgb):
    x = cv2.cvtColor(np.uint8([rgb]), cv2.COLOR_RGB2LAB)[0].astype(np.float32)
    return x * np.float32([0.45, 1, 1])


for name, parts in PARTS.items():
    im = cv2.imread(str(Path(sys.argv[1]) / f"{name}.png"), cv2.IMREAD_UNCHANGED)
    im = cv2.copyMakeBorder(im, 6, 6, 6, 6, cv2.BORDER_CONSTANT)
    im = cv2.resize(im, None, fx=UP, fy=UP, interpolation=cv2.INTER_CUBIC)
    h, w = im.shape[:2]
    inside = (im[:, :, 3] > 128).astype(np.uint8)
    known = [(WHITE, "w"), ((205, 225, 235), "w"), ((20, 27, 36), "d")] + parts
    colours = lab([k[0] for k in known])
    px = cv2.cvtColor(im[:, :, :3], cv2.COLOR_BGR2LAB).astype(np.float32) * np.float32([0.45, 1, 1])
    near = np.argmin(((px[:, :, None] - colours) ** 2).sum(-1), axis=2)
    keys = sorted({k[1] for k in known})
    part = np.uint8([keys.index(k[1]) for k in known])[near]
    # Shine and slivers between two parts belong to what is around them
    small = h * w * 0.004
    for _ in range(3):
        for k in range(len(keys)):
            n, ids, stats, mid = cv2.connectedComponentsWithStats(((part == k) & (inside > 0)).astype(np.uint8))
            for i in range(1, n):
                shine = keys[k] == "w" and mid[i][1] < h * 0.45 and not (name == "Master Ball" and mid[i][0] > w * 0.45)
                if stats[i, cv2.CC_STAT_AREA] < small or shine:
                    me = (ids == i).astype(np.uint8)
                    ring = (cv2.dilate(me, np.ones((9, 9), np.uint8)) > 0) & (me == 0) & (inside > 0)
                    if ring.any():
                        part[me > 0] = np.bincount(part[ring]).argmax()
    # Smooth edges: every part is blurred, and the strongest wins
    votes = np.stack([cv2.GaussianBlur(((part == k) & (inside > 0)).astype(np.float32), (0, 0), 5) for k in range(len(keys))], -1)
    part = votes.argmax(-1)
    flat = {"w": WHITE, "d": DARK, **FLAT[name]}
    out = np.float32([flat[k] for k in keys])[part]
    (cx, cy), r = cv2.minEnclosingCircle(cv2.findNonZero(inside))
    yy, xx = np.mgrid[:h, :w]
    far = np.hypot(xx - cx, yy - cy)
    out[far > r - 6 * UP * 0.9] = DARK
    rgba = np.dstack([out[:, :, ::-1], (far <= r) * 255.0]).astype(np.uint8)
    rgba = cv2.resize(rgba, (w // UP, h // UP), interpolation=cv2.INTER_AREA)
    cv2.imwrite(str(OUT / f"{name}.png"), rgba)
