"""Stamp the in-game vector mark on the left side of the closing shot."""

import os
import sys
from functools import cache
from pathlib import Path

import cv2 as cv
import numpy as np
from PIL import Image, ImageDraw, ImageFont

sys.path.insert(0, str(Path(__file__).resolve().parents[2] / "art"))
from handheld import logo

URL = "overslop.nathanschroeder.dev"
W = 1030
H = 1080


def ease(x):
    x = max(0, min(1, x))
    return x * x * (3 - 2 * x)


def face(size):
    try:
        return ImageFont.truetype(os.getenv("BARLOW", "target/relay/BarlowCondensed-ExtraBold.ttf"), size)
    except OSError:
        raise SystemExit("Missing typeface. fix: set BARLOW to the Barlow Condensed ExtraBold TTF path")


def text(draw, value, center, size, color, spacing):
    font = face(size)
    x, y = center
    x -= (sum(font.getlength(c) for c in value) + spacing * (len(value) - 1)) / 2
    for c in value:
        draw.text((x, y), c, font=font, fill=color, anchor="ls")
        x += font.getlength(c) + spacing


def quad(d, left, top, w, h, color):
    skew = round(h * 0.25)
    right, bottom = left + w, top + h
    d.polygon([(left + skew, top), (right + skew, top), (right, bottom), (left, bottom)], color)


def layer(im, width):
    rgba = np.array(im.resize((width, round(im.height * width / im.width)), Image.Resampling.LANCZOS))
    # Resample with premultiplied alpha so the gilt outline doesn't get a dark fringe.
    rgba[:, :, :3] = np.rint(rgba[:, :, :3] * (rgba[:, :, 3:4] / 255)).astype("uint8")
    return rgba


@cache
def elements():
    mast = Image.new("RGBA", (1832, 459))
    mark = logo(1760)
    alpha = mark.getchannel("A")
    for x, y, col in [(25, 60, "#221436"), (30, 47, "#fc337d"), (33, 36, "#fffae3")]:
        mast.paste(col, (x, y, x + mark.width, y + mark.height), alpha)
    mast.alpha_composite(mark, (36, 43))

    strip = Image.new("RGBA", (1512, 216))
    d = ImageDraw.Draw(strip)
    for i in range(3):
        for x in (113 - 38 * i, 1322 + 38 * i):
            quad(d, x, 39, 23, 131, "#ffbf16")
    quad(d, 165, 30, 1169, 159, "#ffae12")
    quad(d, 153, 15, 1171, 158, "#0a0b18")
    for x in (503, 838):
        quad(d, x, 51, 14, 89, "#ffb618")
    for x, label in [(349, "WEB"), (680, "iOS"), (1085, "ANDROID")]:
        text(d, label, (x, 134), 112, "#fff9db", 7)

    link = Image.new("RGBA", (1620, 204))
    d = ImageDraw.Draw(link)
    f = face(117)
    d.text((810, 133), URL, font=f, fill="#fffdee", anchor="ms", stroke_width=14, stroke_fill="#090a18")
    return layer(mast, 931), layer(strip, 718), layer(link, 810)


def apply(dst, art, x, y, angle, zoom, opacity=1):
    if opacity <= 0:
        return
    h, w = art.shape[:2]
    matrix = cv.getRotationMatrix2D((w / 2, h / 2), angle, zoom)
    matrix[:, 2] += (x - w / 2, y - h / 2)
    left = max(0, int(x - zoom * w * 0.54))
    top = max(0, int(y - zoom * (h + w * 0.20) * 0.5))
    target = dst[top : int(2 * y - top + 1), left : int(2 * x - left + 1)]
    matrix[:, 2] -= (left, top)
    q = cv.warpAffine(art, matrix, target.shape[1::-1], flags=cv.INTER_LINEAR)
    a = q[:, :, 3:4].astype("f") * (opacity / 255.0)
    target[:] = np.minimum(255, target * (1.0 - a) + q[:, :, :3] * opacity).astype("uint8")


@cache
def light():
    y, x = np.indices((H, W), dtype="f")
    r = ((x - 480) / 563) ** 2 + ((y - 486) / 289) ** 2
    halo = np.exp(-r * 1.3)
    blend = np.clip(1.07 - ((x - 416) / 562), 0, 1)
    matte = np.exp(-(((y - 566) / 444) ** 4))
    dot = np.hypot((x - y * 0.33) % 12 - 6, (y + x * 0.33) % 12 - 6)
    keep = 1 - blend * matte * (0.31 + 0.35 * np.exp(-r))
    rim = blend * halo * (1 - 0.45 * (dot < 3.25))
    return (np.repeat(keep[:, :, None], 3, axis=2), rim[:, :, None] * np.array([124, 22, 108], dtype="f"))


def title(rgb, frame):
    # Frame 1710 is beat 76. The two answering bells accent the list and address.
    t = frame - 1710
    word, strip, link = elements()
    side = rgb[:, :W]
    keep, halo = light()
    side[:] = np.clip(side * keep + halo * (0.86 + 0.88 * np.exp(-t * 0.055)), 0, 255).astype("uint8")
    hit = 1 - ease(t / 10)
    settle = 1 - 0.046 * np.sin(0.32 * t) * np.exp(-t * 0.077)
    slow = 0.978 + 0.022 * ease(t / 178)
    apply(
        rgb,
        word,
        473 - 79 * hit,
        433 - 30 * hit,
        4.7 + 2.6 * hit,
        (settle + 0.41 * hit) * slow,
        1 - 0.45 * hit,
    )
    left = 1 - ease((t - 11) / 11)
    apply(side, strip, 493 - 164 * left, 603 + 9 * left, 4.7, slow, 1 - left)
    rise = 1 - ease((t - 30) / 12)
    apply(side, link, 486, 759 + 39 * rise, 0, 1, 1 - rise)
    return rgb
