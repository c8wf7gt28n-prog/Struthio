"""Tempo, beat phase, key and level of the music loop (decoded to mono f32 at 48 kHz)."""
import sys
import numpy as np
from scipy import signal

RATE = 48000
x = np.fromfile(sys.argv[1], dtype=np.float32).astype(np.float64)
print("seconds", len(x) / RATE, "peak", np.abs(x).max(), "rms", np.sqrt(np.mean(x * x)))

# Onset envelope: positive spectral flux, 5 ms hop.
hop, win = 240, 1024
f, t, S = signal.stft(x, RATE, nperseg=win, noverlap=win - hop, boundary=None)
mag = np.abs(S)
flux = np.maximum(mag[:, 1:] - mag[:, :-1], 0).sum(axis=0)
flux = flux - flux.mean()
frame_ms = hop / RATE * 1000
print("frames", len(flux), "frame_ms", frame_ms)

# Tempo by autocorrelation between 60 and 200 bpm.
ac = signal.correlate(flux, flux, mode="full")[len(flux) - 1:]
lags = np.arange(len(ac)) * frame_ms
best = None
for bpm in np.arange(60, 200.5, 0.5):
    lag = 60000 / bpm / frame_ms
    i = int(round(lag))
    v = ac[i]
    if best is None or v > best[0]:
        best = (v, bpm)
print("tempo by autocorrelation", best[1], "bpm")
for bpm in (60, 80, 95.703, 100, 120, 240):
    print("  ac at", bpm, ac[int(round(60000 / bpm / frame_ms))] / ac[0])

# Beat phase: fold the onset envelope on a 500 ms grid.
times = t[1:] * 1000  # ms at the frame centre
for period in (500.0, 250.0, 2000.0):
    bins = 100
    phase = ((times % period) / period * bins).astype(int) % bins
    folded = np.bincount(phase, weights=np.maximum(flux, 0), minlength=bins)
    peak = folded.argmax()
    print(f"fold {period} ms: peak at {peak / bins * period:.1f} ms into the period, sharpness {folded.max() / folded.mean():.2f}")

# Low band (kick) phase.
sos = signal.butter(4, 120, btype="low", fs=RATE, output="sos")
low = signal.sosfilt(sos, x)
env = np.abs(low)
env = signal.resample_poly(env, 1, 48)  # 1 kHz
d = np.maximum(np.diff(env), 0)
tt = np.arange(len(d))
for period in (500, 1000, 2000):
    folded = np.bincount(tt % period, weights=d, minlength=period)
    k = np.convolve(folded, np.ones(5) / 5, mode="same")
    print(f"kick fold {period} ms: peak at {k.argmax()} ms, sharpness {k.max() / k.mean():.2f}")

# Key: chroma from a long FFT, compared with the Krumhansl profiles.
N = 1 << 15
f2, t2, S2 = signal.stft(x, RATE, nperseg=N, noverlap=N // 2, boundary=None)
power = (np.abs(S2) ** 2).mean(axis=1)
chroma = np.zeros(12)
for fr, p in zip(f2, power):
    if 55 <= fr <= 2000:
        midi = 69 + 12 * np.log2(fr / 440)
        chroma[int(round(midi)) % 12] += p
chroma /= chroma.max()
names = ["C", "C#", "D", "D#", "E", "F", "F#", "G", "G#", "A", "A#", "B"]
print("chroma", {n: round(float(c), 2) for n, c in zip(names, chroma)})
major = np.array([6.35, 2.23, 3.48, 2.33, 4.38, 4.09, 2.52, 5.19, 2.39, 3.66, 2.29, 2.88])
minor = np.array([6.33, 2.68, 3.52, 5.38, 2.60, 3.53, 2.54, 4.75, 3.98, 2.69, 3.34, 3.17])
scores = []
for k in range(12):
    scores.append((np.corrcoef(np.roll(major, k), chroma)[0, 1], names[k] + " major"))
    scores.append((np.corrcoef(np.roll(minor, k), chroma)[0, 1], names[k] + " minor"))
for s, n in sorted(scores, reverse=True)[:5]:
    print(f"  {n}: {s:.3f}")

# Tuning: where do the strongest partials sit relative to equal temperament at A440?
strong = np.argsort(power)[-400:]
dev = []
for i in strong:
    fr = f2[i]
    if 100 <= fr <= 2000:
        m = 69 + 12 * np.log2(fr / 440)
        dev.append(m - round(m))
print("median detune of strong partials (semitones)", float(np.median(dev)))
