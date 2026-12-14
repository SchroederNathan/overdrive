"""Small tile of mineral relief prints for the cliff faces. Bake with Pillow.

R is the old shell bed. G is a branched quartz fault. B lays down short
pen strokes in the shade. A is lichen. Mid grey leaves the base untouched.
"""

from math import cos, exp, sin, tau
from pathlib import Path
from random import Random

from PIL import Image, ImageDraw

W, H, SCALE = 256, 128, 4
rng = Random(34116)
rand = rng.uniform
layers = [Image.new("L", (W * SCALE, H * SCALE), 128) for _ in range(4)]
pens = [ImageDraw.Draw(img) for img in layers]


def print_mark(channel, points, color, width=0):
    for u in (-W, 0, W):
        for v in (-H, 0, H):
            shape = [
                (round((x + u) * SCALE), round((y + v) * SCALE)) for x, y in points
            ]
            if width:
                pens[channel].line(
                    shape, color, width=round(width * SCALE), joint="curve"
                )
            else:
                pens[channel].polygon(shape, color)


def fossil(x, y, r, spiral):
    phase = rand(0, tau)
    squash = rand(0.713, 0.966)

    def at(t, k=1.0):
        a, b = r * k * cos(t), r * k * sin(t) * squash
        return x + a * cos(phase) - b * sin(phase), y + a * sin(phase) + b * cos(phase)

    def stroke(path, color, width):
        print_mark(0, [(u + 0.67, v - 0.73) for u, v in path], 223, width + 0.53)
        print_mark(0, path, color, width)

    if spiral:

        def coil(t):
            return at(t, exp(0.184 * t))

        angles = [(i / 80.0 - 2.42) * tau for i in range(195)]
        path = [coil(t) for t in angles]
        print_mark(0, [coil(-i * tau / 120) for i in range(121)], 163)
        for j in range(33):
            a = -j * tau / 23
            shape = [
                at(a + 0.11 * sin(i * 0.628), exp(0.184 * a) * (0.34 + 0.126 * i))
                for i in range(6)
            ]
            stroke(shape, 69, 0.49 if j > 18 else 0.826)
        stroke(path, 26, 1.07)
        stroke([coil(0.0), coil(-tau)], 54, 0.96)
    else:
        base = at(-tau * 0.25, 0.49)
        rim = [at(0.251 + 0.106 * i, 1.0 - 0.048 * (i % 2)) for i in range(26)]
        print_mark(0, [base, *rim], 177)
        stroke([base, *rim, base], 43, 0.93)
        for i in range(2, 24, 3):
            stroke([base, rim[i]], 62, 0.749)


# A few partial valves, fractured ribs and grains fill the gaps. Overlap
# over the tile edge is intentional, so no panel border survives in-game.
for i in range(94):
    x, y, r = rand(0, W), rand(0, H), rand(0.59, 2.79)
    grain = [
        (x - r, y - 0.34 * r),
        (x + 0.16 * r, y - r),
        (x + 0.81 * r, y - 0.13 * r),
        (x + 0.61 * r, y + 0.45 * r),
        (x - r, y + 0.21 * r),
    ]
    print_mark(0, grain, 63)
    print_mark(0, grain[1:4], 207, 0.776)

for j in range(3):
    for i in range(6):
        x = (i + 0.48 * (j % 2) + rand(-0.15, 0.153)) * W / 6
        y = (j + rand(0.268, 0.735)) * H / 3
        spiral = (i + j * 2) % 3 != 1
        fossil(x, y, rand(12.6, 20.1) if spiral else rand(7.0, 13.6), spiral)


def quartz(path, width):
    print_mark(1, [(x, y + 1.166) for x, y in path], 32, width + 0.91)
    print_mark(1, path, 239, width)


for y in (23, 95):
    path = []
    for j in range(33):
        x = j * W / 32
        z = y + 13 * sin(x * tau / W) + 7 * sin(2 * tau * x / W + 0.48)
        if j % 32:
            z += rand(-4.4, 4.6)
        path.append((x, z))
        if j % 4 == 2:
            branch = [(x, z)]
            side = rng.choice([-1, 1])
            for _ in range(rng.randint(3, 6)):
                x += rand(-4, 6)
                z += side * rand(2.0, 6.0)
                branch.append((x, z))
            quartz(branch, 0.82)
        if j % 3:
            print_mark(
                1, [(x - 4, z), (x, z + rand(3, 8)), (x + 4, z)], rng.randint(153, 211)
            )
    quartz(path, 1.693)

for _ in range(45):
    x, y = rand(0, W), rand(0, H)
    slant = rand(-1.46, -0.69)
    for j in range(rng.randint(2, 7)):
        w = rand(1.06, 6.0)
        a, b = x + j * rand(1.63, 2.13), y + rand(-1.08, 0.82)
        print_mark(
            2, [(a, b), (a + w, b + w * slant)], rng.randint(6, 82), rand(0.51, 1.07)
        )

for _ in range(36):
    x, y = rand(0, W), rand(0, H)
    for j in range(rng.randint(4, 16)):
        u, v, r = x + rand(-11, 11), y + rand(-5, 5), rand(0.91, 4.21)
        shape = [
            (u + r * cos(t), v + 0.74 * r * sin(t))
            for t in (tau * i / 7 for i in range(7))
        ]
        print_mark(3, [(a + 0.72, b - 0.84) for a, b in shape], 46)
        print_mark(3, shape, rng.randint(171, 235))

tile = Image.merge("RGBA", [p.resize((W, H), Image.Resampling.BOX) for p in layers])
(Path(__file__).resolve().parents[1] / "assets" / "reef.rgba").write_bytes(
    tile.tobytes()
)
