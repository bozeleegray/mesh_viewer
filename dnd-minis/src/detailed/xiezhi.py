"""Xiezhi, Large, 50 mm base: the righteous beast of Chinese legend, which resembles an ox or goat with thick
dark fur, bright eyes and a single long horn on its forehead. It can tell right from wrong: it rams the
wrongful party with its horn and devours corrupt officials, and its image became the badge of the censors
and the name of the judicial hat. Here it charges off a rock step with its head raised and its one horn
levelled forward, toward the cap and the spilled bribe money of an official who has just fled from it.

Built on the Giant Goat (`giant_goat.py`: the charging pose with the chin tucked and the brow leading, the
hind legs driving off a rock step, the long shaggy coat, the beard and cloven hooves), with:
- one horn in place of the goat's two spirals (`giant_goat.make_horns` swapped for `one_horn`): a long,
  smooth, round horn from the middle of the forehead, curving forward and up, ringed with the goat's growth
  grooves;
- on the ledge in front (`textured_base` wrapped): a dropped official's cap (a rounded crown with a raised
  back and two long flat wings, knocked askew), square-holed cash coins and two boat-shaped silver
  ingots scattered from the bribe.

FDM: a shallower hollow in the cap, no holes in the coins.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone, Ellipsoid, field_from_ops, rot_matrix
from detailed import giant_goat
from detailed.chuul import Cyl

META = {"name": "Xiezhi", "diam": 50.0, "size": "L", "height": 27.0, "color": (92, 84, 78)}
TAGS = {"category": "monster", "race": "xiezhi", "creature_type": "celestial", "role": "judge",
        "weapons": ["horn", "ram"], "gear": [], "armor": "none",
        "features": ["single horn", "shaggy coat", "beard", "cloven hooves", "official's cap", "coins"],
        "pose": "charging, horn levelled"}


def one_horn(ops, crown):
    """A single long horn from the middle of the forehead, curving forward and up."""
    root = crown + np.array([0, -1.2, -1.2])
    b1, b2 = root + np.array([0, -5.0, 2.6]), root + np.array([0, -5.6, 7.8])
    ts = np.linspace(0, 1, 36)
    hp = [(1 - t) ** 2 * root + 2 * (1 - t) * t * b1 + t * t * b2 for t in ts]
    radii = [config.r_feature(1.45 * (1 - 0.8 * t) ** 1.1 + 0.2) for t in ts]  # stout enough for the growth rings
    for i in range(len(hp) - 1):
        ops.append(("add", Cone(hp[i], hp[i + 1], radii[i], radii[i + 1]), 0.2))
    ops.append(("add", Ellipsoid(root + np.array([0, 0.3, -0.2]), (1.5, 1.2, 1.1)), 0.6))  # boss at the root
    return [(hp, radii)]


def _scene_factory(tb):
    def scene(D, kind, seed=0):
        from detailkit.bases import base_dims
        R, H, R_top = base_dims(D)
        rng = np.random.default_rng(seed + 23)
        T = H + 0.05
        ops = []
        # ---- the fled official's cap, knocked askew: crown, raised back, two long flat wings
        hc = np.array([-6.4, -17.2, T + 1.15])
        hR = rot_matrix(-10, 13, 25)  # knocked askew: one wing tip down on the ground
        P = lambda q: hc + hR @ np.asarray(q, float)  # noqa: E731
        ops.append(("add", Ellipsoid(P((0, 0, 0)), (1.9, 1.7, 1.35), hR), 0.0))  # crown
        ops.append(("add", Ellipsoid(P((0, 0.9, 0.6)), (1.6, 0.9, 1.4), hR), 0.4))  # raised back
        ops.append(("add", Cyl(P((0, 0, -1.0)), P((0, 0, -0.55)), 2.05, 2.0), 0.15))  # band round the rim
        ops.append(("sub", Ellipsoid(P((0, 0, -1.25)), config.fdm_pick((1.6, 1.4, 1.0), (1.15, 0.95, 0.75)), hR), 0.2))  # hollow inside
        wt = config.fdm_min(0.6, 1.1) / 2
        for sx in (-1, 1):  # long flat wings from the back of the cap
            ops.append(("add", Box(P((sx * 3.3, 1.2, 0.5)), (2.0, 0.45, wt), 0.12, hR @ rot_matrix(0, 0, -sx * 4)), 0.15))
            ops.append(("add", Ellipsoid(P((sx * 5.2, 1.25, 0.5)), (0.55, 0.52, wt * 1.3), hR), 0.1))  # rounded ends
        # ---- spilled cash coins: round, a square hole, a raised rim
        coins = [(-1.2, -20.4, 20), (2.0, -19.0, 70), (4.4, -21.4, 5), (-3.4, -21.8, 45), (1.0, -22.6, 33),
                 (5.8, -18.6, 80), (-2.4, -16.0, 12)]
        ct = config.fdm_pick(0.35, 0.5)
        for (x, y, a) in coins:
            c = np.array([x, y, T])
            tilt = rot_matrix(rng.uniform(-6, 6), rng.uniform(-6, 6), a)
            ax = tilt @ np.array([0, 0, 1.0])
            ops.append(("add", Cyl(c, c + ax * ct, 1.05, 1.05), 0.05))
            ops.append(("add", Cyl(c + ax * ct * 0.5, c + ax * (ct + 0.12), 1.05, 0.92), 0.03))  # rim
            if not config.FDM:
                ops.append(("sub", Box(c + ax * ct, (0.3, 0.3, ct + 0.3), 0.04, tilt), 0.03))  # square hole
        # ---- two boat-shaped silver ingots: a hull with upturned ends and a domed centre
        for (x, y, a) in ((7.4, -21.2, 30), (-0.6, -18.2, -50)):
            c = np.array([x, y, T + 0.55])
            iR = rot_matrix(0, 0, a)
            ops.append(("add", Ellipsoid(c, (1.6, 0.95, 0.6), iR), 0.0))  # hull
            for e in (-1, 1):
                ops.append(("add", Ellipsoid(c + iR @ np.array([e * 1.3, 0, 0.55]), (0.55, 0.85, 0.42), iR @ rot_matrix(0, -e * 30, 0)), 0.3))
            ops.append(("add", Ellipsoid(c + np.array([0, 0, 0.6]), (0.6, 0.55, 0.5)), 0.2))  # dome
        gf = field_from_ops(ops, config.vox(0.1), pad=0.6)
        gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
        Xg, Yg, _ = gf.grid()
        gf.d = np.maximum(gf.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
        b, info = tb(D, kind, seed=seed)
        return b + gf.to_manifold(), info
    return scene


def build(seed=1719):
    orig = (giant_goat.make_horns, giant_goat.textured_base, dict(giant_goat.META))
    try:
        giant_goat.make_horns = one_horn
        giant_goat.textured_base = _scene_factory(orig[1])
        giant_goat.META.update(META)
        m = giant_goat.build(seed)
    finally:
        giant_goat.make_horns, giant_goat.textured_base = orig[:2]
        giant_goat.META.clear()
        giant_goat.META.update(orig[2])
    parts = m.decompose()
    if len(parts) > 1:
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the back above the base top (the horn excluded)."""
    return giant_goat.TOP
