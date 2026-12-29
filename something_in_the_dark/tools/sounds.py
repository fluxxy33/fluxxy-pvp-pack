#!/usr/bin/env python3
"""Makes every sound of the mod out of noise and sines, so they are the mod's own. Needs numpy and ffmpeg."""
import json
import pathlib
import subprocess

import numpy as np

ROOT = pathlib.Path(__file__).resolve().parent.parent
ID = "something_in_the_dark"
RATE = 44100
rng = np.random.default_rng(1209)


def time(length):
    return np.arange(int(length * RATE)) / RATE


def noise(length):
    return rng.standard_normal(int(length * RATE))


def band(signal, low, high):
    """Keeps what lies between two pitches, with soft edges."""
    spectrum = np.fft.rfft(signal)
    pitch = np.fft.rfftfreq(len(signal), 1 / RATE)
    keep = 1 / (1 + (low / np.maximum(pitch, 1)) ** 6) / (1 + (pitch / high) ** 6)
    return np.fft.irfft(spectrum * keep, len(signal))


def unit(signal):
    return signal / max(np.abs(signal).max(), 1e-9)


def sweep(points, length):
    """The phase of a tone whose pitch goes through `points`: (when 0-1, Hz)."""
    t = time(length)
    pitch = np.interp(t / length, *zip(*points))
    return 2 * np.pi * np.cumsum(pitch) / RATE


def shape(length, points):
    return np.interp(time(length) / length, *zip(*points))


def cave(signal, wet=0.5, tail=1.8):
    """A long, dark echo."""
    out = np.concatenate([signal, np.zeros(int(tail * RATE))])
    room = band(noise(tail), 120, 2600) * np.exp(-time(tail) * 4.2 / tail)
    size = len(out) + len(room)
    echo = np.fft.irfft(np.fft.rfft(out, size) * np.fft.rfft(room, size), size)[: len(out)]
    return unit(out) * (1 - wet) + unit(echo) * wet


def voice(points, length, rough=0.5, formants=((500, 1.0), (1100, 0.7), (2600, 0.4))):
    """A throat: a buzz with a shaky pitch through a few resonances."""
    phase = sweep(points, length) + np.cumsum(band(noise(length), 3, 24)) * 0.004 * rough
    buzz = sum(np.sin(phase * n + n) / n**0.7 for n in range(1, 24))
    buzz = buzz + unit(noise(length)) * np.abs(buzz).max() * 0.35 * rough
    return unit(sum(unit(band(buzz, f * 0.8, f * 1.25)) * gain for f, gain in formants))


def breath(k):
    length = 2.6 + k * 0.3
    air = unit(band(noise(length), 350 + 90 * k, 2200)) * shape(length, [(0, 0), (0.35, 1), (0.48, 0.1), (0.6, 0.7), (1, 0)])
    rattle = voice([(0, 62), (0.5, 55), (1, 47)], length, 1.0) * shape(length, [(0, 0), (0.55, 0.0), (0.7, 0.5), (1, 0)])
    return cave(air + rattle * 0.8, 0.25, 0.8)


def whisper(k):
    length = 1.9
    out = np.zeros(int(length * RATE))
    at = 0.05
    while at < length - 0.3:
        long = rng.uniform(0.07, 0.2)
        syllable = unit(band(noise(long), rng.uniform(900, 2200), rng.uniform(3500, 7500)))
        syllable *= np.sin(np.pi * np.linspace(0, 1, len(syllable))) ** 1.5 * rng.uniform(0.4, 1)
        start = int(at * RATE)
        out[start : start + len(syllable)] += syllable
        at += long + rng.uniform(0.01, 0.12)
    return cave(out, 0.35, 1.0)


def step(k):
    thud = np.sin(sweep([(0, 95 - 7 * k), (1, 38)], 0.24)) * np.exp(-time(0.24) * 24)
    slap = unit(band(noise(0.24), 500, 2600 + 300 * k)) * np.exp(-time(0.24) * 60) * 0.5
    drag = unit(band(noise(0.24), 1500, 5000)) * shape(0.24, [(0, 0), (0.4, 0.12), (1, 0)])
    return cave(thud + slap + drag, 0.3, 0.6)


def knock(k):
    out = np.zeros(int(1.5 * RATE))
    for i, at in enumerate([0.0, 0.33, 0.62] if k else [0.0, 0.5]):
        hit = np.sin(sweep([(0, 210), (1, 120)], 0.2)) * np.exp(-time(0.2) * 32)
        hit += unit(band(noise(0.2), 300, 1500)) * np.exp(-time(0.2) * 55) * 0.6
        start = int(at * RATE)
        out[start : start + len(hit)] += hit * (0.8 + 0.1 * i)
    return cave(out, 0.4, 1.2)


def heart(_):
    out = np.zeros(int(0.75 * RATE))
    for at, loud in ((0.0, 1.0), (0.2, 0.7)):
        beat = np.sin(sweep([(0, 74), (1, 36)], 0.22)) * np.exp(-time(0.22) * 17) * loud
        start = int(at * RATE)
        out[start : start + len(beat)] += beat
    return band(out, 20, 300)


def scream(k):
    length = 2.1
    high = voice([(0, 380), (0.08, 1150 + 90 * k), (0.5, 980), (0.8, 1250), (1, 420)], length, 1.6, ((900, 1.0), (1900, 1.0), (3600, 0.8)))
    low = voice([(0, 90), (0.2, 150), (1, 60)], length, 1.4)
    torn = unit(band(noise(length), 1800, 7000)) * 0.35
    out = (high + low * 0.8 + torn) * shape(length, [(0, 0), (0.04, 1), (0.7, 0.85), (1, 0)])
    return cave(np.tanh(out * 2.2), 0.3, 1.6)


def growl(k):
    length = 1.5
    out = voice([(0, 58 + 5 * k), (0.4, 74), (1, 42)], length, 1.5) * shape(length, [(0, 0), (0.2, 1), (0.6, 0.7), (1, 0)])
    return cave(np.tanh(out * 1.6), 0.25, 0.8)


def hurt(k):
    length = 0.6
    out = voice([(0, 300 + 40 * k), (0.2, 520), (1, 140)], length, 1.5) * shape(length, [(0, 0), (0.06, 1), (1, 0)])
    return cave(np.tanh(out * 1.8), 0.25, 0.7)


def death(_):
    length = 3.0
    out = voice([(0, 900), (0.15, 1100), (0.5, 420), (1, 34)], length, 1.8) * shape(length, [(0, 0), (0.05, 1), (0.6, 0.8), (1, 0)])
    return cave(np.tanh(out * 2), 0.4, 2.0)


def snuff(_):
    out = unit(band(noise(0.7), 1200, 8000)) * np.exp(-time(0.7) * 9)
    return cave(out, 0.2, 0.5)


def chase(_):
    """Twelve seconds that loop: a drone, a pulse and strings too close to each other."""
    length = 12.0
    t = time(length)
    whole = lambda hz: 2 * np.pi * round(hz * length) / length * t
    drone = np.sin(whole(41.2)) + 0.7 * np.sin(whole(43.7)) + 0.5 * np.sin(whole(82.4))
    strings = sum(np.sin(whole(hz) + 0.9 * np.sin(whole(5.5))) for hz in (311.1, 329.6, 466.2, 493.9))
    strings *= 0.5 + 0.5 * np.sin(whole(0.25) - np.pi / 2)
    pulse = np.zeros(len(t))
    for i in range(32):
        hit = np.sin(sweep([(0, 88), (1, 40)], 0.3)) * np.exp(-time(0.3) * 14) * (1.0 if i % 4 == 0 else 0.55)
        start = int(i * length / 32 * RATE)
        pulse[start : start + len(hit)] += hit
    return drone * 0.35 + strings * 0.13 + pulse * 1.1


SOUNDS = {
    "breath": (breath, 3, "It breathes", "Ça respire"),
    "whisper": (whisper, 4, "Whispers", "Des murmures"),
    "step": (step, 5, "Bare footsteps", "Des pas nus"),
    "knock": (knock, 2, "Something knocks", "Quelque chose frappe"),
    "heart": (heart, 1, "Your heart beats", "Ton cœur bat"),
    "scream": (scream, 2, "It screams", "Ça hurle"),
    "growl": (growl, 3, "It growls", "Ça grogne"),
    "hurt": (hurt, 3, "It is hurt", "Ça a mal"),
    "death": (death, 1, "It dies", "Ça meurt"),
    "snuff": (snuff, 1, "A light goes out", "Une lumière s'éteint"),
    "chase": (chase, 1, "It is coming", "Ça arrive"),
}


def main():
    folder = ROOT / f"assets/{ID}/sounds"
    folder.mkdir(parents=True, exist_ok=True)
    listed = {}
    for name, (make, count, _, _) in SOUNDS.items():
        files = []
        for k in range(count):
            data = (unit(make(k)) * 0.89 * 32767).astype("<i2").tobytes()
            out = folder / f"{name}_{k + 1}.ogg"
            subprocess.run(
                ["ffmpeg", "-loglevel", "error", "-y", "-f", "s16le", "-ar", str(RATE), "-ac", "1", "-i", "-",
                 "-c:a", "libvorbis", "-q:a", "3", "-map_metadata", "-1", str(out)],
                input=data, check=True,
            )
            files.append({"name": f"{ID}:{name}_{k + 1}", **({"stream": True} if name == "chase" else {})})
        listed[name] = {"subtitle": f"subtitles.{ID}.{name}", "sounds": files}
    (ROOT / f"assets/{ID}/sounds.json").write_text(json.dumps(listed, indent=2) + "\n")


if __name__ == "__main__":
    main()
