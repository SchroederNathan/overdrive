# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.4.3", "scipy==1.18.1"]
# ///
"""Spillway turbine, pressure release and the bell at the crest."""

import numpy as np
from encounters import echo, write
from score import TAU, band, clock, decay, hz, sweep


def launch():
    # Two valve contacts and the piston kick, followed by a rising
    # resonance as air from the three vanes overtakes the runner.
    t = clock(1.19)
    p = sweep(t, 53, 218, 0.036)
    x = (np.sin(p) + 0.36 * np.sin(2.01 * p)) * decay(t, 0.0007, 0.102)
    for at, gain, note in [(0, 0.8, 71), (0.042, 0.48, 76)]:
        u = np.maximum(0, t - at)
        clang = sum(np.sin(hz(note) * TAU * u * k) for k in (1, 1.41, 2.22, 3.06))
        x += gain * (0.25 * clang + band(t, 600, 4380)) * decay(u, 0.0002, 0.021)
    u = np.maximum(0, t - 0.018)
    p = sweep(u, 374, 56, 0.343)
    drive = 0.81 + 0.19 * np.sin(sweep(u, 51, 8, 0.24))
    roar = band(t, 88, 711) + 0.38 * band(t, 1090, 4430)
    x += 0.56 * drive * roar * decay(u, 0.044, 0.272)
    x += (0.22 * np.sin(p) + 0.08 * np.sin(p * 1.49)) * decay(u, 0.098, 0.27)
    write("updraft", echo(x, [(0.063, 0.19), (0.117, 0.095)]), 0.66)


def crest():
    # The clapper hits only when the player actually clears the wall.
    # Leave space below it for the low end of the score.
    t = clock(1.31)
    p = TAU * hz(74) * t
    x = 0.24 * band(t, 1500, 4600) * decay(t, 0.0002, 0.011)
    for partial, amplitude, tail in [
        (0.503, 0.239, 0.163),
        (1, 0.512, 0.317),
        (1.004, 0.21, 0.306),
        (1.493, 0.26, 0.224),
        (2.073, 0.21, 0.136),
        (2.652, 0.124, 0.09),
        (3.35, 0.13, 0.094),
        (5.07, 0.115, 0.056),
    ]:
        x += amplitude * np.sin(p * partial) * decay(t, 0.001, tail)
    x += 0.2 * band(t, 316, 1550) * decay(t, 0.035, 0.135)
    write("bell", echo(x, [(0.096, 0.21), (0.198, 0.146), (0.293, 0.065)]), 0.411)


if __name__ == "__main__":
    launch()
    crest()
