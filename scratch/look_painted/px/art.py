"""The game's real art, loaded as float arrays, and the tower's facts."""
import json, re, os, subprocess
import numpy as np
from PIL import Image

ART = '/home/user/Struthio/arcade/assets/art/'
SRC = '/home/user/Struthio/arcade/src/'
HERE = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))

W, H = 768, 1152          # the playfield
SCALE = 3                 # a world pixel is three frame pixels


def load_rgba(name):
    """Straight (not premultiplied) RGBA as float32 0..1."""
    return np.asarray(Image.open(ART + name).convert('RGBA'), dtype=np.float32) / 255.0


def rules():
    src = open(SRC + 'data/rules.mjs').read()
    start = src.index('const RULES=') + len('const RULES=')
    end = src.index(';\nfunction deepFreeze')
    return json.loads(src[start:end])


RULES = rules()
FONT = RULES['font_5x7']

# ---- islands ---------------------------------------------------------------
ISLAND_META = json.load(open(ART + 'islands.json'))['masters']


def island_masters(sheet):
    """Each master fitted to its lip, as the old game does (lipFit)."""
    by_look = {}
    order = ['GROUND', 'STD_01', 'STD_02', 'STD_03', 'STD_04', 'STD_05', 'STD_06', 'STD_07', 'STD_08', 'STD_09']
    metas = {m['id']: m for m in ISLAND_META}
    for look, mid in enumerate(order):
        m = metas[mid]
        x, y, w, h, cap = m['x'], m['y'], m['w'], m['h'], m['capTop']
        a = sheet[y:y + h, x:x + w, 3]
        rows = a[max(0, cap - 1):min(h, cap + 2)]
        cols = np.where((rows >= 128 / 255).any(axis=0))[0]
        l, r = int(cols.min()), int(cols.max()) + 1
        by_look[look] = dict(id=mid, x=x + l, y=y, w=r - l, h=h, cap=cap, box=(x, w))
    return by_look


# ---- the tower -------------------------------------------------------------
def tower():
    src = open(SRC + 'sim/tower.rs').read()
    rings = re.search(r'RING_SETS: \[\[\[i64; 2\]; 6\]; 10\] = \[(.*?)\n\];', src, re.S).group(1)
    sets = []
    for line in rings.strip().splitlines():
        nums = list(map(int, re.findall(r'-?\d+', line)))
        sets.append([(nums[i], nums[i + 1]) for i in range(0, 12, 2)])
    top_y = 360 - 8 * 192
    return dict(ring_sets=sets, gold=(203, top_y + 43), ground_y=336, top_y=top_y, lava_y=352)


TOWER = tower()
CAMERA_BOTTOM, CAMERA_TOP = 336, -2352


def altitude_of_camera(top):
    """0 with the camera on the floor, 1 at the summit."""
    return (CAMERA_BOTTOM - top) / (CAMERA_BOTTOM - CAMERA_TOP)


def screen_y(world_y, top):
    return (world_y * 2 - top) * SCALE


def dump_states(flight, ticks):
    exe = os.path.join(HERE, 'dump/target/debug/look_dump')
    out = subprocess.run([exe, 'state', flight] + [str(t) for t in ticks], capture_output=True, text=True, check=True).stdout
    return [json.loads(line) for line in out.strip().splitlines()]
