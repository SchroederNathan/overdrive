# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "scipy"]
# ///
"""Mix the live takes and the 180 BPM cue at 800 stereo samples per frame."""

import numpy as np
from scipy import ndimage as nd
from scipy.io import wavfile
from takes import END, OUT, TITLE, check, sequence

# isort: split

import mix


def location():
    # Keep the headroom of the final file independent of the other two films.
    mix.game = np.zeros((END * 800, 2))
    mix.design = np.zeros_like(mix.game)
    mix.N = len(mix.game)
    for take, stop in sequence():
        rate, wav = wavfile.read(OUT / "video" / f"{take.name}.wav", mmap=True)
        assert (
            rate == 48000
            and wav.dtype == np.int16
            and wav.shape == ((stop + take.handle) * 800, 2)
        )
        main = wav[take.first * 800 : stop * 800].astype(float) / 32768
        mix.add(
            mix.game,
            take.at,
            mix.filt(main, 46, "high"),
            take.db,
            attack=126,
            release=991,
        )
        if take.handle:
            # The left and right shots have their own perspective in the triptych.
            pan = -0.74 if take.name == "pulse" else 0.74
            panel = wav[stop * 800 :].astype(float) / 32768
            mix.add(
                mix.game,
                700,
                mix.filt(panel, 105, "high"),
                -25.5,
                pan,
                attack=2917,
                release=2100,
            )


def motion():
    for n, length, pan, rate in [
        (31, 28, -0.96, 1.15),
        (80, 15, 0.76, 0.84),
        (177, 24, 0.82, 1.28),
        (213, 17, -0.74, 0.75),
        (258, 25, -0.81, 1.19),
        (359, 23, 0.9, 1.24),
        (416, 24, -0.55, 0.73),
        (452, 45, 0.51, 1.42),
        (519, 15, 0.93, 1.25),
        (579, 18, -0.7, 0.97),
        (639, 17, 0.96, 0.83),
        (702, 17, -0.9, 1.5),
        (707, 14, 0.97, 0.93),
        (743, 23, -0.62, 0.65),
        (831, 26, 0.53, 0.91),
        (917, 33, -0.78, 0.74),
        (962, 17, 0.86, 1.31),
        (1040, 30, 0.95, 0.78),
        (1081, 24, -0.78, 1.28),
        (1159, 43, -0.3, 0.63),
        (1221, 22, -0.7, 1.21),
        (1319, 29, 0.86, 0.78),
        (1360, 25, -0.8, 0.95),
        (1459, 24, 0.64, 0.91),
        (1538, 23, -0.72, 1.24),
        (1598, 17, 0.88, 0.85),
        (1638, 26, -0.19, 0.61),
        (1654, 16, 0.78, 1.14),
    ]:
        mix.pass_by(n, length, -30 if length < 30 else -32, pan, rate)
    for name, f, gain, pan, speed in [
        ("incoming", 0, -33, -0.26, 1.17),
        ("grind", 4, -34, 0.36, 1.24),
        ("grapple", 78, -30, -0.6, 0.84),
        ("land", 203, -31, -0.57, 1.1),
        ("jump", 228, -30, -0.23, 1.27),
        ("updraft", 398, -32, -0.5, 0.92),
        ("bell", 426, -36, 0.56, 1.3),
        ("sidewinder-ready", 509, -31, -0.33, 1.16),
        ("void-ready", 574, -31, 0.4, 1.34),
        ("breacher-ready", 631, -31, -0.47, 1.27),
        ("crush", 719, -28, 0, 0.88),
        ("vacuum", 771, -27, -0.28, 0.87),
        ("implosion", 829, -27, 0.16, 0.94),
        ("grind", 916, -32, -0.66, 0.73),
        ("goliath", 916, -30, 0.53, 0.9),
        ("breaker", 1038, -28, 0.42, 0.88),
        ("seismic", 1079, -29, -0.23, 1.35),
        ("decree", 1158, -25, -0.2, 0.73),
        ("choir", 1177, -31, 0.23, 0.96),
        ("grapple", 1215, -28, -0.54, 0.9),
        ("vortex", 1315, -32, -0.29, 1.2),
        ("sweep", 1391, -30, 0.51, 0.94),
        ("grapple", 1454, -30, -0.43, 1.08),
        ("verdict", 1535, -34, 0.12, 0.86),
        ("starfall", 1597, -30, 0.33, 0.78),
        ("overslop", TITLE, -26, 0, 0.96),
        ("relay", TITLE + 17, -30, 0.07, 0.87),
    ]:
        mix.cue(name, f, gain, pan, speed)
    for i, frame in enumerate(
        [
            38,
            91,
            149,
            219,
            309,
            415,
            503,
            561,
            610,
            656,
            720,
            831,
            893,
            922,
            1004,
            1042,
            1115,
            1160,
            1266,
            1320,
            1391,
            1525,
            1600,
            1640,
        ]
    ):
        mix.weight(
            frame,
            -25 if frame in (38, 720, 831, 1160, 1640) else -31,
            [48, 56, 64][i % 3],
        )


def master():
    rate, music = wavfile.read(OUT / "voltage.wav")
    assert rate == 48000 and music.shape == mix.game.shape
    fx = mix.game + mix.design
    env = nd.uniform_filter1d(np.mean(fx**2, axis=1), 3321)
    duck = np.clip((np.sqrt(np.maximum(0, env)) - 0.061) * 1.7, 0, 0.29)
    y = mix.filt(music * (1 - duck[:, None]) + fx, 28, "high")
    mid = y.mean(axis=1)
    side = mix.filt((y[:, 0] - y[:, 1]) * 0.5, 119, "high")
    y = np.stack((mid + side, mid - side), axis=1)
    # Paired lookahead avoids skewing the stereo image on a loud hit.
    peak = nd.maximum_filter1d(abs(y).max(axis=1), 1465)
    y *= nd.uniform_filter1d(np.minimum(1, mix.db(-2) / np.maximum(0.001, peak)), 771)[
        :, None
    ]
    y[:360] *= np.linspace(0, 1, 360)[:, None]
    y[-5400:] *= np.linspace(1, 0, 5400)[:, None]
    for name, x in [
        ("score", music),
        ("replay", mix.game),
        ("accents", mix.design),
        ("master", y),
    ]:
        print(
            name,
            f"RMS {mix.level(x):.2f} dB  peak {20 * np.log10(abs(x).max()):.2f} dB  correlation {np.corrcoef(x.T)[0, 1]:.2f}",
        )
    assert np.isfinite(y).all() and abs(y).max() < 0.81 and np.corrcoef(y.T)[0, 1] > 0.2
    wavfile.write(OUT / "mix.wav", rate, y.astype(np.float32))


if __name__ == "__main__":
    check()
    location()
    motion()
    master()
