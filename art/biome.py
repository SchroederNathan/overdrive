"""Plant silhouettes, limestone beds and settlement detail for the Blender field kit."""

import itertools
from math import cos, sin, tau
from random import Random

from mathutils import Vector as V


def biome(kit):
    begin, solid, loft = kit.begin, kit.solid, kit.loft
    tube, box, finish = kit.tube, kit.box, kit.finish
    r = Random(6412)
    pick = r.choice
    sample = r.uniform
    up = V((0, 0, 1))

    def direction(a):
        return V((cos(a), sin(a), 0))

    def grass(lod=False):
        begin("Needle meadow" if not lod else "Meadow bank")
        for j in range(38 if lod else 45):
            a = j * 2.4
            d = direction(a)
            base = d * sample(0.04, 1.54 if lod else 0.71) - up * 0.04
            h = sample(0.21, 0.47)
            lean = direction(a + sample(-1, 1)) * sample(0.12, 0.31)
            across = (
                direction(a + sample(0.86, 2.25))
                * sample(0.026, 0.069)
                * (1.68 if lod else 1)
            )
            mid = base + lean * 0.23 + up * h * 0.63
            tip = base + lean + up * h
            c = pick(
                ["9FBB53", "729548", "AFC46A", "8FA843", "588551", "95B265", "CCD273"]
            )
            if lod:
                solid([base - across, base + across, tip], [(0, 1, 2)], c)
            else:
                solid(
                    [
                        base - across,
                        base + across,
                        mid + across * 0.54,
                        mid - across * 0.54,
                        tip,
                    ],
                    [(0, 1, 2), (0, 2, 3), (3, 2, 4)],
                    c,
                )
                if j % 11 == 0:
                    # Awned seed heads grow over the edge of a hummock.
                    top = base + up * (h + 0.19) + lean * 0.563
                    tube(base, top, 0.008, "A7AC53", 0.003, n=3)
                    for n in range(5):
                        anchor = top - up * (0.119 - n * 0.026)
                        side = direction(n * 2.4) * 0.033
                        solid(
                            [
                                anchor,
                                anchor + side + up * 0.048,
                                anchor + side * 0.78 + up * 0.095,
                                anchor + up * 0.029,
                            ],
                            [(0, 1, 3), (1, 2, 3)],
                            ["F1D583", "DBC774"],
                        )
        finish()

    grass()
    begin("Lantern poppies")
    for j in range(7):
        a = j * 2.4
        v = direction(a)
        base = v * sample(0.032, 0.246) - up * 0.042
        end = base + v * sample(0.015, 0.125) + up * sample(0.25, 0.6)
        tube(base, end, 0.011, "62732E", 0.006, n=3)
        tube(end - up * 0.014, end + up * 0.045, 0.035, "9E5C28", 0.022, n=5)
        tube(end + up * 0.04, end + up * 0.054, 0.025, "FFCE3A", 0.016, n=5)
        c = pick(["FFD24D", "F1442B", "EF5B28", "FFF3BA", "DD343F"])
        for i in range(5):
            d = direction(i * tau / 5 + a)
            e = d.cross(up)
            solid(
                [
                    end,
                    end + d * 0.042 - e * 0.029 + up * 0.043,
                    end + d * 0.078 + up * 0.04,
                    end + d * 0.042 + e * 0.025 + up * 0.032,
                ],
                [(0, 1, 2), (2, 3, 0)],
                c,
            )
        for sign in (-1, 1):
            pt = (end + base) * 0.5
            solid(
                [
                    pt,
                    pt + v * 0.06 * sign + up * 0.068,
                    pt + v * 0.146 * sign + up * 0.106,
                    pt + v * 0.086 * sign + v.cross(up) * 0.042,
                ],
                [(0, 1, 2), (2, 3, 0)],
                "729428",
            )
    finish()

    def frond(base, d, scale, c, vein):
        # A tapering folded leaf with notches on both sides.
        e = d.cross(up)
        nodes = []
        for t in (0, 0.27, 0.54, 0.79, 1):
            nodes.append(
                base + scale * (d * t + up * (sin(t * 2.91) * 0.39 + 0.26 * t))
            )
        for i, (a, b) in enumerate(itertools.pairwise(nodes)):
            ra, rb = ((0.012, 0.104), (0.089, 0.158), (0.121, 0.092), (0.071, 0.003))[i]
            for sign in (-1, 1):
                solid(
                    [
                        a,
                        b,
                        b + scale * (e * sign * rb - up * rb * 0.51),
                        a + scale * (e * sign * ra - up * ra * 0.4),
                    ],
                    [(0, 1, 2), (0, 2, 3)],
                    c if sign > 0 else vein,
                )

    begin("Swordleaf")
    for j in range(9):
        frond(-up * 0.05, direction(j * 2.4), sample(0.25, 0.59), "6A972F", "A8B946")
    finish()

    def branch(a, b, width, end):
        d = (b - a).normalized()
        u = d.orthogonal().normalized()
        side = u.cross(d)
        for i in range(7):
            c = pick(["4B3024", "604032", "8B5536", "714731", "7C5035"])
            first = side * cos(i * tau / 7) + u * sin(i * tau / 7)
            last = side * cos((i + 1) * tau / 7) + u * sin((i + 1) * tau / 7)
            solid(
                [a + first * width, a + last * width, b + last * end, b + first * end],
                [(0, 1, 2, 3)],
                c,
            )

    def crown(p, rad):
        # Flat fans on twisting arms and little sprays that break up the silhouette.
        for j in range(6):
            d = direction(j * 2.4 + p.x)
            root = p + d * 0.22 * rad
            end = root + d * rad * sample(0.4, 0.86) + up * sample(-0.03, 0.29) * rad
            width = sample(0.27, 0.42) * rad
            color = pick(["84A334", "95A338", "B3B750", "8DA944", "96B240"])
            for side in (-1, 1):
                vein = d.cross(up) * side * width
                t = (root + end) * 0.5
                solid(
                    [
                        root,
                        t + vein * 0.62,
                        end + vein * 0.53 + up * 0.18 * rad,
                        end + vein * 0.25 + up * 0.1 * rad,
                        end + up * 0.13 * rad,
                        t + up * 0.16 * rad,
                    ],
                    [(0, 1, 5), (1, 2, 5), (5, 2, 3), (5, 3, 4)],
                    color if side == 1 else "688727",
                )
        for i in range(5):
            tip = p + direction(i * 2.4) * rad * 0.45
            frond(tip, direction(i * 2.4), rad * 0.5, "93B737", "BECA50")
        tube(
            p - up * 0.16 * rad,
            p + up * 0.14 * rad,
            0.34 * rad,
            "50652C",
            0.51 * rad,
            n=7,
        )

    begin("Floodplain ironwood")
    trunk = [
        V(p)
        for p in [
            (0, 0, -0.24),
            (0.06, -0.09, 0.34),
            (0.25, -0.02, 1.16),
            (0.08, 0.11, 2.01),
            (-0.35, 0.26, 2.72),
            (-0.25, 0.41, 3.52),
            (-0.54, 0.45, 4.21),
        ]
    ]
    widths = [0.52, 0.32, 0.28, 0.246, 0.197, 0.122, 0.075]
    for i, (a, b) in enumerate(itertools.pairwise(trunk)):
        branch(a, b, widths[i], widths[i + 1])
        tube(
            b - up * 0.097,
            b + up * 0.1,
            widths[i + 1] * 1.12,
            "553626",
            widths[i + 1] * 1.06,
            7,
        )
    for i in range(7):
        a = i * 2.4
        d = direction(a)
        branch(trunk[1], d * sample(0.6, 1.1) - up * 0.08, 0.19, 0.075)
        start = trunk[2 + i % 3]
        mid = start + d * sample(0.39, 0.76) + up * 0.49
        outer = mid + d * sample(0.38, 0.78) + up * 0.33
        tip = outer + up * sample(0.32, 0.79) + d * 0.26
        branch(start, mid, 0.19, 0.14)
        branch(mid, outer, 0.14, 0.119)
        branch(outer, tip, 0.119, 0.086)
        fork = outer + up * 0.31 + d.cross(up) * 0.52
        branch(outer, fork, 0.096, 0.064)
        crown(tip, sample(0.68, 1.08))
        crown(fork, 0.58)
    crown(trunk[-1], 1.31)
    finish()
    grass(True)
    begin("Camphor brush")
    for i in range(5):
        d = direction(i * 2.4)
        base = d * 0.18 - up * 0.06
        tip = base + up * sample(0.39, 0.68) + d * 0.2
        tube(base, tip, 0.037, "624838", 0.022, 5)
        frond((base + tip) * 0.5, d, 0.43, "698629", "8FAE34")
        for j in range(5):
            e = direction(j * 2.4)
            cross = e.cross(up)
            pt = tip + e * 0.33
            solid(
                [
                    tip,
                    tip + e * 0.15 + cross * 0.13 + up * 0.16,
                    pt + up * 0.12,
                    tip + e * 0.16 - cross * 0.14,
                ],
                [(0, 1, 2), (2, 3, 0)],
                pick(["587831", "82A02B", "729836", "A2B735"]),
            )
            if i % 2 == 0:
                p = tip + up * 0.054
                solid(
                    [
                        p,
                        p + e * 0.073 + up * 0.089 + cross * 0.055,
                        p + e * 0.153 + up * 0.157,
                        p + e * 0.082 + up * 0.128 - cross * 0.053,
                    ],
                    [(0, 1, 2), (0, 2, 3)],
                    ["DD5981", "FF9A8B"],
                )
    finish()

    # Travertine that broke first along its bedding, then across it.
    # The strata share a core so the angled faults have dark, closed backs.
    # Give each bed its own weathering stream independent of later props.
    def bed(rows, variant, index, summit, face_color):
        chip = Random(9454 + variant * 29 + index)
        cuts = {
            chip.choice(pieces)
            for pieces in ((0, 1, 2), (5, 6, 7), (9, 10, 11), (13, 14))
        }
        if index % 2 == 0:
            cuts.add((1, 6, 10)[variant])
        base = [[], [], [], []]
        paints = [[], [], []]
        for j in range(len(rows[0])):
            slab = chip.choice([face_color, face_color, "D6B994", "F5DAAE", "CFAC8A"])
            depth = chip.uniform(0.027, 0.061)
            split = chip.uniform(0.26, 0.74)
            slant = chip.uniform(-0.26, 0.26)
            for row, ring in enumerate(rows):
                a, b = V(ring[j]), V(ring[(j + 1) % len(ring)])
                # The lip undercuts its neighbour. The uppermost turf keeps
                # a broad flat centre for feet, lookout posts and vine roots.
                shelf = [0.977, 1.00, 1.009, 0.972][row]
                if summit and row == 3:
                    shelf = 1.0

                def at(p, d=0.0, shelf=shelf, top=summit and row == 3):
                    r = max(abs(p.x), abs(p.y))
                    size = (0.478 if top else min(0.547, r * shelf)) - d
                    return (p.x * size / r, p.y * size / r, p.z)

                base[row].append(at(a))
                if j in cuts:
                    t = min(0.86, max(0.14, split + slant * (row / 3 - 0.5)))
                    gap = [0.073, 0.019, 0.034, 0.087][row] * (
                        0.83 + 0.23 * sin(2.67 * j + index)
                    )
                    shift = depth * (0.24 if row == 3 and summit else 1)
                    for u, recess in (
                        (t - gap, 0.0),
                        (t - 0.45 * gap, 0.79 * shift),
                        (t + 0.63 * gap, shift),
                        (t + gap, 0.0),
                    ):
                        base[row].append(at(a.lerp(b, u), recess))
            for row, edge in enumerate(("866756", slab, "F6D8AD")):
                if j in cuts:
                    paints[row].extend([edge, "967A67", "493B47", "856655"])
                paints[row].append(edge)
        stride = len(base[0])
        sides = []
        for level in range(3):
            for i in range(stride):
                a = level * stride + i
                b = level * stride + (i + 1) % stride
                sides.append((a, b, b + stride, a + stride))
        sides.extend(
            (tuple(reversed(range(stride))), tuple(range(3 * stride, 4 * stride)))
        )
        # Mark connected beds all the way around the pillar. The game
        # deposits shells or minerals in the same seam across every face.
        kit.joint = index + 1
        solid(
            [p for row in base for p in row],
            sides,
            [c for row in paints for c in row] + ["624757", "E4C09B"],
        )

    for k in range(3):
        begin(["Limestone crown", "Split sandstone", "Wind-cut ledge"][k])
        footprint = [
            (-0.41, -0.5),
            (-0.19, -0.5),
            (0.04, -0.5),
            (0.29, -0.5),
            (0.43, -0.49),
            (0.5, -0.4),
            (0.5, -0.16),
            (0.5, 0.15),
            (0.49, 0.38),
            (0.39, 0.5),
            (0.05, 0.5),
            (-0.27, 0.5),
            (-0.43, 0.47),
            (-0.5, 0.37),
            (-0.5, 0.09),
            (-0.5, -0.29),
        ]
        heights = [
            [0, 0.261, 0.407, 0.493, 0.79, 0.918, 1],
            [0, 0.123, 0.398, 0.596, 0.689, 0.903, 1],
            [0, 0.342, 0.539, 0.632, 0.811, 1],
        ][k]
        tilt = [sample(-0.048, 0.048) for _ in footprint]

        # Fold boundaries together to avoid the horizontal line of identical
        # ledges. The final ring stays planar for running and planting.
        def fold(h, j, k=k, tilt=tilt):
            swell = 0.056 * sin(j * tau / 16 + 2.43 * k + 2.6 * h)
            return h + (swell + tilt[j] * 0.72) * min(1.0, (1.0 - h) * 5.4, h * 5.4)

        for i, (low, high) in enumerate(itertools.pairwise(heights)):
            edge = sample(0.978, 1.027)
            ridge = [sample(0.96, 1.05) for _ in footprint]
            rings = []
            for t, bulge in [(-0.016, 0.941), (0.079, 1.0), (0.863, 1.006), (1, 0.948)]:
                layer = []
                for j, (x, y) in enumerate(footprint):
                    tilt_lip = sin(j * 2.47 + k * 5.6 + i * 2.61)
                    u = t
                    if 0 < t < 1:
                        u += tilt_lip * (0.041 if t < 0.5 else 0.091)
                    a, b = fold(low, j), fold(high, j)
                    h = a + (b - a) * u
                    width = bulge * ridge[j] * edge
                    if 0 < t < 1:
                        width *= 1 + 0.025 * tilt_lip * (2 * t - 1)
                    layer.append(
                        (
                            x * width + sample(-0.006, 0.006),
                            y * width + sample(-0.006, 0.006),
                            h,
                        )
                    )
                rings.append(layer)
            bed(
                rings,
                k,
                i,
                high == 1,
                pick(["E9BF87", "CCA273", "E1B17B", "DCAC77", "ECCA96"]),
            )
        finish()

    begin("Shale")
    for i in range(6):
        pos = direction(i * 2.4) * sample(0.22, 0.64)
        w = sample(0.17, 0.56)
        rings = []
        for z, scale in [(-0.12, 0.86), (0.14, 1), (0.41, 0.71), (0.5, 0.37)]:
            rings.append(
                [
                    pos
                    + direction(j * tau / 7) * w * scale * sample(0.82, 1.14)
                    + up * w * (z + sample(-0.065, 0.065))
                    for j in range(7)
                ]
            )
        loft(rings, pick(["C49966", "DBB47F", "A97C5A", "F1C992"]))
    finish()

    begin("Lantern line")
    for i in range(17):

        def line(t):
            return (t - 8.5, 0.0, -0.021 * t * (17 - t))

        a, b = line(i), line(i + 1)
        tube(a, b, 0.019, "291E24", n=4)
        if i % 2 == 0:
            x, y, z = a
            tube(a, (x, y, z - 0.22), 0.057, "533629", 0.069, 6)
            tube(
                (x, y, z - 0.21),
                (x, y, z - 0.37),
                0.113,
                pick(["FFE788", "FFB9CA", "C2FFE4", "FFE3B0"]),
                0.081,
                7,
            )
    for x in (-8.5, 8.5):
        tube((x, 0, -7), (x, 0, 0.5), 0.112, "603A2B", 0.071, 6)
        for h in (-0.35, -0.13, 0.09):
            tube((x, 0, h), (x, 0, h + 0.1), 0.13, "372A29", 0.13, 6)
    finish()

    begin("Sluice fence")
    for x in (-2.0, 0.0, 2.0):
        box(x, 0, 0.36, 0.12, 0.17, 1.39, "60402D", tilt=sample(-0.12, 0.12))
        for h in (0.33, 0.41, 0.84):
            box(x, 0, h, 0.17, 0.22, 0.048, "39262B")
    for h in (0.17, 0.69):
        box(0, 0, h, 4.26, 0.09, 0.19, "784B32")
        for j in range(5):
            box(
                sample(-1.74, 1.74),
                -0.051,
                h + sample(-0.08, 0.08),
                sample(0.13, 0.61),
                0.018,
                0.016,
                "BD8552",
            )
    finish()

    begin("Reclaimer gantry")
    for sign in (-1, 1):
        x = sign * 3.36
        box(x, 0, 2.93, 0.39, 1.15, 6.3, "69372B", 0.076, tilt=-sign * 0.14)
        for j in range(4):
            box(x, 0, 1 + j * 1.42, 0.61, 1.34, 0.19, "372833", 0.05)
        tube((x * 0.98, -0.73, 0.11), (x * 0.98, -0.73, 6.54), 0.11, "B36335")
        tube((x, 0, 4.11), (x * 0.41, 0, 6.27), 0.21, "855036", n=5)
    box(0, 0, 6, 8.0, 2.36, 0.42, "473431")
    box(0, 0.04, 6.89, 7.4, 2, 1.34, "B8663B", 0.14)
    for i in range(12):
        x = (i - 5.5) * 0.56
        box(x, -1.065, 6.93, 0.42, 0.09, 0.78, "53393A", tilt=-0.26)
    box(0, 0, 7.63, 7.84, 2.35, 0.22, "422C2C")
    for x in (-2.51, 2.51):
        box(x, -1.28, 7.38, 0.97, 0.56, 0.28, "322A2D")
        box(x, -1.58, 7.31, 0.71, 0.11, 0.17, "FFEAA2")
    finish()

    # Each drop shares a phase in the red channel. The shader computes a
    # ballistic arc per drop, leaving the entire splash as one batched draw.
    begin("Whitewater")
    for i in range(120):
        u, v = sample(-3.89, 3.89), sample(-0.38, 0.41)
        w, h = sample(0.012, 0.064), sample(0.045, 0.164)
        solid(
            [(u - w, v, 0), (u, v + w, -h), (u + w, v, 0), (u, v, h)],
            [(0, 1, 2), (2, 3, 0)],
            f"{r.randrange(256):02X}FFFF",
        )
    finish()

    # Scalloped limestone arch. Courses run across the span. The joints
    # between the voussoirs thin towards the crown and widen at each foot.
    begin("Needle bridge")

    def spine(t, width, depth):
        return (cos(t) * width, depth + 0.035 * sin(3 * t), sin(t) * width)

    for i in range(18):
        a, b = i * tau / 36, (i + 1) * tau / 36
        thickness = sample(0.115, 0.185)
        cross = [
            (-0.86, -0.71),
            (-0.68, -1.02),
            (0.56, -0.91),
            (1.04, -0.47),
            (0.92, 0.43),
            (0.47, 1.04),
            (-0.54, 0.89),
            (-0.96, 0.52),
        ]

        def section(t, scale, d=thickness, cross=cross):
            return [
                spine(
                    t,
                    1 + x * d * scale * sample(0.91, 1.06),
                    y * d * scale * sample(0.9, 1.15),
                )
                for x, y in cross
            ]

        loft(
            [
                section(a - 0.006, 0.9),
                section(a + 0.014, 1.0),
                section(b - 0.01, 1.05),
                section(b + 0.005, 0.94),
            ],
            pick(["DFAE7F", "CE9D71", "E3BF8C", "D2AA7D"]),
        )
    finish()

    # Lattice trestle, normalized from footing to deck so the same joinery
    # can span a deep canyon or stand on top of a rock shelf.
    begin("Cable trestle")
    for side in (-1, 1):
        for sign in (-1, 1):
            x, y = side * 0.86, sign * 0.78
            box(x, y, 0.5, 0.23, 0.26, 1.02, "5D413A")
            box(x, y, 0.045, 0.47, 0.53, 0.09, "433B3B")
            box(x, y, 0.963, 0.38, 0.4, 0.077, "D07D39")
            for i in range(5):
                for u, v in ((x, -y), (-x, y)):
                    loft(
                        [
                            [
                                (cx + dx * 0.066, cy + dy * 0.066, z)
                                for dx, dy in ((-1, -1), (1, -1), (1, 1), (-1, 1))
                            ]
                            for cx, cy, z in [
                                (x, y, i * 0.192),
                                (u, v, (i + 1) * 0.192),
                            ]
                        ],
                        "9C5936",
                    )
    for i in range(6):
        box(0, 0, i * 0.192, 2.1, 1.97, 0.008, "383338")
    box(0, 0, 1, 2.63, 2.41, 0.017, "302931")
    box(0, 0, 0.975, 2.51, 2.38, 0.02, "DDA03F")
    finish()

    # Scavenger camps, distinguished from relay buildings by their red-orange
    # fabric awnings, rolled tarps, stove chimneys and patched timber floors.
    begin("Salvage camp")
    for x, y, h in [
        (-1.98, -1.42, 3.3),
        (-1.98, 1.42, 3.49),
        (1.98, 1.42, 2.69),
        (1.98, -1.42, 2.46),
    ]:
        tube((x, y, -1.12), (x, y, h + 0.27), 0.12, "492F25", 0.084, n=6)
        for z in (0.42, h - 0.09, h + 0.025):
            tube((x, y, z), (x, y, z + 0.085), 0.14, "B5A279", n=6)
    for i in range(11):
        box(
            0,
            (i - 5) * 0.284,
            0.09,
            4.23,
            0.268,
            0.12,
            pick(["70503A", "966444", "AC774F"]),
            turn=sample(-0.012, 0.012),
        )
    for i in range(8):

        def edge(j):
            x = (j - 4) * 0.58
            z = 2.96 - x * 0.206 + 0.26 * cos(j * 0.785)
            return [(x, -1.76, z - 0.13), (x, -0.25, z - 0.17), (x, 1.77, z + 0.18)]

        a, b = edge(i), edge(i + 1)
        c = pick(["C55231", "E76C34", "B74C2B", "DEA047"])
        solid(a + b, [(0, 3, 4, 1), (1, 4, 5, 2)], c)
        solid(
            [a[0], b[0], V(b[0]) - up * sample(0.11, 0.29), V(a[0]) - up * 0.21],
            [(0, 1, 2, 3)],
            c,
        )
    for i in range(5):
        box(
            0.45,
            0.97,
            0.31 + i * 0.31,
            2.69,
            0.16,
            0.28,
            pick(["70503A", "BCD0AF", "986345"]),
            turn=sample(-0.04, 0.04),
        )
    for x, y, w in [(1.18, -0.62, 0.81), (0.48, 0.46, 0.72), (-1.46, 0.78, 0.72)]:
        box(x, y, 0.49, w, w, 0.66, "394145", 0.04)
        for z in (0.28, 0.74):
            box(x, y, z, w + 0.07, w + 0.07, 0.067, "85847C")
        box(x, y - w * 0.51, 0.58, 0.32, 0.05, 0.12, "F2B341")
    tube((-1.23, -0.76, 0.14), (-1.23, -0.76, 1.16), 0.4, "773E33", n=9)
    tube((-1.23, -0.76, 1.16), (-1.23, -0.76, 4.22), 0.108, "453235", n=7)
    tube((-1.23, -0.76, 4.22), (-1.23, -0.76, 4.44), 0.26, "61382B", 0.093, n=7)
    for i in range(3):
        tube(
            (0.5 + i * 0.29, 0.42, 0.87),
            (0.5 + i * 0.29, -0.58, 0.87),
            0.134,
            "A9894A",
            n=8,
        )
    finish()
