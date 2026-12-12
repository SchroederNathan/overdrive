"""Animate the seven enamel props against the Yellowjacket joint palette.

Run in Blender after bake.py. The offline curves are sampled at 60 Hz and
compressed to eight transforms per frame. Finger articulation is shared by
the rigs and assembled in hand space at presentation time.
"""

import struct
import sys
from pathlib import Path

from mathutils import Matrix, Vector

HERE = Path(__file__).resolve().parent
sys.path.insert(0, str(HERE))
from rig import WRIST, ease, orient_arm, pose, spline

OUT = HERE.parent / "assets"
SCALE = Matrix.Scale(0.825, 4)
LEFT = Matrix.Scale(1.245, 4)
RIGHT = Matrix.Scale(1.35, 4)
GRIP = pose(4.42, -2.77, -10.76, 7, 0, 11)
# Each profile has an independent centre of balance, support-hand target,
# luminous tip, attack impulse and turn into its recharge.
PROFILES = [
    (
        (13.4, 41, -12.2, 8.8, -7, 15.5),
        (-5.8, 23.5, -6.91, -6, -48, -47),
        (44, 0.4),
        (2.36, 2.84, -0.35, 1.21),
        (14, 48, 2.81, 7, 28, 31),
    ),
    (
        (15.3, 41, -12.4, 7.1, -10, 16.6),
        (-7.2, 28.5, -7.23, -5, -49, -45),
        (44, 0.33),
        (5.22, 12.23, 1.68, -6.1),
        (8, 46, 0.2, 13, -23, 47),
    ),
    (
        (14.56, 42, -13.73, 8.47, -5.8, 14.1),
        (-6.48, 27.19, -7.54, -8, -43, -36),
        (55, 0),
        (6.87, 5.94, 0.86, 1.9),
        (11, 50, -0.61, 12, -10, 49),
    ),
    (
        (8.72, 45, -8.1, 6.9, -12.5, 15.6),
        (-5.56, 3.88, -10, -6, -39, -39),
        (17, 0.54),
        (3.28, 15.73, -0.14, 4.32),
        (7.9, 44, 7.13, 24, 42, 34),
    ),
    (
        (11.78, 38, -9.23, 5.85, -13, 16.2),
        (-6.34, 21.1, -7.41, -6, -43, -49),
        (32, 1),
        (5.16, 11.81, 2.81, -4),
        (10, 42, -1.75, 11, -24, 39),
    ),
    (
        (15.7, 43, -7.64, -39, 0, 59),
        (-18.4, 38.3, -12.1, 19, -15, -34),
        (0, 23),
        (0, 0, 0, 0),
        (15.7, 43, -7.64, -39, 0, 59),
    ),
    (
        (14.21, 42, -11.8, 7.64, -9.4, 16.39),
        (-6.81, 22.4, -9.82, -3, -47, -42),
        (41, 0.2),
        (6.61, 10.32, 2.13, 4.19),
        (10, 45, -1.63, 16, -13, 36),
    ),
]
BASE = (OUT / "poses.bin").read_bytes()


def base(frame, slot):
    m = struct.unpack_from("<12f", BASE, (frame * 38 + slot) * 48)
    return Matrix((m[0:4], m[4:8], m[8:12], (0, 0, 0, 1)))


def pulse(t, a, b, c, d):
    return ease(t, a, b) * (1 - ease(t, c, d))


def pivot(y, z, rx=0, ry=0, rz=0):
    return pose(0, y, z, rx, ry, rz) @ pose(0, -y, -z)


def retime(t):
    return spline(
        t, [(0, 0), (1, 0.47), (3, 1), (6, 0.72), (12, 0.18), (17, -0.098), (22, -0.03), (24, 0)]
    )[0]


def action(i, t):
    # Hold the guard hand on the slide while it travels. Two short pulses,
    # separated by a smooth reversal, distinguish the heavier Breacher.
    if i == 5:
        k = pulse(t, 6, 13, 14, 21)
        return pose(0, -3.82 * k, 0.15 * k), pose(0, -1.41 * k, 0)
    if i == 7:
        k = pulse(t, 7, 15, 16, 23)
        return pose(0, -6.28 * k, 0.22 * k), pose(0, -2.1 * k, 0)
    if i == 2:
        return pivot(0, -2.2, ry=45 * ease(t, 0, 16)), pose(0, -3.17 * retime(t), 0)
    if i == 3:
        u = pulse(t, 0, 4, 6, 22)
        return pose(0, -3.77 * u, 0, 0, -98 * u), pose(0, -7.38 * u, 0)
    return Matrix.Identity(4), pose(0, -(4.5 if i == 4 else 2.6) * pulse(t, 0, 3, 3, 10), 0)


def recharge(i, t, rest, raised):
    root = pose(
        *spline(
            t,
            [
                (1, *rest),
                (7, rest[0] - 2, rest[1] + 3, rest[2] - 1.3, rest[3] - 5, rest[4] - 3, rest[5]),
                (23, *raised),
                (
                    32,
                    raised[0] + 2,
                    raised[1] + 0.72,
                    raised[2] + 1.91,
                    raised[3] + 2,
                    raised[4] - 4,
                    raised[5] + 2,
                ),
                (
                    48,
                    raised[0] - 1,
                    raised[1] + 1,
                    raised[2] - 0.93,
                    raised[3] - 4,
                    raised[4] + 7,
                    raised[5] - 4,
                ),
                (67, *raised),
                (
                    72,
                    raised[0] + 0.93,
                    raised[1] - 0.51,
                    raised[2] + 2.47,
                    raised[3] + 3,
                    raised[4] - 4,
                    raised[5] + 1,
                ),
                (
                    83,
                    raised[0] + 0.64,
                    raised[1] - 1,
                    raised[2] - 0.57,
                    raised[3] - 2,
                    raised[4],
                    raised[5] - 4,
                ),
                (97, rest[0] - 0.5, rest[1], rest[2] - 1.31, rest[3] - 4, rest[4] - 1, rest[5] - 2),
                (104, *rest),
            ],
        )
    )
    slide = Matrix.Identity(4)
    ornament = Matrix.Identity(4)
    if i in (1, 4):
        # A glowing cell follows the wrist on the way down. The return arc
        # starts well below the camera, with an overshoot on the final beat.
        x, y, z, rx, ry, rz = spline(
            t,
            [
                (23, 0, 0, 0, 0, 0, 0),
                (29, -1, -1, -5, 0, 1, 1),
                (38, -8, -4, -30, 2, 12, 7),
                (45, -17, -3, -50, 7, 17, 23),
                (49, -21, -4, -49, 7, 12, 18),
                (59, -6, -2, -19, 4, 6, 9),
                (66, -1, 0, -10, 0, 1, 2),
                (72, 0, 0, 0.69, 0, 0, 0),
                (76, 0, 0, 0, 0, 0, 0),
            ],
        )
        scale = 0.92 if i == 4 else 1.0
        slide = pose(x * scale, y, z * scale, rx, ry, rz)
        ornament = pose(0, -4.7 * pulse(t, 77, 84, 85, 90), 0)
    elif i == 2:
        spin = 360 * ease(t, 19, 71)
        slide = pivot(0, -2.2, ry=spin)
        ornament = pose(0, -5 * pulse(t, 9, 25, 64, 74), 2.5 * pulse(t, 10, 25, 63, 74))
    elif i == 3:
        k = pulse(t, 17, 34, 57, 73)
        slide = pose(0, -6.3 * k, 0, 0, -360 * ease(t, 24, 71))
        ornament = pose(0, -15 * k, 0)
    elif i == 5:
        catch = pulse(t, 10, 22, 25, 44) + pulse(t, 44, 57, 62, 74)
        slide = pose(0, -5.81 * catch, 0.53 * catch)
        ornament = pose(0, -3.67 * catch, 0)
    elif i == 7:
        k = pulse(t, 12, 30, 59, 72) + 0.51 * pulse(t, 77, 82, 83, 91)
        slide = pose(0, -7.3 * k, 0.41 * k)
        ornament = pose(0, -4.31 * k, 0)
    return root, slide, ornament


def slash(t, rest):
    return pose(
        *spline(
            t,
            [
                (0, *rest),
                (3, 21, 42, -10, -30, 7, 59),
                (6, 15, 46, -3, -47, 4, 80),
                (10, -7, 54, -4, -74, 1, 104),
                (13, -14, 52, -8, -81, -8, 109),
                (17, -6, 47, -16, -64, -18, 93),
                (21, 12, 42, -16, -49, -8, 71),
                (24, *rest),
            ],
        )
    )


def sample(i, clip, t):
    rest, support, tip, kick, raised = PROFILES[i - 1]
    root = pose(*rest)
    slide = ornament = Matrix.Identity(4)
    support = pose(*support)
    lag = glove = 0
    if clip == "Attack":
        if i == 6:
            root = slash(t, rest)
            support = pose(-5 * pulse(t, 2, 8, 15, 24), 0, -11 * pulse(t, 2, 8, 15, 24)) @ support
        else:
            u = retime(t)
            lag = retime(max(0, t - 2))
            depth, tilt, sweep, roll = kick
            root = (
                pose(sweep * u, -depth * u, 0.18 * depth * u)
                @ root
                @ pose(0, 0, 0, tilt * u, roll * u, -sweep * u * 0.67)
            )
            slide, ornament = action(i, t)
    elif clip == "Recharge" and i != 6:
        root, slide, ornament = recharge(i, t, rest, raised)
        if i in (1, 4):
            grip = pulse(t, 3, 22, 76, 98)
            hand = (
                pose(-4.91, 10.51, -13, 19, 4, -14)
                if i == 1
                else pose(-4.64, -1.41, -15.4, 25, 1, -11)
            )
            clear = grip * (1 - grip) * 4
            support = pose(-8.2 * clear, 0, -6.33 * clear) @ support.lerp(slide @ hand, grip)
        if i == 2:
            grip = pulse(t, 3, 25, 73, 99)
            support = support.lerp(pose(-10.5, 14, -6.2, 4, -27, -32), grip)
        if i == 3:
            support = pose(0, slide.translation.y, -0.9 * pulse(t, 14, 27, 60, 79)) @ support
    elif clip == "Inspect":
        focus = pulse(t, 5, 36, 104, 137)
        tilt = pulse(t, 37, 79, 83, 110)
        x = (0, 9, 10, 14, 3, 6, 1, 10)[i]
        if i == 6:
            hero = pose(4 - 3 * tilt, 43, -4.2, -27 - 24 * tilt, 4 - 21 * tilt, 86 + 15 * tilt)
        else:
            hero = pose(x, 47, -1.1, 9 - 7 * tilt, 17 - 40 * tilt, 68 + 9 * tilt)
        root = root.lerp(hero, focus)
    elif clip == "Gloves":
        glove = pulse(t, 1, 19, 132, 156)
        root = pose(3 * glove, 0, -38 * glove, -9 * glove) @ root

    jack = root @ SCALE
    if i in (5, 7):
        support = slide @ support
    if i == 6:
        left = support @ SCALE @ LEFT
        # Centre the grip in the palm. The counter-rotation keeps the wrist
        # aligned with the forearm throughout the diagonal cut.
        right = (
            jack
            @ pose(0, 0, -10.4)
            @ pose(0, 0, 0, 3, 2, -52)
            @ pose(4.02, -3.25, -0.47, 3, 2, 8)
            @ RIGHT
        )
    else:
        right = jack @ GRIP @ RIGHT
        left = jack @ support @ LEFT
    if clip == "Inspect":
        left = left.lerp(
            pose(-21, 37, -21, -13, -19, -33) @ SCALE @ LEFT, pulse(t, 3, 32, 105, 140)
        )
    if glove:
        left = left.lerp(base(256 + t, 3), glove)
        right = right.lerp(base(256 + t, 4), glove)
    larm = orient_arm(left, Vector((-31 - lag, 2, -31 + 1.5 * lag)), 1)
    rarm = orient_arm(right, Vector((35 + lag, 6, -25 + 1.3 * lag)), -1)
    if glove:
        larm = larm.lerp(base(256 + t, 35), glove)
        rarm = rarm.lerp(base(256 + t, 36), glove)
        larm.translation = left @ WRIST
        rarm.translation = right @ WRIST
    scale = 0.0001
    if clip == "Attack" and t < 8 and i != 6:
        size = (0, 0.79, 1.15, 0.88, 0.71, 1.06, 0, 1.07)[i]
        scale = max(0.0001, size * (1 - ease(t, 1, 8)))
    spark = jack @ pose(0, *tip, 0, 19 * t) @ Matrix.Scale(scale, 4)
    return jack, jack @ slide, jack @ ornament, left, right, larm, rarm, spark


def encode(m):
    p, q, k = m.decompose()
    return struct.pack(
        "<8h", *(round(x * 128) for x in p), *(round(x * 32767) for x in q), round(k.z * 16384)
    )


def bake():
    data = bytearray()
    for i in range(1, 8):
        for clip, a, length in [
            ("Ready", 0, 1),
            ("Attack", 0, 25),
            ("Recharge", 1, 104),
            ("Inspect", 1, 144),
            ("Gloves", 1, 156),
        ]:
            last = None
            for t in range(a, a + length):
                row = sample(i, clip, t)
                for hand, sleeve in ((3, 5), (4, 6)):
                    assert (row[hand] @ WRIST - row[sleeve].translation).length < 0.001
                    if last:
                        step = (last[sleeve].translation - row[sleeve].translation).length
                        assert step < (10 if clip == "Attack" else 6), (i, clip, t, step)
                for m in row:
                    data.extend(encode(m))
                last = row
    assert len(data) == 7 * 430 * 8 * 16
    (OUT / "arsenal-poses.bin").write_bytes(data)


if __name__ == "__main__":
    bake()
