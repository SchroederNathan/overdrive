# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.4.3", "scipy==1.18.1"]
# ///
"""Original transient cues for the last hit, the fall and enemy warnings."""

import wave
from pathlib import Path

import numpy as np
from scipy import signal

from score import RATE, SR, TAU, band, clock, decay, hz, print_note, sweep


def write(name, x, level):
    path = Path(__file__).with_name(name + ".wav")
    pcm = print_note(np.tanh(x), level)
    with wave.open(str(path), "wb") as f:
        f.setparams((1, 2, RATE, 0, "NONE", "not compressed"))
        f.writeframes(pcm.tobytes())


def echo(x, taps):
    y = x.copy()
    for offset, amount in taps:
        k = round(SR * offset)
        y[k:] += amount * x[:-k]
    return y


def last_hit():
    # Air torn away, a clipped cry through the mask, then a falling whistle.
    t = clock(0.86)
    p = sweep(t, 47, 258, 0.03)
    snap = 0.54 * band(t, 810, 8200) * decay(t, 0.0002, 0.018)
    snap += (np.sin(p) + 0.35 * np.sin(2 * p)) * decay(t, 0.001, 0.105)
    snap += 0.52 * band(t, 170, 1900) * decay(t, 0.0005, 0.053)
    air = band(t, 250, 3100)
    throat = sweep(t, 74, 185, 0.18) + 0.2 * np.sin(TAU * 5.8 * t)
    voice = signal.sawtooth(throat, width=0.72) + 0.098 * air
    vowel = np.zeros_like(t)
    for center, width, amount in [(485, 125, 1.15), (1050, 180, 0.51), (2440, 220, 0.17)]:
        vowel += amount * signal.sosfilt(
            signal.butter(2, [center - width, center + width], "band", fs=SR, output="sos"),
            voice,
        )
    gasp = np.maximum(t - 0.026, 0)
    y = snap + (vowel * 2.1 + 0.11 * air) * decay(gasp, 0.018, 0.19)
    y += 0.073 * np.sin(sweep(t, 1210, 2670, 0.26)) * decay(t, 0.045, 0.45)
    y += (0.23 * band(t, 68, 440) + 0.045 * air) * t**3
    write("fall", echo(y, [(0.047, 0.17), (0.121, 0.12)]), 0.73)


def blackout():
    # The second impact is separate so retrying during the fall cancels it.
    t = clock(1.56)
    p = sweep(t, 43, 155, 0.039)
    y = (np.sin(p) + 0.41 * np.sin(2 * p + 0.2)) * decay(t, 0.001, 0.193)
    y += 0.52 * band(t, 90, 750) * decay(t, 0.0008, 0.086)
    y += 0.33 * band(t, 800, 4400) * decay(t, 0.001, 0.042)
    for time, gain in [(0.091, 0.26), (0.165, 0.13), (0.228, 0.053)]:
        u = np.maximum(t - time, 0)
        y += gain * band(t, 320, 3750) * decay(u, 0.0008, 0.018)
    for time, gain in [(0.33, 0.51), (0.473, 0.32), (1.01, 0.18), (1.18, 0.095)]:
        u = np.maximum(t - time, 0)
        y += gain * np.sin(sweep(u, 52, 126, 0.048)) * decay(u, 0.005, 0.074)
    for i, note in enumerate([57, 50, 38]):
        u = np.maximum(t - 0.365 - 0.125 * i, 0)
        p = TAU * hz(note) * u
        y += (0.12 + 0.04 * i) * (np.sin(p) + 0.3 * np.sin(2.01 * p)) * decay(u, 0.015, 0.22)
    write("blackout", echo(y, [(0.074, 0.16), (0.258, 0.084)]), 0.71)


def warning():
    # A pitched two-part warning reads through the hats without adding
    # another bass transient to a crowded encounter.
    t = clock(0.216)
    x = np.zeros_like(t)
    for when, tone in [(0, 932), (0.087, 1244)]:
        u = np.maximum(t - when, 0)
        p = sweep(u, tone, tone * 0.72, 0.007)
        x += (np.sin(p) + 0.24 * np.sin(2 * p) + 0.07 * band(t, 1550, 3890)) * decay(u, 0.003, 0.036)
    write("incoming", x, 0.34)


if __name__ == "__main__":
    last_hit()
    blackout()
    warning()
