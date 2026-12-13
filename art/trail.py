"""Inlaid runners and broken retaining stones on the old freight paths.

The sawn top of a sleeper is Z=0. Split ends, square pegs and cambers stay
inside the fitting envelope in landscape/trail.rs. The stone lip lies to
one side of a road with its long axis running along the bank.
"""

import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import bpy
import frontier as kit
from frontier import begin, box, finish, loft, solid


def sleeper():
    begin("Washout • pegged ironwood")
    # One end is split across the grain. The broken corner exposes pale sapwood.
    outline = [
        (-1.12, -0.134),
        (0.877, -0.142),
        (0.952, -0.121),
        (1.072, -0.131),
        (1.189, -0.081),
        (1.181, 0.004),
        (1.021, 0.032),
        (1.172, 0.049),
        (1.167, 0.103),
        (1.089, 0.136),
        (-1.072, 0.143),
        (-1.169, 0.108),
        (-1.183, -0.048),
    ]
    rings = [
        [(u * x, v * y, z) for x, y in outline]
        for u, v, z in [(1, 1, -0.179), (1, 1, -0.023), (0.982, 0.854, 0)]
    ]
    sides = ["533635" if abs(y) > 0.12 else "7D4731" for x, y in outline]
    bevel = ["E9AA60" if y < 0 else "945033" for x, y in outline]
    loft(rings, sides + bevel + ["382F35", "B97846"])
    kit.joint = 1
    for x, y in [(-0.911, 0.021), (0.921, -0.013)]:
        box(x, y, 0.001, 0.129, 0.119, 0.009, "533839", 0.024, turn=x * 0.1)
        box(x, y, 0.009, 0.071, 0.068, 0.016, "3E3C45", 0.009, turn=x * 0.18)
        box(x - 0.004, y - 0.006, 0.018, 0.056, 0.047, 0.004, "BA9A6C", turn=x * 0.18)
    # Narrow pen strokes taper along the grain from the end checks.
    for x, y, length in [
        (-1.153, -0.052, 0.368),
        (-1.134, 0.071, 0.219),
        (1.027, 0.033, -0.594),
    ]:
        solid(
            [
                (x, y - 0.013, 0.001),
                (x, y + 0.011, 0.001),
                (x + length, y + 0.008, 0.001),
            ],
            [(0, 2, 1) if length > 0 else (0, 1, 2)],
            "4F3132",
        )
    finish()


def outcrop():
    begin("Washout • slivered slate")
    for x, y, length, depth, height, paint in [
        (0.128, 0.062, 0.528, 0.218, 0.145, "8B888A"),
        (-0.381, -0.048, 0.297, 0.198, 0.096, "797685"),
        (0.358, -0.162, 0.226, 0.117, 0.056, "A49A8C"),
        (-0.087, -0.212, 0.143, 0.062, 0.048, "918286"),
    ]:
        outline = [
            (-0.96, -0.58),
            (-0.39, -0.96),
            (0.66, -0.88),
            (0.98, -0.23),
            (0.78, 0.78),
            (-0.63, 0.93),
            (-1, 0.4),
        ]
        rings = []
        for s, z, shift in [
            (1, -0.137, 0.0),
            (0.966, height * 0.61, 0.021),
            (0.804, height, 0.037),
        ]:
            rings.append(
                [
                    (
                        x + u * length * s + shift,
                        y + v * depth * s,
                        z + v * height * 0.16,
                    )
                    for u, v in outline
                ]
            )
        loft(
            rings,
            ["46414E"] * 7
            + [
                "A99789",
                "DDC09B",
                "A89584",
                "675D65",
                "5B535F",
                "786976",
                "AC987F",
                "413947",
                paint,
            ],
        )
    finish()


def bake():
    scene = bpy.data.scenes.new("OVERSLOP • Road mending")
    scene.display.shading.color_type = "MATERIAL"
    for index, make in enumerate((sleeper, outcrop)):
        make()
        _, obj = kit.objects[-1]
        obj["model_id"] = 135 + index
        obj.location = (0, index * 0.62, 0)
        scene.collection.objects.link(obj)
    scene.view_layers[0].update()
    bpy.data.libraries.write(str(kit.OUT / "Trail.blend"), {scene}, compress=True)
    (kit.OUT / "trail.bin").write_bytes(b"".join(kit.models))


if __name__ == "__main__":
    bake()
