"""Shared feature builders for the human-headed species variants (#1320)."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed.bandit_kit import head_ops as natural_head_ops
from detailed.biped import lerp, tube
from detailed.canine import _basis, _n
from detailed.folk import Torus, hair_clumps


def pointed_ear_ops(hero, P, length=1.0, up=0.55, back=0.55, width=0.5):
    """Leaf-pointed ears from the ear root, swept up and back. Returns ops."""
    hs, Rh = hero.hs, hero.Rh
    rf = config.r_feature
    ops = []
    for sx in (-1, 1):
        root = P((sx * 1.92, 0.25, -0.3))
        tip = root + Rh @ np.array([sx * 0.95 * length, back * length, up * length]) * hs
        nr = _n(Rh @ np.array([sx * 0.4, -1.0, 0.1]))
        ops.append(("add", Ellipsoid(lerp(root, tip, 0.4), (width * hs, config.fdm_pick(0.34, 0.5), 0.72 * length * hs), _basis(tip - root, nr)), 0.12))
        ops.append(("add", Cone(lerp(root, tip, 0.5), tip, rf(0.3), rf(0.2)), 0.1))
    return ops


CRANIUM = ((0, 0.3, 0.2), (1.82, 2.2, 2.15))


def natural_head(hero, cover, jaw=1.05, age=0.2, ears=True, hair_n=55, hair_len=(1.4, 2.2), seed_off=0):
    hair_n = int(hair_n)
    """Natural head with hair suited to the headgear. Returns (body, detail, P)."""
    J = hero.J
    covered = cover in ("helm", "hood")
    hb, hd, P = natural_head_ops(J, hair=None, jaw=jaw, age=age, ears=ears and not covered)
    rng = np.random.default_rng(hero.seed + 101 + seed_off)
    if hero.has("bald") or hair_n <= 0:
        return hb, hd, P
    if cover in ("none", "circlet", "goggles"):
        hd += hair_clumps(P, hero.hs, rng, n=hair_n, whorl=(0.2, 0.6, 2.3), fringe=False, length=hair_len, r0=0.36,
                          lift=0.12, cranium=CRANIUM)
    elif cover in ("hat", "cap", "skullcap"):
        hd += hair_clumps(P, hero.hs, rng, n=max(10, hair_n // 3), whorl=(0.0, 0.2, 2.6), fringe=False,
                          length=(0.9, 1.4), r0=0.32, lift=0.05, cranium=CRANIUM)
    return hb, hd, P
