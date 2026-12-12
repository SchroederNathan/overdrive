"""Bake four wrapping pen-and-wash masks for Overdrive. Run with uv run --with pillow."""

from math import cos, sin
from pathlib import Path
from random import Random

from PIL import Image, ImageDraw

N = 512
r = Random(1276)
rand = r.uniform
channels = [Image.new("L", (N, N), 128) for _ in range(4)]
ink = [ImageDraw.Draw(ch) for ch in channels]


def mark(channel, points, value, width=0):
    # Draw over all intersected edges, preserving each stroke at the repeat.
    us, vs = zip(*points, strict=True)
    xs = range(int(-max(us) // N) + 1, int((N - min(us)) // N) + 1)
    ys = range(int(-max(vs) // N) + 1, int((N - min(vs)) // N) + 1)
    for i in xs:
        for j in ys:
            path = [(x + N * i, y + N * j) for x, y in points]
            if width:
                ink[channel].line(path, value, width=width)
            else:
                ink[channel].polygon(path, value)


def wash(channel, count, size, height, amount):
    for _ in range(count):
        x, y, w = rand(0, N), rand(0, N), rand(1, size)
        slope = rand(-0.25, 0.25)

        def point(t, w=w, x=x, y=y, slope=slope):
            a = w * cos(t) * rand(0.4, 1.0)
            return x + a, y + a * slope + w * height * sin(t) * rand(0.35, 1.0)

        mark(
            channel,
            [point(i * 0.7) for i in range(9)],
            r.randint(128 - amount, 128 + amount),
        )


# Pale splintered rock with linked fissures and hairline abrasion.
wash(0, 600, 29, 0.35, 18)
wash(0, 2200, 8, 0.48, 21)
for n in range(49):
    x, y = rand(0, N), rand(0, N)
    vertical = n % 3 == 0
    a = rand(-0.23, 0.23) if not vertical else rand(1.13, 2.1)
    width = rand(1.0, 3.7)
    for _ in range(r.randint(3, 8)):
        d = rand(4, 19)
        u = x + d * cos(a) + rand(-2, 2)
        v = y + d * sin(a) + rand(-2, 2)
        mark(0, [(x, y - 1), (u, v - 1)], 195, 2)
        mark(0, [(x, y), (u, v)], r.randint(18, 69), max(1, round(width)))
        if r.random() < 0.31:
            mark(0, [(x, y), (x - 4, y + 8), (x - 3, y + 12)], 64, 1)
            mark(0, [(x, y), (x + 8, y + 2), (x + 3, y + 5)], 82)
        width *= 0.8
        x, y = u, v

# Sunken pebbles, grit, and short drag marks on the trail.
wash(1, 530, 27, 0.77, 22)
wash(1, 2900, 7, 0.58, 25)
for _ in range(415):
    x, y, s = rand(0, N), rand(0, N), rand(0.6, 4.8)
    mark(
        1,
        [
            (x - s, y),
            (x, y - s * 0.81),
            (x + s, y - s * 0.79),
            (x + 1.4 * s, y + 0.21 * s),
            (x, y + s * 0.44),
        ],
        r.randint(28, 88),
    )
    mark(
        1,
        [
            (x - 0.87 * s, y - 0.17 * s),
            (x, y - 0.88 * s),
            (x + s, y - 0.79 * s),
            (x + s * 0.64, y - 0.19 * s),
        ],
        r.randint(144, 206),
    )
for _ in range(71):
    x, y = rand(0, N), rand(0, N)
    mark(
        1,
        [(x, y), (x + 2, y + 6), (x + rand(2, 7), y + rand(9, 21))],
        r.randint(70, 106),
        1,
    )

# Groups of crosshatching with irregular interruptions and paint chips.
wash(2, 1400, 12, 0.19, 22)
for _ in range(115):
    x, y = rand(0, N), rand(0, N)
    for i in range(r.randint(3, 10)):
        h = rand(3, 15)
        mark(2, [(x + i * 3, y), (x + i * 3 - h * 0.59, y + h)], r.randint(40, 86), 1)
for _ in range(127):
    x, y = rand(0, N), rand(0, N)
    w = rand(3, 29)
    mark(
        2,
        [(x, y), (x + w, y + 1), (x + w * 0.42, y + rand(1, 4))],
        r.choice([50, 70, 191, 207]),
    )

# Scumbled patches of moss, leaf litter and stippled half-tones.
wash(3, 710, 27, 0.93, 32)
wash(3, 1500, 9, 0.83, 39)
for _ in range(3000):
    x, y = rand(0, N), rand(0, N)
    a = rand(-1.0, 1.0)
    h = rand(1, 9)
    mark(3, [(x, y), (x + rand(1, 4), y), (x + h * a, y + h)], r.randint(58, 181))

data = Image.merge("RGBA", channels).tobytes()
assert len(data) == 4 * N * N
(Path(__file__).resolve().parent.parent / "assets" / "surfaces.rgba").write_bytes(data)
