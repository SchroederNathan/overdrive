"""Picture treatment for Aftershock, in full-range RGB at 1920 by 1080."""

from functools import cache
from math import cos, pi, sin
from random import Random

import cv2 as cv
import numpy as np
from timeline import HOLD, TITLE
from title import ease, title

W, H = SIZE = (1920, 1080)
cv.setNumThreads(3)


def curve(*rgb):
    return (
        np.stack(
            [np.interp(np.arange(256), [0, 27, 62, 125, 194, 236, 255], color) for color in rgb], axis=1
        )
        .astype("uint8")
        .reshape((256, 1, 3))
    )


# Match the warm, foggy exterior with the deeper violet of the Court.
DAY = curve(
    [4, 22, 56, 127, 206, 243, 255], [3, 22, 56, 127, 199, 241, 255], [10, 30, 64, 126, 196, 236, 255]
)
DUSK = curve(
    [5, 25, 62, 132, 205, 242, 255], [2, 22, 59, 125, 197, 240, 255], [10, 31, 70, 132, 200, 240, 255]
)
GLASS = curve(
    [3, 24, 61, 128, 200, 237, 254], [2, 24, 61, 126, 198, 237, 254], [6, 28, 66, 128, 198, 237, 254]
)
SATURATION = np.eye(3, dtype="f") * 1.038 - np.array([[0.262, 0.632, 0.106]] * 3, dtype="f") * 0.038


@cache
def masks():
    y, x = np.indices((H, W), dtype="f")
    r = ((x - 960) / 960) ** 2 + ((y - 540) / 540) ** 2

    def channels(a):
        return cv.cvtColor(a.astype("uint8"), cv.COLOR_GRAY2RGB)

    shade = channels(255.0 - np.clip((r - 0.26) / 1.58, 0, 1) ** 1.45 * 24)
    rim = channels(215 * np.clip((r - 0.095) * 1.06, 0, 1))
    return shade, rim


def grade(rgb, f, device):
    shade, _ = masks()
    lut = GLASS if device and f >= 100 else DUSK if f >= 1170 or 360 <= f < 630 else DAY
    if 74 < f < 100:
        k = ease((f - 74) / 26)
        lut = cv.addWeighted(DAY, 1 - k, GLASS, k, 0)
    ink = cv.transform(cv.LUT(rgb, lut), SATURATION)
    # Let light bleed across thin emissive strokes. Keep the broad faces sharp.
    small = cv.resize(ink, (320, 180), interpolation=cv.INTER_AREA)
    light = cv.GaussianBlur(cv.subtract(small, (166, 166, 166, 0)), (13, 13), 3.8)
    brightness = 0.31 if f >= 1170 or device else 0.17
    result = cv.addWeighted(ink, 0.995, cv.resize(light, SIZE), brightness, 0)
    return cv.multiply(result, shade, scale=1 / 255)


def move(pic, scale=1.0, x=0.0, y=0.0, roll=0.0):
    matrix = cv.getRotationMatrix2D((W * 0.5, H * 0.5), roll, scale)
    matrix[:, 2] += (x, y)
    return cv.warpAffine(pic, matrix, SIZE, flags=cv.INTER_LINEAR, borderMode=cv.BORDER_REFLECT_101)


def shutter(pic, amount):
    """Keep the focal point legible and drag the outer fifth of the frame."""
    _, rim = masks()
    blur = pic
    for step in range(1, 5):
        smear = move(pic, 1 + 0.019 * amount * step)
        blur = cv.addWeighted(blur, step / (step + 1), smear, 1 / (step + 1), 0)
    delta = cv.subtract(blur, pic, dtype=cv.CV_16S)
    return cv.add(pic, cv.multiply(delta, rim, scale=1 / 255, dtype=cv.CV_16S), dtype=cv.CV_8U)


# The spikes follow the actual contact frames. The camera's own motion supplies
# the rest of the action, including the wall kick and the swing around the King.
HITS = [
    (172, 10, 0.37),
    (204, 9, 0.21),
    (241, 9, 0.28),
    (270, 13, 0.38),
    (307, 7, 0.22),
    (401, 11, 0.24),
    (482, 9, 0.34),
    (563, 10, 0.37),
    (631, 8, 0.31),
    (663, 11, 0.41),
    (761, 11, 0.57),
    (858, 14, 0.68),
    (955, 17, 0.79),
    (969, 11, 0.45),
    (1089, 16, 0.57),
    (1101, 8, 0.27),
    (1170, 9, 0.44),
    (1203, 15, 0.48),
    (1276, 18, 0.79),
    (1370, 10, 0.38),
    (1440, 11, 0.4),
    (1491, 18, 0.61),
    (1532, 9, 0.36),
    (1620, 9, 0.51),
    (1661, 11, 0.38),
]
CUTS = [
    (0, 17, 0.13),
    (92, 10, 0.18),
    (181, 15, 0.23),
    (270, 13, 0.62),
    (304, 8, 0.25),
    (359, 11, 0.64),
    (428, 10, 0.19),
    (480, 14, 0.56),
    (567, 14, 0.37),
    (630, 7, 0.65),
    (664, 7, 0.25),
    (762, 6, 0.24),
    (780, 10, 0.55),
    (862, 10, 0.26),
    (899, 9, 0.73),
    (967, 7, 0.38),
    (1035, 9, 0.47),
    (1095, 8, 0.54),
    (1170, 12, 0.78),
    (1260, 11, 0.44),
    (1326, 9, 0.61),
    (1371, 10, 0.37),
    (1440, 7, 0.53),
    (1493, 11, 0.25),
    (1530, 8, 0.56),
    (1575, 8, 0.52),
    (1620, 7, 0.47),
    (1660, 8, 0.58),
    (1710, 7, 0.75),
]


def accent(pic, f):
    amount = max(amp * max(0, 1 - abs(f - t) / width) ** 2 for t, width, amp in CUTS)
    hit = max((amp * (1 - (f - t) / width) ** 2 for t, width, amp in HITS if 0 <= f - t < width), default=0)
    x = hit * 5.5 * sin(0.92 * f)
    y = hit * 7 * cos(f * 1.32)
    roll = hit * 0.261 * cos(f * 0.83)
    scale = 1.0 + 0.044 * hit + 0.069 * amount
    if 350 <= f < 370 or 771 <= f < 789:
        # Follow the direction of the device as it enters the shot.
        end = 360 if f < 370 else 780
        k = ease(1 - abs(end - 0.5 - f) / 9.5)
        u = k if f < end else -k
        scale += 0.20 * k
        roll += (-5.2 if end == 360 else 4.3) * u
        x += 38 * u
        if k > 0.12:
            pic = cv.blur(pic, (1 + 2 * round(20 * k), 1 + 2 * round(k * 4)))
    if 1150 <= f < 1170:
        # Match the gravity well to the rotating lock on the next cut.
        zoom = ((f - 1150) / 19) ** 2.46
        scale += 1.04 * zoom
        x -= 143 * zoom
        y += 148 * zoom
    if 1693 <= f < TITLE:
        # Bring the vortex up to the center as the last hit hangs in the air.
        t = (f - 1693) / (TITLE - 1 - 1693)
        scale += 0.475 * t**1.64
        y -= 219 * t**1.61
        x -= 12 * t
        roll -= 1.8 * t
    if scale > 1.001:
        pic = move(pic, scale, x, y, roll)
    if amount > 0.024:
        pic = shutter(pic, amount)
    return pic


def wipe(old, new, t, second):
    """A leading strip of enamel cuts across two synchronized views."""
    side = -1 if second else 1
    edge = (W + 780) * t - 390
    hue = (255, 190, 34) if second else (53, 239, 248)

    def coord(x, y):
        return (round(W * 0.5 + side * (edge + x - W * 0.5) + 0.315 * (H * 0.5 - y)), y)

    def fill(im, a, b, col):
        points = [coord(a, -2), coord(b, -2), coord(b, H + 1), coord(a, H + 1)]
        cv.fillConvexPoly(im, np.array(points, dtype=np.int32), col, lineType=cv.LINE_AA)

    mask = np.zeros((H, W), np.uint8)
    fill(mask, -4000, 0, 255)
    image = old.copy()
    cv.copyTo(new, mask, image)
    fill(image, -29, 23, (18, 12, 34))
    fill(image, -15, 16, hue)
    fill(image, 7, 14, (255, 255, 214))
    fill(image, 33, 43, (18, 12, 34))
    fill(image, 49, 53, hue)
    return image


def streaks(pic, frame, weight, focus=(0.5, 0.5), tint=(253, 201, 53)):
    target = pic.copy()
    rng = Random(816)
    for _ in range(94):
        a = rng.uniform(0, pi * 2)
        x, y = cos(a), sin(a)
        v = rng.uniform(0.57, 1.34)
        w = rng.uniform(0.8, 5.6)
        d = (rng.random() + frame * 0.028 * v) % 0.8 + 0.57

        def point(r, z, x=x, y=y):
            return (round(W * focus[0] + 960 * r * x - z * y), round(H * focus[1] + 540 * r * y + z * x))

        tri = [point(d, 0), point(d + 0.46 * v, w), point(d + 0.41 * v, -w * 0.46)]
        cv.fillConvexPoly(
            target,
            np.array(tri, dtype=np.int32),
            rng.choice([(21, 10, 39), tint, (253, 252, 227)]),
            cv.LINE_AA,
        )
    return cv.addWeighted(pic, 1 - weight, target, weight, 0)


@cache
def halftone():
    y, x = np.indices((H, W), dtype="f")
    return 9 * (np.cos((0.89 * x - 0.45 * y) * 0.57) + np.cos((0.45 * x + 0.89 * y) * 0.57))


def print_hold(pic):
    """Make a limited-ink print of the last frame before the King's defeat."""
    tone = cv.cvtColor(pic, cv.COLOR_RGB2GRAY) + halftone()
    colors = np.array(
        [
            [11, 6, 26],
            [28, 10, 58],
            [61, 19, 116],
            [129, 41, 185],
            [235, 70, 179],
            [255, 185, 121],
            [255, 244, 190],
            [255, 254, 242],
        ],
        dtype="uint8",
    )
    plate = colors[np.searchsorted([20, 55, 99, 139, 176, 208, 238], tone)]
    # Retain the orbiting rings of light on the inky black core.
    violet = (cv.subtract(pic[:, :, 2], pic[:, :, 1]) > 41) & (pic[:, :, 2] > 101)
    plate[violet] = pic[violet]
    return cv.addWeighted(pic, 0.14, plate, 0.86, 0)


def paint(rgb, f, device=False):
    image = grade(rgb, f, device)
    if HOLD <= f < TITLE:
        image = print_hold(image)
    image = accent(image, f)
    if HOLD <= f < TITLE:
        return streaks(image, f - HOLD, 0.74, (0.5, 0.61), (243, 127, 250))
    if f >= TITLE:
        return title(image, f)
    for center, width in [
        (270, 11),
        (359, 9),
        (480, 11),
        (630, 8),
        (858, 9),
        (958, 9),
        (1092, 9),
        (1168, 10),
        (1369, 8),
        (1490, 11),
    ]:
        if abs(f - center) < width:
            u = (f + width - center) / (2 * width)
            return streaks(image, f - center, 0.24 * sin(u * pi))
    return image
