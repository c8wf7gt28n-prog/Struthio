import sys
from core import *
from world import *
rear = load_rgba('background-rear.webp'); near = load_rgba('background-near.webp')
isl = load_rgba('islands.webp'); riders = load_rgba('jousters.webp')
for tick in (60, 6300):
    s, = states(tick)
    top = s['camera']
    f = np.zeros((H, W, 3), np.float32)
    a, b = rear_rows(top); f[:] = rear[a:b, :, :3]
    a, b = near_rows(top); over(f, nearest(near[a:b], W, H), 0, 0)
    for p in s['platforms']:
        I = Island(isl, p, s['platforms'])
        for wrap in (-256, 0, 256):
            over(f, I.art, (p['x'] + wrap) * 3 - I.ox, screen_y(p['y'], top) - I.oy)
    pl = s['player']
    x, y = rider_xy(pl['x'], pl['y'], top)
    over(f, rider_cell(riders, 0, pl['facing']), x, y)
    save(f, f'out/base_{tick}.png')
