"""Pidgin as an arcade sprite: seen from the side, drawn large and brought
down to hard pixels. x is ahead, y is up, one unit is one pixel of the sprite."""
import math
from dataclasses import dataclass, replace
import numpy as np
from PIL import Image, ImageDraw
from scipy.ndimage import distance_transform_edt as edt, gaussian_filter as blur

SS, N = 6, 136
MID = (66, 72)
hexa = lambda h: np.array([h >> 16 & 255, h >> 8 & 255, h & 255], float)
mix = lambda a, b, t: a + (b - a) * t
ease = lambda t: (lambda u: u * u * (3 - 2 * u))(min(1, max(0, t)))
INK = hexa(0x10142E)
# Five steps of each color, from the shade to the light.
RAMP = dict(
    grey=(0x2F3555, 0x4A5478, 0x6E7A9C, 0x98A4C0, 0xC6D0E0),
    pale=(0x7A7F9E, 0xA3A9C2, 0xCDD2E0, 0xECEEF4, 0xFFFFFF),
    teal=(0x0A4A5E, 0x0C7480, 0x16A69C, 0x4FD6B8, 0xA8F4D4),
    plum=(0x3A1E68, 0x5A2E96, 0x8446BE, 0xB070DC, 0xDCA8F4),
    blue=(0x0A2270, 0x0F3AA8, 0x1A58DC, 0x3F82F4, 0x86B6FF),
    gold=(0x9A5A0C, 0xD08A14, 0xFFC220, 0xFFDC5C, 0xFFF3B0),
    cream=(0x8A7480, 0xBCA49C, 0xE6D2BC, 0xF8ECD8, 0xFFFFFF),
    bill=(0x9A3E0C, 0xD8641A, 0xFF9426, 0xFFB84A, 0xFFE09A),
    foot=(0x7E2A12, 0xBA4418, 0xF0661E, 0xFF8E44, 0xFFBE84),
    taupe=(0x3A3350, 0x5E5470, 0x857A92, 0xAA9FB0, 0xCDC3CC),
    dark=(0x1C2040, 0x2C3254, 0x424A70, 0x626C92, 0x8C96B8),
)
RAMP = {k: np.array([hexa(c) for c in v]) for k, v in RAMP.items()}
PALETTE = np.concatenate([*RAMP.values(), [hexa(0xFFFFFF), hexa(0x0B0A18), hexa(0xA8480C), hexa(0xE88A1C), hexa(0x8E1830), hexa(0xF07080)]])


@dataclass
class Pose:
    tilt: float = 0.0     # the body's rise
    neck: float = 0.0     # head carried: 0 ahead, 1 up over the breast
    head: float = 0.0     # the head's own tilt
    near: tuple = (1.0, 0.0, 0.0)  # wing: stroke, fold, lag of the hand
    far: tuple = (1.0, 0.0, 0.0)
    tail: float = 0.0
    fan: float = 0.4
    bill: float = 0.5
    lid: float = 0.0
    legs: float = 1.0     # 1 trailed, 0 standing
    step: tuple = (0, 0, 0, 0)
    yaw: float = 0.0      # a quarter turn faces us
    open: float = 0.0     # the wings alone, turned the same way


def turn(p, a, o=(0, 0)):
    c, s = math.cos(a), math.sin(a)
    p = np.asarray(p, float) - o
    return np.stack([p[..., 0] * c - p[..., 1] * s, p[..., 0] * s + p[..., 1] * c], -1) + o


def curve(pts, closed=True, n=10):
    p = np.asarray(pts, float); k = len(p); out = []
    for i in range(k if closed else k - 1):
        a, b, c, d = (p[(i + j) % k] if closed else p[min(k - 1, max(0, i + j))] for j in (-1, 0, 1, 2))
        t = np.linspace(0, 1, n, endpoint=False)[:, None]
        out.append(.5 * (2*b + (c-a)*t + (2*a-5*b+4*c-d)*t**2 + (3*b-a-3*c+d)*t**3))
    return np.concatenate(out + ([] if closed else [p[-1:]]))


class Canvas:
    def __init__(self):
        self.rgb = np.zeros((N * SS, N * SS, 3)); self.a = np.zeros((N * SS, N * SS))

    def mask(self, pts):
        im = Image.new("L", (N * SS, N * SS))
        q = np.stack([(pts[:, 0] + MID[0]) * SS, (MID[1] - pts[:, 1]) * SS], -1)
        ImageDraw.Draw(im).polygon([tuple(x) for x in q], fill=255)
        return np.asarray(im) > 127

    def fill(self, m, ramp, tone, dim=0.0):
        """Paints where `m` is, `tone` from 0 (shade) to 1 (light)."""
        r = RAMP[ramp] if isinstance(ramp, str) else ramp
        k = np.clip((np.broadcast_to(tone, m.shape)[m] * 5).astype(int), 0, 4)
        c = r[k]
        self.rgb[m] = mix(c, hexa(0x1A2350), dim); self.a[m] = 1

    def round(self, m, deep):
        """How the light from above and ahead falls on a rounded shape."""
        ys, xs = np.where(m)
        t = np.zeros(m.shape)
        if not len(ys): return t
        d = deep * SS; w = int(d) + 4
        y0, y1, x0, x1 = max(0, ys.min()-w), ys.max()+w, max(0, xs.min()-w), xs.max()+w
        s = m[y0:y1, x0:x1]
        h = np.minimum(edt(s), d) / d
        h = blur(np.sqrt(1 - (1 - h) ** 2) * d, SS * .7)
        gy, gx = np.gradient(h)
        n = np.sqrt(gx**2 + gy**2 + 1)
        t[y0:y1, x0:x1] = (-gx * .38 * 1 + gy * .72 + .58) / n
        return t * .78 + .10


def feather(c, lay, root, ang, length, width, ramp, tone, edge, dim=0.0, tip=None):
    """A feather of the wing's own plane, laid where the wing is: rounded at
    its end, light along one edge and dark along the other."""
    way = np.array([math.cos(ang), math.sin(ang)]); side = np.array([-way[1], way[0]])
    u = np.linspace(0, 1, 14)
    w = np.interp(u, [0, .15, .6, .86, .96, 1], [.6, .85, 1, .8, .42, .0]) * width / 2
    line = np.asarray(root, float) + way * (u * length)[:, None]
    strip = lambda a, b, k=slice(None): lay(np.concatenate([(line + side * a[:, None])[k], (line + side * b[:, None])[k][::-1]]))
    m = c.mask(strip(w, -w))
    c.fill(m, ramp, tone, dim)
    if tip: c.fill(c.mask(strip(w, -w, u > .70)), tip[0], tip[1], dim)
    c.fill(c.mask(strip(w, w - 1.0)) & m, *edge, dim)
    c.fill(c.mask(strip(-w + .75, -w)) & m, "taupe", .05, dim)


def wing(c, p, at, state, near):
    """A wing in its own plane, outward and toward the tail, turned about the
    shoulder by the stroke and seen from a little above and ahead."""
    stroke, fold, lag = state
    dim = 0 if near else .40
    sgn = -1 if near else 1
    face = max(p.yaw, p.open)
    cf, sf = math.cos(face), math.sin(face)
    B = p.tilt * mix(.75, .12, ease(p.tilt))
    def see(ahead, up, out):
        x, toward = ahead * cf + out * sgn * sf, ahead * sf - out * sgn * cf
        return np.array([x + .30 * out * sgn * cf, up - .36 * toward * (1 - .6 * sf)])
    def span(th): return see(-.26 * math.sin(th) * math.copysign(1, th) - .10, math.sin(th), math.cos(th))
    o_arm, o_hand = span(stroke), span(stroke + lag)
    side = see(-.97, .10 - .22 * math.sin(stroke), -.10)
    q = o_arm / max(.55, np.linalg.norm(o_arm)) * .88
    r = mix(side, np.array([-q[1], q[0]]) * (1 if near else -1), ease(sf * 1.1))
    O = lambda a, b: mix(a, b, fold)
    A = [math.radians(O(18, 82)), math.radians(O(-20, -52)), math.radians(O(8, 86))]
    L = [9.5, 12.5, 9.5]
    J = [np.zeros(2)]
    for a, l in zip(A, L): J.append(J[-1] + l * np.array([math.cos(a), math.sin(a)]))
    sh, el, wr, ti = J
    def lay(q):
        q = np.atleast_2d(q); x = q[:, :1]; y = q[:, 1:]
        inner = np.minimum(x, 14); outer = np.maximum(x - 14, 0)
        return at + turn(inner * o_arm + outer * mix(o_arm, o_hand, 1.0) + y * r, B)
    P = lambda a, b, u: a + (b - a) * u
    rad = math.radians
    shut = rad(88)
    edge = ("cream", .72)
    for i in range(7):
        u = i / 6
        feather(c, lay, P(el, wr, u), O(rad(mix(108, 82, u)), shut), mix(16, 20, u), 6.0, "taupe", .42 + .2 * (i % 2), edge, dim)
    for i in range(7):
        u = i / 6
        feather(c, lay, P(wr, ti, u), O(rad(mix(80, 5, u ** .85)), shut), mix(21, 24, math.sin(u * 2.5)), 5.2, "taupe", .42 + .2 * (i % 2), edge, dim, ("taupe", .22))
    for i in range(13):
        u = i / 12
        q = P(el, wr, u / .6) if u < .6 else P(wr, ti, (u - .6) / .4)
        feather(c, lay, q, O(rad(mix(106, 14, max(0, u - .35) / .65)), shut), mix(11.5, 12.5, u), 4.4, "cream", .50 + .2 * (i % 2), ("pale", .95), dim)
    for i in range(12):
        u = i / 11
        q = P(el, wr, u / .6) if u < .6 else P(wr, ti, (u - .6) / .4 * .9)
        feather(c, lay, q, O(rad(mix(104, 18, max(0, u - .35) / .65)), shut), 7.2, 4.2, "grey", .46 + .2 * (i % 2), ("grey", .9), dim)
    bone = curve([sh, el, wr, ti], False, 12)
    k = np.linspace(0, 1, len(bone)); w = np.interp(k, [0, .3, .7, 1], [4.6, 3.6, 2.4, .9])
    d = np.gradient(bone, axis=0); d /= np.linalg.norm(d, axis=1, keepdims=True); nn = np.stack([-d[:, 1], d[:, 0]], -1)
    m = c.mask(lay(np.concatenate([bone + nn * w[:, None], (bone - nn * (w * .7)[:, None])[::-1]])))
    c.fill(m, "grey", c.round(m, 2.6) + .22, dim)


def draw(p):
    c = Canvas()
    cy, sy = math.cos(p.yaw), math.sin(p.yaw)
    long = math.hypot(cy, .68 * sy)
    B = lambda q: turn(np.asarray(q, float) * [long, 1], p.tilt * cy)
    # the far wing, in the shade
    wing(c, p, B([6.0, 7.5]) + [6 * math.sin(max(p.yaw, p.open * .6)), 0], p.far, False)
    # the tail: a fan of feathers
    for i in range(5):
        a = math.pi + p.tail + (i - 2) * mix(.07, .20, p.fan)
        feather(c, lambda q: q, B([-13, 1.2]), a + p.tilt, 16.5, 5.4, "taupe", .36 + .2 * (i % 2), ("cream", .6), .0, ("taupe", .2))
    # feet
    for s, dim in ((1, .3), (0, 0)):
        leg(c, p, B, s, dim)
    # the body: an egg, its point to the tail
    egg = curve(B([[-19, 2.5], [-13, 8.5], [-3, 11.5], [8, 10.5], [15, 5], [15.5, -3], [9, -10], [-1, -12], [-11, -8], [-17, -2]]))
    m = c.mask(egg); t = c.round(m, 9)
    c.fill(m, "cream", t + .10)
    up = m & c.mask(curve(B([[-21, 14], [16, 16], [16, 6], [2, 4], [-9, 3], [-22, 0]])))
    c.fill(up, "grey", t)
    # the neck, from the breast to the head
    hc = turn(np.array([mix(20.5, 13.5, p.neck) * cy, mix(12.5, 19.5, p.neck) + 1.5 * sy]), p.tilt * cy * mix(1, .8, p.neck))
    b0, b1 = B([1, 9.5]), B([14.5, -6])
    mid0, mid1 = (b0 + hc) / 2 + B([-1.5, 2]) - B([0, 0]), (b1 + hc) / 2 + B([3.2, -1.2]) - B([0, 0])
    way = hc - B([8, 1]); way /= np.linalg.norm(way); sd = np.array([-way[1], way[0]])
    b0, b1, low_ = mix(b0, np.array([-8.5, 8]), sy), mix(b1, np.array([8.5, 8]), sy), mix(B([5, -4]), np.array([0, -5.5]), sy)
    neck = curve([b0, mid0, hc + sd * 8, hc + way * 3, hc - sd * 8.4, mid1, b1, low_])
    nm = c.mask(neck); nt = c.round(nm, 8)
    yy, xx = np.mgrid[0:N * SS, 0:N * SS] / SS
    X, Y = xx - MID[0], MID[1] - yy
    far = (X - hc[0]) * way[0] + (Y - hc[1]) * way[1] + .9 * np.sin(((X - hc[0]) * sd[0] + (Y - hc[1]) * sd[1]) * 1.55)
    def throat():
        c.fill(nm, "plum", nt + .06)
        c.fill(nm & (far > mix(-13, -11, sy)), "teal", nt + .06)
    if sy < .35: throat()
    # the vest: blue, bound in yellow
    vest = curve(B(mix(np.array([[-7.5, 12.5], [0, 13], [3.5, 10.5], [5.8, 2], [10.5, -5.5], [12, -9.5], [5, -13], [-3, -13.5], [-8.5, -10], [-9.5, 0]]),
                       np.array([[-20, 11], [0, 15], [20, 11], [22, 2], [20, -5], [14, -9], [5, -10], [-5, -10], [-14, -9], [-22, 0]]), ease(sy * 1.3))))
    vm = c.mask(vest) & m
    c.fill(vm, "blue", t + .03)
    rim = lambda mm, w: mm & (edt(mm) < w * SS)
    body_edge = edt(m) < 1.0 * SS
    line = vm & (edt(c.mask(vest)) < 1.75 * SS)
    c.fill(line, "gold", t + .12)
    tag = c.mask(B(np.array([[2.6, -4.0], [7.2, -5.0], [6.6, -7.4], [2.0, -6.4]])))
    c.fill(tag & vm, "pale", .9)
    if sy >= .35: throat()
    # the head
    H = lambda q: turn(np.asarray(q, float), (p.tilt * .45 + p.head) * cy) + hc
    sk = curve(H(mix(np.array([[-10, 1], [-8, 7.5], [-1.5, 11], [6, 9.3], [10, 4], [9.6, -3], [5.5, -8], [-2, -9.3], [-8, -6]]), np.array([[-10.4, 1], [-8, 7.5], [-1, 10.6], [6.4, 8.6], [10.2, 3], [9.8, -3], [5.5, -8.4], [-3, -9.2], [-8.6, -5.5]]), sy)))
    hm = c.mask(sk); ht = c.round(hm, 8)
    c.fill(hm, "grey", ht)
    face = c.mask(curve(H(mix(np.array([[-4, -2], [-1, 3], [4, 5.5], [11, 5], [12, -4], [6, -10], [-2, -10]]), np.array([[-10, -2], [-8, 3], [0, 5], [8, 3], [11, -4], [6, -10], [-6, -10]]), sy)))) & hm
    c.fill(face, "pale", ht - .06)
    disc = lambda q, rx, ry: ((X - q[0]) / rx) ** 2 + ((Y - q[1]) / ry) ** 2 < 1
    bill = lambda side, front: H(mix(np.array(side, float), np.array(front, float), sy))
    o = p.bill
    eyes = []
    for d in (1.08, -1.08):
        toward = math.sin(p.yaw + d)
        if toward > -.25: eyes.append((mix(8.7, 6.6, sy) * math.cos(p.yaw + d), min(1, max(.3, .42 + toward * .9)), d))
    for ex, wide, d in eyes: eye(c, p, H, disc, X, Y, ex, wide, mix(.85, -.9 * (1 if ex > 0 else -1), sy))
    low = c.mask(curve(bill([[7.5, -2.2], [11.5, -3.0 - 2.2 * o], [14.2, -3.4 - 4.2 * o], [12.0, -5.2 - 4.0 * o], [7.6, -6.0 - 1.0 * o]],
                            [[-3.2, -2.5], [3.2, -2.5], [2.6, -4.5 - 2.6 * o], [0, -5.6 - 3.2 * o], [-2.6, -4.5 - 2.6 * o]])))
    c.fill(low, "bill", .36)
    mouth = c.mask(bill([[7.5, -1.5], [14.5, -1.8], [13.2, -3.4 - 3.0 * o], [8.0, -4.4 - 1.2 * o]],
                        [[-2.4, -2.5], [2.4, -2.5], [1.5, -4 - 2.6 * o], [-1.5, -4 - 2.6 * o]]))
    c.rgb[mouth] = hexa(0x8E1830); c.a[mouth] = 1
    if o > .3:
        c.rgb[c.mask(bill([[8.5, -3.6 - .8*o], [12, -3.0 - 2.2*o], [11.6, -3.9 - 2.6*o], [8.5, -4.6 - 1.2*o]],
                          [[-1.3, -4.6 - .6*o], [1.3, -4.6 - .6*o], [1, -4.2 - 2.4*o], [-1, -4.2 - 2.4*o]]))] = hexa(0xF07080)
    top = c.mask(curve(bill([[7.2, 1.6], [11, 1.4], [15.4, -.8], [17.0, -3.4], [15.4, -3.2], [12, -2.2], [7.4, -2.4]],
                            [[-1.6, 1.4], [1.6, 1.4], [3.4, -1.6], [2.2, -3.2], [0, -4.4], [-2.2, -3.2], [-3.4, -1.6]])))
    c.fill(top, "bill", c.round(top, 2.4) + .16)
    c.fill(c.mask(curve(bill([[6.8, 2.2], [9, 2.8], [10.6, 1.4], [8.6, .6], [6.8, .8]], [[-2, 1.8], [0, 2.4], [2, 1.8], [1.2, .6], [-1.2, .6]]))), "pale", .95)
    # the near wing over all
    wing(c, p, B([2.0, 6.5]) - [8 * math.sin(max(p.yaw, p.open * .6)), 0], p.near, True)
    return pixels(c)


def eye(c, p, H, disc, X, Y, ex, wide, glance):
    E = H([ex, 2.9])
    c.rgb[disc(E, 4.75 * wide, 5.35) & (c.a > 0)] = INK
    white = disc(E, 4.0 * wide, 4.6) & (c.a > 0); c.rgb[white] = hexa(0xFFFFFF)
    I = E + [glance, -.1]
    c.rgb[disc(I, 2.95 * wide, 3.6) & white] = hexa(0xA8480C)
    c.rgb[disc(I + [0, -.9], 2.3 * wide, 2.4) & white] = hexa(0xE88A1C)
    c.rgb[disc(I + [.1, .1], 1.95 * wide, 2.5) & white] = hexa(0x0B0A18)
    c.rgb[disc(I + [-.65, 1.45], 1.0, 1.0) & white] = 255
    if p.lid > 0:
        cut = E[1] + 4.9 - 9.8 * p.lid
        c.fill(disc(E, 4.75 * wide, 5.35) & (Y > cut - .2) & (c.a > 0), "grey", .62)
        arc = E[1] - 1.6 + 2.2 * (1 - ((X - E[0]) / 4.2) ** 2) if p.lid >= 1 else cut
        c.rgb[(abs(X - E[0]) < 4.2 * wide) & (abs(Y - arc) < .7)] = INK
    brow = c.mask(curve(H(np.array([[-4.7, 8.3], [-1.1, 10.2], [3.3, 9.4], [3.1, 8.3], [-.9, 8.9], [-4.1, 7.3]]) * [wide * (1 if ex > -.5 else -1), 1] + [ex, 0])))
    c.rgb[brow & (c.a > 0)] = INK


def leg(c, p, B, s, dim):
    hip = B([-3.0 + 3.4 * s, -9])
    stand = np.array([1.0 + 4.6 * s + p.step[2 * s], -21.5 + p.step[2 * s + 1]])
    trail = hip + turn([-9.5, -2.6], p.tilt)
    foot = mix(stand, trail, p.legs)
    way = mix(np.array([1., 0]), turn([-.93, -.36], p.tilt), p.legs); way /= np.linalg.norm(way)
    sd = np.array([-way[1], way[0]])
    d = foot - hip; d /= np.linalg.norm(d); n = np.array([-d[1], d[0]])
    c.fill(c.mask(np.array([hip + n * 1.5, foot + n * 1.25, foot - n * 1.25, hip - n * 1.5])), "foot", .5, dim)
    for a in (-.42, 0, .42):
        v = way * math.cos(a) + sd * math.sin(a) * mix(.35, 1, p.legs)
        q = foot + v * 5.6; k = np.array([-v[1], v[0]])
        c.fill(c.mask(np.array([foot + k * 1.2, q + k * .9, q + v * .9, q - k * .9, foot - k * 1.2])), "foot", .62 - .2 * (a == 0), dim)


def pixels(c):
    """To hard pixels of few colors, in a line of ink."""
    f = lambda q: q.reshape(N, SS, N, SS, -1).mean((1, 3))
    a = f(c.a)[..., 0]; rgb = f(c.rgb * c.a[..., None]) / np.maximum(a, 1e-6)[..., None]
    on = a > .5
    d = ((rgb[:, :, None] - PALETTE[None, None]) ** 2 * [.9, 1.3, .8]).sum(-1)
    out = np.zeros((N, N, 4), np.uint8)
    out[on, :3] = PALETTE[d.argmin(-1)][on]; out[on, 3] = 255
    g = np.pad(on, 1)
    near = g[:-2, 1:-1] | g[2:, 1:-1] | g[1:-1, :-2] | g[1:-1, 2:]
    out[near & ~on] = [*INK.astype(int), 255]
    return Image.fromarray(out)


DOWN = .46
HIGH, LOW = 1.18, -1.0
def beat(t):
    """Stroke, fold and lag of a wing at `t` of a beat: pressed down spread,
    the hand trailing, and drawn up folded at the wrist."""
    t %= 1
    if t < DOWN:
        u = t / DOWN; return (mix(HIGH, LOW, (1 - math.cos(math.pi * u)) / 2), 0.0, .55 * math.sin(math.pi * u))
    u = (t - DOWN) / (1 - DOWN)
    return (mix(LOW, HIGH, (1 - math.cos(math.pi * u)) / 2), .45 * math.sin(math.pi * u), -.75 * math.sin(math.pi * u))


def flying(t, **k):
    return Pose(**{**dict(tilt=.20, near=beat(t), far=beat(t)), **k})


SHUT = (-1.25, 1.0, 0.0)
STAND = Pose(tilt=.50, neck=.9, legs=0, near=SHUT, far=SHUT, tail=.35, fan=.1)
CLIMB = dict(tilt=1.12, neck=.55, open=1.25, head=.12, fan=.8)
