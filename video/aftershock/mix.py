# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy", "scipy"]
# ///
"""Mix the synchronized game recordings with Aftershock and the device moves."""

from pathlib import Path

import numpy as np
from scipy import ndimage, signal
from scipy.io import wavfile
from timeline import END, HOLD, RATE, SAMPLES, TITLE, capture, check, shots, touch

OUT = capture.OUT
N = END * SAMPLES
rng = np.random.default_rng(531)
game = np.zeros((N, 2))
design = np.zeros_like(game)


def db(x):
    return 10 ** (x / 20)


def level(x):
    return 10 * np.log10(max(1e-14, np.mean(x * x)))


def adjust(x, target):
    return x * db(target - level(x))


def filt(x, cut, kind="band"):
    return signal.sosfilt(signal.butter(2, cut, kind, fs=RATE, output="sos"), x, axis=0)


def add(track, frame, x, loudness, pan=0.0, attack=80, release=1200):
    start = round(frame * SAMPLES)
    if x.ndim == 1:
        x = np.column_stack([x, x])
    n = min(len(x), N - start)
    assert start >= 0 and n > attack + release and np.max(abs(x)) > 0
    env = np.interp(np.arange(n), [0, attack, n - 1 - release, n - 1], [0, 1, 1, 0])
    y = adjust(x, loudness)[:n] * np.sqrt([1 - pan, 1 + pan])
    track[start : start + n] += y * env[:, None]


def cue(name, frame, gain, pan=0.0, speed=1.0):
    rate, y = wavfile.read(Path("sound") / f"{name}.wav")
    assert y.dtype == np.int16
    y = signal.resample_poly(y.astype(float) / 32768, RATE, round(rate * speed), axis=0)
    add(design, frame, y, gain, pan)


def production():
    for cut, stop in shots():
        if cut.name in touch.TAKES:
            audio = np.fromfile(touch.OUT / cut.name / "sound.f32", dtype="<f4").reshape(-1, 2)
            tick = cut.first - touch.TAKES[cut.name][-2]
        else:
            rate, audio = wavfile.read(capture.VIDEO / f"{cut.name}.wav", mmap=True)
            assert rate == RATE and audio.dtype == np.int16
            # Desktop recordings include the whole lead-in to this take.
            tick = cut.first
        n = (stop - cut.at) * SAMPLES
        y = audio[tick * SAMPLES : tick * SAMPLES + n].astype(float)
        assert y.shape == (n, 2)
        if audio.dtype == np.int16:
            y /= 32768
        y = filt(y, 45, "high")
        # Tilt the on-screen devices toward the midrange until the lens is
        # through the glass. Open up the low end as we land in the game.
        if cut.name in ("rush", "sunset"):
            u = np.clip(np.arange(n)[..., None] / n * 2.7 - 1.69, 0, 1)
            y = y * u + filt(y, (185, 8700)) * (1 - u)
        if cut.name == "finale":
            y *= np.interp(np.arange(n) / SAMPLES, [0, 24, 32, 41], [0.79, 0.88, 0.35, 0])[:, None]
        add(game, cut.at, y, cut.level, attack=256, release=633)


def pass_by(frame, length, volume, pan, pitch):
    """A pitched servo in the center and the rush of air past each ear."""
    n = round(length * SAMPLES)
    t = np.linspace(-1, 1, n)
    d = np.tanh(4.1 * t)
    theta = 2 * np.pi * np.cumsum((132 - 54 * d) * pitch) / RATE
    center = (
        adjust(filt(rng.normal(size=n), (110, 530)), 0) + 0.57 * np.sin(theta) + 0.18 * np.sin(3.01 * theta)
    )
    air = adjust(filt(rng.normal(size=(n, 2)), (685, 4890)), -3.7)
    body = adjust(filt(rng.normal(size=(n, 2)), (244, 1602)), -2.6)
    env = np.exp(-(abs(t * 3.52) ** 1.45))[:, None]
    sound = (center[:, None] + body + air * env) * env * np.sqrt(1 + pan * d[:, None] * [-0.86, 0.86])
    add(design, frame - length * 0.5, sound, volume)


def weight(frame, gain, pitch=51.0):
    t = np.arange(24000) / RATE
    phase = 2 * np.pi * np.cumsum(pitch + 141 * np.exp(-t * 40)) / RATE
    low = np.sin(phase) + 0.19 * np.sin(phase * 2.04)
    grit = adjust(filt(rng.normal(size=len(t)), (97, 773)), -9.0)
    sound = (low + grit * np.exp(-13 * t)) * np.exp(-8.6 * t) * (1 - np.exp(-t * 894))
    add(design, frame, sound, gain, attack=33)


def effects():
    # Soft air above the basin, then a pair of passes across the desk.
    air = filt(rng.normal(size=(165 * SAMPLES, 2)), (142, 1530))
    add(design, 0, air, -37, attack=4200, release=45000)
    for move in [
        (33, 39, -34, -0.63, 0.81),
        (86, 46, -30, 0.65, 0.63),
        (180, 35, -26, 1.0, 1.14),
        (267, 30, -29, -0.39, 1.09),
        (305, 22, -30, -0.84, 1.3),
        (359, 35, -26, -0.93, 0.85),
        (427, 26, -30, 0.81, 1.09),
        (477, 36, -29, 0.47, 0.67),
        (561, 21, -31, -0.64, 1.39),
        (629, 20, -27, 0.83, 1.26),
        (675, 15, -30, 0.86, 1.68),
        (720, 16, -30, -0.93, 1.41),
        (751, 22, -33, -0.72, 1.45),
        (781, 32, -26, -0.96, 0.85),
        (899, 26, -28, 0.89, 0.75),
        (965, 22, -29, -0.38, 0.72),
        (1034, 22, -30, 0.71, 0.92),
        (1084, 27, -28, 0.92, 1.67),
        (1092, 18, -29, -1.0, 1.33),
        (1166, 22, -31, -0.36, 0.97),
        (1256, 29, -31, 0.17, 0.59),
        (1327, 19, -28, 0.72, 1.03),
        (1371, 22, -31, -0.85, 1.27),
        (1441, 27, -29, -0.67, 0.82),
        (1493, 34, -29, 0.95, 1.11),
        (1531, 25, -30, -0.61, 0.97),
        (1576, 23, -30, 0.71, 0.78),
        (1620, 17, -31, -0.46, 1.24),
        (1660, 24, -30, -0.78, 0.79),
        (1728, 26, -30, 0.94, 1.22),
        (1746, 23, -32, -0.76, 1.64),
    ]:
        pass_by(*move)
    # Equipment changes, two boss entrances and the gate latch.
    cue("wildfire-ready", 625, -31, 0.23, 1.21)
    cue("sidewinder-ready", 672, -26, 0.19, 1.08)
    cue("breacher-ready", 715, -27, 0.26, 1.11)
    cue("goliath", 899, -29, -0.19, 0.86)
    cue("breaker", 1034, -29, 0.23, 0.93)
    cue("pistons", 1170, -31, -0.12, 0.73)
    cue("decree", 1265, -30, 0, 0.78)
    cue("grapple", 1344, -29, -0.42, 0.91)
    cue("sweep", 1488, -31, 0.24, 0.95)
    cue("choir", 1570, -31, 0.0, 1.26)
    for beat in [
        (89, -31, 49),
        (181, -30, 62),
        (270, -30, 49),
        (480, -31, 55),
        (664, -29, 58),
        (761, -27, 57),
        (859, -28, 49),
        (955, -26, 48),
        (969, -29, 67),
        (1090, -28, 61),
        (1170, -28, 49),
        (1203, -29, 54),
        (1278, -27, 49),
        (1370, -30, 73),
        (1490, -30, 66),
        (1710, -26, 47),
    ]:
        weight(*beat)
    # Suck the sound into the violet vortex and leave the last eight frames
    # clear for the impact pause. The final stamp uses the same cue as a combo.
    n = (HOLD - 1660) * SAMPLES
    t = np.linspace(0, 1, n)
    phase = np.cumsum(2 * np.pi * (112 + 699 * t**2.1) / RATE)
    sound = np.sin(phase) + 0.33 * np.sin(phase * 2.01) + 0.12 * np.sin(phase * 3.027)
    add(design, 1660, sound * t**1.5, -32, attack=1920, release=2800)
    cue("overslop", TITLE, -28, 0, 0.85)


def master(destination=OUT / "mix.wav"):
    rate, music = wavfile.read(OUT / "aftershock.wav")
    assert rate == RATE and music.shape == game.shape and music.dtype == np.float32
    # Duck the music during louder hits.
    sfx = game + design
    rms = np.sqrt(np.maximum(0, ndimage.uniform_filter1d((sfx * sfx).mean(axis=1), size=4320)))
    duck = np.clip((rms - 0.052) * 1.25, 0, 0.194)
    y = music * (1.0 - duck[:, None]) + sfx
    mid = y.mean(axis=1)
    side = filt((y[:, 0] - y[:, 1]) * 0.5, 110, "high")
    y = filt(np.column_stack([mid + side, mid - side]), 28, "high")
    y *= db(0.15)
    # Shared lookahead retains the stereo position of moving objects.
    bound = ndimage.maximum_filter1d(np.max(abs(y), axis=1), size=1291)
    gain = ndimage.uniform_filter1d(np.minimum(1.0, db(-1.95) / np.maximum(0.001, bound)), size=731)
    y *= gain[:, None]
    y[-2400:] *= np.linspace(1, 0, 2400)[:, None]
    y[:460] *= np.linspace(0, 1, 460)[:, None]
    assert np.all(np.isfinite(y)) and np.max(abs(y)) < 0.84
    for name, stem in (("score", music), ("game", game), ("design", design), ("mix", y)):
        print(name, "dB RMS", round(level(stem), 2), "correlation", round(np.corrcoef(stem.T)[0, 1], 3))
    print("Maximum gain reduction", round(-20 * np.log10(gain.min()), 2), "dB")
    wavfile.write(destination, RATE, y.astype(np.float32))


if __name__ == "__main__":
    check()
    production()
    effects()
    master()
