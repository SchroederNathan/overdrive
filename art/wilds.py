"""The basin's plants, crystal beds and distant landforms. Baked by basin.py in Blender.

The canopy, blossoms and flexible leaves are joint 1. Trunks provide the
static grip surface. A single indexed mesh carries the different pigments.
"""

from math import cos, sin, tau
from random import Random

import frontier as kit
from mathutils import Vector as V

UP = V((0, 0, 1))
BARK = ("532C35", "75402F", "AA6741", "814432", "60332F")
VIOLET = ("472E5D", "5A3764", "824970", "603F60", "332743")


def direction(a):
    return V((cos(a), sin(a), 0))


def panels(points, faces, colors):
    """Keep the normals shared across pigment changes."""
    assert len(faces) == len(colors)
    kit.solid(points, faces, colors[0])
    for i, color in enumerate(colors, -len(faces)):
        if color not in kit.palette:
            kit.palette.append(color)
        kit.surfaces[i] = kit.palette.index(color)


def rings(rows, colors, cap=False):
    n = len(rows[0])
    assert len(colors) == len(rows) - 1 and all(len(row) == n for row in rows)
    faces, paints = [], []
    for j, row in enumerate(colors):
        for i in range(n):
            a, b = j * n + i, j * n + (i + 1) % n
            faces.append((a, b, b + n, a + n))
            paints.append(row[i % len(row)])
    if cap:
        faces.append(tuple(range((len(rows) - 1) * n, len(rows) * n)))
        paints.append(colors[-1][0])
    panels([p for row in rows for p in row], faces, paints)


def wood(path, radii, colors=BARK, count=4):
    # Carry the bark stripes around each bend, even as the limb turns horizontal.
    u = V((1, 0, 0))
    rings_at = []
    for i, (center, radius) in enumerate(zip(path, radii, strict=True)):
        axis = (path[min(i + 1, len(path) - 1)] - path[max(i - 1, 0)]).normalized()
        v = axis.cross(u).normalized()
        u = v.cross(axis)
        rings_at.append(
            [
                center + (u * cos(a * tau / count) + v * sin(a * tau / count)) * radius
                for a in range(count)
            ]
        )
    rings(rings_at, [colors] * (len(path) - 1), count == 7)


def trunk(colors=BARK):
    path = [
        V(p)
        for p in (
            (0, 0, -0.25),
            (-0.05, -0.04, 0.31),
            (0.22, -0.01, 1.1),
            (0.05, 0.12, 1.96),
            (-0.34, 0.25, 2.59),
            (-0.15, 0.32, 3.2),
        )
    ]
    wood(path, (0.52, 0.36, 0.285, 0.227, 0.18, 0.11), colors, 7)
    for i in range(5):
        r = direction(i * tau / 5 + 0.31)
        wood(
            [path[1], r * 0.47 + UP * 0.16, r * 0.94 - UP * 0.13],
            [0.21, 0.145, 0.05],
            colors,
            3,
        )
    return path


def spray(rng, center, size, colors, count):
    # Deep lower lip with separate sun-facing shoots. Variable radial spacing
    # breaks the crown into legible small groups when looking up from a bridge.
    lower, outer = [], []
    for j in range(count):
        a = j * tau / count
        tip = V((cos(a) * size[0], sin(a) * size[1], 0)) * rng.uniform(0.75, 1.13)
        lower.append(center + tip * 0.76 - UP * size[2] * rng.uniform(0.2, 0.42))
        outer.append(center + tip + UP * size[2] * rng.uniform(0.02, 0.56))
    rings([lower, outer], [[rng.choice(colors[:2]) for _ in lower]])
    for edge, pole, palette, upper in (
        (lower, center - UP * size[2] * 0.72, colors[:2], False),
        (outer, center + UP * size[2], colors[2:], True),
    ):
        triangles = [(j, (j + 1) % count, count) for j in range(count)]
        panels(
            edge + [pole],
            triangles if upper else [f[::-1] for f in triangles],
            [rng.choice(palette) for _ in edge],
        )


def wind_tree(rng, pink):
    kit.begin("Cloud-Reach • cherry juniper" if pink else "Rust Ridge • parasol acacia")
    p = trunk()
    # Main boughs alternate sides and lengths. The juniper leans east,
    # while the acacia spreads at a single height to shade a wider area.
    crowns = (
        (2, 0.23, 1.62, 2.35, 0.9),
        (3, 3.57, 1.53, 2.94, 1.05),
        (3, -1.15, 1.32, 3.22, 1.12),
        (4, 1.63, 1.45, 3.46, 0.93),
        (4, 2.75, 1.53, 3.68, 0.87),
        (5, 0.09, 1.26, 3.87, 1.18),
        (5, 2.08, 0.61, 4.18, 1.09),
    )
    for j, (node, angle, reach, height, width) in enumerate(crowns):
        d = direction(angle)
        h = height if pink else 3.69 + j * 0.091
        base = p[node]
        tip = d * reach + UP * h
        crotch = (
            base.lerp(tip, 0.56) - UP * (0.28 if pink else 0.08) + d.cross(UP) * 0.21
        )
        wood(
            [base, crotch, tip - d * 0.32 - UP * 0.09, tip], [0.132, 0.104, 0.067, 0.04]
        )
        fork = tip + d.cross(UP) * width * 0.58 - UP * 0.12
        wood([crotch, fork], [0.069, 0.028], count=3)
        kit.joint = 1
        base_color = (
            ("6A284C", "A3365B", "DE4563", "FA777F", "F99A97")
            if pink
            else ("494221", "655822", "A99726", "C1B241", "DFCB6A")
        )
        spray(rng, tip, (width, width * 0.8, 0.42 if pink else 0.365), base_color, 7)
        for k in range(3):
            side = direction(angle + k * 2.09)
            start = tip + side * (width * 0.46)
            across = side.cross(UP) * width * 0.28
            peak = tip + side * width * 0.77 + UP * rng.uniform(0.13, 0.24)
            fringe = peak + side * 0.36 - UP * 0.06
            panels(
                [
                    start - across,
                    start + across,
                    peak,
                    fringe - across * 0.64,
                    fringe - side * 0.19,
                    fringe + across * 0.55,
                ],
                [(0, 2, 3), (3, 2, 4), (4, 2, 5), (5, 2, 1)],
                [
                    base_color[2],
                    base_color[4],
                    base_color[3],
                    rng.choice(base_color[2:]),
                ],
            )
        kit.joint = 0
    kit.finish()


def willow(rng):
    kit.begin("Titan Gate • mourning willow")
    path = trunk(VIOLET)
    palette = ("482B68", "784393", "9950BB", "BE63CC", "DA8DE2")
    for j in range(7):
        a = j * tau / 6
        d = direction(a)
        center = d * (0 if j == 6 else 1.52) + UP * (
            4.08 if j == 6 else rng.uniform(3.2, 3.85)
        )
        stem = path[3 + j % 3]
        wood(
            [stem, stem.lerp(center, 0.61) - UP * 0.24, center],
            [0.16, 0.107, 0.059],
            VIOLET,
        )
        kit.joint = 1
        spray(rng, center, (0.9, 0.9, 0.52), palette, 6)
        for i in range(5):
            u = direction(a + (i - 2) * 0.81)
            side = u.cross(UP)
            reach = rng.uniform(1.06, 2.38) if j < 6 else 0.98
            root = center + u * 0.29 + UP * 0.28
            bend = center + u * 0.81 - UP * 0.22
            fall = center + u * 0.95 - UP * reach * 0.67
            tip = center + u * 0.82 - UP * reach + side * 0.07
            # A folded pendant leaf catches a sharp line down its central rib.
            panels(
                [
                    root,
                    bend - side * 0.29,
                    bend + u * 0.19,
                    bend + side * 0.29,
                    fall - side * 0.105,
                    fall + side * 0.105,
                    tip,
                ],
                [(0, 2, 1), (0, 3, 2), (1, 2, 4), (2, 3, 5), (4, 2, 5), (4, 5, 6)],
                [
                    palette[4],
                    palette[3],
                    palette[2],
                    palette[1],
                    palette[2],
                    palette[1],
                ],
            )
        kit.joint = 0
    kit.finish()


def blade(root, mid, tip, width, colors):
    side = (tip - root).cross(UP).normalized() * width
    rib = mid + UP * width * 0.48
    panels(
        [root, mid - side, tip, mid + side, rib],
        [(0, 4, 1), (1, 4, 2), (2, 4, 3), (3, 4, 0)],
        colors,
    )


def petals(origin, angle, size, color):
    for j in range(5):
        d = direction(angle + j * tau / 5)
        blade(
            origin,
            origin + (d * 0.52 + UP * 0.58) * size,
            origin + (d + UP * 0.78) * size,
            size * 0.34,
            color,
        )


def palm(rng):
    kit.begin("Oasis • firecrest fan palm")
    path = [
        V(p)
        for p in (
            (0, 0, -0.245),
            (0.1, 0, 0.53),
            (0.16, -0.07, 1.14),
            (0.11, -0.02, 2.0),
            (-0.13, 0.04, 2.71),
            (-0.26, 0.12, 3.31),
        )
    ]
    wood(
        path,
        [0.48, 0.34, 0.275, 0.247, 0.216, 0.24],
        colors=("612F22", "8F4726", "B47542"),
        count=7,
    )
    for j in range(7):
        a = direction(tau * j / 7 + 0.15)
        base = path[-1] - UP * 0.4
        wood([base, base + a * 0.49 + UP * 0.47], [0.18, 0.075], BARK, 3)
    kit.joint = 1
    for j in range(13):
        d = direction(j * 2.4)
        side = d.cross(UP)
        length = rng.uniform(1.84, 2.21) if j < 9 else 1.42
        rise = 0.54 if j < 9 else 0.69

        def arc(t, d=d, length=length, rise=rise, j=j):
            return (
                path[-1]
                + d * t * length
                + UP * (rise * sin(3.2 * t) + t * (1.11 if j >= 9 else -0.68))
            )

        for k in range(4):
            a, b = k * 0.25, (k + 1) * 0.25
            start, end = arc(a), arc(b)
            for s in [-1, 1]:
                left = [0.025, 0.18, 0.33, 0.28][k]
                right = [0.21, 0.31, 0.24, 0.015][k]
                outside = s * side - UP * 0.41
                # Cut the split between banana leaves back to the midrib.
                panels(
                    [
                        start,
                        end,
                        end + outside * right + d * 0.09,
                        start + left * outside + d * 0.22,
                    ],
                    [(0, 1, 2), (0, 2, 3)] if s < 0 else [(0, 2, 1), (0, 3, 2)],
                    ["698D29", "508A38"] if s < 0 else ["91B639", "ACC939"],
                )
    for j in range(5):
        d = direction(j * tau / 5)
        base = path[-1] + d * 0.42 - UP * 0.155
        petals(base, j, 0.46, ["B5221E", "FF4727", "FF7024", "E9291C"])
        kit.tube(base, base + UP * 0.48, 0.14, "FFAC1E", 0.03, n=4)
    kit.finish()


def agave():
    kit.begin("Rust Ridge • torch agave")
    kit.joint = 1
    for j in range(26):
        a = direction(j * 2.4)
        r = 0.78 - j * 0.023
        tip = a * r + UP * (0.23 + 0.019 * j)
        blade(
            -UP * 0.1,
            a * r * 0.53 + UP * (0.067 + 0.009 * j),
            tip,
            0.12,
            ["284353", "327489", "7CC3B6", "355D68"],
        )
    for j, h in enumerate([1.3, 0.91, 1.04]):
        bottom = direction(j * 2.4) * (0.054 if j == 0 else 0.23)
        top = bottom * 1.23 + UP * h
        kit.tube(bottom - UP * 0.1, top, 0.022, "AC5D36", 0.011, 3)
        for i in range(4):
            r = 0.111 - i * 0.016
            p = top - UP * (0.294 - i * 0.066)
            kit.tube(
                p,
                p + UP * 0.095,
                r,
                ("CA341F", "EE4E18", "FF861C", "FFBF3F")[i],
                0.008,
                5,
            )
    kit.finish()


def lily():
    kit.begin("Titan Gate • moon lily")
    kit.joint = 1
    for j in range(18):
        d = direction(j * 2.4)
        mid = d * (0.29 - j * 0.009) + UP * (0.15 + j * 0.013)
        tip = d * (0.58 - j * 0.012) + UP * (0.07 + j * 0.023)
        blade(-UP * 0.1, mid, tip, 0.12, ["2C2964", "443880", "6684D5", "35478C"])
    for j, h in enumerate([0.85, 0.64, 0.72, 0.52]):
        d = direction(0.43 + j * 2.4)
        p = d * (0.085 if j == 0 else 0.244) + UP * (h - 0.246)
        kit.tube(-UP * 0.045, p, 0.021, "5483A0", 0.027, 4)
        kit.tube(p, p + UP * 0.237, 0.017, "FFD66D", 0.011, 4)
        for i in range(6):
            a = direction(tau * i / 6)
            b = p + a * 0.082 + UP * 0.176
            tip = p + a * 0.149 + UP * (0.212 - 0.058 * d.dot(a))
            blade(p, b, tip, 0.06, ["7474CB", "A6F9FF", "F3F8FF", "81D9FF"])
    kit.finish()


def reeds(rng):
    kit.begin("Oasis • copper rushes")
    kit.joint = 1
    for j, h in enumerate([1.45, 1.19, 1.33, 0.97, 0.86]):
        d = direction(j * 2.4)
        a = d * (0.05 + j * 0.051) - UP * 0.1
        b = a + UP * (h + 0.1) + d * 0.105
        kit.tube(a, b, 0.018, "7E9129", 0.009, 3)
        kit.tube(b - UP * 0.344, b - UP * 0.069, 0.049, "A45121", 0.04, 5)
        kit.tube(b - UP * 0.08, b, 0.041, "F8A43B", 0.009, 4)
    for j in range(27):
        d = direction(j * 2.4)
        root = d * rng.uniform(0.01, 0.25) - UP * 0.1
        out = d * rng.uniform(0.18, 0.48)
        h = rng.uniform(0.36, 1.19)
        blade(
            root,
            root + out * 0.31 + UP * h * 0.62,
            root + out + UP * h,
            0.056,
            ["407538", "829D1E", "C8D943", "6A9429"],
        )
    kit.finish()


def pads():
    kit.begin("Oasis • floating sunburst")
    for j, (x, y, r) in enumerate(
        [
            (-0.03, -0.01, 0.296),
            (0.35, 0.22, 0.227),
            (-0.393, 0.21, 0.23),
            (0.17, -0.397, 0.162),
            (-0.369, -0.255, 0.173),
            (0.511, -0.15, 0.157),
        ]
    ):
        base = V((x, y, 0.014 + j * 0.002))
        edge = [
            base + direction(j * 2.4 + i * 0.6) * r + UP * (0.008 + 0.008 * (i % 2))
            for i in range(10)
        ]
        panels(
            edge + [base],
            [(10, i, i + 1) for i in range(9)],
            ["55862D", "A0C63D", "90BF2E"] * 3,
        )
    kit.joint = 1
    petals(UP * 0.013, 0.3, 0.18, ["DF4C59", "FF9881", "FFE7C8", "F17C70"])
    petals(UP * 0.06, 0.9, 0.113, ["F78865", "FFD999", "FFF0BA", "FF9774"])
    kit.tube(UP * 0.068, UP * 0.182, 0.058, "FFB514", 0.03, 6)
    kit.finish()


def column(pos, radius, drift, height, colors, tip, n=6):
    foot = [direction(i * tau / n + height) * radius for i in range(n)]
    shoulder = pos + drift * 0.84 + UP * height * 0.84
    top = [shoulder + v * 0.87 + UP * v.x * 0.21 for v in foot]
    rings([[pos + v for v in foot], top], [colors])
    panels(
        top + [pos + drift + UP * height],
        [(i, (i + 1) % n, n) for i in range(n)],
        [tip[i % len(tip)] for i in range(n)],
    )


def basalt(rng):
    kit.begin("Titan Gate • fault of crowns")
    for x, y, h, dx, width in [
        (-1.56, 0.43, 3.93, -0.74, 0.53),
        (-0.92, 0.31, 5.8, -1.36, 0.6),
        (-0.35, 0.55, 7.0, -1.6, 0.74),
        (-0.08, -0.22, 4.44, -1.22, 0.67),
        (0.66, 0.48, 4.6, 0.46, 0.56),
        (1.4, 0.12, 3.82, 1.0, 0.49),
        (1.94, 0.75, 2.81, 0.65, 0.43),
        (0.66, -0.53, 2.51, 0.65, 0.56),
    ]:
        column(
            V((x, y, 0)),
            width,
            V((dx, 0.35, 0)),
            h,
            ["474461", "363346", "282A42", "59607A", "747693", "454363"],
            ["646881", "A297BC", "919AAF"],
        )
    for i in range(17):
        v = direction(tau * i / 17)
        column(
            V((2.22 * v.x, v.y * 1.56, 0)),
            rng.uniform(0.29, 0.58),
            v * 0.38,
            rng.uniform(0.45, 1.47),
            ["565378", "272943", "454365"],
            ["8889AB", "777599"],
            5,
        )
    # Broken spurs below each vein support the outcrops above the talus.
    for x, y, h in [
        (0.02, -0.92, 1.04),
        (-1.54, -0.53, 0.92),
        (1.93, -0.19, 1.2),
        (0.21, 0.2, 3.63),
        (-0.97, 1.0, 1.65),
    ]:
        column(
            V((x, y, 0)),
            0.58,
            V((0, 0.05, 0)),
            h,
            ["4D476A", "35334B", "464566"],
            ["74709A", "82779B"],
            6,
        )
    for j, pos in enumerate(
        [
            (0.06, -0.98, 0.36),
            (-1.57, -0.49, 0.4),
            (1.96, -0.19, 0.5),
            (0.21, 0.23, 2.89),
            (-0.97, 1.0, 0.93),
        ]
    ):
        for i in range(5):
            axis = direction(i * tau / 5)
            column(
                V(pos) + axis * 0.27,
                0.21,
                axis * 0.47,
                1.75 - i * 0.19,
                ["7436C6", "EF87FF", "B146F2", "9858FA", "6F30B8"]
                if j % 2 == 0
                else ["2D82DF", "73FFFF", "41D9ED", "2289CF"],
                ["FFDAFF", "D5A0F8", "FFFFFF"] if j % 2 == 0 else ["ACEAFF", "EDFFFF"],
                5,
            )
    kit.finish()


def mesa(rng):
    kit.begin("Red river escarpment")
    strata = [
        (0.12, 0.78, ("D7793D", "D2804B", "EDAA65")),
        (0.22, 0.72, ("DB7640", "BC5334", "E8884D")),
        (0.25, 0.54, ("D19453", "F5AD67")),
        (0.60, 0.428, ("D46B39", "C15D36", "DE743D")),
        (0.615, 0.426, ("864234", "993C36")),
        (0.65, 0.46, ("FAC179", "F99B53")),
        (0.84, 0.419, ("C56337", "D97543", "B85035")),
        (0.92, 0.443, ("F79C53", "CA6E3B")),
        (0.994, 0.405, ("EEA05F", "F79B52")),
    ]
    for x, y, radius, h, n in [
        (0.0, 0.0, 0.79, 1.0, 10),
        (0.379, 0.12, 0.39, 0.7, 6),
        (-0.254, -0.29, 0.37, 0.452, 5),
    ]:
        edge = []
        for i in range(n):
            a = i * tau / n
            p = V((cos(a), sin(a), 0))
            p *= radius * rng.uniform(0.77, 1.035) / max(abs(p.x), abs(p.y))
            edge.append(p)
        profile = [[V((x, y, 0)) + v for v in edge]]
        bands = []
        for z, scale, colors in strata:
            origin = V((x + z * 0.07, y - 0.08 * z, z * h))
            profile.append(
                [origin + v * scale + UP * (0.062 * v.x + 0.034 * v.y) for v in edge]
            )
            bands.append([rng.choice(colors) for _ in edge])
        rings(profile, bands, True)
    kit.finish(1.0)


def peaks(rng):
    kit.begin("Cloud-Reach • granite teeth")
    for i in range(13):
        d = direction(i * 2.4)
        s = 0.007 + i * 0.042
        h = (1.0 - i * 0.055) * rng.uniform(0.78, 1.11)
        column(
            d * s,
            rng.uniform(0.13, 0.23),
            V((-0.29 * h + 0.23 * d.x, 0.17 * h + 0.19 * d.y, 0)),
            h,
            ["443B5E", "56466B", "685880", "827398", "413A5A"],
            ["BFA8B7", "ECDABC", "947FA1"],
            5,
        )
    kit.finish(1.0)


def build():
    rng = Random(28037)
    wind_tree(rng, True)
    willow(rng)
    wind_tree(rng, False)
    palm(rng)
    agave()
    lily()
    reeds(rng)
    pads()
    basalt(rng)
    mesa(rng)
    peaks(rng)
