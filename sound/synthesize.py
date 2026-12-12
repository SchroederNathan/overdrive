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


def contact(rng, body, edge):
    """A short, damped impact. The surface crack dies before the hollow body."""
    t = clock(.16)
    attack = band(t, rng, 2100, 11500) * env(t, .0024, .00007)
    bite = band(t, rng, 760, 4900) * env(t, .006, .0002)
    thump = band(t, rng, body * .68, body * 3) * env(t, .011, .0006)
    # Unevenly spaced modes give each contact a different size and material.
    shell = ring(t, [(body, .84), (body * 1.57, .42), (body * 2.86, .28)], .021)
    modes = [(940, .28), (2210, .24), (3680, .20), (5840, .13), (8470, .07)]
    metal = ring(t, [(hz * rng.uniform(.92, 1.08), level) for hz, level in modes], .026)
    return .63 * thump + .85 * shell + edge * (attack + .65 * bite + metal)


def brush(rng, seconds, grit):
    """Layer fabric folds and fine, intermittent friction under the hand motion."""
    t = clock(seconds)
    u = t / seconds
    folds = np.interp(u, np.linspace(0, 1, 13), rng.uniform(.45, 1, 13))
    cloth = band(t, rng, 135, 750) + .53 * band(t, rng, 780, 2950)
    grain = np.abs(band(t, rng, 35, 210))
    rub = grain * (band(t, rng, 460, 1850) + .68 * band(t, rng, 2200, 8300))
    return np.sin(np.pi * u) ** 1.6 * folds * (cloth + grit * rub)


def scrape(rng, seconds):
    """Little catches excite a common surface as the sliding speed changes."""
    t = clock(seconds)
    grain = brush(rng, seconds, 1.1)
    # Irregular spacing keeps the motion from turning into a pitched buzz.
    clicks = np.zeros_like(t)
    offsets = np.cumsum(rng.uniform(.003, .015, round(seconds * 120)))
    indices = (offsets[offsets < seconds] * RATE).astype(int)
    clicks[indices] = rng.uniform(-1, 1, len(indices))
    response = ring(clock(.024), [(698, .54), (1910, .46), (4120, .31), (7630, .2)], .004)
    catches = np.convolve(clicks, response)[:t.size]
    return grain + 2.2 * catches * np.sin(np.pi * t / seconds)


def foley(event):
    # One-based animation frames. Match the three clip starts in audio::tick.
    first, length, seed = {"out": (1, 53, 57), "in": (49, 36, 91), "ready": (81, 24, 26)}[event]
    rng = np.random.default_rng(seed)
    t = clock(length / 60)
    mix = np.zeros_like(t)

    def layer(frame, gain, sound):
        start = round((frame - first) * RATE / 60)
        mix[start:start + sound.size] += gain * sound

    if event == "out":
        # Cloth follows the first reach. Let the release break into two
        # contacts and a rough slide instead of holding a pitched note.
        layer(2, .105, brush(rng, .265, .26))
        layer(6.5, .18, contact(rng, 346, .55))
        layer(18.8, .38, contact(rng, 184, .29))
        layer(23.9, .31, contact(rng, 511, 1.3))
        layer(26, .98, contact(rng, 215, 1.04))
        layer(26.6, .43, contact(rng, 382, 1.27))
        layer(26.4, .14, scrape(rng, .139))
        layer(33.4, .39, contact(rng, 528, .9))
        layer(32, .104, brush(rng, .23, .32))
    elif event == "in":
        # A lighter catch, a short scuff and a single low, firm accent at 72.
        layer(49, .097, brush(rng, .216, .42))
        layer(58.4, .33, contact(rng, 417, 1.23))
        layer(59.5, .21, contact(rng, 288, .63))
        layer(60, .105, scrape(rng, .192))
        layer(69, .215, contact(rng, 540, 1.1))
        layer(71.76, .46, contact(rng, 274, 1.51))
        layer(72, 1.17, contact(rng, 147, .86))
        layer(72.54, .52, contact(rng, 231, 1.17))
        layer(74.2, .23, contact(rng, 485, 1.21))
    else:
        # Keep the return soft enough to leave space for the next game cue.
        layer(81, .18, brush(rng, .235, .36))
        layer(85.5, .18, contact(rng, 402, .59))
        layer(94, .75, contact(rng, 196, .38))
        layer(94.9, .32, contact(rng, 367, .93))

    # Close perspective with only a hint of the range reflections.
    dry = np.tanh(mix)
    return .68 * dry + .32 * room(t, rng, dry)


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
    save("out", foley("out"), .34)
    save("in", foley("in"), .41)
    save("ready", foley("ready"), .235)
    save("ambient", ambient(), .067)
