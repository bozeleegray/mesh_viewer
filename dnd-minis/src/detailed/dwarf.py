"""Shared dwarf kit for the Dwarf Cleric (#22) and the Dwarf Fighter (#23), Medium, 25 mm base.

Proportions: a short, broad figure (torso x0.84, legs x0.58, arms x0.8, shoulder and hip span x1.22, a large
head) that stands about 23 mm from sole to crown. Parts: a dwarven face (heavy brow ridge, deep-set eyes, a big
bulbous nose with nostril wings, broad cheekbones, bushy eyebrows), drooping moustache wings with hair
grooves, a bearded jaw mass with strand grooves, a braid with metal beard rings, heavy boots with a
reinforced toe cap and an instep strap, a rounded riveted skull cap (no nasal bar: the face stays fully
visible) and a wide belt with a large buckle.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""

import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone
from detailed.biped import grad
from detailed.canine import _n
from detailed.human import add_strap, surface_ring


def wide_belt(f, J):
    """Wide belt with a large buckle (tongue across the hole), laid on the current surface. Returns the
    belt points."""
    s, pel, Rp = J["s"], J["pelvis"], J["Rp"]
    width = config.fdm_min(1.15, 1.5)
    wc = np.array([pel[0], pel[1], pel[2] + 1.45 * s])
    belt = surface_ring(f, wc, Rp @ np.array([0, 0.12, 1.0]), Rp @ np.array([0, -1.0, 0]), 0.4, n=48, out=0.1, t_max=7.0)
    add_strap(f, belt, wc, width, config.fdm_min(0.45, 1.0), k=0.1)
    if belt:
        front = min(belt, key=lambda q: q @ (Rp @ np.array([0, 1.0, 0])))
        nq = grad(f, front)
        uu = _n(np.cross((0, 0, 1.0), nq))
        Mb = np.stack([uu, np.cross(nq, uu), nq], 1)
        f.add(Box(front + nq * 0.3, (1.0, 0.85, config.fdm_min(0.25, 0.5)), 0.12, Mb), k=0.05)
        f.sub(Box(front + nq * 0.5, (0.6, 0.45, 0.25), 0.06, Mb), k=0.03)
        f.add(Cone(front + nq * 0.35 - uu * 0.7, front + nq * 0.35 + uu * 0.7, config.r_feature(0.14)), k=0.03)
    return belt


