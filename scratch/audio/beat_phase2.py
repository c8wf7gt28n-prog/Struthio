"""A closer look at the beat grid of the music loop."""
import sys
import numpy as np
from scipy import signal

RATE = 48000
x = np.fromfile(sys.argv[1], dtype=np.float32).astype(np.float64)

def onset_curve(lo, hi):
    sos = signal.butter(2, [lo, hi], btype="band", fs=RATE, output="sos")
    y = signal.sosfiltfilt(sos, x)
    e = np.sqrt((y * y).reshape(-1, 48).mean(axis=1))  # 1 ms
    d = np.maximum(np.diff(e), 0)
    return d

for name, lo, hi in (("hat 6k-12k", 6000, 12000), ("snare 1.5k-4k", 1500, 4000), ("kick 40-150", 40, 150)):
    d = onset_curve(lo, hi)
    # the strongest 600 local maxima at least 40 ms apart
    peaks, props = signal.find_peaks(d, distance=40, height=d.max() * 0.15)
    order = np.argsort(props["peak_heights"])[::-1][:600]
    times = np.sort(peaks[order]) + 1
    hist500 = np.bincount((times % 500) // 10, minlength=50)
    print(name, "strong onsets:", len(times))
    print("  histogram of onset time mod 500 ms in 10 ms bins:")
    print("  " + " ".join(f"{v:3d}" for v in hist500))
    hist2000 = np.bincount((times % 2000) // 125, minlength=16)
    print("  per sixteenth of a 2 s bar (125 ms bins):", " ".join(f"{v:3d}" for v in hist2000))
    print("  first 24 strong onsets (ms):", times[:24].tolist())
