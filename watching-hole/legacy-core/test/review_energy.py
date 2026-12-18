"""review_energy.py -- the energy books recomputed by hand from BUILD.md's numbers.

Runs `review_check energy LUX` (built from test/review_check.c) for a 200-lux
and a 500-lux day (eight hours on the back, 08:00-16:00; the face lit 07:00-23:00;
one look at 21:05 each evening, far 4 s and near 4 s) and checks every number
the core prints against arithmetic done here, independently, with BUILD.md's
figures:

    partial change 3 uAh, full cleanse 12 uAh, sleep 280 uAh a day charged by
    the hour, harvest 0.19 uAh per lux-hour on the back; the day's budget set
    aside in order: cover frames (door + wide view = 3 + 12), her walk's floor
    (12 changes), looks at most a third of the day's changes, the rest to her walk.

Two things are not in BUILD.md and are taken from core/energy.c's own comment:
the budget is yesterday's harvest less a day's sleep plus a 45 uAh loan while the
cell holds 20,000 uAh or more (day one: 150 uAh), and the look's warning flash is
priced as one partial change.

    python3 -I test/review_energy.py build/review_check
"""
import subprocess
import sys
from fractions import Fraction

PARTIAL, FULL, FLASH = 3, 12, 3
SLEEP_DAY = 280
HARVEST = Fraction(19, 100)          # uAh per lux-hour
HOURS_LIT = 8
LOAN, LOAN_MIN, FLOOR_STORE, DAY1 = 45, 20000, 840, 150
WALK_FLOOR, LOOK_DIV = 12, 3
SHIP = 60000


def sleep_hour(h):
    """The core's per-hour charge for hour h: 280 split over 24 hours, integers."""
    return SLEEP_DAY * (h + 1) // 24 - SLEEP_DAY * h // 24


def split(b):
    """The day's budget b set aside in BUILD.md's order. Returns cover, walk, look."""
    cover = PARTIAL + FULL if b >= PARTIAL + FULL else 0
    r = b - cover
    floor_changes = min(WALK_FLOOR, r // PARTIAL)
    r -= floor_changes * PARTIAL
    look_changes = min((b // PARTIAL) // LOOK_DIV, r // PARTIAL)
    look = look_changes * PARTIAL
    r -= look
    return cover, floor_changes * PARTIAL + r, look


def parse(text):
    days = {}
    for line in text.splitlines():
        w = line.split()
        if not w or w[0] != 'day':
            continue
        d = int(w[1])
        kv = dict(zip(w[3::2], (int(x) for x in w[4::2])))
        days.setdefault(d, {})[w[2]] = kv
    return days


def check(binary, lux):
    out = subprocess.run([binary, 'energy', str(lux)], capture_output=True, text=True, check=True).stdout
    days = parse(out)
    bad = 0
    harvest = lux * HOURS_LIT * HARVEST
    assert harvest.denominator == 1, harvest
    harvest = int(harvest)
    print(f'{lux} lux for {HOURS_LIT} h on the back: by hand {lux} x {HOURS_LIT} x 0.19 = {harvest} uAh a day')
    store = SHIP
    yest_in = 0
    for d in sorted(days):
        s, e = days[d]['start'], days[d]['end']
        costs = PARTIAL * e['partial'] + FULL * e['full'] + FLASH * e['flash']
        if d == 0:
            budget = DAY1
            first_hour = 7                  # the life starts at 07:00
        else:
            budget = max(0, yest_in - SLEEP_DAY) + (LOAN if store >= LOAN_MIN else 0)
            first_hour = 0
        budget = min(budget, max(0, store - FLOOR_STORE))
        cover, walk, look = split(budget)
        sleep_to_2359 = sum(sleep_hour(h) for h in range(first_hour, 23))
        exp = {
            'budget': budget, 'cover': cover, 'look': look, 'yest_in': yest_in,
            'in': harvest, 'out': sleep_to_2359 + costs,
            'changes': e['partial'] + e['full'] + e['flash'],
        }
        got = {
            'budget': s['budget'], 'cover': s['cover'], 'look': s['look'], 'yest_in': s['yest_in'],
            'in': e['in'], 'out': e['out'], 'changes': e['changes'],
        }
        # walk at the start line is after the step that set the books; on day 0
        # that step also paid the first frame (a full cleanse) from the walk
        exp['walk'] = walk - (FULL if d == 0 else 0)
        got['walk'] = s['walk']
        # the store: what the cell held at the start, plus harvest, less sleep and
        # spending up to 23:59 (day 0's first frame is already out of 'start')
        exp_end = s['store'] + harvest - sleep_to_2359 - (costs - (FULL if d == 0 else 0))
        exp['store_end'], got['store_end'] = exp_end, e['store']
        if d + 1 in days:
            exp['next_start'] = e['store'] - sleep_hour(23)
            got['next_start'] = days[d + 1]['start']['store']
        diffs = [k for k in exp if exp[k] != got[k]]
        bad += len(diffs)
        print(f'  day {d}: budget {got["budget"]:3} (cover {got["cover"]}, walk {got["walk"]:3}, look {got["look"]:3}),'
              f' in {got["in"]}, out {got["out"]} = sleep {sleep_to_2359} + {e["partial"]}x3 + {e["full"]}x12'
              f' + {e["flash"]}x3, store {got["store_end"]}: ' + ('matches' if not diffs else
              'DIFFERS ' + ', '.join(f'{k} core {got[k]} hand {exp[k]}' for k in diffs)))
        store = e['store'] - sleep_hour(23)
        yest_in = harvest
    steady = split(max(0, harvest - SLEEP_DAY) + LOAN)
    print(f'  steady day by hand: budget {max(0, harvest - SLEEP_DAY) + LOAN} = {harvest} - {SLEEP_DAY} + {LOAN};'
          f' cover {steady[0]}, walk {steady[1]} ({steady[1] // 3} changes), looks {steady[2]} ({steady[2] // 3} changes);'
          f' surplus before spending {harvest - SLEEP_DAY} uAh')
    return bad


def main():
    binary = sys.argv[1] if len(sys.argv) > 1 else 'build/review_check'
    assert sum(sleep_hour(h) for h in range(24)) == SLEEP_DAY
    bad = check(binary, 200) + check(binary, 500)
    print('rulings figure for 500 lux, 8 h: 0.81 mAh; BUILD.md rate gives', 500 * 8 * HARVEST / 1000, 'mAh')
    print('energy: every number matches BUILD.md by hand' if not bad else f'energy: {bad} numbers differ')
    sys.exit(1 if bad else 0)


if __name__ == '__main__':
    main()
