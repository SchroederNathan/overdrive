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
    return fingers, *make_thumb(root, joint, side)


def make_thumb(root, joint, side):
    # The metacarpal fans out of the web. The knuckle turns inside a
    # separate glove panel so the cuff follows the proximal phalanx.
    base = joint("Thumb metacarpal", root)
    base.location = (side * 0.6, -2.3, 2.4)
    knuckle = joint("Thumb knuckle", base)
    knuckle.location = (0, 3.55, 0)
    tip = joint("Thumb tip", knuckle)
    tip.location = (0, 2.48, 0)

    loft(
        base,
        "Thumb web",
        [
            oval(y, side * x, 0, w, h)
            for y, x, w, h in [
                (-1.3, 0, 1.09, 1.21),
                (-0.45, 0, 1.47, 1.7),
                (0.85, 0.12, 1.66, 1.77),
                (2.17, 0.15, 1.52, 1.54),
                (3.35, 0, 1.32, 1.31),
                (3.97, 0, 1.08, 1.1),
                (4.32, 0, 0.65, 0.7),
            ]
        ],
        BLACK,
        0.06,
    )
    sleeve = attach("Thumb glove", knuckle)
    sleeve.scale.x = side
    loft(
        sleeve,
        "Thumb gusset",
        [
            oval(y, x, 0, w, h)
            for y, x, w, h in [
                (-1.12, 0, 0.72, 0.75),
                (-0.69, 0, 1.15, 1.16),
                (-0.12, 0, 1.35, 1.33),
                (0.52, 0.02, 1.32, 1.27),
                (1.42, 0.02, 1.15, 1.13),
                (1.96, 0, 1.09, 1.09),
            ]
        ],
        BLACK,
        0.046,
    )
    box(sleeve, (-1.24, 0.34, 0), (0.34, 1.75, 1.22), SHELL, 0.16, 0.028, rot(z=-5))
    loft(
        sleeve,
        "Thumb binding",
        [oval(y, 0, 0, r, r) for y, r in [(1.34, 1.16), (1.45, 1.22), (1.95, 1.16), (2.06, 1.1)]],
        INK,
        0.038,
    )
    thumb_skin(tip, side)
    return base, knuckle, tip


def thumb_skin(tip, side):
    # One continuous surface from inside the binding to the pad. The nail
    # shares its boundary with the skin and follows the flatter dorsal side.
    # Distance, nail-side depth, pad depth, half-width, nail half-span.
    profile = [
        (-1.17, 0.38, 0.35, 0.4, 0.52),
        (-0.94, 0.68, 0.71, 0.69, 0.52),
        (-0.52, 0.9, 0.93, 0.93, 0.52),
        (-0.12, 1.02, 1.0, 1.03, 0.52),
        (0.12, 1.03, 0.95, 1.04, 0.4),
        (0.19, 1.02, 0.94, 1.03, 0.4),
        (0.44, 0.97, 0.94, 0.99, 0.43),
        (0.66, 0.91, 0.98, 0.96, 0.35),
        (0.78, 0.88, 1.02, 0.94, 0.18),
        (0.84, 0.865, 1.04, 0.93, 0.18),
        (0.92, 0.85, 1.06, 0.93, 0.375),
        (1.05, 0.83, 1.09, 0.925, 0.51),
        (1.23, 0.8, 1.12, 0.92, 0.595),
        (1.51, 0.76, 1.145, 0.91, 0.635),
        (1.99, 0.67, 1.12, 0.87, 0.66),
        (2.19, 0.61, 1.07, 0.83, 0.62),
        (2.32, 0.56, 1.0, 0.79, 0.5),
        (2.39, 0.51, 0.95, 0.75, 0.33),
        (2.49, 0.41, 0.87, 0.66, 0.41),
        (2.62, 0.23, 0.73, 0.48, 0.47),
        (2.7, -0.02, 0.56, 0.29, 0.47),
        (2.74, -0.19, 0.39, 0.11, 0.47),
    ]
    rings = []
    for y, back, pad, radius, span in profile:
        half = [span / 2, span, span + 0.06, 0.83, 0.93, 0.985, 1]
        arc = [-s for s in reversed(half)] + [0] + half
        # Keep the widest part of the cross section halfway between the
        # pad and the nail as the tip curves in toward the fingers.
        mid = (pad - back) / 2
        depth = (pad + back) / 2
        ring = []
        for s in arc:
            x = mid - depth * (1 - s * s) ** 0.34
            # The shallow joint fold arcs over the knuckle and fades to a point.
            along = y
            if 0.1 < y < 0.3:
                arch = max(0, 1 - ((s + 0.1) / 0.36) ** 2)
                along = 0.155 + 0.06 * s + 0.13 * arch + (y - 0.155) * (0.23 + arch)
            ring.append((side * x, along, radius * s))
        for i in range(1, 14):
            a = tau * i / 28
            ring.append((side * (mid + depth * sin(a)), y, radius * cos(a)))
        rings.append(ring)
    skin = loft(tip, "Thumb and nail", rings, SKIN, 0.048)
    for color in ("FAC09F", NAIL, "B95D42", "D77656"):
        skin.data.materials.append(paint(color))
    for face in skin.data.polygons[:-2]:
        row, col = divmod(face.index, len(rings[0]))
        if 9 <= row < 17 and 5 <= col < 9:
            face.material_index = 2 if row >= 15 else 1
        elif row == 4 and 5 <= col < 8:
            face.material_index = 3
        elif (row == 8 and 4 <= col < 10) or (9 <= row < 15 and col in (4, 9)):
            face.material_index = 4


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
