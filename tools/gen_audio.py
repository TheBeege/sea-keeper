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
    "shrimp_gr": "gr01/sanctsound_gr01_01_sound_clips/data/SanctSound_GR01_01_snappingshrimp_20181228T004950Z.wav",
    "shrimp_hi": "hi06/sanctsound_hi06_01_sound_clips/data/SanctSound_HI06_01_snappingshrimp_20200630T151547Z.wav",
    "shrimp_ci": "ci01/sanctsound_ci01_01_sound_clips/data/SanctSound_CI01_01_snappingshrimp_20181101T080448Z.wav",
    "chorus_fk": "fk02/sanctsound_fk02_01_sound_clips/data/SanctSound_FK02_01_fishchorus_20190416T004332Z.wav",
    "chorus_gr": "gr01/sanctsound_gr01_02_sound_clips/data/SanctSound_GR01_02_fishchorus_20190902T004059Z.wav",
    "chorus_hi": "hi06/sanctsound_hi06_01_sound_clips/data/SanctSound_HI06_01_fishchorus_20200615T031758Z.wav",
    "bocaccio": "mb02/sanctsound_mb02_04_sound_clips/data/SanctSound_MB02_04_bocaccio_20200320T101052Z.wav",
    "pinniped": "mb01/sanctsound_mb01_05_sound_clips/data/SanctSound_MB01_05_pinnipedbark_20200717T173702Z.wav",
    "sealion": "ci02/sanctsound_ci02_05_sound_clips/data/SanctSound_CI02_05_sealionbark_20200613T042112Z.wav",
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


# ---------------------------------------------------------------- the instruments
#
# Game-feedback rules this palette follows:
# - Every cue starts with a clear transient and is over in well under a second, except
#   the rare big ones (challenge met, seabed shake).
# - One family of sounds, all ancient Greek: the lyre (plucked gut strings over a tortoise-
#   shell soundbox), krotala (wooden clappers), kymbala (finger cymbals), the tympanon (frame
#   drum) and Triton's conch. Tuned in Pythagorean intonation (pure 3:2 fifths), in the
#   E mode the Greeks called Dorian. Plus tuned bubbles, because we're underwater.
# - Good news rises and lands on consonant fourths and fifths; bad news falls by the
#   mode's semitone (F to E, the Dorian cadence), damped and muffled.
# - Frequent cues (arrivals) are the quietest and plainest; rare ones are bigger.
# - Each cue has several variations, and the game also nudges their pitch.
# - Real recordings stay out of the feedback cues. They live in the ambience.

# Pythagorean ratios over E for the Dorian harmonia (E F G A B C D).
_RATIO = {"E": 1, "F": 256 / 243, "G": 32 / 27, "A": 4 / 3, "B": 3 / 2, "C": 128 / 81, "D": 16 / 9}


def hz(note):
    """'E4', 'B3', 'C5'... in Pythagorean tuning (E4 = 329.63 Hz)."""
    if not isinstance(note, str):
        return note
    name, octave = note[0], int(note[1:])
    base = 329.63 * _RATIO[name] * 2 ** (octave - 4)
    # C and D sit above E in this scale, but scientific pitch numbers octaves from C.
    return base * (0.5 if name in "CD" else 1)


def lyre(note, dur=1.0, damp=0.996, bright=0.5, pluck_pos=0.18, seed=0):
    """A plucked gut string (Karplus-Strong, with an all-pass for exact tuning) through a
    small resonant soundbox."""
    f = hz(note)
    r = np.random.default_rng(seed)
    n = int(SR * dur)
    a = 0.5 + 0.45 * bright  # loss filter y = a*x + (1-a)*x_prev; brighter = less loss
    period = SR / f - (1 - a)  # the loss filter delays by (1-a) samples
    L = int(period - 0.1)
    d = period - L  # left over for the all-pass, in [0.1, 1.1)
    c = (1 - d) / (1 + d)
    burst = r.uniform(-1, 1, L)
    k = max(1, int(L * pluck_pos))  # plucking point removes harmonics with a node there
    burst = burst - np.roll(burst, k)
    burst = band(np.tile(burst, 8), None, 1500 + 6000 * bright)[:L]
    buf = list(burst)
    out = np.zeros(n)
    prev = 0.0
    ap_x = ap_y = 0.0
    idx = 0
    for i in range(n):
        x = buf[idx]
        out[i] = x
        lp = damp * (a * x + (1 - a) * prev)
        prev = x
        ap = c * lp + ap_x - c * ap_y
        ap_x, ap_y = lp, ap
        buf[idx] = ap
        idx = idx + 1 if idx + 1 < L else 0
    # Tortoise-shell soundbox: gentle resonances around 230 Hz and 480 Hz.
    body = band(out, 180, 300, slope=0.5) * 0.5 + band(out, 400, 600, slope=0.5) * 0.3
    return (out + body) * env(n, 0.001, min(0.08, dur / 3))


def strum(notes, gap=0.03, dur=1.2, **kw):
    out = np.zeros(int(SR * (dur + gap * len(notes))))
    for i, nn in enumerate(notes):
        place(out, lyre(nn, dur, seed=kw.pop("seed", 0) + i, **kw), i * gap)
    return out


def krotala(hits=2, gap=0.03, seed=0):
    """Wooden clappers: short knocks with a hollow ring near 1.1 kHz."""
    r = np.random.default_rng(seed)
    out = np.zeros(int(SR * (0.08 + gap * hits)))
    for h in range(hits):
        tt = t(0.05)
        knock = band(r.standard_normal(len(tt)), 700, 5000) * np.exp(-tt / 0.006)
        ring = np.sin(2 * np.pi * (1100 + 90 * h) * tt) * np.exp(-tt / 0.012) * 0.6
        place(out, (knock + ring) * (1 - 0.3 * h), h * gap)
    return out


def kymbala(f=2600, dur=1.4, seed=0):
    """Finger cymbals: a bright 'ting' of inharmonic partials with a long shimmer."""
    tt = t(dur)
    r = np.random.default_rng(seed)
    out = np.zeros(len(tt))
    for ratio, amp, dec in [(1, 1, 0.9), (2.32, 0.6, 0.6), (4.07, 0.4, 0.35), (6.21, 0.25, 0.2)]:
        ff = f * ratio * (1 + r.uniform(-0.004, 0.004))
        beat = 1 + 0.15 * np.sin(2 * np.pi * r.uniform(3, 7) * tt)  # two cymbals, slightly apart
        out += amp * np.sin(2 * np.pi * ff * tt + r.uniform(0, 6)) * np.exp(-tt / dec) * beat
    strike = band(r.standard_normal(len(tt)), 3000, 12000) * np.exp(-tt / 0.002) * 0.4
    return (out + strike) * env(len(tt), 0.0005, 0.1)


def tympanon(f0=72, dur=1.0, seed=0):
    """Frame drum: a membrane's inharmonic modes plus the slap of the hand."""
    tt = t(dur)
    r = np.random.default_rng(seed)
    out = np.zeros(len(tt))
    for ratio, amp, dec in [(1, 1, 0.35), (1.59, 0.5, 0.2), (2.14, 0.3, 0.12), (2.65, 0.2, 0.08)]:
        ff = f0 * ratio * (1 + 0.06 * np.exp(-tt / 0.03))
        out += amp * np.sin(2 * np.pi * np.cumsum(ff) / SR) * np.exp(-tt / dec)
    slap = band(r.standard_normal(len(tt)), 200, 2500) * np.exp(-tt / 0.008) * 0.5
    return (out + slap) * env(len(tt), 0.001, 0.1)


def conch(note="E3", dur=1.0, swell=0.12):
    """Triton's conch: a shell trumpet. Few harmonics, a breathy edge, a lip-driven
    upward bend at the start, and a nasal resonance near 900 Hz."""
    f = hz(note)
    tt = t(dur)
    bend = 1 - 0.05 * np.exp(-tt / 0.06)
    vib = 1 + 0.004 * np.sin(2 * np.pi * 5.2 * tt) * np.clip(tt / 0.3, 0, 1)
    ph = 2 * np.pi * np.cumsum(f * bend * vib) / SR
    tone = sum((0.62 ** (k - 1)) * np.sin(k * ph) for k in range(1, 9))
    tone = tone + 1.2 * band(tone, 700, 1200, slope=0.4)
    breath = band(rng.standard_normal(len(tt)), 600, 3000) * 0.06
    e = env(len(tt), swell, 0.25)
    return saturate((tone / 4 + breath) * e, 1.5)


def tuned_bubble(note, dur=0.18, rise=0.35, amp=1.0):
    """A bubble pinned to a scale note: rings at the note and glides up as it leaves."""
    f = hz(note)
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
          "sparkle": -21, "ambient": -33, "call": -26, "layer": -31, "voice": -28}


# ---------------------------------------------------------------- the cues

ARRIVED = [("B3", "E4"), ("E4", "A4"), ("A4", "D5"), ("D4", "G4")]  # up a perfect fourth


def arrived(v):
    """A newcomer: two plucks rising a fourth, and a bubble. Plain and quiet; it plays a lot."""
    a, b = ARRIVED[v]
    ev = [(0.0, lyre(a, 0.7, 0.99, 0.45, seed=v), 0.45),
          (0.085, lyre(b, 0.8, 0.991, 0.5, seed=v + 9), 0.55),
          (0.1, tuned_bubble(hz(b) * 2, 0.14, amp=0.15), 0.6)]
    return room(seq(ev, 0.9), 0.5, 0.1)


SETTLED = [("A3", "E4", "A4"), ("E4", "B4", "E5"), ("D4", "A4", "D5"), ("G3", "D4", "G4")]  # fifth + octave


def settled(v):
    """A species takes hold: a double knock of krotala (locking into place), a rising
    strum of fifth and octave, and two bubbles."""
    notes = SETTLED[v]
    ev = [(0.0, krotala(2, 0.035, seed=v) * 0.45, 0.5)]
    for i, nn in enumerate(notes):
        ev.append((0.05 + i * 0.045, lyre(nn, 1.0, 0.993, 0.6, seed=v * 3 + i), 0.35 + 0.15 * i))
    ev += [(0.18, tuned_bubble(hz(notes[-1]) * 2, 0.14, amp=0.18), 0.7)]
    return room(seq(ev, 1.1), 0.6, 0.12)


LEFT = [("F4", "E4"), ("C5", "B4"), ("F3", "E3"), ("C4", "B3")]  # the falling semitone


def left(v):
    """A species gives up: the Dorian cadence, a semitone falling onto the home note,
    on damped strings, with a bubble that sinks instead of rising."""
    a, b = LEFT[v]
    y = seq([(0.0, lyre(a, 0.5, 0.985, 0.3, seed=v), 0.5),
             (0.13, lyre(b, 0.7, 0.988, 0.25, seed=v + 5), 0.5),
             (0.14, tuned_bubble(hz(a), 0.22, rise=-0.3, amp=0.12), 0.5)], 0.9)
    y = np.stack([band(y[:, 0], None, 2200), band(y[:, 1], None, 2200)], axis=1)
    return room(y, 0.5, 0.1)


def goal():
    """A challenge met: Triton sounds his conch, a lyre runs up the mode, finger cymbals
    ring, bubbles burst, and a humpback answers from far below."""
    ev = [(0.0, conch("E3", 1.1) * 0.8, 0.5)]
    for i, nn in enumerate(["E4", "G4", "A4", "B4", "D5", "E5"]):
        ev.append((0.35 + i * 0.06, lyre(nn, 1.4, 0.996, 0.65, seed=40 + i) * 0.7, 0.3 + 0.08 * i))
    ev.append((0.72, kymbala(2600, 1.4, seed=1) * 0.35, 0.35))
    ev.append((0.76, kymbala(2650, 1.4, seed=2) * 0.3, 0.65))
    r = np.random.default_rng(60)
    for i, nn in enumerate(["E5", "A5", "B5", "E6"]):
        ev.append((0.75 + i * 0.05 + r.uniform(0, 0.02), tuned_bubble(nn, 0.12, amp=0.15), r.uniform(0.15, 0.85)))
    y = seq(ev, 2.3)
    whup = denoise(band(clip(fetch("humpback_whup"), 0.8, 2.15), 200, 1500), amount=2.5)
    whup = fade(norm(whup, 1), 0.08, 0.4)
    place(y[:, 0], whup * 0.12, 0.6)
    place(y[:, 1], whup * 0.12, 0.6)
    return room(y, 1.0, 0.16)


def rumble(v):
    """The seabed shakes: a frame-drum strike, a growl with harmonics so small speakers
    hear it, tumbling grit, then escaping bubbles."""
    sec = 1.6
    n = int(SR * sec)
    tt = t(sec)
    drum = tympanon(62 + 8 * v, 1.2, seed=200 + v)
    r = np.random.default_rng(200 + v)
    growl = saturate(norm(band(brown(n, 210 + v), 30, 180), 1) * np.exp(-tt / 0.45) * env(n, 0.02, 0.3), 3.0)
    grit = np.zeros(n)
    for _ in range(60):
        at = r.exponential(0.25)
        if at < sec - 0.05:
            k = int(SR * 0.012)
            place(grit, band(r.standard_normal(k), 400, 3000) * np.exp(-np.arange(k) / 90) * r.uniform(0.1, 0.5) * np.exp(-at * 2), at)
    mono = np.zeros(n)
    place(mono, norm(drum, 1) * 0.9, 0.0)
    place(mono, norm(drum, 1) * 0.45, 0.16)  # the drummer's second stroke
    mono += growl * 0.4 + norm(grit, 1) * 0.18
    y = stereo(mono)
    y += bubbles(sec, 25, 2.0, 6.0, start=0.25, spread=0.8, rise=0.06, seed=220 + v) * 0.3
    return room(y, 0.8, 0.12, bright=2500)


def swirl(v):
    """Stir the currents: a whoosh that sweeps across the stereo field while a hand
    sweeps across the lyre's strings."""
    sec = 1.3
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
    y = np.stack([whoosh * np.sqrt(1 - pan), whoosh * np.sqrt(pan)], axis=1) * 0.8
    run = [["E4", "F4", "G4", "A4", "B4", "C5", "D5", "E5"], ["A3", "B3", "C4", "D4", "E4", "F4", "G4", "A4"],
           ["B4", "C5", "D5", "E5", "F5", "G5", "A5", "B5"]][v]
    if d < 0:
        run = run[::-1]
    y += seq([(0.25 + 0.055 * i, lyre(nn, 0.8, 0.993, 0.5, seed=310 + i) * 0.35, 0.5 + 0.35 * d * (i / 7 - 0.5))
              for i, nn in enumerate(run)], sec)
    return room(y, 0.6, 0.1)


def sparkle(v):
    """Seed the waters: finger cymbals and an upward glitter of tuned bubbles."""
    sec = 1.4
    r = np.random.default_rng(400 + v)
    scale = ["E5", "G5", "A5", "B5", "D6", "E6", "G6", "A6"]
    ev = [(0.0, kymbala(2500 + 150 * v, 1.3, seed=410 + v) * 0.5, 0.4)]
    for i in range(12):
        k = min(len(scale) - 1, int(i * len(scale) / 12 + r.integers(0, 2)))
        ev.append((0.05 + i * 0.045 + r.uniform(0, 0.015), tuned_bubble(scale[k], 0.14, amp=r.uniform(0.35, 0.6)), r.uniform(0.2, 0.8)))
    y = seq(ev, sec)
    y += bubbles(sec, 30, 0.7, 1.4, start=0.0, spread=0.7, rise=0.15, seed=420 + v) * 0.1
    y *= env(len(y), 0.0, 0.35)[:, None]
    return room(y, 0.7, 0.15)


# ---------------------------------------------------------------- the ambience

def ambient(sec=48.0):
    """The bed: a dark, slowly swelling sea. Deliberately quiet and featureless. Life is
    added on top by the layers below as species settle."""
    xf = 4.0
    n = int(SR * (sec + xf))
    tt = np.arange(n) / SR
    swell = 0.6 + 0.4 * np.sin(2 * np.pi * tt * 3 / sec) * np.sin(2 * np.pi * tt * 2 / sec + 1)
    lowL = norm(band(brown(n, 41), 30, 220), 1) * swell
    lowR = norm(band(brown(n, 42), 30, 220), 1) * swell
    hr = np.random.default_rng(43)
    hush = [band(hr.standard_normal(n), 300, 1400) for _ in range(2)]
    y = np.stack([lowL * 0.6 + norm(hush[0], 1) * 0.05, lowR * 0.6 + norm(hush[1], 1) * 0.05], axis=1)
    return seamless(y, xf)


def seamless(y, xf):
    f = int(SR * xf)
    ramp = np.linspace(0, 1, f)[:, None]
    y[:f] = y[:f] * np.sqrt(ramp) + y[-f:] * np.sqrt(1 - ramp)
    return y[:-f]


def texture(sources, sec, seed, lo, hi, chunk=(0.4, 1.4), denoise_amt=1.5):
    """A long, non-repeating loop from short real recordings: cut them into chunks and
    lay the chunks end to end in random order with short crossfades, one shuffle per ear."""
    clips = [denoise(band(fetch(s), lo, hi), amount=denoise_amt, floor=0.08) for s in sources]
    clips = [norm(c, 1) for c in clips]
    r = np.random.default_rng(seed)
    xf = 2.0
    n = int(SR * (sec + xf))
    ears = []
    ov = 0.3  # long, overlapping crossfades so the seams between recordings blur
    for _ in range(2):
        out = np.zeros(n + SR * 3)
        for stream in range(2):  # two interleaved streams for density
            pos = int(SR * r.uniform(0, 0.5)) - SR
            while pos < n:
                c = clips[r.integers(len(clips))]
                ln = int(SR * r.uniform(*chunk)) + int(SR * ov)
                st = r.integers(0, len(c) - ln)
                piece = c[st:st + ln] * np.sin(np.pi * np.linspace(0, 1, ln)) ** 0.5
                if pos >= 0:
                    place(out, piece, pos / SR)
                else:
                    place(out, piece[-pos:], 0.0)
                pos += ln - int(SR * ov)
        ears.append(out[:n])
    return seamless(np.stack(ears, axis=1), xf)


def layer_crackle():
    """Snapping shrimp, crabs and urchins: the crackle of a living seafloor. Snapping
    shrimp pop bubbles with a claw so fast the collapse briefly reaches thousands of degrees."""
    return texture(["shrimp", "shrimp_gr", "shrimp_hi", "shrimp_ci"], 24, 501, 1500, 12000, denoise_amt=1.0)


def layer_fish():
    """A fish chorus: grunts, drums and knocks from swim-bladder muscles."""
    return texture(["chorus_fk", "chorus_gr", "chorus_hi", "bocaccio"], 30, 502, 120, 3000, chunk=(0.8, 2.0))


def layer_vent(sec=30.0):
    """A vent field busy with life: shimmering, gurgling water at the chimneys."""
    xf = 2.0
    n = int(SR * (sec + xf))
    tt = np.arange(n) / SR
    out = []
    for ch in range(2):
        r = np.random.default_rng(504 + ch)
        g = band(r.standard_normal(n), 150, 900)
        g *= 0.6 + 0.4 * np.sin(2 * np.pi * tt * 4 / sec + ch) ** 2
        out.append(norm(g, 1) * 0.5)
    y = np.stack(out, axis=1)
    y += bubbles(sec + xf, 160, 1.5, 5.0, start=0.0, spread=sec + xf - 0.3, rise=0.08, seed=505) * 0.5
    return seamless(y, xf)


def layer_school(sec=30.0):
    """Schools of fish turning: soft swishes of water now and then."""
    xf = 2.0
    n = int(SR * (sec + xf))
    y = np.zeros((n, 2))
    r = np.random.default_rng(506)
    at = 0.5
    while at < sec:
        ln = r.uniform(0.6, 1.4)
        m = int(SR * ln)
        sw = band(brown(m, int(r.integers(1e6))), 200, 2500) * np.sin(np.pi * np.linspace(0, 1, m)) ** 2
        sw = norm(sw, 1) * r.uniform(0.3, 1.0)
        pan = r.uniform(0.15, 0.85)
        place(y[:, 0], sw * np.sqrt(1 - pan), at)
        place(y[:, 1], sw * np.sqrt(pan), at)
        at += r.uniform(1.0, 3.5)
    return seamless(y, xf)


# One-shot voices that species add (played now and then while they're settled).
def voice_otter(v):
    """A sea otter cracking a shell on the stone it keeps on its chest: tap-tap-tap."""
    r = np.random.default_rng(600 + v)
    taps = int(r.integers(3, 7))
    out = np.zeros(int(SR * (0.3 + taps * 0.2)))
    at = 0.0
    for i in range(taps):
        tt = t(0.06)
        f = 1700 + r.uniform(-150, 150)
        tap = (band(r.standard_normal(len(tt)), 800, 6000) * np.exp(-tt / 0.004)
               + 0.5 * np.sin(2 * np.pi * f * tt) * np.exp(-tt / 0.01))
        place(out, tap * r.uniform(0.6, 1.0), at)
        at += r.uniform(0.14, 0.22)
    y = reverb(band(out, None, 3500), 0.8, 0.3, seed=7)
    return y


def voice_seal(v):
    """Pinnipeds calling (California sea lions and seals, Monterey Bay and Channel Islands)."""
    src, a, b = [("pinniped", 0.4, 2.6), ("pinniped", 2.6, 5.2), ("sealion", 0.15, 2.45)][v]
    x = denoise(band(clip(fetch(src), a, b), 250, 1900), amount=2.2)
    x = band(fade(norm(x, 1), 0.05, 0.3), None, 1700)
    return reverb(x, 2.0, 0.45, seed=8, bright=1600)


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
    for name, fn in [("crackle", layer_crackle), ("fish", layer_fish), ("vent", layer_vent),
                     ("school", layer_school)]:
        jobs.append((f"life/{name}", fn, "layer"))
    for name, fn, count in [("otter", voice_otter, 3), ("seal", voice_seal, 3)]:
        for v in range(count):
            jobs.append((f"life/{name}_{v + 1}", lambda fn=fn, v=v: fn(v), "voice"))
    os.makedirs(os.path.join(out, "calls"), exist_ok=True)
    os.makedirs(os.path.join(out, "life"), exist_ok=True)
    only = sys.argv[2:]
    for name, fn, kind in jobs:
        if only and not any(name.startswith(o) for o in only):
            continue
        y = loud(fn(), TARGET[kind])
        if kind not in ("ambient", "layer"):
            y *= env(len(y), 0.0, 0.06)[:, None]  # never end on a cut
        write(os.path.join(out, name + ".ogg"), y)
        print(f"wrote {name:22s} {len(y) / SR:5.2f} s")


if __name__ == "__main__":
    build(sys.argv[1] if len(sys.argv) > 1 else "assets/audio")
