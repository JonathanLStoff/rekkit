import os
import shutil
import subprocess
import tempfile
import wave

import numpy as np

SR = 44100
PEAK = 10 ** (-3 / 20)
HERE = os.path.dirname(os.path.abspath(__file__))
OUT = os.path.normpath(os.path.join(HERE, "..", "content", "assets", "mystcraft", "sounds"))
FFMPEG = shutil.which("ffmpeg") or "ffmpeg"
RNG = np.random.default_rng(7312)


def tgrid(dur):
    return np.arange(int(round(SR * dur))) / SR


def white(n):
    return RNG.uniform(-1.0, 1.0, n)


def lowpass(x, cutoff):
    cut = np.broadcast_to(np.asarray(cutoff, dtype=float), x.shape)
    a = (1.0 - np.exp(-2.0 * np.pi * cut / SR)).tolist()
    xs = x.tolist()
    out = [0.0] * len(xs)
    s = 0.0
    for i, v in enumerate(xs):
        s += a[i] * (v - s)
        out[i] = s
    return np.asarray(out)


def envelope(n, attack, release):
    e = np.ones(n)
    a = min(n, int(attack * SR))
    r = min(n, int(release * SR))
    if a:
        e[:a] = np.linspace(0.0, 1.0, a, endpoint=False)
    if r:
        e[n - r:] *= np.linspace(1.0, 0.0, r)
    return e


def sweep_cutoff(n, lo, hi):
    return lo * (hi / lo) ** (np.arange(n) / max(n - 1, 1))


def whoosh(n, lo, hi, gain=1.0):
    w = white(n)
    air = w - lowpass(w, 180.0)
    shaped = lowpass(air, sweep_cutoff(n, lo, hi))
    swell = np.sin(np.pi * np.arange(n) / max(n - 1, 1)) ** 1.5
    return gain * shaped * swell


def chord(t, freqs, amps=None):
    amps = amps or [1.0] * len(freqs)
    return sum(a * np.sin(2 * np.pi * f * t) for f, a in zip(freqs, amps))


def place(total, part, at):
    out = np.zeros(total)
    start = int(round(at * SR))
    end = min(total, start + len(part))
    out[start:end] += part[: end - start]
    return out


def normalize(x):
    x = x - np.mean(x)
    peak = np.max(np.abs(x))
    return x * (PEAK / peak) if peak > 0 else x


def link():
    dur = 4.6
    t = tgrid(dur)
    n = len(t)
    air = whoosh(n, 300.0, 3800.0, 0.9) * envelope(n, 0.5, 1.2) * np.clip(t / dur, 0, 1) ** 0.8
    low = chord(t, [110.0, 165.0, 220.0], [0.5, 0.35, 0.3]) * envelope(n, 0.8, 1.5) * (0.6 + 0.4 * t / dur)
    return normalize(air + 0.55 * low)


def link_disarm():
    dur = 4.6
    t = tgrid(dur)
    n = len(t)
    glide = 1.0 - 0.45 * t / dur
    phase = 2 * np.pi * (t - 0.225 * t * t / dur)
    freqs = [523.25, 659.25, 783.99]
    tones = sum(np.sin(phase * (f / 523.25) * glide) for f in freqs)
    tones = tones * envelope(n, 0.02, 2.4) * np.exp(-0.55 * t)
    breath = whoosh(n, 2500.0, 300.0, 0.15) * np.exp(-1.2 * t)
    return normalize(tones + breath)


def link_fissure():
    dur = 5.2
    t = tgrid(dur)
    n = len(t)
    brown = lowpass(white(n), 110.0)
    brown = brown / max(np.max(np.abs(brown)), 1e-9)
    rumble = chord(t, [45.0, 52.0], [0.8, 0.5]) * (1.0 + 0.25 * np.sin(2 * np.pi * 0.7 * t))
    clicks = (RNG.uniform(0, 1, n) < 0.0016) * RNG.uniform(-1.0, 1.0, n)
    crackle = lowpass(clicks, 6000.0) * 3.0
    body = 0.9 * brown + 0.5 * rumble + 0.6 * crackle
    return normalize(body * envelope(n, 0.6, 1.6))


def link_following():
    dur = 5.7
    t = tgrid(dur)
    n = len(t)
    first = whoosh(int(1.5 * SR), 250.0, 1800.0, 0.8)
    second = whoosh(int(1.6 * SR), 250.0, 2400.0, 0.8)
    body = place(n, first * envelope(len(first), 0.2, 0.4), 0.15)
    body += place(n, second * envelope(len(second), 0.2, 0.5), 2.75)
    pad = chord(t, [146.8, 220.0], [0.25, 0.2]) * envelope(n, 1.2, 2.0)
    return normalize(body + pad)


def link_intra():
    dur = 1.8
    t = tgrid(dur)
    n = len(t)
    body = whoosh(n, 500.0, 4200.0, 1.0) * envelope(n, 0.15, 0.6)
    return normalize(body)


def link_portal():
    dur = 5.1
    t = tgrid(dur)
    n = len(t)
    vib = 1.0 + 0.004 * np.sin(2 * np.pi * 5.0 * t)
    shimmer = chord(t * vib, [1174.66, 1480.0, 1760.0], [0.5, 0.35, 0.3])
    shimmer = shimmer * (0.85 + 0.15 * np.sin(2 * np.pi * 2.5 * t))
    sparkle = lowpass(white(n), 9000.0) - lowpass(white(n), 4000.0)
    body = shimmer + 0.12 * sparkle
    return normalize(body * envelope(n, 0.8, 1.2))


def pop():
    dur = 0.2
    t = tgrid(dur)
    n = len(t)
    sweep = 260.0 * (3.6 ** (np.minimum(t, 0.06) / 0.06))
    phase = 2 * np.pi * np.cumsum(sweep) / SR
    bubble = np.sin(phase) * np.exp(-t * 55.0)
    click = white(n) * np.exp(-t * 900.0) * envelope(n, 0.001, 0.0)
    return normalize(bubble + 0.4 * click)


SOUNDS = {
    "link": link,
    "link-disarm": link_disarm,
    "link-fissure": link_fissure,
    "link-following": link_following,
    "link-intra": link_intra,
    "link-portal": link_portal,
    "pop": pop,
}


def write_wav(path, x):
    pcm = np.clip(np.round(x * 32767), -32768, 32767).astype("<i2")
    with wave.open(path, "wb") as w:
        w.setnchannels(1)
        w.setsampwidth(2)
        w.setframerate(SR)
        w.writeframes(pcm.tobytes())


def main():
    os.makedirs(OUT, exist_ok=True)
    tmp = tempfile.mkdtemp(prefix="mystcraft_sfx_")
    try:
        for name, make in SOUNDS.items():
            wav = os.path.join(tmp, name + ".wav")
            write_wav(wav, make())
            dest = os.path.join(OUT, name + ".ogg")
            subprocess.run(
                [FFMPEG, "-y", "-v", "error", "-i", wav, "-c:a", "libvorbis", "-q:a", "5", "-ac", "1", "-ar", str(SR), dest],
                check=True,
            )
            print(dest)
    finally:
        shutil.rmtree(tmp, ignore_errors=True)


if __name__ == "__main__":
    main()
