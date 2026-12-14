"""The high divide, sculpted in elevation, with -Y facing the valley.

The two stepped ridges share a section through the talus, ledges and
overhanging snow. Their different front contours carve the recesses in
the cliffs. Keep strong long shadows over the much smaller fractures.
"""

from math import cos, sin, tau
from random import Random

from frontier import begin, finish, loft, solid

SHALE = ("393450", "584F69", "4A405B", "81718A", "5C536E", "92829B")
STONE = ("836777", "CA967B", "725568", "AC7D71", "A69090")
SUN = ("FFE9BE", "FFD9A8", "FFE8C8", "FAD0B2")
SNOW = ("FFF9E6", "FFF3D3", "FFF8E0")
SNOW_SHADE = ("BAC9D6", "D8DFDF", "9EB1C6")
ICE = ("9AD7DB", "C1EADE", "83C2CE")
GULCH = ("473852", "6C4350", "863C41", "71394E")
SIENNA = ("BA513A", "E4783C", "BE5832", "D86738")
DUST = ("D47337", "EB8947", "CA683F", "9B483B", "FAAD56")


def terrace(rng, position, radii, rise, walk, profile, n=6, tilt=0):
    """A spur. The plan and vertical fractures carry through every bed."""
    x, y, z = position
    w, d = radii
    rim = []
    for i in range(n):
        a = (i + rng.uniform(-0.16, 0.16)) * tau / n
        r = rng.uniform(0.87, 1.07)
        rim.append((w * r * cos(a), d * r * sin(a), rng.uniform(-0.032, 0.021)))
    rings, rock = [], []
    for t, width, paint in profile:
        rings.append(
            [
                (
                    x + t * walk + u * width,
                    y + v * width,
                    z + t * (rise * (1 + dz) + u * tilt),
                )
                for u, v, dz in rim
            ]
        )
        if t:
            rock.extend(rng.choice(paint) for _ in rim)
    loft(rings, rock + [rock[0], rock[-1]])


def ridge(rng, crest, depth):
    """One continuous rock face, even in the low pass between neighbours.

    Each crest sample gives X, the setback of the cliff, its height and
    how far the cornice spills down the wall. Narrow valleys between the
    buttresses hold snow long after the exposed stone has thawed.
    """
    points, faces, colors = [], [], []
    for j, (x, y, h, ice) in enumerate(crest):
        # The first and last points run along the floor of the gorge.
        k = rng.uniform(0.82, 1.085)
        cornice = 1.0 - ice
        edge = [
            (-depth * k, 0),
            (y - 0.49 * depth * k, 0.213 * k),
            (y - 0.17 * depth * k, 0.397 * k),
            (y - 0.094 * depth, 0.52 * k),
            (y - 0.123 * depth, 0.542 * k),
            (y, cornice),
            (y - 0.042 * depth, 0.972),
            (y + 0.08 * depth, 1.0),
            (0.52 * depth, 0.815 * k),
            (0.691 * depth, 0.448 * k),
            (depth * k, 0),
        ]
        stride = len(edge)
        b = len(points)
        # Pull the shoulders towards the valley with a common dip. This
        # also gives the opposite side a different outline in three-quarter view.
        for v, t in edge:
            points.append((x - 13.1 * (1 - t) + rng.uniform(-0.96, 0.96), v, h * t))
        if j == 0:
            faces.append(tuple(range(stride)))
            colors.append(SHALE[0])
            continue
        rift = y > 0.1 * depth
        light = y - crest[j - 1][1] < -4
        cap = SNOW_SHADE if rift else SNOW
        front = STONE if light else SHALE
        veins = [
            SHALE,
            SNOW_SHADE if rift else STONE,
            SHALE,
            cap if rift else STONE,
            front,
            cap if ice > 0.077 else front,
            SNOW,
            SNOW,
            STONE,
            SHALE,
        ]
        for i, palette in enumerate(veins):
            a = b + i - stride
            faces.append((a, a + stride, a + stride + 1, a + 1))
            colors.append(rng.choice(palette))
    faces.append(tuple(reversed(range(b, b + stride))))
    colors.append(SHALE[2])
    solid(points, faces, colors)


def tongue(rng, course):
    """A receding river of ice. The sides drop inside the stone floor."""
    pts, faces, hues = [], [], []
    for j, (x, y, h, w) in enumerate(course):
        b = len(pts)
        for k in range(9):
            u = k * 0.25 - 1.0
            t = abs(u)
            z = h * (1 - 0.16 * t) if t < 1.0 else 0.0
            pts.append(
                (
                    x + w * u,
                    y + 3.7 * t + rng.uniform(-1.4, 1.4),
                    z + rng.uniform(-1.1, 1.1) if z else z,
                )
            )
        if j:
            for k in range(8):
                a = b + k - 9
                faces.append((a, a + 9, a + 10, a + 1))
                palette = (
                    ICE
                    if j in (2, len(course) - 2)
                    else SNOW_SHADE
                    if k in (0, 7)
                    else SNOW
                )
                hues.append(rng.choice(palette))
    solid(pts, faces, hues)


SPUR = [
    (0, 1.65, None),
    (0.42, 0.931, SHALE),
    (0.71, 0.72, STONE),
    (0.932, 0.51, SHALE),
    (1, 0.48, SNOW),
]
SHELF = [
    (0, 1.54, None),
    (0.39, 1.03, SHALE),
    (0.56, 0.95, STONE),
    (0.59, 0.97, SNOW_SHADE),
    (0.926, 0.78, SHALE),
    (1, 0.79, SNOW),
]


def cirque():
    """The break in the lip is part of the outline, not a painted crack."""
    begin("04 • Frostfall cirque")
    r = Random(4734)
    ridge(
        r,
        [
            (-114, -3, 13, 0.12),
            (-99, 5, 38, 0.07),
            (-88, 1, 44, 0.11),
            (-78, 0, 76, 0.16),
            (-66, 6, 81, 0.091),
            (-59, 1, 82, 0.17),
            (-46, 4, 86, 0.23),
            (-38, -8, 92, 0.08),
            (-30, -6, 96, 0.12),
            (-28, 6, 94, 0.29),
            (-19, 9, 106, 0.22),
            (-15, 2, 106, 0.12),
            (0, 10, 118, 0.136),
            (9, 3, 125, 0.071),
            (14, 8, 124, 0.21),
            (25, 7, 136, 0.084),
            (37, 1, 146, 0.102),
            (51, 4, 147, 0.061),
            (55, 7, 139, 0.11),
            (58, 12, 94, 0.23),
            (68, 12, 88, 0.077),
            (76, 9, 65, 0.186),
            (97, 0, 55, 0.162),
            (114, 3, 21, 0.19),
        ],
        78,
    )
    for x, y, w, h, run, tilt in [
        (-96, -18, 14, 47, 11, 0.16),
        (-68, -18, 25, 69, 13, 0.29),
        (-43, -25, 15, 86, 9, 0.36),
        (-26, -29, 8, 78, 11, 0.64),
        (-14, -15, 9, 62, 1, 0.21),
        (32, -12, 18, 44, 16, 0.3),
        (61, -19, 25, 73, 11, 0.12),
        (81, -23, 22, 62, 6, 0.14),
        (56, -39, 12, 55, -5, 0.42),
        (88, -48, 11, 36, -7, -0.51),
    ]:
        terrace(r, (x, y, 0), (w, w * 0.83), h, run, SHELF if w > 21 else SPUR, 5, tilt)
    tongue(
        r,
        [
            (13, 5, 56, 29),
            (15, -15, 46, 32),
            (14, -19, 38, 29),
            (10, -38, 31, 38),
            (5, -51, 27, 31),
            (2, -56, 14, 39),
            (-13, -79, 0, 56),
        ],
    )
    finish()


def saddle():
    begin("Cloud Reach • Whaleback Pass")
    r = Random(1638)
    ridge(
        r,
        [
            (-150, -1, 25, 0.06),
            (-123, -4, 48, 0.1),
            (-108, -1, 63, 0.21),
            (-84, 4, 64, 0.19),
            (-70, -5, 79, 0.06),
            (-49, 0, 88, 0.09),
            (-40, 6, 96, 0.084),
            (-37, 8, 89, 0.16),
            (-31, 11, 46, 0.072),
            (-17, 6, 39, 0.172),
            (2, 8, 35, 0.26),
            (18, 12, 38, 0.17),
            (33, 4, 45, 0.09),
            (51, 3, 51, 0.14),
            (64, 6, 65, 0.22),
            (72, 0, 69, 0.06),
            (89, 1, 71, 0.172),
            (93, 8, 56, 0.172),
            (113, -2, 46, 0.16),
            (132, 5, 30, 0.12),
            (150, 0, 19, 0.26),
        ],
        68,
    )
    for x, y, w, h, run in [
        (-73, -19, 31, 58, 9),
        (-52, -23, 13, 46, 7),
        (32, -29, 18, 32, 8),
        (71, -22, 17, 46, 0),
        (81, -21, 21, 36, 5),
        (116, -10, 29, 37, 12),
    ]:
        terrace(r, (x, y, 0), (w, w * 0.67), h, run, SPUR, 5, 0.39)
    tongue(
        r,
        [
            (3, 12, 39, 26),
            (0, -8, 33, 19),
            (-6, -23, 29, 19),
            (1, -38, 25, 24),
            (6, -46, 19, 23),
            (1, -64, 14, 28),
            (-4, -76, 0, 38),
        ],
    )
    finish(1.0)


def crown():
    begin("Red River • The balancing stones")
    r = Random(1091)
    butte = [
        (0, 1.5, None),
        (0.26, 1.04, DUST),
        (0.385, 0.68, SIENNA),
        (0.482, 0.653, GULCH),
        (0.874, 0.583, SIENNA),
        (0.902, 0.581, SUN),
        (0.94, 0.572, DUST),
        (1, 0.506, SUN),
    ]
    chimney = [
        (0, 2.9, None),
        (0.32, 1.23, SIENNA),
        (0.68, 0.83, GULCH),
        (0.71, 0.76, DUST),
        (0.861, 0.619, SIENNA),
        (0.92, 0.63, GULCH),
        (0.944, 0.73, DUST),
        (1, 0.681, SUN),
    ]
    apron = [
        (0, 1.31, None),
        (0.45, 0.85, DUST),
        (0.53, 0.78, GULCH),
        (0.57, 0.83, SUN),
        (1, 0.232, SIENNA),
    ]
    terrace(r, (28, 5, 0), (72, 49), 91, -5, butte, 12, 0.02)
    terrace(r, (-51, 6, 0), (52, 45), 52, 8, apron, 9, 0.023)
    terrace(r, (-61, -3, 0), (11, 10), 105, -3, chimney, 6, 0.025)
    terrace(r, (-33, 2, 0), (13, 9), 86, 3, chimney, 6, -0.06)
    # The slab sits in the top bed and overhangs the west face.
    terrace(
        r,
        (19, 2, 86),
        (35, 14),
        13,
        -2,
        [(0, 0.6, None), (0.47, 1.0, GULCH), (1, 1.0, SUN)],
        7,
        -0.18,
    )
    for x, y, h, w, run in [
        (-76, -3, 59, 7, 5),
        (-59, -12, 66, 7, 3),
        (-25, -5, 55, 14, 8),
        (-8, -11, 78, 2, 6),
        (34, -21, 79, 6, 2),
        (58, -12, 74, 8, -4),
        (86, -6, 49, 26, -19),
    ]:
        terrace(r, (x, y, 0), (w, 11), h, run, butte if w < 16 else apron, 5, 0.12)
    for x, y, w in [(-78, -23, 22), (-46, -25, 27), (0, -19, 32), (42, -21, 34)]:
        terrace(r, (x, y, 0), (w, w), 39, -7, apron, 6, 0.09)
    finish(1.0)
