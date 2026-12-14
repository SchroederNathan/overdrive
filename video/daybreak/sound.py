# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "scipy"]
# ///
"""Daybreak's stereo mix. Keep the recorder locked to the frame numbers in takes.py."""

import numpy as np
from scipy.io import wavfile
from takes import END, HOLD, OUT, TITLE, check, sequence

# takes adds the shared Aftershock tools to the import path.
# isort: split
import mix


def sync():
    for cut, end in sequence():
        rate, audio = wavfile.read(OUT / "video" / f"{cut.name}.wav", mmap=True)
        assert rate == mix.RATE and audio.dtype == np.int16
        # The recorder includes all ticks from launch. Discard pre-roll and
        # both sides of the wipes so overlapping pictures share one sound.
        y = audio[cut.first * mix.SAMPLES : end * mix.SAMPLES].astype(float) / 32768
        n = (end - cut.first) * mix.SAMPLES
        assert y.shape == (n, 2)
        mix.add(
            mix.game,
            cut.at,
            mix.filt(y, 45, "high"),
            cut.level,
            attack=175,
            release=498,
        )


def swift(frame, pan, pitch):
    t = np.arange(12800) / mix.RATE
    f = np.interp(t, [0, 0.03, 0.097, 0.16, 0.205], [1535, 2230, 1280, 2340, 1980])
    a = np.cumsum(2 * np.pi * pitch * f / mix.RATE)
    env = np.exp(-(((t - 0.064) / 0.043) ** 2)) + 0.73 * np.exp(
        -(((t - 0.17) / 0.026) ** 2)
    )
    y = env * (np.sin(a) + 0.24 * np.sin(2.01 * a) + 0.13 * np.sin(3.05 * a))
    mix.add(mix.design, frame, y, -41, pan)
    mix.add(mix.design, frame + 5, y, -51, -pan)


def score():
    air = mix.filt(mix.rng.normal(size=(174 * mix.SAMPLES, 2)), (132, 1630))
    mix.add(mix.design, 0, air, -35, attack=2600, release=41000)
    swift(3, -0.42, 1.01)
    swift(21, 0.42, 0.84)
    for frame, length, gain, pan, pitch in [
        (33, 35, -35, -0.67, 1.45),
        (91, 38, -28, 0.82, 0.81),
        (179, 33, -27, 0.95, 0.89),
        (255, 33, -29, -0.6, 1.03),
        (313, 23, -31, -0.5, 1.16),
        (405, 26, -27, 0.94, 0.98),
        (436, 20, -30, -0.85, 1.2),
        (540, 29, -32, 0.62, 1.1),
        (585, 22, -29, 0.84, 1.16),
        (645, 18, -29, 0.96, 1.31),
        (705, 18, -28, -0.96, 1.51),
        (764, 21, -30, -0.67, 0.78),
        (811, 18, -29, 0.7, 1.03),
        (943, 28, -31, -0.81, 0.65),
        (1034, 29, -29, 0.82, 0.76),
        (1094, 21, -29, -0.94, 1.3),
        (1168, 23, -30, 0.7, 0.66),
        (1260, 26, -30, -0.41, 0.71),
        (1440, 30, -28, 0.9, 0.83),
        (1530, 24, -31, -0.68, 1.21),
        (1650, 23, -29, 0.94, 0.84),
        (1710, 21, -28, -0.6, 0.66),
    ]:
        mix.pass_by(frame, length, gain, pan, pitch)
    for name, frame, gain, pan, speed in [
        ("solar-ready", 580, -30, 0.31, 1.23),
        ("sidewinder-ready", 640, -27, 0.17, 1.18),
        ("breacher-ready", 699, -26, 0.26, 1.11),
        ("grind", 764, -28, -0.2, 0.86),
        ("pistons", 806, -27, 0.36, 1.4),
        ("implosion", 939, -31, -0.13, 1.23),
        ("goliath", 944, -29, -0.16, 0.87),
        ("breaker", 1034, -28, 0.2, 0.92),
        ("pistons", 1170, -32, -0.13, 0.72),
        ("decree", 1261, -29, 0.08, 0.74),
        ("sweep", 1499, -30, 0.17, 0.93),
        ("choir", 1639, -29, -0.1, 0.94),
        ("overslop", TITLE, -28, 0, 0.87),
    ]:
        mix.cue(name, frame, gain, pan, speed)
    for frame in (
        180,
        219,
        405,
        585,
        718,
        765,
        855,
        945,
        1001,
        1035,
        1157,
        1224,
        1268,
        1440,
        1526,
        1601,
        TITLE,
    ):
        mix.weight(frame, -27 if frame < 1170 else -25, 49 if frame % 2 else 55)
    # Let the last chord arrive in the space left by the printed frame.
    t = np.linspace(0, 1, 50 * mix.SAMPLES)
    phase = np.cumsum(2 * np.pi * (102 + 680 * t**2.1) / mix.RATE)
    mix.add(mix.design, HOLD - 50, np.sin(phase) * t**1.8, -33)
    mix.game[(HOLD - 9) * mix.SAMPLES : HOLD * mix.SAMPLES] *= np.linspace(
        1, 0, 9 * mix.SAMPLES
    )[:, None]


if __name__ == "__main__":
    check()
    assert mix.N == END * mix.SAMPLES
    sync()
    score()
    mix.master(OUT / "mix.wav")
