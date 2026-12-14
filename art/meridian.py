"""Titan Gate. The meridian is also used sideways as a course of stone.

Coordinates are fractions of the support box. Keep the landing exactly at
1.02 and the recesses inside the wall. The bronze inlays, day glass and
different faces of the frieze use the same section in meridian.wgsl.
"""

from itertools import pairwise

INK, BASALT, SLATE, VIOLET = "1B1B33", "35314D", "554C68", "443958"
BRASS, COPPER, BRONZE, GLASS = "D9914E", "B77346", "67424A", "67ECFB"


def column(k):
    k.begin("Meridian • Eclipse pylon")
    points, faces, colors = [], [], []

    def ring(z, width, bevel, fluted=False):
        edge = width - bevel
        section = [(-edge, width)]
        if fluted:
            section += [
                (-0.165, width),
                (-0.12, width),
                (-0.044, width - 0.018),
                (0.044, width - 0.018),
                (0.12, width),
                (0.165, width),
            ]
        section.append((edge, width))
        rim = []
        for side in range(4):
            strip = []
            for u, v in section:
                strip.append(len(points))
                points.append([(u, -v, z), (v, u, z), (-u, v, z), (-v, -u, z)][side])
            rim.append(strip)
        return rim

    # The glass runs in a real channel between two polished brass flutes.
    # Single shared loops join it to both collars, with no hidden caps.
    tiers = [
        (ring(0, 0.5, 0.086), INK),
        (ring(0.035, 0.5, 0.086), BASALT),
        (ring(0.045, 0.49, 0.08), BRASS),
        (ring(0.131, 0.49, 0.08), BRONZE),
        (ring(0.145, 0.495, 0.085, True), COPPER),
        (ring(0.875, 0.495, 0.085, True), VIOLET),
        (ring(0.889, 0.49, 0.08), BRASS),
        (ring(0.967, 0.49, 0.08), BRONZE),
        (ring(0.98, 0.5, 0.086), INK),
        (ring(1.02, 0.5, 0.086), BASALT),
    ]
    for (bottom, _), (top, color) in pairwise(tiers):
        for i, (lo, hi) in enumerate(zip(bottom, top, strict=True)):
            j = (i + 1) % 4
            if len(lo) == len(hi) == 8:
                for left, right in pairwise(range(8)):
                    faces.append([lo[left], lo[right], hi[right], hi[left]])
                colors.extend([SLATE, BRASS, INK, GLASS, INK, BRASS, SLATE])
            else:
                faces.append(lo + hi[::-1])
                colors.append(color)
            faces.append([lo[-1], bottom[j][0], top[j][0], hi[-1]])
            colors.append(INK if color == VIOLET else color)
    faces.extend(
        [
            [p for side in tiers[i][0] for p in side][::step]
            for i, step in [(0, -1), (-1, 1)]
        ]
    )
    colors.extend([INK, SLATE])
    k.solid(points, faces, colors)
    k.finish()
