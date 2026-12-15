"""Crop the original helmet studies in server seat order. Run with Pillow."""
from pathlib import Path
from PIL import Image, ImageDraw

here = Path(__file__).resolve().parent
sheets = [Image.open(here / name).convert('RGBA') for name in ('concept.jpg', 'gale-ember.jpg')]
out = Image.new('RGBA', (960, 216))
for slot, (x, top) in enumerate([(221, 49), (838, 49), (218, 33), (844, 48)]):
    portrait = sheets[slot // 2].crop((x - 120, top, x + 120, top + 216))
    for edge in (0, 239):
        for row in (0, 212):
            if portrait.getpixel((edge, row))[1] > 210:
                ImageDraw.floodfill(portrait, (edge, row), (0, 0, 0, 0), thresh=115)
    if slot % 2:
        portrait = portrait.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
    out.paste(portrait, (240 * slot, 0))
out.save(here.parents[1] / 'web/couriers.webp', quality=92, method=6)
