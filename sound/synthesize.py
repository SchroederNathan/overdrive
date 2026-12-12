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


def save(name, x, peak, rate=RATE):
    if name != "ambient":
        fade = rate // 50
        x[-fade:] *= np.linspace(1, 0, fade)
    x *= peak / np.abs(x).max()
    with wave.open(str(BANK / f"{name}.wav"), "wb") as out:
        out.setparams((1, 2, rate, x.size, "NONE", "not compressed"))
        out.writeframes(np.rint(32767 * x).astype("<i2").tobytes())


def layers(t, *events):
    """Place short mono layers on one timeline. Offsets are in seconds."""
    x = np.zeros_like(t)
    for offset, gain, source in events:
        start = round(offset * RATE)
        count = min(x.size - start, source.size)
        x[start:start + count] += gain * source[:count]
    return x


def movement():
    rng = np.random.default_rng(826)
    # The same sole, with a toe-off, a heel strike and a heavier two-foot drop.
    t = clock(.235)
    heel = bend(t, 167, 75, .024) * env(t, .039)
    grit = band(t, rng, 500, 4550) * env(t, .036, .008)
    step = layers(t, (0, .66, thump(.75)), (.014, .37, heel),
                  (.016, .16, grit), (.032, .18, take("scuff", 1.12)))
    save("step", np.tanh(step), .155)
    t = clock(.39)
    coat = brush(rng, .23, .29)
    lift = band(t, rng, 210, 1110) * env(t, .068, .069)
    save("jump", layers(t, (0, .48, step), (.024, .12, coat), (.02, .53, lift),
                        (.026, .19, bend(t, 105, 290, .078) * env(t, .088, .02))), .23)
    body = bend(t, 158, 51, .021) * env(t, .087, .004)
    dry = layers(t, (0, .78, step), (.022, .85, thump(.55)), (.041, .35, step),
                 (.012, .69, body), (.06, .23, take("rattle", 1.06)))
    save("land", room(t, rng, np.tanh(dry)), .32)

    t = clock(.42)
    rush = band(t, rng, 180, 970) * env(t, .1, .036)
    swish = band(t, rng, 870, 4800) * env(t, .052, .024)
    dry = .65 * rush + .32 * swish + bend(t, 510, 59, .059) * env(t, .077, .027)
    save("dodge", room(t, rng, dry + layers(t, (0, .45, step))), .31)

    t = clock(.55)
    surge = band(t, rng, 225, 1530) * env(t, .091, .009)
    foam = band(t, rng, 2100, 11200) * env(t, .09, .025)
    ripples = surge + .41 * foam
    for _ in range(38):
        freq = rng.uniform(364, 2840)
        droplet = bend(t, freq, freq * 1.42, .01) * env(t, rng.uniform(.004, .025))
        ripples += delay(droplet * rng.uniform(.07, .30), rng.uniform(.015, .34))
    save("splash", np.tanh(ripples), .23)

    t = clock(.63)
    # Spring snap, spinning line, then a two-part magnetic catch.
    reel = bend(t, 1840, 285, .108) * env(t, .14, .027)
    hiss = band(t, rng, 760, 3800) * env(t, .095, .025)
    line = layers(t, (0, .67, take("spring", 1.38)), (.006, .67, thump(.94)),
                  (.016, .45, reel), (.019, .29, hiss), (.165, 1, take("lock", .9)),
                  (.172, .62, thump(.67)), (.19, .39, take("rattle", .87)))
    save("grapple", room(t, rng, line), .37)
    t = clock(.73)
    grit = brush(rng, .71, .61)
    skid = band(t, rng, 180, 1070) * env(t, .22, .014)
    scrape = layers(t, (0, .61, step), (.027, .30, take("scuff", .49)),
                    (.044, .32, skid), (0, .14, grit))
    save("slide", np.tanh(scrape), .22)


def signal(t, notes, sustain):
    """The relays, reward tones and ending share the same D pentatonic chimes."""
    def bell(hz):
        return ring(t, [(hz, .62), (hz * 2, .19), (hz * 3.01, .12),
                        (hz * 4.97, .065)], sustain)
    return sum(delay(bell(hz), at) for at, hz in notes)


def objectives():
    rng = np.random.default_rng(190)
    t = clock(.72)
    unlock = layers(t, (0, .73, take("lock", .81)), (.025, .61, thump(.59)),
                    (.077, .51, take("catch", 1.11)), (.15, .22, take("spring", 1.45)))
    twinkle = signal(t, [(.123, 880), (.193, 1174.66), (.254, 1760)], .13)
    save("loot", room(t, rng, unlock + .53 * twinkle), .31)

    t = clock(.92)
    chord = signal(t, [(0, 293.66), (.074, 440), (.148, 587.33),
                       (.222, 880), (.296, 1174.66), (.296, 293.66)], .17)
    save("level", room(t, rng, chord), .32)
    pulse = bend(t, 119, 146.83, .035) * env(t, .25, .015)
    gate = signal(t, [(0, 220), (0, 293.66), (.184, 293.66), (.184, 440)], .22)
    save("relay", room(t, rng, gate + pulse), .36)

    t = clock(.55)
    hum = bend(t, 94, 440, .06) * env(t, .11, .03)
    arms = layers(t, (0, .81, take("latch", 1.08)), (.017, .61, thump(.88)),
                  (.078, .29, hum), (.153, .61, take("snap", .76)))
    save("deploy", room(t, rng, arms), .31)

    t = clock(2.28)
    finale = signal(t, [(0, 293.66), (.13, 440), (.26, 523.25), (.39, 587.33),
                        (.70, 880), (.87, 1046.5), (1.04, 1174.66),
                        (1.04, 880), (1.04, 587.33), (1.04, 440)], .37)
    bass = sum(delay(bend(t, 179, 73.42, .036) * env(t, .28, .004), i)
               for i in [0, .39, 1.04])
    save("win", room(t, rng, np.tanh(finale + .71 * bass)), .40)


def machines():
    rng = np.random.default_rng(991)
    t = clock(.81)
    slam = band(t, rng, 84, 780) * env(t, .093)
    shatter = band(t, rng, 1650, 9200) * env(t, .024)
    boom = bend(t, 245, 46, .019) * env(t, .137)
    smash = np.tanh(.86 * slam + .57 * shatter + .98 * boom)
    pieces = layers(t, (.031, .37, take("catch", .68)), (.103, .29, take("rattle", .61)),
                    (.247, .21, take("snap", .82)), (.432, .11, take("snap", 1.18)))
    save("break", room(t, rng, delay(smash, .029) + pieces), .40)

    t = clock(.42)
    grit = band(t, rng, 250, 3050) * env(t, .036)
    warning = bend(t, 318, 101, .075) * env(t, .14)
    chip = ring(t, [(1174, .29), (1244, .29), (2498, .18)], .074)
    save("hurt", np.tanh(.39 * grit + .61 * warning + chip), .26)

    t = clock(.31)
    alarm = bend(t, 712, 312, .026) * env(t, .046)
    zap = band(t, rng, 540, 5000) * env(t, .016)
    save("enemy", room(t, rng, .41 * zap + alarm + .52 * delay(alarm, .049)), .19)

    # Unique synthetic timbres survive the short attack and a rapid repeat.
    t = clock(.43)
    snap = band(t, rng, 2400, 11500) * env(t, .007)
    arc = bend(t, 2960, 280, .014) * env(t, .038)
    crackle = band(t, rng, 520, 2900) * env(t, .028) * np.abs(arc)
    dry = np.tanh(.63 * snap + arc + .79 * crackle + .46 * delay(arc, .028))
    save("arc", room(t, rng, dry), .55)

    t = clock(.48)
    flame = band(t, rng, 140, 2350) * env(t, .055)
    kick = bend(t, 225, 68, .017) * env(t, .062)
    heat = bend(t, 540, 1580, .04) * env(t, .051, .022)
    dry = np.tanh(.77 * flame + 1.18 * kick + .35 * heat)
    save("solar", room(t, rng, dry), .56)

    t = clock(.56)
    air = band(t, rng, 285, 5120) * env(t, .018)
    drop = bend(t, 820, 46, .021) * env(t, .094)
    chorus = bend(t, 921, 53, .018) * env(t, .14)
    dry = np.tanh(.54 * air + .81 * drop + .42 * chorus)
    save("void", room(t, rng, dry), .55)


def hollow_gate():
    """Score the seal, doors and king on the one-based cross_gate timeline."""
    rng = np.random.default_rng(3014)
    t = clock(350 / 60)
    cues = []

    def at(frame, gain, sound):
        cues.append(((frame - 1) / 60, gain, sound))

    def horn(hz, decay):
        # A slow brass swell with detuned upper partials and a falling lip bend.
        u = clock(2)
        phase = TAU * hz * (u - .011 * np.exp(-u / .093))
        phase += .13 * np.sin(TAU * 4.5 * u) + .08 * band(u, rng, 2, 13)
        voice = sum(np.sin(i * phase + rng.uniform(-1, 1) * u) / i ** .85
                    for i in range(1, 15))
        release = np.clip((2 - u) / .15, 0, 1)
        return np.tanh(voice) * env(u, decay, .062) * release

    def strike(frame, gain, pitch):
        u = clock(1.2)
        metal = ring(u, [(pitch * n, a) for n, a in
                         [(1, .64), (2.76, .34), (4.18, .29), (7.1, .14)]], .29)
        sub = bend(u, 142, 36, .038) * env(u, .265)
        shock = band(u, rng, 78, 1040) * env(u, .045)
        at(frame, gain, metal + 1.2 * sub + .61 * shock)
        at(frame, gain * 1.6, take("lock", pitch / 510))
        at(frame + 2, gain, take("rattle", pitch / 345))

    def rails(first, last, gain):
        # Acceleration drives both the chain and the pitch of the bowed metal.
        u = clock((last - first) / 60)
        speed = np.sin(np.pi * u / u[-1])
        hz = 66 + 51 * speed + 5 * band(u, rng, 2, 10)
        phase = TAU * np.cumsum(hz) / RATE
        growl = np.sin(phase) + .47 * np.sin(phase * 2.61) + .14 * np.sin(phase * 7.36)
        grit = band(u, rng, 50, 450) + .36 * band(u, rng, 1000, 3800)
        at(first, gain, speed ** .4 * (growl + .77 * grit))
        for tooth in np.linspace(-.96, .96, 17):
            frame = first + (last - first) * np.arccos(-tooth) / np.pi
            at(frame, 2 * gain, take("catch", rng.uniform(.28, .44)))

    # Suction into the blackout. A distant warning answers the camera cut.
    breath = clock(.35)
    at(1, .34, (band(breath, rng, 63, 720) * env(breath, .12, .01))[::-1])
    at(22, .93, horn(73.42, .55))
    at(27, .57, horn(109.5, .51))
    at(22, .83, bend(t, 96, 34, .11) * env(t, .54, .013))
    at(61, .62, take("latch", .27))
    strike(77, .56, 203)
    strike(94, .82, 141)
    rails(103, 222, .32)
    at(132, .74, horn(77.78, .60))
    strike(221, .43, 172)

    # Leave a breath between the open stop and the king's descending chord.
    strike(242, .81, 110)
    for frame, hz, gain in [(242, 36.71, 1.2), (243, 72.8, .95),
                            (245, 109.7, .76), (249, 155.56, .45)]:
        at(frame, gain, horn(hz, .83))
    rails(290, 340, .24)
    strike(340, 1.14, 123)

    dry = np.tanh(.69 * layers(t, *cues))
    court = room(t, rng, dry) + .19 * delay(dry, .147) + .11 * delay(dry, .223)
    court[-960:] *= np.linspace(1, 0, 960)
    # This long, low-register cue only needs a 6 kHz bandwidth. Taper the
    # spectrum before decimating so the metal transients cannot alias.
    hz = np.fft.rfftfreq(t.size, 1 / RATE)
    tone = np.interp(hz, [0, 24, 4650, 6000], [0, 1, 1, 0])
    reduced = np.fft.irfft(np.fft.rfft(court) * tone)[::4]
    reduced[:120] *= np.linspace(0, 1, 120)
    save("gate", reduced, .58, RATE // 4)


def powers():
    """Time the glove release and gravity crescendo to the saved cast clocks."""
    rng = np.random.default_rng(5701)

    def print_cue(name, t, dry, peak):
        # Keep a little headroom for hits coincident with an explosion.
        mix = room(t, rng, np.tanh(dry))
        hz = np.fft.rfftfreq(t.size, 1 / RATE)
        tone = np.interp(hz, [0, 30, 4750, 6000], [0, 1, 1, 0])
        pcm = np.fft.irfft(np.fft.rfft(mix) * tone)[::4]
        pcm[:20] *= np.linspace(0, 1, 20)
        save(name, pcm, peak, RATE // 4)

    t = clock(.61)
    release = 14 / 60
    wind = band(t, rng, 280, 2000) * np.exp(-((t - release) / .076) ** 2)
    coil = bend(t, 106, 1190, .23) * np.clip(1 - t / release, 0, 1) ** .6
    flick = env(t, .043) * (bend(t, 1270, 135, .026) + .73 * band(t, rng, 690, 4300))
    print_cue("cast", t, .38 * (wind + coil) + delay(flick, release), .26)

    # The field draws inward for 72 frames. Resolve to silence just before
    # the implosion, which also plays independently on a second blast.
    t = clock(1.2)
    u = t / 1.2
    swell = np.sin(np.pi * u ** 3) ** .65
    swirl = band(t, rng, 85, 940) * (.63 + .37 * np.sin(TAU * (3 * t + 5 * t ** 2)))
    glide = sum(np.sin(TAU * h * (t + .33 * t ** 3)) for h in (65, 98, 132))
    print_cue("vortex", t, .25 * glide * (.3 + swell) + .58 * swirl * swell, .24)
    t = clock(.84)
    sink = bend(t, 420, 44, .046) * env(t, .26)
    glass = ring(t, [(440, .53), (659, .24), (1321, .21), (2637, .15)], .18)
    snap = band(t, rng, 360, 4000) * env(t, .041)
    print_cue("implosion", t, .75 * snap + sink + delay(glass, .04), .44)

    t = clock(1.35)
    boom = bend(t, 187, 49, .026) * env(t, .23)
    roar = (band(t, rng, 50, 330) + .53 * band(t, rng, 250, 1800)) * env(t, .32)
    fire = band(t, rng, 650, 4300)
    embers = sum(np.exp(-((t - k) / .0024) ** 2) for k in rng.uniform(.02, 1.15, 43))
    flare = fire * (env(t, .033) + .49 * embers * env(t, .51))
    print_cue("eruption", t, boom + roar + flare + .5 * delay(roar, .12), .46)

    t = clock(.95)
    bolt = band(t, rng, 1150, 4350) * env(t, .012)
    peal = band(t, rng, 46, 400) * env(t, .19, .023)
    crackle = sum(delay((bolt + bend(t, f, 216, .006) * env(t, .025))
                        * (.89 - .095 * i), i / 20)
                  for i, f in enumerate((2113, 1319, 1760, 3136, 2349, 2637)))
    print_cue("thunder", t, 1.1 * crackle + .61 * peal + .35 * delay(peal, .22), .41)


if __name__ == "__main__":
    save("shot", shot(), .66)
    save("hit", hit(), .24)
    save("out", foley("out"), .45)
    save("in", foley("in"), .54)
    save("ready", foley("ready"), .44)
    save("ambient", ambient(), .067)
    movement()
    objectives()
    machines()
    hollow_gate()
    powers()
