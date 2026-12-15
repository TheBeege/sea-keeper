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
    # Tier 5 and 6 animals.
    "dolphin_whistle2": "mb01/sanctsound_mb01_05_sound_clips/data/SanctSound_MB01_05_odontocetewhistle_20200423T003211Z.wav",
    "dolphins_ci": "ci04/sanctsound_ci04_05_sound_clips/data/SanctSound_CI04_05_dolphins_20200921T232749Z.wav",
    "sperm": "hi03/sanctsound_hi03_02_sound_clips/data/SanctSound_HI03_02_spermwhale_20191216T115715Z.wav",
    "sperm2": "hi03/sanctsound_hi03_02_sound_clips/data/SanctSound_HI03_02_spermwhale2_20191216T115715Z.wav",
    "orca": "mb01/sanctsound_mb01_05_sound_clips/data/SanctSound_MB01_05_killerwhale_20200423T164427Z.wav",
    "orcas": "mb02/sanctsound_mb02_04_sound_clips/data/SanctSound_MB02_04_killerwhales_20200414T081659Z.wav",
    "orca_oc": "oc03/sanctsound_oc03_02_sound_clips/data/SanctSound_OC03_02_killerwhale_20191128T091339Z.wav",
    "bluewhale_b": "mb01/sanctsound_mb01_04_sound_clips/data/SanctSound_MB01_04_bluewhaleBcall_20200118T042613Z_8xSpeed.wav",
}

# SanctSound has no Arctic sites, so beluga and bowhead come from the Scripps HARP moorings in
# Barrow Canyon off Utqiagvik, Alaska (NOAA NCEI, same bucket, public domain). Those files are
# hours long, so only a window is read: name -> (path from the bucket root, start s, length s).
# The calls were found by eye in spectrograms; times are into the file.
HARP = "https://storage.googleapis.com/noaa-passive-bioacoustic/mbarc_arctic/audio/"
WINDOWS = {
    # October 2009, fall migration: bowhead down- and upsweeps (~100-200 Hz) in pairs every ~11 s.
    "bowhead": ("mbarc_lmr_arctic04-b/audio/ARCTIC04B_DL07_091008_052441.x.flac", 1040.0, 60.0),
    # May 2010, spring migration: beluga whistles and pulsed calls (1-8 kHz).
    "beluga": ("mbarc_lmr_arctic04-b/audio/ARCTIC04B_DL07_100502_195230.x.flac", 9000.0, 60.0),
}


# ---------------------------------------------------------------- loading and writing

def fetch(name):
    os.makedirs(CACHE, exist_ok=True)
    path = os.path.join(CACHE, name + ".wav")
    if not os.path.exists(path) and name in WINDOWS:
        src, start, length = WINDOWS[name]
        print("downloading", name, f"({length:.0f} s window)")
        subprocess.run(["ffmpeg", "-v", "error", "-y", "-ss", str(start), "-t", str(length), "-i", HARP + src,
                        "-f", "wav", path + ".part"], check=True)
        os.replace(path + ".part", path)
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
    subprocess.run(["ffmpeg", "-y", "-loglevel", "error", "-i", tmp, "-fflags", "+bitexact", "-c:a", "libvorbis", "-q:a", "4", path], check=True)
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
TARGET = {"arrived": -24, "settled": -21, "left": -24, "goal": -17, "rumble": -14, "swirl": -21,
          "sparkle": -21, "ambient": -33, "call": -26, "layer": -31, "crackle": -38, "voice": -28}


# ---------------------------------------------------------------- the cues

ARRIVED = [("A4", "D5")]  # up a fourth; Beege's pick


def arrived(v):
    """A newcomer: two plucks rising a fourth, and a bubble. Plain and quiet; it plays a lot."""
    a, b = ARRIVED[v]
    ev = [(0.0, lyre(a, 0.7, 0.99, 0.45, seed=2), 0.45),
          (0.085, lyre(b, 0.8, 0.991, 0.5, seed=11), 0.55),
          (0.1, tuned_bubble(hz(b) * 2, 0.14, amp=0.15), 0.6)]
    return room(seq(ev, 0.9), 0.5, 0.1)


SETTLED = [("A3", "E4", "A4")]  # fifth and octave; Beege's pick


def settled(v):
    """A species takes hold: a double knock of krotala (locking into place), a rising
    strum of fifth and octave, and two bubbles."""
    notes = SETTLED[v]
    ev = [(0.0, krotala(2, 0.035, seed=v) * 0.45, 0.5)]
    for i, nn in enumerate(notes):
        ev.append((0.05 + i * 0.045, lyre(nn, 1.0, 0.993, 0.6, seed=v * 3 + i), 0.35 + 0.15 * i))
    ev += [(0.18, tuned_bubble(hz(notes[-1]) * 2, 0.14, amp=0.18), 0.7)]
    return room(seq(ev, 1.1), 0.6, 0.12)


def droop(x, cents, start, length):
    """Let a ringing note sag in pitch, like a string going slack: the sound of a sigh."""
    n = len(x)
    rate = np.ones(n)
    i0 = int(SR * start)
    m = min(n - i0, int(SR * length))
    rate[i0:i0 + m] = 2 ** (-cents / 1200 * np.linspace(0, 1, m))
    rate[i0 + m:] = rate[i0 + m - 1] if m > 0 else 1
    pos = np.cumsum(rate)
    pos = pos[pos < n - 1]
    return np.interp(pos, np.arange(n), x)


LEFT = [("G4", "F4", "E4", "A3")]  # Beege's pick


def left(v):
    """A species gives up. Sad on purpose: slow, low, minor. Damped lyre notes fall and
    slow down like a sigh, the last one sags flat as it rings, a soft low string sounds a
    minor chord underneath, Pan's pipes breathe one falling minor third, and a few
    bubbles sink."""
    notes = LEFT[v]
    melody, bass = notes[:3], notes[3]
    ev = []
    at = 0.0
    for i, nn in enumerate(melody):
        last = i == len(melody) - 1
        note = lyre(nn, 1.8 if last else 0.7, 0.995 if last else 0.986, 0.25, seed=v * 5 + i) * (0.9 - 0.12 * i)
        if last:
            note = droop(note, 45, 0.3, 1.2)
        ev.append((at, note, 0.45 + 0.05 * i))
        at += 0.24 + 0.08 * i  # slowing down
    # A low minor third under the landing note colours it minor.
    low = hz(bass) if hz(bass) < hz(melody[-1]) else hz(bass) / 2
    ev.append((at - 0.32, lyre(low, 1.8, 0.995, 0.2, seed=90 + v) * 0.45, 0.5))
    ev.append((at - 0.3, lyre(low * 32 / 27, 1.6, 0.995, 0.2, seed=91 + v) * 0.3, 0.5))
    # The sigh: a breathy falling minor third on Pan's pipes, very soft.
    sigh_hi = hz(melody[0])
    ev.append((at + 0.05, syrinx(sigh_hi, 0.45, breath=0.5, seed=95) * 0.18, 0.5))
    ev.append((at + 0.45, droop(syrinx(sigh_hi * 27 / 32, 0.9, breath=0.5, seed=96), 30, 0.2, 0.6) * 0.16, 0.5))
    for j in range(3):
        ev.append((0.25 + 0.35 * j, tuned_bubble(hz(melody[0]) * (1 - 0.12 * j), 0.3, rise=-0.35, amp=0.08), 0.4 + 0.1 * j))
    y = seq(ev, at + 1.7)
    y = np.stack([band(y[:, 0], None, 2000), band(y[:, 1], None, 2000)], axis=1)
    return room(y, 1.0, 0.16)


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
    """The seabed shakes, properly: a cracking rupture, a deep boom that drops in pitch,
    a rolling tympanon, a long growl that small speakers can hear, rocks tumbling down
    the slope, and a great gush of escaping gas bubbles."""
    sec = 3.2
    n = int(SR * sec)
    tt = t(sec)
    r = np.random.default_rng(200 + v)
    # The rupture: a sharp, splintering crack.
    crack = np.zeros(n)
    for _ in range(25):
        at = r.uniform(0, 0.08)
        k = int(SR * 0.02)
        place(crack, band(r.standard_normal(k), 900, 7000) * np.exp(-np.arange(k) / 60) * r.uniform(0.3, 1), at)
    # The boom: a sub thump falling from 70 to 28 Hz.
    f = 28 + 42 * np.exp(-tt / 0.25)
    boom = np.sin(2 * np.pi * np.cumsum(f) / SR) * np.exp(-tt / 0.9) * env(n, 0.005, 0.5)
    # A drummer rolling on the tympanon, fading.
    drum = np.zeros(n)
    at, gain = 0.0, 1.0
    while at < 1.8:
        place(drum, tympanon(58 + 6 * v + r.uniform(-3, 3), 0.9, seed=int(r.integers(1e6))) * gain, at)
        at += r.uniform(0.09, 0.14)
        gain *= 0.86
    growl = saturate(norm(band(brown(n, 210 + v), 25, 200), 1) * np.exp(-tt / 1.1) * env(n, 0.05, 0.8), 3.5)
    rocks = np.zeros(n)
    for _ in range(140):
        at = 0.15 + r.exponential(0.6)
        if at < sec - 0.1:
            k = int(SR * 0.03)
            knock = band(r.standard_normal(k), 250, 2500) * np.exp(-np.arange(k) / 200)
            knock += 0.5 * np.sin(2 * np.pi * r.uniform(150, 500) * np.arange(k) / SR) * np.exp(-np.arange(k) / 300)
            place(rocks, knock * r.uniform(0.1, 0.6) * np.exp(-at * 0.8), at)
    mono = (norm(boom, 1) * 0.75 + norm(drum, 1) * 0.7 + growl * 0.55 + norm(rocks, 1) * 0.3
            + norm(crack, 1) * 0.35)
    y = stereo(mono)
    # Decorrelate the rocks between the ears so the slide feels wide.
    y[:, 1] = mono - norm(rocks, 1) * 0.3 + np.roll(norm(rocks, 1), 911) * 0.3
    y += bubbles(sec, 90, 2.0, 9.0, start=0.4, spread=2.0, rise=0.05, seed=220 + v) * 0.35
    y = room(y, 1.4, 0.18, bright=2500)
    return saturate(y / np.max(np.abs(y)), 2.2)  # glue it and push it louder


def pink(n, seed):
    """Pink noise: airy and full, the stuff of a good swoosh."""
    r = np.random.default_rng(seed)
    X = np.fft.rfft(r.standard_normal(n))
    f = np.fft.rfftfreq(n, 1 / SR)
    X[1:] /= np.sqrt(f[1:])
    X[0] = 0
    return np.fft.irfft(X, n)


def swirl(v):
    """Stir the currents: the water is stirred round three times, faster each turn. Each
    turn is a swish that circles the stereo field while a hand sweeps the lyre up and back,
    and a whirlpool gurgle spins up underneath."""
    sec = 2.2
    n = int(SR * sec)
    tt = t(sec)
    d = 1 if v % 2 == 0 else -1
    turns = [(0.0, 0.75), (0.62, 0.6), (1.1, 0.5)]  # start, length of each stir
    y = np.zeros((n, 2))
    for k, (st, ln) in enumerate(turns):
        m = int(SR * ln)
        # Halfway between a dull rush (brown noise) and an airy hiss (pink): Beege found
        # the first too tame and the second a bit much.
        noise = norm(brown(m, 300 + 10 * v + k), 1) + norm(pink(m, 300 + 10 * v + k), 1)
        X, length = stft(noise)
        freqs = np.fft.rfftfreq(2048, 1 / SR)
        frames = X.shape[0]
        centre = 320 * 2 ** (2.5 * np.sin(np.pi * np.linspace(0, 1, frames)))
        G = np.exp(-0.5 * (np.log2(np.maximum(freqs, 1)[None, :] / centre[:, None]) / 0.8) ** 2)
        swish = norm(istft(X * G, length), 1) * np.sin(np.pi * np.linspace(0, 1, m)) ** 1.35 * (0.8 + 0.12 * k)
        ang = d * 2 * np.pi * np.linspace(0, 1, m)  # once round the listener
        pan = 0.5 + 0.45 * np.sin(ang)
        place(y[:, 0], swish * np.sqrt(1 - pan), st)
        place(y[:, 1], swish * np.sqrt(pan), st)
        # The lyre follows the spoon: up the mode and back down.
        scale = ["E4", "G4", "A4", "B4", "D5", "E5"]
        run = scale + scale[-2::-1]
        step = ln / len(run)
        for i, nn in enumerate(run):
            p = 0.5 + 0.4 * np.sin(d * 2 * np.pi * i / len(run))
            sig = lyre(nn, 0.6, 0.99, 0.5, seed=330 + 20 * k + i) * 0.16
            place(y[:, 0], sig * np.sqrt(1 - p), st + i * step)
            place(y[:, 1], sig * np.sqrt(p), st + i * step)
    # Whirlpool: a gurgle whose pitch spins up as the vortex tightens.
    f = 90 * 2 ** (1.5 * np.clip(tt / 1.6, 0, 1))
    whirl = band(np.random.default_rng(340 + v).standard_normal(n), 60, 900) * (0.5 + 0.5 * np.sin(2 * np.pi * np.cumsum(f / 10) / SR))
    whirl = norm(whirl, 1) * env(n, 0.4, 0.6) * 0.21
    y += stereo(whirl)
    y += bubbles(sec, 20, 1.5, 4.0, start=1.2, spread=0.7, seed=350 + v) * 0.2
    return room(y, 0.7, 0.12)


def syrinx(note, dur=0.5, breath=0.25, seed=0):
    """Pan's pipes: a stopped pipe, so mostly odd harmonics, with a lot of breath and a
    soft chiff as the note speaks."""
    f = hz(note)
    tt = t(dur)
    r = np.random.default_rng(seed)
    vib = 1 + 0.003 * np.sin(2 * np.pi * 5.5 * tt)
    ph = 2 * np.pi * np.cumsum(f * vib) / SR
    tone = np.sin(ph) + 0.12 * np.sin(3 * ph) + 0.04 * np.sin(5 * ph)
    air = band(r.standard_normal(len(tt)), f * 0.8, f * 3.5) * breath
    chiff = band(r.standard_normal(len(tt)), 2000, 8000) * np.exp(-tt / 0.02) * 0.3
    return (tone + air + chiff) * env(len(tt), 0.03, min(0.2, dur / 2))


def droplet(f0, amp=1.0):
    """A water drop hitting the surface: the trapped air pocket rings and its pitch
    shoots upward as it closes (the 'plip' of a dripping tap)."""
    dur = 0.09
    tt = t(dur)
    f = f0 * (1 + 1.4 * (1 - np.exp(-tt / 0.012)))
    ph = 2 * np.pi * np.cumsum(f) / SR
    return amp * np.sin(ph) * np.exp(-tt / 0.02) * env(len(tt), 0.0015, 0.01)


def sparkle(v):
    """Seed the waters: Pan's pipes breathe a quick rising call, then life rains down
    through the water as soft lyre harmonics falling in the mode, each landing in a
    little bubble, and settles on a warm open fifth."""
    sec = 2.0
    r = np.random.default_rng(400 + v)
    call = [["E5", "G5", "A5", "B5"], ["D5", "E5", "G5", "A5"], ["A4", "B4", "D5", "E5"]][v]
    ev = []
    for i, nn in enumerate(call):
        ev.append((i * 0.07, syrinx(nn, 0.25 if i < 3 else 0.6, seed=410 + i) * 0.55, 0.4 + 0.07 * i))
    fall = ["E6", "D6", "B5", "A5", "G5", "E5", "D5", "B4", "A4"]
    at = 0.35
    for i, nn in enumerate(fall):
        # Lyre harmonics: a light touch at the string's midpoint leaves a glassy octave.
        ping = lyre(hz(nn) / 2, 0.7, 0.993, 0.9, pluck_pos=0.5, seed=420 + i)
        ping = band(ping, hz(nn) * 0.7, None) * 0.4
        p = r.uniform(0.2, 0.8)
        ev.append((at, ping, p))
        ev.append((at - 0.01, droplet(hz(nn) * 0.9, amp=0.35), p))  # the seed lands with a plip
        ev.append((at + 0.03, tuned_bubble(nn, 0.12, amp=0.1), p))
        at += r.uniform(0.07, 0.1)
    for _ in range(10):  # a light patter of stray drops around the seeds
        ev.append((r.uniform(0.3, at + 0.3), droplet(r.uniform(900, 2400), amp=r.uniform(0.12, 0.3)), r.uniform(0.1, 0.9)))
    ev.append((at + 0.05, lyre("E3", 1.2, 0.995, 0.4, seed=430) * 0.4, 0.45))
    ev.append((at + 0.08, lyre("B3", 1.2, 0.995, 0.4, seed=431) * 0.35, 0.55))
    y = seq(ev, sec)
    y += bubbles(sec, 25, 0.7, 1.4, start=0.3, spread=1.0, rise=0.15, seed=440 + v) * 0.06
    return room(y, 0.9, 0.16)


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


def layer_crackle(sec=40.0):
    """Snapping shrimp, crabs and urchins: the crackle of a living floor. Snapping shrimp
    pop bubbles with a claw so fast the collapse briefly reaches thousands of degrees.
    It comes and goes in patches, as if the camera drifts past busy rocks, so it never
    becomes a constant hiss."""
    base = texture(["shrimp", "shrimp_gr", "shrimp_hi", "shrimp_ci"], sec, 501, 1500, 12000, denoise_amt=1.6)
    n = len(base)
    r = np.random.default_rng(510)
    gate = np.full(n, 0.12)  # a faint trace between patches
    at = r.uniform(0.5, 2.0)
    while at < sec - 2.0:
        ln = r.uniform(1.2, 3.5)
        m = int(SR * ln)
        i = int(SR * at)
        gate[i:i + m] += np.sin(np.pi * np.linspace(0, 1, m)) ** 2 * r.uniform(0.5, 0.9)
        at += ln + r.uniform(2.5, 7.0)
    return base * gate[:, None]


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


def voice_dolphin(v):
    """Dolphin whistles (Monterey Bay and Channel Islands): high, quick and chatty."""
    src, a, b = [("dolphin_whistle2", 0.4, 2.3), ("dolphin_whistle2", 4.6, 6.3), ("dolphins_ci", 5.4, 8.0)][v]
    x = denoise(band(clip(fetch(src), a, b), 3500, 15000), amount=2.4)
    x = band(fade(norm(x, 1), 0.05, 0.3), None, 9000)
    return reverb(x, 1.6, 0.35, seed=9, bright=5000)


def voice_sperm(v):
    """Sperm whale clicks off Hawaii: the loudest animal on Earth, here politely far away."""
    src, a, b = [("sperm", 0.3, 2.6), ("sperm", 2.6, 5.1), ("sperm2", 3.0, 5.6)][v]
    x = denoise(band(clip(fetch(src), a, b), 1500, 12000), amount=2.4)
    x = band(fade(norm(x, 1), 0.02, 0.2), None, 6000)
    return reverb(x, 2.2, 0.4, seed=10, bright=3000)


def voice_orca(v):
    """Killer whale calls (Monterey Bay and Olympic Coast): squeaky, pulsed and a bit rude."""
    src, a, b = [("orca", 1.2, 3.4), ("orcas", 0.0, 2.6), ("orca_oc", 1.6, 3.4)][v]
    x = denoise(band(clip(fetch(src), a, b), 600, 9000), amount=2.4)
    x = band(fade(norm(x, 1), 0.05, 0.3), None, 5000)
    return reverb(x, 2.4, 0.45, seed=11, bright=2500)


def voice_beluga(v):
    """Beluga in Barrow Canyon: the "sea canary" whistles, chirps and buzzes like a pet shop."""
    a, b = [(9.5, 13.8), (16.4, 20.6), (39.4, 46.6)][v]
    x = denoise(band(clip(fetch("beluga"), a, b), 900, 11000), amount=2.4)
    x = band(fade(norm(x, 1), 0.05, 0.3), None, 8000)
    return reverb(x, 1.8, 0.35, seed=12, bright=4500)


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
    # Blue whale B calls, sped up 8x by NOAA: at real speed they are mostly too low to hear.
    ("bluewhale_1", "bluewhale_b", 0.0, 2.4),
    ("bluewhale_2", "bluewhale_b", 5.4, 7.6),
]

# Bowhead down- and upsweeps, times into the 60 s window. Played an octave up (2x speed, like
# NOAA's sped-up blue whales): at ~100 Hz they vanish on laptop and phone speakers.
BOWHEAD = [
    ("bowhead_1", 3.4, 7.6),
    ("bowhead_2", 29.0, 35.6),
    ("bowhead_3", 39.6, 45.0),
]


def bowhead(a, b):
    x = denoise(band(clip(fetch("bowhead"), a, b), 70, 320), amount=2.8, floor=0.03)
    x = band(resample(x, 2.0), 120, 1500)
    x = fade(norm(x, 1), 0.06, 0.25)
    return reverb(x, 3.0, 0.5, seed=13, bright=1400)


def call(src, a, b):
    """Far away: de-noised, high end rolled off, and drowned in a long dark tail."""
    x = denoise(band(clip(fetch(src), a, b), 120, 3000), amount=2.5, floor=0.03)
    x = band(fade(norm(x, 1), 0.06, 0.25), None, 1800)
    return reverb(x, 3.0, 0.55, seed=7, bright=1400)


def build(out):
    jobs = [("ambient", lambda: ambient(), "ambient"), ("goal", goal, "goal")]
    jobs.append(("arrived", lambda: arrived(0), "arrived"))
    jobs.append(("settled", lambda: settled(0), "settled"))
    jobs.append(("left", lambda: left(0), "left"))
    jobs.append(("rumble", lambda: rumble(0), "rumble"))
    jobs.append(("sparkle", lambda: sparkle(0), "sparkle"))
    for v in range(3):
        jobs.append((f"swirl_{v + 1}", lambda v=v: swirl(v), "swirl"))
    for name, src, a, b in CALLS:
        jobs.append((f"calls/{name}", lambda s=src, a=a, b=b: call(s, a, b), "call"))
    for name, a, b in BOWHEAD:
        jobs.append((f"calls/{name}", lambda a=a, b=b: bowhead(a, b), "call"))
    for name, fn in [("crackle", layer_crackle), ("fish", layer_fish), ("vent", layer_vent),
                     ("school", layer_school)]:
        jobs.append((f"life/{name}", fn, "crackle" if name == "crackle" else "layer"))
    for name, fn, count in [("otter", voice_otter, 3), ("seal", voice_seal, 3), ("dolphin", voice_dolphin, 3),
                            ("sperm", voice_sperm, 3), ("orca", voice_orca, 3),
                            ("beluga", voice_beluga, 3)]:
        for v in range(count):
            jobs.append((f"life/{name}_{v + 1}", lambda fn=fn, v=v: fn(v), "voice"))
    os.makedirs(os.path.join(out, "calls"), exist_ok=True)
    os.makedirs(os.path.join(out, "life"), exist_ok=True)
    only = sys.argv[2:]
    for name, fn, kind in jobs:
        if only and not any(name.startswith(o) for o in only):
            continue
        y = loud(fn(), TARGET[kind])
        if kind not in ("ambient", "layer", "crackle"):
            y *= env(len(y), 0.0, 0.06)[:, None]  # never end on a cut
        write(os.path.join(out, name + ".ogg"), y)
        print(f"wrote {name:22s} {len(y) / SR:5.2f} s")


if __name__ == "__main__":
    build(sys.argv[1] if len(sys.argv) > 1 else "assets/audio")
