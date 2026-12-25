"""Look development, direction "neon" (The cabinet): assets and drawing helpers.

Everything is float32 in 0..1, colour as the game stores it (gamma space,
premultiplied by alpha), so every step here is one the Rust renderer can do
with bytes.
"""
import json
import re
import numpy as np
from PIL import Image

ART = '/home/user/Struthio/arcade/assets/art/'
SCALE = 3
W, H = 768, 1152


def load_rgba(name):
    """A picture as premultiplied float RGBA."""
    a = np.asarray(Image.open(ART + name).convert('RGBA')).astype(np.float32) / 255.0
    a[..., :3] *= a[..., 3:4]
    return a


def load_font():
    src = open('/home/user/Struthio/arcade/src/data/rules.mjs').read()
    m = re.search(r'"font_5x7":(\{.*?\}),"format"', src)
    return json.loads(m.group(1))


FONT = load_font()
MASTERS = json.load(open(ART + 'islands.json'))['masters']


def to_img(rgb):
    return Image.fromarray((np.clip(rgb, 0, 1) * 255 + 0.5).astype(np.uint8))


def save(rgb, path):
    to_img(rgb).save(path)


def clip_rect(dst_shape, x, y, w, h):
    """The part of a w by h rectangle at x, y that lies on the destination."""
    x0, y0 = max(x, 0), max(y, 0)
    x1, y1 = min(x + w, dst_shape[1]), min(y + h, dst_shape[0])
    if x1 <= x0 or y1 <= y0:
        return None
    return x0, y0, x1, y1


def over(dst, src, x, y, gain=1.0):
    """Premultiplied source over an RGB destination: src + dst * (1 - alpha).
    A sprite may hold light with no alpha (it adds) and alpha with no light
    (it darkens): one blit does scrim, glow and body together."""
    r = clip_rect(dst.shape, x, y, src.shape[1], src.shape[0])
    if not r:
        return
    x0, y0, x1, y1 = r
    s = src[y0 - y:y1 - y, x0 - x:x1 - x]
    d = dst[y0:y1, x0:x1]
    if gain != 1.0:
        s = s * gain
    d[...] = s[..., :3] + d * (1.0 - s[..., 3:4])


def add(dst, src, x, y, gain=1.0):
    """Light added to an RGB destination."""
    r = clip_rect(dst.shape, x, y, src.shape[1], src.shape[0])
    if not r:
        return
    x0, y0, x1, y1 = r
    dst[y0:y1, x0:x1] += src[y0 - y:y1 - y, x0 - x:x1 - x, :3] * gain


def nearest(src, w, h):
    """Stretch by picking pixels, as the first-light paste does."""
    ys = (np.arange(h) * src.shape[0] // h)
    xs = (np.arange(w) * src.shape[1] // w)
    return src[ys][:, xs]


def area(src, w, h):
    """Resample by area (box filter), premultiplied."""
    chans = [Image.fromarray(src[..., c]).resize((w, h), Image.BOX) for c in range(src.shape[2])]
    return np.stack([np.asarray(c) for c in chans], axis=-1)


def blur(a, radius):
    """Three passes of a box blur of the given radius, each way: near enough a Gaussian."""
    if radius <= 0:
        return a
    out = a.astype(np.float32)
    k = 2 * radius + 1
    for axis in (0, 1):
        for _ in range(3):
            pad = [(0, 0)] * out.ndim
            pad[axis] = (radius + 1, radius)
            c = np.cumsum(np.pad(out, pad, mode='edge'), axis=axis, dtype=np.float64)
            n = out.shape[axis]
            hi = np.take(c, np.arange(k, k + n), axis=axis)
            lo = np.take(c, np.arange(0, n), axis=axis)
            out = ((hi - lo) / k).astype(np.float32)
    return out


def dilate(mask, r):
    """Grow a mask by r pixels (square)."""
    out = mask.copy()
    for _ in range(r):
        p = np.pad(out, 1)
        out = np.maximum.reduce([p[1:-1, 1:-1], p[:-2, 1:-1], p[2:, 1:-1], p[1:-1, :-2], p[1:-1, 2:],
                                 p[:-2, :-2], p[:-2, 2:], p[2:, :-2], p[2:, 2:]])
    return out


def dilate4(mask, r):
    """Grow a mask by r pixels (diamond)."""
    out = mask.copy()
    for _ in range(r):
        p = np.pad(out, 1)
        out = np.maximum.reduce([p[1:-1, 1:-1], p[:-2, 1:-1], p[2:, 1:-1], p[1:-1, :-2], p[1:-1, 2:]])
    return out


def hexrgb(h):
    h = h.lstrip('#')
    return np.array([int(h[i:i + 2], 16) for i in (0, 2, 4)], np.float32) / 255.0


def lum(rgb):
    return rgb[..., 0] * 0.2126 + rgb[..., 1] * 0.7152 + rgb[..., 2] * 0.0722


def smooth(e0, e1, x):
    t = np.clip((x - e0) / (e1 - e0), 0, 1)
    return t * t * (3 - 2 * t)
