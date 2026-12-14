"""Bake a signed distance field from Barlow Condensed ExtraBold.

uv run --with pillow --with scipy python art/letters.py BarlowCondensed-ExtraBold.ttf
"""

import sys
from pathlib import Path

import numpy as np
from PIL import Image, ImageDraw, ImageFont
from scipy.ndimage import distance_transform_edt, map_coordinates

# The original advances, baseline and cell layout are shared by the HUD,
# street signs and depot numbers. Measure them at the original font size.
face = ImageFont.truetype(sys.argv[1], 49)
assert face.getbbox("X", anchor="ls")[1] == -35
SS = 8
large = ImageFont.truetype(sys.argv[1], 49 * SS)
cap = -large.getbbox("X", anchor="ls")[1]
W, H = 48, 56


def glyph(char):
    # Match cap height after rasterization. FreeType hints the 49 px face
    # differently to the enlarged one, particularly at horizontal stems.
    sheet = Image.new("L", (W * SS, H * SS))
    ImageDraw.Draw(sheet).text(
        (4 * SS, 42 * SS), char, anchor="ls", font=large, fill=255
    )
    mask = np.asarray(sheet) >= 128
    if not mask.any():
        return np.zeros((H, W), dtype=np.uint8)
    # The true contour lies halfway between adjacent sample centres.
    field = distance_transform_edt(mask) - distance_transform_edt(~mask)
    field -= np.sign(field) * 0.5
    y = 42 * SS + (np.arange(H) + 0.5 - 42) * cap / 35 - 0.5
    x = (np.arange(W) + 0.5) * SS - 0.5
    samples = map_coordinates(field, np.meshgrid(y, x, indexing="ij"), order=1)
    # One texel = 32 levels. Positive distances are inside the letter.
    return np.clip(np.rint(128 + samples * (32 / SS)), 0, 255).astype(np.uint8)


atlas = np.zeros((6 * H, 16 * W), dtype=np.uint8)
metrics = bytearray()
for i in range(96):
    char = chr(32 + i)
    metrics.append(round(face.getlength(char)))
    x, y = i % 16 * W, i // 16 * H
    atlas[y : y + H, x : x + W] = glyph(char)
(Path(__file__).parent.parent / "assets/letters.bin").write_bytes(
    metrics + atlas.tobytes()
)
