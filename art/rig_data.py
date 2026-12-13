"""Lossless stream for the first-person mesh, mirrored in src/render/rig.rs.

Keep the exact bits of all three vec4 attributes. At a painted corner a
different face normal can still share the position, joint and ink direction.
Assign row IDs in authoring order so neighbouring IDs have small deltas.
"""

import struct

import numpy as np

HEADER = struct.Struct("<4s5I")


def pack(vertices, indices):
    rows = np.frombuffer(vertices, "V16").reshape(-1, 3)
    slots = rows[:, 0].copy().view("<f4").reshape(-1, 4)[:, 3]
    split = int(np.count_nonzero(slots <= 3))
    if not (np.all(slots[:split] <= 3) and np.all(slots[split:] > 3)):
        raise ValueError(
            "Interleaved rig. fix: bake the starter prop before the gloves"
        )
    sizes = []
    blocks = []
    for column in rows.T:
        table, first, inverse = np.unique(
            column, return_index=True, return_inverse=True
        )
        if len(table) > 65536:
            raise ValueError(
                "Too many unique rows. fix: split the rig into smaller meshes"
            )
        order = first.argsort()
        ids = order.argsort()[inverse.reshape(-1)]
        sizes.append(len(table))
        blocks.append(table[order].tobytes())
        blocks.append(np.diff(ids, prepend=0).astype("<u2").tobytes())
    faces = np.frombuffer(indices, "<u4").astype(np.int64)
    delta = np.diff(faces, prepend=0)
    if delta.min() < -32768 or delta.max() > 32767:
        raise ValueError(
            "Long index jump. fix: group adjacent triangles before exporting"
        )
    return (
        HEADER.pack(b"RIG1", len(rows), split, *sizes)
        + b"".join(blocks)
        + delta.astype("<i2").tobytes()
    )


def unpack(blob):
    tag, count, _, *sizes = HEADER.unpack_from(blob)
    if tag != b"RIG1":
        raise ValueError("Unknown rig version. fix: rebuild with art/bake.py")
    offset = HEADER.size
    rows = np.empty((count, 3), dtype="V16")
    for column, size in enumerate(sizes):
        table = np.frombuffer(blob, "V16", size, offset)
        offset += size * 16
        ids = np.frombuffer(blob, "<u2", count, offset).cumsum(dtype=np.uint16)
        offset += count * 2
        rows[:, column] = table[ids]
    indices = np.frombuffer(blob, "<i2", offset=offset).cumsum(dtype=np.int64)
    return rows.view("<f4"), indices.astype("<u4").reshape(-1, 3)
