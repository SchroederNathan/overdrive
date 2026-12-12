# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.5.5", "scipy==1.18.1"]
# ///
"""Render Slipstream, the 160 BPM cue for the Overdrive showcase.

Run uv run video/slipstream/score.py from the repository root. The output
in target/slipstream.wav is the stereo music stem before game sounds and Foley.
"""

import time
import wave
from functools import lru_cache
from pathlib import Path

import numpy as np
from scipy import ndimage as nd
from scipy import signal as ss

OUT = Path(__file__).resolve().parents[2] / "target" / "slipstream.wav"
sr = 48000
beat = 0.375
ns = sr * 30
P = np.pi * 2
rng = np.random.default_rng(70212)
start = time.monotonic()


def t(s):
    return np.arange(round(s * sr)) / sr


def hz(n):
    return 440 * 2 ** ((n - 69) / 12)


def db(n):
    return 10 ** (n / 20)


def amp(x):
    return 20 * np.log10(1e-9 + x)


def rms(x):
    return np.sqrt(np.mean(np.square(x)))


def fade(x, attack=0.001, release=0.02):
    return np.minimum(1, x / attack) * np.minimum(1, (x[-1] - x) / release)


def hit(x, a, d):
    return -np.expm1(-x / a) * np.exp(-x / d)


def filt(x, f, k="low", n=2):
    return ss.sosfilt(ss.butter(n, f, k, fs=sr, output="sos"), x)


def band(x, a, b, n=2):
    return filt(x, [a, b], "band", n)


def noise(x, lo=400, hi=9400):
    a = band(rng.normal(size=x.size), lo, hi)
    return a / (rms(a) + 1e-7)


def bend(x, f, delta, d):
    return P * (f * x - delta * d * np.expm1(-x / d))


def rise(x, path):
    return np.interp(x, *zip(*path))


def sat(x, strength=1.0):
    return np.tanh(x * strength)


def panner(p):
    return np.sqrt([[1 - p], [1 + p]])


def seat():
    return np.zeros((2, ns))


channels = {
    k: seat()
    for k in [
        "kick",
        "shells",
        "tops",
        "low",
        "amp",
        "bits",
        "horn",
        "string",
        "vox",
        "melody",
        "scene",
    ]
}
aux = {k: seat() for k in ["room", "plate", "dotted"]}
ducker = np.full(ns, 1.0)


def put(k, b, x, level=0, pan=0, delay=0, room=0, plate=0, dotted=0, window=0.046):
    # Calibrate against first 46 ms so shorter sounds still speak at velocity.
    i = round((beat * b + delay) * sr)
    a = max(0, -i)
    i = max(0, i)
    n = min(x.shape[-1] - a, ns - i)
    if n <= 0:
        return
    vol = db(level) / max(0.0001, rms(x[..., : max(1, round(window * sr))]))
    v = x[..., a : a + n] * vol * panner(pan)
    channels[k][:, i : i + n] += v
    for bus, g in [("room", room), ("plate", plate), ("dotted", dotted)]:
        if g > 0:
            aux[bus][:, i : i + n] += v * g


def punch(b, g):
    i = max(0, round((b * beat - 0.002) * sr))
    x = t(0.29)[: ns - i]
    env = 1 - g * np.minimum(1, x / 0.002) * np.exp(-np.maximum(0, x - 0.019) / 0.051)
    ducker[i : i + len(env)] = np.minimum(env, ducker[i : i + len(env)])


def kick(b, a=0):
    x = t(0.29)
    ph = (
        bend(x, hz(30), 104, 0.024) + bend(x, 0, 556, 0.004) + bend(x, 0, 1540, 0.00064)
    )
    thump = hit(x, 0.00009, 0.088) * np.sin(ph)
    smack = hit(x, 0.0002, 0.014) * (
        0.4 * noise(x, 800, 5030) + 0.49 * noise(x, 210, 390)
    )
    y = sat(thump + 0.24 * np.cos(2 * ph) * hit(x, 0.0001, 0.051) + smack, 2.08)
    y += 0.19 * noise(x, 3900, 13000) * hit(x, 0.0001, 0.008)
    put("kick", b, y * fade(x, 0.0001, 0.084), -7 + a, room=0.048)
    punch(b, 0.68 * db(a * 0.7))


def snare(b, a=0, short=False):
    x = t(0.49)
    f = rng.uniform(182, 192)
    ph = bend(x, f, 135, 0.014)
    d = 0.74 if short else 1.0
    shell = (
        np.sin(ph) + 0.52 * np.sin(ph * 1.562 + 0.7) + 0.19 * np.sin(ph * 2.22)
    ) * hit(x, 0.00034, 0.069 * d)
    skin = noise(x, 1180, 9730) * 0.51 * hit(x, 0.0002, 0.087 * d) + 0.38 * noise(
        x, 305, 1100
    ) * hit(x, 0.00023, 0.042)
    y = sat(shell + skin, 1.8) * fade(x, 0.00015, 0.028)
    put("shells", b, y, -8.1 + a, delay=0.004, room=0.32, plate=0.08)
    for side in [-1.0, 1.0]:
        fingers = np.zeros_like(x)
        for at in [0, 0.009, 0.016, 0.023]:
            fingers += hit(np.maximum(0, x - at), 0.00055, 0.006)
        hands = noise(x, 730, 6270) * (fingers + 0.24 * hit(x, 0.016, 0.096 * d))
        put(
            "tops",
            b,
            sat(hands) * fade(x),
            -17 + a,
            side * 0.78,
            0.002 + rng.uniform(0, 0.004),
            room=0.38,
            plate=0.18,
        )


def tom(b, n=43, a=0, pan=0):
    x = t(0.61)
    ph = bend(x, hz(n), 85, 0.017)
    body = sum(
        np.sin(ph * j + o) * w * hit(x, 0.00062, 0.159 / j)
        for j, o, w in [
            (1, 0, 1.0),
            (1.536, 0.32, 0.62),
            (2.132, 0.77, 0.53),
            (2.48, 2.0, 0.46),
        ]
    )
    y = sat(body + 0.42 * noise(x, 390, 6300) * hit(x, 0.0002, 0.021), 1.76)
    put("shells", b, y * fade(x), -10 + a, pan, room=0.32, plate=0.24)


def hat(b, a=0, op=0.03, pan=0.36):
    x = t(0.07 + op * 5)
    metal = (
        sum(np.sin(f * x * P + rng.normal()) for f in rng.uniform(3495, 13100, size=11))
        * 0.135
    )
    s = 0.75 * noise(x, 7100, 15200) + 0.38 * noise(x, 4190, 9200) + metal
    y = (
        (s + 0.49 * noise(x, 3200, 15900) * np.exp(-x / 0.006))
        * hit(x, 0.00031, op)
        * fade(x, 0.00023, 0.04)
    )
    put("tops", b, y, -23 + a, pan, delay=rng.uniform(-0.001, 0.003), room=0.22)


def wash(b, a=0):
    x = t(1.81)
    for side in [-1, 1]:
        metallic = (
            noise(x, 4200, 14600)
            + 0.59 * noise(x, 2660, 7650)
            + 0.17 * noise(x, 1200, 3500)
        )
        metallic *= 0.86 + 0.14 * np.sin(6.32 * x * P + side)
        put(
            "tops",
            b,
            metallic * hit(x, 0.001, 0.41) * fade(x, 0.0002, 0.18),
            -23.2 + a,
            side * 0.87,
            0.002,
            room=0.24,
            plate=0.39,
        )


def boom(b, n=30, a=0, secs=1.7):
    x = t(secs)
    ph = bend(x, hz(n), 76, 0.037)
    heart = np.sin(ph) * hit(x, 0.001, 0.46) + 0.31 * np.sin(ph * 2) * hit(
        x, 0.001, 0.22
    )
    put("scene", b, heart * fade(x, 0.0005, 0.25), -11 + a, room=0.06, plate=0.055)
    for p in (-1, 1):
        ph = bend(x, hz(n + 12), -9, 0.055)
        crack = noise(x, 175, 3300) * hit(x, 0.001, 0.111) + 0.35 * noise(
            x, 520, 1200
        ) * hit(x, 0.004, 0.26)
        sub = noise(x, 96, 570) * hit(x, 0.009, 0.52)
        y = (
            crack
            + 0.52 * sub
            + 0.42 * sat(np.sin(ph) * 1.8 + np.sin(ph * 1.5)) * hit(x, 0.002, 0.52)
        )
        put(
            "scene",
            b,
            y * fade(x, 0.0003, 0.26),
            -20 + a,
            0.86 * p,
            room=0.38,
            plate=0.8,
        )


def sweep(end, length=2.0, a=0, descend=False):
    x = t(length * beat)
    u = x / x[-1]
    u = 1 - u if descend else u
    for p in [-1, 1]:
        ph = P * np.cumsum(100 * 2 ** (4.24 * u)) / sr
        wind = (
            noise(x, 180, 1700) * (1 - u)
            + 0.5 * noise(x, 550, 7200)
            + 0.45 * noise(x, 8300, 13800) * u
        )
        y = wind + (0.15 * np.sin(ph) + 0.07 * np.sin(1.5 * ph)) * u
        y *= u**1.85 * fade(x, 0.025, 0.009)
        put(
            "scene",
            end - length,
            y,
            -29 + a,
            0.85 * p,
            room=0.18,
            plate=0.31,
            window=10,
        )


def low(b, n, d, a=0, glide=0, grow=False):
    x = t(d * beat + 0.025)
    f = hz(n)
    if f < 35:
        f *= 2
    motion = (
        np.maximum(x / (d * beat) - 0.51, 0) ** 2
        * (d * beat)
        / 0.98
        * (2 ** (glide / 12) - 1)
    )
    ph = bend(x + motion, f, 2.6, 0.028)
    body = np.sin(ph) + 0.23 * np.sin(2 * ph + 0.46) + 0.13 * np.sin(3 * ph + 0.13)
    body = filt(sat(body, 1.37), 1120)
    put("low", b, body * fade(x, 0.002, 0.032), -12 + a)
    if grow:
        mod = (1 - np.cos(P * x / (beat * 0.5) + 0.4)) / 2
        fuzz = (
            0.5 * np.sin(ph * 2 + np.sin(ph * 4) * (0.8 + mod * 1.4))
            + 0.64 * np.sin(ph * 4 + np.sin(ph * 2) * mod)
            + 0.23 * np.sin(ph * 6 + 0.55)
        )
        y = band(sat(fuzz, 2.0), 153, 1870) + band(sat(fuzz, 2.9), 2040, 3670) * 0.27
        put("bits", b, y * fade(x, 0.002, 0.04) * (0.95 - 0.2 * mod), -16 + a, room=0.1)


# Double-tracked baritone guitars with virtual cabinet, string dispersion and
# different pick offsets on the two takes. Phase-coherent sub stays centered.
cab_freq = [
    0,
    50,
    90,
    155,
    212,
    305,
    475,
    676,
    955,
    1190,
    1440,
    1980,
    2250,
    2870,
    3210,
    3810,
    4520,
    5500,
    7100,
    9700,
    24000,
]
cab_db = [
    -52,
    -22,
    -3,
    2,
    1,
    -3,
    -4,
    -7,
    -3,
    -3,
    0,
    1,
    -3,
    1,
    0,
    1,
    -5,
    -15,
    -24,
    -33,
    -60,
]
cab = ss.minimum_phase(
    ss.firwin2(1025, cab_freq, db(np.array(cab_db)), fs=sr), half=False
)


@lru_cache(None)
def guitar(n, d, mute, side, take):
    x = t(d * beat + 0.035)
    result = 0
    for idx, key in enumerate([0, 7] if mute else [0, 7, 12]):
        a = np.maximum(0, x - 0.00155 * idx)
        f = hz(n + key) * 2 ** ((3.7 * side + rng.normal()) / 1200)
        startf = bend(a, f, 0.027 * f, 0.028) + 0.063 * np.sin(P * a * 4.5 + side)
        p = rng.uniform(0.115, 0.18)
        z = rng.uniform(0.18, 0.26)
        voice = 0
        for j in range(1, 20):
            partial = np.sin(np.pi * j * p) * np.sin(np.pi * j * z) / j**1.59
            partial *= 1.3
            voice += (
                partial
                * np.sin(j * (1 + 2.1e-5 * j * j) * startf + rng.uniform(-0.09, 0.09))
                * np.exp(-a * j**0.71 * (6.5 if mute else 0.85))
            )
        result += (
            voice * [1.0, 0.7, 0.5][idx] * hit(a, 0.00015, 0.127 if mute else 1.34)
        )
    result += 0.102 * noise(x, 850, 7310) * hit(x, 0.00013, 0.008)
    result = filt(result, 73, "high")
    result = sat(result * 8.5 + 0.072) - np.tanh(0.072)
    result = sat(filt(result, 220, "high", 1) * 3.21)
    result = ss.oaconvolve(result, cab)[: len(x)]
    return filt(result, 106, "high") * fade(x, 0.00078, 0.034)


def chord(b, n, d, a=0, mute=False):
    for side in [-1, 1]:
        y = guitar(n + 12, d, mute, side, int(rng.integers(3)) if mute else 0)
        put(
            "amp",
            b,
            y,
            -19.1 + a,
            side * 0.91,
            0.005 + side * 0.0021 + rng.uniform(-0.001, 0.001),
            room=0.14,
            plate=0.04,
        )


def horn(b, n, d, a=0, big=False):
    x = t(d * beat + 0.29)
    for p in [-1.0, 1.0]:
        y = 0
        for i, (offset, gain) in enumerate(
            [(-12, 0.89), (0, 1), (7, 0.35), (12, 0.48)]
            if big
            else [(0, 1.0), (12, 0.46)]
        ):
            f = hz(n + offset) * 2 ** ((p * rng.uniform(3, 8)) / 1200)
            ph = (
                bend(x, f, -f * 0.097, 0.029)
                + rng.random() * P
                + 0.131 * np.sin(P * 4.4 * x + p)
                + 0.031 * noise(x, 4, 26)
            )
            breath = hit(x, 0.019, 0.147) * 0.68 + 0.58
            y += gain * (
                np.sin(ph)
                + 0.71 * np.sin(2 * ph + 0.26)
                + 0.52 * np.sin(3 * ph + 0.6)
                + breath
                * (
                    0.55 * np.sin(4 * ph + 0.34)
                    + 0.35 * np.sin(5 * ph + 0.7)
                    + 0.26 * np.sin(6 * ph)
                    + 0.22 * np.sin(7 * ph)
                    + 0.15 * np.sin(8 * ph)
                )
            )
        y = band(sat(y * 0.91), 115 if big else 166, 4900)
        env = (
            (-np.expm1(-x / 0.016))
            * np.exp(-np.maximum(0, x - d * beat) / 0.078)
            * fade(x, 0.002, 0.15)
        )
        put(
            "horn",
            b,
            y * env,
            -21.5 + a,
            p * 0.7,
            rng.uniform(-0.006, 0.001),
            plate=0.42,
            room=0.17,
            dotted=0.12,
        )


def airchoir(b, ch, d, a=0, bright=False):
    x = t(d * beat + 0.52)
    for p in [-1.0, 1.0]:
        y = 0
        for n in ch:
            f = hz(n) * 2 ** ((rng.normal(0, 2) + p * 5) / 1200)
            c = (
                bend(x, f, -0.043 * f, 0.05)
                + 0.15 * np.sin(P * x * rng.uniform(4, 5) + p)
                + 0.046 * noise(x, 3, 24)
            )
            for j in range(1, min(28, round(5200 / f))):
                bands = (
                    [(425, 134, 0.8), (1050, 241, 0.72), (2450, 300, 0.43)]
                    if not bright
                    else [(790, 170, 1.0), (1250, 210, 0.67), (2780, 310, 0.55)]
                )
                gain = sum(
                    g * np.exp(-0.5 * ((j * f - peak) / width) ** 2)
                    for peak, width, g in bands
                )
                y += np.sin(j * c + rng.uniform(-0.3, 0.3)) * (0.052 + gain) / j**0.77
        y *= fade(x, 0.145, 0.51)
        put("vox", b, y, -25.5 + a, p * 0.78, plate=0.84, window=0.47)


def lead(b, n, d, a=0, slide=0):
    x = t(d * beat + 0.132)
    for s in [-1.0, 1.0]:
        y = 0
        for i, (offset, gain) in enumerate(
            [(0, 1), (0.08, 0.72), (-0.12, 0.56), (-12, 0.64)]
        ):
            f = hz(n + offset + s * 0.034)
            ph = (
                bend(x, f, (2 ** (slide / 12) - 1) * f, 0.033)
                + 0.14 * np.sin(P * x * 5.3 + i)
                + rng.uniform(0, P)
            )
            osc = (
                ss.sawtooth(ph, 0.85)
                + 0.26 * ss.sawtooth(ph * 2, 0.67)
                + 0.51 * np.sin(ph)
            )
            y += gain * osc
        env = (
            (-np.expm1(-x / 0.006))
            * np.exp(-np.maximum(0, x - d * beat) / 0.047)
            * fade(x, 0.003, 0.056)
        )
        y = band(sat(y, 1.15), 280, 5360)
        put(
            "melody",
            b,
            y * env,
            -22.4 + a,
            s * 0.56,
            0.003 * s,
            room=0.1,
            plate=0.39,
            dotted=0.53,
        )


def pluck(b, n, a=0, pan=0):
    x = t(0.4)
    ph = hz(n) * P * x
    y = (
        np.sin(ph + 0.67 * np.sin(ph * 1.998) * np.exp(-x / 0.082))
        + 0.48 * np.sin(2 * ph)
        + 0.14 * np.sin(3.003 * ph)
    )
    y *= hit(x, 0.002, 0.082) * fade(x, 0.001, 0.065)
    put("bits", b, y, -24.8 + a, pan, 0.003, room=0.12, plate=0.35, dotted=0.51)


@lru_cache(None)
def strings(n, side):
    x = t(0.238)
    y = 0
    for off in [-6.1, 3.1, 7.9]:
        f = hz(n + (side * 2 + off) / 100)
        ph = (
            bend(x, f, -0.031 * f, 0.024)
            + rng.random() * P
            + 0.085 * np.sin(P * x * 5 + side)
        )
        y += ss.sawtooth(ph, 0.92) + 0.63 * np.sin(ph) + 0.48 * np.sin(2.01 * ph)
    y = band(y, 229, 5300) + 0.27 * noise(x, 710, 3550) * np.exp(-x / 0.025)
    return y * hit(x, 0.012, 0.069) * fade(x, 0.003, 0.068)


def spiccato(b, notes, a=0):
    for i, n in enumerate(notes):
        for p in [-1, 1]:
            put(
                "string",
                b + i * 0.25,
                strings(n, p),
                a - 25.1 + (-2 if i % 2 else 0),
                p * 0.82,
                rng.uniform(-0.007, 0.001),
                plate=0.4,
                room=0.18,
            )


def beatkit(b, hits, half=False, rapid=0, crash=False, level=0):
    for i in hits:
        kick(b + i / 4, level + (-1.8 if i % 2 else 0))
    for i in [8] if half else [4, 12]:
        snare(b + i / 4, level)
    for i in range(8):
        hat(
            b + i / 2,
            level + (0.65 if i % 2 else -3),
            0.1 if i in (3, 7) else 0.031,
            0.41,
        )
    for i in range(rapid):
        hat(b + 0.25 + i * 0.5, -5 + level, 0.018, -0.53)
    if crash:
        wash(b, level)


def line(b, seq, loud=0, pad=False):
    for step, n, d in seq:
        muted = d <= 2
        chord(b + step / 4, n, (d - 0.25) / 4, loud - 1.1 * muted, muted)
        low(b + step / 4, n, (d - 0.12) / 4, loud - 0.6 * muted, grow=pad)


def melody(b, seq, a=0):
    for offset, n, d in seq:
        lead(b + offset / 4, n, (d - 0.3) / 4, a, slide=-2 if d >= 4 else 0)


def fill(b, vel=0):
    for i, n in enumerate((49, 45, 42, 37)):
        tom(b + 0.25 * i, n, vel - 3 + i * 0.87, -0.56 + 0.36 * i)


def build(b, n=8):
    for j in range(n):
        snare(b + j * 0.25, -10 + 9 * j / n, True)
        if j % 2 == 0:
            hat(b + j * 0.25, -3, 0.038, (-1) ** (j // 2) * 0.7)


def score():
    # The stamped three-note signature reappears in the last half bar.
    boom(0, 30, -1)
    for i, n in [(0, 66), (0.75, 69), (1.5, 73)]:
        kick(i, -0.35)
        chord(i, n - 36, 0.53, 0.5)
        horn(i, n - 12, 0.53, 0.8, True)
        lead(i, n + 12, 0.45, -0.8)
    low(0, 30, 2.15, -2)
    wash(0, -2)
    sweep(3.97, 3.2, 0.7)
    for i, n in enumerate([66, 69, 73, 76, 78, 81]):
        pluck(2 + i * 0.25, n, -1 + i * 0.44, (-1) ** i * 0.57)
    snare(2, -2)
    tom(2.5, 43, -2, -0.6)
    tom(2.75, 42, -1, 0.32)
    tom(3, 37, 0, 0.55)
    # Forward motion. Minor riff with the pick on the fourth sixteenth.
    grooves = [
        [
            (0, 30, 3),
            (3, 30, 2),
            (5, 30, 1),
            (6, 33, 2),
            (8, 30, 3),
            (11, 37, 3),
            (14, 33, 2),
        ],
        [
            (0, 26, 3),
            (3, 26, 1),
            (4, 26, 2),
            (6, 33, 2),
            (8, 26, 2),
            (10, 26, 1),
            (11, 28, 3),
            (14, 29, 2),
        ],
        [
            (0, 33, 4),
            (4, 33, 1),
            (5, 33, 1),
            (6, 40, 2),
            (8, 33, 3),
            (11, 35, 3),
            (14, 33, 2),
        ],
        [(0, 28, 3), (3, 28, 2), (5, 28, 1), (6, 35, 2), (8, 28, 4), (12, 29, 4)],
        [
            (0, 35, 3),
            (3, 35, 2),
            (5, 35, 1),
            (6, 38, 2),
            (8, 35, 3),
            (11, 37, 3),
            (14, 35, 2),
        ],
        [(0, 26, 4), (4, 26, 1), (5, 26, 1), (6, 33, 2), (8, 37, 3), (11, 37, 2)],
    ]
    hook = [
        [(0, 78, 5), (6, 73, 2), (8, 76, 3), (11, 73, 3), (14, 69, 2)],
        [(0, 74, 5), (6, 73, 2), (8, 69, 3), (11, 71, 3), (14, 73, 2)],
        [(0, 76, 5), (6, 73, 2), (8, 81, 3), (11, 80, 3), (14, 76, 2)],
        [(0, 71, 5), (6, 68, 2), (8, 76, 3), (11, 77, 4)],
        [(0, 78, 5), (6, 74, 2), (8, 81, 3), (11, 78, 3), (14, 74, 2)],
        [(0, 74, 3), (3, 71, 3), (6, 69, 2), (8, 68, 3), (11, 73, 2)],
    ]
    ost = [
        [54, 61, 66, 69],
        [50, 57, 62, 66],
        [57, 64, 69, 73],
        [52, 59, 64, 68],
        [59, 62, 66, 71],
        [50, 57, 62, 66],
    ]
    for i, seq in enumerate(grooves):
        b = 4 + i * 4
        line(b, seq, -0.7)
        beatkit(
            b,
            [v for v, n, d in seq if not v in (4, 5, 12)],
            rapid=4 if i < 2 else 8,
            crash=i % 2 == 0,
        )
        melody(b, hook[i], -1 if i < 2 else 0)
        if i in (0, 2, 4):
            horn(b, seq[0][1] + 24, 1.0, -2, True)
        if i in (1, 3):
            snare(b + 3.75, -7, True)
        if i == 3:
            fill(b + 3, -2.0)
        if i < 4:
            notes = ost[i]
            spiccato(
                b,
                [notes[j] for j in [0, 1, 2, 1, 3, 2, 1, 2, 0, 1, 2, 1, 3, 2, 1, 2]],
                -1.6,
            )
        else:
            airchoir(b, ost[i][1:], 3.45, -1)
            for j, n in enumerate(ost[i]):
                pluck(b + 1.75 + j * 0.5, n + 12, -1, 0.66 * (-1) ** j)
    boom(4, 30, -3)
    sweep(20, 2.3, -2.5)
    sweep(27.85, 2.75, -1)
    for i in range(4):
        snare(26.5 + i * 0.25, -6 + i * 1.63, True)
    # The bass ducks into half-time as the powers hit. Biting FM answers.
    stabs = [
        [(0, 30, 4), (6, 30, 1), (7, 30, 1), (10, 33, 3), (13, 30, 2)],
        [
            (0, 26, 3),
            (3, 26, 2),
            (6, 33, 2),
            (10, 28, 2),
            (12, 28, 1),
            (13, 29, 1),
            (14, 29, 2),
        ],
        [(0, 30, 5), (6, 30, 2), (10, 33, 2), (12, 35, 1), (13, 33, 1), (14, 30, 2)],
        [(0, 26, 4), (4, 28, 2), (6, 29, 2), (8, 37, 2), (11, 37, 2)],
    ]
    for i, seq in enumerate(stabs):
        b = 28 + i * 4
        beatkit(
            b,
            [v for v, n, d in seq if v not in (7, 8, 13)],
            half=True,
            rapid=8,
            crash=i in (0, 2),
        )
        line(b, seq, -0.8, True)
        horn(b, seq[0][1] + 24, 0.69, 0.5, True)
        for j, n in enumerate([73, 76, 78, 81] if i % 2 == 0 else [78, 76, 73, 71]):
            pluck(b + 1 + j * 0.25, n, 0.72, (-1) ** (j + i) * 0.75)
        for v, n, d in seq[2:]:
            if d < 2:
                continue
            lead(b + v * 0.25, n + 36, (d - 0.26) / 4, -1.8, -3)
        if i == 1:
            snare(b + 2.75, -5.0, True)
            hat(b + 3.75, -4, 0.017, -0.65)
            hat(b + 3.875, -3, 0.01, -0.4)
    boom(28, 30, -2.6)
    sweep(28.87, 0.87, -3, True)
    sweep(43.94, 2.96, 0.35)
    for i in range(5):
        tom(42.25 + i * 0.25, [50, 46, 44, 41, 36][i], -5.5 + i * 0.88, i * 0.29 - 0.59)
    # Two titan impacts break the pulse. Pitch falls in semitones.
    for j, n in enumerate([30, 26]):
        b = 44 + 4 * j
        boom(b, n, 0.35)
        kick(b)
        wash(b, 0.4)
        low(b, n, 2, -1.3, glide=-2, grow=True)
        chord(b, n, 1.89, 0.6)
        horn(b, n + 24, 1.87, 1.7, True)
        horn(b + 0.024, n + 36, 1.74, -4.3)
        airchoir(b, [n + 24, n + 31, n + 36], 3.35, -0.2)
        sweep(b + 1.73, 1.73, -3, True)
        tom(b + 1.5, 40, -4, 0.46)
        snare(b + 2, 0.28)
        for i in range(4 + j * 2):
            q = b + 2.5 + i * 0.25
            tom(q, 41 - i, -4.7 + i * 0.5, (-1) ** i * 0.41)
            hat(q, -2, 0.032, 0.49)
        if j == 0:
            kick(47, -1.8)
            chord(47, 30, 0.45, 0.1, True)
            sweep(48, 0.92, -3.0)
    # The seal opens with isolated pulses, then the orchestra inhales.
    low(52, 37, 3.4, -7)
    airchoir(52, [56, 61, 65, 68], 3.0, -3)
    pluck(52, 73, 0.45, -0.2)
    pluck(52.75, 80, -4.8, 0.45)
    for i in (0, 0.42, 1.52, 1.85):
        tom(52 + i, 31, -3 if i in (0, 1.52) else -7.0)
    sweep(55.96, 2.93, 0.45)
    for j in range(7):
        snare(54 + j * 0.25, -13 + j * 1.86, True)
        pluck(
            54 + j * 0.25,
            [61, 65, 68, 73, 77, 80, 85][j],
            -4 + j * 0.42,
            (-1) ** j * 0.67,
        )
    # Final drop. A harmonic answer and double time climb to the high tonic.
    finale = [
        [
            (0, 30, 3),
            (3, 30, 1),
            (4, 30, 1),
            (5, 30, 1),
            (6, 33, 2),
            (8, 30, 2),
            (10, 30, 1),
            (11, 37, 3),
            (14, 33, 2),
        ],
        [
            (0, 26, 3),
            (3, 26, 2),
            (5, 26, 1),
            (6, 33, 2),
            (8, 26, 3),
            (11, 28, 3),
            (14, 29, 2),
        ],
        [
            (0, 33, 3),
            (3, 33, 2),
            (5, 33, 1),
            (6, 40, 2),
            (8, 28, 2),
            (10, 28, 1),
            (11, 35, 3),
            (14, 28, 2),
        ],
        [(0, 35, 3), (3, 35, 2), (5, 35, 1), (6, 38, 2), (8, 37, 3), (11, 37, 2)],
    ]
    answer = hook[:2] + [
        [(0, 81, 5), (6, 76, 2), (8, 83, 3), (11, 80, 3), (14, 76, 2)],
        [(0, 86, 3), (3, 85, 3), (6, 83, 2), (8, 80, 3), (11, 77, 2)],
    ]
    for i, seq in enumerate(finale):
        b = 56 + i * 4
        beatkit(
            b,
            [v for v, n, d in seq if v not in (4, 10)],
            rapid=8,
            crash=True,
            level=0.35,
        )
        line(b, seq, -0.74)
        melody(b, answer[i], -0.21)
        for j, (v, n, d) in enumerate(answer[i]):
            if j in (0, 2, 3):
                horn(b + 0.25 * v, n - 24, d * 0.25 - 0.07, -1.3, True)
        if i < 2:
            notes = ost[i]
            spiccato(
                b,
                [notes[j] for j in [0, 2, 1, 2, 0, 2, 1, 3, 1, 2, 0, 2, 2, 3, 1, 2]],
                0.12,
            )
            airchoir(b, notes[1:], 3.62, -1.6, True)
        else:
            for j, notes in enumerate(
                ([57, 64, 69, 73], [52, 59, 64, 68])
                if i == 2
                else ([59, 62, 66, 71], [61, 65, 68, 73])
            ):
                spiccato(b + j * 2, [notes[k] for k in [0, 1, 2, 3, 0, 2, 1, 3]], 0.38)
                airchoir(b + j * 2, notes[1:], 1.78, -1.6, True)
    boom(56, 30, -3.5)
    sweep(71.72, 3.22, -1.3)
    fill(71, -1.7)
    # KO, two swallowed beats then the arrangement resolves to F♯.
    boom(72, 30, -0.2, 0.65)
    kick(72, -0.4)
    snare(72, -0.8)
    horn(72, 54, 0.65, 1, True)
    chord(72, 30, 0.76, 0.42)
    sweep(73.95, 1.35, 0)
    boom(74, 30, 0.4, 2.2)
    kick(74)
    wash(74)
    horn(74, 54, 1.86, 1.2, True)
    low(74, 30, 2.14, -1)
    chord(74, 30, 2.13, 0.64)
    airchoir(74, [54, 61, 66, 69, 73], 2.51, 0.42, True)
    lead(74, 78, 1.63, -1.5, -2)
    for j, n in enumerate([66, 69, 73, 78]):
        pluck(74 + 0.25 * j, n, -1.18, (-1) ** j * 0.5)


def space(v, decay, pre, lo, hi):
    x = t(decay * 6)
    r = seat()
    for j in range(2):
        ir = noise(x, lo, hi) * hit(x, 0.005, decay)
        ir /= np.linalg.norm(ir)
        for lag, level in [
            (0, 0.36),
            (0.009, 0.31),
            (0.022, 0.23),
            (0.044, 0.19),
            (0.069, 0.14),
        ]:
            ir[round(sr * (lag + rng.uniform(0.001, 0.004)))] += (
                rng.choice([-1, 1]) * level
            )
        wet = ss.fftconvolve(0.82 * v[j] + 0.18 * v[1 - j], ir)
        k = round(sr * pre)
        r[j, k:] = wet[: ns - k]
    return band(r, lo, hi)


def mix():
    wet = (
        space(aux["room"], 0.085, 0.011, 153, 8080) * 0.52
        + space(aux["plate"], 0.384, 0.038, 238, 5780) * 0.48
    )
    delayed = band(aux["dotted"], 338, 5030)
    for i in range(1, 5):
        lag = round(sr * beat * 0.75 * i)
        wet[:, lag:] += delayed[:: (-1 if i % 2 else 1), :-lag] * 0.53**i
    stereo = wet * (0.49 + 0.51 * ducker)
    for k, s in channels.items():
        print(k, round(amp(rms(s)), 1), round(amp(np.amax(abs(s))), 1))
        amount = {
            "low": 1,
            "amp": 0.45,
            "scene": 0.54,
            "bits": 0.62,
            "horn": 0.47,
            "melody": 0.37,
            "string": 0.42,
            "vox": 0.47,
        }.get(k, 0.04)
        # Leave a clean center for gameplay hits. Keep baritone pick noise
        # on the sides and make the backbeat audible on phone speakers.
        trim = {
            "kick": -1.42,
            "low": -1.1,
            "amp": 1.37,
            "tops": -0.78,
            "melody": -0.68,
            "shells": -0.58,
            "scene": 0.48,
        }.get(k, 0)
        stereo += s * db(trim) * (1 - amount * (1 - ducker))
    mid = stereo.mean(axis=0)
    side = filt((stereo[0] - stereo[1]) * 0.5, 118, "high") * 1.015
    v = filt(np.stack([mid + side, mid - side]), 29, "high")
    v = 0.87 * v + 0.13 * filt(v, 7700, "low")
    position = np.arange(ns) / sr / beat
    v *= rise(
        position,
        [
            (0, 0),
            (0.006, 1),
            (3.45, 1),
            (3.88, 0.86),
            (4, 1),
            (27.2, 1),
            (27.73, 0.72),
            (28, 1.025),
            (43.2, 1.025),
            (43.8, 0.68),
            (44, 1.02),
            (51, 1.02),
            (52, 0.74),
            (53.8, 0.85),
            (55.5, 1.0),
            (55.88, 0.6),
            (56, 1.01),
            (70.9, 1.0),
            (71.78, 0.78),
            (72, 1),
            (72.6, 0.92),
            (73.13, 0.42),
            (73.75, 0.92),
            (74, 1.0),
            (75.9, 1),
            (77, 0.72),
            (79.14, 0.091),
            (79.9, 0),
        ],
    )
    drive = 0.444
    v = sat(v, drive)
    peak = nd.maximum_filter1d(np.max(abs(v), axis=0), size=933)
    gain = nd.uniform_filter1d(
        np.minimum(1, db(-3.85) / np.maximum(0.001, peak)), size=514
    )
    v *= gain
    for i in range(20):
        a = round(i * 1.5 * sr)
        s = v[:, a : a + 72000]
        print(
            f"{i:02d} {1.5 * i:5.2f}  {amp(rms(s)):5.1f}dB  {amp(np.max(abs(s))):5.1f}pk  corr {np.corrcoef(s)[0, 1]:.3f}   bass {amp(rms(filt(s, 119))):.1f}   presence {amp(rms(band(s, 1500, 5200))):.1f}"
        )
    print(
        "mean",
        amp(rms(v)),
        "pk",
        amp(np.max(abs(v))),
        "corr",
        np.corrcoef(v)[0, 1],
        "limiter",
        np.percentile(gain, [0, 5, 20, 50, 95]),
    )
    print("seconds", time.monotonic() - start)
    quantized = np.rint(
        v.T.reshape(-1) * 8388607 + rng.triangular(-1, 0, 1, ns * 2)
    ).astype("<i4")
    quantized[-2400:] = 0
    OUT.parent.mkdir(parents=True, exist_ok=True)
    with wave.open(str(OUT), "wb") as w:
        w.setparams((2, 3, sr, 0, "NONE", "not compressed"))
        w.writeframes(quantized.view("u1").reshape(-1, 4)[:, :3].copy().tobytes())


if __name__ == "__main__":
    score()
    print("rendered in", time.monotonic() - start, flush=True)
    mix()
