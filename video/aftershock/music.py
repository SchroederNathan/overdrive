# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "scipy"]
# ///
"""Aftershock. The eclipse theme for OVERSLOP, 21 bars in E minor at 160 BPM.

Use the existing trailer's instrument rack with a new arrangement, pitched
metal, bowed bass, granular sweeps and a resonant gate. The game audio is
mixed separately against the picture edit.
"""

import sys
from pathlib import Path

import numpy as np
from scipy import ndimage as nd
from scipy.io import wavfile

sys.dont_write_bytecode = True
sys.path.insert(0, str(Path(__file__).resolve().parents[1] / "slipstream"))
import score as s

output = Path("target/relay")
s.ns = 84 * 18000
s.rng = np.random.default_rng(81175)
s.channels = {k: s.seat() for k in s.channels}
s.aux = {k: s.seat() for k in s.aux}
s.ducker = np.ones(s.ns)
tau = np.pi * 2


def glass(b, n, volume=0, pan=0.0, long=False):
    """A struck, slightly inharmonic ring answers the brass."""
    t = s.t(2.3 if long else 1.14)
    phase = s.bend(t, s.hz(n), 8.0, 0.013)
    a = np.zeros_like(t)
    for ratio, decay, gain in [
        (1, 0.712, 0.9),
        (2.004, 0.426, 0.61),
        (2.718, 0.231, 0.31),
        (4.119, 0.354, 0.29),
        (5.45, 0.201, 0.145),
        (7.275, 0.103, 0.08),
    ]:
        a += gain * np.sin(phase * ratio + 0.11) * s.hit(t, 0.0016, decay * (1.73 if long else 1.0))
    a = s.sat(a + 0.124 * s.noise(t, 1100, 11800) * s.hit(t, 0.00011, 0.007), 1.23)
    s.put("bits", b, a * s.fade(t, 0.0004, 0.36), -20 + volume, pan, room=0.27, plate=0.69, dotted=0.21)


def engine(b, n, beats, amount=0):
    """A low, widening glide, with harmonics that stay audible on a phone."""
    t = s.t(beats * s.beat + 0.15)
    u = t / (beats * s.beat)
    f = s.hz(n)
    for p in (-0.82, 0.82):
        sweep = f * (1.0 + 0.082 * np.exp(-t * 23) - 0.17 * s.rise(u, [(0, 0), (0.63, 0), (1, 1)]))
        phase = tau * np.cumsum(sweep) / s.sr + 0.03 * s.noise(t, 5, 131)
        drift = 1.5 * t + 0.061 * np.sin(13.3 * t)
        motion = np.sin(phase * 3.0 + p * drift) * (0.27 + u * 0.45)
        film = sum(
            np.sin((phase + 0.17 * motion) * k + p * drift * k) * 0.6 / k**0.53 for k in range(2, 16)
        )
        film += np.sin(phase * 2 + np.sin(phase * 4 + motion) * 1.3) * 0.43
        sound = s.band(s.sat(film, 2.4), 132, 2730)
        env = s.hit(t, 0.025, 1.14) * s.fade(t, 0.005, 0.19)
        s.put("amp", b, sound * env, -18.7 + amount, p, room=0.31, plate=0.27, window=0.18)


def glint(b, beats, up=True, gain=0):
    """Short stereo grains accelerate towards a change of scale."""
    for j in range(21):
        q = (j / 20) ** 0.61
        if not up:
            q = 1 - q
        t = s.t(0.156 - 0.077 * q)
        v = 2.0 ** ((q if up else 1 - q) * 3.4)
        phase = s.bend(t, 203 * v, 29 * v, 0.009)
        x = (np.cos(phase) + 0.26 * np.sin(phase * 1.996) + 0.63 * s.noise(t, 920, 3800)) * s.hit(
            t, 0.0003, 0.012
        )
        s.put(
            "tops",
            b + beats * q,
            x * s.fade(t, 0.0002, 0.013),
            -36 + gain + 7 * (q if up else 1 - q),
            0.68 * np.sin(11.32 * q),
            room=0.23,
            plate=0.54,
            dotted=0.31,
        )


def strike(b, n, beats=1.0, volume=0, delay=0):
    s.kick(b, volume)
    s.horn(b + delay, n + 24, beats, 1.2 + volume, True)
    s.chord(b, n, beats, 0.63 + volume)
    s.low(b, n, beats, -0.32 + volume)
    if beats > 0.66:
        engine(b, n, beats, -1 + volume)


def chase(b, root, phrase, boost):
    # The chords are voiced above the pedal. Moving the bass up to the
    # octave on short notes gives the hook a second, much faster rhythm.
    s.beatkit(
        b, [0, 3, 6, 10, 14] if phrase else [0, 6, 8, 11, 14], rapid=5 if boost else 2, crash=not phrase
    )
    steps = [(0, 0, 3), (3, 12, 2), (6, 0, 2), (8, 0, 2), (10, 7, 3), (14, 0, 1), (15, 12, 1)]
    if phrase:
        steps = [(0, 0, 5), (6, 7, 2), (8, 12, 2), (11, 0, 3), (14, 7, 2)]
    s.line(b, [(k, root + n, d) for k, n, d in steps], -0.9, boost)
    for i, n in enumerate([0, 7, 12, 7, 0, 7, 12, 14]):
        s.pluck(b + i * 0.5, root + 36 + n, -2 if i % 2 else -4, np.sin(i) * 0.67)


def crest(b, shift=0, wide=False):
    notes = [
        (0, 76, 5),
        (6, 83, 2),
        (8, 81, 3),
        (11, 79, 3),
        (14, 78, 2),
        (16, 76, 5),
        (22, 71, 2),
        (24, 74, 3),
        (28, 75, 4),
    ]
    s.melody(b, [(k, n + shift, d) for k, n, d in notes], 0.7 if wide else -0.54)
    for step, n, d in notes:
        if d >= 3:
            s.horn(b + step * 0.25, n - 24 + shift, (d - 0.42) / 4, 1.2 if wide else -0.78, wide)
        if wide and d >= 4:
            glass(b + step * 0.25, n + shift, -2, 0.38 if step else -0.31)


def arrange():
    # Airships. The last three bell strikes echo off the arches.
    s.boom(0, 28, 0.68)
    s.kick(0, 0.1)
    s.low(0, 28, 3.68, -1.47, glide=-2)
    s.airchoir(0.0, [52, 59, 66, 67], 7.93, 0.63)
    engine(0.0, 28, 3.47)
    for q, (b, n) in enumerate([(0, 76), (0.75, 83), (1.5, 81), (2.5, 79), (3.25, 78)]):
        glass(b, n, 0.81 - q * 0.71, 0.45 * (-1) ** q, True)
        if q < 3:
            s.horn(b, n - 24, 0.51, 1.2 - q * 0.7, True)
            s.tom(b, 40 - q * 2, -2 + q * 0.4, -0.47 + 0.384 * q)
    s.sweep(4, 2.45)
    glint(2.48, 1.52)
    # Desk, then the touch controls swing forward.
    for b, n in [(4, 24), (6, 26), (8, 28)]:
        strike(b, n, 1.42 if b != 8 else 2.68, 0.26)
        s.wash(b, -1.5)
        s.tom(b + 0.75, n + 17, -0.48, -0.69)
        s.kick(b + 1.5, -0.86)
    for i in range(3):
        s.spiccato(4 + i * 2, [64, 71, 76, 71, 64, 71, 76, 79], -0.9 + i * 0.56)
    s.snare(6)
    s.snare(10)
    s.airchoir(8, [52, 55, 59, 64], 3.62, 1.43, True)
    s.sweep(11.99, 3.64, 0.2)
    s.build(10.5, 5)
    s.fill(11, -0.6)
    # Launch. A two-part melody crosses the cut from the falls to sunset.
    for i, n in enumerate((28, 31, 24, 26)):
        chase(12 + i * 4, n, i % 2, i >= 2)
    crest(12)
    crest(20, 0, True)
    s.boom(12, 28, -1)
    s.fill(19, -1.6)
    s.sweep(20, 1.61, -2)
    s.airchoir(20, [48, 55, 59, 64], 3.85, 1.38)
    s.airchoir(24, [50, 57, 62, 66], 2.96, 1.38)
    s.fill(27)
    glint(25.92, 1.95)
    # Three cuts over the quarry. Leave a hole for the last impact.
    for j, (b, n) in enumerate([(28, 28), (30, 31), (32, 35)]):
        strike(b, n, 1.2, 0.2)
        glass(b, n + 48, -2.0, (-1) ** j * 0.46)
        s.tom(b + 0.5, 45, -1.0, -0.61)
        s.snare(b + 1.0, 0.34)
        if j != 2:
            s.kick(b + 1.5)
            s.tom(b + 1.75, 39, -1.4, 0.38)
    s.sweep(34, 1.43, 0.47)
    s.boom(34, 28, 0.26)
    s.wash(34)
    s.airchoir(34, [52, 59, 64, 67], 5.41, 2.3, True)
    s.low(34, 28, 2.47, -0.69)
    engine(34, 28, 3.1)
    glint(34.0, 1.55, False)
    for i, n in enumerate((64, 67, 71, 76, 79, 83, 86, 88)):
        s.pluck(34.25 + i * 0.25, n, 2.11, 0.68 * (-1) ** i)
    s.kick(36)
    s.tom(36.5, 41, -0.51, -0.22)
    s.tom(37, 45, -0.06, 0.46)
    s.tom(37.5, 49, -0.8, -0.66)
    strike(38, 24, 1.25, 0.91)
    s.boom(38, 28, -0.26)
    s.fill(39)
    s.sweep(40, 1.85, 0.34)

    # Six-beat phrases. Leave space in the back half for each real hit.
    for i, (b, root) in enumerate([(40, 28), (46, 24)]):
        s.beatkit(b, [0, 2, 6, 8, 11, 14], True, rapid=5, crash=True)
        s.line(b, [(0, root, 4), (6, root, 2), (8, root, 5), (14, root + 7, 2)], 0.57, True)
        s.horn(b, root + 24, 1.5, 1.53, True)
        s.spiccato(b, [64, 67, 71, 76, 64, 67, 71, 76], 0.37)
        s.horn(b + 2, root + 31, 0.93, 1.67, True)
        s.boom(b + 2, root, 0.35)
        s.tom(b + 3.25, 41, -0.86, 0.32)
        s.kick(b + 4)
        s.horn(b + 4, root + 24, 0.76, 1.04)
        s.low(b + 4, root, 1.46, -0.8, glide=-3)
        s.chord(b + 4, root, 1.27)
        s.snare(b + 5, 0.81)
        if i == 0:
            s.tom(b + 5.5, 39, 0, -0.51)
            s.kick(b + 5.75, -1.41)
        else:
            glint(b + 3.58, 2.39)
        s.sweep(b + 6, 1.63, +0.86)
    # The portal and the King. Cut the high end and let the mechanism speak.
    s.boom(52, 28, 0.56)
    s.kick(52)
    s.low(52, 28, 3.62, -1.95, glide=-4)
    s.airchoir(52, [52, 55, 59, 66], 3.78, 3.11)
    for b, n in ((52, 76), (52.75, 83), (53.5, 81), (54.25, 79), (55, 78)):
        glass(b, n, -0.31, 0.32 * np.sin(b * 6), True)
    s.sweep(56, 3.77, 3.1)
    s.airchoir(56, [51, 59, 63, 66], 3.83, 2.54, True)
    strike(56, 35, 2.12, 1.17)
    s.boom(56.69, 35, -0.41)
    s.horn(57.5, 63, 1.27, 1.22)
    s.build(58, 7)
    s.sweep(60, 1.77, 0.12)
    # Attack from the wall and the aerial cut. The opening bell theme
    # comes back over strings and the double-time rhythm section.
    for j, n in enumerate([28, 24, 31]):
        b = 60 + 4 * j
        chase(b, n, j % 2, True)
        s.airchoir(b, [[52, 59, 64, 67], [48, 55, 64, 67], [55, 59, 62, 67]][j], 3.7, 0.6, True)
        if j == 1:
            s.boom(b, n, 0.32)
        s.spiccato(b, [64, 67, 71, 76, 64, 71, 76, 79] * 2, -0.14)
    crest(60, wide=True)
    s.sweep(64, 1.64, 0.7)
    s.boom(66.19, 28, -0.71)
    s.horn(68, 59, 0.92, 1.72, True)
    s.melody(68, [(0, 83, 5), (6, 81, 3), (9, 79, 2), (12, 78, 3)], 0.15)
    s.fill(71, 0.15)
    # One last accelerating burst, then a vacuum before the logo.
    strike(72, 26, 1.86, 1.2)
    s.horn(73, 63, 1.55, 1.76, True)
    s.spiccato(72, [62, 66, 69, 74, 66, 71, 75, 78], 0.56)
    s.sweep(75.42, 2.93, 2.84)
    glint(73.25, 2.15, True, 1.33)
    for i in range(7):
        s.kick(73.5 + i * 0.25, -3.1 + 0.48 * i)
    s.snare(75.21, 0.6, True)
    # Stamp the mark, bring in the platform strip, ring out over the URL.
    s.boom(76, 28, 1.1, 2.47)
    s.wash(76)
    s.airchoir(76, [52, 59, 64, 67, 71], 5.34, 2.02, True)
    for b, n, v in [(76, 28, 1.2), (76.75, 35, 0.15), (77.5, 33, 0.25), (79, 28, 1.1)]:
        strike(b, n, 2.05 if b == 79 else 0.532, v)
        glass(b, n + 48, 1.2, 0.31 * np.sin(b * 4), True)
        s.lead(b, n + 48, 0.476 if b != 79 else 1.77, 0.13, -2)
    s.snare(78, 0.8)
    s.tom(78.5, 40, -0.22, -0.57)
    s.tom(78.75, 36, -0.43, 0.44)
    s.wash(79)
    s.boom(79, 28, 0.1)
    s.sweep(81.83, 2.69, -2.87, True)
    glass(80, 83, -3.7, -0.62, True)
    glass(80.75, 88, -5.32, 0.42, True)


def mix():
    room = s.space(s.aux["room"], 0.076, 0.012, 148, 7760) * 0.43
    hall = s.space(s.aux["plate"], 0.423, 0.03, 199, 6100) * 0.44
    repeat = s.band(s.aux["dotted"], 380, 4930)
    for i in range(1, 6):
        lag = round(s.sr * s.beat * i * 0.75)
        hall[:, lag:] += repeat[:: (-1 if i % 2 else 1), :-lag] * 0.47**i
    mix = (room + hall) * (0.5 + 0.5 * s.ducker)
    balance = {
        "kick": (-0.97, 0.0),
        "low": (-0.68, 0.91),
        "horn": (-0.25, 0.45),
        "amp": (0.21, 0.5),
        "bits": (1.0, 0.59),
        "shells": (-0.12, 0.05),
        "tops": (-0.74, 0.08),
        "string": (0.23, 0.46),
        "melody": (-0.5, 0.39),
        "vox": (1.56, 0.42),
        "scene": (0.06, 0.51),
    }
    for bus, (level, sidechain) in balance.items():
        track = s.channels[bus]
        mix += track * s.db(level) * (1.0 - sidechain * (1.0 - s.ducker))
    mid = mix.mean(axis=0)
    side = s.filt((mix[0] - mix[1]) / 2, 118, "high")
    mix = s.filt(np.stack([mid + side, mid - side]), 29, "high")
    mix = 0.89 * mix + 0.11 * s.filt(mix, 7870)
    pos = np.arange(s.ns) / (s.sr * s.beat)
    mix *= s.rise(
        pos,
        [
            (0.0, 0),
            (0.007, 0.99),
            (3.97, 1.0),
            (11.4, 1.0),
            (11.91, 0.68),
            (12, 1.0),
            (27.49, 1.0),
            (27.88, 0.79),
            (28, 1.0),
            (33.7, 0.95),
            (33.97, 0.77),
            (34, 1.0),
            (39.43, 1.0),
            (39.9, 0.64),
            (40, 0.995),
            (51.45, 1.0),
            (51.98, 0.58),
            (52, 0.92),
            (55.18, 0.89),
            (55.91, 0.57),
            (56, 1.0),
            (59.64, 1.0),
            (59.95, 0.66),
            (60, 1.0),
            (74.91, 1.0),
            (75.31, 0.86),
            (75.58, 0.044),
            (75.94, 0.093),
            (76, 1.0),
            (80, 1.0),
            (81.15, 0.92),
            (83.43, 0.21),
            (83.94, 0),
            (84, 0),
        ],
    )
    mix = s.sat(mix, 0.418)
    top = nd.maximum_filter1d(np.max(abs(mix), axis=0), size=920)
    gain = nd.uniform_filter1d(np.minimum(1, s.db(-3.8) / np.maximum(0.001, top)), size=520)
    mix *= gain
    print(
        "Music peak, RMS, correlation", s.amp(np.amax(abs(mix))), s.amp(s.rms(mix)), np.corrcoef(mix)[0, 1]
    )
    for j in range(21):
        chunk = mix[:, 72000 * j : 72000 * (j + 1)]
        print(
            f"bar {j:02d}   {s.amp(s.rms(chunk)):.1f} dB   bass {s.amp(s.rms(s.filt(chunk, 120))):.1f}   "
            f"presence {s.amp(s.rms(s.band(chunk, 1600, 5500))):.1f}   corr {np.corrcoef(chunk)[0, 1]:.2f}"
        )
    output.mkdir(exist_ok=True, parents=True)
    wavfile.write(output / "aftershock.wav", s.sr, mix.T.astype(np.float32))


if __name__ == "__main__":
    arrange()
    mix()
