"""District freight stencils with a second, seamless riverbed print.

Run with Pillow. The four RGB stencils use black for bare metal. The single
channel of relief in A is sampled independently, never as wall opacity.
"""

from math import cos, sin, tau
from pathlib import Path
from random import Random

from PIL import Image, ImageDraw

SIZE, SS = 256, 4
W = SIZE * SS
sheet = Image.new("RGB", (W, W))
pen = ImageDraw.Draw(sheet)
rng = Random(64381)
rand = rng.uniform
black = "#000000"
ink = "#382437"
cream = "#FFE5AC"
papaya = "#FF9620"
leaf = "#A4C856"
gold = "#FFD546"
brick = "#B84620"
green = "#437147"


def xy(points):
    return [(round((ox + x) * SS), round((oy + y) * SS)) for x, y in points]


def line(points, pigment=ink, width=1.5):
    pen.line(xy(points), fill=pigment, width=round(width * SS), joint="curve")


def shape(points, pigment, edge=ink, width=1.9):
    pen.polygon(xy(points), fill=pigment)
    if edge:
        line([*points, points[0]], edge, width)


def disk(x, y, r, pigment, edge=ink, width=2):
    box = xy([(x - r, y - r), (x + r, y + r)])
    pen.ellipse(box, fill=pigment, outline=edge, width=round(width * SS))


def arc(x, y, r, begin, end, ratio=1):
    return [
        (x + r * cos(t), y + r * ratio * sin(t))
        for t in [tau * (begin + (end - begin) * i / 64) for i in range(65)]
    ]


def curve(*p):
    out = [p[0]]
    for j in range(1, len(p), 3):
        a, b, c, d = p[j - 1 : j + 3]
        for i in range(1, 21):
            t = i / 20
            u = 1 - t
            out.append(
                tuple(
                    u**3 * r + 3 * t * u * u * s + 3 * t * t * u * v + t**3 * w
                    for r, s, v, w in zip(a, b, c, d)
                )
            )
    return out


def wreath():
    disk(64, 65, 49, None, cream, 6)
    # Diamond registration marks, then five stencil cut-outs in the corner.
    for x, y in [(14, 16), (14, 28)]:
        shape([(x - 4, y), (x, y - 4), (x + 4, y), (x, y + 4)], None, cream, 1.6)
    for x in [94, 98, 103, 106, 113, 117]:
        line([(x, 105), (x, 116)], cream, 1.6 if x % 2 else 2.5)


def orchard():
    wreath()
    for x, y, r in [(78, 81, 25), (44, 69, 24)]:
        disk(x, y, r, brick, ink, 3)
        disk(x + 1, y - 2, r - 3, papaya, None)
        line(arc(x + 1, y - 2, r - 5, 0.72, 0.908), gold, 3.4)
        line(arc(x + 1, y - 2, r - 5, 0.929, 0.976), cream, 2.2)
        for _ in range(17):
            a = rand(0.104, 0.562) * tau
            t = rand(0.63, 0.876) * r
            disk(x + t * cos(a), y + t * sin(a), rand(0.3, 1.1), brick, None)
        for i in range(5):
            u = tau * i / 5
            q = (x + 6 * cos(u), y - r + 2 + 4 * sin(u))
            line([(x, y - r + 2), q], ink, 2.6)
    stem = curve((44, 48), (47, 37), (71, 47), (82, 12))
    fork = curve((75, 57), (74, 46), (71, 35), (78, 21))
    for branch in [stem, fork]:
        line(branch, ink, 4.8)
        line(branch, leaf, 1.7)
    for a, b, c, d, e, f in [
        ((68, 33), (60, 10), (41, 19), (30, 9), (39, 33), (51, 34)),
        ((61, 36), (46, 21), (31, 27), (16, 39), (33, 38), (44, 46)),
        ((76, 35), (98, 27), (106, 49), (116, 58), (98, 58), (79, 49)),
    ]:
        shape(curve(a, b, c, d, e, f, a), green)
        mid = tuple((v + u) * 0.5 for v, u in zip(b, f))
        shape(curve(a, b, c, d, mid, mid, a), leaf, None)
        line(curve(a, mid, mid, d), ink, 1.2)


def windfish():
    wreath()
    shape(
        curve(
            (92, 62),
            (105, 61),
            (108, 48),
            (121, 45),
            (117, 55),
            (112, 62),
            (106, 65),
            (114, 69),
            (118, 81),
            (120, 87),
            (106, 81),
            (106, 75),
            (92, 72),
        ),
        papaya,
    )
    for z in [53, 58, 73, 79]:
        line([(99, 67), (114, z)], brick, 1.35)
    shape(
        curve((34, 80), (52, 83), (50, 100), (64, 104), (53, 84), (79, 87), (80, 72)),
        papaya,
    )
    shape(
        curve(
            (6, 67),
            (23, 42),
            (44, 42),
            (60, 46),
            (77, 49),
            (85, 63),
            (99, 62),
            (101, 66),
            (101, 68),
            (99, 72),
            (74, 69),
            (60, 90),
            (37, 85),
            (16, 82),
            (15, 75),
            (6, 71),
            (11, 70),
            (15, 69),
            (19, 68),
        ),
        papaya,
    )
    line(curve((31, 48), (41, 61), (37, 80), (28, 82)), ink, 2.1)
    disk(22, 62, 4.7, cream)
    disk(21, 62, 2.2, ink, None)
    for x, y, r in [(65, 69, 10), (82, 65, 6), (45, 75, 6)]:
        line(
            [
                (
                    x + r * (1 - i / 88) * cos(i * 0.134),
                    y + r * (1 - i / 88) * sin(i * 0.134),
                )
                for i in range(86)
            ]
        )
    for i in reversed(range(5)):
        x, y = 105 - 3 * i, 10 + 9.4 * i
        a = (38 + 4 * i, 60 + 1.6 * i)
        shape(
            curve(
                a,
                (44, 23 + 6 * i),
                (91, 33 + 7 * i),
                (x, y),
                (x - 4, y + 13),
                (88, 41 + 6 * i),
                a,
            ),
            papaya,
        )
        line(
            curve(
                (a[0] + 5, a[1] - 5), (60, 40 + 5 * i), (89, 34 + 7 * i), (x - 6, y + 9)
            ),
            gold,
            1.35,
        )
    disk(52, 53, 9, brick)
    disk(52, 53, 6, papaya, None)
    disk(52, 53, 3, ink, None)


def cog():
    wreath()
    disk(64, 65, 51, black, None)
    teeth = []
    for i in range(12):
        for a, r in [(-0.5, 42), (-0.24, 42), (-0.191, 52), (0.191, 52), (0.24, 42)]:
            t = tau * (i + a) / 12
            teeth.append((64 + cos(t) * r, 65 + sin(t) * r))
    shape(teeth, cream, ink, 2.4)
    disk(64, 65, 33, black)
    for a in [0, 0.25, 0.5, 0.75]:
        line([(64, 65), (64 + cos(tau * a) * 35, 65 + sin(tau * a) * 35)], cream, 7)
    disk(64, 65, 20, cream)
    disk(64, 65, 12, black)
    for i in range(12):
        disk(64 + cos(tau * i / 12) * 39, 65 + sin(tau * i / 12) * 39, 1.48, ink, None)


def eclipse():
    wreath()
    disk(64, 65, 47, cream, None)
    disk(71, 62, 44, "#32223E", ink, 1.7)
    for x, y, r in [(53, 48, 5), (57, 82, 4), (92, 35, 3), (82, 60, 23)]:
        rays = []
        for i in range(4):

            def point(a, b, i=i, x=x, y=y, r=r):
                t = tau * i / 4
                return (
                    x + (cos(t) * a - sin(t) * b) * r,
                    y + (sin(t) * a + cos(t) * b) * r * 1.24,
                )

            rays.extend(
                curve(point(1, 0), point(0.25, 0.052), point(0.052, 0.25), point(0, 1))
            )
        shape(rays, cream, None)
    line(arc(64, 65, 41, 0.283, 0.68), brick, 1.53)
    disk(44, 65, 1.3, cream, None)
    disk(100, 78, 1.58, cream, None)


for index, paint in enumerate([orchard, windfish, cog, eclipse]):
    ox, oy = 128 * (index % 2), 128 * (index // 2)
    paint()


def gravel():
    relief = Image.new("L", (W, W), 128)
    brush = ImageDraw.Draw(relief)
    # Pack the large, sun-worn cobbles first, then fill the sand between
    # them with small grains of slate. The distance test wraps at each edge.
    stones = []
    for i in range(4800):
        x, y = rand(0, SIZE), rand(0, SIZE)
        r = rand(5.2, 15.3) if i < 640 else rand(1.2, 6.3)
        if any(
            ((x - u + 128) % 256 - 128) ** 2 + ((y - v + 128) % 256 - 128) ** 2
            < (0.86 * r + 0.89 * s + 0.25) ** 2
            for u, v, s in stones
        ):
            continue
        stones.append((x, y, r))
        k = rand(0.61, 0.94)
        turn = rand(0, tau)
        edge = []
        for j in range(12):
            a = tau * j / 12
            u, v = cos(a) * r * rand(0.85, 1.09), sin(a) * r * k * rand(0.86, 1.12)
            edge.append((u * cos(turn) - v * sin(turn), v * cos(turn) + u * sin(turn)))
        color = round(rand(96, 211))
        for dx in range(-SIZE, SIZE + 1, SIZE):
            for dy in range(-SIZE, SIZE + 1, SIZE):
                cx, cy = x + dx, y + dy
                if min(cx, cy, SIZE - cx, SIZE - cy) < -2 * r:
                    continue
                for size, move, h in [
                    (1.07, 0.18, 60),
                    (1, 0, 21),
                    (0.88, -0.03, color),
                    (0.69, -0.15, color + 21),
                    (0.38, -0.385, color + 48),
                ]:
                    brush.polygon(
                        [
                            (
                                round((cx + size * u + r * move) * SS),
                                round((cy + size * v + r * move) * SS),
                            )
                            for u, v in edge
                        ],
                        fill=min(255, h),
                    )
    return relief


sheet.putalpha(gravel())
# RGB and A are independent prints. Avoid premultiplied-alpha resampling.
channels = [c.resize((SIZE, SIZE), Image.Resampling.LANCZOS) for c in sheet.split()]
out = Path(__file__).resolve().parent.parent / "assets" / "prints.rgba"
out.write_bytes(Image.merge("RGBA", channels).tobytes())
