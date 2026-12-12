"""uv run --with pillow python art/letters.py BarlowCondensed-ExtraBold.ttf"""

import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

font = ImageFont.truetype(sys.argv[1], 49)
out = Image.new("L", (16 * 48, 6 * 56))
pen = ImageDraw.Draw(out)
metrics = bytearray()
for i in range(96):
    char = chr(32 + i)
    metrics.append(round(font.getlength(char)))
    x, y = i % 16 * 48 + 4, i // 16 * 56 + 42
    for stroke, col in [(3, 85), (0, 255)]:
        pen.text((x, y), char, anchor="ls", font=font, stroke_width=stroke, fill=col)
assert font.getbbox("X", anchor="ls")[1] == -35
(Path(__file__).parent.parent / "assets/letters.bin").write_bytes(
    metrics + out.tobytes()
)
