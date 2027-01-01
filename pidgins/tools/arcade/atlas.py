"""Every frame of Pidgin, packed on one sheet with its index.

    python3 tools/arcade/atlas.py assets/art/arcade
"""
import json, math, sys
from functools import partial
from multiprocessing import Pool
from fighter import *

STROKES, LAGS, TILTS, YAWS, STRIDES = 11, 3, 9, 5, 8
SLOPES = (4, 18, 30, 37, 44, 52, 62, 73, 82)   # of the back, from a stoop to straight up

K = 4.0   # texels of the painting to a pixel of the sprite

def frames():
    f = {}
    for k in range(STROKES):
        u = k / (STROKES - 1)
        for t, slope in enumerate(SLOPES):
            for l in range(LAGS): f[f"fly/{t}/{l}/{k}"] = flying(slope, u, l - 1)
        for y in range(1, YAWS + 1): f[f"turn/{y}/{k}"] = turning(y / YAWS, u)
        f[f"brake/{k}"] = flying(64, u, 0, legs=.5, tail=-22)
    f["stand"] = standing(); f["blink"] = standing(lid=1)
    f["cheer"] = standing(calm=False, head=-20, plane=16, near=beat(.12, 0), far=beat(.12, 0))
    for i in range(STRIDES): f[f"walk/{i}"] = walking(i / STRIDES * 2 * math.pi)
    for k, (arm, hand, long) in enumerate(((30, 40, .95), (5, -5, .88), (-15, -40, .78), (-16, -25, .68))):
        t = k / 3; w = Wing(arm, mix(-20, -70, t), hand, mix(-30, -82, t), 10, .9, long, t, .5 * (1 - t))
        f[f"land/{k}"] = standing(calm=k > 1, near=w, far=replace(w, long=long * .9), crouch=(9, 7, 3, 1)[k], plane=mix(20, 76, t))
    return f

if __name__ == "__main__":
    f = frames()
    with Pool(4) as p: ims = p.map(partial(draw, k=K), f.values(), 8)
    MID = Canvas(K).mid; W = 2048; x = y = row = 0; index = {}; cells = []
    for name, im in sorted(zip(f, ims), key=lambda q: q[1].getbbox()[1] - q[1].getbbox()[3]):
        b = im.getbbox(); w, h = b[2] - b[0], b[3] - b[1]
        assert b[0] > 0 and b[1] > 0 and b[2] < im.width and b[3] < im.height, name
        if x + w + 1 > W: x, y, row = 0, y + row + 1, 0
        cells.append((im.crop(b), x, y)); index[name] = [x, y, w, h, b[0] - MID[0], b[1] - MID[1]]
        x += w + 1; row = max(row, h)
    S = Image.new("RGBA", (W, y + row)); [S.paste(c, (a, b)) for c, a, b in cells]
    S.save(f"{sys.argv[1]}/pidgin.webp", lossless=True, quality=100, method=5)
    json.dump(index, open(f"{sys.argv[1]}/pidgin.json", "w"), separators=(",", ":"))
    print(len(f), "frames", S.size, "stands", index["stand"])
