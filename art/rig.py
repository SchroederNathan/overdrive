"""Camera-space acting and hand contacts. Poses are baked at the game's 60 Hz."""

from math import atan2, cos, sin, tanh, tau

import hands
import prop
from forms import (
    attach,
    orb,
    rot,
    shape,
)
from mathutils import Matrix as M
from mathutils import Vector as V


def ease(t, start, end):
    u = max(0, min(1, (t - start) / (end - start)))
    return u * u * (3 - 2 * u)


def spline(t, keys):
    # Nonuniform Hermite tangents keep velocity continuous through passing poses.
    i = sum(k[0] <= t for k in keys) - 1
    if i < 0 or i == len(keys) - 1:
        return list(keys[max(i, 0)][1:])
    a, b = keys[i : i + 2]
    prev = keys[max(i - 1, 0)]
    nxt = keys[min(i + 2, len(keys) - 1)]
    d = b[0] - a[0]
    u = (t - a[0]) / d
    result = []
    for j in range(1, len(a)):
        va = (b[j] - prev[j]) * d / (b[0] - prev[0]) if (a[j] - prev[j]) * (b[j] - a[j]) > 0 else 0
        vb = (nxt[j] - a[j]) * d / (nxt[0] - a[0]) if (b[j] - a[j]) * (nxt[j] - b[j]) > 0 else 0
        result.append(
            a[j] + (b[j] - a[j]) * u * u * (3 - 2 * u) + u * (1 - u) * ((1 - u) * va - u * vb)
        )
    return result


def pose(x, y, z, rx=0, ry=0, rz=0):
    return M.LocRotScale(V((x, y, z)), rot(rx, ry, rz), None)


def mix(a, b, t):
    return a.lerp(b, t)


def thumb_pose(side, lift, sweep, opposition, knuckle, tip, tilt=0):
    # Roll at the saddle joint sets the plane of flexion for both hinges.
    return (
        rot(lift, 0, -side * sweep) @ rot(y=side * opposition),
        rot(x=tilt, z=-side * knuckle),
        rot(z=-side * tip),
    )


WRIST = V((0, -5.4, 0))


def orient_arm(hand, elbow, side):
    # Starting at the wrist, let the elbow swing with the palm. A wrist can
    # flex much farther than it can deviate sideways toward the thumb.
    wrist = hand @ WRIST
    palm, forward, radial = hand.to_quaternion().to_matrix().transposed()
    natural = (wrist - elbow).normalized()
    flex = 0.69 * tanh(atan2(natural.dot(palm), natural.dot(forward)) / 0.69)
    deviation = 0.36 * tanh(natural.dot(radial) / 0.36)
    axis = -((forward * cos(flex) + palm * sin(flex)) * cos(deviation) + radial * sin(deviation))
    # Carry pronation down to the cuff. The watch sits toward the thumb.
    up = V((0, -0.43, 1))
    outside = -side * palm * 0.52 + radial * 0.85
    sleeve = forward.rotation_difference(-axis) @ outside
    x = (up * 2.05 + sleeve).cross(axis).normalized()
    y = axis.cross(x)
    return M.LocRotScale(wrist, M((x, y, axis)).transposed().to_quaternion(), V((0.94, 0.94, 1)))


REST = (11.65, 39, -7.55, 4.56, -9, 16.4)
RELOAD = [
    (1, *REST),
    (6, 11, 43, -9.2, 1, -8, 13),
    (17, 10, 46, 2.5, 13, 34, 34),
    (23, 9, 45, 4.5, 11, 43, 37),
    (27, 8.1, 44, 3, 10, 46, 38),
    (32, 10.5, 46, 6.8, 15, 47, 36),
    (43, 11.2, 46, 4.5, 11, 39, 34),
    (59, 9, 46.5, 5.8, 13, 47, 38),
    (66, 8.8, 45, 5.4, 11, 46, 37),
    (71, 9.5, 46, 6.2, 10, 44, 37),
    (74, 11.5, 47, 8.5, 11, 41, 37),
    (79, 10, 45, 5.1, 8, 37, 34),
    (87, 8, 44, 1, 4, 17, 30),
    (94, 9, 44, -9.55, 2, -7, 16),
    (100, 10, 44, -7.6, 5.9, -5.5, 15),
    (104, *REST),
]
INSPECT = [
    (1, *REST),
    (9, 10, 42, -8, 1, -12, 18),
    (24, 2, 43, 2, 12, 12, 68),
    (35, 1, 41, 2.6, 9, 6, 74),
    (62, 0.6, 40, 2.85, 5, -4, 78),
    (80, 0, 39, 2.2, 8, -20, 72),
    (98, -0.6, 40, 3, 10, -31, 69),
    (115, 2, 42, 1, 12, -12, 63),
    (131, 11, 44, -10.5, -1, -6, 12),
    (138, 10, 44, -7.45, 6, -5, 15),
    (144, *REST),
]
# One cassette exits below the camera. Its replacement enters along a different arc.
SWAP = [
    (25, 0, 0, 0, 0, 0, 0),
    (29, 0, 0, -4, 0, 0, 0),
    (34, -1, 0, -15, 0, 0, 0),
    (39, -5, 0, -33, 3, 8, 4),
    (45, -12, 1, -62, 8, 10, 16),
    (49, -17, 2, -55, 12, 9, 18),
    (56, -8, -1, -18, 9, 4, 13),
    (62, -2, -0.5, -14, 5, 1, 6),
    (66, 0, 0, -10.7, 0, 0, 0),
    (69, 0, 0, -8.9, 0, 0, 0),
    (72, 0, 0, 0.52, 0, 0, 0),
    (75, 0, 0, 0, 0, 0, 0),
]
# These hand anchors use the same local basis as the fingers, not a screen-space offset.
SUPPORT = pose(-6.2, 9.6, -7.58, -5, -48, -48)
HOLD = pose(-4.8, -1.1, -2, 26, 1, -10)
MAG = pose(0, -1.08, -21.88)


class Rig:
    def joint(self, name, parent=None):
        o = attach(name, parent)
        o["slot"] = len(self.joints) + 1
        self.joints.append(o)
        return o

    def __init__(self):
        self.joints = []
        self.prop = self.joint("01 • Yellowjacket")
        self.mag = self.joint("02 • Cassette")
        self.key = self.joint("03 • Button", self.prop)
        prop.build(self.prop, self.mag, self.key)
        self.left = self.joint("L • Support")
        self.right = self.joint("R • Hold")
        self.L = hands.hand(self.left, self.joint, 1)
        self.R = hands.hand(self.right, self.joint, -1)
        self.la = self.joint("L • Sleeve")
        self.ra = self.joint("R • Sleeve")
        hands.sleeve(self.la, True)
        hands.sleeve(self.ra, False)
        self.flash = self.joint("Spark", self.prop)
        self.flash.location = (0, 25, 0)
        for i in range(2):
            for j in range(9):
                a = j * tau / 9 + 0.1 * i
                d = V((cos(a), 0.35, sin(a)))
                w = V((-sin(a), 0, cos(a)))
                length = (13 if j % 3 == 0 else 6 + j % 4) * (1 - i * 0.4)
                base = V((0, 2 - i, 0))
                shape(
                    self.flash,
                    "Pulse",
                    [
                        base,
                        base + d * 2 + w * (2.8 - i),
                        base + d * length,
                        base + d * 2 - w * (2.8 - i),
                        base + V((0, 10, 0)),
                    ],
                    [(0, 1, 2), (0, 2, 3), (1, 2, 4), (2, 3, 4)],
                    "FFFCE6" if i else "FFAB27",
                    ink=0,
                )
        orb(self.flash, (0, 1, 0), (3, 4, 3), "FFFEEE", 0)

    def fingers(self, phase, openness, pull, reach):
        fingers, *thumb = self.R
        grasp = ((8, 39 + pull * 18, 65), (27, 65, 48), (27, 62, 46), (32, 50, 32))
        for i, (chain, angles) in enumerate(zip(fingers, grasp)):
            for joint, angle in zip(chain, angles):
                joint.rotation_quaternion = rot(x=-2 if i == 0 else 0, z=angle)
        for joint, q in zip(thumb, thumb_pose(-1, 10, 91, 160, 42, 45, -14)):
            joint.rotation_quaternion = q

        fingers, *thumb = self.L
        cradle = ((-4, 18, 28), (5, 28, 31), (13, 41, 35), (23, 41, 29))
        wrap = ((18, 59, 42), (39, 57, 41), (48, 51, 48), (48, 46, 34))
        for i, chain in enumerate(fingers):
            loose = (4 + i * 4, 18 + i * 7, 9 + i * 3)
            for j, joint in enumerate(chain):
                a = cradle[i][j] + phase * (wrap[i][j] - cradle[i][j])
                release = openness
                if reach is not None:
                    # Uncurl the index first. Let each fingertip settle after its knuckle.
                    u = reach - 0.8 * j
                    release = ease(u - i * 0.8, 2, 10) * (1 - ease(u + i * 0.7, 15, 24))
                    release += ease(u - i * 0.6, 75, 82) * (1 - ease(u + i * 0.7, 89, 99))
                angle = a + (loose[j] - a) * release
                spread = (1.5 - i) * 4.5 * release if not j else 0
                joint.rotation_quaternion = rot(x=spread, z=-angle)
        support = thumb_pose(1, 27, 62, 154, 4, 9, -17)
        pinch = thumb_pose(1, 12, 77, 149, 34, 33)
        release = thumb_pose(1, 31, 29, 106, 16, 13)
        for joint, a, b, c in zip(thumb, support, pinch, release):
            joint.rotation_quaternion = a.slerp(b, phase).slerp(c, openness)

    def stretch(self, t, side, chain, held):
        # The watch hand rises first. The other hand follows on a lower arc
        # and stays turned inwards while the left wrist rolls over.
        if side == 1:
            weight = ease(t, 2, 23) * (1 - ease(t, 132, 154))
            keys = [
                (2, -7, 37, -18, 12, -33, 11),
                (15, -14, 32, -15, 22, -30, 52),
                (32, -13.9, 32, -5.8, 47, -19, 123),
                (44, -14.7, 31, -7.4, 42, -24, 131),
                (61, -14.6, 30.5, -6.1, 43, -31, 114),
                (73, -12.4, 29.4, -4.2, 50, -25, 107),
                (86, -14.2, 29.6, -6.2, 44, -19, 96),
                (102, -14.4, 31, -7.8, 40, -21, 119),
                (117, -13.6, 31.5, -6.2, 42, -29, 133),
                (138, -16, 32, -16, 23, -29, 54),
                (153, -6, 38, -18, 10, -32, 10),
            ]
        else:
            weight = ease(t, 10, 31) * (1 - ease(t, 121, 142))
            keys = [
                (10, 19, 31, -33, 8, 20, -8),
                (23, 15, 30, -21, 21, 25, -38),
                (41, 14.4, 33, -8.6, 42, 27, -116),
                (52, 15.3, 34, -9, 40, 26, -122),
                (68, 15, 32, -8.1, 41, 19, -95),
                (85, 12.9, 30, -5.4, 52, 23, -115),
                (94, 13, 31, -6.9, 41, 24, -121),
                (109, 14.4, 32, -7.7, 43, 26, -99),
                (119, 15, 32, -7.7, 42, 24, -107),
                (137, 17, 31, -27, 15, 22, -22),
                (142, 19, 30, -34, 7, 20, -8),
            ]
        if not weight:
            return held
        x, y, z, pitch, yaw, bank = spline(t, keys)
        turn = rot(z=yaw) @ rot(x=pitch) @ rot(y=bank)
        q = held.to_quaternion().slerp(turn, weight)
        wrist = (held @ WRIST).lerp(V((x, y, z)), weight)
        scale = held.to_scale()
        hand = M.LocRotScale(wrist - q @ (WRIST * scale.y), q, scale)

        fingers, *thumb = chain
        u = t if side == 1 else t - 11

        def bend(obj, rotation):
            obj.rotation_quaternion = obj.rotation_quaternion.slerp(rotation, weight)

        # Close from the little finger, release from the index. Tendons lead
        # the tips, which lag slightly on both the squeeze and the release.
        fan = ease(u, 14, 32) * (1 - ease(u, 42, 59)) + ease(u, 90, 104) * (1 - ease(u, 107, 127))
        for i, links in enumerate(fingers):
            for j, joint in enumerate(links):
                time = u - 1.55 * j
                curl = ease(time + i * 2.1, 55, 72) * (1 - ease(time - i * 1.6, 82, 99))
                relaxed = (3 + i * 4, 19 + i * 5, 9 + i * 3)[j]
                loose = relaxed - fan * (9, 10, 5)[j]
                tight = (68 + i * 3, 89 + i, 54 - i)[j]
                spread = (1.5 - i) * ((4 + 4 * fan) * (1 - curl) - 0.8 * curl)
                bend(
                    joint, rot(x=spread if not j else 0, z=-side * (loose + (tight - loose) * curl))
                )
        # Oppose the thumb last and unhook it before opening the fingers.
        relaxed = thumb_pose(
            side, 31 + 6 * fan, 32 - 12 * fan, 69 - 21 * fan, 17 - 11 * fan, 15 - 10 * fan
        )
        fist = thumb_pose(side, 39, 67, 105, 39, 51)
        for j, (joint, a, b) in enumerate(zip(thumb, relaxed, fist)):
            closed = ease(u, 59 + 3 * j, 74 + 2 * j) * (1 - ease(u, 83 - 2 * j, 95 - 3 * j))
            bend(joint, a.slerp(b, closed))
        return hand

    def act(self, clip, t):
        pull = opening = grip = 0
        jack = pose(*REST)
        cassette = MAG
        if clip == "Fire":
            kick = [0.69, 1, 0.77, 0.38, 0.04, -0.08, -0.04, 0][t]
            pull = max(kick, 0)
            jack = (
                pose(0, -2.9 * kick, 0.64 * kick, 0, 1.1 * kick, -0.52 * kick)
                @ jack
                @ pose(0, 0, 0, 4.3 * kick)
            )
        elif clip == "Inspect":
            jack = pose(*spline(t, INSPECT))
        elif clip == "Reload":
            jack = pose(*spline(t, RELOAD))
            jack.translation += V((1.75, 1.5, 3.9)) * ease(t, 7, 23) * (1 - ease(t, 77, 95))
            cassette = MAG @ pose(*spline(t, SWAP))
            grip = ease(t, 4, 22) * (1 - ease(t, 78, 98))
            opening = ease(t, 2, 10) * (1 - ease(t, 16, 25)) + ease(t, 75, 82) * (
                1 - ease(t, 90, 100)
            )
        jack = jack @ M.Scale(0.825, 4)
        contact = mix(SUPPORT, cassette @ HOLD, grip)
        if clip == "Reload":
            # Ease clear of the exposed edge on each transfer, keeping firm contact in between.
            lift = 4 * grip * (1 - grip)
            contact = pose(-8 * lift, -1.5 * lift, -6 * lift) @ contact
        left = jack @ contact
        if clip == "Inspect":
            free = ease(t, 6, 25) * (1 - ease(t, 104, 130))
            opening = (0.81 - 0.35 * ease(t, 32, 67) * (1 - ease(t, 72, 103))) * free
            extra = spline(
                t,
                [
                    (1, -13, 40, -14, 12, -24, 4),
                    (30, -21, 39, -17, 2, -19, -29),
                    (49, -23, 34, -31, -10, -7, -33),
                    (87, -23, 34, -30, -7, -11, -29),
                    (111, -21, 39, -16, 6, -20, -27),
                    (130, -10, 43, -14, 2, -15, -16),
                ],
            )
            left = mix(left, pose(*extra) @ M.Scale(0.825, 4), free)
        left = left @ M.Scale(1.245, 4)
        right = jack @ pose(4.42, -2.77, -10.76, 7, 0, 11) @ M.Scale(1.35, 4)
        self.fingers(grip, opening, pull, t if clip == "Reload" else None)
        if clip == "Gloves":
            lower = ease(t, 1, 19) * (1 - ease(t, 132, 156))
            away = pose(4 * lower, 0, -31 * lower, -12 * lower, 4 * lower)
            jack = away @ jack
            left = self.stretch(t, 1, self.L, away @ left)
            right = self.stretch(t, -1, self.R, away @ right)
        self.prop.matrix_basis = jack
        self.key.location = (0, -pull * 4.3, 0)
        self.mag.matrix_basis = jack @ cassette
        self.right.matrix_basis = right
        self.left.matrix_basis = left
        # The forearms absorb the movement a fraction later than the hands.
        lag = (0, 0.32, 0.84, 1, 0.69, 0.3, 0.08, 0)[t] if clip == "Fire" else 0
        self.la.matrix_basis = orient_arm(left, V((-31 - lag, 2, -31 + 1.5 * lag)), 1)
        self.ra.matrix_basis = orient_arm(right, V((35 + lag, 6, -25 + 1.3 * lag)), -1)
        s = [0.9, 0.71, 0.2][t] if clip == "Fire" and t < 3 else 0.00001
        self.flash.scale = (s, s, s)
        self.flash.rotation_quaternion = rot(y=t * 24 if s > 0.1 else 0)

    def palette(self):
        matrices = {}
        for o in self.joints:
            # Blender's live matrix changes on the next pose. Snapshot the
            # roots too so frame-to-frame checks use a consistent palette.
            m = o.matrix_basis
            matrices[o] = matrices[o.parent] @ m if o.parent else m.copy()
        return matrices
