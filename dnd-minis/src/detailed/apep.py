"""Apep (Apophis), Large, 50 mm base: the giant serpent of chaos of Egyptian myth, enemy of the sun
god Ra, who lies in wait to swallow the sun as it passes through the underworld. It is shown here as
it is in the temple texts: a great snake coiled on the desert floor, stabbed with five knives, rearing
its head with the jaws open.

Built on the Giant Poisonous Snake (`giant_snake.py`) in its 25 mm frame and scaled x1.9 onto the 50 mm
base (as the Thunderbird is). Changes:
- Body: a longer, heavier serpent: one and a half turns of flat coil spiralling inward round the base,
  the neck rising from the middle in an S. The keeled scales, ventral scutes and viper head with
  fangs, slit pupils and supraocular plates come from the snake, the gape a little narrower.
- Tail: the rattle is replaced by a plain tapering tip.
- Knives: five knives driven into the coils, blades sunk into the back, crossguards and grips
  standing out at varied angles.

Base (rocky): the snake's pebbles and the skull it guards, scaled with it.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere
from detailed import giant_snake as gs
from detailed.kobold import catmull

SCALE = 1.9
META = {"name": "Apep", "diam": 50.0, "size": "L", "height": 24.0, "color": (96, 84, 70)}
TAGS = {"category": "monster", "race": "apep", "creature_type": "monstrosity", "role": "serpent of chaos",
        "weapons": ["bite"], "gear": ["knives", "skull"], "armor": "scales",
        "features": ["serpent", "coils", "fangs", "open mouth", "stabbed with knives"], "pose": "coiled, head reared to strike"}
FIG_TOP = None
KNIVES = (0.14, 0.27, 0.41, 0.55, 0.68)  # positions along the body (fraction of its length)


def body_path(H):
    ctrl = [(9.6, -6.6, H + 1.2), (10.6, -3.6, H + 1.25)]
    a0 = math.radians(-20)
    n = 30
    for j in range(n + 1):
        t = j / n
        a = a0 + t * math.radians(520)  # counter-clockwise from above, outer ring inward
        r = 10.9 - 6.2 * t
        ctrl.append((r * math.cos(a), r * math.sin(a), H + 1.35 + 0.2 * t))
    end = np.array(ctrl[-1])
    ctrl += [(end[0] * 0.5, end[1] * 0.5 + 0.6, H + 3.8), (0.2, 2.6, H + 7.0), (0.4, 3.0, H + 10.0),
             (0.3, 1.4, H + 12.4), (0.1, -0.6, H + 13.4), (0.0, -2.0, H + 13.4)]
    P, s = gs._resample(catmull(ctrl, 10), 0.25)
    L = s[-1]

    def radius(sv):
        sv = np.asarray(sv, float)
        tail = 0.45 + 1.15 * gs._ss(0.0, 26.0, sv)
        body = 0.28 * gs._ss(20.0, 40.0, sv) * (1 - gs._ss(60.0, L - 14.0, sv))
        neck = -0.55 * gs._ss(L - 26.0, L - 6.0, sv)
        head = 0.14 * gs._ss(L - 2.0, L, sv)
        return tail + body + neck + head
    return P, s, radius


def tail_tip(ops, tip, axis, up):
    ops.add(Cone(tip - axis * 0.6, tip + axis * 1.3, 0.45, config.r_feature(0.16)), 0.2)


def knife_ops(c, down, side, rng):
    """Knife with its blade sunk along `down` at the body surface point c."""
    rf = config.r_feature
    up = -down
    fl = np.cross(up, side)
    M = np.stack([side, fl, up], 1)
    ops = [("add", Box(c + up * 0.2, np.array([0.55, rf(0.14) + 0.02, 1.2]), 0.05, M), 0.03),  # blade stub showing
           ("add", Box(c + up * 1.5, np.array([1.25, 0.3, 0.22]), 0.08, M), 0.04),  # crossguard
           ("add", Cone(c + up * 1.6, c + up * 4.1, 0.36, 0.32), 0.04),  # grip
           ("add", Sphere(c + up * 4.35, 0.5), 0.05)]  # pommel
    for t in (2.2, 2.9, 3.6):
        ops.append(("add", Ellipsoid(c + up * t, (0.42, 0.42, 0.14), M), 0.03))  # grip rings
    return ops


def build(seed=4711):
    global FIG_TOP
    R50, H50, R_top50 = base_dims(50.0)
    _, H, R_top = base_dims(25.0)
    rng = np.random.default_rng(seed)
    empty = lambda D, kind, seed=0: (None, H)  # noqa: E731

    class _Base:
        def __add__(self, other):
            return other

    orig = (gs.body_path, gs._rattle, gs.textured_base, dict(gs.META))
    try:
        gs.body_path, gs._rattle = body_path, tail_tip
        gs.textured_base = lambda D, kind, seed=0: (_Base(), H)
        fig = gs.build(seed)
    finally:
        gs.body_path, gs._rattle, gs.textured_base = orig[:3]
        gs.META.clear()
        gs.META.update(orig[3])
    # ---- knives along the coils
    P, s, radius = body_path(H)
    T, U, S = gs._frames(P)
    L = s[-1]
    ops = []
    for j, u in enumerate(KNIVES):
        i = int(np.searchsorted(s, u * L))
        tilt = rng.uniform(-28, 28)
        side = gs._n(np.cross(T[i], (0, 0, 1.0)))
        down = np.array([0, 0, -1.0])
        down = gs._n(down * math.cos(math.radians(tilt)) + T[i] * math.sin(math.radians(tilt)) + side * rng.uniform(-0.25, 0.25))
        c = P[i] - down * radius(s[i]) * 0.85
        ops += knife_ops(c, down, side, rng)
    kf = Field((-R_top - 2, -R_top - 2, H - 0.5), (R_top + 2, R_top + 2, H + 12.0), config.vox(0.07))
    kf.apply_ops(ops)
    fig = fig + kf.to_manifold()
    FIG_TOP = float((fig.bounding_box()[5] - H) * SCALE)
    fig = fig.translate((0, 0, -H)).scale((SCALE, SCALE, SCALE)).translate((0, 0, H50))
    base, _ = textured_base(50.0, "rocky", seed=seed)
    return base + fig


def measure_height(m):
    """Top of the reared head above the base top."""
    return FIG_TOP
