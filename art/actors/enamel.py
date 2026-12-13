"""Shared curved armour, hinges, wiring, lanterns and folded sheet edges."""

from math import cos, sin, tau

from frontier import fin, loft, solid, tube, wheel
from mathutils import Vector as V

X, Y, Z = V((1, 0, 0)), V((0, 1, 0)), V((0, 0, 1))
SIDES = (-1, 1)
INK, COAL, STEEL, ASH, TIN = "1D1B2B", "3E3541", "605868", "8A8390", "A7ACAD"
COPPER, GOLD, HONEY, FIRE, WHITE = "BD6331", "F4AA27", "FFD978", "FF5C11", "FFF0BC"
RED, RUST, OX = "D44A31", "863A2B", "522B2C"
MILK, PEARL, BONE = "FFF0D3", "EACFA0", "AC8870"
SEA, SKY, TURQ = "1C4E55", "49CAC1", "86FFEA"


def ball(c, r, paint, n=9, m=5, rot=None):
    c = V(c)
    if isinstance(r, (float, int)):
        r = (r, r, r)
    rows = []
    for j in range(m + 1):
        a = (j / m - 0.5) * 3.023
        loop = []
        for i in range(n):
            t = i * tau / n
            q = V((r[0] * cos(t) * cos(a), r[1] * sin(t) * cos(a), r[2] * sin(a)))
            if rot:
                q = rot @ q
            loop.append(c + q)
        rows.append(loop)
    loft(rows, paint)


def shell(c, profile, paint, n=10):
    c = V(c)
    rows = [
        [c + V((a * cos(i * tau / n), dy + b * sin(i * tau / n), z)) for i in range(n)]
        for z, a, b, dy in profile
    ]
    if isinstance(paint, list):
        paint = [p for p in paint for _ in range(n)] + [paint[0], paint[-1]]
    loft(rows, paint)


def ring(c, axis, inner, outer, depth, paint, n=16, span=tau, angle=0):
    axis = V(axis).normalized()
    u = axis.orthogonal().normalized()
    v = axis.cross(u)
    c = V(c)
    end = n if span == tau else n + 1
    corners = [(inner, -1), (outer, -1), (outer, 1), (inner, 1)]
    pts = []
    for i in range(end):
        t = angle + i * span / n
        d = u * cos(t) + v * sin(t)
        pts.extend(
            c + axis * (depth * sign * 0.5) + d * radius for radius, sign in corners
        )
    faces = []
    for i in range(n):
        for a in range(4):
            b = (a + 1) % 4
            j = (i + 1) % end
            faces.append((4 * i + a, 4 * j + a, 4 * j + b, 4 * i + b))
    if end > n:
        faces.extend([(0, 1, 2, 3), tuple(range(4 * n + 3, 4 * n - 1, -1))])
    solid(pts, faces, paint)


def pipe(points, r, color, n=5, tip=None):
    # Parallel transport along a path, with no disconnected tube ends.
    path = list(map(V, points))
    u = (path[1] - path[0]).orthogonal().normalized()
    rows = []
    for i, p in enumerate(path):
        axis = (path[min(i + 1, len(path) - 1)] - path[max(0, i - 1)]).normalized()
        v = axis.cross(u).normalized()
        u = v.cross(axis).normalized()
        d = r if tip is None else r + (tip - r) * i / (len(path) - 1)
        rows.append(
            [p + d * (u * cos(j * tau / n) + v * sin(j * tau / n)) for j in range(n)]
        )
    loft(rows, color)


def pivot(p, sign, size, copper=COPPER, cap=TIN):
    p = V(p)
    for a, b, r, c in [
        (-0.68, 0.56, 1.0, INK),
        (0.53, 0.88, 0.879, copper),
        (0.85, 1.03, 0.55, STEEL),
        (1.01, 1.119, 0.289, cap),
    ]:
        tube(p + X * (a * sign * size), p + X * (b * sign * size), r * size, c, n=8)


def joint(p, q, size, paint, tip=None, n=8):
    p, q = V(p), V(q)
    tube(p, q, size * 0.47, INK, n=n)
    tube(p.lerp(q, 0.101), p.lerp(q, 0.221), size * 0.87, STEEL, n=n)
    tube(p.lerp(q, 0.195), p.lerp(q, 0.68), size, paint, tip or size * 0.71, n=n)
    tube(p.lerp(q, 0.674), p.lerp(q, 0.742), size * 0.761, COAL, n=n)
    tube(p.lerp(q, 0.754), p.lerp(q, 0.817), size * 0.611, TIN, n=n)


def lamp(p, r, rim=COPPER, glow=FIRE, n=12):
    p = V(p)
    for zy, depth, scale, c in [
        (-0.17, 0.63, 1.12, INK),
        (0.09, 0.36, 1.0, rim),
        (0.28, 0.19, 0.818, OX),
        (0.39, 0.14, 0.701, glow),
        (0.47, 0.093, 0.461, HONEY),
    ]:
        wheel(p.x, p.y + r * zy, p.z, r * scale, r * depth, c, n)
    ball(p + Y * r * 0.491, (r * 0.324, r * 0.154, r * 0.324), WHITE, 7, 3)
    ball(p + V((-0.31, 0.475, 0.391)) * r, r * 0.119, "FFFFED", 5, 3)


def feather(root, tip, bulge, width, thick, paint, edge):
    root, tip = V(root), V(tip)
    d = (tip - root).normalized()
    axis = Z if abs(d.z) < 0.88 else X
    side = axis.cross(d).normalized()
    frames = []
    for t, w in [(0, 0.317), (0.38, 1.0), (0.761, 0.69), (1, 0.04)]:
        p = root.lerp(tip, t) + V(bulge) * (4 * t * (1 - t))
        frames.append(
            [
                p + side * (width * w),
                p + axis * thick * w,
                p - side * width * w,
                p - axis * thick * w,
            ]
        )
    loft(frames, [paint, paint, edge, edge] * 3 + [edge, paint])


def crest(x, y, z, w, h, d, paint, bend=0.0):
    fin(
        [
            (x - w / 2, z - h * 0.17),
            (x - 0.31 * w, z + 0.44 * h),
            (x + 0.18 * w + bend, z + 0.57 * h),
            (x + 0.5 * w, z + 0.23 * h),
            (x + 0.44 * w, z - 0.182 * h),
            (x - 0.06 * w, z - 0.6 * h),
        ],
        y,
        d,
        paint,
    )
