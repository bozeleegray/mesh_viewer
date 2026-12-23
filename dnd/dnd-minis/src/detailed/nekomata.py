"""Nekomata, Medium, 25 mm base: the forked-tailed cat yokai of Japanese folklore, an old cat grown into
a sorcerous spirit that raises the dead and commands ghost-fire. It stalks low and snarling across the
rocks with its two long tails raised and curling apart. Floating hitodama (ghost-fire wisps) circle it,
and a toppled paper lantern lies burning nearby.

Built on the Panther (`panther.py`: the long, low stalking cat body, Wolf leg kit, broad paws, sleek coat,
snarling feline head). Changes:
- Tail: the Panther tail re-routed to rise high, and a second tail added from the same root (carried on
  the patched `panther.head_ops`, as for the Nue's snake). The two curl apart in opposite S-curves.
- Ghost-fire: three hitodama, each a teardrop flame (`imp._flame_ops`) with a wispy trailing tail,
  floating on thin smoke stalks from the ground round the cat.

Base (rocky, from the Panther): the boulder and grass, plus a toppled paper lantern with a flame
licking from its mouth.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed import panther
from detailed.folk import Torus
from detailed.imp import _flame_ops
from detailed.undead import Tube

META = {"name": "Nekomata", "diam": 25.0, "size": "M", "height": 12.0, "color": (60, 56, 60)}
TAGS = {"category": "monster", "race": "nekomata", "creature_type": "fey", "role": "trickster",
        "weapons": ["bite", "claws", "ghost-fire"], "gear": ["lantern"], "armor": "none",
        "features": ["two tails", "snarl", "ghost-fire", "fangs"], "pose": "stalking, tails raised"}

TAIL1 = [(0.0, 7.4, 8.4), (0.4, 9.0, 9.8), (1.4, 9.8, 12.4), (2.8, 9.6, 14.6), (3.6, 8.4, 15.8), (3.4, 7.2, 16.0)]
TAIL2 = [(0.0, 7.4, 8.4), (-0.4, 9.0, 9.8), (-1.6, 10.0, 12.0), (-3.0, 10.4, 13.6), (-3.8, 9.8, 15.2), (-3.4, 8.8, 15.8)]
_G = [0.0]


def head_ops(c, R, s=1.0, jaw_open=30.0):
    body, det, ears, info = _ORIG_HEAD(c, R, s=s, jaw_open=jaw_open)
    g = _G[0]
    tp, tu = panther.catmull([(x, y, g + z) for x, y, z in TAIL2])
    rh = config.r_haft
    tr = lambda q: 0.95 - 0.45 * q  # noqa: E731
    for i in range(len(tp) - 1):
        body.append(("add", Cone(tp[i], tp[i + 1], rh(tr(tu[i])), rh(tr(tu[i + 1]))), 0.15 if i else 0.6))
    body.append(("add", Sphere(tp[-1], rh(tr(1.0))), 0.1))
    return body, det, ears, info


_ORIG_HEAD = panther.head_ops


def build(seed=1777):
    from detailkit.bases import base_dims
    _, H, R_top = base_dims(META["diam"])
    _G[0] = H + 0.15
    tb = panther.textured_base
    rf = config.r_feature

    def base_plus(D, kind, seed=0):
        rng = np.random.default_rng(seed + 1)
        ops = []
        sn = Noise3(0.5, seed + 4)
        from detailkit.sdf import Displace
        for (x, y, z) in ((-7.4, -3.4, 5.2), (7.0, -5.4, 6.0), (-5.0, 7.6, 6.6)):
            c = np.array([x, y, H + z])
            ops += _flame_ops(c, 1.3, rng, Noise3(0.4, seed + int(x * 10)))  # hitodama
            ops.append(("add", Ellipsoid(c - np.array([0, 0, 0.3]), (1.0, 1.0, 1.1)), 0.3))  # glowing ball
            trail = [c - np.array([0, 0, 0.8]), c + np.array([0.9, 0.6, -2.2]), np.array([x - 0.4, y + 0.9, H + 1.6]), np.array([x + 0.3, y + 0.2, H])]
            ops.append(("add", Displace(Tube(trail, [0.85, 0.75, 0.7, 0.9]), lambda X, Y, Z: 0.12 * sn(X, Y, Z), 0.15), 0.4))  # curling smoke trail
        lc = np.array([6.6, 3.0, H + 1.1])
        M = rot_matrix(0, 85, 30)
        ops.append(("add", Ellipsoid(lc, (1.1, 1.1, 1.7), M), 0.0))  # toppled paper lantern
        for t in (-1.0, 0.0, 1.0):
            ops.append(("add", Torus(lc + M @ np.array([0, 0, t]), M @ np.array([0, 0, 1.0]), 1.1 * math.sqrt(1 - (t / 1.8) ** 2), rf(0.14)), 0.02))
        ops += _flame_ops(lc + M @ np.array([0, 0, 1.9]) + np.array([0, 0, 0.3]), 0.7, rng, Noise3(0.4, seed + 9))
        gf = field_from_ops(ops, config.vox(0.07), pad=0.6)
        gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
        Xg, Yg, _ = gf.grid()
        gf.d = np.maximum(gf.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
        b, info = tb(D, kind, seed=seed)
        return b + gf.to_manifold(), info

    orig = (panther.head_ops, panther.TAIL, panther.textured_base, dict(panther.META))
    try:
        panther.head_ops = head_ops
        panther.TAIL = TAIL1
        panther.textured_base = base_plus
        panther.META.update(META)
        m = panther.build(seed)
    finally:
        panther.head_ops, panther.TAIL, panther.textured_base = orig[:3]
        panther.META.clear()
        panther.META.update(orig[3])
    return m


def measure_height(m):
    """Top of the shoulder blades above the base top."""
    return panther.TOP
