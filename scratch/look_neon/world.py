"""The world as the game lays it out: where the plates, islands, riders, rings
and eggs fall on the 768 by 1152 playfield for a given state and camera."""
import json
import subprocess
import numpy as np
from core import *

DUMP = './dump/target/debug/neon_dump'
DRIFT = {'T07': 10, 'T15': 8, 'T20': 12, 'T25': 10, 'T29': 8, 'T31': 14, 'T35': 8, 'T38': 12, 'T39': 8}
CAM_BOTTOM, CAM_TOP = 336, -2352


def states(*ticks):
    """The game's state at each tick of the recorded climb."""
    out = subprocess.run([DUMP, 'dump', *map(str, ticks)], capture_output=True, text=True, check=True).stdout
    by_tick = {}
    for line in out.splitlines():
        s = json.loads(line)
        by_tick[s['tick']] = s
    return [by_tick[t] for t in ticks]


def rest_of(top):
    """0 at the summit, 1 on the ground: how far down the plates have scrolled."""
    return (top - CAM_TOP) / (CAM_BOTTOM - CAM_TOP)


def rear_rows(top):
    y = int(round(rest_of(top) * 1152))
    return y, y + 1152


def near_rows(top):
    y = int(round(rest_of(top) * 1536))
    return y, y + 768


def screen_y(world_y, top):
    """Frame row of a world height (heights are doubled, then tripled)."""
    return (world_y * 2 - top) * SCALE


def lip_fit(sheet, m):
    """The master trimmed to its walkable lip, as the old game fits it."""
    x, y, w, h, cap = m['x'], m['y'], m['w'], m['h'], m['capTop']
    l, r = w, 0
    for row in range(max(0, cap - 1), min(h - 1, cap + 1) + 1):
        xs = np.nonzero(sheet[y + row, x:x + w, 3] >= 0.5)[0]
        if len(xs):
            l, r = min(l, xs[0]), max(r, xs[-1] + 1)
    return l, r


def clearance(p, platforms):
    """Clear space under an island, in logical pixels (the old game clips art to it)."""
    gap = 1e9
    pa = DRIFT.get(p['id'], 0)
    for q in platforms:
        if q['id'] == p['id'] or q['y'] <= p['y']:
            continue
        qa = DRIFT.get(q['id'], 0)
        for shift in (-256, 0, 256):
            if p['x'] - pa < q['x'] + shift + q['w'] + qa and p['x'] + p['w'] + pa > q['x'] + shift - qa:
                gap = min(gap, (q['y'] - p['y']) * 2 - 4)
    return max(0, gap)


class Island:
    """One island's art, fitted to its platform: a premultiplied sprite and
    where its lip sits inside it."""

    def __init__(self, sheet, p, platforms):
        ground = p['id'] == 'GROUND'
        m = MASTERS[9] if ground else MASTERS[p['look'] - 1]
        l, r = lip_fit(sheet, m)
        self.master, self.lip = m, (l, r)
        width_px = p['w'] * SCALE
        k = width_px / (r - l)                       # frame pixels per master pixel
        rows = m['h'] - m['capTop']
        natural = rows * p['w'] / (r - l)            # logical px
        depth = 38 if ground else min(natural, clearance(p, platforms))
        body_h = max(2, int(round(depth * 3)))
        decor_h = max(1, int(round(m['capTop'] * k)))
        src = sheet[m['y']:m['y'] + m['h'], m['x']:m['x'] + m['w']]
        full_w = int(round(m['w'] * k))
        top_part = area(src[:m['capTop']], full_w, decor_h)
        body = area(src[m['capTop']:], full_w, body_h)
        art = np.concatenate([top_part, body], axis=0)
        if p['mirror']:
            art = art[:, ::-1]
            l = m['w'] - r
        self.art = np.ascontiguousarray(art)
        self.ox = int(round(l * k))                  # lip's left edge inside the sprite
        self.oy = decor_h                            # the walkable row inside the sprite
        self.lip_w = width_px
        self.id = p['id']
        self.ground = ground


def rider_cell(sheet, pose, facing):
    """One 96 px pose from the jouster sheet, mirrored to face left."""
    cx, cy = (pose % 16) * 96, (pose // 16) * 96
    cell = sheet[cy:cy + 96, cx:cx + 96]
    return cell[:, ::-1] if facing < 0 else cell


def rider_xy(body_x, body_y, top):
    """Frame position of a rider's 96 px cell from its subpixel position."""
    x, y = body_x // 256, body_y // 256
    return (x - 1) * SCALE, ((y + 25) * 2 - top - 29) * SCALE


def egg_xy(body_x, body_y, top):
    """Frame position of an egg's 36 px sprite."""
    x, y = body_x // 256, body_y // 256
    yy = (y + 25) * 2 - top - 25
    return int(round((x + 8.5) * SCALE)), int(round((yy + 13.5) * SCALE))
