"""The four liveries, ported from the old game's bird-inks.mjs and art.mjs (markJousterRims)."""
import numpy as np

# index: 6 the player, 1 BOUNDER, 2 HUNTER, 3 SHADOW (as the old game numbers them)
BIRD_INKS = {
    1: dict(shadow=[28, 14, 9], mid=[104, 62, 32], light=[158, 96, 44], highlight=[214, 162, 110], body=[164, 134, 104], bodyMix=0.62, horn=[192, 54, 40], hornMix=0.95),
    2: dict(shadow=[52, 12, 10], mid=[188, 28, 28], light=[232, 70, 44], highlight=[252, 168, 140], body=[154, 112, 96], bodyMix=0.62, horn=[240, 142, 40], hornMix=0.95),
    3: dict(shadow=[68, 14, 10], mid=[224, 104, 16], light=[255, 162, 40], highlight=[255, 220, 156], body=[182, 144, 108], bodyMix=0.62, horn=[120, 78, 44], hornMix=0.95),
    6: dict(shadow=[70, 8, 12], mid=[196, 30, 40], light=[255, 96, 80], highlight=[255, 230, 220], body=[240, 246, 255], bodyMix=0.92, horn=[247, 200, 58], hornMix=1.00),
}
JOUSTER_LOOK = {
    1: dict(plume=[150, 106, 66], rim=[255, 146, 56]),
    2: dict(plume=[170, 40, 44], rim=[255, 86, 70]),
    3: dict(plume=[112, 66, 172], rim=[224, 128, 255]),
    6: dict(plume=[52, 120, 255], rim=[95, 176, 255]),
}
PLAYER_GLOW = [220, 240, 255]
CLASS_INK = {'PLAYER': 6, 'BOUNDER': 1, 'HUNTER': 2, 'SHADOW': 3}


def smooth(e0, e1, x):
    t = np.clip((x - e0) / (e1 - e0), 0, 1)
    return t * t * (3 - 2 * t)


def mix(a, b, t):
    return a + (b - a) * t


def mark_rims(sheet):
    """Port of markJousterRims on a straight-RGBA float sheet.
    Returns (rgb, alpha, plume_v, outline): plume_v > 0 where the navy plumage is,
    outline = the dark outer outline the old game drops."""
    rgb = sheet[..., :3]
    a8 = np.round(sheet[..., 3] * 255)
    r, g, b = [np.round(rgb[..., i] * 255) for i in range(3)]
    mx = np.maximum(np.maximum(r, g), b)
    solid = a8 >= 128
    h, w = solid.shape

    def clear(dx, dy):
        out = np.ones_like(solid)
        ys = slice(max(0, -dy), h - max(0, dy)); yd = slice(max(0, dy), h - max(0, -dy))
        xs = slice(max(0, -dx), w - max(0, dx)); xd = slice(max(0, dx), w - max(0, -dx))
        out[ys, xs] = ~solid[yd, xd]
        return out
    near_clear = clear(2, 0) | clear(-2, 0) | clear(0, 2) | clear(0, -2)
    outline = solid & (mx <= 17) & near_clear
    plume = solid & ~(mx <= 17) & (r + 20 < b) & (g <= b * 0.8) & (mx >= 38) & (mx <= 158)
    t = np.clip((mx / 255 - 0.10) / 0.35, 0, 1)
    sm = t * t * (3 - 2 * t)
    plume_v = np.where(plume, np.round(40 + 215 * sm) / 255, 0).astype(np.float32)
    return rgb, sheet[..., 3], plume_v, outline


def bird_ramp(k, t):
    sh, mid, li = [np.array(k[n], np.float32) / 255 for n in ('shadow', 'mid', 'light')]
    low = mix(sh, mid, smooth(0.06, 0.5, t)[..., None])
    high = mix(mid, li, smooth(0.5, 0.95, t)[..., None])
    return np.where((t < 0.5)[..., None], low, high)


def bird_ink(rgb, plume_v, ink_id):
    """Port of birdInk (jouster = 1)."""
    k = BIRD_INKS[ink_id]; look = JOUSTER_LOOK[ink_id]
    c = np.where((plume_v > 0)[..., None], np.stack([plume_v * 0, plume_v * 0, plume_v], -1), rgb)
    r, g, b = c[..., 0], c[..., 1], c[..., 2]
    mx = c.max(-1); mn = c.min(-1); d = mx - mn
    sat = np.where(mx > 1e-4, d / np.maximum(mx, 1e-4), 0)
    dd = np.maximum(d, 1e-5)
    h = ((r - g) / dd + 4) * 60
    h = np.where(mx == g, ((b - r) / dd + 2) * 60, h)
    h = np.where(mx == r, ((g - b) / dd) * 60, h)
    h = np.where(h > 180, h - 360, h)
    wF = (1 - smooth(14, 26, np.abs(h))) * smooth(0.30, 0.55, sat)
    horn_hue = smooth(16, 24, h) * (1 - smooth(58, 70, h))
    wH = horn_hue * np.maximum(smooth(0.40, 0.55, r - b), smooth(0.24, 0.34, g - b)) * (1 - wF)
    body_hue = smooth(12, 20, h) * (1 - smooth(62, 72, h))
    wB = smooth(0.06, 0.14, sat) * smooth(0.08, 0.16, mx) * body_hue * (1 - wF) * (1 - wH)
    L = c @ np.array([0.2126, 0.7152, 0.0722], np.float32)
    o = c
    body = np.array(k['body'], np.float32) / 255
    o = mix(o, np.clip(body * (L / 0.80)[..., None], 0, 1), (wB * k['bodyMix'])[..., None])
    horn = np.array(k['horn'], np.float32) / 255
    o = mix(o, np.clip(horn * (L / 0.55)[..., None] * 0.85, 0, 1), (wH * k['hornMix'])[..., None])
    hi = np.array(k['highlight'], np.float32) / 255
    feather = mix(bird_ramp(k, mx), hi, (smooth(0.2, 0.6, 1 - sat) * smooth(0.6, 1.0, mx))[..., None])
    res = mix(o, feather, wF[..., None])
    if ink_id == 6:
        glow = np.array(PLAYER_GLOW, np.float32) / 255
        res = mix(res, glow, (wF * smooth(0.985, 0.998, mx) * smooth(0.72, 0.80, sat))[..., None])
    pl = ((r + g) <= 0.002) & (b >= 0.1)
    plume = np.array(look['plume'], np.float32) / 255
    res = np.where(pl[..., None], plume * (0.40 + 0.95 * b)[..., None], res)
    return np.clip(res, 0, 1)
