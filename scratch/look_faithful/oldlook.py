"""The old STRUTHIO ARCADE renderer in numpy, shader for shader.

A port of arcade/src/render/renderer.mjs (SPRITE_WGSL, POST_WGSL, POST_EMIT_WGSL,
POST_GLOW_WGSL) and bird-inks.mjs, driven by the old game's own instance lists
and textures (exported from the real WebGPU renderer by oldgame/mycapture.mjs).
It exists to pin the old look down exactly, measured against captured frames,
before anything is added to it.
"""
import json
import numpy as np

F = np.float32
W, H = 768, 1152
REF = '/tmp/claude-0/s/975223776811/scratchpad/work/look_faithful/ref_cap'


# ---------------------------------------------------------------- textures
class Tex:
    def __init__(self, ref=REF):
        t = ref + '/textures/'
        self.atlas = np.fromfile(t + 'atlas.rgba', dtype=np.uint8).reshape(2048, 2048, 4)
        self.world = np.fromfile(t + 'world.rgba', dtype=np.uint8).reshape(2304, 1536, 4)
        self.bird = np.fromfile(t + 'bird.rgba', dtype=np.uint8).reshape(1152, 1536, 4)
        self.globe = np.fromfile(t + 'globe.rgba', dtype=np.uint8).reshape(768, 1536, 4)
        self.meta = json.load(open(t + 'metadata.json'))


def smoothstep(e0, e1, x):
    t = np.clip((x - F(e0)) / F(e1 - e0), 0, 1).astype(F)
    return t * t * (F(3) - F(2) * t)


def step(edge, x):
    return (x >= edge).astype(F)


def fract(x):
    return (x - np.floor(x)).astype(F)


def hump(x):
    return F(4) * x * (F(1) - x)


def wave1(x):
    f = fract(x)
    return np.where(f < 0.5, hump(f * F(2)), -hump(f * F(2) - F(1))).astype(F)


def fx_hash(px, py):
    px = np.asarray(px, F); py = np.asarray(py, F)
    p3x = fract(px * F(0.1031)); p3y = fract(py * F(0.1031)); p3z = fract(px * F(0.1031))
    d = p3x * (p3y + F(33.33)) + p3y * (p3z + F(33.33)) + p3z * (p3x + F(33.33))
    p3x = p3x + d; p3y = p3y + d; p3z = p3z + d
    return fract((p3x + p3y) * p3z)


# ---------------------------------------------------------------- materials
GLOBE = (608.0, 254.0, -118.0)
HORIZON = 1682.0


def globe_surface(tex, base, wpx, wpy, moon_phase):
    """The turning moon (colour mode): the disk reads the longitude map."""
    nx = (wpx - F(GLOBE[0])) / F(abs(GLOBE[2])); ny = (wpy - F(GLOBE[1])) / F(abs(GLOBE[2]))
    inside = (wpx < 768.0) & (nx * nx + ny * ny < 1.0)
    if not inside.any():
        return base
    lat = np.arcsin(np.clip(ny, -1, 1))
    lon = np.arcsin(np.clip(nx / np.maximum(np.cos(lat), F(0.0001)), -1, 1))
    gh, gw = tex.globe.shape[:2]
    vy = np.clip(((lat / np.pi + 0.5) * gh).astype(np.int32), 0, gh - 1)
    spin = moon_phase - np.floor(moon_phase)
    ud = (fract((lon / (2 * np.pi) + 0.5 - spin).astype(F)) * gw).astype(np.int32) % gw
    g = tex.globe[vy, ud][..., 1:4].astype(F) / F(255)
    out = base.copy()
    out[inside] = g[inside]
    return out


def arcade_ambient(base, wpx, wpy, t, motion=1.0, parts=None):
    """arcadeAmbient: moving light on the plates (brightness only)."""
    r, g, b = base[..., 0], base[..., 1], base[..., 2]
    t = F(t)
    hi = np.maximum(r, np.maximum(g, b))
    lit = np.clip((hi - F(0.16)) * F(3), 0, 1)
    rear = (wpx <= F(767.0)).astype(F)
    near = F(1) - rear
    dy = np.maximum(wpy - F(HORIZON), F(1))
    gp = hump(fract(np.power(dy, F(0.62)) / F(12) - t / F(90)))
    band = gp ** 10
    floor_mask = rear * step(F(HORIZON + 2), wpy) * smoothstep(HORIZON + 4, HORIZON + 70, wpy)
    grid_gain = floor_mask * band * (F(0.95) * lit + F(0.10))
    h = fx_hash(np.floor(wpx * F(0.1)), np.floor(wpy * F(0.1)))
    gx = wpx - F(GLOBE[0]); gy = wpy - F(GLOBE[1]); g2 = gx * gx + gy * gy
    sky = rear * (wpy <= F(HORIZON - 330)).astype(F)
    star = sky * step(F(0.42), hi) * step(F(20000), g2) * (h <= F(0.55)).astype(F)
    k = h / F(0.55)
    tw = wave1(t / ((F(1.2) + F(2.2) * fract(k * F(7.13))) * F(60)) + fract(k * F(13.7)))
    flash = np.maximum(wave1(t / ((F(7) + F(9) * fract(k * F(3.7))) * F(60)) + fract(k * F(5.1))), 0) ** 14
    star_gain = star * ((F(0.25) + F(0.35) * k) * tw + F(1.2) * flash * (k <= F(0.3)).astype(F))
    city = rear * step(F(HORIZON - 540), wpy) * (wpy <= F(HORIZON + 6)).astype(F) * lit
    cp = hump(fract((F(HORIZON) - wpy) / F(520) - t / F(200)))
    city_gain = city * (F(0.10) * np.sin(t * F(0.020944)) + F(0.85) * cp ** 16)
    gold = near * np.clip((r - b - F(0.20)) * F(3), 0, 1) * (g >= b).astype(F) * step(F(0.35), hi)
    gl = hump(fract(t / F(300) + wpy * F(0.0009) + wpx * F(0.0004)))
    cyan = np.clip((np.minimum(g, b) - r - F(0.12)) * F(3.333), 0, 1)
    sn = hump(fract(t * F(0.0020833) + wpy * F(0.0011111)))
    near_gain = gold * F(0.9) * gl ** 12 + near * F(0.22) * sn ** 10 * cyan
    epoch = np.floor(t / F(450)); lt = t - epoch * F(450)
    h1 = fx_hash(epoch, F(3)); h2 = fx_hash(epoch, F(7)); h3 = fx_hash(epoch, F(11))
    dx = F(1.0 if h3 > 0.5 else -1.0); dyv = F(0.42) + F(0.3) * h2
    n = np.sqrt(dx * dx + dyv * dyv); dx, dyv = dx / n, dyv / n
    hx = F(80) + F(608) * h1 + dx * F(14) * lt; hy = F(120) + F(900) * h2 + dyv * F(14) * lt
    rx = wpx - hx; ry = wpy - hy
    along = -(rx * dx + ry * dyv); perp = np.abs(rx * dyv - ry * dx)
    tail = F(1) - np.clip(along / F(120), 0, 1)
    streak = (sky * step(F(14000), g2) * F(1.0 if fx_hash(epoch, F(1)) <= 0.7 else 0.0) * step(F(0), along) * tail * tail
              * (F(1) - smoothstep(0.6, 2.4, perp)) * smoothstep(0, 6, lt) * (F(1) - smoothstep(38, 50, lt)))
    m = F(motion)
    gain = F(1) + m * (grid_gain + star_gain + city_gain + near_gain)
    if parts is not None:
        parts.update(grid=grid_gain, star=star_gain, city=city_gain, near=near_gain, streak=streak)
    out = base * gain[..., None] + (m * streak * F(1.4))[..., None] * np.array([0.85, 0.92, 1.0], F)
    return out.astype(F)


def island_palette(c):
    """Crimson tips to the GAME OVER red (hue 18), lemon caps 8 degrees to gold."""
    r, g, b = c[..., 0], c[..., 1], c[..., 2]
    mx = np.maximum(r, np.maximum(g, b)); mn = np.minimum(r, np.minimum(g, b))
    d = mx - mn
    ds = np.where(d < 1e-4, F(1), d)
    is_r = mx == r; is_g = (mx == g) & ~is_r
    h = np.where(is_r, (g - b) / ds * F(60), ((b - r) / ds + F(2)) * F(60)).astype(F)
    s = d / np.maximum(mx, F(1e-6))
    lit = smoothstep(0.10, 0.20, mx)
    wr = smoothstep(-48, -32, h) * (F(1) - smoothstep(20, 32, h)) * smoothstep(0.28, 0.45, s) * lit
    wy = smoothstep(34, 42, h) * (F(1) - smoothstep(66, 76, h)) * smoothstep(0.25, 0.40, s) * lit
    h2 = h + (F(18.0) - h) * wr - F(8.0) * wy
    s2 = s * (F(1) - F(0.14) * wr)
    out = np.empty_like(c)
    for i, off in enumerate((5.0, 3.0, 1.0)):
        k = np.mod(F(off) + (h2 + F(360)) / F(60), F(6))
        out[..., i] = mx - mx * s2 * np.clip(np.minimum(k, F(4) - k), 0, 1)
    keep = (d < 1e-4) | ~(is_r | is_g)
    out[keep] = c[keep]
    return out


def arcade_island(c, t, beat=0.0, motion=1.0):
    c0 = island_palette(c)
    r, g, b = c[..., 0], c[..., 1], c[..., 2]
    red = ((r > 0.55) & (g < 0.40) & (r > b * F(1.4))).astype(F)
    core = np.clip((np.minimum(g, b) - r - F(0.15)) / F(0.35), 0, 1) * step(F(0.6), b)
    amp = F(motion) * F(0.04 + 0.08 * beat) * (F(0.75) + F(0.25) * wave1(np.array(F(t) * F(0.0079577), F)))
    return c0 * (F(1) + amp * np.maximum(red, core))[..., None]


BIRD_INKS = [
    dict(shadow=[6, 34, 48], mid=[14, 132, 166], light=[60, 216, 238], highlight=[214, 250, 255], body=[238, 244, 250], bodyMix=0.70, horn=[246, 206, 92], hornMix=1.00),
    dict(shadow=[28, 14, 9], mid=[104, 62, 32], light=[158, 96, 44], highlight=[214, 162, 110], body=[164, 134, 104], bodyMix=0.62, horn=[192, 54, 40], hornMix=0.95),
    dict(shadow=[52, 12, 10], mid=[188, 28, 28], light=[232, 70, 44], highlight=[252, 168, 140], body=[154, 112, 96], bodyMix=0.62, horn=[240, 142, 40], hornMix=0.95),
    dict(shadow=[68, 14, 10], mid=[224, 104, 16], light=[255, 162, 40], highlight=[255, 220, 156], body=[182, 144, 108], bodyMix=0.62, horn=[120, 78, 44], hornMix=0.95),
    dict(shadow=[58, 22, 10], mid=[192, 148, 26], light=[252, 216, 74], highlight=[255, 246, 196], body=[232, 206, 146], bodyMix=0.84, horn=[214, 74, 34], hornMix=0.90),
    dict(shadow=[96, 44, 12], mid=[230, 168, 52], light=[255, 226, 110], highlight=[255, 252, 224], body=[255, 240, 190], bodyMix=0.92, horn=[236, 110, 40], hornMix=0.95),
    dict(shadow=[70, 8, 12], mid=[196, 30, 40], light=[255, 96, 80], highlight=[255, 230, 220], body=[240, 246, 255], bodyMix=0.92, horn=[247, 200, 58], hornMix=1.00),
]
JOUSTER_LOOK = [
    dict(plume=[150, 206, 226], rim=[120, 246, 255]),
    dict(plume=[150, 106, 66], rim=[255, 146, 56]),
    dict(plume=[170, 40, 44], rim=[255, 86, 70]),
    dict(plume=[112, 66, 172], rim=[224, 128, 255]),
    dict(plume=[190, 136, 36], rim=[255, 226, 120]),
    dict(plume=[190, 136, 36], rim=[255, 226, 120]),
    dict(plume=[52, 120, 255], rim=[95, 176, 255]),
]
ARCADE_PLAYER_GLOW = [220, 240, 255]


def v3(rgb):
    return np.array(rgb, F) / F(255)


def bird_ink(c, ink_id, jouster=1.0):
    """birdInk: the livery of a rider (0..1 float rgb in, out)."""
    k = BIRD_INKS[ink_id]; look = JOUSTER_LOOK[ink_id]
    r, g, b = c[..., 0], c[..., 1], c[..., 2]
    mx = np.maximum(r, np.maximum(g, b)); mn = np.minimum(r, np.minimum(g, b))
    d = mx - mn
    sat = np.where(mx > 1e-4, d / np.maximum(mx, F(1e-4)), F(0)).astype(F)
    dd = np.maximum(d, F(1e-5))
    h = ((r - g) / dd + F(4)) * F(60)
    h = np.where(mx == g, ((b - r) / dd + F(2)) * F(60), h)
    h = np.where(mx == r, ((g - b) / dd) * F(60), h)
    h = np.where(h > 180, h - F(360), h).astype(F)
    wF = (F(1) - smoothstep(14, 26, np.abs(h))) * smoothstep(0.30, 0.55, sat)
    horn_hue = smoothstep(16, 24, h) * (F(1) - smoothstep(58, 70, h))
    wH = horn_hue * np.maximum(smoothstep(0.40, 0.55, r - b), smoothstep(0.24, 0.34, g - b)) * (F(1) - wF)
    body_hue = smoothstep(12, 20, h) * (F(1) - smoothstep(62, 72, h))
    wB = smoothstep(0.06, 0.14, sat) * smoothstep(0.08, 0.16, mx) * body_hue * (F(1) - wF) * (F(1) - wH)
    L = r * F(0.2126) + g * F(0.7152) + b * F(0.0722)
    o = c.copy()
    body = np.clip(v3(k['body'])[None, :] * (L / F(0.80))[..., None], 0, 1)
    o = o + (body - o) * (wB * F(k['bodyMix']))[..., None]
    horn = np.clip(v3(k['horn'])[None, :] * (L / F(0.55) * F(0.85))[..., None], 0, 1)
    o = o + (horn - o) * (wH * F(k['hornMix']))[..., None]

    def ramp(t):
        sh, mid, li = v3(k['shadow']), v3(k['mid']), v3(k['light'])
        lowc = sh + (mid - sh) * smoothstep(0.06, 0.5, t)[..., None]
        highc = mid + (li - mid) * smoothstep(0.5, 0.95, t)[..., None]
        return np.where((t < 0.5)[..., None], lowc, highc)

    rmp = ramp(mx)
    feather = rmp + (v3(k['highlight']) - rmp) * (smoothstep(0.2, 0.6, F(1) - sat) * smoothstep(0.6, 1.0, mx))[..., None]
    res = o + (feather - o) * wF[..., None]
    if ink_id == 6:
        wg = wF * smoothstep(0.985, 0.998, mx) * smoothstep(0.72, 0.80, sat)
        res = res + (v3(ARCADE_PLAYER_GLOW) - res) * wg[..., None]
    pl = F(jouster) * (r + g <= 0.002).astype(F) * step(F(0.1), b)
    rm = F(jouster) * step(F(0.9), g) * (r <= 0.1).astype(F) * (b <= 0.1).astype(F)
    plume = v3(look['plume'])[None, :] * (F(0.40) + F(0.95) * b)[..., None]
    res = res + (plume - res) * pl[..., None]
    res = res + (v3(look['rim']) - res) * rm[..., None]
    return np.clip(res, 0, 1).astype(F)


# ---------------------------------------------------------------- sprite pass
CLEAR = (0.027, 0.075, 0.122)


def raster(tex, instances, tick, moon_phase=0.0, motion=1.0, want=None, ambient=True, layer_of=None):
    """The sprite pass: instanced quads with depth test and premultiplied blend,
    on an 8-bit target. Returns the scene as uint8 (H, W, 3). `layer_of(inst)`
    may name a layer for an instance; coverage and colour of each named layer are
    returned as well (the layers a new renderer has for free)."""
    col = np.empty((H, W, 3), F); col[:] = np.round(np.array(CLEAR, F) * 255) / 255
    depth = np.ones((H, W), F)
    layers = {}
    for inst in instances:
        x, y, w, h, sx, sy, sw, sh, z, flags = inst
        if want is not None and not want(inst):
            continue
        x0 = int(np.ceil(x * 3 - 0.5)); x1 = int(np.ceil((x + w) * 3 - 0.5))
        y0 = int(np.ceil(y * 3 - 0.5)); y1 = int(np.ceil((y + h) * 3 - 0.5))
        cx0, cx1, cy0, cy1 = max(x0, 0), min(x1, W), max(y0, 0), min(y1, H)
        if cx0 >= cx1 or cy0 >= cy1:
            continue
        # instance data as setInstances packs it
        if sw >= 0:
            ox, zw = sx, (sw - 1 if sw > 1 else 0)
        else:
            ox, zw = sx - 1, -(-sw - 1)
        zh = sh - 1 if sh > 1 else 0
        u = ((np.arange(cx0, cx1, dtype=np.float64) + 0.5) - x * 3) / (w * 3)
        v = ((np.arange(cy0, cy1, dtype=np.float64) + 0.5) - y * 3) / (h * 3)
        tx = (ox + u * zw + 0.5).astype(F); ty = (sy + v * zh + 0.5).astype(F)
        ix = np.floor(tx).astype(np.int64); iy = np.floor(ty).astype(np.int64)
        m = int(round(flags))
        if m == 8:
            t = tex.world
        elif (2 <= m <= 7) or m == 10:
            t = tex.bird
        else:
            t = tex.atlas
        ix = np.clip(ix, 0, t.shape[1] - 1); iy = np.clip(iy, 0, t.shape[0] - 1)
        px = t[iy[:, None], ix[None, :]].astype(F) / F(255)
        rgb = px[..., :3]; a = px[..., 3]
        if m == 8:
            wpx = np.broadcast_to(tx[None, :], a.shape); wpy = np.broadcast_to(ty[:, None], a.shape)
            rgb = globe_surface(tex, rgb, wpx, wpy, moon_phase)
            if ambient:
                rgb = arcade_ambient(rgb, wpx, wpy, tick, motion)
        elif (2 <= m <= 7) or m == 10:
            rgb = bird_ink(rgb, 6 if m == 10 else m - 2)
        elif m == 11:
            rgb = arcade_island(rgb, tick, 0.0, motion)
        ok = (a >= F(0.0039215686)) & (F(z) <= depth[cy0:cy1, cx0:cx1])
        src = rgb * a[..., None]
        dst = col[cy0:cy1, cx0:cx1]
        out = src + dst * (F(1) - a)[..., None]
        out = np.round(np.clip(out, 0, 1) * 255) / 255
        dst[ok] = out[ok]
        depth[cy0:cy1, cx0:cx1][ok] = F(z)
        if layer_of is not None:
            name = layer_of(inst)
            if name:
                lay = layers.setdefault(name, dict(rgb=np.zeros((H, W, 3), F), a=np.zeros((H, W), F)))
                la = lay['a'][cy0:cy1, cx0:cx1]; lr = lay['rgb'][cy0:cy1, cx0:cx1]
                na = np.where(ok, a + la * (1 - a), la)
                nr = np.where(ok[..., None], src + lr * (F(1) - a)[..., None], lr)
                lay['a'][cy0:cy1, cx0:cx1] = na; lay['rgb'][cy0:cy1, cx0:cx1] = nr
    out = np.round(col * 255).astype(np.uint8)
    return (out, layers) if layer_of is not None else out


# ---------------------------------------------------------------- post pass
def emission(c, pulse):
    r, g, b = c[..., 0], c[..., 1], c[..., 2]
    hi = np.maximum(r, np.maximum(g, b))
    cyan = np.where((b > 0.34) & (g > 0.27) & (b > r * F(1.20)), hi, 0) * F(0.3)
    lava = np.where((r > 0.42) & (g < 0.48) & (r > g * F(1.25)) & (r > b * F(1.45)), hi, 0)
    violet = np.where((b > 0.35) & (r > 0.35) & (g < r * F(0.78)), hi, 0)
    return c * (cyan * pulse[0] + lava * pulse[1] + violet * pulse[2])[..., None]


def rgb2hsv(c):
    r, g, b = c[..., 0], c[..., 1], c[..., 2]
    mx = np.maximum(r, np.maximum(g, b)); d = mx - np.minimum(r, np.minimum(g, b))
    ds = np.where(d > 1e-5, d, F(1))
    hr = (g - b) / ds; hr = np.where(hr < 0, hr + F(6), hr)
    hg = (b - r) / ds + F(2); hb = (r - g) / ds + F(4)
    h = np.where(mx == r, hr, np.where(mx == g, hg, hb))
    h = np.where(d > 1e-5, h, 0).astype(F)
    s = np.where(mx > 1e-5, d / np.maximum(mx, F(1e-5)), 0).astype(F)
    return h * F(60), s, mx


def hsv2rgb(h, s, v):
    out = np.empty(h.shape + (3,), F)
    for i, off in enumerate((5.0, 3.0, 1.0)):
        k = np.mod(F(off) + h / F(60), F(6))
        out[..., i] = v - v * s * np.clip(np.minimum(k, F(4) - k), 0, 1)
    return out


BLUE_DESAT, BLUE_DIM, VIBRANCE = 0.30, 0.12, 0.94


def grade_arcade(c):
    """Cyan and azure pulled to slate blue (hue 218); the rest loses 6% vibrance."""
    h, s, v = rgb2hsv(c)
    w = smoothstep(160, 178, h) * (F(1) - smoothstep(228, 245, h)) * smoothstep(0.10, 0.25, s)
    h = h + (F(218) - h) * w * F(0.85)
    s = s * (F(1) - F(BLUE_DESAT) * w) * F(VIBRANCE)
    v = v * (F(1) - F(BLUE_DIM) * w)
    return hsv2rgb(h, s, v)


EXPOSURE, WHITE = 1.8, 1.6


def tone(x):
    x = x * F(EXPOSURE)
    return x * (F(1) + x / F(WHITE * WHITE)) / (F(1) + x)


def bilinear(img, u, v):
    """A linear, clamp-to-edge sampler; u, v in 0..1."""
    h, w = img.shape[:2]
    x = np.clip(u * w - 0.5, 0, w - 1); y = np.clip(v * h - 0.5, 0, h - 1)
    x0 = np.floor(x).astype(np.int64); y0 = np.floor(y).astype(np.int64)
    x1 = np.minimum(x0 + 1, w - 1); y1 = np.minimum(y0 + 1, h - 1)
    fx = (x - x0).astype(F)[..., None]; fy = (y - y0).astype(F)[..., None]
    return (img[y0, x0] * (1 - fx) * (1 - fy) + img[y0, x1] * fx * (1 - fy) + img[y1, x0] * (1 - fx) * fy + img[y1, x1] * fx * fy).astype(F)


def bloom(c, tick, fx=(1.02, 1.02, 0.96)):
    """POST_EMIT + POST_GLOW: the quarter-size light field (before the 1.8 gain)."""
    h, w = c.shape[:2]
    t = F(int(tick) & 511) * F(0.012271846)
    bw, bh = (w + 3) // 4, (h + 3) // 4
    yy, xx = np.mgrid[0:bh, 0:bw]
    pcx = (xx * 4 + 2).astype(F); pcy = (yy * 4 + 2).astype(F)
    pulse = [F(fx[0]) * (F(0.84) + F(0.16) * np.sin(t + (pcx + pcy) * F(0.018))),
             F(fx[1]) * (F(0.82) + F(0.18) * np.sin(t * F(0.73) + pcy * F(0.025))),
             np.full((bh, bw), F(fx[2]) * (F(0.84) + F(0.16) * np.sin(t * F(1.13))), F)]
    up = [np.repeat(np.repeat(p, 4, 0), 4, 1)[:h, :w] for p in pulse]
    L = c[..., 0] * F(0.2126) + c[..., 1] * F(0.7152) + c[..., 2] * F(0.0722)
    e = emission(c, up) + c * (smoothstep(0.40, 0.90, L) * F(1.0) * (F(0.85) + F(0.15) * up[0]))[..., None]
    emit = e.reshape(bh, 4, bw, 4, 3).sum((1, 3)) * F(0.0625)
    u = ((xx + 0.5) / bw); v = ((yy + 0.5) / bh)
    pu, pv = 1.0 / bw, 1.0 / bh

    def tap(ox, oy):
        return bilinear(emit, u + ox * pu, v + oy * pv)

    def ring(r):
        return tap(r, 0) + tap(-r, 0) + tap(0, r) + tap(0, -r)

    def diag(r):
        return tap(r, r) + tap(-r, r) + tap(r, -r) + tap(-r, -r)

    g = ring(1.5) * F(0.028) + diag(1.25) * F(0.022) + ring(3.75) * F(0.014) + ring(8.25) * F(0.007)
    g = g + (ring(16.0) + diag(11.3)) * F(0.0045)
    return g, emit


def post(scene, tick, quality=2, fx=(1.02, 1.02, 0.96), impact=0.0, bloom_beat=0.0, parts=None):
    """POST_WGSL: halo, bloom, tone, scanline, vignette, the Arcade grade."""
    c = scene.astype(F) / F(255)
    h, w = c.shape[:2]
    if quality == 0:
        return np.round(np.clip(grade_arcade(np.clip(tone(c), 0, 1)), 0, 1) * 255).astype(np.uint8)
    t = F(int(tick) & 511) * F(0.012271846)
    yy, xx = np.mgrid[0:h, 0:w]
    px = xx.astype(F); py = yy.astype(F)
    pulse = [F(fx[0]) * (F(0.84) + F(0.16) * np.sin(t + (px + py) * F(0.018))),
             F(fx[1]) * (F(0.82) + F(0.18) * np.sin(t * F(0.73) + py * F(0.025))),
             np.full((h, w), F(fx[2]) * (F(0.84) + F(0.16) * np.sin(t * F(1.13))), F)]
    em = emission(c, pulse)   # NB: the shader evaluates neighbours with this pixel's pulse
    def shifted(dx, dy):
        ys = np.clip(yy + dy, 0, h - 1); xs = np.clip(xx + dx, 0, w - 1)
        return emission(c[ys, xs], pulse)
    glow = (shifted(2, 0) + shifted(-2, 0) + shifted(0, 2) + shifted(0, -2)) * F(0.068)
    if quality > 1:
        g, _ = bloom(c, tick, fx)
        glow = glow + bilinear(g, (xx + 0.5) / w, (yy + 0.5) / h) * F(1.8)
    glow = glow + em * F(0.10 + impact * 0.10)
    if quality <= 1:
        glow = glow + em * F(0.35)
    glow = glow * F(1.0 + 0.6 * bloom_beat)
    scan = np.where((yy % 3) == 2, F(0.93), F(1.0))
    cu = (xx + 0.5) / w * 2 - 1; cv = (yy + 0.5) / h * 2 - 1
    vig = F(1) - F(0.10) * smoothstep(0.38, 1.12, (cu * cu + cv * cv).astype(F))
    toned = tone(c + glow)
    lit = np.clip(toned * (scan * vig)[..., None], 0, 1)
    if parts is not None:
        parts.update(glow=glow, scan=scan, vig=vig)
    out = grade_arcade(lit)
    return np.round(np.clip(out, 0, 1) * 255).astype(np.uint8)


def psnr(a, b):
    d = a.astype(np.float64) - b.astype(np.float64)
    mse = (d * d).mean()
    return 99.0 if mse == 0 else 10 * np.log10(255 * 255 / mse)


def load_rgba(path):
    return np.fromfile(path, dtype=np.uint8).reshape(H, W, 4)[..., :3]
