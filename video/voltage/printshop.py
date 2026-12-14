"""Three live camera panels and the final two-colour print of the King."""

from functools import cache
from math import cos, pi, sin
from random import Random

import cv2 as cv
import numpy as np
from ink import SIZE, H, W, halftone, streaks
from PIL import Image, ImageDraw
from title import URL, apply, ease, face, layer, logo, quad, text

DARK = (11, 6, 32)
GOLD = (255, 195, 31)
CYAN = (76, 244, 255)
PINK = (255, 49, 154)
WHITE = (255, 248, 223)


def slash(pic, x, left, right, color, tilt=0.224):
    def point(a, y):
        return (round(x + a + (540 - y) * tilt), y)

    corners = [point(left, -1), point(right, -1), point(right, H), point(left, H)]
    cv.fillConvexPoly(pic, np.int32(corners), color, cv.LINE_AA)


def panels(center, left, right, i):
    result = center.copy()
    for shot, tint, side in ((left, CYAN, -1), (right, PINK, 1)):
        u = ease((i - (0 if side < 0 else 4)) / 8)
        if not u:
            continue
        x = 960 + side * (1150 - 825 * u)
        # Centre each hit in its column without squeezing or stretching it.
        mask = np.zeros((H, W), np.uint8)
        slash(mask, x, min(0, side * 1600), max(0, side * 1600), 255)
        shift = int((1 - u) * 390 + 636)
        if side < 0:
            cv.copyTo(shot[:, shift:], mask[:, :-shift], result[:, :-shift])
        else:
            cv.copyTo(shot[:, :-shift], mask[:, shift:], result[:, shift:])
        for a, b, color in [
            (-15, 15, DARK),
            (-6, 6, tint),
            (-3, 1, WHITE),
            (21, 25, DARK),
        ]:
            slash(result, x, a, b, color)
    return result


@cache
def lettering():
    mark = logo(1800)
    mast = Image.new("RGBA", (mark.width + 100, mark.height + 126))
    a = mark.getchannel("A")
    for x, y, col in [(12, 90, DARK), (26, 70, PINK), (41, 46, WHITE)]:
        mast.paste(col, (x, y, x + mark.width, y + mark.height), a)
    mast.alpha_composite(mark, (46, 56))
    subtitle = Image.new("RGBA", (1050, 210))
    d = ImageDraw.Draw(subtitle)
    for i in range(4):
        for x in (5 + i * 34, 870 + i * 34):
            quad(d, x, 40, 22, 119, GOLD if i % 2 else PINK)
    quad(d, 151, 34, 686, 158, PINK)
    quad(d, 143, 18, 686, 154, GOLD)
    text(d, "VOLTAGE", (509, 131), 108, DARK, 20)
    url = Image.new("RGBA", (1840, 180))
    ImageDraw.Draw(url).text(
        (920, 130),
        URL,
        font=face(118),
        fill=WHITE,
        anchor="ms",
        stroke_width=11,
        stroke_fill=DARK,
    )
    return layer(mast, 1190), layer(subtitle, 573), layer(url, 891)


@cache
def backdrop():
    y, x = np.indices((H, W), dtype="f")
    radius = np.hypot((x - 730) * 0.92, (y - 489) * 1.23)
    sky = np.clip(1 - radius / 890, 0, 1)
    dots = np.hypot((x + 0.24 * y) % 14 - 7, (y - 0.24 * x) % 14 - 7) < (1 - sky) * 4.6
    shade = 20 + 63 * sky - 15 * dots
    plate = cv.merge(
        [
            (shade * 0.91).astype("uint8"),
            (shade * 0.34).astype("uint8"),
            (shade * 1.42).astype("uint8"),
        ]
    )
    rng = Random(813)
    for _ in range(83):
        a = rng.uniform(0, 2 * pi)
        start = rng.uniform(315, 935)
        tip = lambda r, o, a=a: (
            round(763 + cos(a + o) * r),
            round(481 + sin(a + o) * r * 0.78),
        )
        points = np.int32(
            [
                tip(start, 0),
                tip(1550, -rng.uniform(0.002, 0.013)),
                tip(1270, rng.uniform(0.001, 0.025)),
            ]
        )
        cv.fillConvexPoly(
            plate,
            points,
            rng.choice([(15, 8, 34), (42, 13, 81), (67, 19, 93), (97, 28, 117)]),
            cv.LINE_AA,
        )
    return plate


def king(img):
    # The two inks share a screen, with a solid highlight on the King's eyes.
    grey = cv.cvtColor(img, cv.COLOR_RGB2GRAY)
    colors = np.uint8(
        [
            (11, 6, 32),
            (43, 12, 82),
            (86, 21, 143),
            (157, 47, 190),
            (249, 60, 146),
            (255, 152, 81),
            (255, 234, 158),
            (255, 254, 242),
        ]
    )
    dots = colors[np.searchsorted([31, 59, 90, 134, 177, 207, 237], grey + halftone())]
    return cv.addWeighted(dots, 0.78, img, 0.22, 0)


def bolt(pic, seed, x, y, w, h, color, gain):
    rng = Random(seed)
    points = [[x, y]]
    for i in range(1, 10):
        u = i / 10
        points.append(
            [x + w * u + rng.uniform(-40, 40), y + h * u + rng.uniform(-26, 26)]
        )
    points.append([x + w, y + h])
    shape = np.int32(points)
    for size, ink in [(25, DARK), (15, color), (6, WHITE)]:
        cv.polylines(pic, [shape], False, ink, max(1, round(size * gain)), cv.LINE_AA)


def title(plate, n):
    enter = ease(n / 12)
    shift = 1 - enter
    m = cv.getRotationMatrix2D((872, 697), -4.7 + 0.014 * n, 1.32 + 0.00046 * n)
    m[:, 2] += (642 + 396 * shift, -98 + 16 * shift)
    face_layer = cv.warpAffine(plate, m, SIZE, borderMode=cv.BORDER_REPLICATE)
    bg = backdrop().copy()
    cut = 1080 + 420 * shift
    mask = np.zeros((H, W), np.uint8)
    slash(mask, cut, 0, 1500, 255, 0.31)
    cv.copyTo(face_layer, mask, bg)
    for a, b, col in [
        (-30, 36, DARK),
        (-17, 18, GOLD),
        (-4, 13, WHITE),
        (32, 42, PINK),
        (65, 70, DARK),
    ]:
        slash(bg, cut, a, b, col, 0.31)
    for i, (x, y, dx, dy, hue) in enumerate(
        [
            (148, -23, 901, 198, CYAN),
            (1214, 854, 709, 238, GOLD),
            (-37, 1060, 744, -141, PINK),
            (1267, 278, 357, -355, CYAN),
        ]
    ):
        bolt(
            bg,
            61 + i * 261 + int(n < 18) * (n // 4),
            x,
            y,
            dx,
            dy,
            hue,
            0.81 + 0.16 * sin(n * 0.23 + i),
        )
    bg = streaks(bg, n, 0.13 + 0.45 * shift, (0.43, 0.47), GOLD)
    r = Random(50)
    for _ in range(78):
        x = int((r.randrange(2220) - n * r.uniform(1.3, 4.8)) % 2220) - 180
        y = int((r.randrange(1310) + n * r.uniform(1, 3.2)) % 1310) - 115
        size = r.randrange(3, 15)
        if (240 < y < 811 and 134 < x < 1100) or (302 < y < 773 and 1270 < x < 1773):
            continue
        ink = r.choice([CYAN, GOLD, WHITE, PINK])
        cv.fillConvexPoly(
            bg,
            np.int32(
                [[x, y], [x + size, y + 3], [x + size * 2, y - size], [x + 5, y - 2]]
            ),
            ink,
            cv.LINE_AA,
        )
    mark, subtitle, url = lettering()
    settle = 0.98 + 0.03 * n / 160 + 0.06 * np.sin(0.37 * n) * np.exp(-n * 0.073)
    apply(
        bg,
        mark,
        653 - 112 * shift,
        399 + 131 * shift,
        6 - 10 * shift,
        settle - 0.28 * shift + 0.07 * sin(pi * enter),
        0.72 + 0.28 * enter,
    )
    a = ease((n - 8) / 9)
    apply(bg, subtitle, 655 - 312 * (1 - a), 606 + 39 * (1 - a), 6, settle, a)
    a = ease((n - 18) / 10)
    apply(bg, url, 631, 824 + 27 * (1 - a), 0, 0.97, a)
    return bg
