# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.4.3", "scipy==1.18.1"]
# ///
"""Two layers for the left glove. A miss plays the sleeve alone."""

import numpy as np
from encounters import echo, write
from score import TAU, band, clock, decay, sweep


def sleeve():
    t = clock(0.29)
    # The cuff rattles loose, then air rushes past the ear just before contact.
    rattle = band(t, 1740, 4980) * decay(t, 0.002, 0.014)
    rush = np.exp(-(((t - 0.115) / 0.045) ** 2))
    air = 0.44 * band(t, 250, 920) + 0.14 * band(t, 940, 3680)
    low = 0.7 * np.sin(sweep(t, 54, 360, 0.084))
    write("sleeve", 0.23 * rattle + rush * (low + air), 0.36)


def impact():
    t = clock(0.32)
    p = sweep(t, 66, 265, 0.017)
    kick = (np.sin(p) + 0.56 * np.sin(2.1 * p)) * decay(t, 0.0004, 0.079)
    snap = 0.5 * band(t, 740, 4710) * decay(t, 0.0001, 0.017)
    crack = band(t, 320, 1750) * decay(t, 0.0003, 0.031)
    # Give the metal shell a recognisable, short ring over the low thump.
    u = np.maximum(0.0, t - 0.011)
    ring = sum(np.sin(TAU * f * u) for f in (557, 831, 2053, 3341))
    x = 1.5 * kick + snap + 0.6 * crack + 0.144 * ring * decay(u, 0.0007, 0.044)
    write("knock", echo(x, [(0.041, 0.21), (0.068, 0.13)]), 0.72)


if __name__ == "__main__":
    sleeve()
    impact()
