"""Hand painted foliage masks. Bake with Python and Pillow.

R and A describe a cut-out rosette for the folded leaf patches. G is the
same brush, layered seamlessly over solid crown volumes. B holds short
woodgrain marks and scars. All four masks are linear data.
"""

from math import cos, pi, sin, tau
from pathlib import Path
from random import Random

from PIL import Image, ImageDraw

size = 256
scale = 4
n = size * scale
rng = Random(601)
rand = rng.uniform
main = Image.new("L", (n, n))
cut = Image.new("L", (n, n))
canopy = Image.new("L", (n, n), 112)
bark = Image.new("L", (n, n), 127)


def rosette(img, x, y, radius, count, base, mask=None):
    pen = ImageDraw.Draw(img)
    alpha = ImageDraw.Draw(mask) if mask else None
    phase = rand(0, tau)
    for j in range(count):
        a = (j + rand(-0.21, 0.21)) * tau / count + phase
        length = radius * rand(0.681, 1.08)
        width = length * rand(0.133, 0.225)
        bend = rand(-0.14, 0.14) * length

        def at(t, across=0, a=a, width=width, length=length, bend=bend):
            side = width * across + bend * t * t
            return (
                round(x + cos(a) * length * t - sin(a) * side),
                round(y + sin(a) * length * t + cos(a) * side),
            )

        curve = [
            (0, 0),
            (0.19, 0.47),
            (0.44, 0.89),
            (0.6, 0.96),
            (0.76, 0.8),
            (0.9, 0.56),
            (1, 0),
            (0.8, -0.48),
            (0.62, -0.95),
            (0.52, -0.79),
            (0.45, -0.92),
            (0.28, -0.65),
        ]
        poly = [at(t, h) for t, h in curve]
        v = base + rng.randint(-19, 23)
        pen.polygon(poly, v)
        if alpha:
            alpha.polygon(poly, 255)
        pen.polygon([at(t, h) for t, h in curve[:7]] + [at(0.61), at(0.35)], v + 23)
        pen.polygon(
            [at(0.21, -0.04), at(0.58, -0.84), at(0.47, -0.76), at(0.23, -0.54), at(0)],
            v - 37,
        )
        w = max(2, int(radius * 0.018))
        pen.line(poly + [poly[0]], max(25, v - 114), width=w, joint="curve")
        pen.line(
            [at(0.16), at(0.36, 0.024), at(0.66), at(0.89)],
            max(45, v - 77),
            width=max(1, int(w * 0.61)),
        )
        if radius > n * 0.21:
            for t in [0.35, 0.53, 0.66]:
                pen.line(
                    [at(t), at(t + 0.09, 0.31), at(t + 0.13, 0.49)], v - 36, width=2
                )
                pen.line([at(t + 0.07), at(t + 0.16, -0.34)], v - 28, width=2)
            pen.line(
                [at(0.74, 0.56), at(0.86, 0.37), at(0.95, 0.12)],
                min(255, v + 56),
                width=5,
            )


def tile(x, y, r, paint):
    for i in (-n, 0, n):
        for j in (-n, 0, n):
            if -r <= x + i < n + r and -r <= y + j < n + r:
                paint(x + i, y + j)


rosette(main, n * 0.5, n * 0.49, n * 0.446, 14, 153, cut)
rosette(main, n * 0.495, n * 0.51, n * 0.331, 11, 172, cut)
rosette(main, n * 0.46, n * 0.506, n * 0.197, 8, 195, cut)
for i in range(59):
    x, y = rand(0, n), rand(0, n)
    r = rand(0.107, 0.206) * n
    state = rng.getstate()

    def dab(x, y, r=r, state=state):
        rng.setstate(state)
        rosette(canopy, x, y, r, rng.randint(7, 11), rng.randint(120, 187))

    tile(x, y, r * 1.28, dab)

pen = ImageDraw.Draw(bark)
for i in range(470):
    length = rand(19, 345)
    width = rand(0.58, 10.5)
    shade = rng.randint(53, 191)
    x, y = rand(0, n), rand(0, n)
    pts = [
        (sin(2 * pi * j / 11) * 12.2 + rand(-2.2, 2.2), length * j / 11)
        for j in range(12)
    ]

    def scar(u, v, pts=pts, width=width, shade=shade):
        line = [(u + dx, v + dy) for dx, dy in pts]
        pen.polygon(
            line
            + [
                (a + width * sin(j * pi / 11), b)
                for j, (a, b) in enumerate(reversed(line))
            ],
            shade,
        )
        if width > 6:
            pen.line(line, shade + 36, width=2)

    tile(x, y, max(length, 32), scar)

masks = Image.merge(
    "RGBA",
    [
        q.resize((size, size), Image.Resampling.LANCZOS)
        for q in (main, canopy, bark, cut)
    ],
)
(Path(__file__).resolve().parent.parent / "assets" / "leaves.rgba").write_bytes(
    masks.tobytes()
)
