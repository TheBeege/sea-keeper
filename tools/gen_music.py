#!/usr/bin/env python3
"""Build the game's music: slow, sparse pieces on the same synthesized ancient Greek
instruments as the sound cues (tools/gen_audio.py), in the same Pythagorean tuning, so
music and cues never fight.

Usage:
  python3 tools/gen_music.py [assets/audio/music] [name-prefix ...]   the game's tracks
  python3 tools/gen_music.py --preview OUT_DIR                        style comparison clips
Needs numpy and ffmpeg (with libvorbis) on PATH. Everything is synthesized here: no
downloads, no samples, MIT like the rest of the repository.

How it is written (game music for a slow god game):
- Lots of space. Each piece is a few minutes long and the game leaves a long quiet gap
  after it, so the sea and its creatures get room and the music never wears out.
- Every biome has its own harmonia (the ancient Greek modes all use the same white-note
  set, so the cues stay in tune with every one of them): open ocean Hypodorian (A), kelp
  Hypophrygian (G), reef Hypolydian (F), vents Dorian (E), seeps Phrygian (D), polar seas
  Lydian (C), whale fall Hypodorian low and slow.
- Sustained harmony uses open fifths and fourths, which are pure in Pythagorean tuning;
  thirds (wide and bright in this tuning) only appear in plucked and moving lines.
- Trouble (species dying out, a god meddling) gets its own pieces in the unstable
  Mixolydian (B, with its diminished fifth), lower and with a heartbeat drum.
"""
import os, sys

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
import numpy as np  # noqa: E402
from gen_audio import (SR, band, env, hz, kymbala, krotala, loud, lyre, place,  # noqa: E402
                       reverb, stereo, syrinx, t, tympanon, tuned_bubble, write, bubbles)

LETTERS = "CDEFGAB"


def note(idx):
    """Diatonic index (octave * 7 + letter) to a note name such as 'A3'."""
    return f"{LETTERS[idx % 7]}{idx // 7}"


def idx_of(name):
    return int(name[1:]) * 7 + LETTERS.index(name[0])


# ---------------------------------------------------------------- instruments

def hydraulis(f, dur, amp=1.0, seed=0, ranks=(1.0, 0.35, 0.12)):
    """The water organ of Ctesibius: flue pipes fed by air held at steady pressure by water.
    Soft, round partials, a breathy chiff as a pipe speaks, and a slow wobble from the
    water in the wind chest. ranks = levels of the 8', 4' and 2 2/3' stops."""
    if isinstance(f, str):
        f = hz(f)
    tt = t(dur)
    r = np.random.default_rng(seed)
    wob = 1 + 0.05 * np.sin(2 * np.pi * (3.7 + r.uniform(-0.3, 0.3)) * tt + r.uniform(0, 6))
    drift = 1 + 0.0015 * np.sin(2 * np.pi * 0.21 * tt + r.uniform(0, 6))
    ph = 2 * np.pi * np.cumsum(f * drift) / SR
    pipe = np.sin(ph) + 0.4 * np.sin(2 * ph) + 0.18 * np.sin(3 * ph) + 0.07 * np.sin(4 * ph)
    y = ranks[0] * pipe
    if ranks[1]:
        y = y + ranks[1] * (np.sin(2 * ph + 0.3) + 0.25 * np.sin(4 * ph))
    if ranks[2]:
        y = y + ranks[2] * np.sin(3 * ph + 0.7)
    wind = band(r.standard_normal(len(tt)), f * 1.5, f * 6) * 0.05
    chiff = band(r.standard_normal(len(tt)), f * 2, f * 10) * np.exp(-tt / 0.05) * 0.25
    return amp * (y * wob + wind + chiff) * env(len(tt), min(0.35, dur / 3), min(0.8, dur / 3))


def aulos(f, dur, amp=1.0, seed=0, vib=1.0, breath=0.06):
    """The aulos: a double-reed pipe, nasal and buzzy. Rich harmonics shaped by a formant
    near 1.2 kHz, a lip scoop up into each note, and vibrato that grows as it is held."""
    if isinstance(f, str):
        f = hz(f)
    tt = t(dur)
    r = np.random.default_rng(seed)
    scoop = 1 - 0.025 * np.exp(-tt / 0.05)
    v = 1 + vib * 0.006 * np.sin(2 * np.pi * 5.3 * tt) * np.clip((tt - 0.25) / 0.5, 0, 1)
    ph = 2 * np.pi * np.cumsum(f * scoop * v) / SR
    y = np.zeros(len(tt))
    for k in range(1, 30):
        fk = f * k
        if fk > 7000:
            break
        formant = 1 + 1.6 * np.exp(-((np.log2(fk / 1200)) ** 2) / 0.35)
        y += np.sin(k * ph) * formant / k ** 1.1
    y = np.tanh(1.4 * y / 3) * 0.9
    noise = band(r.standard_normal(len(tt)), 900, 4500) * breath
    return amp * (y + noise) * env(len(tt), 0.06, min(0.25, dur / 3))


def pad(f, dur, amp=1.0, seed=0, bright=0.4):
    """A soft, slowly breathing chorus of detuned voices (the 'water' option's bed)."""
    if isinstance(f, str):
        f = hz(f)
    tt = t(dur)
    r = np.random.default_rng(seed)
    y = np.zeros(len(tt))
    for d in (-0.004, 0.0, 0.0045):
        ph = 2 * np.pi * f * (1 + d) * tt + r.uniform(0, 6)
        for k in range(1, 9):
            y += np.sin(k * ph) * (bright ** (k - 1))
    swell = 0.8 + 0.2 * np.sin(2 * np.pi * 0.11 * tt + r.uniform(0, 6))
    return amp * y / 3 * swell * env(len(tt), min(2.0, dur / 3), min(2.5, dur / 2))


def sub(f, dur, amp=1.0):
    """A deep sine swell for the sea floor."""
    if isinstance(f, str):
        f = hz(f)
    tt = t(dur)
    return amp * np.sin(2 * np.pi * f * tt) * np.sin(np.pi * np.clip(tt / dur, 0, 1)) ** 2


_LYRE = {}


def pluck(n, dur=2.5, bright=0.55, seed=0, harmonic=False):
    """A cached lyre note, cut to `dur`. harmonic = touched at the midpoint: a glassy octave."""
    key = (n, bright, seed % 3, harmonic)
    if key not in _LYRE:
        if harmonic:
            x = lyre(hz(n) / 2, 3.0, 0.994, 0.9, pluck_pos=0.5, seed=900 + seed % 3)
            x = band(x, hz(n) * 0.7, None)
        else:
            x = lyre(n, 3.0, 0.9965, bright, seed=700 + seed % 3)
        _LYRE[key] = x
    x = _LYRE[key][: int(SR * dur)].copy()
    return x * env(len(x), 0.0, min(0.4, dur / 3))


# ---------------------------------------------------------------- composition

class Score:
    """Events on a beat grid, rendered to stereo."""

    def __init__(self, bpm, beats):
        self.beat = 60.0 / bpm
        self.sec = beats * self.beat + 6.0
        self.ev = []

    def add(self, at_beat, sig, pan=0.5, gain=1.0):
        self.ev.append((max(0.0, at_beat * self.beat), sig * gain, pan))

    def render(self):
        out = np.zeros((int(SR * self.sec), 2))
        for at, sig, pan in self.ev:
            place(out[:, 0], sig * np.sqrt(1 - pan), at)
            place(out[:, 1], sig * np.sqrt(pan), at)
        return out


def hall(y, sec=3.5, wet=0.35, bright=3500, seed=3):
    """A big dark space: the deep sea as a temple."""
    m = (y[:, 0] + y[:, 1]) / 2
    tail = reverb(m, sec, 1.0, seed=seed, bright=bright)[: len(y)]
    return y * (1 - wet * 0.5) + tail * wet


def chord_roots(final, rng, count, tension=False):
    """Roots (diatonic offsets from the final) for each chord. Never a root whose fifth is
    the diminished one (B-F) unless the piece is meant to be uneasy."""
    if tension:
        pool = [[0, 1, 0, 6], [0, 0, 1, 0], [0, 5, 1, 0], [0, 6, 5, 1]]
    else:
        pool = [[0, 6, 3, 0], [0, 3, 6, 0], [0, 5, 3, 0], [0, 3, 5, 6], [0, 2, 3, 0], [0, 6, 5, 3]]
    roots = []
    while len(roots) < count:
        for d in pool[rng.integers(len(pool))]:
            if not tension and LETTERS[(final + d) % 7] == "B":
                d = 0
            roots.append(d)
    return roots[:count]


METER = {3: [[1, 1, 1], [2, 1], [1.5, 0.5, 1], [3], [1, 2], [0.5, 0.5, 1, 1]],
         4: [[2, 2], [4], [1, 1, 2], [3, 1], [1.5, 0.5, 2], [1, 3]],
         5: [[1.5, 1.5, 2], [3, 2], [1, 1, 1, 2], [1.5, 1.5, 1, 1], [3, 1, 1]]}


def melody(rng, final_idx, roots, bar, bars, lo=0, hi=9):
    """Phrases built the way folk tunes are: a two-bar motif, an answer that echoes its
    rhythm a step away, then a varied repeat that comes home to the final. Returns
    (start_beat, length_beats, diatonic_index) for each note; bars of rest in between."""
    notes = []
    b = 0
    pos = final_idx + int(rng.integers(2, 5))
    while b + 4 <= bars:
        motif = [METER[bar][rng.integers(len(METER[bar]))] for _ in range(2)]
        steps = []
        for rhythm in motif:
            for _ in rhythm:
                s = int(rng.choice([-2, -1, -1, 1, 1, 2, 3, -3, 0], p=[.1, .2, .1, .2, .15, .1, .05, .05, .05]))
                steps.append(s)
        for rep, shift in enumerate([0, int(rng.choice([-1, 1, 2]))]):
            p = pos + shift
            i = 0
            for k, rhythm in enumerate(motif):
                beat = (b + rep * 2 + k) * bar
                root = final_idx + roots[min(b + rep * 2 + k, len(roots) - 1)]
                for j, dur in enumerate(rhythm):
                    p = int(np.clip(p + steps[i], final_idx + lo, final_idx + hi))
                    if j == 0:  # strong beat: land on a chord tone
                        tones = [root + o for o in (-7, -5, -3, 0, 2, 4, 7, 9)]
                        p = min(tones, key=lambda q: abs(q - p) + (0.5 if q < final_idx + lo else 0))
                    last = rep == 1 and k == 1 and j == len(rhythm) - 1
                    if last:  # the answer comes home
                        p = min([final_idx, final_idx + 4, final_idx + 7], key=lambda q: abs(q - p))
                    notes.append((beat, dur, p))
                    beat += dur
                    i += 1
        pos = p
        b += 4
        b += int(rng.choice([0, 2, 4], p=[0.3, 0.45, 0.25]))  # breathe between phrases
    return notes


def arrangement(bars):
    """Which parts play in each bar: an intro of harmony alone, the tune, a thinner middle,
    the tune again, and a long fade on the drone."""
    a = max(4, bars // 6)
    plan = []
    for i in range(bars):
        if i < a:
            plan.append("intro")
        elif i < a + (bars - 2 * a) // 2:
            plan.append("tune")
        elif i < a + (bars - 2 * a) // 2 + a:
            plan.append("middle")
        elif i < bars - a // 2:
            plan.append("tune")
        else:
            plan.append("outro")
    return plan


def runs(plan, parts):
    """(first bar, bar count) of each stretch of the plan whose part is in `parts`."""
    out, start = [], None
    for i, p in enumerate(plan + ["end"]):
        if p in parts and start is None:
            start = i
        elif p not in parts and start is not None:
            out.append((start, i - start))
            start = None
    return out


def tune_over(rng, plan, parts, f_idx, roots, bar, lo, hi):
    """A melody for each stretch of the plan where the tune plays, phrased from its start."""
    notes = []
    for start, count in runs(plan, parts):
        for beat, dur, n in melody(rng, f_idx, roots[start:] or roots[-1:], bar, count, lo, hi):
            notes.append((beat + start * bar, dur, n))
    return notes


def drone(n, dur, amp, seed):
    """The aulos's drone pipe, softened: low-passed so it supports and never honks."""
    return band(aulos(n, dur, amp, seed=seed, vib=0.2, breath=0.02), None, 900)


# ---------------------------------------------------------------- the three styles

def style_lyre(final, seed, bars, tension=False, low=False):
    """A: Lyre and aulos. The lyre ripples through each chord, the aulos sings the tune over
    its own drone pipe, finger cymbals mark the big moments."""
    rng = np.random.default_rng(seed)
    bpm, bar = (60 if low else 66), 3
    if tension:
        bpm = 76
    sc = Score(bpm, bars * bar)
    oct_ = 3 if not low else 2
    f_idx = oct_ * 7 + LETTERS.index(final)
    roots = [r for r in chord_roots(LETTERS.index(final), rng, (bars + 1) // 2, tension) for _ in (0, 1)]
    plan = arrangement(bars)
    # Drone pipe: final (and its fifth once the tune starts), held right through.
    sc.add(0, drone(note(f_idx), bars * bar * sc.beat + 3, 0.09, 1), 0.45)
    if tension:
        sc.add(bar * 2, drone(note(f_idx + 1), (bars - 3) * bar * sc.beat, 0.05, 2), 0.6)
    else:
        sc.add(bar * len([p for p in plan if p == "intro"]),
               drone(note(f_idx + 4), (bars - 6) * bar * sc.beat, 0.04, 2), 0.6)
    for i in range(bars):
        root = f_idx + roots[i]
        part = plan[i]
        if part == "outro" and i > bars - 2:
            continue
        if tension:
            pattern = [root, root + 1, root, root + 4, root + 1, root]
        else:
            third = root + 2 if rng.random() < 0.5 else root + 1 + 0 * 0
            pattern = [root, root + 4, root + 7, third + 7, root + 7, root + 4]
        if part in ("middle",):
            pattern = pattern[:1] + pattern[2:3] + pattern[4:5]
        if i == 0 or roots[i] != roots[i - 1]:  # a low string marks each new chord
            sc.add(i * bar, pluck(note(root - 7), 2.8, 0.4, seed=i), 0.45, 0.5)
        step = bar / len(pattern)
        for j, n in enumerate(pattern):
            vel = 0.55 if j == 0 else 0.35
            if part in ("intro", "outro"):
                vel *= 0.7
            sc.add(i * bar + j * step + rng.uniform(0, 0.02), pluck(note(n), 2.4, 0.5, seed=j), 0.3 + 0.07 * j, vel)
        if i % 8 == 0 and part != "intro" and not tension:
            sc.add(i * bar, kymbala(2600, 1.4, seed=i) * 0.12, 0.7)
        if tension and i % 1 == 0:
            sc.add(i * bar, tympanon(58, 1.2, seed=i) * 0.5, 0.5)
            sc.add(i * bar + 0.75, tympanon(58, 1.0, seed=i + 1) * 0.3, 0.5)
    for beat, dur, n in tune_over(rng, plan, ("tune",), f_idx + 7, roots, bar, -3, 7):
        sc.add(beat, band(aulos(note(n), dur * sc.beat * 1.05, 0.33, seed=n), None, 3500), 0.55)
    return hall(sc.render(), 3.0, 0.3)


def style_organ(final, seed, bars, tension=False, low=False):
    """B: Hydraulis. The water organ breathes slow open chords; glassy lyre harmonics drift
    down like marine snow; a deep swell under everything. No drums."""
    rng = np.random.default_rng(seed)
    bpm, bar = (46 if low else 52), 4
    if tension:
        bpm = 58
    sc = Score(bpm, bars * bar)
    f_idx = (3 if not low else 2) * 7 + LETTERS.index(final)
    roots = chord_roots(LETTERS.index(final), rng, (bars + 1) // 2, tension)
    plan = arrangement(bars)
    for c, d in enumerate(roots):
        i = c * 2
        if i >= bars:
            break
        root = f_idx + d
        dur = 2 * bar * sc.beat + 1.2
        if tension:
            voicing = [root - 7, root, root + 1, root + 4]
        else:
            voicing = [root - 7, root, root + 4, root + (8 if rng.random() < 0.5 else 3) ]
        for k, n in enumerate(voicing):
            g = [0.22, 0.2, 0.15, 0.1][k] * (0.75 if plan[i] in ("intro", "outro") else 1)
            sc.add(i * bar - 0.3, hydraulis(note(n), dur, seed=c * 4 + k, ranks=(1, 0.3 if k else 0, 0.1)), 0.25 + 0.17 * k, g)
        if c % 2 == 0:
            sc.add(i * bar, sub(hz(note(f_idx - 7)) / 2, 4 * bar * sc.beat, 0.35), 0.5)
    pairs = [r for r in roots for _ in (0, 1)]
    for beat, dur, n in tune_over(rng, plan, ("tune", "middle"), f_idx + 14, pairs, bar, -4, 6):
        if plan[int(beat // bar)] == "middle" and rng.random() < 0.5:
            continue
        sc.add(beat, pluck(note(n), 2.8, harmonic=True, seed=n), rng.uniform(0.2, 0.8), 0.45)
        # an echo, like a reflection off the water's surface
        sc.add(beat + 0.75, pluck(note(n), 2.0, harmonic=True, seed=n + 1), rng.uniform(0.2, 0.8), 0.15)
        if rng.random() < 0.25:
            sc.add(beat + 0.02, tuned_bubble(note(n), 0.14, amp=0.05), rng.uniform(0.2, 0.8))
    if tension:
        for i in range(0, bars, 1):
            sc.add(i * bar, tympanon(52, 1.4, seed=i) * 0.45, 0.5)
            sc.add(i * bar + 0.7, tympanon(52, 1.2, seed=i + 7) * 0.25, 0.5)
    y = sc.render()
    y += bubbles(sc.sec, int(sc.sec * 0.6), 0.6, 1.6, start=2, rise=0.12, seed=seed) * 0.02
    return hall(y, 4.5, 0.45, bright=3000)


def style_drum(final, seed, bars, tension=False, low=False):
    """C: Tide drum. A frame drum walks a slow 5/4 (3 + 2, like a swell and its wash), the lyre
    turns a riff over it, and Pan's pipes carry the tune above an aulos drone."""
    rng = np.random.default_rng(seed)
    bpm, bar = (70 if low else 76), 5
    if tension:
        bpm = 88
    sc = Score(bpm, bars * bar)
    f_idx = (3 if not low else 2) * 7 + LETTERS.index(final)
    roots = [r for r in chord_roots(LETTERS.index(final), rng, (bars + 1) // 2, tension) for _ in (0, 1)]
    plan = arrangement(bars)
    sc.add(0, drone(note(f_idx), bars * bar * sc.beat + 2, 0.08, 5), 0.5)
    for i in range(bars):
        part = plan[i]
        root = f_idx + roots[i]
        drum = [(0, 66, 0.55), (3, 80, 0.35)] if part != "intro" else [(0, 66, 0.4)]
        if tension:
            drum = [(0, 60, 0.6), (0.6, 60, 0.35), (3, 60, 0.5), (3.6, 60, 0.3), (4.5, 90, 0.2)]
        elif part == "tune":
            drum += [(1.5, 95, 0.15), (4.5, 95, 0.12)]
        for at, f0, g in drum:
            sc.add(i * bar + at, tympanon(f0, 1.0, seed=i * 5 + int(at * 2)) * g, 0.5 + rng.uniform(-0.05, 0.05))
        if part == "tune" and not tension:
            sc.add(i * bar + 2, krotala(2, 0.03, seed=i) * 0.08, 0.7)
        if part != "outro" or i < bars - 1:
            riff = [0, 4, 7, 4, 2, 4] if not tension else [0, 1, 0, 4, 1, 0]
            times = [0, 1, 1.5, 3, 3.5, 4]
            for j, (n, at) in enumerate(zip(riff, times)):
                if part == "intro" and j % 2:
                    continue
                sc.add(i * bar + at, pluck(note(root + n), 1.6, 0.45, seed=j), 0.35, 0.3 if j else 0.42)
    for beat, dur, n in tune_over(rng, plan, ("tune",), f_idx + 14, roots, bar, -5, 5):
        sc.add(beat, syrinx(note(n), dur * sc.beat * 0.95, breath=0.2, seed=n), 0.6, 0.3)
    return hall(sc.render(), 2.5, 0.25)


def style_mix(final, seed, bars, tension=False, low=False):
    """The soundtrack: the water organ's slow open chords underneath, the lyre rippling
    lightly through them, and the aulos carrying the tune on top. Calm pieces have no drums.
    Trouble pieces swap the 3/4 for the tide drum's uneasy 5/4 under organ clusters."""
    rng = np.random.default_rng(seed)
    bar = 5 if tension else 3
    bpm = 80 if tension else (52 if low else 58)
    sc = Score(bpm, bars * bar)
    f_idx = (3 if not low else 2) * 7 + LETTERS.index(final)
    roots = [r for r in chord_roots(LETTERS.index(final), rng, (bars + 1) // 2, tension) for _ in (0, 1)]
    plan = arrangement(bars)
    # Organ bed, one chord every two bars.
    for i in range(0, bars, 2):
        root = f_idx + roots[i]
        dur = 2 * bar * sc.beat + 1.2
        if tension:
            voicing = [root - 7, root, root + 1, root + 4]
        else:
            voicing = [root - 7, root, root + 4, root + (8 if rng.random() < 0.5 else 3)]
        quiet = 0.7 if plan[i] in ("intro", "outro") else 1.0
        for k, n in enumerate(voicing):
            g = [0.09, 0.15, 0.11, 0.07][k] * quiet
            sc.add(i * bar - 0.3, hydraulis(note(n), dur, seed=seed + i * 4 + k, ranks=(1, 0.25 if k else 0, 0.08)),
                   0.25 + 0.17 * k, g)
        if i % 4 == 0:
            sc.add(i * bar, sub(hz(note(f_idx - 7)) / 2, 4 * bar * sc.beat, 0.15), 0.5)
    for i in range(bars):
        part = plan[i]
        root = f_idx + roots[i]
        if part == "outro" and i > bars - 2:
            continue
        if tension:
            riff, times = [0, 1, 0, 4, 1, 0], [0, 1, 1.5, 3, 3.5, 4]
            for j, (n, at) in enumerate(zip(riff, times)):
                sc.add(i * bar + at, pluck(note(root + n), 1.6, 0.45, seed=j), 0.35, 0.3 if j else 0.4)
            for at, f0, g in [(0, 60, 0.6), (0.6, 60, 0.35), (3, 60, 0.5), (3.6, 60, 0.3), (4.5, 90, 0.2)]:
                sc.add(i * bar + at, tympanon(f0, 1.0, seed=i * 5 + int(at * 2)) * g, 0.5 + rng.uniform(-0.05, 0.05))
            continue
        # The lyre: a light ripple, fuller while the tune plays.
        third = root + 2
        pattern = [root, root + 4, root + 7, third + 7, root + 7, root + 4]
        if part != "tune":
            pattern = [root, None, root + 7, None, root + 4, None]
        step = bar / len(pattern)
        for j, n in enumerate(pattern):
            if n is None:
                continue
            vel = (0.4 if j == 0 else 0.25) * (0.7 if part in ("intro", "outro") else 1)
            sc.add(i * bar + j * step + rng.uniform(0, 0.02), pluck(note(n), 2.4, 0.5, seed=j), 0.3 + 0.07 * j, vel)
        if i % 8 == 0 and part == "tune":
            sc.add(i * bar, kymbala(2600, 1.4, seed=i) * 0.08, 0.7)
    if tension:
        sc.add(bar, drone(note(f_idx), (bars - 1) * bar * sc.beat, 0.06, 2), 0.5)
    else:
        for beat, dur, n in tune_over(rng, plan, ("tune",), f_idx + 7, roots, bar, -3, 7):
            sc.add(beat, band(aulos(note(n), dur * sc.beat * 1.05, 0.3, seed=n), None, 3500), 0.55)
        # Glassy harmonics drift down through the quiet middle, like marine snow.
        for beat, dur, n in tune_over(rng, plan, ("middle",), f_idx + 14, roots, bar, -4, 6):
            if rng.random() < 0.6:
                sc.add(beat, pluck(note(n), 2.8, harmonic=True, seed=n), rng.uniform(0.2, 0.8), 0.4)
                sc.add(beat + 0.75, pluck(note(n), 2.0, harmonic=True, seed=n + 1), rng.uniform(0.2, 0.8), 0.12)
    y = sc.render()
    y += bubbles(sc.sec, int(sc.sec * 0.4), 0.6, 1.6, start=2, rise=0.12, seed=seed) * 0.015
    y = hall(y, 4.0, 0.4, bright=3200)
    return np.stack([band(y[:, 0], 45, None), band(y[:, 1], 45, None)], axis=1)


STYLES = {"lyre": style_lyre, "organ": style_organ, "drum": style_drum, "mix": style_mix}

# Loudness (LUFS): under the cues (-24 to -14) and over the ambient bed (-33).
TARGET = -27


def finish(y, fade_in=3.0, fade_out=6.0):
    y = loud(stereo(y), TARGET)
    return y * env(len(y), fade_in, fade_out)[:, None]


def preview(out):
    os.makedirs(out, exist_ok=True)
    only = sys.argv[3:]
    for name, fn in STYLES.items():
        if only and name not in only:
            continue
        bars = {"lyre": 34, "organ": 18, "drum": 16, "mix": 30}[name]
        y = finish(fn("A", 11, bars))
        write(os.path.join(out, f"{name}_calm.ogg"), y)
        print(f"wrote {name}_calm {len(y) / SR:.1f} s")
        tb = {"lyre": 14, "organ": 8, "drum": 7, "mix": 8}[name]
        y = finish(fn("B", 12, tb, tension=True), 1.5, 4.0)
        write(os.path.join(out, f"{name}_trouble.ogg"), y)
        print(f"wrote {name}_trouble {len(y) / SR:.1f} s")


# The game's pieces: (file, harmonia final, seed, bars, trouble, low). audio/music.rs picks
# by file name: title, <biome>_<n> and trouble_<n>.
TRACKS = [("title", "D", 101, 40, False, False)]
for _biome, _final, _low, _base in [("ocean", "A", False, 200), ("kelp", "G", False, 210),
                                    ("reef", "F", False, 220), ("vents", "E", False, 230),
                                    ("seeps", "D", False, 240), ("whalefall", "A", True, 250),
                                    ("polar", "C", False, 260)]:
    for _n in (1, 2):
        TRACKS.append((f"{_biome}_{_n}", _final, _base + _n, 36, False, _low))
TRACKS += [("trouble_1", "B", 301, 16, True, False), ("trouble_2", "B", 302, 16, True, True)]


def write_music(path, y):
    """Like gen_audio.write, at a lower bitrate: soft music needs fewer bits than cues."""
    import subprocess, tempfile, wave
    with tempfile.NamedTemporaryFile(suffix=".wav", delete=False) as f:
        tmp = f.name
    with wave.open(tmp, "wb") as w:
        w.setnchannels(2)
        w.setsampwidth(2)
        w.setframerate(SR)
        w.writeframes((np.clip(y, -1, 1) * 32767).astype("<i2").tobytes())
    subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", tmp, "-fflags", "+bitexact", "-c:a", "libvorbis",
                    "-q:a", "1", path], check=True)
    os.remove(tmp)


def build(out):
    os.makedirs(out, exist_ok=True)
    only = sys.argv[2:]
    for name, final, seed, bars, trouble, low in TRACKS:
        if only and not any(name.startswith(o) for o in only):
            continue
        y = style_mix(final, seed, bars, tension=trouble, low=low)
        y = finish(y, 1.5 if trouble else 3.0, 4.0 if trouble else 8.0)
        write_music(os.path.join(out, name + ".ogg"), y)
        print(f"wrote {name:12s} {len(y) / SR:6.1f} s")


if __name__ == "__main__":
    if len(sys.argv) > 2 and sys.argv[1] == "--preview":
        preview(sys.argv[2])
    else:
        build(sys.argv[1] if len(sys.argv) > 1 else "assets/audio/music")
