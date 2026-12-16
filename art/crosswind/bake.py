"""Build the render library and its placements from the same plan as the game."""

from pathlib import Path
import math
import re
import struct
from form import meshes
from harbor import city
from monument import arcade, clock
from festival import regatta, town

root = Path(__file__).resolve().parents[2]
output = root / "assets"
source = (root / "src/crosswind/map.rs").read_text()


def table(name):
    part = source.split("const " + name + ":", 1)[1].split("=", 1)[1].split(";", 1)[0]
    for row in re.findall(r"\[([-\d.,\s]+)\]", part):
        yield [float(q) for q in row.split(",") if q.strip()]


def blocks():
    for *p, style in table("PLAN"):
        l, r, s, n, b, t = [q / 10 for q in p]
        yield l, r, s, n, b, t, int(style)
        if s > 0:
            yield l, r, -n, -s, b, t, int(style)


def pins():
    for x, y, z in table("PINS"):
        yield x / 10, y / 10, z / 10
        if y > 0:
            yield x / 10, -y / 10, z / 10


def build():
    assert len(list(pins())) == 73 and len(list(blocks())) > 40
    dome = city(list(blocks()), pins(), table("LAUNCH"), table("STRIPS"))
    arcade()
    clock()
    town(dome)
    regatta()
    return meshes


def save():
    from PIL import Image
    from distant import encode

    build()
    (output / "crosswind-far.bin").write_bytes(encode(meshes))
    tile = Image.open(Path(__file__).with_name("azulejo.jpg")).convert("RGBA")
    tile = tile.resize((128, 128), Image.Resampling.LANCZOS)
    (output / "crosswind.rgba").write_bytes(tile.tobytes())
    prints = Image.open(Path(__file__).with_name("murals.jpg")).convert("RGB")
    prints = prints.resize((512, 512), Image.Resampling.LANCZOS)
    prints = prints.quantize(256, dither=Image.Dither.NONE)
    palette = bytes(prints.getpalette("RGBA"))
    assert len(palette) == 1024
    (output / "crosswind-prints.idx").write_bytes(palette + prints.tobytes())
    with (output / "crosswind.bin").open("wb") as out:
        out.write(struct.pack("<4sI", b"XW01", len(meshes)))
        for part in meshes:
            assert part.copies and part.vertices, part.name
            out.write(
                struct.pack(
                    "<III", len(part.vertices), len(part.index), len(part.copies)
                )
            )
            for x, y, z, finish, color in part.vertices:
                out.write(struct.pack("<hhhBBI", x, y, z, finish, part.fade, color))
            out.write(struct.pack(f"<{len(part.index)}I", *part.index))
            for x, y, z, angle, s in part.copies:
                yaw = math.remainder(angle, math.tau)
                out.write(
                    struct.pack(
                        "<hhhhh",
                        round(x * 128),
                        round(y * 128),
                        round(z * 128),
                        round(yaw * 8192),
                        round(s * 1024),
                    )
                )


if __name__ == "__main__":
    save()
