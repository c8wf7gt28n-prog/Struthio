"""Every frame of a bird, packed on one sheet with its index."""
import json, sys, time
from multiprocessing import Pool
from bird import *

STROKES, LAGS, TILTS, YAWS, STRIDES = 11, 3, 9, 5, 8

def wings(k, lag, spread=1.0):
    stroke = mix(HIGH, LOW, k / (STROKES - 1))
    return (stroke, .45, -.70) if lag == 0 else (stroke, 0, 0) if lag == 1 else (stroke, 0, .5)

def tilted(i):
    """From a stoop to straight up; past a steep climb the wings open to both sides."""
    a = mix(-.35, 1.15, i / (TILTS - 1)); up = ease((a - .60) / .4)
    return dict(tilt=a, neck=.6 * up, open=1.25 * up, head=.12 * up - .1 * ease(-a * 3), fan=.3 + .5 * up)

def frames():
    f = {}
    for t in range(TILTS):
        for l in range(LAGS):
            for k in range(STROKES):
                w = wings(k, l); f[f"fly/{t}/{l}/{k}"] = Pose(near=w, far=w, **tilted(t))
    for y in range(1, YAWS + 1):
        for k in range(STROKES):
            w = wings(k, 1); f[f"turn/{y}/{k}"] = Pose(tilt=.2, near=w, far=w, yaw=y / YAWS * math.pi / 2)
    f["stand"] = replace(STAND, bill=.25); f["blink"] = replace(STAND, lid=1, bill=.25); f["cheer"] = replace(STAND, bill=1, head=.18)
    for i in range(STRIDES):
        a = i / STRIDES * 2 * math.pi
        f[f"walk/{i}"] = replace(STAND, tilt=.42, bill=.25, step=(5.5 * math.cos(a), max(0, 3.2 * math.sin(a)), -5.5 * math.cos(a), max(0, -3.2 * math.sin(a))),
                                 head=.05 * math.sin(2 * a))
    for k in range(4):      # wings coming in after a landing, legs down
        w = (mix(.9, -1.0, k / 3), mix(.1, .8, k / 3), 0); f[f"land/{k}"] = replace(STAND, near=w, far=w, bill=.5)
    for k in range(STROKES):  # feet let down
        w = wings(k, 1); f[f"brake/{k}"] = Pose(tilt=.62, neck=.5, near=w, far=w, legs=.35, tail=-.4, fan=1)
    return f

if __name__ == "__main__":
    t = time.time(); f = frames()
    with Pool(4) as p: ims = p.map(draw, f.values(), 4)
    W = 1024; x = y = row = 0; index = {}; cells = []
    for name, im in sorted(zip(f, ims), key=lambda q: -q[1].getbbox()[3] + q[1].getbbox()[1]):
        b = im.getbbox(); w, h = b[2] - b[0], b[3] - b[1]
        if x + w + 1 > W: x, y, row = 0, y + row + 1, 0
        cells.append((im.crop(b), x, y)); index[name] = [x, y, w, h, b[0] - MID[0], b[1] - MID[1]]
        x += w + 1; row = max(row, h)
    S = Image.new("RGBA", (W, y + row)); [S.paste(c, (a, b)) for c, a, b in cells]
    S.save("pidgin.png"); S.save("pidgin.webp", lossless=True, quality=100, method=6)
    json.dump(index, open("pidgin.json", "w"), separators=(",", ":"))
    print(len(f), "frames", S.size, round(time.time() - t, 1), "s")
