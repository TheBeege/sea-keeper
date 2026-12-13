#!/usr/bin/env python3
"""Build the game's sounds: designed feedback cues, a quiet sea bed, and distant animal calls.

Usage: python3 tools/gen_audio.py [assets/audio] [name-prefix ...]
Needs numpy and ffmpeg (with libvorbis) on PATH.

Feedback cues are synthesized: a soft "shell marimba" in D major pentatonic and tuned
bubbles (bubbles ring at their Minnaert frequency and glide up as they leave the nozzle;
van den Doel 2005). Every file is normalized to a loudness target (TARGET below).

The animal calls and the reef crackle in the ambience are real hydrophone recordings from
NOAA's SanctSound project (public domain; see assets/audio/CREDITS.md). The script downloads
the short source clips from NOAA's public Google Cloud bucket into tools/.audio-cache/.
"""
import os, subprocess, sys, tempfile, urllib.request, wave
import numpy as np

SR = 44100
rng = np.random.default_rng(7)
HERE = os.path.dirname(os.path.abspath(__file__))
CACHE = os.path.join(HERE, ".audio-cache")
BUCKET = "https://storage.googleapis.com/noaa-passive-bioacoustic/sanctsound/products/sound_clips/"

# name -> path in the bucket. Every file used here is listed in assets/audio/CREDITS.md.
SOURCES = {
    "minke": "hi03/sanctsound_hi03_02_sound_clips/data/SanctSound_HI03_02_minkewhale_20191210T055810Z.wav",
    "humpback_whup": "mb01/sanctsound_mb01_05_sound_clips/data/SanctSound_MB01_05_humpbackwhale_20200423T054612Z.wav",
    "humpback_song": "hi03/sanctsound_hi03_01_sound_clips/data/SanctSound_HI03_01_humpbackwhalesong_20190130T144409Z.wav",
    "toadfish": "gr01/sanctsound_gr01_01_sound_clips/data/SanctSound_GR01_01_toadfish_20190327T080530Z.wav",
    "graywhale": "ci02/sanctsound_ci02_02_sound_clips/data/SanctSound_CI02_02_graywhale_20190425T012924Z_33dBgain.wav",
    "grouper": "fk01/sanctsound_fk01_01_sound_clips/data/SanctSound_FK01_01_blackgrouper_20190120T115740Z.wav",
    "shrimp": "fk02/sanctsound_fk02_03_sound_clips/data/SanctSound_FK02_03_snappingshrimp_20191103T014035Z.wav",
}


# ---------------------------------------------------------------- loading and writing

def fetch(name):
    os.makedirs(CACHE, exist_ok=True)
    path = os.path.join(CACHE, name + ".wav")
    if not os.path.exists(path):
        print("downloading", name)
        urllib.request.urlretrieve(BUCKET + SOURCES[name], path + ".part")
        os.replace(path + ".part", path)
    raw = subprocess.run(["ffmpeg", "-v", "error", "-i", path, "-ac", "1", "-ar", str(SR), "-f", "f32le", "-"],
                         capture_output=True, check=True).stdout
    return np.frombuffer(raw, np.float32).astype(np.float64)


def clip(x, start, end):
    return x[int(start * SR):int(end * SR)].copy()


def write(path, x):
    x = np.clip(x, -1, 1)
    stereo = np.stack([x, x], axis=1) if x.ndim == 1 else x
    with tempfile.NamedTemporaryFile(suffix=".wav", delete=False) as f:
        tmp = f.name
    with wave.open(tmp, "wb") as w:
        w.setnchannels(2)
        w.setsampwidth(2)
        w.setframerate(SR)
        w.writeframes((stereo * 32767).astype("<i2").tobytes())
    subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", tmp, "-c:a", "libvorbis", "-q:a", "4", path], check=True)
    os.remove(tmp)


# ---------------------------------------------------------------- DSP helpers

def t(sec):
    return np.arange(int(SR * sec)) / SR


def band(x, lo=None, hi=None, slope=0.25):
    """Zero-phase band-pass in the frequency domain, with soft (raised-cosine) edges."""
    n = len(x)
    f = np.fft.rfftfreq(n, 1 / SR)
    g = np.ones_like(f)
    if lo:
        g *= np.clip((np.log2(np.maximum(f, 1) / lo) / slope + 1) / 2, 0, 1)
    if hi:
        g *= np.clip((np.log2(hi / np.maximum(f, 1)) / slope + 1) / 2, 0, 1)
    return np.fft.irfft(np.fft.rfft(x) * g, n)


def stft(x, n=2048, hop=512):
    w = np.hanning(n)
    pad = np.concatenate([np.zeros(n), x, np.zeros(n)])
    frames = np.lib.stride_tricks.sliding_window_view(pad, n)[::hop] * w
    return np.fft.rfft(frames, axis=1), len(x)


def istft(X, length, n=2048, hop=512):
    w = np.hanning(n)
    frames = np.fft.irfft(X, n, axis=1) * w
    out = np.zeros(hop * (len(frames) - 1) + n)
    norm_ = np.zeros_like(out)
    for i, fr in enumerate(frames):
        out[i * hop:i * hop + n] += fr
        norm_[i * hop:i * hop + n] += w * w
    out /= np.maximum(norm_, 1e-6)
    return out[n:n + length]


def denoise(x, amount=2.0, floor=0.06, noise_from=None):
    """Spectral subtraction. The noise print is the per-bin median over the whole clip (calls
    are short, so the median is the hydrophone's background), or over `noise_from`."""
    X, n = stft(x)
    ref = stft(noise_from)[0] if noise_from is not None else X
    noise = np.median(np.abs(ref), axis=0)
    mag = np.abs(X)
    gain = np.clip(1 - amount * noise / np.maximum(mag, 1e-9), floor, 1)
    # Smooth the gain over time so the leftover hiss doesn't warble.
    k = np.ones(5) / 5
    gain = np.apply_along_axis(lambda g: np.convolve(g, k, "same"), 0, gain)
    return istft(X * gain, n)


def env(n, attack, release):
    e = np.ones(n)
    a, r = min(int(SR * attack), n), min(int(SR * release), n)
    if a:
        e[:a] = np.linspace(0, 1, a) ** 2
    if r:
        e[-r:] *= np.linspace(1, 0, r) ** 2
    return e


def fade(x, attack=0.01, release=0.08):
    return x * env(len(x), attack, release)


def norm(x, peak):
    return x / (np.max(np.abs(x)) + 1e-9) * peak


def saturate(x, drive):
    """Soft clipping adds harmonics, so a 100 Hz moan still reads on laptop speakers."""
    return np.tanh(drive * x) / np.tanh(drive)


def resample(x, ratio):
    """Play back `ratio` times faster (and higher)."""
    idx = np.arange(0, len(x) - 1, ratio)
    return np.interp(idx, np.arange(len(x)), x)


def place(dst, src, at):
    i = int(at * SR)
    end = min(len(dst), i + len(src))
    dst[i:end] += src[:end - i]
    return dst


def pad(x, sec):
    return np.concatenate([x, np.zeros(int(SR * sec))])


def reverb(x, sec=1.2, wet=0.25, seed=1, bright=3000):
    """Stereo reverb from two decaying noise impulse responses (one per ear)."""
    r = np.random.default_rng(seed)
    n = int(SR * sec)
    decay = np.exp(-np.arange(n) / SR * 6.9 / sec)
    out = []
    y = pad(x, sec)
    for _ in range(2):
        ir = band(r.standard_normal(n), 80, bright) * decay
        ir /= np.sqrt(np.sum(ir ** 2))
        L = len(y) + n
        wetsig = np.fft.irfft(np.fft.rfft(y, L) * np.fft.rfft(ir, L), L)[:len(y)]
        out.append(y * (1 - wet) + wetsig * wet * 1.5)
    return np.stack(out, axis=1)


def stereo(x):
    return np.stack([x, x], axis=1) if x.ndim == 1 else x


# ---------------------------------------------------------------- procedural layers

def bubble(radius_mm, dur=None, amp=1.0, rise=0.1):
    """One bubble: a damped sine at the Minnaert frequency (~3.26 kHz/mm of radius)
    whose pitch climbs as the bubble leaves the nozzle."""
    f0 = 3260.0 / radius_mm
    damp = 0.043 * f0 + 0.0014 * f0 ** 1.5
    dur = dur or min(0.25, 6 / damp)
    tt = t(dur)
    f = f0 * (1 + rise * damp * tt)
    phase = 2 * np.pi * np.cumsum(f) / SR
    return amp * np.sin(phase) * np.exp(-damp * tt) * env(len(tt), 0.0008, 0.01)


def bubbles(sec, count, r_lo, r_hi, start=0.0, spread=None, rise=0.1, seed=0):
    r = np.random.default_rng(seed)
    out = np.zeros((int(SR * sec), 2))
    spread = spread or sec - 0.3
    for _ in range(count):
        rad = np.exp(r.uniform(np.log(r_lo), np.log(r_hi)))
        b = bubble(rad, amp=r.uniform(0.3, 1.0), rise=rise * r.uniform(0.6, 1.4))
        pan = r.uniform(0.15, 0.85)
        at = start + r.uniform(0, spread)
        place(out[:, 0], b * (1 - pan), at)
        place(out[:, 1], b * pan, at)
    return out


def brown(n, seed):
    r = np.random.default_rng(seed)
    x = np.cumsum(r.standard_normal(n))
    return band(x - np.mean(x), 20, None)


# ---------------------------------------------------------------- the instrument
#
# Game-feedback rules this palette follows:
# - Every cue starts with a clear transient and is over in well under a second, except
#   the rare big ones (challenge met, seabed shake).
# - One family of sounds: a soft "shell marimba" in D major pentatonic plus tuned bubbles.
#   Good news rises and is consonant; bad news falls, is muffled and a little detuned.
# - Frequent cues (arrivals) are the quietest and plainest; rare ones are bigger.
# - Each cue has several variations, and the game also nudges their pitch, so nothing
#   repeats exactly.
# - Real recordings stay out of the feedback cues. They live in the ambience as distant,
#   occasional animal calls, where a hydrophone's character is a feature, not noise.

NOTE = {"D3": 146.83, "A3": 220.0, "D4": 293.66, "E4": 329.63, "F#4": 369.99, "A4": 440.0,
        "B4": 493.88, "C#5": 554.37, "D5": 587.33, "E5": 659.25, "F#5": 739.99, "G5": 783.99,
        "A5": 880.0, "B5": 987.77, "D6": 1174.66, "E6": 1318.51, "F#6": 1479.98, "A6": 1760.0}


def shell(note, dur=0.6, decay=0.22, bright=1.0, detune_cents=0.0, seed=0):
    """A soft mallet on a hollow shell: fundamental, the 4th and 10th partials that
    give a marimba its wood, a tiny downward pitch blip ('bloop') and a click of noise."""
    f = NOTE[note] if isinstance(note, str) else note
    f *= 2 ** (detune_cents / 1200)
    tt = t(dur)
    blip = 1 + 0.03 * np.exp(-tt / 0.012)
    ph = 2 * np.pi * np.cumsum(f * blip) / SR
    tone = (np.sin(ph) * np.exp(-tt / decay)
            + 0.30 * bright * np.sin(4 * ph) * np.exp(-tt / (decay / 4))
            + 0.08 * bright * np.sin(10 * ph) * np.exp(-tt / (decay / 10)))
    r = np.random.default_rng(seed)
    click = band(r.standard_normal(len(tt)), f * 2, min(f * 12, 15000)) * np.exp(-tt / 0.003) * 0.25 * bright
    return (tone + click) * env(len(tt), 0.002, 0.05)


def tuned_bubble(note, dur=0.18, rise=0.35, amp=1.0):
    """A bubble pinned to a scale note: rings at the note and glides up as it leaves."""
    f = NOTE[note] if isinstance(note, str) else note
    tt = t(dur)
    fr = f * (1 + rise * (1 - np.exp(-tt / 0.05)))
    ph = 2 * np.pi * np.cumsum(fr) / SR
    return amp * np.sin(ph) * np.exp(-tt / (dur / 4)) * env(len(tt), 0.003, 0.02)


def seq(events, sec):
    """events: (time, mono signal, pan 0..1). Returns stereo."""
    out = np.zeros((int(SR * sec), 2))
    for at, sig, pan in events:
        place(out[:, 0], sig * np.sqrt(1 - pan), at)
        place(out[:, 1], sig * np.sqrt(pan), at)
    return out


def room(y, sec=0.6, wet=0.12, bright=5000, seed=1):
    """A short, dark tail so cues sit 'in the water' without washing out."""
    m = (y[:, 0] + y[:, 1]) / 2
    tail = reverb(m, sec, 1.0, seed=seed, bright=bright)[: len(y)]
    return y * (1 - wet) + tail * wet


# ---------------------------------------------------------------- loudness

def lufs(y):
    """Integrated loudness via ffmpeg's EBU R128 meter (silence-padded for short cues)."""
    y = stereo(y)
    padded = np.concatenate([y, np.zeros((SR, 2))])
    with tempfile.NamedTemporaryFile(suffix=".wav", delete=False) as f:
        tmp = f.name
    with wave.open(tmp, "wb") as w:
        w.setnchannels(2)
        w.setsampwidth(2)
        w.setframerate(SR)
        w.writeframes((np.clip(padded, -1, 1) * 32767).astype("<i2").tobytes())
    out = subprocess.run(["ffmpeg", "-nostats", "-i", tmp, "-af", "ebur128=peak=true", "-f", "null", "-"],
                         capture_output=True, text=True).stderr
    os.remove(tmp)
    line = [l for l in out.splitlines() if l.strip().startswith("I:")][-1]
    return float(line.split()[1])


def loud(y, target, ceiling=0.89):
    """Scale to a loudness target (LUFS), never past the peak ceiling."""
    y = stereo(y)
    y = y / (np.max(np.abs(y)) + 1e-9) * 0.5
    gain = 10 ** ((target - lufs(y)) / 20)
    gain = min(gain, ceiling / (np.max(np.abs(y)) + 1e-9))
    return y * gain


# Loudness targets (LUFS). Frequent cues sit lowest; the ambience sits far under everything.
TARGET = {"arrived": -24, "settled": -21, "left": -24, "goal": -17, "rumble": -18, "swirl": -21,
          "sparkle": -21, "ambient": -33, "call": -26}


# ---------------------------------------------------------------- the cues

ARRIVED = [("A4", "D5"), ("F#4", "A4"), ("D5", "E5"), ("B4", "D5")]


def arrived(v):
    """A newcomer: two quick rising notes and a bubble. Plain and quiet; it plays a lot."""
    a, b = ARRIVED[v]
    ev = [(0.0, shell(a, 0.5, 0.16, 0.8, seed=v), 0.45),
          (0.075, shell(b, 0.6, 0.2, 0.8, seed=v + 9), 0.55),
          (0.09, tuned_bubble(b, 0.15, amp=0.35), 0.6)]
    return room(seq(ev, 0.75), 0.5, 0.1)


SETTLED = [("D5", "F#5", "A5"), ("A4", "D5", "F#5"), ("B4", "D5", "F#5"), ("F#4", "A4", "D5")]


def settled(v):
    """A species takes hold: a woody 'clack' (locking into place), a rising major arpeggio
    and two bubbles."""
    notes = SETTLED[v]
    tt = t(0.04)
    r = np.random.default_rng(100 + v)
    clack = (np.sin(2 * np.pi * 620 * tt) * 0.6 + band(r.standard_normal(len(tt)), 1200, 4000)) * np.exp(-tt / 0.008)
    ev = [(0.0, clack * 0.5, 0.5)]
    for i, n in enumerate(notes):
        ev.append((0.02 + i * 0.055, shell(n, 0.7, 0.26, 1.0, seed=v * 3 + i), 0.35 + 0.15 * i))
    ev += [(0.16, tuned_bubble(notes[-1], 0.16, amp=0.4), 0.7), (0.22, tuned_bubble(NOTE[notes[-1]] * 1.5, 0.12, amp=0.25), 0.3)]
    return room(seq(ev, 0.95), 0.6, 0.12)


LEFT = [("A4", "F#4"), ("F#4", "D4"), ("E4", "B4"), ("D5", "A4")]


def left(v):
    """A species gives up: two falling, muffled notes, the second a little flat, and a
    bubble that sinks instead of rising. Gentle, because it can happen often."""
    a, b = LEFT[v]
    if NOTE[b] > NOTE[a]:
        b = NOTE[b] / 2
    y = seq([(0.0, shell(a, 0.45, 0.14, 0.5, seed=v), 0.5),
             (0.12, shell(b, 0.6, 0.22, 0.4, detune_cents=-35, seed=v + 5), 0.5),
             (0.13, tuned_bubble(NOTE[a], 0.22, rise=-0.3, amp=0.3), 0.5)], 0.85)
    y = np.stack([band(y[:, 0], None, 1800), band(y[:, 1], None, 1800)], axis=1)
    return room(y, 0.5, 0.1)


def goal():
    """A challenge met: a rising arpeggio to the octave, a shimmering chord, a burst of
    tuned bubbles, and a humpback 'whup' from far below as the sea's own applause."""
    ev = []
    for i, n in enumerate(["D5", "F#5", "A5", "D6"]):
        ev.append((i * 0.08, shell(n, 1.2, 0.35, 1.0, seed=40 + i), 0.3 + 0.13 * i))
    for n, c in [("D5", 0), ("F#5", 7), ("A5", -6), ("D6", 4)]:
        ev.append((0.32, shell(n, 1.4, 0.55, 0.6, detune_cents=c, seed=50) * 0.45, 0.2 if c < 0 else 0.8))
    r = np.random.default_rng(60)
    for i, n in enumerate(["A5", "B5", "D6", "E6", "F#6", "A6", "D6", "E6"]):
        ev.append((0.34 + i * 0.045 + r.uniform(0, 0.02), tuned_bubble(n, 0.12, amp=0.25), r.uniform(0.15, 0.85)))
    y = seq(ev, 2.0)
    whup = denoise(band(clip(fetch("humpback_whup"), 0.8, 2.15), 200, 1500), amount=2.5)
    whup = fade(norm(whup, 1), 0.08, 0.4)
    place(y[:, 0], whup * 0.16, 0.25)
    place(y[:, 1], whup * 0.16, 0.25)
    return room(y, 1.0, 0.16)


def rumble(v):
    """The seabed shakes: a punchy thump that drops in pitch, a growl with harmonics so
    small speakers hear it, tumbling grit, then escaping bubbles."""
    sec = 1.6
    n = int(SR * sec)
    tt = t(sec)
    f = 38 + 55 * np.exp(-tt / 0.08)
    thump = np.sin(2 * np.pi * np.cumsum(f) / SR) * np.exp(-tt / 0.28)
    r = np.random.default_rng(200 + v)
    thump[: int(SR * 0.006)] += r.standard_normal(int(SR * 0.006)) * 0.3
    growl = saturate(norm(band(brown(n, 210 + v), 30, 180), 1) * np.exp(-tt / 0.45) * env(n, 0.02, 0.3), 3.0)
    grit = np.zeros(n)
    for _ in range(60):
        at = r.exponential(0.25)
        if at < sec - 0.05:
            k = int(SR * 0.012)
            place(grit, band(r.standard_normal(k), 400, 3000) * np.exp(-np.arange(k) / 90) * r.uniform(0.1, 0.5) * np.exp(-at * 2), at)
    mono = norm(thump, 1) * 0.9 + growl * 0.45 + norm(grit, 1) * 0.2
    y = stereo(mono)
    y += bubbles(sec, 25, 2.0, 6.0, start=0.25, spread=0.8, rise=0.06, seed=220 + v) * 0.3
    return room(y, 0.8, 0.12, bright=2500)


def swirl(v):
    """Stir the currents: a whoosh that swells and sweeps across the stereo field,
    trailing a little run of tuned bubbles."""
    sec = 1.1
    n = int(SR * sec)
    tt = t(sec)
    noise = brown(n, 300 + v) + 0.04 * np.random.default_rng(301 + v).standard_normal(n)
    X, length = stft(noise)
    freqs = np.fft.rfftfreq(2048, 1 / SR)
    frames = X.shape[0]
    centre = 300 * 2 ** (2.3 * np.sin(np.pi * np.linspace(0, 1, frames) ** 0.8))
    G = np.exp(-0.5 * (np.log2(np.maximum(freqs, 1)[None, :] / centre[:, None]) / 0.6) ** 2)
    whoosh = norm(istft(X * G, length), 1) * env(n, 0.25, 0.45)
    d = 1 if v % 2 == 0 else -1
    pan = 0.5 + 0.42 * d * np.sin(np.pi * (tt / sec) - np.pi / 2)
    y = np.stack([whoosh * np.sqrt(1 - pan), whoosh * np.sqrt(pan)], axis=1)
    run = [["D5", "E5", "F#5", "A5"], ["A4", "B4", "D5", "E5"], ["F#5", "A5", "B5", "D6"]][v]
    y += seq([(0.45 + 0.07 * i, tuned_bubble(nn, 0.12, amp=0.18), 0.5 + 0.3 * d * (i / 3 - 0.5)) for i, nn in enumerate(run)], sec)
    return room(y, 0.6, 0.1)


def sparkle(v):
    """Seed the waters: a glittering upward cascade of tuned bubbles over a soft fizz."""
    sec = 1.2
    r = np.random.default_rng(400 + v)
    scale = ["D5", "E5", "F#5", "A5", "B5", "D6", "E6", "F#6", "A6"]
    ev = []
    for i in range(14):
        k = min(len(scale) - 1, int(i * len(scale) / 14 + r.integers(0, 2)))
        ev.append((i * 0.04 + r.uniform(0, 0.015), tuned_bubble(scale[k], 0.14, amp=r.uniform(0.5, 0.9)), r.uniform(0.2, 0.8)))
    ev.append((0.0, shell("D6", 0.8, 0.3, 0.6, seed=410 + v) * 0.35, 0.5))
    y = seq(ev, sec)
    y += bubbles(sec, 40, 0.7, 1.4, start=0.0, spread=0.7, rise=0.15, seed=420 + v) * 0.12
    y *= env(len(y), 0.0, 0.35)[:, None]
    return room(y, 0.7, 0.15)


# ---------------------------------------------------------------- the ambience

def ambient(sec=48.0):
    """The bed: a dark, slowly swelling sea (synthesized), a faint snapping-shrimp
    crackle from a real Florida Keys reef, and the odd lazy bubble. Deliberately quiet
    and featureless so it never tires; the animal calls are layered over it by the game."""
    xf = 4.0
    n = int(SR * (sec + xf))
    tt = np.arange(n) / SR
    swell = 0.6 + 0.4 * np.sin(2 * np.pi * tt * 3 / sec) * np.sin(2 * np.pi * tt * 2 / sec + 1)
    lowL = norm(band(brown(n, 41), 30, 220), 1) * swell
    lowR = norm(band(brown(n, 42), 30, 220), 1) * swell
    hr = np.random.default_rng(43)
    hush = [band(hr.standard_normal(n), 300, 1400) for _ in range(2)]
    shrimp = denoise(band(fetch("shrimp"), 2000, 9000), amount=1.2, floor=0.1)
    shrimp = np.tile(shrimp, int(np.ceil(n / len(shrimp))) + 2)
    shL, shR = norm(shrimp[:n], 1), norm(shrimp[int(SR * 2.1):int(SR * 2.1) + n], 1)
    y = np.stack([lowL * 0.6 + norm(hush[0], 1) * 0.05 + shL * 0.05,
                  lowR * 0.6 + norm(hush[1], 1) * 0.05 + shR * 0.05], axis=1)
    y += bubbles(sec + xf, 14, 2.5, 6.0, start=2.0, spread=sec - 4, rise=0.05, seed=44) * 0.06
    f = int(SR * xf)
    ramp = np.linspace(0, 1, f)[:, None]
    y[:f] = y[:f] * np.sqrt(ramp) + y[-f:] * np.sqrt(1 - ramp)
    return y[:-f]


# Distant animal calls the game scatters over the bed at random times, pans and pitches.
CALLS = [
    ("humpback_1", "humpback_song", 0.05, 0.75),
    ("humpback_2", "humpback_song", 10.2, 10.95),
    ("humpback_3", "humpback_song", 29.2, 30.2),
    ("humpback_4", "humpback_song", 48.7, 49.95),
    ("humpback_whup", "humpback_whup", 0.8, 2.2),
    ("minke_boing", "minke", 1.6, 3.4),
    ("graywhale", "graywhale", 2.15, 3.05),
    ("toadfish", "toadfish", 1.35, 1.95),
    ("grouper", "grouper", 2.75, 3.95),
]


def call(src, a, b):
    """Far away: de-noised, high end rolled off, and drowned in a long dark tail."""
    x = denoise(band(clip(fetch(src), a, b), 120, 3000), amount=2.5, floor=0.03)
    x = band(fade(norm(x, 1), 0.06, 0.25), None, 1800)
    return reverb(x, 3.0, 0.55, seed=7, bright=1400)


def build(out):
    jobs = [("ambient", lambda: ambient(), "ambient"), ("goal", goal, "goal")]
    for v in range(len(ARRIVED)):
        jobs.append((f"arrived_{v + 1}", lambda v=v: arrived(v), "arrived"))
    for v in range(len(SETTLED)):
        jobs.append((f"settled_{v + 1}", lambda v=v: settled(v), "settled"))
    for v in range(len(LEFT)):
        jobs.append((f"left_{v + 1}", lambda v=v: left(v), "left"))
    for v in range(2):
        jobs.append((f"rumble_{v + 1}", lambda v=v: rumble(v), "rumble"))
    for v in range(3):
        jobs.append((f"swirl_{v + 1}", lambda v=v: swirl(v), "swirl"))
        jobs.append((f"sparkle_{v + 1}", lambda v=v: sparkle(v), "sparkle"))
    for name, src, a, b in CALLS:
        jobs.append((f"calls/{name}", lambda s=src, a=a, b=b: call(s, a, b), "call"))
    os.makedirs(os.path.join(out, "calls"), exist_ok=True)
    only = sys.argv[2:]
    for name, fn, kind in jobs:
        if only and not any(name.startswith(o) for o in only):
            continue
        y = loud(fn(), TARGET[kind])
        write(os.path.join(out, name + ".ogg"), y)
        print(f"wrote {name:22s} {len(y) / SR:5.2f} s")


if __name__ == "__main__":
    build(sys.argv[1] if len(sys.argv) > 1 else "assets/audio")
