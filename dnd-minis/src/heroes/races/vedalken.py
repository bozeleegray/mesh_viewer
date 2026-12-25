"""Vedalken: tall, slender and hairless, with long limbs, an elongated, high-domed cranium with two shallow
ridges running back from the brow, a narrow face, a thin nose and small close-set ears."""
import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid

from heroes.core import RaceKit
from heroes.races.human import natural_head

BODY = {"scale": 1.07, "head_scale": 1.06, "bulk": 0.88, "leg_mul": 1.05, "arm_mul": 1.05, "chest_mul": 0.9}
TAGS = {"race": "vedalken", "creature_type": "humanoid", "features": ["hairless", "elongated skull"]}


class Vedalken(RaceKit):
    KEY = "vedalken"
    NAME = "Vedalken"
    BODY = BODY
    FLAGS = ("bald",)
    TAGS = TAGS
    COLOR = (126, 134, 146)

    def head(self, hero, cover):
        hero.flags.add("bald")
        hb, hd, P = natural_head(hero, cover, jaw=0.82, age=0.1, hair_n=0, seed_off=15)
        hs, Rh = hero.hs, hero.Rh
        rf = config.r_feature
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        hb = hb + [("add", E((0, 0.75, 1.0), (1.7, 2.3, 1.9)), 0.6)]  # high, elongated dome
        if cover in ("none", "circlet", "goggles"):
            for sx in (-1, 1):
                pts = [P((sx * 0.55, -1.75 + 2.9 * t, 1.25 + 1.3 * np.sin(np.pi * min(t * 1.2, 1.0)) * 0.9)) for t in np.linspace(0, 1, 7)]
                hd += [("add", Cone(a, b, rf(0.16 * hs)), 0.12) for a, b in zip(pts[:-1], pts[1:])]
        hd.append(("add", Cone(P((0, -2.2, 0.25)), P((0, -2.5, -0.6)), 0.16 * hs, 0.19 * hs), 0.1))  # thin nose
        return hb, hd, P

    def skull(self, hero):
        return (0.0, 0.5, 0.5), (1.85, 2.4, 2.3)


KIT = Vedalken()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/vedalken.py", "race": {"key": "vedalken", "name": "Vedalken"}}
# ///
