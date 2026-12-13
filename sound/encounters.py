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


def titans():
    """Every windup lasts one second. The game conforms it to each tell."""
    t = clock(1)
    whoosh = band(t, 240, 1850)
    hiss = band(t, 1920, 4400)
    dirt = band(t, 68, 430)
    rise = t * t * (1 - np.exp((t - 1) / 0.028))

    def taps(times, root=232):
        x = np.zeros_like(t)
        for i, when in enumerate(times):
            u = np.maximum(t - when, 0)
            p = sweep(u, root * 0.89**i, 1450, 0.0046)
            x += (np.sin(p) + 0.28 * np.sin(3.47 * p) + 0.64 * hiss) * decay(u, 0.001, 0.035)
        return x

    # Two enormous presses hoist the ram. A separate chatter runs down
    # each rail before the parallel fissures open.
    servo = TAU * (58 * t + 31 * t**3)
    load = 0.39 * signal.sawtooth(servo, width=0.8) + 0.17 * whoosh
    write("pistons", taps([0.03, 0.19, 0.58, 0.73]) + (0.25 + rise) * load * 2, 0.39)
    teeth = 0.46 + 0.42 * np.sin(TAU * (7 * t + 8 * t**3))
    saw = np.sin(servo * 1.7 + np.sin(servo * 7.1)) + 0.46 * dirt + 0.14 * hiss
    write("grind", teeth * saw * (0.33 + rise) + 0.68 * taps([0, 0.39, 0.63, 0.78]), 0.36)

    # A cluster of falling whistles against the rumble and a reversed
    # cymbal that rises to a brief intake of silence on the inward ring.
    stars = sum(np.sin(TAU * (f * t - 137 * t**3)) for f in (592, 617, 805)) / 3
    write("reentry", (stars + 0.57 * whoosh + 0.58 * dirt) * (0.09 + rise), 0.39)
    throat = np.sin(servo * 2.5) + 0.38 * np.sin(servo * 5.12)
    write("vacuum", (throat + 0.27 * dirt + 0.15 * hiss) * (0.23 + rise) + 0.38 * taps([0, 0.55]), 0.37)

    # Court bells and detuned voices trace a minor ninth. The second
    # attack breaks the chord into four notes that converge on the hit.
    for i, title in enumerate(("choir", "verdict")):
        y = np.zeros_like(t)
        for j, pitch in enumerate((38, 45, 50, 63)):
            u = np.maximum(0, t - (0.173 * i + 0.022) * j)
            p = TAU * hz(pitch) * u + 0.13 * np.sin(TAU * 4.7 * u + j)
            chime = np.sin(3 * p) + 0.4 * np.sin(4.17 * p)
            voice = np.sin(p) + 0.35 * np.sin(2.012 * p) + 0.29 * np.sin(p * 0.986)
            y += 0.48 * voice * (1 - np.exp(-u / 0.09)) + 0.67 * chime * decay(u, 0.002, 0.146)
        write(title, y * (0.7 + rise) + rise * 0.36 * whoosh, 0.36)

    # A different fundamental, attack and tail for each release. Upper
    # partials carry the hit on phone speakers below their bass cutoff.
    for k, (title, low) in enumerate(zip(
        ("seismic", "rift", "starfall", "crush", "sweep", "decree"),
        (41, 52, 49, 37, 55, 46),
    )):
        t = clock(1.12 if k >= 4 else 0.92)
        p = sweep(t, low, low * 5.3, 0.034 + 0.007 * k)
        sub = np.sin(p) + 0.45 * np.sin(2 * p) + 0.31 * np.sin(3 * p)
        grit = band(t, 160, 1350)
        wind = band(t, 60, 366)
        shards = band(t, 1500, 4900)
        x = 0.96 * sub * decay(t, 0.001, 0.185)
        x += (0.41 * grit + 0.66 * wind) * decay(t, 0.0003, 0.133 + 0.009 * k)
        x += 0.58 * shards * decay(t, 0.0002, 0.026)
        if k < 3:
            for j in range((9, 15, 7)[k]):
                at = (0.017 + j * (0.036, 0.012, 0.043)[k]) * (1 + 0.08 * np.sin(7 * j))
                u = np.maximum(0, t - at)
                pitch = 235 + 87 * np.sin(1.34 * j)
                chip = np.sin(sweep(u, pitch, pitch * 2.7, 0.011)) + 0.5 * shards
                if k == 2:
                    chip = 1.34 * wind + np.sin(sweep(u, 59, 194, 0.028)) + 0.35 * grit
                x += 0.54 * chip * decay(u, 0.001, 0.046) * (1 - at)
        elif k == 3:
            # Collapse gets a second impact at the centre of the ring.
            u = np.maximum(0, t - 0.5)
            x += (0.63 * grit + np.sin(sweep(u, 56, 315, 0.015))) * decay(u, 0.001, 0.095)
            x += 0.33 * np.sin(TAU * (287 * t - 208 * t**2)) * np.maximum(1 - t * 2, 0)
        elif k == 4:
            ring = np.sin(p * 3 + 2.1 * np.sin(5 * p)) + 0.42 * grit
            x += ring * (0.53 + 0.27 * np.cos(t * TAU * 5.04)) * decay(t, 0.012, 0.48)
        else:
            crack = (np.sin(p * 5.15) + 0.68 * shards) * decay(t, 0.0006, 0.064)
            x += echo(crack, [(0.058, 0.6), (0.136, 0.38), (0.245, 0.24)])
            x += 0.44 * sum(np.sin(TAU * hz(n) * t) for n in (38, 45, 50)) * decay(t, 0.015, 0.27)
        write(title, echo(x, [(0.069, 0.23), (0.141, 0.16), (0.252, 0.095)]), 0.51)


if __name__ == "__main__":
    last_hit()
    blackout()
    warning()
    titans()
