"""Disable the Metal command buffer probe that aborts on iOS Simulator.

wgpu-hal 31.0.1 recognizes "virtual" GPUs but misses MTLSimDevice, where
newIndirectCommandBufferWithDescriptor raises SIGABRT. Use Cargo's paths
override only for Simulator. Leave the registry, engine and device builds alone.
"""
import json
from pathlib import Path
import shutil
import subprocess

target = "aarch64-apple-ios-sim"
meta = subprocess.check_output([
    "cargo", "metadata", "--format-version=1", "--locked", "--filter-platform", target
])
hal, = [p for p in json.loads(meta)["packages"] if p["name"] == "wgpu-hal"]
original = Path(hal["manifest_path"]).parent
local = Path("target/simulator") / original.name
file = Path("src/metal/adapter.rs")
src = (original / file).read_text()
before = "!is_virtual && !tier1_mac"
if hal["version"] != "31.0.1" or src.count(before) != 1:
    raise SystemExit("Metal adapter changed. fix: recheck iOS Simulator support and retire the ICB workaround")
patched = src.replace(before, '!cfg!(target_abi = "sim") && ' + before)
if not (local / file).exists() or (local / file).read_text() != patched:
    shutil.copytree(original, local, dirs_exist_ok=True)
    (local / file).write_text(patched)
print("paths=" + json.dumps([str(local.resolve())]))
