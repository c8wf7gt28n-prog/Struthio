"""Pidgin as a solid thing: body, feathers, vest, wings, tail, feet and face,
built afresh for any pose. x is ahead, y is the bird's left, z is up."""
import math
from dataclasses import dataclass, field

import numpy as np

V = lambda *a: np.array(a, float)
unit = lambda v: v / (np.linalg.norm(v, axis=-1, keepdims=True) + 1e-9)
smooth = lambda t: (lambda u: u * u * (3 - 2 * u))(np.clip(t, 0, 1))
mix = lambda a, b, t: a + (b - a) * t


def rot(axis, angle):
    """A turn about x, y or z."""
    c, s = math.cos(angle), math.sin(angle)
    i = "xyz".index(axis)
    j, k = (i + 1) % 3, (i + 2) % 3
    m = np.eye(3)
    m[j, j] = m[k, k] = c
    m[j, k], m[k, j] = -s, s
    return m


def srgb(h):
    c = np.array([(h >> s & 255) / 255 for s in (16, 8, 0)])
    return np.where(c <= 0.04045, c / 12.92, ((c + 0.055) / 1.055) ** 2.4)


@dataclass
class Look:
    """What one bird wears."""
    crown: int = 0x76809A
    back: int = 0x98A0B4
    belly: int = 0xFBEBD3
    cheek: int = 0xE9EAF2
    high: int = 0x12B5AC
    low: int = 0x9148C4
    vest: int = 0x0F55E6
    trim: int = 0xFFCB1E
    wing: int = 0x8E9BBC
    covert: int = 0xF0E4DA
    quill: int = 0x75655F
    bill: int = 0xFFA51F
    foot: int = 0xFF6A1C
    iris: int = 0xD9690F


@dataclass
class Pose:
    pitch: float = 0.95       # the body's rise from level, in radians
    neck: float = 0.0         # how far the neck reaches out ahead
    head_pitch: float = 0.0   # the head's own, from level
    head_yaw: float = -0.22
    head_roll: float = 0.0
    roll: float = 0.0
    yaw: float = 0.0
    flap: tuple = (-1.25, -1.25)   # left, right: the arm from level
    fold: tuple = (1.0, 1.0)
    sweep: tuple = (0.0, 0.0)
    twist: tuple = (0.0, 0.0)
    curl: tuple = (0.0, 0.0)       # how the hand trails the arm
    tail: float = 0.0
    fan: float = 0.25
    bill: float = 0.8
    lids: float = 0.0
    legs: float = 0.0              # 0 under it, 1 trailed in flight
    step: tuple = (0.0, 0.0, 0.0, 0.0)   # left ahead, up, right ahead, up
    squash: float = 1.0


@dataclass
class Soup:
    """Triangles and quads of one material, with a color at every corner."""
    verts: list = field(default_factory=list)
    faces: list = field(default_factory=list)
    colors: list = field(default_factory=list)
    normals: list = field(default_factory=list)
    extra: list = field(default_factory=list)
    n: int = 0

    def add(self, v, f, c, nrm=None, extra=None):
        v = np.asarray(v).reshape(-1, 3)
        c = np.asarray(c, float)
        c = np.broadcast_to(c if c.ndim < 2 else c.reshape(-1, 3), v.shape)
        self.verts.append(v)
        self.faces.append(np.asarray(f) + self.n)
        self.colors.append(c)
        self.normals.append(np.zeros_like(v) if nrm is None else np.asarray(nrm).reshape(-1, 3))
        self.extra.append(np.zeros(len(v)) if extra is None else np.asarray(extra).ravel())
        self.n += len(v)


def grid(rows, cols, wrap=False):
    i, j = np.meshgrid(np.arange(rows - 1), np.arange(cols if wrap else cols - 1), indexing="ij")
    k = (j + 1) % cols
    return np.stack([i * cols + j, i * cols + k, (i + 1) * cols + k, (i + 1) * cols + j], -1).reshape(-1, 4)


# The spine, from the rump to where the neck goes into the head: along the
# body, above it, and the half width and half depth there.
SPINE = np.array([
    # t,    x,     z,    wide, deep
    [0.00, -0.96, 0.12, 0.03, 0.03],
    [0.06, -0.91, 0.10, 0.22, 0.19],
    [0.18, -0.72, 0.04, 0.50, 0.46],
    [0.34, -0.40, -0.03, 0.73, 0.70],
    [0.50, -0.04, -0.05, 0.80, 0.78],
    [0.64, 0.26, 0.01, 0.74, 0.72],
    [0.78, 0.50, 0.11, 0.62, 0.61],
    [0.90, 0.69, 0.20, 0.56, 0.56],
    [1.00, 0.84, 0.28, 0.52, 0.52],
])
HEAD = V(0.66, 0.655, 0.62)   # half length, half width, half height


class Bird:
    def __init__(self, look, pose):
        self.look, self.pose = look, pose
        self.feathers, self.cloth, self.horn = Soup(), Soup(), Soup()
        self.eye, self.shine, self.mouth = Soup(), Soup(), Soup()
        p = pose
        self.frame = rot("z", p.yaw) @ rot("y", -p.pitch) @ rot("x", p.roll)
        self.turn = rot("z", p.yaw)
        self.spine()
        self.body()
        self.vest()
        self.head()
        self.tail()
        for side in (0, 1):
            self.wing(side)
            self.leg(side)

    # The body ------------------------------------------------------------

    def spine(self):
        """The line of the back, bent at the neck so that the head is carried
        over the breast of a bird that stands and ahead of one that flies."""
        p = self.pose
        s = SPINE.copy()
        bend = mix(0.34, -0.10, smooth(p.neck))
        pts = s[:, 1:3]
        base = np.array([0.18, 0.0])
        out = []
        for t, q in zip(s[:, 0], pts):
            a = bend * smooth((t - 0.5) / 0.5)
            d = q - base
            c, k = math.cos(a), math.sin(a)
            out.append(base + np.array([d[0] * c - d[1] * k, d[0] * k + d[1] * c]) if t > 0.5 else q)
        s[:, 1:3] = out
        fine = np.linspace(0, 1, 121)
        from_t = s[:, 0]
        self.fine = np.stack([hermite(from_t, s[:, k], fine) for k in range(1, 5)], 1)
        d = np.gradient(self.fine[:, :2], axis=0)
        self.along = d / np.linalg.norm(d, axis=1, keepdims=True)

    def at(self, t, a, lift=0.0):
        """A point of the skin: t up the spine, a round it from the breast, by
        the left side to the back. Gives the point, the outward normal and
        the way to the tail."""
        t, a = np.broadcast_arrays(np.asarray(t, float), np.asarray(a, float))
        u = np.clip(t, 0, 1) * 120
        i = np.minimum(u.astype(int), 119)
        w = (u - i)[..., None]
        f = self.fine[i] * (1 - w) + self.fine[i + 1] * w
        g = unit(self.along[i] * (1 - w) + self.along[i + 1] * w)
        sq = self.pose.squash
        ahead = np.stack([g[..., 0], 0 * t, g[..., 1]], -1)
        down = np.stack([g[..., 1], 0 * t, -g[..., 0]], -1)
        left = np.broadcast_to(V(0, 1, 0), down.shape)
        ca, sa = np.cos(a)[..., None], np.sin(a)[..., None]
        wide, deep = f[..., 2:3] / sq, f[..., 3:4] / sq
        c = np.stack([f[..., 0] * sq, 0 * t, f[..., 1]], -1)
        n = unit(down * ca / (deep + 1e-3) + left * sa / (wide + 1e-3))
        pt = c + down * ca * deep + left * sa * wide + n * np.asarray(lift)[..., None]
        m = self.frame.T
        return pt @ m, n @ m, -ahead @ m

    def skin(self, t, a):
        """The plumage of the body at a place."""
        k = self.look
        t, a = np.broadcast_arrays(t, a)
        front = smooth((np.cos(a) + 0.55) / 1.0)[..., None]
        c = mix(srgb(k.back), srgb(k.belly), front)
        t_ = t[..., None]
        white = mix(c, srgb(k.cheek), 0.5)
        c = mix(c, white, smooth((t_ - 0.56) / 0.06) * front)
        edge = 0.06 * np.cos(a)[..., None]
        c = mix(c, srgb(k.low), smooth((t_ + edge - 0.60) / 0.08))
        c = mix(c, srgb(k.high), smooth((t_ + edge * 0.5 - 0.765) / 0.10))
        return c

    def body(self):
        t, a = np.meshgrid(np.linspace(0, 1, 60), np.linspace(0, 2 * np.pi, 48, endpoint=False), indexing="ij")
        v, n, _ = self.at(t, a, -0.015 * np.ones_like(t))
        self.feathers.add(v, grid(60, 48, True), self.skin(t, a).reshape(-1, 3) * 0.72, n)
        rng = np.random.default_rng(7)
        rows = []
        t0 = 0.03
        while t0 < 0.99:
            size = mix(0.23, 0.165, smooth((t0 - 0.35) / 0.4))
            girth = 2 * np.pi * np.interp(t0, SPINE[:, 0], SPINE[:, 3])
            n = max(6, int(girth / (size * 0.36)))
            a0 = (np.arange(n) + 0.5 * (len(rows) % 2)) / n * 2 * np.pi
            rows.append((np.full(n, t0), a0, np.full(n, size)))
            t0 += size * 0.27 / 2.0
        t, a, s = (np.concatenate(k) for k in zip(*rows))
        t = t + rng.normal(0, 0.003, len(t))
        a = a + rng.normal(0, 0.03, len(a))
        bare = self.vest_edge(t, a) < 0.02
        t, a, s = t[bare], a[bare], s[bare]
        v, n, back = self.at(t, a, 0.0 * t)
        c = self.skin(t, a) * rng.normal(1, 0.07, len(t))[:, None]
        self.scales(v, n, back, s, c, lift=0.05 + 0.15 * rng.random(len(t)) ** 4, wide=0.50)

    def scales(self, root, normal, back, size, color, lift=0.11, wide=0.66):
        """Small feathers, each lying over the next toward the tail."""
        side = unit(np.cross(normal, back))
        back = unit(np.cross(side, normal))
        u = np.array([0, 0.25, 0.55, 0.8, 0.95, 1.0])
        w = np.array([0.30, 0.42, 0.5, 0.43, 0.26, 0.05]) * wide
        h = np.broadcast_to(lift, len(root))[:, None] * u * (1 - 0.35 * u) + 0.02
        n = len(root)
        s = size[:, None, None]
        line = root[:, None] + back[:, None] * (u[None, :, None] - 0.25) * s + normal[:, None] * h[:, :, None] * s
        v = np.stack([
            line - side[:, None] * w[None, :, None] * s - normal[:, None] * 0.05 * s,
            line + normal[:, None] * 0.03 * s,
            line + side[:, None] * w[None, :, None] * s - normal[:, None] * 0.05 * s,
        ], 2)
        f = grid(len(u), 3)
        k = len(u) * 3
        f = (f[None] + np.arange(n)[:, None, None] * k).reshape(-1, 4)
        # Darker at the root, light at the tip: a feather reads by its edge.
        shade = np.interp(u, [0, 0.45, 0.85, 1], [0.86, 0.97, 1.04, 1.12])
        c = np.broadcast_to(color[:, None, None] * shade[None, :, None, None], v.shape)
        around = normal[:, None, None] + side[:, None, None] * np.array([-0.12, 0, 0.12])[None, None, :, None] \
            + back[:, None, None] * 0.05 * u[None, :, None, None]
        self.feathers.add(v, f, c.reshape(-1, 3), unit(np.broadcast_to(around, v.shape)))

    # The vest ------------------------------------------------------------

    def vest_edge(self, t, a):
        """How far inside the vest a place is, as a part of the body."""
        t, a = np.broadcast_arrays(np.asarray(t, float), np.asarray(a, float))
        r = np.abs((a + np.pi) % (2 * np.pi) - np.pi)
        neck = mix(0.485, 0.685, smooth(r / 1.0)) - t
        hem = t - mix(0.255, 0.285, smooth(r / 0.5)) + 0.02 * np.cos(2 * r)
        arm = np.hypot((t - 0.545) * 2.6, (r - 1.80) * 0.72) * 0.40 - 0.098
        gap = (r - mix(0.16, 0.012, smooth((t - 0.27) / 0.10))) * 0.25
        return np.minimum(np.minimum(neck, hem), np.minimum(arm, gap))

    def vest(self):
        rows, cols = 220, 320
        t, a = np.meshgrid(np.linspace(0.2, 0.72, rows), np.linspace(0, 2 * np.pi, cols, endpoint=False), indexing="ij")
        e = self.vest_edge(t, a)
        hem = np.exp(-((e - 0.012) / 0.011) ** 2)
        v, n, _ = self.at(t, a, 0.050 + 0.022 * hem)
        trim = smooth((0.026 - e) / 0.004)[..., None]
        c = mix(srgb(self.look.vest), srgb(self.look.trim), trim)
        f = grid(rows, cols, True)
        keep = (e.ravel()[f] > 0).all(1)
        # Snap the cloth's cut edge onto its line, so that no step shows.
        self.cloth.add(v, f[keep], c.reshape(-1, 3), n)
        # A name tag on the left breast.
        ts, as_ = np.meshgrid(np.linspace(0.44, 0.50, 6), np.linspace(0.50, 0.98, 10), indexing="ij")
        v, n, _ = self.at(ts, as_, 0.085)
        self.horn.add(v, grid(6, 10), np.full(3, 0.9), n)
        ts, as_ = np.meshgrid(np.linspace(0.462, 0.478, 3), np.linspace(0.58, 0.90, 10), indexing="ij")
        v, n, _ = self.at(ts, as_, 0.092)
        self.horn.add(v, grid(3, 10), srgb(0x6E7FA8), n)

    # The head ------------------------------------------------------------

    def place(self, q):
        """A point of the head, in the head's own frame, in the world."""
        return self.crown + np.asarray(q) @ self.gaze.T

    def head(self):
        p, k = self.pose, self.look
        self.gaze = self.turn @ rot("z", p.head_yaw) @ rot("y", -p.head_pitch) @ rot("x", p.head_roll)
        tip, _, back = self.at(1.0, 0.0)
        top, _, _ = self.at(1.0, np.pi)
        self.crown = (tip + top) / 2 - back * 0.06 + V(0, 0, 0.13) + self.gaze @ V(0.08, 0, 0.05)

        def skin(d):
            x, y, z = d[..., 0:1], np.abs(d[..., 1:2]), d[..., 2:3]
            c = np.broadcast_to(srgb(k.crown), d.shape)
            pale = smooth((x * 0.75 - z * 0.9 + 0.22) / 0.5)
            c = mix(c, srgb(k.cheek), pale)
            c = mix(c, srgb(k.high), smooth((-z - 0.50 - 0.10 * x) / 0.34))
            brow = np.exp(-(((z - 0.84 + 0.55 * (y - 0.36) ** 2) / 0.055) ** 2)) * smooth((x - 0.25) / 0.3) * np.exp(-((y - 0.40) / 0.24) ** 4)
            return mix(c, srgb(0x2B2F3C), brow * 0.85)

        th, ph = np.meshgrid(np.linspace(0.001, np.pi - 0.001, 40), np.linspace(0, 2 * np.pi, 56, endpoint=False), indexing="ij")
        d = np.stack([np.sin(th) * np.cos(ph), np.sin(th) * np.sin(ph), np.cos(th)], -1)
        self.feathers.add(self.place(d * HEAD * 0.985), grid(40, 56, True), skin(d).reshape(-1, 3) * 0.8, unit(d / HEAD) @ self.gaze.T)
        # Feathers lie back from the bill.
        n = 2600
        i = np.arange(n) + 0.5
        z = 1 - 2 * i / n
        g = i * math.pi * (3 - math.sqrt(5))
        d = np.stack([z, np.sqrt(1 - z * z) * np.cos(g), np.sqrt(1 - z * z) * np.sin(g)], -1)
        eyes = np.minimum(np.linalg.norm(d - unit(self.EYE / HEAD * V(1, 1, 1)), axis=1),
                          np.linalg.norm(d - unit(self.EYE * V(1, -1, 1) / HEAD), axis=1))
        keep = (eyes > 0.36) & (d[:, 0] < 0.965)
        d = d[keep]
        nrm = unit(d / HEAD)
        flow = -V(1, 0, 0.25) + nrm * (nrm @ V(1, 0, 0.25))[:, None]
        rng = np.random.default_rng(3)
        size = mix(0.10, 0.20, smooth((0.6 - d[:, 0]) / 0.8))
        c = skin(d) * rng.normal(1, 0.045, len(d))[:, None]
        self.scales(self.place(d * HEAD), nrm @ self.gaze.T, unit(flow) @ self.gaze.T, size, c, lift=0.05 + 0.16 * rng.random(len(d)) ** 5, wide=0.40)
        self.face()

    EYE = V(0.415, 0.285, 0.155)

    def ball(self, soup, centre, radii, color, turn=None, rows=24, cols=32, keep=None):
        th, ph = np.meshgrid(np.linspace(0.001, np.pi - 0.001, rows), np.linspace(0, 2 * np.pi, cols, endpoint=False), indexing="ij")
        d = np.stack([np.cos(th), np.sin(th) * np.cos(ph), np.sin(th) * np.sin(ph)], -1)
        m = np.eye(3) if turn is None else turn
        v = centre + (d * radii) @ m.T
        n = unit(d / np.asarray(radii)) @ m.T
        f = grid(rows, cols, True)
        if keep is not None:
            f = f[keep(d).ravel()[f].all(1)]
        c = color(d) if callable(color) else np.broadcast_to(color, d.shape)
        soup.add(self.place(v), f, c.reshape(-1, 3), n @ self.gaze.T)

    def face(self):
        k, p = self.look, self.pose
        R = 0.275
        for s in (1, -1):
            e = self.EYE * V(1, s, 1)
            # Each eye looks ahead and a little out.
            m = rot("z", s * 0.50) @ rot("y", -0.04)
            look = unit(V(1, -s * 0.10, 0.02))

            def iris(d, look=look):
                r = np.arccos(np.clip(d @ look, -1, 1))[..., None]
                c = np.broadcast_to(V(0.93, 0.93, 0.96), d.shape)
                ring = mix(srgb(k.iris) * 1.25, srgb(k.iris) * 0.35, smooth((r - 0.40) / 0.24))
                c = mix(c, ring, smooth((0.68 - r) / 0.03))
                return mix(c, V(0.006, 0.005, 0.008), smooth((0.45 - r) / 0.03))

            self.ball(self.eye, e, V(R * 0.92, R * 0.95, R * 1.12), iris, m, 60, 72)
            self.ball(self.shine, e + m @ V(R * 0.86, -s * R * 0.10, R * 0.44), V(0.034, 0.064, 0.074), V(1, 1, 1), m, 10, 14)
            self.ball(self.shine, e + m @ V(R * 0.90, s * R * 0.20, -R * 0.26), V(0.016, 0.030, 0.032), V(1, 1, 1), m, 8, 10)
            # The lids: one from above, which falls, and one from below.
            fall = mix(0.80, -0.42, smooth(p.lids))
            lid = mix(srgb(k.crown), V(0.02, 0.02, 0.03), 0.25)
            shell = V(R * 0.92, R * 0.95, R * 1.12) * 1.06
            self.ball(self.horn, e, shell, lambda d, f=fall: mix(lid, V(0.012, 0.012, 0.02), smooth((f + 0.10 - d[..., 2:3] + 0.05 * d[..., 1:2] * s) / 0.03)),
                      m, 60, 60, keep=lambda d, f=fall: d[..., 2] - 0.05 * d[..., 1] * s > f)
            rise = mix(-0.90, -0.40, smooth(p.lids))
            self.ball(self.horn, e, shell * 0.995, srgb(k.cheek) * 0.8, m, 40, 40, keep=lambda d, f=rise: d[..., 2] < f)
        self.bill()

    def bill(self):
        """Two halves of horn that hinge at the cheek, and the tongue."""
        k, p = self.look, self.pose
        root = V(0.54, 0, -0.10)
        for up in (1, -1):
            open_ = (0.16 if up > 0 else -0.80) * p.bill
            m = rot("y", -open_)
            u, a = np.meshgrid(np.linspace(0, 1, 18), np.linspace(0, np.pi, 20), indexing="ij")
            length = 0.43 if up > 0 else 0.35
            wide = mix(0.235, 0.014, u ** 1.35) * np.sqrt(np.clip(1.001 - u ** 5, 0, 1))
            tall = mix(0.165 if up > 0 else 0.085, 0.02, u ** 1.2) * np.sqrt(np.clip(1.001 - u ** 6, 0, 1))
            hook = -0.10 * u ** 2.4 if up > 0 else 0.03 * u ** 2
            v = np.stack([u * length, np.cos(a) * wide, up * np.sin(a) * tall + hook], -1)
            n = np.stack([0.35 * u + 0.1, np.cos(a) * 1.0, up * np.sin(a)], -1)
            c = mix(srgb(k.bill), srgb(k.bill) * V(0.95, 0.62, 0.5), smooth((u[..., None] - 0.55) / 0.5))
            f = grid(18, 20)
            self.horn.add(self.place(root + v @ m.T), f, c.reshape(-1, 3), unit(n) @ m.T @ self.gaze.T)
            inside = v * V(0.985, 0.93, 0.25) + V(0, 0, 0)
            self.mouth.add(self.place(root + inside @ m.T), f, srgb(0x8E1420), None)
            if up < 0:
                self.ball(self.mouth, root + m @ V(0.13, 0, -0.005), V(0.13, 0.075, 0.03), srgb(0xF0606A), m, 14, 18)
        # The cere, pale over the bill.
        for s in (1, -1):
            self.ball(self.horn, root + V(0.045, s * 0.055, 0.145), V(0.075, 0.065, 0.045), srgb(0xF6EEE6), rot("y", 0.35), 14, 16)

    # Wings and tail ------------------------------------------------------

    def quill(self, root, way, normal, length, width, color, tip, bend=0.0, blunt=0.5, lift=0.0, thick=1.0):
        """Flight feathers: blades with a shaft, each bent along its length."""
        n = len(root)
        u = np.linspace(0, 1, 12)
        side = unit(np.cross(normal, way))
        L = np.broadcast_to(length, n)[:, None, None]
        W = np.broadcast_to(width, n)[:, None, None]
        prof = np.interp(u, [0, 0.1, 0.4, 0.75, 0.9, 0.97, 1], [0.35, 0.6, 0.95, 1.0, 0.82, 0.5, 0.12]) * 0.5
        curve = (np.broadcast_to(bend, n)[:, None] * u[None] ** 2)[..., None]
        line = root[:, None] + way[:, None] * u[None, :, None] * L + normal[:, None] * (curve * L + lift)
        across = np.array([-1, -0.5, 0, 0.5, 1.0])
        camber = np.array([-0.16, -0.03, 0.03, -0.03, -0.16])
        v = line[:, :, None] + side[:, None, None] * (across[None, None, :, None] * prof[None, :, None, None] * W[..., None]) \
            + normal[:, None, None] * (camber[None, None, :, None] * prof[None, :, None, None] * W[..., None])
        f = grid(12, 5)
        f = (f[None] + np.arange(n)[:, None, None] * 60).reshape(-1, 4)
        t = smooth((u - 0.45) / 0.55)[None, :, None, None]
        c = mix(np.broadcast_to(color, (n, 3))[:, None, None], np.broadcast_to(tip, (n, 3))[:, None, None], t)
        edge = np.array([1.35, 1.0, 0.80, 0.95, 1.18])[None, None, :, None]
        c = np.broadcast_to(c * edge * np.interp(u, [0, 0.9, 1], [0.8, 1.05, 1.35])[None, :, None, None], v.shape)
        nn = unit(normal[:, None, None] + side[:, None, None] * across[None, None, :, None] * 0.35)
        self.feathers.add(v, f, c.reshape(-1, 3), np.broadcast_to(nn, v.shape))

    def wing(self, side):
        p, k = self.pose, self.look
        s = 1 if side == 0 else -1
        fold, flap = p.fold[side], p.flap[side]
        curl, sweep, twist = p.curl[side], p.sweep[side], p.twist[side]
        root, out, _ = self.at(0.60, s * mix(1.95, 1.72, fold), -0.06 + 0.10 * fold)
        ahead = self.frame @ V(1, 0, 0)
        left = self.frame @ V(0, s, 0)
        up = self.frame @ V(0, 0, 1)
        # In the plane of the wing: outward along the arm, and toward the tail.
        ang = lambda a, b: mix(math.radians(a), math.radians(b), fold)
        A = [ang(22, 96), ang(-22, -38), ang(6, 104)]
        bones = [0.46, 0.64, 0.50]
        joints = [np.zeros(2)]
        for a, length in zip(A, bones):
            joints.append(joints[-1] + length * np.array([math.cos(a), math.sin(a)]))
        joints = np.array(joints)
        fore = math.cos(sweep), math.sin(sweep)

        def lay(q):
            """From the plane of the wing out to where the stroke carries it:
            the point, and the outward, rearward and upward ways there."""
            q = np.atleast_2d(q)
            x, y = q[:, 0] * fore[0] + q[:, 1] * fore[1], -q[:, 0] * fore[1] + q[:, 1] * fore[0]
            reach = np.clip(x, 0, None)
            e = flap + curl * smooth(reach / 1.5) * 1.0
            e0 = flap + curl * smooth(reach / 3.0) * 0.55
            o = left * np.cos(e)[:, None] + up * np.sin(e)[:, None]
            o0 = left * np.cos(e0)[:, None] + up * np.sin(e0)[:, None]
            w = -left * np.sin(e)[:, None] + up * np.cos(e)[:, None]
            tw = twist * smooth(0.35 + reach / 1.5)
            r = -ahead * np.cos(tw)[:, None] - w * np.sin(tw)[:, None]
            w = w * np.cos(tw)[:, None] - ahead * np.sin(tw)[:, None]
            return root + o0 * x[:, None] + r * y[:, None], o, r, w

        def fan(q, angles, length, width, color, tip, lift, bend=0.0, under=False):
            pt, o, r, w = lay(q)
            a = angles + sweep * -1.0
            way = o * np.cos(a)[:, None] + r * np.sin(a)[:, None]
            n = w if not under else -w
            # Each vane overlaps the next like slates.
            self.quill(pt + w * lift[:, None] * (1 if not under else -1), unit(way), n, length, width, color, tip, bend if not under else -bend)

        def between(a, b, t):
            return a[None] + (b - a)[None] * t[:, None]

        sh, el, wr, tip = joints
        wing, covert, quill = srgb(k.wing), srgb(k.covert), srgb(k.quill)
        # Primaries fan from the hand, secondaries trail the forearm.
        n1, n2 = 10, 10
        t1, t2 = np.linspace(0, 1, n1), np.linspace(0.02, 1, n2)
        spread1 = np.radians(mix(84, 4, t1 ** 0.9))
        spread2 = np.radians(mix(104, 86, t2))
        shut1, shut2 = np.radians(mix(96, 101, t1)), np.radians(mix(100, 97, t2))
        a1, a2 = mix(spread1, shut1, fold), mix(spread2, shut2, fold)
        L1 = mix(0.98, 1.24, np.sin(np.pi * np.clip(t1 * 0.86, 0, 1))) * mix(1, 0.92, fold)
        L2 = mix(0.74, 0.98, t2) * mix(1, 0.95, fold)
        q1, q2 = between(wr, tip, t1), between(el, wr, t2)
        load = -curl * 0.22 + 0.05
        for under in (False, True):
            d = 0.62 if under else 1.0
            lift = lambda n, z, step=0.004: z + step * np.arange(n)[::-1]
            fan(q2, a2, L2, 0.27, quill * 1.35 * d, quill * d, lift(n2, 0.004), load, under)
            fan(q1, a1, L1, 0.235, quill * 1.25 * d, quill * 0.72 * d, lift(n1, 0.006), load, under)
            for length, width, z, col, back in (
                (0.56, 0.24, 0.045, mix(quill, covert, 0.55), 0.00),
                (0.40, 0.20, 0.070, covert, -0.02),
                (0.27, 0.17, 0.095, mix(covert, wing, 0.6), -0.05),
                (0.17, 0.14, 0.115, wing, -0.075),
            ):
                m1, m2 = 11, 15
                u1, u2 = np.linspace(0, 1, m1), np.linspace(-0.55, 1, m2)
                b1 = mix(np.radians(mix(86, 16, u1)), np.radians(99), fold)
                b2 = mix(np.radians(mix(100, 88, np.clip(u2, 0, 1))), np.radians(98), fold)
                g1 = between(wr, tip, u1)
                g2 = np.where((u2 >= 0)[:, None], between(el, wr, np.clip(u2, 0, 1)), between(el, sh, np.clip(-u2 / 0.55, 0, 1) * 0.85))
                g1, g2 = g1 + np.array([0, back]), g2 + np.array([0, back])
                tone = d * 0.95
                fan(g2, b2, length, width, col * 0.9 * tone, col * 1.08 * tone, lift(m2, z * 0.8, 0.0015), 0.02, under)
                fan(g1, b1, length * mix(1.0, 0.82, u1), width * 0.9, col * 0.9 * tone, col * 1.08 * tone, lift(m1, z * 0.8 + 0.003, 0.0015), 0.02, under)
        # The arm itself, a soft leading edge under small feathers.
        t = np.linspace(0, 1, 34)
        path = np.array([[np.interp(x, [0, 0.3, 0.68, 1], joints[:, i]) for i in (0, 1)] for x in t])
        ker = np.array([1, 2, 3, 2, 1]) / 9
        pad = np.pad(path, ((2, 2), (0, 0)), "edge")
        path = np.stack([np.convolve(pad[:, i], ker, "valid") for i in (0, 1)], 1)
        pt, o, r, w = lay(path)
        rad = np.interp(t, [0, 0.15, 0.5, 0.8, 1], [0.15, 0.17, 0.125, 0.09, 0.03])
        a = np.linspace(0, 2 * np.pi, 16, endpoint=False)
        d = unit(np.gradient(pt, axis=0))
        ns = unit(np.cross(d, w))
        ring = ns[:, None] * np.cos(a)[None, :, None] * 0.95 + w[:, None] * np.sin(a)[None, :, None] * 0.62
        v = pt[:, None] + ring * rad[:, None, None]
        self.feathers.add(v, grid(34, 16, True), wing * 0.95, unit(ring))
        m = 12
        kk, aa = np.meshgrid(np.arange(1, 33), np.arange(m) / m * 2 * np.pi, indexing="ij")
        aa = aa + 0.26 * (kk % 2)
        kk, aa = kk.ravel(), aa.ravel()
        ring = ns[kk] * np.cos(aa)[:, None] * 0.95 + w[kk] * np.sin(aa)[:, None] * 0.62
        rng = np.random.default_rng(11 + side)
        c = mix(wing, covert, 0.12)[None] * rng.normal(1, 0.06, len(kk))[:, None]
        self.scales(pt[kk] + ring * rad[kk][:, None], unit(ring), unit(r[kk] * 0.9 + d[kk] * 0.5), np.full(len(kk), 0.13), c, 0.12)

    def tail(self):
        p, k = self.pose, self.look
        n = 9
        root, _, back = self.at(0.07, np.pi * 0.5)
        root2, _, _ = self.at(0.07, -np.pi * 0.5)
        root = (root + root2) / 2
        left, up = self.frame @ V(0, 1, 0), self.frame @ V(0, 0, 1)
        back = unit(back * math.cos(p.tail) + up * math.sin(p.tail))
        up = unit(np.cross(back, left)) * -1
        if up @ (self.frame @ V(0, 0, 1)) < 0:
            up = -up
        a = np.linspace(-1, 1, n) * mix(0.16, 0.80, p.fan)
        way = back * np.cos(a)[:, None] + left * np.sin(a)[:, None]
        order = -np.abs(np.arange(n) - n // 2) * 0.008
        q = srgb(k.quill)
        nn = np.broadcast_to(up, (n, 3))
        rt = np.broadcast_to(root, (n, 3)) + left * (np.linspace(-1, 1, n) * 0.10)[:, None]
        for flip, d in ((1, 1.0), (-1, 0.7)):
            self.quill(rt + nn * (order + 0.01 * flip)[:, None], way, nn * flip, 0.66, 0.21, srgb(k.back) * 0.95 * d, q * 0.85 * d, 0.03 * flip)
            self.quill(rt + nn * (order * 0.6 + 0.045 * flip)[:, None], way, nn * flip, 0.36, 0.20, srgb(k.back) * d, srgb(k.back) * 1.1 * d, 0.0)

    # Legs ----------------------------------------------------------------

    def tube(self, soup, pts, rad, color, n=12):
        pts, rad = np.asarray(pts, float), np.asarray(rad, float)
        d = unit(np.gradient(pts, axis=0))
        ref = V(0.1, 1, 0.05)
        x = unit(np.cross(d, ref))
        y = np.cross(d, x)
        a = np.linspace(0, 2 * np.pi, n, endpoint=False)
        ring = x[:, None] * np.cos(a)[None, :, None] + y[:, None] * np.sin(a)[None, :, None]
        soup.add(pts[:, None] + ring * rad[:, None, None], grid(len(pts), n, True), color, ring)

    def leg(self, side):
        p, k = self.pose, self.look
        s = 1 if side == 0 else -1
        hip, _, back = self.at(0.30, s * 0.62, -0.10)
        ahead = self.turn @ V(1, 0, 0)
        left = self.turn @ V(0, 1, 0)
        fore, high = p.step[2 * side], p.step[2 * side + 1]
        down = V(0, 0, -1)
        stand = hip * V(1, 1, 0) + V(0, 0, self.floor()) + ahead * (0.10 + fore) + V(0, 0, high)
        trail = hip + unit(back * 0.95 + down * 0.35) * 0.52
        ankle = mix(stand + V(0, 0, 0.07), trail, p.legs)
        lift = smooth(high / 0.3) * 0.9
        toe = unit(mix(ahead * math.cos(lift) + down * math.sin(lift), unit(back + down * 0.55), p.legs))
        knee = (hip + ankle) / 2 - ahead * 0.08 * (1 - p.legs)
        c = srgb(k.foot)
        t = np.linspace(0, 1, 9)[:, None]
        shank = (1 - t) ** 2 * hip + 2 * t * (1 - t) * knee + t ** 2 * ankle
        self.tube(self.horn, shank, np.full(9, 0.062), c * 0.9)
        flat = unit(np.cross(toe, left))
        for a, length in ((-0.50, 0.30), (0.0, 0.35), (0.50, 0.30), (math.pi, 0.17)):
            way = toe * math.cos(a) + left * math.sin(a)
            u = np.linspace(0, 1, 9)
            arch = flat * 0 + np.outer(np.sin(u * np.pi) * 0.035 - u * 0.03, -flat if flat[2] < 0 else flat)
            pts = ankle - V(0, 0, 0.0) + way * (u * length)[:, None] + arch
            r = np.interp(u, [0, 0.15, 0.5, 0.75, 0.86, 1], [0.065, 0.062, 0.050, 0.055, 0.030, 0.004])
            self.tube(self.horn, pts, r, np.where(u[:, None, None] > 0.84, srgb(0x5A2A1A), c) * np.ones((1, 12, 1)))

    def floor(self):
        return -1.36


def hermite(x, y, q):
    """A smooth line through the marks that never overshoots them much."""
    m = np.gradient(y, x)
    i = np.clip(np.searchsorted(x, q) - 1, 0, len(x) - 2)
    h = x[i + 1] - x[i]
    t = (q - x[i]) / h
    return (2 * t**3 - 3 * t**2 + 1) * y[i] + (t**3 - 2 * t**2 + t) * h * m[i] + (-2 * t**3 + 3 * t**2) * y[i + 1] + (t**3 - t**2) * h * m[i + 1]
