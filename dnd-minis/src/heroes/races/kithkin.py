"""Kithkin: the small hobbit-like folk of Lorwyn: Small (19 mm to the crown) and round-faced, with soft
cheeks, a small upturned nose, small pointed ears, and short curly hair; they go barefoot."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Ellipsoid, Sphere
from detailed import bandit_kit as kit
from detailed.canine import _n
from detailed.folk import Torus, hair_clumps

from heroes.core import RaceKit
from heroes.races.halfling import hairy_feet
from heroes.races.variants import pointed_ear_ops

BODY = {"scale": 0.76, "head_scale": 1.36, "torso_mul": 0.95, "leg_mul": 0.9, "arm_mul": 0.95, "span_mul": 0.96, "bulk": 1.04,
        "belly": 0.35, "size": "S", "ankle": 1.25}
TAGS = {"race": "kithkin", "creature_type": "humanoid", "features": ["curly hair", "pointed ears", "bare feet"]}


class Kithkin(RaceKit):
    KEY = "kithkin"
    NAME = "Kithkin"
    BODY = BODY
    FEET = "bare"
    TAGS = TAGS
    COLOR = (144, 134, 120)

    def head(self, hero, cover):
        hb, hd, P = kit.head_ops(hero.J, ears=False, hair=None, jaw=0.95)
        hs, Rh = hero.hs, hero.Rh
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        hd = list(hd) + [("add", Sphere(P((0, -2.55, -0.65)), 0.3 * hs), 0.12)]  # small upturned nose
        for sx in (-1, 1):
            hd.append(("add", E((sx * 1.0, -1.7, -0.8), (0.58, 0.48, 0.48)), 0.35))  # soft cheeks
        if cover not in ("helm", "hood"):
            hd += pointed_ear_ops(hero, P, length=0.6, up=0.6, back=0.45, width=0.42)
            rng = np.random.default_rng(hero.seed + 909)
            n = 260 if cover in ("none", "circlet", "goggles") else 80
            hd += hair_clumps(P, hs, rng, n=n, length=(0.55, 0.9), r0=0.3, lift=0.22)[1:]
            hd.append(("add", Ellipsoid(P((0, 0.4, 0.55)), np.array([1.95, 2.25, 1.95]) * hs, Rh), 0.3))
        return hb, hd, P

    def feet(self, f, hero):
        hairy_feet(f, hero, hero.s * 1.2, hero.seed)


KIT = Kithkin()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/kithkin.py", "race": {"key": "kithkin", "name": "Kithkin"}}
# ///
