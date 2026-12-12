"""Yellowjacket. Nonfunctional exterior game art in the supplied palette."""

import random
from math import cos, sin, tau

from forms import (
    AMBER,
    BLACK,
    CHROME,
    CREAM,
    CYAN,
    GRAPHITE,
    INK,
    LIGHT,
    SHELL,
    SILVER,
    box,
    decal,
    label,
    orb,
    pipe,
    rot,
    stroke,
)


def build(body, mag, key):
    # A dark reveal around the yellow shell and a rolled top edge.
    box(body, (0, 2, 0), (7, 30, 7.86), INK, 0.53, 0.13, name="Contour")
    box(body, (0, 2, 0), (7.12, 29.62, 7.75), SHELL, 0.45, 0.075, name="Yellowjacket")
    box(body, (0, 2, 3.83), (6.45, 28.7, 0.26), LIGHT, 0.10, 0.02)
    box(body, (0, 2, 3.952), (6.05, 28.25, 0.09), SHELL, 0.04, 0)
    box(body, (0, 2, -3.9), (6.1, 29.2, 0.42), AMBER, 0.17)
    for side in (-1, 1):
        x = side * 3.57
        # Hazard paint, parallel cream sash and thin key line.
        for start in (1, 4.8, 8.6, 12.4):
            decal(
                body,
                [(x, start, 0), (x, start + 2.05, 0), (x, start + 4.44, 3.38), (x, start + 2.39, 3.38)],
                BLACK,
            )
        for start, w in ((-12, 2.25), (-9, 0.55)):
            decal(
                body,
                [
                    (x, start + 6.4, -3.36),
                    (x, start + w + 6.4, -3.36),
                    (x, start + w, 3.39),
                    (x, start, 3.39),
                ],
                CREAM,
            )
        box(body, (x, 8.65, -0.02), (0.06, 15.55, 0.095), INK, 0, 0)
        box(body, (x, -1.0, 1.69), (0.20, 6.3, 3.05), INK, 0.09, 0.03)
        box(body, (x * 1.027, -1, 1.69), (0.08, 5.8, 2.62), SILVER, 0.04, 0.02)
        box(body, (x * 1.04, -1, 1.69), (0.14, 5.47, 2.30), BLACK, 0.06, 0.02)
        box(body, (x * 1.06, -1.4, 1.58), (0.10, 3.9, 0.62), GRAPHITE, 0.04, 0)
        box(body, (x * 1.077, -1.45, 1.76), (0.045, 3.65, 0.07), CHROME, 0, 0)
        for y, z, r in [(-11.2, -1.74, 0.43), (3.6, -1.58, 0.48), (15.25, -2, 0.74), (15.56, 2.9, 0.3)]:
            pipe(body, (x, y, z), (x + side * 0.2, y, z), r, GRAPHITE, 12, 0.07)
            pipe(body, (x + side * 0.2, y, z), (x + side * 0.23, y, z), r * 0.58, INK, 6, 0, 0)
            box(body, (x + side * 0.24, y, z), (0.04, r * 0.84, 0.07), SILVER, 0, 0, rot(x=31))
        box(body, (x, 10.45, -1.6), (0.33, 3.7, 0.91), INK, 0.14)
        box(body, (x * 1.04, 10.3, -1.46), (0.33, 3.45, 0.64), GRAPHITE, 0.15)
        pipe(body, (x, 8.52, -1.5), (x * 1.15, 8.52, -1.5), 0.78, GRAPHITE, 8, 0.09)
        box(body, (x * 1.16, 8.52, -1.38), (0.045, 1, 0.12), SILVER, 0, 0)
        box(body, (x, -2.7, -2.45), (0.035, 2.4, 0.14), AMBER, 0, 0)
        # Painted wear deliberately concentrated at corners.
        rng = random.Random(31)
        for i in range(65):
            y = rng.uniform(-12, 16)
            z = rng.choice([-1, 1]) * (3.34 - rng.random() ** 3 * 1.5)
            w = rng.uniform(0.08, 0.53)
            decal(
                body,
                [(x * 1.002, y, z), (x * 1.002, y + w, z + 0.05), (x * 1.002, y + w * 0.28, z + 0.12)],
                rng.choice([AMBER, CREAM, GRAPHITE]),
            )
    label(body, "MAC–10", (-3.6, 0.5, -1.58), 1.10, rot(90, 0, -90), BLACK, 0.9)
    # The stripes turn over the edge so they read from the play camera.
    for start, w in ((-12, 2.25), (-9, 0.55)):
        decal(
            body,
            [
                (-2.94, start, 4.01),
                (2.94, start + 3.5, 4.01),
                (2.94, start + w + 3.5, 4.01),
                (-2.94, start + w, 4.01),
            ],
            CREAM,
        )
    for y in (4, 7, 10):
        decal(
            body,
            [
                (-2.98, y - 1, 4.01),
                (-2.98, y + 0.52, 4.01),
                (2.98, y + 3.32, 4.01),
                (2.98, y + 1.8, 4.01),
            ],
            BLACK,
        )
    box(body, (0, 5.68, 4.04), (1.73, 14.95, 0.18), INK, 0.085, 0.02)
    box(body, (0, 5.68, 4.12), (0.8, 14.52, 0.08), GRAPHITE, 0.04, 0)
    for z, r, col in [
        (4.16, 1.16, INK),
        (4.42, 0.92, SILVER),
        (4.58, 1.39, BLACK),
        (5.45, 1.2, GRAPHITE),
    ]:
        pipe(key, (0, 9.2, z), (0, 9.2, z + (0.94 if z == 4.58 else 0.28)), r, col, 16, 0.085)
    for i in range(16):
        a = i * tau / 16
        pipe(
            key,
            (1.37 * cos(a), 9.2 + 1.37 * sin(a), 4.69),
            (1.37 * cos(a), 9.2 + 1.37 * sin(a), 5.39),
            0.083,
            SILVER,
            6,
            0,
            0,
        )
    for y, w, h in [(-10.88, 5.32, 1.7), (15.53, 3.1, 1.55)]:
        box(body, (0, y, 4.18), (w, 2, 0.54), GRAPHITE, 0.18)
        for s in (-1, 1):
            box(body, (s * (w * 0.5 - 0.38), y, 4.5 + h * 0.4), (0.63, 1.6, h), BLACK, 0.19)
            box(
                body,
                (s * (w * 0.5 - 0.38), y - 0.805, 4.7 + h * 0.44),
                (0.32, 0.08, 0.53),
                CREAM,
                0.035,
                0.02,
            )
    box(body, (0, 15.4, 5.13), (0.48, 0.81, 1.6), INK, 0.12)
    box(body, (0, 15, 5.73), (0.38, 0.12, 0.41), CYAN, 0.045, 0)
    # Back cap, bail and rails.
    box(body, (0, -13.33, 0), (6.25, 1.13, 7.34), BLACK, 0.45, 0.085)
    box(body, (0, -13.94, 0), (5.52, 0.45, 6.44), GRAPHITE, 0.21)
    box(body, (0, -14.18, 0.15), (4.65, 0.23, 5.28), INK, 0.1)
    for i in (-1, 1):
        box(body, (i * 1.36, -14.28, 2.23), (1.15, 0.11, 0.28), SHELL, 0.049, 0.02)
    for z in (-1.57, -0.79, 0, 0.79, 1.57):
        box(body, (0, -14.29, z), (4.2, 0.21, 0.33), GRAPHITE, 0.095, 0.025)
    for s in (-1, 1):
        x = s * 3.97
        stroke(
            body,
            [(x, -4, 3.44), (x, -14, 3.44), (x, -15.16, 2.27), (x, -15.16, -4.72)],
            0.48,
            BLACK,
            0.075,
        )
        for y, z in [(-14, 3.44), (-15.16, 2.27)]:
            orb(body, (x, y, z), (0.5, 0.49, 0.49), GRAPHITE, 0.015)
        pipe(body, (x, -14, -3.66), (x + s * 0.51, -14, -3.66), 1, GRAPHITE, 10, 0.12)
        pipe(body, (x + s * 0.51, -14, -3.66), (x + s * 0.55, -14, -3.66), 0.47, INK, 8)
        box(body, (x, -14.94, -4.25), (1.07, 2.43, 2.89), BLACK, 0.32)
        pipe(body, (x, -13.97, 3.82), (x, -4.7, 3.82), 0.09, CHROME, 6, 0, 0)
    box(body, (0, -15.4, -4.84), (8.61, 0.95, 1.46), GRAPHITE, 0.31)
    # Bold, short nose with a graphic inset.
    for y, end, r, c in [
        (16.9, 17.65, 2.6, BLACK),
        (17.6, 20.4, 1.86, SILVER),
        (20.2, 24.7, 1.49, GRAPHITE),
        (24.6, 24.9, 1.32, INK),
    ]:
        pipe(body, (0, y, 0), (0, end, 0), r, c, 16, 0.11, 0.06)
    for i in range(5):
        y = 17.6 + i * 0.52
        pipe(body, (0, y, 0), (0, y + 0.25, 0), 2, BLACK, 16, 0.065, 0.025)
    for s in (-1, 1):
        box(body, (s * 1.45, 22.52, 0), (0.13, 2.7, 0.72), INK, 0.06, 0.02)
    # Grip silhouette and loop.
    box(body, (0, -1.35, -9.37), (5.1, 7.4, 12.03), BLACK, 0.8)
    box(body, (0, -0.65, -9.68), (5.23, 5.46, 11.6), SHELL, 0.42)
    box(body, (0, -1.2, -15.14), (5.55, 7.37, 0.94), AMBER, 0.31)
    stroke(body, [(0, 1, -8.9), (0, 6.7, -8.9), (0, 8.21, -7.61), (0, 8.21, -3.67)], 0.45, AMBER, 0.08)
    stroke(body, [(0, 4.06, -3.45), (0, 4.46, -5.72), (0, 5.21, -6.85)], 0.48, BLACK)
    box(mag, (0, 0, 0.24), (4.28, 5.26, 15.7), BLACK, 0.27, 0.09, name="Cassette")
    for s in (-1, 1):
        box(mag, (s * 2.13, 0, 0.34), (0.13, 4.36, 14.69), GRAPHITE, 0.06, 0.02)
        for y in (-1.38, 1.38):
            box(mag, (s * 2.22, y, 1.27), (0.09, 0.34, 11.74), INK, 0.04, 0.025)
    box(mag, (0, 0, -7.48), (4.75, 5.8, 0.91), BLACK, 0.29, 0.085)
    for i in range(3):
        box(
            mag,
            (0, 0, -3.35 + 1.26 * i),
            (4.58 + 0.06 * i, 5.63 + 0.08 * i, 1.86),
            "D3B892",
            0.21,
            0.04,
            rot(x=9 * (-1) ** i, y=-6 + i * 4),
            name="Tape",
        )
    box(mag, (0, 0, 7.66), (4.48, 5.4, 0.57), SILVER, 0.17)
