# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "scipy"]
# ///
"""Voltage. Original 180 BPM breakbeat cue in D minor. A beat lasts 20 frames."""

import numpy as np
from scipy import ndimage
from scipy.io import wavfile
from takes import END, OUT

# isort: split

# Reuse the OVERSLOP instrument library and the blown-glass bell from Aftershock.
import music as synth
from music import s

s.beat = 1 / 3
s.ns = END * 800
s.rng = np.random.default_rng(772648)
s.channels = {name: s.seat() for name in s.channels}
s.aux = {name: s.seat() for name in s.aux}
s.ducker = np.ones(s.ns)


def arc(b, n, d, level=0):
    """Panned octave saws and a biting FM harmonic that sweeps across them."""
    x = s.t(d * s.beat + 0.07)
    time = x / (d * s.beat)
    base = s.hz(n)
    for side in [-1, 1]:
        hz = base * (1 + side * 0.004 + 0.08 * np.exp(-x * 75))
        phase = np.cumsum(hz) * (2 * np.pi / s.sr)
        tooth = np.sin(phase * 2.006 + 1.6 * np.sin(phase * 3) * np.exp(-6 * time))
        voice = np.sin(phase + tooth * (1.85 - 1.4 * np.minimum(time, 1)))
        sparkle = sum(
            np.cos(phase * i + np.sin(phase * 0.5) * 0.41) / i for i in range(2, 10)
        )
        tone = s.band(s.sat(0.6 * voice + 0.38 * tooth + sparkle, 1.7), 190, 4750)
        y = tone * s.hit(x, 0.0019, d * 0.42) * s.fade(x, 0.003, 0.062)
        s.put(
            "melody",
            b,
            y,
            -22.5 + level,
            0.66 * side,
            0.004 * side,
            room=0.21,
            dotted=0.31,
            plate=0.31,
        )


def riff(beat, base, half=False, answer=False):
    # Bass and guitar share the offbeat. Leave small pockets for weapons.
    rhythm = (
        [(0, 0, 3), (4, 0, 1), (6, 12, 2), (10, 7, 3), (14, 0, 2)]
        if answer
        else [(0, 0, 4), (5, 0, 1), (6, 0, 2), (8, 12, 2), (11, 0, 2), (14, 7, 2)]
    )
    s.beatkit(
        beat,
        [0, 3, 6, 10, 14] if answer else [0, 6, 8, 11, 14],
        half,
        5 if not half else 2,
        not answer,
    )
    s.line(beat, [(i, base + n, d) for i, n, d in rhythm], -0.75, True)
    for step in (2.75, 3.5) if answer else (0.75, 2.25):
        s.snare(beat + step, -8, True)
    for j, n in enumerate((0, 7, 12, 19, 12, 7, 12, 14)):
        s.pluck(
            beat + j * 0.5, base + 36 + n, -2.8 + 1.75 * (j % 3 == 0), (-1) ** j * 0.52
        )


def hook(beat, up=0):
    # D, F, A, C against the chug, the answering figure falls through E.
    for i, n, d in [
        (0, 74, 1.35),
        (1.5, 77, 0.44),
        (2, 81, 0.92),
        (3, 84, 0.72),
        (4, 81, 1.35),
        (5.5, 77, 0.44),
        (6, 76, 0.67),
        (6.75, 74, 0.99),
    ]:
        arc(beat + i, n + up, d, 0.45)
        if d > 0.7:
            s.horn(beat + i, n + up - 24, d, 0.62, True)
            synth.glass(beat + i, n + up, -2.5, 0.4 if n > 79 else -0.4)


def arrange():
    # The first downbeat lands before the camera reaches the flyer's talons.
    synth.strike(0, 26, 1.64)
    synth.glass(0.04, 86, -0.7, -0.38, True)
    s.sweep(1.76, 1.7, 1.4)
    s.wash(1.8, -2)
    for b, n in [(1.9, 26), (2.35, 38), (2.7, 33), (3.05, 26)]:
        s.chord(b, n, 0.23, 0.63, True)
        s.low(b, n, 0.24, -1)
    s.fill(3)
    for j, root in enumerate([26, 24, 22, 29]):
        riff(4 + j * 4, root, j == 1, j % 2 == 1)
    hook(4)
    s.airchoir(11.7, [53, 57, 60, 65], 5.94, 0.34)
    for b, n in ((12, 77), (13.5, 81), (14, 79), (15, 76), (16, 74), (17, 69)):
        arc(b, n, 1.24)
    s.sweep(18, 1.55, -1.45)
    s.build(18)
    # Pressure lift, then three phrases of three beats each.
    synth.strike(20, 26, 1.24, 0.28)
    s.snare(21)
    s.kick(21.75)
    s.spiccato(21, [62, 65, 69, 74, 77, 74, 69, 65], 0.59)
    synth.strike(23, 24, 0.79, -0.19)
    s.boom(24.9, 26, -0.7)
    s.sweep(26, 2.34, 1.73)
    for b, n in [(26, 26), (29, 29), (32, 31)]:
        synth.strike(b, n, 0.87, -0.57)
        arc(b, n + 48, 0.7)
        s.snare(b + 1)
        s.kick(b + 1.5, -0.92)
        s.chord(b + 1.5, n, 0.43, 0.12, True)
        s.low(b + 1.5, n, 0.8, -0.88)
        s.snare(b + 2.5, -1, True)
        for j in range(5):
            s.hat(b + 0.25 + j * 0.5, -1.95, 0.061, (-1) ** j * 0.6)
    s.build(35, 4)
    synth.strike(36, 26, 0.82, 0.3)
    # Drop out under the singularity. Its collapse starts the boss sequence.
    s.low(37, 26, 3.75, -1.3, 4, True)
    synth.engine(37, 26, 4.04, -0.4)
    s.airchoir(37, [50, 57, 62, 65], 3.92, 1.25)
    for j, n in enumerate([74, 81, 86, 89, 93]):
        synth.glass(37 + j * 0.75, n, -1.32, (-1) ** j * 0.45, True)
    s.sweep(41.59, 2.84, 0.84)
    s.kick(41.55)
    riff(42, 26)
    s.spiccato(42, [62, 65, 67, 69, 74, 72, 69, 65] * 2, 0.2)
    for j, n in enumerate([26, 22]):
        b = 46 + 6 * j
        synth.strike(b, n, 1.4, -0.6)
        s.boom(b, n, -1)
        s.tom(b + 1.5, 40, -1, -0.4)
        riff(b + 2, n, j == 1, True)
        s.horn(b + 2, n + 31, 1.3, 0.55, True)
        arc(b + 3.5, n + 51, 0.5)
        arc(b + 4, n + 55, 1.52)
        s.sweep(b + 6, 1.57, -1)
    # Expose the King and pass the cue up an octave for the ascension.
    s.boom(58, 26, 0.63)
    s.airchoir(58, [50, 53, 57, 64, 69], 6.58, 2.81)
    synth.glass(58, 74, -0.83, 0.43, True)
    synth.engine(58, 26, 2.84, 1.12)
    s.build(59)
    s.sweep(61, 1.82, 1)
    for j, n in enumerate([26, 29, 22, 24]):
        riff(61 + 4 * j, n, j == 1, j % 2 == 1)
    hook(61)
    hook(69, 5)
    s.airchoir(69, [53, 57, 60, 64], 7.46, 1.5, True)
    for j in range(4):
        n = [38, 36, 34, 33][j]
        synth.strike(77 + j * 0.75, n, 0.45, 0.16)
        arc(77 + j * 0.75, n + 48, 0.47, 0.33)
    s.fill(79.25, -1.84)
    s.sweep(81.52, 2.28, 1.64)
    synth.glass(80, 86, -0.64, 0.49, True)
    # Resolve into the wordmark. Let the delayed bell finish in the clear.
    synth.strike(82, 26, 3.16, 0.44)
    s.wash(82)
    s.boom(82, 26, -1.0)
    arc(82, 74, 2.83, 0.91)
    s.airchoir(82, [50, 57, 62, 65, 69], 4.95, 1.76)
    for b, n in [(82.75, 81), (83.5, 86), (85, 93)]:
        synth.glass(b, n, -2.3, -0.4 if n == 86 else 0.41, True)


def render():
    y = (
        s.space(s.aux["room"], 0.088, 0.012, 125, 7120) * 0.50
        + s.space(s.aux["plate"], 0.416, 0.025, 220, 5580) * 0.48
    )
    echo = s.band(s.aux["dotted"], 338, 5200)
    for j in range(1, 6):
        delay = 12000 * j
        y[:, delay:] += echo[:: (-1 if j % 2 else 1), :-delay] * 0.46**j
    y *= 0.5 + 0.5 * s.ducker
    for key, gain, duck in [
        ("kick", -0.7, 0),
        ("low", -0.5, 0.91),
        ("amp", 0.65, 0.49),
        ("horn", -0.2, 0.4),
        ("melody", 0.32, 0.4),
        ("bits", 0.54, 0.58),
        ("vox", 1.46, 0.42),
        ("tops", -1.21, 0.11),
        ("scene", -0.31, 0.51),
        ("shells", -0.41, 0.09),
        ("string", 0.43, 0.47),
    ]:
        y += s.channels[key] * s.db(gain) * (1 - duck * (1 - s.ducker))
    mid = y.mean(axis=0)
    side = s.filt((y[0] - y[1]) * 0.5, 125, "high")
    y = s.filt(np.stack((mid + side, mid - side)), 34, "high")
    b = np.arange(s.ns) / 16000
    y *= np.interp(
        b,
        [
            0,
            0.009,
            1.37,
            1.64,
            1.9,
            35.7,
            35.98,
            36,
            40.73,
            41.21,
            41.55,
            57.6,
            57.99,
            58,
            60.62,
            60.98,
            61,
            80.64,
            81.5,
            81.96,
            82,
            86,
            89.75,
            90,
        ],
        [
            0,
            1,
            0.96,
            0.38,
            0.97,
            1,
            0.44,
            1,
            0.82,
            0.17,
            1,
            1,
            0.51,
            0.9,
            1,
            0.56,
            1,
            1,
            0.017,
            0.025,
            1,
            1,
            0,
            0,
        ],
    )
    y = np.tanh(0.422 * y)
    peak = ndimage.maximum_filter1d(abs(y).max(axis=0), 920)
    y *= ndimage.uniform_filter1d(
        np.minimum(1, s.db(-4) / np.maximum(peak, 0.0001)), 491
    )
    assert np.isfinite(y).all() and y.shape == (2, 1440000)
    print(
        "score peak, RMS, correlation",
        s.amp(abs(y).max()),
        s.amp(s.rms(y)),
        np.corrcoef(y)[0, 1],
    )
    OUT.mkdir(parents=True, exist_ok=True)
    wavfile.write(OUT / "voltage.wav", s.sr, y.T.astype(np.float32))


if __name__ == "__main__":
    arrange()
    render()
