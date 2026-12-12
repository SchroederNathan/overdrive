# /// script
# requires-python = ">=3.11"
# dependencies = ["numpy==2.4.3", "scipy==1.18.1"]
# ///
"""Offline arcade effects. Run uv run sound/arsenal.py to rebuild the bank."""

import numpy as np
from scipy.signal import resample_poly

from synthesize import (
    TAU, RATE, band, bend, brush, clock, delay, env, layers, ring, room, save, take, thump,
)


def print_cue(name, dry, peak, rng, wet=.5):
    x = np.tanh(dry)
    x += wet * (room(clock(len(x) / RATE), rng, x) - x)
    save(name, resample_poly(x, 1, 4), peak, rate=12000)


def embers(t, rng):
    x = np.zeros_like(t)
    for _ in range(16):
        hz = rng.uniform(850, 3900)
        pop = bend(t, hz, hz * .61, .006) * env(t, rng.uniform(.001, .014))
        x += delay(pop * rng.uniform(.18, .65), rng.uniform(.01, .32))
    return x


def attacks():
    rng = np.random.default_rng(4508)
    t = clock(.36)
    # Short, bright double pulse. Leave space for the next beat at 13 ticks.
    laser = bend(t, 1630, 184, .016) * env(t, .034)
    chest = bend(t, 263, 96, .012) * env(t, .047)
    dry = layers(t, (0, .71, take("snap", 1.32)), (0, 1.4, chest), (0, .9, laser),
                 (.053, .31, laser), (.074, .56, take("catch", 1.28)))
    print_cue("sidewinder", dry, .56, rng)

    t = clock(.55)
    # A sharp flare followed by a turbulent plume, embers and a return click.
    flame = band(t, rng, 94, 1250) * env(t, .104, .019)
    flutter = band(t, rng, 12, 36)
    dry = (1.19 * bend(t, 476, 58, .016) * env(t, .066)
           + band(t, rng, 880, 4700) * env(t, .027)
           + flame * (.94 + .23 * flutter) + .64 * embers(t, rng)
           + layers(t, (.201, .68, take("latch", .89)), (.319, .71, thump(.69))))
    print_cue("wildfire", dry, .57, rng)

    t = clock(.45)
    # Two bands of air cross in pitch, with the bright edge at full extension.
    whoosh = band(t, rng, 200, 1570) * env(t, .038, .044)
    edge = ring(t, [(1319, .55), (2136, .43), (3275, .22), (4271, .13)], .115)
    swoop = bend(t, 1150, 64, .027) * env(t, .048, .03)
    dry = (2.6 * whoosh + swoop + delay(edge, .048)
           + delay(band(t, rng, 2300, 5200) * env(t, .018), .042)
           + delay(.59 * bend(t, 190, 1520, .033) * env(t, .037), .049))
    print_cue("fang", dry, .48, rng, .73)

    t = clock(.75)
    # Two displaced low impacts, followed by the counterweight at frames 15/23.
    body = bend(t, 250, 41, .021) * env(t, .124)
    burst = band(t, rng, 75, 880) * env(t, .049)
    rasp = band(t, rng, 620, 4050) * env(t, .016)
    dry = layers(t, (0, .86, rasp), (0, 1.3, burst), (0, 1.2, body),
                 (.073, .84, rasp), (.073, .92, burst), (.073, .93, body),
                 (.285, .69, take("latch", .55)), (.331, .68, take("catch", .48)),
                 (.485, .76, take("lock", .61)), (.508, .82, thump(.61)))
    print_cue("breacher", dry, .59, rng, .8)


def reloads():
    # Normalized pose numbers from art/arsenal_motion.py. Use the first tick
    # reaching each pose, just as State::animate does in the simulation.
    for slot, (name, duration, speed) in enumerate([
        ("arc", 92, 1.08), ("solar", 115, .73), ("void", 108, .81),
        ("sidewinder", 66, 1.36), ("wildfire", 83, .95), ("breacher", 126, .57),
    ]):
        rng = np.random.default_rng(410 + slot)
        parts = [[], [], []]

        def tick(frame):
            return ((frame - 1) * (duration - 1) + 102) // 103

        def play(frame, gain, audio):
            i = int(frame >= 49) + int(frame >= 81)
            offset = (tick(frame) - tick((1, 49, 81)[i])) / 60
            parts[i].append((offset, gain, audio))

        play(2, .10, brush(rng, .18, .32))
        play(7, .48, take("snap", speed, high=2900))
        play(49, .08, brush(rng, .21, .49))
        play(72, 1.52, thump(.78 * speed))
        play(72, 1.13, take("lock", speed))
        play(81, .07, brush(rng, .12, .22))

        t = clock(.42)
        if name == "arc":
            # Electric cell slides free, then winds up into a climbing fifth.
            play(20, .75, take("latch", 1.12))
            play(26, .93, take("catch", 1.05))
            play(26, .47, bend(t, 1180, 120, .044) * env(t, .079))
            play(58, .62, take("scuff", .72))
            play(60, .44, bend(t, 140, 900, .15) * env(t, .118, .06))
            play(84, .9, take("spring", .95))
            play(90, 1.05, take("snap", .9))
            play(91, .35, ring(t, [(587, 1.), (880, .64)], .064))
        elif name == "solar":
            # The orange wheel turns 405 degrees. Each spoke ticks past once.
            play(18, .75, take("catch", speed))
            play(25, 1.05, thump(speed))
            for i, frame in enumerate([30, 35, 40, 44, 48, 52, 56, 61, 67]):
                play(frame, .51, take("snap", .72 + .063 * i))
            play(50, .22, band(t, rng, 118, 1100) * env(t, .107, .071))
            play(72, .47, ring(t, [(220, 1.), (440, .62)], .097))
            play(84, .73, take("lock", .61))
            play(93, .96, take("catch", .69))
            play(93, .71, embers(t, rng))
        elif name == "void":
            # Crystal rotation. Mirror the pitch curves around the refill.
            play(19, .69, take("spring", .68))
            play(28, .82, take("catch", .72))
            play(29, .55, bend(t, 460, 71, .067) * env(t, .127))
            play(51, .32, band(t, rng, 480, 3380) * env(t, .094, .084))
            play(52, .41, bend(t, 78, 528, .121) * env(t, .26, .065))
            play(72, .64, ring(t, [(1175, .73), (1662, .46), (2349, .27)], .15))
            play(83, .63, take("snap", 1.17))
            play(92, .84, take("lock", .8))
            play(92, .34, bend(t, 796, 147, .027) * env(t, .054))
        elif name == "sidewinder":
            play(22, .82, take("spring", 1.27))
            play(26, .84, take("snap", 1.48))
            play(30, .57, take("rattle", 1.22))
            play(56, .64, take("scuff", 1.08))
            play(64, .48, take("catch", 1.35))
            play(84, .91, take("snap", 1.47))
            play(90, 1.2, take("lock", 1.11))
            for frame, hz in [(90, 880), (94, 1174)]:
                play(frame, .41, bend(t, hz * .73, hz, .006) * env(t, .026))
        elif name == "wildfire":
            # Twin strokes of the glowing guard. A pilot light catches on return.
            for start, tone in [(19, .96), (54, .86)]:
                play(start, .83, take("latch", tone))
                play(start + 3, .89, thump(tone))
                play(start + 6, .52, take("scuff", tone))
            play(44, 1., take("catch", .8))
            play(72, .66, embers(t, rng))
            play(85, .83, take("snap", .89))
            play(89, .37, band(t, rng, 190, 1470) * env(t, .082, .009))
            play(93, .87, take("lock", .86))
        else:
            play(18, .68, take("scuff", .51))
            play(27, .92, take("latch", .54))
            play(30, 1.05, thump(.61))
            play(35, .49, take("rattle", .54))
            play(52, .81, take("catch", .57))
            play(60, .9, take("catch", .49))
            play(67, .61, take("spring", .51))
            play(72, .69, bend(t, 202, 58, .019) * env(t, .066))
            play(82, .79, take("latch", .64))
            play(91, 1., take("lock", .55))
            play(91, .91, thump(.52))
            play(94, .64, take("rattle", .69))

        ends = [tick(49), tick(81), duration]
        for events, part, start, end, peak in zip(
            parts, ["out", "in", "ready"], [0] + ends, ends, [.39, .54, .43]
        ):
            span = clock((end - start) / 60)
            print_cue(f"{name}-{part}", layers(span, *events), peak, rng, .24)


def titans():
    rng = np.random.default_rng(574)
    t = clock(1.6)

    def horn(hz):
        phase = TAU * hz * (t + .022 * (1 - np.exp(-t / .084)))
        reed = sum(np.sin(i * phase + i * .42 * t) / i ** .86 for i in range(1, 14))
        return reed * env(t, .29, .049)

    # Both land at round_age 16. Goliath vents steam on the offbeat.
    quake = band(t, rng, 54, 560) * env(t, .118)
    bass = bend(t, 225, 41, .025) * env(t, .206)
    lift = band(t, rng, 480, 2900) * env(t, .16, .061)
    dry = layers(t, (0, 1.26, quake), (0, 1.2, bass), (0, .98, take("lock", .38)),
                 (.015, .87, horn(73.42)), (.2, .45, lift), (.4, .73, take("catch", .42)),
                 (.4, .83, horn(55)), (.4, .58, bass))
    print_cue("goliath", dry[:round(1.2 * RATE)], .4, rng, .95)

    # The larger breach spins up through a dissonant interval and breaks
    # into three sub-impacts on the score's 150 BPM grid.
    turbine = bend(t, 59, 262, .369) * env(t, .36, .115) * (1 + .62 * np.sin(87 * t))
    dry = layers(t, (0, 1.37, quake), (0, 1.39, bass), (0, .74, turbine),
                 (0, .85, horn(55)), (.011, .68, horn(77.78)), (.18, .4, lift),
                 (.3, .58, quake), (.4, .76, quake), (.4, .85, bass),
                 (.6, .44, take("latch", .42)), (.8, .74, bass), (.8, .68, horn(36.71)))
    print_cue("breaker", dry, .43, rng, 1.06)


if __name__ == "__main__":
    attacks()
    reloads()
    titans()
