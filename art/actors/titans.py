"""The ironworks foreman and the quarry's last intact walking foundry."""

from math import cos, pi, sin, tau

from frontier import box, loft, solid, tube
from mathutils import Vector as V

from .enamel import (
    BONE,
    COAL,
    COPPER,
    FIRE,
    GOLD,
    HONEY,
    INK,
    MILK,
    OX,
    PEARL,
    RED,
    RUST,
    SIDES,
    STEEL,
    TIN,
    WHITE,
    X,
    Y,
    Z,
    ball,
    crest,
    lamp,
    pipe,
    pivot,
    ring,
    shell,
)
from .frame import bellows, hand, legs, sleeve
from .rig import Rig

CHERRY, CLARET, CAPE, BRASS = "C93925", "6B2027", "92212D", "AC6C36"
STONE, CHALK, WASH, PATINA = "C5B092", "FFF3CC", "E4D7B4", "619882"


def grill(p, scale, number, plate):
    p = V(p)
    ball(p, (0.122 * scale, 0.044 * scale, 0.105 * scale), OX, 12, 6)
    ring(p, Y, 0.102 * scale, 0.117 * scale, 0.063 * scale, plate, 14)
    ring(
        p + Y * 0.033 * scale, Y, 0.092 * scale, 0.106 * scale, 0.016 * scale, COAL, 16
    )
    for j in range(number):
        x = j / (number - 1) * 2 - 1
        c = p + V((x * 0.073, 0.045, 0)) * scale
        w = scale * 0.056 / number
        d = (0.079 - 0.036 * x * x) * scale
        ball(c, (w * 1.31, w * 0.914, d), FIRE, 7, 5)
        tube(
            c - Z * d * 0.774 + Y * w * 0.707,
            c + Z * d * 0.724 + Y * w * 0.707,
            w * 0.56,
            HONEY,
            n=6,
        )
    for n in range(8):
        p1 = p + V((cos(n * tau / 8) * 0.111, 0.036, sin(n * tau / 8) * 0.111)) * scale
        tube(p1, p1 + Y * 0.008 * scale, 0.0063 * scale, TIN, n=6)


def chain(r, name, parent, p, s, n):
    # Alternate the link planes. Group them in short hanging sections to
    # keep the far end lagging behind the stroke of the shoulder.
    parent = r.new(
        name,
        p,
        parent,
        idle=(0.187, 0.091 * s, 0.031),
        step=(-0.374, -0.076 * s, 0),
        draw=(-1.847, -0.031 * s, 0),
        release=(0.332, 0, 0),
        second=(-0.911, 0.051 * s, 0),
        follow=(0.36, 0.058 * s, 0),
        hz=4.173,
        phase=s,
    )
    for j in range(n):
        c = p - Z * (0.031 * j + 0.014)
        if j == n // 2:
            r.new(
                name + ".tail",
                c + Z * 0.013,
                parent,
                idle=(0.141, s * 0.139, 0),
                step=(-0.289, -s * 0.036, 0),
                draw=(-0.583, 0.277 * s, 0.091),
                release=(-0.253, 0, 0),
                second=(-0.324, 0, 0),
                hz=3.824,
                phase=s - 0.774,
            )
        u = X if j % 2 else Y
        pts = [
            c + u * 0.012 * cos(tau * k / 8) + Z * 0.021 * sin(tau * k / 8)
            for k in range(8)
        ]
        pipe([*pts, pts[0]], 0.0057, STEEL if j % 2 else BONE, 5)


def quartz(p, delta, w):
    p = V(p)
    d = V(delta)
    axis = d.normalized()
    u = axis.orthogonal().normalized()
    v = axis.cross(u)
    rings = []
    for h, t in [(-0.065, 0.577), (0.273, 1.0), (0.746, 0.813), (1, 0.053)]:
        rings.append(
            [
                p + d * h + (u * cos(j * tau / 5) + v * sin(j * tau / 5)) * w * t
                for j in range(5)
            ]
        )
    loft(
        rings,
        [
            STONE,
            BONE,
            STONE,
            OX,
            STEEL,
            PEARL,
            STONE,
            BONE,
            STONE,
            WASH,
            MILK,
            PEARL,
            WHITE,
            CHALK,
            STONE,
            BONE,
            WHITE,
        ],
    )


def crown(r, body):
    # Crystal growth erupts from a fractured casting, leaving the inner
    # machinery and the inset striped shoulder protectors exposed.
    for s in SIDES:
        p = V((s * 0.252, 0, 0.796))
        r.new(
            f"Geode.{s}",
            p,
            body,
            idle=(0.02, 0.046 * s, 0),
            draw=(0.031, -0.441 * s, 0.128 * s),
            release=(-0.132, 0.081 * s, 0),
            second=(0.217, 0.221 * s, 0),
            follow=(0, -0.293 * s, 0),
            entry=(0, 0.413 * s, 0),
        )
        ball(p, (0.135, 0.145, 0.122), WASH, 10, 6)
        ring(p - X * s * 0.072, X, 0.132, 0.163, 0.036, BRASS, 14)
        ring(p - X * s * 0.079, X, 0.127, 0.168, 0.012, GOLD, 14)
        ring(p - Z * 0.047, Z, 0.119, 0.15, 0.039, BRASS, 10)
        pivot(p + X * s * 0.117, s, 0.053, BONE, TIN)
        for j, (x, y, z, dx, dy, dz, w) in enumerate(
            [
                (0.012, 0, 0.053, 0.113, -0.051, 0.146, 0.074),
                (0.076, 0, 0.022, 0.143, 0.036, 0.071, 0.053),
                (0.053, 0.063, 0.039, 0.066, 0.078, 0.071, 0.043),
                (0.053, -0.067, 0.04, 0.049, -0.143, 0.059, 0.052),
                (0.011, -0.046, 0.072, 0.013, -0.041, 0.11, 0.037),
                (0.074, 0.049, 0, 0.097, 0.071, 0.007, 0.036),
                (0.013, 0.079, 0.017, 0.05, 0.073, 0.066, 0.042),
                (0.079, -0.045, 0.028, 0.111, -0.081, 0.089, 0.061),
            ]
        ):
            quartz(p + V((x * s, y, z)), (s * dx, dy, dz + sin(j + s) * 0.007), w)
        lamp(p + V((-0.055 * s, 0.143, 0)), 0.043, BRASS, HONEY)
        for i in range(3):
            tube(
                p + V((s * 0.036 * i, 0.132, -0.063)),
                p + V((s * (0.036 * i + 0.018), 0.124, -0.031)),
                0.009,
                INK,
                n=5,
            )


def arms(r, body, giant):
    for s in SIDES:
        p = V((s * (0.239 if giant else 0.201), 0, 0.767))
        k = V((s * (0.311 if giant else 0.259), -0.027, 0.578))
        t = V((s * (0.35 if giant else 0.329), 0.09, 0.422 if giant else 0.414))
        w = 0.097 if giant else 0.081
        coat = WASH if giant else RED
        r.use(body)
        ball(p, (w, w, w), STEEL)
        phase = pi if s < 0 else 0
        # Goliath draws both arms overhead for Quake. Fault winds one
        # shoulder back. World Breaker opens to the sky then sweeps
        # inwards for Collapse. Chest and helmet counterbalance the load.
        arm = r.new(
            f"Shoulder.{s}",
            p,
            body,
            idle=(0.078, s * 0.049, 0.061),
            step=(0.574, 0.086 * s, 0.054),
            pitch=0.116,
            phase=phase,
            draw=(
                1.524 if giant else 2.174,
                -s * (0.861 if giant else 0.191),
                -0.198 * s,
            ),
            release=(1.308 if giant else 0.396, -0.29 * s, 0.24 * s),
            second=(
                1.023 if giant else (1.374 if s > 0 else -0.794),
                -s * (0.841 if giant else 0.329),
                s * 0.117,
            ),
            follow=(
                0.539 if giant else (1.133 if s < 0 else -0.266),
                0.277 * s,
                0.113 * s,
            ),
            entry=(0.824, -0.448 * s, 0),
            hz=2.113,
        )
        bellows(p, k, w * 0.788, 6)
        if giant:
            tube(p.lerp(k, 0.021), p.lerp(k, 0.441), w * 0.987, BRASS, w * 0.866, 9)
        else:
            shell(
                p,
                [
                    (-0.063, 0.087, 0.099, 0),
                    (-0.043, 0.119, 0.121, 0),
                    (-0.024, 0.119, 0.122, 0),
                    (0.047, 0.094, 0.107, 0.006),
                    (0.083, 0.057, 0.058, 0.011),
                    (0.093, 0.01, 0.012, 0.011),
                ],
                [OX, BRASS, CHERRY, RED, COPPER],
            )
            ring(p - X * s * 0.068, X, 0.098, 0.136, 0.019, BONE, 14)
            for a in (0, 0.73, 1.46):
                d = V((s * cos(a), 0, sin(a)))
                q = p + d * 0.084
                tube(q, q + d * 0.042, 0.034, BONE, 0.026, 8)
                tube(q + d * 0.038, q + d * 0.103, 0.026, TIN, 0.002, 6)
            for j in range(4):
                a = 0.25 + j * 0.661
                d = V((s * 0.111 * cos(a), 0.119 * sin(a), -0.028))
                ball(p + d, 0.009, PEARL, 6, 3)
            lamp(p + Y * 0.113, 0.024, BRASS)
            chain(r, f"Chain.{s}", arm, p + Y * 0.113, s, 6)
        fore = r.new(
            f"Ram.{s}",
            k,
            arm,
            idle=(0.102, s * 0.047, 0.046),
            step=(-0.274, 0.037, 0),
            pitch=0.286,
            draw=(0.473 if giant else 0.317, -0.074 * s, -0.186 * s),
            release=(-0.414 if giant else -0.474, 0.133 * s, 0),
            second=(0.872 if giant else 0.494, 0, 0.213 * s),
            follow=(0.087 if giant else -0.396, 0, 0.287 * s),
            entry=(0.261, 0.031 * s, 0),
            phase=phase,
        )
        pivot(k, s, w * 0.806, BRASS, TIN)
        sleeve(k, t, w, coat, w * (0.773 if giant else 0.963))
        for j in SIDES:
            f = 0.186 if j < 0 else 0.778
            a = k.lerp(t, f)
            b = k.lerp(t, f + 0.117)
            tube(a, b, w * (1.033 if j < 0 else 0.929), BRASS, n=10)
            tube(
                a.lerp(b, 0.143),
                a.lerp(b, 0.391),
                w * (1.044 if j < 0 else 0.942),
                GOLD if giant else PEARL,
                n=10,
            )
        if giant:
            q = k.lerp(t, 0.47) + X * 0.086 * s
            crest(q.x, q.y + 0.024, q.z, 0.106, 0.189, 0.138, STONE, s * 0.023)
            pivot(q + X * s * 0.027, s, 0.041, BRASS, STEEL)
            for j in range(3):
                u = q + V((0.043 * s, -0.045 + j * 0.032, -0.036 + j * 0.019))
                tube(u, u + X * s * 0.007, 0.008 if j else 0.014, PATINA, n=6)
        else:
            ring(k.lerp(t, 0.487), t - k, 0.065, 0.091, 0.037, RUST, 12)
            for j in range(9):
                a = tau * j / 9
                u = V((cos(a), sin(a) * 0.85, sin(a) * 0.526))
                q = k.lerp(t, 0.51) + u * 0.09
                ring(q, u if j % 2 else Z, 0.01, 0.018, 0.011, STEEL, 7)
        hand(
            r,
            fore,
            t,
            s,
            w * 0.776,
            coat,
            BRASS,
            close=0.564 if not giant else 0.201,
            long=1.161,
        )


def banner(r, body):
    p = V((0.107, 0.038, 0.822))
    # Three overlapping rows of torn fabric, travelling across the back
    # and trailing behind the left shoulder.
    rows = []
    for j in range(6):
        x = -0.188 + 0.081 * j
        rows.append(
            [
                V((x, 0.016, 0.853 - 0.021 * abs(j - 2.5))),
                V((x + 0.054, -0.199, 0.771 - 0.013 * abs(j - 2.5))),
                V(
                    (
                        x + 0.111,
                        -0.3 - 0.018 * cos(j * 1.54),
                        0.597 + 0.076 * sin(j * 0.59),
                    )
                ),
                V(
                    (
                        x + 0.239,
                        -0.466 + 0.021 * sin(j * 2.54),
                        0.359 + 0.094 * abs(sin(j * 7)),
                    )
                ),
            ]
        )
    parent = body
    for i in range(3):
        parent = r.new(
            f"Mantle {i}",
            p,
            parent,
            idle=(0.116, 0.071, 0.043),
            step=(-0.082, 0.116, 0.086),
            draw=(-0.319, -0.16, 0.067),
            release=(0.211, 0.11, 0),
            second=(-0.124, -0.147, -0.31),
            follow=(-0.072, 0.346, 0.041),
            entry=(0.131, 0.066, 0.109),
            phase=i * 0.813,
            hz=3.03,
        )
        for j in range(5):
            a, b = rows[j][i : i + 2]
            c, d = rows[j + 1][i : i + 2]
            ink = CLARET if j % 2 else CAPE
            if i == 2:
                m = b.lerp(d, 0.528) + V((-0.041, 0, 0.116))
                solid(
                    [a, b, m, d, c],
                    [(0, 1, 2), (0, 2, 4), (2, 3, 4)],
                    [CAPE, ink, CLARET],
                )
            else:
                solid(
                    [a, b, d, c],
                    [(0, 1, 2), (2, 3, 0)],
                    [ink, CLARET if j % 2 else RED],
                )
            tube(a, b, 0.006, RED if j % 2 else CLARET, 0.004, n=4)
        p = rows[2][i + 1]


def vents(r, body, giant):
    r.use(body)
    for s in SIDES:
        p = V((s * (0.111 if giant else 0.091), -0.105, 0.687))
        q = V((p.x * 1.117, -0.143, 1.012 if giant else 0.92))
        if s > 0:
            r.emitter(q)
        rad = 0.039 if giant else 0.029
        tube(p, q, rad, STEEL if giant else COPPER, n=10)
        for t in (0.353, 0.49, 0.91):
            tube(p.lerp(q, t), p.lerp(q, t + 0.079), rad * 1.21, BRASS, n=10)
        ring(q, q - p, rad * 0.729, rad * 1.146, 0.028, COAL, 10)
        tube(q, q + Z * 0.009, rad * 0.741, FIRE if giant else INK, n=8)


def goliath():
    r = Rig(
        12,
        "The chained crucible",
        (0, 0, 0.461),
        idle=(0.037, 0.028, 0.052),
        step=(-0.067, 0.041, -0.136),
        pitch=-0.102,
        draw=(0.179, 0, 0),
        second=(-0.069, 0.133, 0.423),
        release=(-0.281, 0, 0),
        follow=(-0.16, -0.217, -0.326),
        entry=(-0.33, 0, 0.092),
        hz=2.148,
    )
    legs(r, 0.103, 0.461, 0.079, CHERRY, BRASS, COPPER)
    r.use()
    bellows(V((0, 0, 0.487)), V((0, 0, 0.64)), 0.124)
    ring((0, 0, 0.499), Z, 0.103, 0.137, 0.046, BRASS, 12)
    for j in range(12):
        a = tau * j / 12
        d = V((cos(a), sin(a), 0))
        tube(d * 0.134 + Z * 0.501, d * 0.141 + Z * 0.501, 0.009, TIN, n=6)
    for j in [-1, 0, 1]:
        x = j * 0.049
        r.new(
            f"Tabard.{j}",
            (x, 0.111, 0.48),
            step=(0.33, 0.085, 0.114),
            idle=(0.046, 0.038, 0),
            draw=(0.361, 0.047, 0),
            release=(0.181, 0, 0),
            phase=j,
        )
        solid(
            [
                (x - 0.038, 0.11, 0.494),
                (x + 0.038, 0.11, 0.494),
                (x + 0.034, 0.131, 0.271 + abs(j) * 0.047),
                (x, 0.144, 0.211 + abs(j) * 0.071),
                (x - 0.03, 0.14, 0.266 + abs(j) * 0.073),
            ],
            [(0, 1, 4), (1, 2, 3, 4)],
            "794333" if j else BONE,
        )
    body = r.new(
        "Firebox",
        (0, 0, 0.553),
        idle=(0.054, 0.041, 0.036),
        step=(-0.041, 0.057, 0.176),
        pitch=-0.115,
        draw=(0.183, 0, -0.066),
        release=(-0.229, 0, 0.163),
        second=(0.021, 0.049, 0.362),
        follow=(-0.233, -0.066, -0.367),
        entry=(-0.191, 0.097, 0.137),
    )
    shell(
        (0, 0, 0.679),
        [
            (-0.131, 0.121, 0.11, 0.014),
            (-0.091, 0.144, 0.127, 0),
            (-0.026, 0.201, 0.147, 0.016),
            (0.064, 0.217, 0.134, 0.006),
            (0.128, 0.167, 0.128, -0.014),
            (0.166, 0.103, 0.101, -0.014),
        ],
        [BRASS, RUST, RED, CHERRY, BRASS],
        14,
    )
    ring((0, 0, 0.809), Z, 0.109, 0.129, 0.043, COPPER, 14)
    grill((0, 0.144, 0.595), 0.944, 5, BRASS)
    for s in SIDES:
        lamp((s * 0.127, 0.132, 0.744), 0.03, BRASS, OX)
        for j in range(4):
            ball(
                (s * (0.027 + 0.032 * j), 0.144 - 0.008 * j, 0.691 + 0.011 * j),
                0.009,
                BONE,
                6,
                3,
            )
    vents(r, body, False)
    r.new(
        "Lantern crown",
        (0, 0.016, 0.808),
        body,
        idle=(0.071, 0.038, 0.147),
        draw=(-0.261, 0, 0),
        release=(0.131, 0, 0.04),
        second=(-0.293, -0.096, -0.551),
        follow=(0.11, 0.166, 0.393),
        entry=(-0.281, 0, 0),
        phase=0.172,
        hz=1.613,
    )
    c = V((0, 0.021, 0.828))
    tube(c - Z * 0.049, c + Z * 0.069, 0.089, RUST, 0.076, 12)
    tube(c + Z * 0.041, c + Z * 0.171, 0.061, FIRE, 0.074, 12)
    for a in range(9):
        d = V((cos(tau * a / 9), sin(tau * a / 9), 0))
        q = c + d * 0.068 + Z * 0.044
        t = c + d * 0.084 + Z * 0.164
        tube(q, t, 0.011, OX, n=6)
        tube(t - Z * 0.009, t + Z * (0.027 if a % 3 else 0.041), 0.014, BONE, 0.001, 6)
        e = c + d * 0.086
        tube(e - Z * 0.026, e + Z * 0.036, 0.012, FIRE, 0.007, 6)
        ball(t, 0.011, TIN, 6, 3)
    for h, w in [(0.047, 0.084), (0.139, 0.093), (0.162, 0.086)]:
        tube(c + Z * h, c + Z * (h + 0.014), w, BRASS, n=12)
    banner(r, body)
    arms(r, body, False)
    return r


def breaker():
    r = Rig(
        13,
        "Cathedral of ore",
        (0, 0, 0.456),
        idle=(0.031, 0.029, 0.031),
        step=(-0.076, 0.051, -0.146),
        pitch=-0.078,
        draw=(0.082, 0, 0),
        release=(0.093, -0.057, 0),
        second=(-0.136, 0, -0.129),
        follow=(-0.187, 0.036, 0.211),
        entry=(-0.289, 0, 0.113),
        hz=1.873,
    )
    legs(r, 0.114, 0.456, 0.089, CHALK, BONE, GOLD)
    # Outriggers fold up for travel and open wide to stabilize the frame.
    for s in SIDES:
        foot = next(i for i, b in enumerate(r.links) if b.name == f"Boot.{s}")
        p = r.links[foot].at + V((s * 0.066, -0.017, 0.006))
        r.new(
            f"Outrigger.{s}",
            p,
            foot,
            step=(0.039, -0.171 * s, 0),
            draw=(0, 0.321 * s, 0),
            second=(0, 0.283 * s, 0),
        )
        pivot(p, s, 0.033, BRASS, TIN)
        q = p + V((s * 0.109, -0.061, -0.03))
        tube(p, q, 0.027, STEEL, 0.024, 7)
        box(*q, 0.082, 0.078, 0.029, COAL, 0.019)
        r.use(foot)
        for j in range(4):
            x = r.links[foot].at.x + 0.033 * j - 0.06
            tube(
                (x, 0.064, 0.047),
                (x + 0.018, 0.068, 0.071),
                0.014,
                INK if j % 2 else GOLD,
                n=5,
            )
    r.use()
    bellows(V((0, 0, 0.486)), V((0, 0, 0.662)), 0.129, 6)
    body = r.new(
        "Foundry",
        (0, 0, 0.543),
        idle=(0.057, 0.037, 0.031),
        step=(-0.036, 0.06, 0.124),
        pitch=-0.094,
        draw=(0.288, 0, 0.121),
        release=(-0.186, 0, 0.036),
        second=(0.063, 0.025, 0.103),
        follow=(-0.23, 0, -0.187),
        entry=(-0.263, 0, 0.036),
    )
    shell(
        (0, 0, 0.712),
        [
            (-0.132, 0.124, 0.11, 0.01),
            (-0.096, 0.16, 0.137, 0.023),
            (-0.041, 0.201, 0.156, 0.03),
            (0.067, 0.228, 0.179, 0.014),
            (0.144, 0.183, 0.127, 0),
            (0.181, 0.113, 0.113, -0.01),
        ],
        [BONE, STONE, CHALK, WASH, WHITE],
        12,
    )
    grill((0, 0.144, 0.622), 0.744, 5, BONE)
    crest(0, 0.187, 0.729, 0.243, 0.113, 0.038, STONE)
    crest(0, 0.213, 0.75, 0.189, 0.113, 0.034, CHALK)
    for s in SIDES:
        p = V((0.141 * s, 0.121, 0.752))
        pipe(
            [
                p,
                p + V((s * 0.023, -0.034, 0.086)),
                p + V((-0.017 * s, -0.087, 0.14)),
                p + V((-0.046 * s, -0.169, 0.133)),
            ],
            0.036,
            WASH,
            7,
        )
        for j in range(3):
            q = p + V((-0.029 * s * j, 0.037, 0))
            tube(q, q + Y * 0.02, 0.013, BRASS, n=6)
        tube(p + Z * 0.03, p + Z * 0.03 + Y * 0.053, 0.026, PATINA, n=6)
    vents(r, body, True)
    # Chipped mining visor within a gold-edged protective hood.
    ball((0, 0.067, 0.866), (0.143, 0.146, 0.107), COAL, 12, 6)
    ring((0, 0.137, 0.866), Y, 0.113, 0.129, 0.061, GOLD, 14)
    r.new(
        "Pilot light",
        (0, 0.133, 0.838),
        body,
        idle=(0.081, 0.08, 0.136),
        step=(0.082, 0.061, 0.092),
        draw=(-0.166, 0, 0),
        second=(-0.348, 0.099, -0.171),
        entry=(0.428, -0.141, 0.114),
        hz=1.741,
    )
    ball((0, 0.157, 0.87), (0.089, 0.068, 0.094), PEARL, 10, 6)
    crest(0, 0.216, 0.862, 0.153, 0.149, 0.024, COAL)
    for s in SIDES:
        p = V((s * 0.009, 0.238, 0.867))
        tube(p, p + V((s * 0.049, -0.003, 0.022)), 0.015, FIRE, 0.012, 5)
        tube(p + Y * 0.012, p + V((s * 0.043, 0.011, 0.019)), 0.008, HONEY, 0.005, 5)
        crest(s * 0.051, 0.232, 0.842, 0.04, 0.066, 0.023, WASH, s * 0.009)
    crest(0, 0.219, 0.923, 0.059, 0.07, 0.041, MILK)
    crown(r, body)
    arms(r, body, True)
    return r
