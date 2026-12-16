"""Crop the original helmet studies in server seat order. Run with Pillow."""
import sys
from pathlib import Path
from PIL import Image, ImageDraw

here = Path(__file__).resolve().parent
racers = '--racers' in sys.argv
files = ('mint-dune.jpg','iris-rook.jpg') if racers else ('concept.jpg', 'gale-ember.jpg')
sheets = [Image.open(here / name).convert('RGBA') for name in files]
out = Image.new('RGBA', (960, 216))
crop = [(219,44),(845,61),(219,44),(845,59)] if racers else [(221, 49), (838, 49), (218, 33), (844, 48)]
for slot, (x, top) in enumerate(crop):
    portrait = sheets[slot // 2].crop((x - 120, top, x + 120, top + 216))
    for edge in (0, 239):
        # The two ends of Dune's scarf both cross the edge of the crop.
        for row in (range(216) if racers else (0, 212)):
            if portrait.getpixel((edge, row))[1] > 210:
                ImageDraw.floodfill(portrait, (edge, row), (0, 0, 0, 0), thresh=115)
    if slot % 2:
        portrait = portrait.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
    out.paste(portrait, (240 * slot, 0))
out.save(here.parents[1] / ('web/racers.webp' if racers else 'web/couriers.webp'), quality=92, method=6)
