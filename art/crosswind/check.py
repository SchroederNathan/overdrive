"""Structural and budget checks against the geometry actually shipped to WebGPU."""

from pathlib import Path
import struct

root = Path(__file__).resolve().parents[2]


def verify(buf):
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
    for _ in range(n):
        nv, ni, copies = read("III")
        assert nv > 0 and 0 < ni and ni % 3 == 0 and copies
        for _ in range(nv):
            x, y, z, style, rgb = read("hhhHI")
            assert abs(x) <= 16128 and abs(y) <= 16128 and -10 * 128 <= z <= 72 * 128
            assert rgb < (1 << 24)
            found.add(style)
        assert max(read(f"{ni}I")) < nv
        for _ in range(copies):
            x, y, z, angle, scale = read("hhhhh")
            assert scale > 0
        vertices += nv
        items += copies
        triangles += ni * copies // 3
    assert at == len(buf)
    assert {3, 7, 8, 9, 10, 11, 12, 14, 15, 16, 18} <= found
    assert items < 8000 and triangles < 900000
    assert (root / "assets/crosswind.rgba").stat().st_size == 128 * 128 * 4
    return n, vertices, triangles, items


if __name__ == "__main__":
    buf = (root / "assets/crosswind.bin").read_bytes()
    print("meshes, vertices, placed triangles, instances", verify(buf))
    try:
        verify(buf[:-1])
    except (AssertionError, struct.error):
        print("truncated placement refused")
    else:
        raise AssertionError("truncated mesh; fix: check the placement count")
