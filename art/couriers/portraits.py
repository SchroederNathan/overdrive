"""Cut the original helmet studies into the two lobby portraits. Run with Pillow."""
from pathlib import Path
from PIL import Image, ImageDraw

here = Path(__file__).resolve().parent
sheet = Image.open(here / 'concept.jpg').convert('RGBA')
out = Image.new('RGBA', (480, 216))
for side, x in enumerate([221,838]):
    portrait = sheet.crop((x-120, 49, x+120, 265))
    ImageDraw.floodfill(portrait,(0,0),(0,0,0,0),thresh=115)
    for edge in (0,239):
        if portrait.getpixel((edge,212))[1]>210:
            ImageDraw.floodfill(portrait,(edge,212),(0,0,0,0),thresh=118)
    if side:
        portrait = portrait.transpose(Image.Transpose.FLIP_LEFT_RIGHT)
    out.paste(portrait, (240*side,0))
out.save(here.parents[1] / 'web/couriers.webp', quality=92, method=6)
