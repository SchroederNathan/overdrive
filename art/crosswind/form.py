"""Indexed craft meshes, in metres and Z-up. Linear axes are shared by Blender and Exact."""

from math import sin, cos, tau, pi, sqrt
from random import Random

rng = Random(43017)
ivory, stone, light, sand, shade, shadow = (
    0xFFF0C8,
    0xE8C591,
    0xFFDEA1,
    0xD19B69,
    0xB27E59,
    0x7A4D39,
)
brass, gilt, bronze, coal = 0xF7A027, 0xFFE774, 0x98562B, 0x192D41
blue, aqua, teal, mint, ink = 0x1255A5, 0x3BDBDB, 0x166674, 0x89F5E1, 0x102840
red, pink, orange, yellow = 0xE34629, 0xFF3769, 0xFF7925, 0xFFBB29
oak, bark = 0xB46531, 0x60352B
green, lime, pine = 0x489E38, 0x9CCC39, 0x126459

X, Y, Z = (1, 0, 0), (0, 1, 0), (0, 0, 1)
meshes = []


def add(*vs):
    return tuple(sum(row) for row in zip(*vs))


def mul(v, f):
    return tuple(x * f for x in v)


def unit(v):
    return mul(v, 1 / sqrt(sum(q * q for q in v)))


def cross(a, b):
    x, y, z = a
    u, v, w = b
    return (y * w - z * v, z * u - x * w, x * v - y * u)


def axes(delta):
    n = unit(delta)
    x = unit(cross(n, Z if abs(n[2]) < 0.95 else Y))
    return x, cross(n, x)


def circle(a, u=X, v=Y):
    return add(mul(u, cos(a)), mul(v, sin(a)))


def tint(c, value):
    return sum(int(max(0, min(255, (c >> i & 255) * value))) << i for i in (0, 8, 16))


class Mesh:
    def __init__(self, name, *, fade=0, register=True):
        self.name = name
        # Non-solid ornament only. The high byte of the finish holds the
        # outer radius of the near-camera fade in sixteenths of a metre.
        self.fade = round(fade * 16)
        self.vertices = []
        self.index = []
        self.lookup = {}
        self.copies = []
        if register:
            meshes.append(self)

    def at(self, x=0, y=0, z=0, yaw=0, scale=1):
        self.copies.append((x, y, z, yaw, scale))
        return self

    def point(self, p, color, style):
        key = (*[round(v * 128) for v in p], style, color)
        if key not in self.lookup:
            self.lookup[key] = len(self.vertices)
            self.vertices.append(key)
        return self.lookup[key]

    def face(self, pts, c, k=0):
        ids = [self.point(p, c, k) for p in pts]
        for a, b in zip(ids[1:], ids[2:]):
            if len({ids[0], a, b}) == 3:
                self.index.extend((ids[0], a, b))

    def box(self, p, size, c, k=0, axes=(X, Y, Z)):
        x, y, z = [mul(v, n / 2) for n, v in zip(size, axes)]
        ring = [
            add(p, mul(x, i), mul(y, j))
            for i, j in [(-1, -1), (1, -1), (1, 1), (-1, 1)]
        ]
        lo = [add(t, mul(z, -1)) for t in ring]
        hi = [add(t, z) for t in ring]
        self.face(lo[::-1], c, k)
        self.face(hi, c, k)
        self.wrap(lo, hi, c, k)

    def wrap(self, lo, hi, c, k=0):
        for i in range(len(lo)):
            j = (i + 1) % len(lo)
            self.face([lo[i], lo[j], hi[j], hi[i]], c, k)

    def beam(self, a, b, r, c, k=0, n=6, caps=True):
        delta = add(b, mul(a, -1))
        u, v = axes(delta)
        ring = [mul(circle(i * tau / n + pi / n, u, v), r) for i in range(n)]
        lo, hi = [[add(p, t) for t in ring] for p in (a, b)]
        self.wrap(lo, hi, c, k)
        if caps:
            self.face(lo[::-1], c, k)
            self.face(hi, c, k)

    def lathe(self, p, profile, c, k=0, n=12):
        old = None
        for r, h in profile:
            ring = [
                add(p, (cos(i * tau / n) * r, sin(i * tau / n) * r, h))
                for i in range(n)
            ]
            if old:
                self.wrap(old, ring, c, k)
            old = ring

    def jewel(self, p, size, c, k=0, n=5):
        x, y, z = size
        ring = [
            add(p, (x * cos(i * tau / n), y * sin(i * tau / n), 0)) for i in range(n)
        ]
        for i in range(n):
            self.face([ring[i - 1], ring[i], add(p, (0, 0, z))], c, k)
            self.face([ring[i], ring[i - 1], add(p, (0, 0, -z))], c, k)

    def hoop(self, p, r, width, c, k=0, n=32, u=X, v=Z, section=5):
        # A round over a circular centreline, with an arbitrary plane.
        axis = cross(u, v)
        first = None
        for i in range(n):
            normal = circle(tau * i / n, u, v)
            center = add(p, mul(normal, r))
            ring = [
                add(center, mul(circle(tau * j / section, normal, axis), width))
                for j in range(section)
            ]
            if first is None:
                first = ring
            else:
                self.wrap(ring, last, c, k)
            last = ring
        self.wrap(first, last, c, k)

    def curve(self, points, r, c, k=0, n=5):
        for a, b in zip(points, points[1:]):
            self.beam(a, b, r, c, k, n, False)
