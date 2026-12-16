"""Structural and budget checks against the geometry actually shipped to WebGPU."""

from pathlib import Path
import json
import struct
import sys

root = Path(__file__).resolve().parents[2]


def check_roofs():
    from bake import build, blocks

    parts = {m.name: m for m in build()}
    for i, (l, r, s, n, b, t, kind) in enumerate(blocks()):
        if kind not in (1, 5, 6, 8, 9, 10, 12):
            continue
        mesh = parts[f"Quay {i:02d} • {kind}"]
        # A single horizontal roof deck at collision height. Different
        # materials sharing that plane can render black under path tracing.
        deck = round(t * 128)
        count = sum(
            all(mesh.vertices[k][2] == deck for k in mesh.index[j : j + 3])
            for j in range(0, len(mesh.index), 3)
        )
        assert count == 2, f"{mesh.name} has {count} roof faces; fix: cap the deck once"


def verify(buf, names):
    def read(fmt):
        nonlocal at
        args = struct.unpack_from("<" + fmt, buf, at)
        at += struct.calcsize("<" + fmt)
        return args

    at = 0
    magic, n = read("4sI")
    assert magic == b"XW01"
    triangles = items = vertices = 0
    found = set()
    bays, boats = [], []
    assert len(names) == n
    for name in names:
        nv, ni, copies = read("III")
        assert nv > 0 and 0 < ni and ni % 3 == 0 and copies
        finishes = set()
        clearance = set()
        for _ in range(nv):
            x, y, z, style, radius, rgb = read("hhhBBI")
            clearance.add(radius)
            assert abs(x) <= 16128 and abs(y) <= 16128 and -10 * 128 <= z <= 72 * 128
            assert rgb < (1 << 24)
            found.add(style)
            finishes.add(style)
        assert (
            len(clearance) == 1
        ), "mixed draw modes; fix: give a mesh one fade distance"
        radius = clearance.pop()
        if name.startswith(("Paving ", "Quay ")):
            assert radius == 0, "solid cover fades; fix: keep the collision hull opaque"
        if name.startswith("Heliostat"):
            assert (
                radius >= 40
            ), "clock blocks fast swings; fix: fade the non-solid rings near the eye"
        if 12 in finishes:
            assert radius >= 32, "tram blocks a swing; fix: fade cabins at close range"
        indices = read(f"{ni}I")
        assert max(indices) < nv
        triangles_seen = {tuple(sorted(indices[i : i + 3])) for i in range(0, ni, 3)}
        assert (
            len(triangles_seen) * 3 == ni
        ), "duplicate face; fix: remove the repeated mesh"
        for _ in range(copies):
            x, y, z, angle, scale = read("hhhhh")
            assert scale > 0
            if 26 in finishes:
                bays.append((x, y))
            if 27 in finishes:
                boats.append((x, y))
        vertices += nv
        items += copies
        triangles += ni * copies // 3
    assert at == len(buf)
    assert len(set(bays)) == 7 and all(
        x == round(-21.6 * 128) for x, _ in bays
    ), "glasshouse bay mismatch; fix: align seven bays to the west lane"
    assert len(boats) >= 2 and all(
        x < -32 * 128 for x, _ in boats
    ), "boat in play; fix: keep the harbor traffic offshore"
    assert {3, 7, 8, 9, 10, 11, 12, 14, 15, 16, 18} <= found
    assert {22, 23, 24, 25} <= found, "missing mural; fix: mount all four harbor prints"
    assert items < 8000 and triangles < 900000
    assert (root / "assets/crosswind.rgba").stat().st_size == 128 * 128 * 4
    atlas = (root / "assets/crosswind-prints.idx").read_bytes()
    assert len(atlas) == 1024 + 512 * 512
    assert atlas[3:1024:4] == bytes([255]) * 256
    # Sun and Market are warm, Surf and Glasshouse have blue and green skies.
    for x, y, channel in [(0, 0, 0), (256, 0, 2), (0, 256, 1), (256, 256, 0)]:
        ids = [
            atlas[1024 + (y + j) * 512 + x + i]
            for i in range(8, 256, 8)
            for j in range(8, 256, 8)
        ]
        assert len(set(ids)) > 20
        rgb = [sum(atlas[i * 4 + k] for i in ids) for k in range(3)]
        assert rgb.index(max(rgb)) == channel
    return n, vertices, triangles, items


def check_export(counts):
    """The editable export should contain the same placed geometry as the game."""
    data = (root / "target/crosswind/Crosswind.glb").read_bytes()
    magic, version, size, length, chunk = struct.unpack_from("<4sIII4s", data)
    assert (magic, version, size, chunk) == (b"glTF", 2, len(data), b"JSON")
    gltf = json.loads(data[20 : 20 + length])
    assert len(gltf["meshes"]) == counts[0]
    animated = {
        gltf["nodes"][ch["target"]["node"]]["name"]
        for clip in gltf["animations"]
        for ch in clip["channels"]
    }
    assert sum(name.startswith("Regatta") for name in animated) == 3
    assert sum(name.startswith("Heliostat") for name in animated) == 2
    assert sum(name.startswith("Harbor line") for name in animated) == 2
    assert {cam["name"] for cam in gltf["cameras"]} >= {
        "Clock",
        "Market",
        "Quayside",
        "Plan",
    }
    assert {image["name"] for image in gltf["images"] if "bufferView" in image} == {
        "azulejo",
        "murals",
    }
    faces = []
    murals = 0
    for mesh in gltf["meshes"]:
        total = 0
        for part in mesh["primitives"]:
            total += gltf["accessors"][part["indices"]]["count"] // 3
            assert "COLOR_0" in part["attributes"]
            material = gltf["materials"][part["material"]]
            if "baseColorTexture" in material.get("pbrMetallicRoughness", {}):
                assert "TEXCOORD_0" in part["attributes"]
                murals += material["name"] == "Festival prints"
        faces.append(total)
    assert murals == 4
    placed = [faces[n["mesh"]] for n in gltf["nodes"] if "mesh" in n]
    assert (sum(placed), len(placed)) == counts[2:]
    print("GLB geometry, animation, pigments and packed texture sheets agree")


def check_distance(parts):
    from distant import encode

    buf = (root / "assets/crosswind-far.bin").read_bytes()
    assert buf == encode(parts), "stale distant scenery; fix: run art/crosswind/bake.py"
    at = saved = 0
    variants = set()
    while at < len(buf):
        slot, distance, nv, ni = struct.unpack_from("<4H", buf, at)
        part = parts[slot]
        at += 8
        assert slot not in variants and not part.name.startswith(("Paving", "Quay"))
        variants.add(slot)
        assert 12 <= distance <= 48 and 0 < ni < len(part.index) // 2 and ni % 3 == 0
        verts = list(struct.iter_unpack("<hhhBBI", buf[at : at + nv * 12]))
        at += nv * 12
        indices = struct.unpack_from(f"<{ni}H", buf, at)
        at += ni * 2
        assert max(indices) < nv and min(indices) >= 0
        assert {p[4] for p in verts} == {part.fade}
        # Don't drop the illuminated core that identifies a tow ring.
        if part.name.startswith("Tow ring"):
            assert {9, 18}.issubset(p[3] for p in verts)
        saved += (len(part.index) - ni) // 3 * len(part.copies)
    assert at == len(buf) and saved >= 205000
    print("distant meshes, maximum triangles saved", len(variants), saved)


if __name__ == "__main__":
    check_roofs()
    from form import meshes

    names = [m.name for m in meshes]
    buf = (root / "assets/crosswind.bin").read_bytes()
    counts = verify(buf, names)
    check_distance(meshes)
    print("meshes, vertices, placed triangles, instances", counts)
    if "--glb" in sys.argv:
        check_export(counts)
    try:
        verify(buf[:-1], names)
    except (AssertionError, struct.error):
        print("truncated placement refused")
    else:
        raise AssertionError("truncated mesh; fix: check the placement count")
