"""The Hollow King. Broken orbit, horned porcelain mask and a solar eclipse."""

from math import cos, sin, tau

from frontier import solid, tube
from mathutils import Vector as V

from .enamel import (
    BONE,
    GOLD,
    HONEY,
    MILK,
    PEARL,
    SIDES,
    WHITE,
    X,
    Y,
    Z,
    ball,
    crest,
    pipe,
    pivot,
    ring,
    shell,
)
from .frame import bellows, hand, sleeve
from .rig import Rig

AUBERGINE, CLOTH, AMETHYST, VIOLET = "281935", "583484", "7E4CA7", "A16CC0"
NIGHT, BRASS, BRIGHT, RUNE = "100C21", "D69841", "FFE998", "83F3FF"
VOID, ARC = "07051B", "FA97FF"


def kite(p, axis, scale, width, mat, shadow, glow):
    # Four clipped, asymmetric faces catch different plates of cel light.
    p = V(p)
    d = V(axis).normalized()
    wing = d.cross(Y).normalized()
    a = p - d * scale
    b = p - wing * width
    c = p + d * scale
    e = p + wing * width
    face = p + Y * (0.497 * width) + wing * width * 0.134
    back = p - Y * (0.474 * width)
    solid(
        [a, b, c, e, face, back],
        [
            (0, 4, 1),
            (1, 4, 2),
            (2, 4, 3),
            (3, 4, 0),
            (1, 5, 0),
            (2, 5, 1),
            (3, 5, 2),
            (0, 5, 3),
        ],
        [mat, glow, mat, shadow, shadow, mat, shadow, mat],
    )


def halo(r):
    p = V((0, -0.061, 0.776))
    for i in [0, 1]:
        sign = 1 if not i else -1
        r.new(
            f"Sundial {i}",
            p,
            spin=(0, 0.236 * sign, 0),
            draw=(0, 0.949 * sign, 0),
            second=(0, -0.758 * sign, 0),
            release=(0, 1.239 * sign, 0),
            follow=(0, -1.04 * sign, 0),
            entry=(0.46, 0.95 * sign, 0),
        )
        radius = 0.214 if not i else 0.176
        n = 11 if not i else 8
        thick = 0.027 if not i else 0.011
        for j in range(n):
            if j in (2, 6, 10) and not i:
                continue
            a = tau * j / n
            span = tau * 0.842 / n
            end = p + Y * 0.008 * i
            ring(
                end,
                Y,
                radius - thick,
                radius,
                0.026,
                BRASS if not i else CLOTH,
                5,
                span,
                a,
            )
            ring(
                end + Y * 0.014,
                Y,
                radius - 0.009,
                radius - 0.004,
                0.007,
                BRIGHT if not i else ARC,
                5,
                span,
                a,
            )
        for j in range(n):
            a = tau * j / n
            d = V((cos(a), 0, sin(a)))
            tip = p + d * (radius + 0.023)
            kite(
                tip,
                d,
                0.056 if not i and j % 2 else 0.026,
                0.019 if not i else 0.007,
                AUBERGINE,
                NIGHT,
                AMETHYST if not i else GOLD,
            )
            if not i:
                kite(tip + d * 0.067, d, 0.011, 0.006, BRASS, CLOTH, BRIGHT)


def mask(r):
    p = V((0, 0.061, 0.771))
    r.new(
        "Ceremonial mask",
        p,
        idle=(0.071, 0.092, 0.23),
        draw=(-0.256, 0.067, 0),
        release=(0.331, -0.044, 0),
        second=(0.178, -0.166, -0.129),
        follow=(-0.21, 0.05, 0),
        entry=(-0.428, 0, 0.15),
        hz=1.412,
    )
    # Swept cheekbones, recessed sockets and a long split lower mask.
    shell(
        p,
        [
            (-0.073, 0.022, 0.03, 0.053),
            (-0.018, 0.039, 0.057, 0.031),
            (0.022, 0.068, 0.062, 0.011),
            (0.063, 0.062, 0.056, 0),
            (0.092, 0.034, 0.031, -0.009),
        ],
        [PEARL, MILK, MILK, WHITE],
        10,
    )
    for s in SIDES:
        pipe(
            [
                p + V((s * 0.05, -0.002, 0.026)),
                p + V((s * 0.073, 0.001, 0.067)),
                p + V((s * 0.052, -0.01, 0.109)),
                p + V((s * 0.048, 0.007, 0.127)),
            ],
            0.021,
            BRASS,
            8,
            0.002,
        )
        pipe(
            [
                p + V((s * 0.043, 0.039, 0.062)),
                p + V((s * 0.011, 0.071, 0.03)),
                p + V((s * 0.014, 0.084, -0.009)),
                p + V((s * 0.009, 0.094, -0.069)),
            ],
            0.011,
            BONE,
            6,
            0.003,
        )
        a = p + V((0.012 * s, 0.091, 0.008))
        tube(a, a + V((0.043 * s, -0.024, 0.016)), 0.012, NIGHT, 0.013, 6)
        tube(a + Y * 0.013, a + V((0.033 * s, -0.008, 0.016)), 0.005, RUNE, 0.003, 5)
    crest(0, 0.155, 0.778, 0.023, 0.064, 0.009, MILK)
    pipe([p + Y * 0.088 - Z * 0.026, p + Y * 0.09 - Z * 0.067], 0.003, AUBERGINE)
    kite(p + V((0, 0.062, 0.066)), Z, 0.033, 0.013, PEARL, BONE, WHITE)


def robe(r):
    # Layered strips are individually rigged. The central brocade lies
    # just proud of the backing cloth and carries the same gold geometry
    # as the cracked Court gate.
    for j in range(9):
        a = tau * j / 9
        radial = V((sin(a), cos(a), 0))
        across = V((cos(a), -sin(a), 0))
        p = radial * 0.112 + Z * 0.427
        r.new(
            f"Skirt {j}",
            p,
            idle=(-0.097 * cos(a), 0.108 * sin(a), 0.076),
            step=(-0.246, 0.096, 0),
            draw=(-0.326 * cos(a), 0.326 * sin(a), 0.241),
            release=(-0.141 * cos(a), 0.136 * sin(a), -0.153),
            second=(-0.227 * cos(a), 0.192 * sin(a), -0.376),
            follow=(-0.066 * cos(a), 0.163 * sin(a), 0.19),
            entry=(0.114 * cos(a), -0.116 * sin(a), 0.225),
            phase=2 * a,
            hz=2.096,
        )
        length = 0.377 if j == 0 else 0.361 - 0.081 * abs(sin(a * 1.8))
        size = 0.052 if j else 0.067

        def uv(x, t, layer=0, r=radial, u=across, p=p, l=length, w=size):
            return (
                p
                + u * (x * w * (0.78 + t * 0.471))
                + r * (t * (0.061 + 0.062 * t) + layer)
                + Z * (-l * t)
            )

        points = [
            uv(-1, 0),
            uv(1, 0),
            uv(1, 0.881),
            uv(0.521, 0.828),
            uv(0, 1),
            uv(-0.629, 0.874),
            uv(-1, 0.842),
            uv(0, 0.432, 0.013),
        ]
        solid(
            points,
            [(i, (i + 1) % 7, 7) for i in range(7)],
            [AMETHYST, CLOTH, CLOTH, AUBERGINE, CLOTH, CLOTH, AUBERGINE],
        )
        for s in SIDES:
            pipe(
                [uv(s, 0.01), uv(s, 0.87), uv(0.521 * s, 0.825), uv(0, 1)],
                0.0046,
                BRASS,
                5,
                0.0026,
            )
        for y in [0.129, 0.416]:
            pipe(
                [uv(-0.941, y, 0.003), uv(0, y + 0.19, 0.014), uv(0.941, y, 0.003)],
                0.003,
                BRIGHT,
                4,
            )
        kite(uv(0, 0.314, 0.018), Z, 0.037, 0.019, CLOTH, BRASS, AMETHYST)
    r.use()
    ring((0, 0, 0.425), Z, 0.069, 0.144, 0.048, AUBERGINE, 11)
    ring((0, 0, 0.431), Z, 0.119, 0.151, 0.014, GOLD, 11)
    crest(0, 0.146, 0.411, 0.146, 0.152, 0.027, BRASS)
    kite((0, 0.176, 0.41), Z, 0.048, 0.037, AMETHYST, CLOTH, ARC)


def stole(r, s, body):
    p = V((s * 0.141, 0.134, 0.731))
    parent = body
    for j in range(3):
        q = p + V((s * (0.013 + 0.023 * j), 0.021, -0.178))
        parent = r.new(
            f"Stole.{s}.{j}",
            p,
            parent,
            idle=(0.042, 0.054 * s, -0.048),
            phase=s + j * 0.867,
            draw=(0.081, 0.128 * s, 0.061),
            release=(-0.126, -0.234 * s, 0.098),
            second=(0.119, 0.113 * s, 0.093),
            follow=(0.017, -0.107 * s, 0.21),
            hz=2.826,
        )
        d = X * 0.023
        t = q - Z * (0.058 if j == 2 else 0.017)
        solid([p - d, p + d, q + d, t, q - d], [(0, 1, 2, 4), (2, 3, 4)], CLOTH)
        for sign in SIDES:
            pipe([p + d * sign, q + d * sign, t], 0.0026, BRASS)
        kite(p.lerp(q, 0.397) + Y * 0.007, Z, 0.041, 0.014, AMETHYST, BRASS, BRIGHT)
        p = q


def arms(r, s, body):
    p = V((s * 0.192, 0, 0.693))
    k = V((s * 0.282, -0.012, 0.543))
    t = V((s * 0.342, 0.083, 0.403))
    r.use(body)
    ball(p, 0.08, NIGHT, 10, 6)
    arm = r.new(
        f"Arm.{s}",
        p,
        body,
        idle=(0.114, -s * 0.111, 0.036),
        step=(0.161, 0.031 * s, 0.167 * s),
        draw=(0.296, -s * 1.135, -0.097 * s),
        release=(0.226, -s * 0.511, -0.427 * s),
        second=(1.612 if s < 0 else 0.319, -s * (0.163 if s < 0 else 0.946), 0.114 * s),
        follow=(0.946, 0.613 * s, 0.573 * s),
        entry=(0.441, 0.272 * s, 0.665 * s),
        hz=2.097,
        phase=s,
    )
    bellows(p, k, 0.049)
    sleeve(p.lerp(k, 0.146), p.lerp(k, 0.633), 0.067, CLOTH)
    shell(
        p,
        [
            (-0.061, 0.097, 0.107, 0),
            (-0.043, 0.117, 0.111, 0),
            (-0.018, 0.109, 0.114, 0.003),
            (0.056, 0.073, 0.105, 0),
            (0.076, 0.042, 0.071, 0),
            (0.091, 0.019, 0.039, 0),
        ],
        [BRASS, AMETHYST, CLOTH, AMETHYST, GOLD],
        10,
    )
    ring(p - X * s * 0.062, X, 0.103, 0.126, 0.022, BRASS, 14)
    ring(p - X * s * 0.051, X, 0.107, 0.123, 0.014, BRIGHT, 14)
    ring(p + Z * 0.011, Z, 0.092, 0.099, 0.014, BRASS, 12)
    kite(p + Y * 0.122, Z, 0.049, 0.029, BRASS, CLOTH, HONEY)
    frame = r.new(
        f"Vambrace.{s}",
        k,
        arm,
        idle=(0.172, -s * 0.063, 0.081),
        draw=(0.443, 0.19 * s, 0.283 * s),
        release=(-0.431, 0.119 * s, 0.236 * s),
        second=(0.22 if s < 0 else 0.794, -0.34 * s, 0.338 * s),
        follow=(0.15, 0.067 * s, 0.173 * s),
        entry=(1.269, 0.22 * s, 0.043 * s),
        hz=2.333,
        phase=s,
    )
    pivot(k, s, 0.047, BRASS, BONE)
    sleeve(k, t, 0.084, CLOTH, 0.053)
    for j in (0, 1):
        q = k.lerp(t, 0.109 + 0.754 * j)
        ring(q, k - t, 0.049 - 0.023 * j, 0.074 - 0.017 * j, 0.025, BRASS, 10)
    p = k.lerp(t, 0.442) + X * s * 0.061
    pipe(
        [p - Z * 0.061, p + Z * 0.009, p + V((s * 0.028, -0.055, 0.127))],
        0.024,
        BRASS,
        6,
        0.001,
    )
    kite(p + Y * 0.061, Z, 0.093, 0.045, AMETHYST, BRASS, VIOLET)
    kite(p + Y * 0.083, Z, 0.045, 0.024, CLOTH, BRASS, ARC)
    stem = hand(r, frame, t, s, 0.063, AMETHYST, BRASS, close=0.061, long=1.372)
    # The lit palm projects through the articulated fingers.
    q = t + V((0, 0.046, -0.058))
    r.new(
        f"Hand seal.{s}",
        q,
        stem,
        spin=(0, 1.127 * s, 0),
        draw=(0, s * 0.579, 0),
        second=(0, s * 1.79, 0),
    )
    ball(q, 0.025, ARC, 9, 4)
    for j in range(6):
        d = V((sin(tau * j / 6), 0, cos(tau * j / 6)))
        kite(q + d * 0.037, d, 0.016, 0.006, BRASS, CLOTH, RUNE)


def eclipse():
    r = Rig(
        14,
        "The eclipse",
        (0, 0, 0.551),
        idle=(0.034, 0.038, 0.079),
        step=(0.047, 0.11, 0.091),
        draw=(0.104, 0, 0.211),
        release=(-0.187, 0, -0.326),
        second=(0.041, -0.086, -0.258),
        follow=(-0.241, 0.037, 0.145),
        entry=(0.094, 0, -0.346),
        hz=1.917,
    )
    robe(r)
    body = r.new(
        "Eclipse cuirass",
        (0, 0, 0.523),
        idle=(0.046, -0.011, 0.067),
        draw=(-0.196, 0, 0.241),
        release=(0.093, 0, -0.42),
        second=(0.214, -0.078, 0.041),
        follow=(-0.154, 0.132, 0.271),
        entry=(-0.256, 0, 0.126),
        hz=1.571,
    )
    shell(
        (0, 0, 0.612),
        [
            (-0.119, 0.082, 0.076, 0),
            (-0.081, 0.119, 0.103, 0),
            (-0.053, 0.142, 0.129, 0),
            (0.032, 0.179, 0.138, 0),
            (0.088, 0.166, 0.111, -0.011),
            (0.136, 0.089, 0.077, -0.021),
        ],
        [NIGHT, BRASS, CLOTH, AMETHYST, NIGHT],
        12,
    )
    ring((0, 0, 0.727), Z, 0.09, 0.139, 0.053, AUBERGINE, 13)
    ring((0, 0, 0.752), Z, 0.111, 0.142, 0.014, BRASS, 13)
    shell(
        (0, 0, 0.486),
        [
            (-0.054, 0.089, 0.087, 0),
            (-0.014, 0.072, 0.061, 0),
            (0.036, 0.099, 0.093, 0),
        ],
        [NIGHT, AUBERGINE],
        9,
    )
    for s in SIDES:
        pipe(
            [
                (s * 0.074, 0.097, 0.754),
                (s * 0.083, 0.139, 0.662),
                (s * 0.142, 0.061, 0.64),
                (s * 0.118, 0.071, 0.558),
            ],
            0.011,
            BRASS,
        )
        kite((s * 0.118, 0.112, 0.679), Z, 0.046, 0.021, BRASS, CLOTH, AMETHYST)
    p = V((0, 0.129, 0.579))
    r.new(
        "Event horizon",
        p,
        body,
        spin=(0, -0.61, 0),
        draw=(0, -1.514, 0),
        second=(0, 1.349, 0),
    )
    ball(p, (0.094, 0.071, 0.094), VOID, 18, 10)
    r.emitter(p + Y * 0.072)
    for radius, w, mat in [
        (0.093, 0.018, BRASS),
        (0.086, 0.014, AMETHYST),
        (0.083, 0.005, ARC),
    ]:
        ring(p + Y * 0.035, Y, radius, radius + w, 0.018, mat, 20)
    for j in range(9):
        d = V((cos(j * tau / 9), 0, sin(j * tau / 9)))
        kite(p + d * 0.116, d, 0.041, 0.014, BRASS, CLOTH, HONEY)
    for s in SIDES:
        stole(r, s, body)
        arms(r, s, body)
    halo(r)
    mask(r)
    center = V((0, -0.006, 0.454))
    r.new(
        "Satellites",
        center,
        spin=(0, 0, -0.561),
        draw=(0, 0, -0.94),
        second=(0, 0, 1.18),
        entry=(0, 0, 0.963),
    )
    for j in range(17):
        a = tau * j / 17
        d = V((sin(a), cos(a), 0))
        h = 0.317 * sin(a * 3.22) + 0.152 * sin(2 * a)
        u = 0.274 + 0.123 * (0.5 + 0.5 * sin(j * 5.126))
        kite(
            center + d * u + Z * h,
            Z + d * 0.336,
            0.012 if j % 2 else 0.033,
            0.009 if j % 2 else 0.016,
            CLOTH,
            NIGHT,
            VIOLET,
        )
    return r
