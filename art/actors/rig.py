"""Mechanical cast. Author one joint per rigid part and export its hinge.

Coordinates are fractions of the actor's height, +Y forward. The rotations
are XYZ radians about each pivot, in rest space. Blender's action and the
in-game palette use the same curves. Locomotion retargets the feet in game.
"""

from math import cos, pi, sin, tau
from struct import pack

import bpy
import frontier as kit
from mathutils import Euler
from mathutils import Vector as V

ZERO = (0.0, 0.0, 0.0)
COUNT = 32
# kind, parent, signed run pitch (milliradians), six vectors, two clock parameters, three pose overrides.
STRIDE = 120
HEADER = 16  # Link count, effect parent, two reserved bytes and bind-space XYZ.
HEIGHTS = [
    1.0,
    0.95,
    1.95,
    2.5,
    1.25,
    1.1,
    1.85,
    2.5,
    2.15,
    3.0,
    1.5,
    2.2,
    6.6,
    16.0,
    24.0,
]
NORMAL, UPPER, LOWER, FOOT, WHEEL, ROLLER, TREAD = range(7)
NAMES = [
    "Scout",
    "Seeker",
    "Trooper",
    "Enforcer",
    "Scrap Roller",
    "Crawler",
    "Hunter Stalker",
    "Aero Guardian",
    "Striker",
    "Barrage",
    "Disruptor",
    "Sentinel",
    "Goliath",
    "World Breaker",
    "The Hollow King",
]


RADIUS = 0.17
AXLE = RADIUS * pi * 0.5


def track(phase):
    """Centre and pitch on a continuous 4πR track. The straight runs are
    one semicircle long each, so the wheels turn twice per circuit."""
    u = (phase % tau) * 2.0
    pitch = min(pi, max(0.0, u - pi)) + min(pi, max(0.0, u - 3 * pi))
    y = AXLE - RADIUS * (min(u, pi) - min(pi, max(0.0, u - 2 * pi)) + sin(pitch))
    return V((0, y, 0.024 + RADIUS * (1 - cos(pitch)))), -pitch


class Link:
    def __init__(
        self,
        name,
        parent,
        at,
        kind=0,
        *,
        idle=ZERO,
        step=ZERO,
        pitch=0.0,
        draw=ZERO,
        release=ZERO,
        spin=ZERO,
        second=None,
        follow=None,
        entry=ZERO,
        hz=2.6,
        phase=0.0,
    ):
        self.name = name
        self.parent = parent
        self.at = V(at)
        self.kind = kind
        self.pitch = pitch
        self.idle, self.step, self.draw, self.release, self.spin = map(
            V, (idle, step, draw, release, spin)
        )
        self.second = V(draw if second is None else second)
        self.follow = V(release if follow is None else follow)
        self.entry = V(entry)
        self.hz = hz
        self.phase = phase

    def encode(self):
        return pack(
            "<BBh29f",
            self.kind,
            self.parent,
            round(1000 * self.pitch),
            *self.at,
            *self.idle,
            *self.step,
            *self.draw,
            *self.release,
            *self.spin,
            self.hz,
            self.phase,
            *self.second,
            *self.follow,
            *self.entry,
        )

    def rotation(self, t):
        # A single editable action shows breathing, running, the attack
        # anticipation, release and recovery at the 60 Hz run clock.
        pace = min(1, max(0, (t - 0.43) * 4), max(0, (2.13 - t) * 5))
        ready = min(1, max(0, (t - 1.84) * 1.11), max(0, (2.92 - t) * 9))
        follow = min(1, max(0, (t - 2.81) * 10), max(0, (3.33 - t) * 2.33))
        alternate = min(1, max(0, (t - 3.64) * 1.16), max(0, (4.72 - t) * 9))
        finish = min(1, max(0, (t - 4.61) * 10), max(0, (5.13 - t) * 2.33))
        enter = min(1, max(0, (t - 5.33) * 6), max(0, (6.54 - t) * 1.21))
        a = (
            self.second * alternate
            + self.follow * finish
            + self.entry * enter
            + self.idle * sin(t * self.hz + self.phase)
            + self.step * (sin(t * 7.9 + self.phase) * pace)
            + self.draw * ready
            + self.release * follow
            + self.spin * t
        )
        # The shoulders drive against the leading foot. Layer the
        # sustained lean over that cycle, including during transitions.
        a.x += self.pitch * pace
        if self.kind == WHEEL:
            a.x -= t * 6
        if self.kind == ROLLER:
            a.x -= t * 6 * self.hz
        if self.kind == TREAD:
            a.x = track(self.phase + t * 6)[1] - track(self.phase)[1]
        if self.kind in (UPPER, LOWER, FOOT):
            # The editor preview is on level ground. Contact against actual
            # hills and deck slopes is solved by the renderer.
            swing = sin(t * 7.9 + self.phase)
            lift = max(0.0, sin(t * 7.9 + self.phase + pi * 0.5))
            if self.kind == UPPER:
                a.x += (swing * 0.399 + lift * 0.28) * pace
            if self.kind == LOWER:
                a.x -= lift * 0.71 * pace
            if self.kind == FOOT:
                a.x += (-swing * 0.399 + lift * 0.43) * pace
        return Euler(a, "XYZ").to_quaternion()


class Rig:
    def __init__(self, kind, subtitle, at, **kwargs):
        self.kind = kind
        kit.begin(f"{NAMES[kind]} • {subtitle}")
        self.links = []
        self.socket = None
        self.new("Body", at, parent=255, **kwargs)

    def new(self, name, at, parent=0, **kwargs):
        assert len(self.links) < COUNT, (name, len(self.links))
        assert parent == 255 or parent < len(self.links)
        assert not any(q.name == name for q in self.links), name
        kit.joint = len(self.links)
        self.links.append(Link(name, parent, at, **kwargs))
        return kit.joint

    def use(self, bone=0):
        kit.joint = bone

    def emitter(self, point):
        """Attach the actor's effect to the part being built."""
        assert self.socket is None
        self.socket = kit.joint, V(point)

    def export(self, scene):
        assert 0 < len(self.links) <= COUNT
        assert set(kit.joints) == set(range(len(self.links))), (
            kit.title,
            set(kit.joints),
        )
        finish_group = list(kit.joints)
        kit.finish()
        src = kit.objects[-1][1]
        # Share geometry with the contact sheet, bind a separate object in
        # the full-size scene. Every vertex belongs to exactly one pivot.
        mesh = src.copy()
        mesh.name = "Shell / " + kit.title
        mesh.location = ZERO
        scene.collection.objects.link(mesh)
        weights = [set() for _ in self.links]
        used = {}
        for poly, group in zip(mesh.data.polygons, finish_group, strict=True):
            for index in poly.vertices:
                assert used.setdefault(index, group) == group
                weights[group].add(index)
        assert len(used) == len(mesh.data.vertices)
        for bone, indices in zip(self.links, weights, strict=True):
            mesh.vertex_groups.new(name=bone.name).add(sorted(indices), 1.0, "REPLACE")

        data = bpy.data.armatures.new(kit.title)
        actor = bpy.data.objects.new("Rig / " + kit.title, data)
        bpy.context.collection.objects.link(actor)
        scene.collection.objects.link(actor)
        bpy.context.view_layer.objects.active = actor
        actor.select_set(True)
        bpy.ops.object.mode_set(mode="EDIT")
        for j, bone in enumerate(self.links):
            b = data.edit_bones.new(bone.name)
            b.head = bone.at
            child = next(
                (
                    p
                    for p in self.links
                    if p.parent == j and (p.at - bone.at).length > 0.022
                ),
                None,
            )
            b.tail = child.at if child else bone.at + V((0, 0.081, 0))
            if j:
                b.parent = data.edit_bones[self.links[bone.parent].name]
        bpy.ops.object.mode_set(mode="OBJECT")
        actor.select_set(False)
        data.display_type = "STICK"
        actor["overslop_actor"] = self.kind
        actor["height_metres"] = HEIGHTS[self.kind]
        owner, emitter = self.socket
        actor.pose.bones[self.links[owner].name]["overslop_emitter"] = list(emitter)
        mod = mesh.modifiers.new("Rigid links", "ARMATURE")
        mod.object = actor
        mesh.parent = actor

        actor.animation_data_create()
        actor.animation_data.action = bpy.data.actions.new(kit.title + " / cycle")
        for j, bone in enumerate(self.links):
            pb = actor.pose.bones[bone.name]
            pb["overslop_link"] = j
            rest = pb.bone.matrix_local.to_quaternion()
            previous = None
            step = 1 if bone.spin.length > 10 or bone.kind in (TREAD, ROLLER) else 4
            for frame in range(1, (401 if self.kind >= 12 else 217) + 1, step):
                q = rest.inverted() @ bone.rotation((frame - 1) / 60) @ rest
                if previous is not None and q.dot(previous) < 0:
                    q.negate()
                pb.rotation_quaternion = q
                pb.keyframe_insert(
                    data_path="rotation_quaternion", frame=frame, group=bone.name
                )
                if bone.kind == TREAD:
                    pos, _ = track(bone.phase + (frame - 1) * 0.1)
                    pb.location = rest.inverted() @ (pos - bone.at)
                    pb.keyframe_insert(
                        data_path="location", frame=frame, group=bone.name
                    )
                previous = q
        actor.scale = (HEIGHTS[self.kind],) * 3
        actor.location = (
            ((self.kind % 4) * 7, (self.kind // 4) * 7, 0)
            if self.kind < 12
            else ((self.kind - 12) * 27, 41, 0)
        )
        buf = b"".join(p.encode() for p in self.links)
        assert len(buf) == STRIDE * len(self.links)
        header = pack("<BBxx3f", len(self.links), owner, *emitter)
        assert len(header) == HEADER
        return (kit.models[-1], kit.objects[-1]), header + buf.ljust(
            COUNT * STRIDE, b"\0"
        )
