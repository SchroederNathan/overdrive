# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.4.3"]
# ///
"""Rebuild the original mono game audio with `uv run sound/synthesize.py`."""

import wave
from pathlib import Path

import numpy as np

RATE = 48_000
TAU = np.pi * 2
BANK = Path(__file__).parent


def clock(seconds):
    return np.arange(round(seconds * RATE)) / RATE


def band(t, rng, low, high):
    """A periodic noise band with smooth skirts, scaled to unit RMS."""
    f = np.fft.rfftfreq(t.size, 1 / RATE)
    shape = (1 - np.exp(-(f / low) ** 4)) * np.exp(-(f / high) ** 4)
    x = np.fft.irfft(np.fft.rfft(rng.standard_normal(t.size)) * shape, n=t.size)
    return x / x.std()


def env(t, decay, attack=0.0005):
    return (1 - np.exp(-t / attack)) * np.exp(-t / decay)


def bend(t, start, end, speed):
    # Integrate the exponential pitch envelope so phase stays continuous.
    return np.sin(TAU * (end * t + (start - end) * speed * (1 - np.exp(-t / speed))))


def delay(x, seconds):
    offset = round(seconds * RATE)
    return np.pad(x[:x.size - offset], (offset, 0))


def ring(t, notes, decay):
    return sum(gain * np.sin(TAU * hz * t) * env(t, decay / (1 + hz / 4800))
               for hz, gain in notes)


def room(t, rng, dry):
    # A few wall reflections, then a diffuse, high-frequency damped tail.
    early = sum(level * delay(dry, lag)
                for lag, level in [(0.029, .14), (0.043, -.09), (0.072, .06), (0.106, .035)])
    tail = band(t, rng, 200, 2400) * env(t, .073, .015)
    wet = np.fft.irfft(np.fft.rfft(dry, t.size * 2) * np.fft.rfft(tail, t.size * 2))
    wet = wet[:t.size]
    wet *= .43 * np.linalg.norm(dry) / np.linalg.norm(wet)
    return dry + early + wet


def shot():
    rng = np.random.default_rng(145)
    t = clock(.48)
    snap = band(t, rng, 2400, 10400) * env(t, .0041, .00008)
    crack = band(t, rng, 600, 5700) * env(t, .013)
    thud = band(t, rng, 130, 1250) * env(t, .023)
    kick = bend(t, 295, 73, .006) * env(t, .025)
    zap = bend(t, 1800, 305, .008) * env(t, .012)
    tick = ring(t, [(905, .4), (2420, .28), (4540, .18), (7270, .1)], .025)
    dry = np.tanh(.88 * snap + .54 * crack + .74 * thud + 1.45 * kick + .42 * zap)
    dry += delay(tick, .002) + .42 * delay(tick, .048)
    return room(t, rng, dry)


def hit():
    rng = np.random.default_rng(244)
    t = clock(.42)
    ping = ring(t, [(1174.66, .76), (1760, .48), (2959.96, .24), (5220, .13)], .058)
    sparkle = ring(t, [(2349.32, .46), (3520, .25), (6210, .10)], .074)
    tap = band(t, rng, 3200, 7800) * env(t, .005)
    return delay(.27 * tap + ping + delay(sparkle, .030), .022)


def foley(event):
    rng = np.random.default_rng({"out": 57, "in": 91, "ready": 26}[event])
    t = clock(.48)
    bright = band(t, rng, 1800, 8600)
    soft = band(t, rng, 180, 1250)
    cloth = band(t, rng, 390, 3800) * env(t, .056, .031)
    knock = (soft + .34 * bright + bend(t, 455, 145, .003)) * env(t, .014)
    clink = ring(t, [(1310, .46), (3334, .51), (4240, .32), (7720, .18)], .035)
    click = bright * env(t, .004, .0001) + clink
    if event == "out":
        slide = bend(t, 920, 215, .048) * env(t, .045, .024)
        x = click + delay(.72 * knock, .014) + .66 * cloth
        x += delay(.24 * slide + .43 * cloth, .031) + delay(.52 * click, .124)
    elif event == "in":
        x = .58 * click + delay(1.32 * knock + .48 * clink, .007)
        x += delay(.63 * click, .041) + .48 * cloth + delay(.25 * knock, .072)
    else:
        zip_up = bend(t, 320, 1760, .060) * env(t, .046, .021)
        x = .63 * click + .66 * cloth + .22 * zip_up
        x += delay(click + .63 * knock, .088) + delay(.36 * clink, .107)
    return room(t, rng, np.tanh(x))


def ambient():
    rng = np.random.default_rng(4091)
    t = clock(12)
    # All modulation and tones complete a whole number of cycles in the loop.
    def osc(cycles):
        return np.sin(TAU * cycles * t / 12)

    wind = band(t, rng, 95, 610) * (.42 + .12 * osc(2) + .08 * osc(5))
    breeze = band(t, rng, 650, 3950) * (.10 + .031 * osc(3) + .036 * osc(1))
    motor = .49 * osc(712) + .27 * osc(1424) + .13 * osc(2848)
    vent = band(t, rng, 205, 238) * (.15 + .07 * osc(23))
    whine = .045 * osc(5973) * (.6 + .4 * osc(3)) + .019 * osc(11943)
    loop = wind + breeze + (.89 + .11 * osc(19)) * motor + vent + whine
    return np.roll(loop, -np.argmin(abs(loop) + abs(np.roll(loop, 1))))


def save(name, x, peak):
    if name != "ambient":
        x[-960:] *= np.linspace(1, 0, 960)
    x *= peak / np.abs(x).max()
    with wave.open(str(BANK / f"{name}.wav"), "wb") as out:
        out.setparams((1, 2, RATE, x.size, "NONE", "not compressed"))
        out.writeframes(np.rint(32767 * x).astype("<i2").tobytes())


if __name__ == "__main__":
    save("shot", shot(), .66)
    save("hit", hit(), .24)
    save("out", foley("out"), .25)
    save("in", foley("in"), .34)
    save("ready", foley("ready"), .32)
    save("ambient", ambient(), .067)
