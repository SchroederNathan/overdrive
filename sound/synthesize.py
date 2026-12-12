# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.4.3"]
# ///
"""Rebuild the mono game audio with `uv run sound/synthesize.py`."""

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


def brush(rng, seconds, grit):
    """Layer fabric folds and fine, intermittent friction under the hand motion."""
    t = clock(seconds)
    u = t / seconds
    folds = np.interp(u, np.linspace(0, 1, 13), rng.uniform(.45, 1, 13))
    cloth = band(t, rng, 135, 750) + .53 * band(t, rng, 780, 2950)
    grain = np.abs(band(t, rng, 35, 210))
    rub = grain * (band(t, rng, 460, 1850) + .68 * band(t, rng, 2200, 8300))
    return np.sin(np.pi * u) ** 1.6 * folds * (cloth + grit * rub)


def take(name, speed, *, low=86, high=9600):
    """Pitch a trimmed recording and set its tone at the new playback speed."""
    with wave.open(str(BANK / "foley" / f"{name}.wav")) as source:
        assert source.getparams()[:3] == (1, 2, RATE)
        x = np.frombuffer(source.readframes(source.getnframes()), "<i2") / 32768
    # Change duration by padding or cropping the spectrum, then taper the
    # edges so the ends of the filtered recording meet silence cleanly.
    size = round(x.size / speed)
    hz = np.arange(x.size // 2 + 1) * RATE / size
    tone = (1 - np.exp(-(hz / low) ** 4)) * np.exp(-(hz / high) ** 4)
    pitched = np.fft.irfft(np.fft.rfft(x) * tone, n=size)
    pitched[:96] *= np.linspace(0, 1, 96)
    pitched[-960:] *= np.linspace(1, 0, 960)
    return pitched / np.abs(pitched).max()


def thump(speed):
    # Fade the low layer before the plastic bounces in the recording.
    x = take("thump", speed, high=1700)[:round(RATE * .1)]
    return x * np.cos(np.linspace(0, np.pi / 2, x.size)) ** 2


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
        # The latch has two natural accents 85 ms apart. Stretch them to
        # seven frames so the rattle trails the first click as the hand drops.
        layer(2, .066, brush(rng, .235, .27))
        layer(6, .22, take("snap", .72, high=2800))
        layer(18, .31, thump(1.17))
        layer(20.45, 1.31, take("latch", .73))
        layer(25.65, .78, take("snap", .86))
        layer(26, .91, thump(.91))
        layer(26.1, .44, take("scuff", .61))
        layer(26.75, .32, take("rattle", 1.20, low=580))
        layer(33, .06, brush(rng, .19, .26))
    elif event == "in":
        # A rising scrape leads to the heavy downbeat at frame 72.
        layer(49, .061, brush(rng, .23, .4))
        layer(57.6, .49, take("spring", .93, high=6600))
        layer(58, .29, take("rattle", 1.13, low=360))
        layer(58.4, .64, take("scuff", .51))
        layer(68.95, 1.48, take("catch", .77))
        layer(71.25, 1.07, take("lock", .68))
        layer(72, 1.36, thump(.60))
    else:
        # A bright double snap, a breath, then a lower, heavier clack.
        layer(81, .084, brush(rng, .127, .28))
        layer(84.55, .89, take("spring", .69))
        layer(85.4, .60, thump(1.23))
        layer(93.24, 1.26, take("lock", .94))
        layer(93.43, 1.15, take("snap", .61))
        layer(94, 1.02, thump(.71))

    dry = np.tanh(mix)
    return .79 * dry + .21 * room(t, rng, dry)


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
    save("out", foley("out"), .45)
    save("in", foley("in"), .54)
    save("ready", foley("ready"), .44)
    save("ambient", ambient(), .067)
