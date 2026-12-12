"""First-person hands, articulated along the finger joints. +X points into the palm."""

from math import cos, sin, tau

from forms import (
    AMBER,
    BLACK,
    CREAM,
    CYAN,
    GRAPHITE,
    INK,
    LEATHER,
    LIGHT,
    NAIL,
    SEAM,
    SHELL,
    SILVER,
    SKIN,
    attach,
    box,
    decal,
    label,
    loft,
    orb,
    paint,
    pipe,
    rot,
    stroke,
)


def oval(y, x, z, w, h, n=16):
    return [(x + w * cos(i * tau / n), y, z + h * sin(i * tau / n)) for i in range(n)]


def hand(root, joint, side):
    # The back of the glove forms one tapered surface over the metacarpals.
    p = attach("Glove", root)
    p.scale.x = side
    loops = [
        (-6.3, 0, -0.2, 1.83, 2.64),
        (-4.6, 0, -0.1, 2.03, 2.85),
        (-2.45, 0.22, 0, 2.27, 3.36),
        (0.3, 0.15, 0, 2.24, 3.94),
        (2.6, 0, 0.06, 1.86, 4.04),
        (4, 0, 0.22, 1.45, 3.64),
        (4.55, 0.1, 0.23, 1.12, 3.22),
    ]
    loft(p, "Palm", [oval(*r) for r in loops], BLACK, 0.092)
    orb(p, (1.11, -1.15, 1.56), (1.44, 3.81, 2.24), LEATHER, 0.048, rot(x=24), "Thenar")
    orb(p, (1.16, -0.1, -1.65), (1.0, 3.71, 1.77), LEATHER, 0.045, rot(x=-10), "Palm reinforcement")
    # Binding and stitched cream knuckle protector, inset finger pads.
    for start, end, c, rad in [
        (-5.99, -3.31, INK, 1.07),
        (-5.64, -3.58, CREAM, 1.10),
        (-3.72, -3.39, SHELL, 1.12),
    ]:
        loft(p, "Binding", [oval(y, 0, 0, rad * 2.01, rad * 2.92) for y in (start, end)], c, 0.054)
    for z in [-2.1, 2.1]:
        stroke(
            p,
            [
                (-1.72, -3.48, z),
                (-1.91, -1.2, z * 1.12),
                (-1.76, 1.7, z * 1.32),
                (-1.18, 3.0, z * 1.53),
            ],
            0.123,
            SHELL,
            0.028,
        )
    box(p, (-1.94, 0.44, 0.07), (0.86, 3.12, 5.72), INK, 0.43, 0.07)
    box(p, (-2.16, 0.52, 0.09), (0.72, 2.98, 5.52), SHELL, 0.33, 0.035)
    box(p, (-2.37, 0.56, 0.14), (0.67, 2.47, 5.25), CREAM, 0.36, 0.03)
    for z in (-1.75, -0.55, 0.7, 1.91):
        box(p, (-2.64, 1.12, z), (0.58, 1.57, 1.09), "F7EBD1", 0.28, 0.038, rot(z=-5))
    box(p, (-2.08, -2.14, 0.06), (0.43, 1.49, 4.86), INK, 0.19, 0.025)
    box(p, (-2.26, -2.1, 0.06), (0.31, 1.18, 4.64), "CDBDA8", 0.145, 0.023)
    for j in range(7):
        box(p, (-2.43, -2.11, -1.8 + j * 0.6), (0.07, 0.49, 0.055), LEATHER, 0, 0, rot(x=25))
    # Each digit is a three-piece taper. The last piece rounds over the nail bed.
    fingers = []
    for i, (z, start, length, rad) in enumerate(
        (
            (3, 2.82, 1, 0.98),
            (1.06, 3.11, 1.06, 1),
            (-0.88, 2.9, 0.987, 0.955),
            (-2.63, 2.37, 0.843, 0.871),
        )
    ):
        parent = root
        chain = []
        prev = 0.0
        for j, size in enumerate((3.24, 2.43, 2.04)):
            seg = joint(("Left" if side == 1 else "Right") + f" / {i + 1}.{j + 1}", parent)
            seg.location = (0.12 * side, start, z) if j == 0 else (0, prev, 0)
            L = size * length
            R = rad * (1 - j * 0.105)
            if j == 0:
                loft(
                    seg,
                    "Fingerless",
                    [
                        oval(t * L, 0, 0, R * w, R * w * 0.96, 12)
                        for t, w in [(-0.25, 0.84), (0.06, 1.09), (0.54, 1), (0.73, 0.94)]
                    ],
                    GRAPHITE,
                    0.056,
                )
                loft(
                    seg,
                    "Welt",
                    [
                        oval(t * L, 0, 0, R * w, R * w, 12)
                        for t, w in [(0.57, 1.02), (0.76, 1.01), (0.8, 0.94)]
                    ],
                    INK,
                    0.038,
                )
                box(
                    seg, (-side * 1.26 * R, 0.26 * L, 0), (0.78, L * 0.75, R * 1.46), BLACK, 0.18, 0.046
                )
                box(
                    seg,
                    (-side * 1.66 * R, 0.27 * L, 0),
                    (0.31, L * 0.55, R * 0.84),
                    SHELL,
                    0.135,
                    0.021,
                )
                orb(seg, (0, 0.89 * L, 0), (R * 0.9, 0.46 * L, R * 0.88), SKIN, 0.035)
            else:
                profile = (
                    [
                        (-0.28, 0.55),
                        (-0.1, 0.94),
                        (0.18, 1.04),
                        (0.59, 0.95),
                        (0.85, 0.91),
                        (1.15, 0.8),
                        (1.28, 0.44),
                    ]
                    if j == 1
                    else [
                        (-0.25, 0.63),
                        (0.09, 1.05),
                        (0.61, 1),
                        (0.81, 0.92),
                        (0.993, 0.67),
                        (1.08, 0.31),
                    ]
                )
                loft(
                    seg,
                    "Knuckle" if j == 1 else "Finger tip",
                    [oval(t * L, 0, 0, w * R, w * R * 0.94, 12) for t, w in profile],
                    SKIN,
                    0.047,
                )
                for yy in (0.16, 0.33) if j == 1 else (0.175,):
                    stroke(
                        seg,
                        [
                            (-side * R * 0.82, yy * L, -0.46 * R),
                            (-side * R * 1.05, yy * L + 0.06, 0),
                            (-side * R * 0.87, yy * L, 0.4 * R),
                        ],
                        0.036,
                        SEAM,
                    )
                if j == 2:
                    orb(
                        seg,
                        (-side * 0.94 * R, 0.622 * L, 0),
                        (0.116, 0.316 * L, 0.65 * R),
                        NAIL,
                        0.026,
                        rot(z=-side * 8),
                        "Nail",
                    )
            chain.append(seg)
            parent = seg
            prev = L
        fingers.append(chain)
    thenar = joint("Thumb base", root)
    thenar.location = (side * 0.16, -2.21, 2.18)
    skin = attach("Thumb pad", thenar)
    skin.scale.x = side
    loft(
        skin,
        "Thumb wrap",
        [oval(y, 0, 0, w, w, 14) for y, w in [(-0.8, 1.19), (0.1, 1.77), (2.65, 1.48), (4.21, 1.27)]],
        BLACK,
        0.083,
    )
    box(skin, (-1.31, 2.33, 0.26), (0.63, 2.34, 1.76), SHELL, 0.3, 0.04, rot(z=-8))
    loft(skin, "Thumb welt", [oval(y, 0, 0, w, w) for y, w in [(3.51, 1.46), (4.22, 1.37)]], INK, 0.035)
    loft(
        skin,
        "Thumb",
        [
            oval(y, 0, 0, w, w * 0.91)
            for y, w in [(3.74, 1.21), (4.29, 1.25), (5.18, 1.22), (5.9, 1.13)]
        ],
        SKIN,
        0.057,
    )
    thumb = joint("Thumb tip", thenar)
    thumb.location = (0, 5.45, 0)
    loft(
        thumb,
        "Thumb end",
        [
            oval(y, 0, 0, w, w * 0.921)
            for y, w in [
                (-0.61, 0.9),
                (0.32, 1.23),
                (1.74, 1.14),
                (2.51, 1.02),
                (2.89, 0.69),
                (3.04, 0.35),
            ]
        ],
        SKIN,
        0.055,
    )
    orb(
        thumb,
        (-side * 0.972, 1.74, 0.2),
        (0.195, 0.955, 0.692),
        NAIL,
        0.032,
        rot(y=side * 10, z=-side * 4),
        "Thumbnail",
    )
    for j in (0.35, 0.57):
        stroke(
            thumb,
            [(-side * 0.87, j, -0.65), (-side * 1.22, j + 0.09, 0), (-side * 0.95, j, 0.64)],
            0.045,
            SEAM,
        )
    return fingers, thenar, thumb


def sleeve(root, watch):
    # Local Z runs from wrist to elbow. The fabric pinches between alternating folds.
    pipe(root, (0, 0, -2.75), (0, 0, 0.2), (2.79, 3.08), BLACK, 22, 0.23, 0.05)
    pipe(root, (0, 0, 0.2), (0, 0, 3.6), (2.98, 3.48), SKIN, 22, 0.23, 0.065)
    pipe(root, (0, 0, -1.8), (0, 0, 0.63), 3.12, INK, 24, 0.19, 0.065)
    pipe(root, (0, 0, -1.52), (0, 0, 0.34), 3.22, GRAPHITE, 24, 0.09, 0.04)
    pipe(root, (0, 0, -0.06), (0, 0, 0.28), 3.28, SHELL, 24, 0.05, 0.025)
    for i in range(6):
        a = i * tau / 6
        box(
            root,
            (3.14 * cos(a), 3.14 * sin(a), -0.72),
            (0.42, 2.48, 1.27),
            CREAM,
            0.17,
            0.045,
            rot(z=i * 60),
        )
    pipe(root, (0, 0, 1.62), (0, 0, 6.6), (3.41, 4.27), BLACK, 28, 0.24, 0.075)
    for i in range(32):
        a = i * tau / 32
        pipe(
            root,
            (3.39 * cos(a), 3.39 * sin(a), 2),
            (4.16 * cos(a), 4.16 * sin(a), 6.13),
            0.154,
            GRAPHITE,
            6,
            0,
            0.027,
        )
    pipe(root, (0, 0, 5.56), (0, 0, 6.31), 4.34, INK, 24, 0.19, 0.06)
    if watch:
        for z in (1.79, 4.81):
            pipe(root, (0, 0, z), (0, 0, z + 0.62), 4.12, BLACK, 20, 0.13, 0.06)
        pipe(root, (0, 0, 2.37), (0, 0, 4.87), 4.04, LEATHER, 20, 0.07, 0.04)
        w = attach("Chronograph", root, None, (0, 0, 3.61), rot(x=0, y=0, z=0))
        for y, x, z, t, c in [
            (3.55, 6.69, 5.24, 1.83, INK),
            (4.24, 6.39, 5.09, 1.31, SILVER),
            (4.83, 5.68, 4.57, 0.72, BLACK),
            (5.145, 4.95, 3.67, 0.38, "135661"),
            (5.33, 4.51, 3.32, 0.17, "20959F"),
        ]:
            box(w, (0, y, 0), (x, t, z), c, min(t * 0.48, 0.69), 0.053)
        for x in (-2.61, 2.61):
            for z in (-1.78, 1.78):
                pipe(w, (x, 4.76, z), (x, 5, z), 0.162, INK, 8, 0, 0)
        for x in range(10):
            box(
                w,
                (-1.76 + x * 0.39, 5.43, 1.03),
                (0.22, 0.045, 0.53 if x % 3 == 0 else 0.34),
                CYAN,
                0,
                0,
            )
        label(w, "10:24", (0, 5.45, -0.31), 1.78, rot(x=-90), CYAN, 0.87)
        box(w, (3.25, 3.49, 0.38), (0.84, 0.92, 1.62), AMBER, 0.21)
        for x in (-1.56, 1.32):
            box(w, (x, 4.42, 2.49), (0.93, 0.32, 0.17), GRAPHITE, 0.084, 0.035)
        for i in range(3):
            box(w, (-1.93 + 0.32 * i, 5.45, -1.19), (0.19, 0.09, 0.34), CYAN, 0.026, 0)
    specs = [
        (5.86, 4.0, 0),
        (6.61, 4.94, 0.17),
        (8.19, 5.72, 0.33),
        (9.21, 5.81, 0.74),
        (9.87, 5.32, 0.75),
        (11.26, 5.64, -0.25),
        (13.44, 6.18, -0.61),
        (15.89, 6.26, -0.68),
        (16.93, 5.53, -0.83),
        (18.37, 5.96, 0.47),
        (21.72, 6.62, 1.13),
        (23.81, 6.44, 0.63),
        (25.33, 5.99, 0.47),
        (26.92, 6.15, -0.21),
        (29.53, 7.24, -0.7),
        (34.5, 7.41, 0.25),
        (42, 7.24, 0),
    ]

    def point(j, a, delta=0):
        z, r, pulse = specs[j]
        radius = (
            r + delta + (0.21 * sin(5 * a + z * 0.2) + 0.32 * cos(3 * a - z * 0.15)) * min(1, j / 3)
        )
        return (
            radius * cos(a),
            radius * sin(a),
            z + pulse * (1.39 * sin(2 * a + j * 0.29) + 0.58 * cos(3 * a + z * 0.15)),
        )

    n = 32
    arm = loft(
        root,
        "Windbreaker",
        [[point(j, tau * i / n) for i in range(n)] for j in range(len(specs))],
        SHELL,
        0.115,
        False,
    )
    for c in (BLACK, AMBER, LIGHT, "E5A323"):
        arm.data.materials.append(paint(c))
    for face in arm.data.polygons[:-2]:
        j, i = divmod(face.index, n)
        if 18 <= i <= 29:
            face.material_index = 1
        elif j in (3, 7, 11) and i % 8 < 6:
            face.material_index = 2
        elif j in (1, 5, 9, 13) and i % 7 < 5:
            face.material_index = 3
        elif j in (4, 8, 12):
            face.material_index = 4
    for a, b, c, offset in [
        (1.414, 1.83, INK, 0.061),
        (1.44, 1.799, CREAM, 0.102),
        (1.08, 1.167, CREAM, 0.08),
    ]:
        for j in range(len(specs) - 1):
            for k in range(3):
                a0 = a + (b - a) * k / 3
                a1 = a + (b - a) * (k + 1) / 3
                decal(
                    root,
                    [
                        point(j, a0, offset),
                        point(j + 1, a0, offset),
                        point(j + 1, a1, offset),
                        point(j, a1, offset),
                    ],
                    c,
                )
