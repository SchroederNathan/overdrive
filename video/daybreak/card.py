"""The eclipse over the approach to the Court, with the in-game vector mark."""

from functools import cache

import cv2 as cv
import numpy as np
from PIL import Image, ImageDraw
from takes import END, OUT, TITLE, record

# isort: split
from ink import H, W, grade, streaks
from title import URL, apply, ease, face, layer, logo, quad, text


def dolly(t):
    reveal = 1 - (1 - t) ** 9
    p = 0.45 * reveal + 0.55 * t - 0.72
    return (
        -88 + 33 * p,
        655 - 54 * p,
        51 - 8 * p,
        -0.178,
        0.486 - 0.216 * reveal + 0.04 * t,
        -0.15 * (1 - reveal) + 0.049 - 0.08 * t,
        0.337 + 0.72 * reveal + 0.088 * t,
    )


def capture():
    record("daybreak", 11, 11 + END - TITLE, dolly, "", 0, OUT)


@cache
def type_layers():
    mark = logo(1600)
    mast = Image.new("RGBA", (mark.width + 80, mark.height + 96))
    for x, y, c in [(22, 63, "#120b28"), (31, 51, "#ed315c"), (36, 39, "#fff0ac")]:
        mast.paste(c, (x, y, x + mark.width, y + mark.height), mark.getchannel("A"))
    mast.alpha_composite(mark, (39, 44))

    tape = Image.new("RGBA", (960, 172))
    d = ImageDraw.Draw(tape)
    for i in range(3):
        for x in (95 - i * 33, 821 + i * 33):
            quad(d, x, 31, 18, 108, "#ffc822")
    quad(d, 124, 26, 686, 132, "#ffaf14")
    quad(d, 118, 13, 686, 132, "#110b22")
    text(d, "DAYBREAK", (481, 115), 100, "#fff8e2", 23)

    address = Image.new("RGBA", (1730, 204))
    ImageDraw.Draw(address).text(
        (865, 135),
        URL,
        font=face(112),
        fill="#fff9db",
        anchor="ms",
        stroke_width=13,
        stroke_fill="#120b23",
    )
    return layer(mast, 1340), layer(tape, 695), layer(address, 940)


@cache
def screen():
    y, x = np.indices((H, W), dtype="f")
    radius = ((x - W / 2) / 888) ** 2 + ((y - 420) / 608) ** 2
    edge = np.minimum(1, radius * 0.67)
    dot = np.hypot((x + y * 0.25) % 12 - 6, (y - x * 0.25) % 12 - 6)
    retain = (
        0.91
        - 0.28 * edge
        - 0.38 * (y / H) ** 1.6
        - 0.2 * edge * np.clip(3.2 - dot, 0, 1)
    )
    return cv.cvtColor((255 * retain).astype("uint8"), cv.COLOR_GRAY2RGB)


def title(pic, n):
    mast, tape, address = type_layers()
    image = cv.multiply(grade(pic, TITLE, False), screen(), scale=1 / 255)
    image = cv.add(image, (8, 3, 17, 0))
    image = streaks(image, n, 0.51 - ease(n / 48) * 0.42, tint=(255, 203, 54))
    enter = ease(n / 11)
    jump = 1 - ease((n - 11) / 6)
    scale = 0.965 + 0.052 * jump + 0.036 * n / 180 + 0.994 * (1 - enter)
    apply(
        image,
        mast,
        966,
        463 + 24 * (1 - enter),
        5 + 1.6 * (1 - enter),
        scale,
        ease(n / 5),
    )
    enter = ease((n - 10) / 10)
    apply(
        image,
        tape,
        980 - 256 * (1 - enter),
        679 + 27 * (1 - enter),
        5,
        0.95 + 0.04 * n / 180,
        enter,
    )
    enter = ease((n - 22) / 16)
    apply(image, address, 960, 908 + 50 * (1 - enter), 0, 1, enter)
    return cv.convertScaleAbs(image, alpha=1 - ease((n - 164) / 15))
