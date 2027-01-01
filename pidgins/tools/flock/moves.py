"""How Pidgin moves: every gesture as a pose at an instant."""
import math
from dataclasses import replace

from model import Pose, mix, smooth

DOWN = 0.44  # the part of a beat in which the wings press down


def beat(t, power=1.0):
    """The wings at `t` of a beat. They press down spread, the hands
    trailing, and come up folded at the wrist."""
    t %= 1
    if t < DOWN:
        u = t / DOWN
        v = math.sin(math.pi * u)
        flap, curl, fold, twist = mix(1.0, -0.62, smooth(u)), 0.50 * v, 0.0, -0.28 * v
        sweep = mix(-0.10, 0.22, smooth(u))
    else:
        u = (t - DOWN) / (1 - DOWN)
        v = math.sin(math.pi * u)
        flap, curl, fold, twist = mix(-0.62, 1.0, smooth(u)), -0.72 * v, 0.40 * v, 0.34 * v
        sweep = mix(0.22, -0.10, smooth(u))
    flap = mix(0.22, flap, power)
    return dict(flap=(flap,) * 2, curl=(curl * power,) * 2, fold=(fold * power,) * 2,
                twist=(twist * power,) * 2, sweep=(sweep,) * 2)


FLY = Pose(pitch=0.20, neck=1, head_pitch=0.04, legs=1, fan=0.45, bill=0.8)


def flying(t, power=1.0, **held):
    return replace(FLY, **beat(t, power), **held)


STAND = Pose()
