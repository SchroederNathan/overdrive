"""Camera positions for the six cutaways. Coordinates are in basin metres."""

from math import cos, sin

import numpy as np
from capture import cam, cubic, lerp, soft


def orbit(look, angle, radius, level, roll, lens):
    eye = np.array(look) + [radius * sin(angle), radius * cos(angle), level]
    return cam(eye, look, roll, lens)


def rush(t):
    # The flyer swooping from the south is the first target under the reticle.
    p = cubic(
        (-1.48, 0.44, 2.60),
        (0.12, 0.55, 2.48),
        (1.35, 2.36, 2.29),
        (2.62, 2.14, 2.33),
        t,
    )
    return orbit(
        p,
        1.27 - 1.16 * t,
        3.65 - 2.32 * t,
        -0.79 + 1.14 * t,
        -0.19 + 0.31 * t,
        1.1 - 0.29 * t,
    )


def goliath(t):
    p = lerp((-21.1, 8.1, 3.63), (-18.60, 5.24, 3.68), t)
    return orbit(
        p, 2.97 - 1.13 * t, 9.1 - 4.25 * t, -2.52 + 3.62 * t, 0.14 - 0.27 * t, 1.00
    )


def breaker(t):
    p = lerp((21.9, -11.36, 8.6), (20.0, -12.0, 9.1), t)
    return orbit(
        p, -1.74 + 1.32 * t, 17.8 - 6 * t, 8.1 - 11.4 * t, -0.144 + 0.27 * t, 1.07
    )


def reign(t):
    # Skim the purple lock and aim above the core as the crown rises.
    p = (0.0, 757.0, 32.6 + 4.45 * t)
    return orbit(
        p,
        2.24 + 0.94 * t,
        32.3 - 17.9 * t,
        -12.15 + 13.55 * t,
        -0.19 + 0.20 * t,
        1.06 - 0.14 * t,
    )


def parallax(t):
    p = lerp((5.58, 726.98, 44.13), (6.1, 724.45, 48.14), soft(t))
    return orbit(
        p, -2.06 - 1.31 * t, 16.32 + 14.05 * t, 7.9 - 21 * t, 0.163 - 0.276 * t, 1.15
    )


def eclipse(t):
    p = (4.008, 732.526, 36.3 + 3.4 * t)
    return orbit(
        p,
        -3.65 + 0.89 * t,
        20.8 - 9.0 * t**1.73,
        -7.85 + 9.22 * t,
        0.085 - 0.21 * t,
        1.145 - 0.38 * t,
    )
