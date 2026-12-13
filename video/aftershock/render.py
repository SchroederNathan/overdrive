"""Blender -b target/relay/Relay.blend -P video/aftershock/render.py -- DIR SCALE SAMPLES 72:270 ..."""

import os
import sys
import time
from pathlib import Path

import bpy

directory, scale, samples, *shots = sys.argv[sys.argv.index("--") + 1 :]
out = Path(directory).resolve()
out.mkdir(parents=True, exist_ok=True)
prefs = bpy.context.preferences.addons["cycles"].preferences
for gpu in ("METAL", "OPTIX", "CUDA", "HIP"):
    try:
        prefs.compute_device_type = gpu
        prefs.refresh_devices()
        if any(d.type == gpu for d in prefs.devices):
            for d in prefs.devices:
                d.use = d.type == gpu
            break
    except (TypeError, ValueError):
        continue
scene = bpy.context.scene
scene.cycles.device = os.environ.get("RELAY_GPU", "GPU")
scene.cycles.samples = int(samples)
scene.render.resolution_percentage = int(scale)
for shot in shots:
    positions = [int(n) for n in shot.split(":")]
    for frame in range(*positions) if len(positions) > 1 else positions:
        file = out / f"{frame:04d}.png"
        if file.exists():
            continue
        t = time.monotonic()
        scene.frame_set(frame + 1)
        scene.render.filepath = str(file)
        bpy.ops.render.render(write_still=True)
        print(f"SHOT {frame} in {time.monotonic() - t:.2f}s", flush=True)
