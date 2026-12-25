"""Is the beat offset steady along the loop, and what is it to the millisecond?"""
import sys
import numpy as np
from scipy import signal

RATE = 48000
x = np.fromfile(sys.argv[1], dtype=np.float32).astype(np.float64)
sos = signal.butter(2, [6000, 12000], btype="band", fs=RATE, output="sos")
y = signal.sosfiltfilt(sos, x)
step = 12  # quarter-millisecond steps
e = np.sqrt((y * y).reshape(-1, step).mean(axis=1))
d = np.maximum(np.diff(e), 0)
per_ms = 48 // step
peaks, props = signal.find_peaks(d, distance=40 * per_ms, height=d.max() * 0.15)
times = (peaks + 1) / per_ms
thirds = np.array_split(np.arange(len(times)), 4)
for part, idx in enumerate(thirds):
    t = times[idx]
    near = t[(t % 500 > 120) & (t % 500 < 175)] % 500
    print(f"quarter {part + 1} of the loop: {len(near)} on-beat hat onsets, median {np.median(near):.2f} ms, mean {near.mean():.2f}, sd {near.std():.2f}")
near = times[(times % 500 > 120) & (times % 500 < 175)] % 500
print(f"whole loop: median {np.median(near):.2f} ms, mean {near.mean():.2f} ms into each beat of 500 ms")
# The onset detector marks the steepest rise; the transient begins a little earlier.
# Estimate that lead by aligning the mean hat transient.
segs = []
for t in times[(times % 500 > 120) & (times % 500 < 175)][:300]:
    k = int(round(t)) // 500
    start = k * 500 * 48
    seg = y[start: start + 500 * 48]
    if len(seg) == 500 * 48:
        segs.append(np.abs(seg))
mean = np.mean(segs, axis=0).reshape(-1, 24).mean(axis=1)  # half-ms
base = np.median(mean[: 200])
rise = np.argmax(mean > base + 0.1 * (mean.max() - base))
print(f"mean on-beat hat: first rises 10% above the floor at {rise / 2:.1f} ms, peaks at {mean.argmax() / 2:.1f} ms")
