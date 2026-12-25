"""Where the beats of the music loop fall, measured from the start of the file."""
import sys
import numpy as np
from scipy import signal

RATE = 48000
x = np.fromfile(sys.argv[1], dtype=np.float32).astype(np.float64)

def envelope(band, lo, hi):
    sos = signal.butter(2, [lo, hi], btype="band", fs=RATE, output="sos")
    y = signal.sosfiltfilt(sos, band)  # zero phase
    e = np.abs(signal.hilbert(y[: RATE * 20]))
    return e

# First 20 seconds, kick band, zero-phase so there is no filter delay.
e = envelope(x, 40, 150)
ms = e.reshape(-1, 48).mean(axis=1)  # 1 ms steps
d = np.diff(ms)
thr = d.max() * 0.25
onsets = [i for i in range(1, len(d) - 1) if d[i] > thr and d[i] >= d[i - 1] and d[i] > d[i + 1]]
merged = []
for o in onsets:
    if not merged or o - merged[-1] > 60:
        merged.append(o)
print("kick-band onsets in the first 20 s (ms):", merged[:48])
print("mod 500:", [m % 500 for m in merged[:48]])

# Broadband: energy in 1 ms steps for the first 3 s, to see when sound starts.
p = (x[: RATE * 3] ** 2).reshape(-1, 48).mean(axis=1)
first = np.argmax(p > p.max() * 0.01)
print("first sound above 1% of peak power at", first, "ms; power in first 10 steps of 20 ms:",
      [round(float(v), 5) for v in p.reshape(-1, 20).mean(axis=1)[:12]])

# Whole file: fold a zero-phase broadband onset function on the 500 ms grid at 1 ms resolution.
def fold(lo, hi, period):
    sos = signal.butter(2, [lo, hi], btype="band", fs=RATE, output="sos")
    y = signal.sosfiltfilt(sos, x)
    e = (y * y).reshape(-1, 48).mean(axis=1)
    e = np.sqrt(e)
    d = np.maximum(np.diff(e), 0)
    t = np.arange(len(d)) + 1
    f = np.bincount(t % period, weights=d, minlength=period)
    f = np.convolve(np.concatenate([f[-3:], f, f[:3]]), np.ones(7) / 7, mode="valid")
    return f

for name, lo, hi in (("kick 40-150", 40, 150), ("snare 1.5k-4k", 1500, 4000), ("hat 6k-12k", 6000, 12000), ("mid 200-800", 200, 800)):
    for period in (500, 250):
        f = fold(lo, hi, period)
        order = np.argsort(f)[::-1]
        print(f"{name:14s} fold {period}: peak at {int(f.argmax())} ms (x{f.max() / f.mean():.1f} the mean)")
