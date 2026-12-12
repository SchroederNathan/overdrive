"""Overdrive enamel props. Run in a fresh Blender 5.2 session.

The same triangles appear in first person and the shop prints. Face attribute
joint selects the frame, the floating power cell or a moving accent. The
models are drawn in profile, then turned to camera-forward (+Y) for the rig.
"""

import struct
import sys
from math import cos, pi, sin, tau
from pathlib import Path

import bpy
import numpy as np
from mathutils import Matrix

sys.path.insert(0, str(Path(__file__).resolve().parent))
from store import OUT, begin, box, fin, finish, kit, print_icon, tube

INK, BLACK, GREY, STEEL, IVORY = "111731", "273149", "4F6075", "9AAEC1", "FFF3CC"
YELLOW, LEMON, ORANGE, RUST = "FFC219", "FFEB77", "FF641B", "BD3720"
TEAL, AZURE, CYAN, MINT, PURPLE = "0E7097", "15BADA", "25F4FF", "AAFFF5", "BC6DFF"
WOOD, AMBER, GRAIN, BRASS, RED = "913D28", "D8783B", "FFB462", "E3A33A", "EC2436"
SIDES = (-1, 1)
# These almost identical ivory inks are the three active pip markers
# read by gearPaint. Preserve the low byte when editing their materials.
PIPS = ("FDFED4", "FDFED5", "FDFED6")
NAMES = ("Arc Comet", "Solar Flare", "Void Prism", "Sidewinder", "Wildfire", "Fang", "Breacher-12")


def joint(index):
    begin.__globals__["joint"] = index


def band(x, end, z, r, c, n=12, y=0):
    tube((x, y, z), (end, y, z), r, c, n=n)


def studs(x, z, y, r, accent=STEEL):
    for s in SIDES:
        for depth, size, paint in [(0, r, INK), (0.12, 0.7 * r, accent), (0.21, 0.34 * r, BLACK)]:
            tube((x, s * (y + depth), z), (x, s * (y + depth + 0.14), z), size, paint, n=6)


def stripe(x, z, y, w, h, shift, c=IVORY):
    for s in SIDES:
        fin([(x, z), (x + w, z), (x + w + shift, z + h), (x + shift, z + h)], s * y, 0.09, c)


def gauge(x, z, scale=1):
    box(x, 0, z, 4.2 * scale, 5.32 * scale, 0.37, INK, 0.19)
    for i, c in enumerate(PIPS):
        box(
            x,
            (i - 1) * 1.39 * scale,
            z + 0.19,
            2.95 * scale,
            0.83 * scale,
            0.18,
            c,
            0.16,
            turn=-0.2,
        )


def hashes(x, z, depth, c):
    for s in SIDES:
        for i in range(4):
            w = 1.48 + 0.42 * (3 - i)
            box(x + i * 0.24, depth * s, z - 0.52 * i, w, 0.16, 0.22, c, tilt=0.1)


def grip(c=BLACK):
    fin([(-2.8, -3), (2.5, -3), (5, -14), (4, -16), (-1, -16), (-2, -15)], 0, 4.95, INK)
    for s in SIDES:
        fin([(-2.5, -5), (2, -5), (4.4, -14), (-1.4, -14)], s * 2.5, 0.27, c)
        for i in range(4):
            box(0.73 + i * 0.2, s * 2.68, -7.1 - i * 1.35, 3.35, 0.16, 0.42, BLACK, tilt=-0.12)
    studs(0.9, -12.9, 2.64, 0.5)


def visor(x, z, r, lens):
    box(x, 0, z - r - 0.7, 9, 4, 1.9, INK, 0.38)
    box(x, 0, z - r, 6.3, 3, 1.9, GREY, 0.33)
    for a, b, w, c in [
        (-5.3, -3.7, 1.03, BLACK),
        (-3.8, 3.8, 0.78, GREY),
        (-2.8, -2.3, 0.86, STEEL),
        (-1.6, 1.1, 0.88, BLACK),
        (2.6, 3.4, 0.9, STEEL),
        (3.4, 5.3, 1.03, INK),
        (4.8, 5.46, 0.89, STEEL),
        (5.4, 5.61, 0.76, INK),
        (5.59, 5.66, 0.62, lens),
    ]:
        band(x + a, x + b, z, r * w, c, 16)
    for s in SIDES:
        box(x, s * r * 0.85, z, 1.39, 0.32, 0.54, lens, 0.1)
    band(x + 5.64, x + 5.7, z + r * 0.196, r * 0.12, IVORY, 8, r * 0.22)
    box(x - 0.9, 0, z + r * 0.86, 1.88, 2.12, 0.59, INK, 0.15)


def comet():
    grip(WOOD)
    # Hollow enamel tail with a triangular window and double cream sash.
    fin([(4, 2.6), (20, 2.1), (20, -0.3), (6, -1.8)], 0, 5.25, TEAL)
    fin(
        [(17, 1.1), (20.4, 1.1), (20.4, -6.4), (19, -7.7), (6, -2), (7, -1.8), (17.6, -5.2)],
        0,
        4.6,
        AZURE,
    )
    box(20.2, 0, -2.4, 1.78, 5.65, 10.3, BLACK, 0.44)
    box(12.5, 0, 2.05, 15.8, 5.2, 0.95, AZURE, 0.38)
    stripe(9, 0.23, 2.65, 3.4, 2.24, 2.9)
    box(-6.8, 0, -0.15, 26, 6.74, 7.65, INK, 0.85)
    box(-6.9, 0, 0.21, 25.5, 6.96, 6.65, AZURE, 0.87)
    fin([(-17, -1.5), (-6, -1.5), (-4, -5), (-4, -7), (-16, -7)], 0, 6.65, TEAL)
    for side in SIDES:
        fin([(-4, -3.15), (6, -3.15), (6, 3.4), (0.2, 3.4)], side * 3.52, 0.15, ORANGE)
        box(-12, side * 3.54, 1, 10, 0.17, 2.69, TEAL)
        for n in range(3):
            box(-14 + n * 2.43, side * 3.66, 1, 1.7, 0.16, 0.77, PIPS[n])
    for start, w in [(-6.85, 1.2), (-4.6, 2.9)]:
        stripe(start, -3.08, 3.63, w, 6.51, 5.3)
    studs(3.85, -1.5, 3.61, 0.76)
    studs(-16.6, -1.62, 3.62, 0.68)
    box(-6, 0, 3.95, 24.7, 4.73, 1.37, BLACK, 0.3)
    for i in range(11):
        box(-15.5 + i * 1.91, 0, 4.78, 1.13, 5.26, 0.53, GREY, 0.13)
    visor(-3.5, 7.54, 2.24, ORANGE)
    box(11.2, 0, 2.62, 9.3, 4, 0.47, TEAL, 0.26)
    for i in range(4):
        box(8.2 + i * 1.8, 0, 2.87, 0.81, 4.21, 0.22, BLACK, 0.06, turn=-0.34)
    hashes(2.37, 2.91, 3.65, RUST)
    studs(17.84, 1.17, 2.72, 0.59)
    studs(-5.03, -1.47, 3.55, 0.44)
    stripe(-15.8, -5.4, 3.39, 1.31, 2.24, 1.7, BLACK)
    stripe(-13.64, -5.4, 3.39, 1.31, 2.24, 1.7, BLACK)
    band(-43, -19, 0.4, 2.65, BLACK)
    for pos, w, r, c in [
        (-44, 4, 1.97, ORANGE),
        (-40, 3, 1.47, GREY),
        (-37, 2, 2.18, INK),
        (-35, 14, 3.19, TEAL),
        (-21, 3, 3.58, BLACK),
    ]:
        band(pos, pos + w, 0.4, r, c)
    for i in range(8):
        band(-34 + 1.62 * i, -33.35 + 1.62 * i, 0.4, 3.56, AZURE)
    for side in SIDES:
        box(-27, side * 3.2, 0.21, 15, 0.7, 1.75, INK, 0.35)
        box(-27, side * 3.58, 0.21, 13, 0.26, 0.8, ORANGE, 0.1)
    band(-36, -35, 0.42, 3.9, BLACK)
    box(-35, 0, 4.13, 2.1, 2.4, 4.52, BLACK, 0.22)
    box(-35, 0, 6.13, 1.42, 1.44, 1.1, CYAN)
    joint(1)
    fin(
        [(-15.7, -5), (-6.9, -5), (-7.9, -13), (-10, -20), (-18.48, -17.52), (-16, -12)],
        0,
        4.49,
        GREY,
    )
    for s in SIDES:
        for i in range(3):
            box(-14.32 + 2.35 * i, s * 2.28, -12.1, 1.1, 0.19, 9.23, BLACK, tilt=1.13)
    stripe(-17.5, -16.38, 2.45, 8.66, 1.15, 0.27, YELLOW)
    joint(2)
    box(-3, -3.74, 1.9, 5, 0.7, 0.78, INK, 0.18)
    box(-2, -4.19, 1.9, 1.67, 0.52, 0.53, CYAN)


def flare():
    grip(RUST)
    box(0.28, 0, -1.8, 7.92, 6.03, 4.7, BLACK, 0.68)
    box(2.5, 0, -2.34, 4.2, 6.17, 1.12, RUST, 0.21)
    gauge(-5, 7.52)
    for i in range(4):
        box(-10 - i * 1.48, 0, 6.27, 0.75, 3.95, 0.44, STEEL, 0.08)
    for i in range(3):
        box(2 + i * 1.43, 0, 5.53, 0.83, 5.4, 0.13, BLACK, 0.05, turn=-0.31)
    stripe(15, -0.05, 2.78, 1.84, 3.17, 2.61, IVORY)
    stripe(17.63, -0.05, 2.79, 0.68, 3.17, 2.61, IVORY)
    hashes(-2.3, 4.18, 3.62, RUST)
    studs(18.27, -1.89, 2.8, 0.74)
    fin([(4, 3.6), (22, 3.1), (23, -6), (20, -7.3), (12, -2), (4, -2)], 0, 5.48, ORANGE)
    box(21.4, 0, -2, 2.5, 6.04, 11.3, INK, 0.31)
    for s in SIDES:
        box(10, s * 2.78, 0.2, 11, 0.5, 2.25, RUST, 0.22)
        box(12, s * 3.02, 0.2, 3.1, 0.16, 1.5, YELLOW)
    box(-9, 0, 2.8, 31, 7.1, 5.44, ORANGE, 0.81)
    box(-8, 0, 5.52, 24, 4.48, 1.2, BLACK, 0.29)
    box(-5, 0, 6.72, 6, 5.55, 1.35, GREY, 0.2)
    box(-4, 0, 6.91, 4.22, 5.74, 0.66, LEMON)
    studs(2, 2.2, 3.6, 1.29)
    # Pulse wheel with glowing inset scallops. The whole wheel spins on a cast.
    band(-22.9, -20, -2.2, 8.45, BLACK, 16)
    band(-23.7, -21.7, -2.2, 8.22, ORANGE, 16)
    band(-7.95, -5.45, -2.2, 8.63, ORANGE, 16)
    band(-5.7, -5, -2.2, 7.97, BLACK, 16)
    band(-5.3, -4.7, -2.2, 5.72, GREY, 16)
    band(-5, -4.53, -2.2, 4.25, INK, 16)
    band(-4.6, -4.37, -2.2, 3.4, RUST, 16)
    band(-4.41, -4.23, -2.2, 2.63, YELLOW, 16)
    for i in range(8):
        a = i * tau / 8
        band(-5.2, -4.44, -2.2 + 6.9 * sin(a), 0.45, LEMON, 6, 6.9 * cos(a))
    band(-43, -22, 0.3, 4.59, BLACK, 16)
    for i in range(6):
        band(-38 + i * 2.59, -37.1 + i * 2.59, 0.3, 4.97, ORANGE, 16)
    band(-43, -40, 0.3, 5.18, GREY, 16)
    band(-43.2, -42.9, 0.3, 3.85, INK, 16)
    for s in SIDES:
        box(-31.5, s * 4.7, 0.25, 15, 0.8, 1.49, ORANGE, 0.26)
        box(-31.5, s * 5.1, 0.37, 12, 0.27, 0.69, LEMON, 0.1)
    joint(1)
    band(-21, -7, -2.2, 7.7, BLACK, 16)
    for i in range(8):
        a = i * tau / 8
        y, z = 5.7 * cos(a), -2.2 + 5.7 * sin(a)
        for x, w, r, c in [
            (-21, 14, 2.48, GREY),
            (-19.7, 11.6, 2.68, INK),
            (-18.7, 9.42, 2.81, RUST),
            (-12.5, 2.7, 2.97, YELLOW),
        ]:
            band(x, x + w, z, r, c, 10, y)
    joint(2)
    for s in SIDES:
        box(-14, s * 4.12, 4.64, 12, 1.27, 3.14, ORANGE, 0.36)
        for i in range(4):
            stripe(-18 + i * 2.09, 3.38, 4.79, 1.09, 2.6, 1.49, INK)


def prism():
    grip(GREY)
    fin(
        [(-9, 3.46), (20, 3.46), (22, 0), (22, -6), (18, -6), (17, -1), (3, -1), (3, -4), (-9, -4)],
        0,
        6,
        BLACK,
    )
    for s in SIDES:
        fin(
            [(4, 3.52), (20, 3.52), (20, 0.31), (14, 0.75), (9, -0.57), (4, 0.24)],
            s * 3.04,
            0.25,
            STEEL,
        )
        box(10, s * 3.25, 1.45, 6.38, 0.32, 0.62, CYAN)
    box(-9, 0, 0.2, 27, 6.6, 8, INK, 0.9)
    box(-8, 0, 0.35, 26, 7.09, 7.2, GREY, 0.9)
    stripe(-6, -3, 3.62, 3, 6.8, 4, BLACK)
    stripe(-6, -3, 3.67, 0.59, 6.8, 4, YELLOW)
    stripe(-8, -3, 3.68, 0.85, 6.8, 4, YELLOW)
    studs(2, 1, 3.68, 0.85)
    for s in SIDES:
        box(-13.42, s * 3.57, 0.03, 8.44, 0.27, 4.4, BLACK, 0.18)
        box(-13.42, s * 3.74, 0.02, 6.36, 0.24, 1.25, PURPLE, 0.12)
        box(-13.42, s * 3.87, 0.02, 5.2, 0.14, 0.55, CYAN)
    visor(-5, 8.63, 3.14, CYAN)
    gauge(6.12, 3.61)
    box(12, 0, 3.56, 6.95, 4.52, 0.46, BLACK, 0.2)
    for y in (-1.43, 1.43):
        box(11.94, y, 3.81, 6.44, 0.39, 0.16, AZURE)
    stripe(13, 1.57, 3.26, 1.54, 1.94, 1.91, BLACK)
    stripe(15.28, 1.57, 3.26, 0.83, 1.94, 1.91, BLACK)
    hashes(-0.9, 1.34, 3.66, BLACK)
    box(-14, 0, 4.53, 16, 4, 1.18, BLACK, 0.19)
    for i in range(6):
        box(-20 + i * 1.65, 0, 5.2, 0.81, 4.3, 0.67, STEEL)
    # Twin cobalt fins enclose a pulsing floating crystal.
    for z in [-3.1, 3.1]:
        box(-40, 0, z, 29.3, 4.8, 2.3, INK, 0.49)
        box(-40, 0, z, 28.6, 5.15, 1.75, GREY, 0.5)
        box(-40, 0, z, 27.31, 5.38, 0.56, CYAN, 0.22)
        for i in range(3):
            box(-51 + 1.5 * i, 0, z, 1, 5.62, 2.14, YELLOW, 0.11, tilt=0.53)
        for i in range(9):
            box(-44 + i * 1.77, 0, z, 0.84, 5.92, 2.16, BLACK, 0.18, tilt=0.3)
    joint(1)
    band(-30, -18, 0, 3.82, TEAL)
    for i in range(6):
        band(-29 + 1.8 * i, -27.8 + 1.8 * i, 0, 4.16, CYAN)
        band(-29 + 1.8 * i, -28.7 + 1.8 * i, 0, 4.33, MINT)
    joint(2)
    band(-51, -29, 0, 0.74, PURPLE, 6)
    for i in range(5):
        band(-38 + 1.84 * i, -36.93 + 1.84 * i, 0, 1.34, MINT, 6)


def sidewinder():
    grip(RED)
    fin(
        [
            (-14.6, -1.3),
            (5.2, -1.7),
            (7, -5.2),
            (3, -4.7),
            (0, -8.9),
            (-4, -9.4),
            (-8, -7),
            (-9, -4.3),
            (-14, -4),
        ],
        0,
        4.86,
        BLACK,
    )
    for s in SIDES:
        fin([(-9, -2.77), (5, -2.31), (6, -5.6), (3, -5), (-5, -4.33)], s * 2.52, 0.32, RED)
        box(-11, s * 2.38, -3.32, 5.64, 0.4, 0.6, STEEL)
    studs(2, -4.4, 2.83, 0.62)
    studs(-4.5, -3.24, 2.81, 0.44)
    band(-16.4, -8.7, -5.53, 1.79, GREY)
    band(-16.5, -15.6, -5.53, 1.98, INK)
    band(-16.7, -16.4, -5.53, 1.4, CYAN)
    joint(1)
    box(1, 0, -14, 5.7, 5.67, 4.06, BLACK, 0.6)
    box(1, 0, -15.2, 5.81, 5.82, 1.65, RED, 0.46)
    joint(2)
    box(-5, 0, 0.17, 22, 5.02, 4.9, INK, 0.49)
    box(-5, 0, 0.79, 21.47, 5.44, 4.84, RED, 0.61)
    box(-4.75, 0, 3.18, 19.57, 3.61, 0.37, "FF5350", 0.16)
    box(-5, 0, 3.47, 8, 3.1, 0.34, INK, 0.14)
    box(-5, 0, 3.71, 7, 1.2, 0.25, STEEL, 0.09)
    for s in SIDES:
        for i in range(4):
            box(1.12 + i * 1.08, s * 2.76, 0.71, 0.54, 0.27, 3.64, INK, tilt=-0.63)
            box(-14 + i * 1.13, s * 2.76, 1.51, 0.57, 0.21, 2.14, BLACK, tilt=-0.52)
        box(4, s * 1.57, 3.6, 2.04, 1.04, 1.44, BLACK, 0.26)
        box(5.08, s * 1.54, 3.77, 0.21, 0.49, 0.49, "92FF46")
    stripe(-7.2, -1.35, 2.82, 4.5, 4.24, -1.46, IVORY)
    box(-14.5, 0, 3.85, 1.34, 0.84, 1.46, INK, 0.19)
    box(-13.8, 0, 4, 0.25, 0.5, 0.72, "92FF46")
    band(5.72, 6.16, 0.71, 1.55, INK)
    band(6.11, 6.22, 0.71, 0.83, STEEL)
    band(6.21, 6.24, 0.71, 0.45, RED)
    for i, c in enumerate(PIPS):
        box(6.11, (i - 1) * 1.21, -1.37, 0.33, 0.71, 0.36, c, 0.04)
    for s in SIDES:
        for n in range(3):
            box(-6.28 + n * 1.29, s * 2.93, 0.69, 0.64, 0.16, 2.27, RED, tilt=-0.6)
        box(-2.4, s * 2.82, -0.97, 3.79, 0.18, 0.49, INK)
    studs(-0.31, 1.5, 2.84, 0.61)


def wildfire():
    grip(WOOD)
    gauge(1.32, 2.74, 0.82)
    stripe(-0.76, -2.88, 3.39, 0.67, 4.83, 2.93, WOOD)
    stripe(-2, -2.88, 3.39, 0.38, 4.83, 2.93, WOOD)
    for s in SIDES:
        tube((5.41, s * 2.14, 1.21), (12.78, s * 2.14, -5.6), 0.19, GRAIN, n=6)
        tube((6.6, s * 1.12, 0.17), (12.3, s * 1.12, -5.22), 0.11, GRAIN, n=6)
    fin(
        [(-10, 1.6), (5, 1.6), (14, -6.1), (15, -8.9), (11, -12.9), (6, -11), (1, -5), (-11, -4)],
        0,
        6.3,
        WOOD,
    )
    fin([(-11, 2.6), (4, 2.6), (8, -1), (5, -5.4), (0, -3.44), (-11, -3.44)], 0, 6.6, BRASS)
    for side in SIDES:
        f = side * 3.17
        fin([(5, -4.8), (8, -2.4), (13, -6.6), (11, -9.6), (8, -9)], f, 0.25, AMBER)
        for n in range(3):
            tube((7, f * 1.063, -4 - n), (11.41, f * 1.063, -7 - n), 0.108, WOOD, n=5)
    studs(4.21, -0.45, 3.39, 0.65)
    studs(-4, -0.8, 3.45, 0.58)
    for s in SIDES:
        band(-30.81, -4, 1.02, 1.84, BLACK, 12, s * 1.89)
        for x, w, c in [(-31.38, 1.1, INK), (-29, 1, BRASS), (-9, 1.57, BRASS), (-6, 1.69, GREY)]:
            band(x, x + w, 1.02, 2.03, c, 12, s * 1.89)
        band(-31.48, -31, 1.02, 1.39, INK, 12, s * 1.89)
    box(-15, 0, 2.43, 29, 1.23, 1.38, INK, 0.23)
    box(-8, 0, 3.12, 11, 0.62, 0.49, LEMON)
    box(-28, 0, 3.76, 1.29, 1.07, 1.33, RED)
    box(-8, -3.7, 0.19, 10.52, 1.68, 6.42, BLACK, 0.38)
    for i in range(5):
        x = -11.9 + i * 2.01
        tube((x, -4.33, -1.97), (x, -4.33, 3.12), 0.89, RED, n=10)
        tube((x, -4.33, 2.84), (x, -4.33, 4.29), 0.98, BRASS, n=10)
        tube((x, -4.33, 4.22), (x, -4.33, 4.47), 0.77, LEMON, n=10)
        tube((x, -4.33, 4.42), (x, -4.33, 4.52), 0.31, RUST, n=6)
    joint(1)
    box(-21, 0, -2.6, 13.63, 6.16, 4.37, AMBER, 0.7)
    for i in range(7):
        box(-26.14 + i * 1.67, 0, -2.9, 0.6, 6.38, 4.18, WOOD, 0.2)
    for s in SIDES:
        box(-21, 3.17 * s, -1.4, 12.6, 0.29, 0.31, GRAIN)
    joint(2)
    band(-30.2, -12, -3.81, 1.24, BLACK)
    band(-30.68, -29, -3.81, 1.43, BRASS)


def fang():
    # A prism edge, a jagged two-tone spine and stylised negative-space facets.
    tube((0, 0, -17.4), (0, 0, -3.41), 2.46, TEAL, n=10)
    for i in range(5):
        tube((0, 0, -16 + i * 2.68), (0, 0, -14.72 + i * 2.68), 2.68, INK, n=10)
    for s in SIDES:
        for i in range(5):
            box(0, s * 2.53, -15.9 + i * 2.63, 1.36, 0.31, 2.25, AZURE, tilt=1.14 * s)
    for z, r, c in [
        (-18.2, 2.68, INK),
        (-17.5, 2.73, STEEL),
        (-16.96, 2.79, CYAN),
        (-4.42, 2.7, INK),
        (-3.64, 2.92, CYAN),
    ]:
        tube((0, 0, z), (0, 0, z + 0.75), r, c, n=12)
    fin([(-5, -5), (-4, -1.26), (3, -2.2), (5, -1.1), (4, -4.4)], 0, 4.1, BLACK)
    studs(-0.7, -3.13, 2.16, 0.82, CYAN)
    joint(1)
    fin(
        [
            (-3, -1.83),
            (-3.84, 6),
            (-3.58, 11),
            (-2.07, 16.13),
            (0.1, 20.12),
            (2.71, 23.56),
            (1.37, 15.12),
            (1.86, 9.21),
            (3, 4.79),
            (2.7, -2.14),
        ],
        0,
        1.03,
        STEEL,
    )
    for side in SIDES:
        fin(
            [
                (-2.1, -1.96),
                (-2.94, 7.51),
                (-1.75, 13.62),
                (2.71, 23.56),
                (1.37, 15.12),
                (1.86, 9.21),
                (3, 4.79),
                (2.7, -2.18),
            ],
            side * 0.56,
            0.18,
            GREY,
        )
        fin(
            [
                (-0.3, 1.1),
                (-1.1, 3.18),
                (-1.05, 9.67),
                (1.52, 18.75),
                (0.12, 10.22),
                (0.27, 5.57),
                (1, 6.57),
            ],
            side * 0.68,
            0.09,
            INK,
        )
        fin(
            [
                (-3, -1.42),
                (-3.81, 6.2),
                (-3.46, 11),
                (-2.07, 16.13),
                (0.1, 20.12),
                (2.71, 23.56),
                (-1.13, 15.73),
                (-2.56, 9.69),
                (-2.06, 0.12),
            ],
            side * 0.7,
            0.08,
            CYAN,
        )
        for i in range(4):
            box(1.68, side * 0.72, 1.92 + i * 1.46, 1.4, 0.21, 0.57, INK, tilt=0.57)
            if i < 3:
                box(1.52, side * 0.87, 1.92 + i * 1.46, 0.68, 0.13, 0.31, PIPS[i], tilt=0.29)
    joint(2)
    fin([(-0.36, 2.37), (-0.64, 9.36), (1.38, 17.85), (-0.17, 9.2), (0.14, 4.28)], 0, 1.56, MINT)


def breacher():
    grip(GREY)
    # Faceted hazard enamel over a dark skeleton and luminous green tally lights.
    fin(
        [(2, 2.8), (17, 2.8), (20, 1.2), (20, -7.44), (17, -7.44), (16, -1.22), (3, -1.2)],
        0,
        5.8,
        BLACK,
    )
    for s in SIDES:
        fin([(6, 2.48), (18, 2.48), (18, 0.84), (16, -0.52), (6, -0.52)], s * 2.95, 0.18, YELLOW)
        box(11, s * 3.1, 0.23, 6, 0.14, 0.44, LEMON)
    for s in SIDES:
        band(-39, -5, 0.2, 2.16, BLACK, 12, 2.3 * s)
        band(-40, -37, 0.2, 2.4, GREY, 12, 2.3 * s)
        band(-40.2, -39, 0.2, 1.69, INK, 12, 2.3 * s)
    fin(
        [
            (-34, 1.9),
            (-29, 4.08),
            (2, 4.08),
            (6, 1.37),
            (6, -2.3),
            (2, -5),
            (-27, -4),
            (-34, -1.14),
        ],
        0,
        8.87,
        INK,
    )
    for s in SIDES:
        fin(
            [(-34, 1.7), (-29, 3.7), (0.32, 3.7), (1, -1), (-8, -3.99), (-25, -3.44), (-34, -1.28)],
            s * 4.46,
            0.47,
            YELLOW,
        )
        box(-19, s * 4.7, -2.16, 17, 0.24, 0.45, "C27428")
        box(-6.8, s * 4.8, 0.46, 9.8, 0.51, 5.12, BLACK, 0.14)
        for i in range(4):
            x = -10.23 + i * 2.15
            tube((x, s * 5, -2.46), (x, s * 5, 3.66), 0.91, RED, n=10)
            tube((x, s * 5, 2.52), (x, s * 5, 4.04), 0.96, BRASS, n=10)
            tube((x, s * 5, 3.95), (x, s * 5, 4.23), 0.69, LEMON, n=10)
        box(-7, 5.86 * s, -0.46, 10.23, 0.48, 1.48, BLACK, 0.19)
    for n in range(3):
        stripe(-28 + n * 3.2, -1.32, 4.78, 1.73, 5.12, -3.42, INK)
    studs(-13.57, -0.31, 4.76, 0.8)
    studs(2.21, 0.57, 4.52, 0.93)
    box(-15.57, 0, 4.17, 30.92, 7.1, 1.07, YELLOW, 0.53)
    for n in range(3):
        box(-25 + n * 3.45, 0, 4.84, 1.91, 7.26, 0.18, INK, 0.09, turn=-0.43)
    box(-5, 0, 5, 13, 5.42, 1.32, GREY, 0.33)
    for i in range(7):
        box(-10 + i * 1.63, 0, 5.82, 1, 5.51, 0.55, BLACK, 0.21)
    for s in SIDES:
        box(-5, s * 2.55, 7.4, 2, 0.96, 4.28, INK, 0.28)
        box(-4, s * 2.53, 7.18, 0.18, 0.42, 1.44, "A7F644")
    box(-5, 0, 9.56, 2.18, 5.68, 1.11, BLACK, 0.36)
    box(-5, 0, 9.93, 2.19, 3.77, 0.73, YELLOW, 0.17)
    for i, c in enumerate(PIPS):
        box(-3.97, (i - 1) * 1.23, 9.58, 0.38, 0.79, 0.48, c)
    for i in range(4):
        box(-16 - i * 1.44, 0, 4.87, 0.72, 4.22, 0.33, BLACK, 0.08)
    hashes(-18, 2.71, 4.76, BLACK)
    stripe(11, -0.36, 3.19, 1.51, 2.77, 1.51, BLACK)
    stripe(13.24, -0.36, 3.19, 0.65, 2.77, 1.51, BLACK)
    studs(18.09, 1.03, 3.12, 0.76)
    box(10, 0, 2.94, 12.01, 5.14, 0.63, BLACK, 0.19)
    for n in range(4):
        box(7.13 + n * 1.89, 0, 3.35, 0.7, 4.77, 0.26, GREY, 0.06)
    joint(1)
    box(-24, 0, -5.13, 14.5, 7.74, 4.83, GREY, 0.74)
    for i in range(7):
        box(-30 + i * 1.91, 0, -5.34, 1.18, 8.16, 4.83, BLACK, 0.31)
    for s in SIDES:
        box(-24, 4.22 * s, -4.78, 12, 0.36, 1.41, YELLOW, 0.15)
        box(-24, 4.42 * s, -4.83, 6.12, 0.14, 0.41, LEMON)
    joint(2)
    band(-34.2, -9, -5.23, 1.67, BLACK)
    band(-34.52, -32, -5.23, 1.96, "D4882C")


def yellowjacket():
    # Use the actual starter model, including the tape and screen print.
    raw = (OUT / "arms.bin").read_bytes()
    size = struct.unpack_from("<I", raw)[0]
    v = np.frombuffer(raw, dtype="<f4", count=size // 4, offset=4).reshape(-1, 12)
    faces = np.frombuffer(raw, dtype="<u4", offset=4 + size).reshape(-1, 3)
    faces = faces[v[faces[:, 0], 3] <= 3]
    verts = v[: faces.max() + 1]
    pos = verts[:, :3].copy()
    pos[verts[:, 3] == 2] += [0, -1.08, -21.88]
    colors, indices = np.unique(verts[faces[:, 0], 7].astype("int32"), return_inverse=True)
    mesh = bpy.data.meshes.new("Yellowjacket")
    mesh.from_pydata(pos.tolist(), [], faces.tolist())
    for c in colors:
        mesh.materials.append(kit["material"](f"{c:06X}"))
    mesh.polygons.foreach_set("material_index", indices.astype("int32"))
    mesh.update()
    mesh.calc_loop_triangles()
    return mesh


def icon(mesh):
    copy = mesh.copy()
    copy.transform(Matrix.Rotation(pi * 0.5, 4, "Z"))
    if mesh.name == "Fang":
        copy.transform(Matrix.Rotation(-1.22, 4, "Y"))
    copy.calc_loop_triangles()
    tile = print_icon(copy, True)
    bpy.data.meshes.remove(copy)
    return tile


def run():
    scene = bpy.data.scenes.new("Overdrive • Enamel series")
    scene.display.shading.color_type = "MATERIAL"
    starter = yellowjacket()
    tiles = [icon(starter)]
    bpy.data.meshes.remove(starter)
    for i, draw in enumerate((comet, flare, prism, sidewinder, wildfire, fang, breacher)):
        begin(NAMES[i])
        draw()
        points = begin.__globals__["points"]
        points[:] = [(y, -x, z) for x, y, z in points]
        finish()
        mesh = kit["objects"][-1][1]
        scene.collection.objects.link(mesh)
        mesh.location = ((i % 3 - 1) * 86, 0, (1 - i // 3) * 47)
        mesh.rotation_euler.z = pi * 0.5
        tiles.append(icon(mesh.data))
    for layer in scene.view_layers:
        layer.update()
    bpy.data.libraries.write(str(OUT / "Arsenal.blend"), {scene}, compress=True)
    (OUT / "arsenal.bin").write_bytes(b"".join(kit["models"]))
    atlas = np.vstack([np.hstack(tiles[:4]), np.hstack(tiles[4:])])
    assert atlas.shape == (384, 1536, 4)
    (OUT / "arsenal.rgba").write_bytes(atlas.tobytes())


if __name__ == "__main__":
    run()
