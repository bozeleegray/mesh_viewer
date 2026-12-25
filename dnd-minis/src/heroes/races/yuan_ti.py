"""Yuan-ti: serpent-blooded humanoids: human proportions and the naturalistic head with serpentine traits:
a smooth, hairless scalp covered in fine scales that also run down the cheeks, the jaw and the neck, narrow
slit-pupilled eyes under a hooded brow, a flat nose with slit nostrils, and a cobra-like hood of scales
flaring behind the neck."""
import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed.canine import _basis, _n
from detailed.human import Inter, Plane

from heroes.core import RaceKit
from heroes.races.beast import scales
from heroes.races.human import natural_head

BODY = {"scale": 1.04, "head_scale": 1.1, "bulk": 0.94}
TAGS = {"race": "yuan-ti", "creature_type": "humanoid", "features": ["scales", "slit pupils", "hood", "hairless"]}


class YuanTi(RaceKit):
    KEY = "yuan_ti"
    NAME = "Yuan-ti"
    BODY = BODY
    FLAGS = ("bald",)
    HEADGEAR = ("circlet", "goggles", "hood", "skullcap", "none")
    TAGS = TAGS
    COLOR = (130, 134, 120)

    def head(self, hero, cover):
        hero.flags.add("bald")
        hb, hd, P = natural_head(hero, cover, jaw=0.95, age=0.0, hair_n=0, seed_off=39)
        hs, Rh = hero.hs, hero.Rh
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        hd = hd + [("add", E((0, -1.95, 0.45), (1.3, 0.4, 0.32)), 0.25)]  # hooded brow
        for sx in (-1, 1):
            if not config.FDM:
                hd.append(("sub", Cone(P((sx * 0.62, -2.22, 0.18)), P((sx * 0.62, -2.22, -0.22)), 0.045 * hs), 0.02))  # slit pupil
                hd.append(("sub", Cone(P((sx * 0.25, -2.55, -0.75)), P((sx * 0.35, -2.45, -0.9)), 0.05 * hs), 0.02))  # slit nostril
        return hb, hd, P

    def head_detail(self, f, hero, P, cover):
        hs, s = hero.hs, hero.s
        J = hero.J
        if cover in ("none", "circlet", "goggles"):
            scales(f, hero, [], [(P((0, 0.4, 0.8)), P((0, -0.4, 0.4)), 2.2 * hs), (P((0, -1.0, -1.2)), J["neck"], 1.6 * hs)], hero.seed)
        if cover not in ("hood", "helm"):  # cobra hood behind the neck
            back = -hero.fwd_c
            c = J["neck"] + back * 1.1 * s + hero.up_c * 0.6 * s
            hood = Ellipsoid(c, np.array([2.6, 0.7, 2.2]) * s, _basis(back, hero.up_c)[:, [0, 2, 1]])
            f.add(Inter(hood, Plane(J["neck"] + back * 0.2 * s, -back), 0.2), k=0.4)


KIT = YuanTi()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/yuan_ti.py", "race": {"key": "yuan_ti", "name": "Yuan-ti"}}
# ///
