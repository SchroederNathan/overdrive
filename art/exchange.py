"""Export the five ranges on the Blender timeline as individually playable glTF clips."""

import json
import struct
from pathlib import Path

import bpy


def export(path: Path):
    scene = bpy.context.scene
    scene.frame_set(1)
    bpy.ops.export_scene.gltf(
        filepath=str(path),
        export_format="GLB",
        export_cameras=True,
        export_animations=True,
        export_animation_mode="ACTIVE_ACTIONS",
        export_frame_range=True,
        export_anim_slide_to_zero=True,
        export_force_sampling=True,
        export_optimize_animation_size=True,
    )
    raw = path.read_bytes()
    js = struct.unpack_from("<I", raw, 12)[0]
    doc = json.loads(raw[20 : 20 + js])
    data = bytearray(raw[28 + js :])
    (original,) = doc["animations"]
    accessors = doc["accessors"]
    views = doc["bufferViews"]
    doc["animations"] = []

    # Reuse the joint data in place. Only the time axes need new bytes.
    def times(count):
        values = [i / scene.render.fps for i in range(count)]
        views.append({"buffer": 0, "byteOffset": len(data), "byteLength": count * 4})
        data.extend(struct.pack(f"<{count}f", *values))
        accessors.append(
            {
                "bufferView": len(views) - 1,
                "componentType": 5126,
                "type": "SCALAR",
                "count": count,
                "min": [0],
                "max": [values[-1]],
            }
        )
        return len(accessors) - 1

    markers = sorted((m.frame, m.name) for m in scene.timeline_markers)
    for (start, name), end in zip(markers, [x[0] for x in markers[1:]] + [scene.frame_end + 1]):
        count = end - start
        axis = times(count)
        constant = times(1) if count > 1 else axis
        samplers = []
        for sampler in original["samplers"]:
            source = accessors[sampler["output"]]
            size = {"VEC3": 12, "VEC4": 16}[source["type"]]
            is_fixed = source["count"] == 2
            assert is_fixed or source["count"] == scene.frame_end
            offset = source.get("byteOffset", 0) + (0 if is_fixed else (start - 1) * size)
            accessors.append(dict(source, byteOffset=offset, count=1 if is_fixed else count))
            samplers.append(
                dict(sampler, input=constant if is_fixed else axis, output=len(accessors) - 1)
            )
        doc["animations"].append(dict(original, name=name, samplers=samplers))
    doc["buffers"][0]["byteLength"] = len(data)
    meta = json.dumps(doc, separators=(",", ":")).encode()
    meta += b" " * (-len(meta) % 4)
    header = struct.pack("<4sIII4s", b"glTF", 2, 28 + len(meta) + len(data), len(meta), b"JSON")
    path.write_bytes(header + meta + struct.pack("<I4s", len(data), b"BIN\0") + data)
