"""Dhampir: living people with a vampiric curse: a gaunt, pale, sharp-featured face (hollow cheeks, high
cheekbones, a narrow pointed chin), two fangs showing below the upper lip, slightly pointed ears and long
swept-back hair with a widow's peak."""
import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere

from heroes.core import RaceKit
from heroes.races.human import natural_head
from heroes.races.variants import pointed_ear_ops

BODY = {"scale": 1.05, "head_scale": 1.1, "bulk": 0.92, "chest_mul": 0.94}
TAGS = {"race": "dhampir", "creature_type": "humanoid", "features": ["fangs", "pointed ears", "gaunt"]}


class Dhampir(RaceKit):
    KEY = "dhampir"
    NAME = "Dhampir"
    BODY = BODY
    TAGS = TAGS
    COLOR = (138, 134, 140)

    def head(self, hero, cover):
        hb, hd, P = natural_head(hero, cover, jaw=0.84, age=0.3, hair_n=52, hair_len=(1.8, 2.6), seed_off=18, ears=False)
        hs, Rh = hero.hs, hero.Rh
        rf = config.r_feature
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        hd = hd + [("add", Sphere(P((0, -1.95, -2.1)), 0.36 * hs), 0.3)]
        for sx in (-1, 1):
            hd.append(("sub", E((sx * 0.95, -1.95, -1.0), (0.36, 0.2, 0.42)), 0.25))
            hd.append(("add", E((sx * 1.02, -1.62, -0.32), (0.5, 0.42, 0.26)), 0.22))
            hd.append(("add", Cone(P((sx * 0.3, -2.3, -1.38)), P((sx * 0.3, -2.3, -1.75)), rf(0.13 * hs), rf(0.06)), 0.03))  # fang
        if cover not in ("helm", "hood"):
            hd += pointed_ear_ops(hero, P, length=0.7, up=0.5, back=0.6, width=0.45)
        return hb, hd, P


KIT = Dhampir()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/dhampir.py", "race": {"key": "dhampir", "name": "Dhampir"}}
# ///
