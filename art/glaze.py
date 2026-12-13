"""Bake OVERSLOP's seamless material masks with Python and Pillow."""

from math import cos, sin, tau
from pathlib import Path
from random import Random

from PIL import Image, ImageDraw

N = 256
seed = Random(3702)
rand = seed.uniform
masks = [Image.new("L", (N, N), 128) for _ in range(4)]
pens = [ImageDraw.Draw(mask) for mask in masks]


def daub(i, points, pigment, width=0):
    for x in (-N, 0, N):
        for y in (-N, 0, N):
            shape = [(round(u + x), round(v + y)) for u, v in points]
            if width:
                pens[i].line(shape, pigment, width=width)
            else:
                pens[i].polygon(shape, pigment)


# The saw marks follow the grain and curl around the knots.
for j in range(160):
    x, y, phase = rand(0, N), rand(0, N), rand(0, tau)
    daub(
        0,
        [
            (x + k, y + 2.4 * sin(phase + k * 0.061) + sin(k * 0.21))
            for k in range(0, seed.randint(12, 92), 2)
        ],
        seed.choice([45, 76, 92, 112, 160, 182, 211]),
        1 + (j % 7 == 0),
    )
for j in range(9):
    x, y = rand(0, N), rand(0, N)
    for size, value in ((16, 91), (11, 185), (7, 52)):
        daub(
            0,
            [
                (x + size * cos(a), y + size * 0.32 * sin(a))
                for a in (k * tau / 16 for k in range(17))
            ],
            value,
            1,
        )

# Salt runoff, chipped enamel and the fine sun-facing lip of an exposed flake.
for j in range(345):
    x, y, s = rand(0, N), rand(0, N), rand(0.4, 3.7)
    if j < 83:
        daub(
            1,
            [
                (x - s, y),
                (x + s, y),
                (x + s * 0.3, y + rand(9, 53)),
                (x - s * 0.6, y + 9),
            ],
            seed.randint(82, 119),
        )
    edge = [
        (x - s, y),
        (x + 0.4 * s, y - s),
        (x + 1.6 * s, y),
        (x + s * 0.32, y + 0.83 * s),
    ]
    daub(1, [(a, b + 1) for a, b in edge], 212)
    daub(1, edge, seed.randint(28, 108))

# Offcut stone on the old road. Fill only part of the tile so the base dirt
# comes through. The shader breaks up the courses along the eroded margins.
for row in range(11):
    step = N / 11
    y = row * step
    n = seed.randint(6, 10)
    for j in range(n):
        x = (j + 0.42 * (row % 2)) * N / n
        w, h = N / n - rand(1.3, 4), step - rand(1.4, 4)
        shape = [
            (x + 3, y),
            (x + w - 5, y + rand(-1, 2)),
            (x + w, y + 6),
            (x + w - 2, y + h - 2),
            (x + w * 0.44, y + h),
            (x + 3, y + h - 2),
            (x, y + 4),
        ]
        daub(2, shape, seed.randint(119, 165))
        daub(2, shape[:3], 192, 2)
        daub(2, shape[3:6], 53, 2)
        if j % 3 == 0:
            daub(2, [(x + 3, y), (x + w * 0.4, y + 6), (x + w * 0.33, y + 11)], 84, 1)

# A single repeating octave. The sky, shadows and stone all read this tile
# with different projections, keeping the soft derivatives across the join.
side = 16
knots = [[rand(0, 255) for _ in range(side)] for _ in range(side)]


def interp(a, b, f):
    return a + (b - a) * f * f * (3 - 2 * f)


def sample(u, v):
    i, j = int(u), int(v)

    def at(y):
        row = knots[y % side]
        return interp(row[i], row[(i + 1) % side], u - i)

    return round(interp(at(j), at(j + 1), v - j))


masks[3].putdata(
    [sample(x * side / N, y * side / N) for y in range(N) for x in range(N)]
)
(Path(__file__).resolve().parents[1] / "assets" / "glaze.rgba").write_bytes(
    Image.merge("RGBA", masks).tobytes()
)
