# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.4.3", "scipy==1.18.1"]
# ///
"""Render the trailer's Cold Start instruments for the interactive score.

Run uv run sound/score.py. Each layer is a sequence of mono notes with
stereo placements. The game assembles the loops once when opening the bank.
"""

import struct
import wave
from collections import defaultdict
from pathlib import Path

import numpy as np
from scipy import signal

OUT = Path(__file__).resolve().parent
SR = 48000
RATE = 12000
BAR = 19200  # 150 BPM, four beats
TAU = 2 * np.pi
rng = np.random.default_rng(245011)


def clock(seconds):
    return np.arange(round(seconds * SR)) / SR


def band(t, lo, hi):
    x = signal.sosfilt(
        signal.butter(2, [lo, hi], "band", fs=SR, output="sos"), rng.normal(size=t.size)
    )
    return x / x.std()


def decay(t, attack, tail):
    return -np.expm1(-t / attack) * np.exp(-t / tail)


def sweep(t, low, high, duration):
    return TAU * (low * t - (high - low) * duration * np.expm1(-t / duration))


def hz(midi):
    return 440 * 2 ** ((midi - 69) / 12)


def print_note(x, peak=0.8):
    # Band limit before decimation and taper both ends of every note.
    y = signal.resample_poly(x, 1, SR // RATE)
    y[:10] *= np.linspace(0, 1, 10)
    y[-216:] *= np.linspace(1, 0, 216)
    return np.rint(y * (peak * 32767 / np.abs(y).max())).astype("<i2")


def drums():
    t = clock(0.32)
    p = sweep(t, 49, 149, 0.019) + sweep(t, 0, 990, 0.0019)
    kick = np.sin(p) * decay(t, 0.00023, 0.112) + 0.27 * np.sin(2 * p - 0.4) * decay(
        t, 0.0001, 0.044
    )
    kick += 0.4 * band(t, 1100, 8500) * decay(t, 0.00009, 0.005) + 0.25 * band(
        t, 130, 900
    ) * decay(t, 0.0001, 0.012)
    p = sweep(t, 188, 320, 0.012)
    snare = (np.sin(p) + 0.4 * np.sin(p * 1.56 + 0.5)) * decay(t, 0.00045, 0.064)
    snare += 0.52 * band(t, 1050, 8100) * decay(t, 0.00012, 0.069) + 0.32 * band(
        t, 300, 2400
    ) * decay(t, 0.00023, 0.053)
    hat = band(t, 3700, 11000) * decay(t, 0.00023, 0.029)
    p = sweep(t, 103, 184, 0.024)
    tom = sum(
        np.sin(r * p) * w * decay(t, 0.00035, 0.122 / r)
        for r, w in [(1, 1), (1.58, 0.52), (2.1, 0.3), (2.35, 0.2)]
    )
    return [
        print_note(x)
        for x in [np.tanh(2.1 * kick), np.tanh(1.7 * snare), hat[:7200], tom]
    ]


def chord(pitch, short):
    """Two offset guitar takes through a speaker curve over centred sub bass."""
    t = clock(0.134 if short else 0.308)
    pair = 0
    for side in (-1, 1):
        x = 0
        for i, interval in enumerate([12, 19, 24]):
            f = hz(pitch + interval) * 2 ** ((rng.normal(0, 2) + 3.5 * side) / 1200)
            ts = np.maximum(0, t - i * 0.0018)
            pick = rng.uniform(0.116, 0.16)
            strike = rng.uniform(0.17, 0.24)
            cycles = f * (
                ts - 0.00071 * np.expm1(-ts / 0.026) + 0.00021 * np.sin(TAU * 4.7 * ts)
            )
            for n in range(1, 24):
                power = (
                    1.23
                    * np.sin(np.pi * pick * n)
                    * np.sin(np.pi * strike * n)
                    / n**1.55
                )
                partial = np.sin(
                    TAU * cycles * n * (1 + 1.6e-5 * n * n) + rng.uniform(-0.15, 0.15)
                )
                x += (
                    power
                    * partial
                    * np.exp(-ts * (n**0.8) * (4.5 if short else 0.7))
                    * [1, 0.69, 0.43][i]
                )
        x += 0.074 * band(t, 1000, 8800) * decay(t, 0.00013, 0.007)
        x = np.tanh(7 * x + 0.09) - np.tanh(0.09)
        x = signal.sosfilt(signal.butter(1, 210, "high", fs=SR, output="sos"), x)
        pair += np.tanh(2.7 * x)
    cab = signal.firwin2(
        513,
        [0, 60, 145, 780, 1460, 2100, 2900, 4400, 6200, 24000],
        [0, 0.24, 1.35, 0.5, 1.12, 0.9, 1.1, 0.56, 0.11, 0],
        fs=SR,
    )
    grit = signal.fftconvolve(pair, signal.minimum_phase(cab, half=False))[: len(t)]
    p = TAU * hz(pitch) * (t - 0.00065 * np.expm1(-t / 0.012))
    bass = np.tanh(
        1.6
        * (0.84 * np.sin(p) + 0.31 * np.sin(2 * p + 0.1) + 0.14 * np.sin(3 * p - 0.21))
    )
    return print_note((0.48 * grit + bass) * decay(t, 0.001, 0.12 if short else 0.63))


def bell(pitch):
    t = clock(0.335)
    p = TAU * hz(pitch) * t
    x = np.sin(p + 0.98 * np.sin(p * 2.004) * np.exp(-t / 0.061)) + 0.25 * np.sin(
        p * 3.009 + 0.26 * np.sin(2 * p)
    )
    return print_note(x * decay(t, 0.002, 0.094))


def horn(pitch):
    t = clock(0.552)
    x = 0
    for interval, level, cents in [
        (-12, 0.7, 5),
        (0, 1, -8),
        (7, 0.44, 6),
        (12, 0.41, -5),
    ]:
        f = hz(pitch + interval) * 2 ** (cents / 1200)
        p = (
            TAU
            * f
            * (t + 0.00212 * np.expm1(-t / 0.024) + 0.00014 * np.sin(TAU * 4.1 * t))
        )
        slope = 0.4 + 0.54 * decay(t, 0.016, 0.19)
        x += level * (
            np.sin(p)
            + 0.6 * np.sin(2 * p + 0.83)
            + 0.42 * np.sin(3 * p + 0.45)
            + slope
            * (
                0.5 * np.sin(4 * p)
                + 0.38 * np.sin(5 * p + 0.5)
                + 0.55 * signal.sawtooth(p, 0.83)
            )
        )
    return print_note(
        np.tanh(0.73 * x)
        * (-np.expm1(-t / 0.023))
        * np.exp(-np.maximum(0, t - 0.27) / 0.088)
    )


class Layer:
    def __init__(self, bars):
        self.bars = bars
        self.notes = defaultdict(list)

    def put(self, note, beat, level, pan=0):
        # 10 ms grid, with wrapped echo tails. Keep the bass centred.
        at = round(beat * 40) % (160 * self.bars)
        self.notes[note].append(
            (at, level * np.sqrt(1 - pan), level * np.sqrt(1 + pan))
        )

    def encode(self, library):
        # One copy per note regardless of how often the arrangement uses it.
        y = np.zeros((self.bars * BAR, 2))
        for note, events in self.notes.items():
            for at, left, right in events:
                x = library[note]
                y[(at * 120 + np.arange(len(x))) % len(y)] += x[:, None] * np.array(
                    [left, right]
                )
        gain = 0.85 * 32767 / np.max(abs(y))
        data = struct.pack("<HH", self.bars, len(self.notes))
        for note, events in self.notes.items():
            x = library[note]
            data += struct.pack("<HH", len(x), len(events)) + x.tobytes()
            for at, l, r in events:
                data += struct.pack(
                    "<HHH", at, round(l * gain * 16384), round(r * gain * 16384)
                )
        print(
            self.bars,
            "bars",
            len(data),
            "bytes",
            round(20 * np.log10(np.std(y) * gain / 32768), 1),
            "dB RMS",
        )
        return data


def score():
    kit = drums()
    groove = Layer(16)
    # Muted sixteenths followed by the lifted answer from the launch cue.
    riffs = [
        [
            (0, 0),
            (3, None),
            (5, None),
            (6, 3),
            (8, None),
            (10, None),
            (11, 1),
            (14, None),
        ],
        [(0, 5), (3, 3), (6, None), (7, None), (8, -2), (11, None), (13, 3), (14, 1)],
        [(0, 0), (3, None), (6, 3), (8, 5), (11, 3), (15, None)],
        [(0, 8), (3, 7), (6, 5), (8, 3), (11, 1)],
        [(0, 0), (6, 3), (8, 0), (14, 1)],
        [(0, 5), (3, 3), (8, -2), (11, 0)],
        [(0, 0), (3, None), (5, None), (8, 0), (11, 1), (14, 0)],
        [(0, 5), (3, 5), (6, 3), (8, 8), (11, 7)],
    ]
    for bar, phrase in enumerate([0, 1, 0, 7, 2, 5, 6, 3, 4, 5, 4, 3, 2, 1, 6, 7]):
        start = 4 * bar
        for sixteenth, note in riffs[phrase]:
            b = start + sixteenth / 4
            groove.put(note, b + 0.025, 0.63 if note is None else 0.8)
            if sixteenth not in (5, 7, 10, 13, 15):
                groove.put("k", b, 1.05 if sixteenth == 0 else 0.82)
        for offset in [2] if 8 <= bar < 12 else [1, 3]:
            groove.put("s", start + offset + 0.025, 0.72)
            groove.put("s", start + offset + 0.1, 0.094, 0.56)
        for i in range(8):
            groove.put(
                "h", start + i / 2, 0.21 if i % 2 else 0.13, 0.45 if i % 2 else -0.31
            )
        if bar % 4 == 3:
            for i in range(3):
                groove.put("t", start + 3.25 + i / 4, 0.36 + 0.08 * i, (i - 1) * 0.56)
    library = dict(zip("ksht", kit))
    library.update(
        {p: chord(26 + (p or 0), p is None) for p in [None, -2, 0, 1, 3, 5, 7, 8]}
    )
    motion = Layer(12)
    for bar, part in enumerate(
        [
            [0, 7, 12, 15, 12, 7, 1, 8],
            [5, 8, 12, 15, 17, 15, 12, 10],
            [0, 7, 12, 7],
            [5, 3, 8, 7],
            [12, 15, 17, 19],
            [17, 15, 12, 10],
            [0, 3, 0, 1],
            [8, 7, 5, 3],
            [0, 12, 7, 12],
            [5, 12, 10, 7],
            [0, 7, 12, 15, 19, 17, 15, 12],
            [8, 7, 5, 3, 1, 5, 3, 1],
        ]
    ):
        for i, note in enumerate(part):
            b = 4 * bar + i * 4 / len(part)
            pan = (-1) ** i * 0.58
            motion.put(note, b, 1 if i % 4 == 0 else 0.79, pan)
            motion.put(note, b + 0.75, 0.28, -pan)
            motion.put(note, b + 1.5, 0.12, pan)
    crown = Layer(20)
    for bar, part in enumerate(
        [
            [0, 3, 0, 1],
            [5, 3, -2, 1],
            [0, 3, 5, 3],
            [5, 3, 8, 7],
            [0, 0, 3, 1],
            [5, 3, -2, 1],
            [0, 3, 0, 1],
            [8, 7, 5, 3],
            [0, 3, 5, 3],
            [5, 3, -2, 1],
            [0, 3, 0, 1],
            [5, 3, 8, 7],
            [0, 3, 5, 3],
            [5, 3, -2, 1],
            [0, 3, 0, 1],
            [8, 7, 5, 3],
            [0, 3, 0, 1],
            [5, 3, -2, 1],
            [0, 3, 5, 3],
            [5, 3, 8, 7],
        ]
    ):
        for i, (offset, note) in enumerate(
            zip([0, 0.75 if bar % 2 else 1.5, 2, 2.75], part)
        ):
            if bar % 5 == 2 and i in (1, 3):
                continue
            b = 4 * bar + offset
            pan = (-1) ** i * 0.23
            crown.put(note, b, 1 if i == 0 else 0.76, pan)
            crown.put(note, b + 0.075, 0.29, -pan)
            crown.put(note, b + 0.75, 0.18, -pan)
    data = groove.encode(library)
    data += motion.encode({p: bell(62 + p) for p in motion.notes})
    data += crown.encode({p: horn(50 + p) for p in crown.notes})
    (OUT / "score.bin").write_bytes(data)


def ignition():
    t = clock(0.81)
    air = band(t, 290, 3500) * np.exp(-(((t - 0.16) / 0.096) ** 2))
    p = TAU * (73 * t + 1530 * t**3)
    x = (np.sin(p) + 0.37 * np.sin(2 * p)) * decay(t, 0.017, 0.17) + air * 0.32
    for k, note in enumerate([50, 57, 62, 74]):
        u = np.maximum(0, t - k * 0.056)
        x += 0.92 * np.sin(TAU * hz(note) * u) * decay(u, 0.004, 0.152)
    x += 1.4 * np.sin(sweep(t, 54, 174, 0.043)) * decay(t, 0.001, 0.12)
    with wave.open(str(OUT / "overdrive.wav"), "wb") as f:
        f.setparams((1, 2, RATE, 0, "NONE", "not compressed"))
        f.writeframes(print_note(np.tanh(x * 0.94), 0.35).tobytes())


if __name__ == "__main__":
    score()
    ignition()
