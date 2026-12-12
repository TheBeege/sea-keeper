#!/usr/bin/env python3
"""Synthesize the game's placeholder sounds (no samples, so no licensing questions).

Usage: python3 tools/gen_audio.py assets/audio
Needs numpy and ffmpeg (with libvorbis) on PATH. Writes .ogg files.
"""
import os, subprocess, sys, tempfile, wave
import numpy as np

SR = 44100
rng = np.random.default_rng(7)


def t(sec):
    return np.arange(int(SR * sec)) / SR


def lowpass(x, cutoff):
    # One-pole low-pass, run forward and backward for zero phase.
    a = np.exp(-2 * np.pi * cutoff / SR)
    def run(v):
        y = np.empty_like(v)
        acc = 0.0
        for i, s in enumerate(v):
            acc = (1 - a) * s + a * acc
            y[i] = acc
        return y
    return run(run(x)[::-1])[::-1]


def env(n, attack, release):
    e = np.ones(n)
    a, r = int(SR * attack), int(SR * release)
    if a:
        e[:a] = np.linspace(0, 1, a)
    if r:
        e[-r:] *= np.linspace(1, 0, r) ** 2
    return e


def norm(x, peak):
    return x / (np.max(np.abs(x)) + 1e-9) * peak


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


def ambient(sec=24.0):
    n = int(SR * sec)
    tt = t(sec)
    out = []
    for ch in range(2):
        noise = rng.standard_normal(n)
        rumble = lowpass(noise, 120)
        hiss = lowpass(rng.standard_normal(n), 900) * 0.15
        # Slow swells whose period divides the loop length, so the loop is seamless.
        swell = 0.6 + 0.4 * np.sin(2 * np.pi * tt * 3 / sec + ch) * np.sin(2 * np.pi * tt * 2 / sec)
        drone = 0.08 * np.sin(2 * np.pi * 55 * tt) + 0.05 * np.sin(2 * np.pi * 82.5 * tt + ch)
        out.append(norm(rumble, 0.5) * swell + hiss * swell + drone)
    x = np.stack(out, axis=1)
    # Crossfade the ends so the noise also loops cleanly.
    f = int(SR * 2)
    ramp = np.linspace(0, 1, f)[:, None]
    x[:f] = x[:f] * ramp + x[-f:] * (1 - ramp)
    x = x[:-f]
    return norm(x, 0.35)


def conch(sec=1.4):
    tt = t(sec)
    f = 196 * (1 + 0.03 * np.minimum(tt / 0.25, 1))  # a little upward bend, like a real conch
    phase = 2 * np.pi * np.cumsum(f) / SR
    tone = sum((0.6 ** k) * np.sin(k * phase) for k in range(1, 7))
    breath = lowpass(rng.standard_normal(len(tt)), 2000) * 0.05
    return norm((tone + breath) * env(len(tt), 0.12, 0.5), 0.5)


def chime(notes=(523.25, 659.25, 783.99), step=0.12, sec=1.6):
    tt = t(sec)
    x = np.zeros(len(tt))
    for i, fr in enumerate(notes):
        start = int(SR * i * step)
        seg = tt[: len(tt) - start]
        x[start:] += np.sin(2 * np.pi * fr * seg) * np.exp(-seg * 3.5) + 0.3 * np.sin(4 * np.pi * fr * seg) * np.exp(-seg * 6)
    return norm(x, 0.4)


def rumble(sec=1.8):
    tt = t(sec)
    x = lowpass(rng.standard_normal(len(tt)), 80) * (1 + 0.5 * np.sin(2 * np.pi * 7 * tt))
    x += 0.4 * np.sin(2 * np.pi * 38 * tt)
    return norm(x * env(len(tt), 0.05, 1.0), 0.7)


def swirl(sec=1.5):
    tt = t(sec)
    noise = rng.standard_normal(len(tt))
    lo = lowpass(noise, 300)
    hi = lowpass(noise, 1500) - lo
    sweep = 0.5 + 0.5 * np.sin(2 * np.pi * 1.2 * tt - np.pi / 2)
    return norm((lo * (1 - sweep) + hi * sweep) * env(len(tt), 0.2, 0.6), 0.45)


def sparkle(sec=1.4):
    tt = t(sec)
    x = np.zeros(len(tt))
    for _ in range(14):
        start = int(rng.uniform(0, 0.8) * SR)
        fr = rng.uniform(1800, 4200)
        seg = tt[: len(tt) - start]
        x[start:] += np.sin(2 * np.pi * fr * seg) * np.exp(-seg * 12) * rng.uniform(0.4, 1.0)
    return norm(x, 0.3)


def fanfare():
    return norm(chime((392.0, 523.25, 659.25, 783.99), step=0.1, sec=1.8) + 0.5 * conch(1.8)[: int(SR * 1.8)], 0.5)


def sad(sec=1.2):
    return chime((392.0, 349.23, 293.66), step=0.18, sec=sec) * 0.8


if __name__ == "__main__":
    out = sys.argv[1] if len(sys.argv) > 1 else "assets/audio"
    os.makedirs(out, exist_ok=True)
    for name, fn in [("ambient", ambient), ("conch", conch), ("settled", chime), ("rumble", rumble),
                     ("swirl", swirl), ("sparkle", sparkle), ("goal", fanfare), ("left", sad)]:
        write(os.path.join(out, name + ".ogg"), fn())
        print("wrote", name)
