"""Kender: Small, wiry folk of Krynn (21 mm to the crown) with a youthful face, slightly pointed ears and a
long topknot: the hair drawn up through a band on the crown and falling down the back as a tail."""
import numpy as np

from detailkit import config
from detailkit.sdf import Sphere
from detailed.bandit_kit import head_ops as natural_head_ops
from detailed.biped import tube
from detailed.canine import _n
from detailed.folk import Torus

from heroes.core import RaceKit
from heroes.races.variants import pointed_ear_ops

BODY = {"scale": 0.8, "head_scale": 1.3, "torso_mul": 0.95, "leg_mul": 0.95, "arm_mul": 0.95, "span_mul": 0.92, "bulk": 0.92,
        "size": "S", "ankle": 1.25}
TAGS = {"race": "kender", "creature_type": "humanoid", "features": ["topknot", "pointed ears"]}


class Kender(RaceKit):
    KEY = "kender"
    NAME = "Kender"
    BODY = BODY
    FLAGS = ("ears_through_hood",)
    TAGS = TAGS
    COLOR = (142, 132, 122)

    def head(self, hero, cover):
        hb, hd, P = natural_head_ops(hero.J, hair="short" if cover in ("none", "circlet", "goggles") else None, jaw=0.88, ears=False)
        if cover not in ("helm",) and not (cover == "hood" and hero.cls.KEY != "rogue"):
            hd = hd + pointed_ear_ops(hero, P, length=0.75, up=0.6, back=0.5, width=0.42)
        return hb, hd, P

    def head_detail(self, f, hero, P, cover):
        if cover not in ("none", "circlet", "goggles"):
            return
        hs, Rh = hero.hs, hero.Rh
        rf = config.r_feature
        root = P((0, 0.4, 2.15))
        up = Rh @ np.array([0, 0.2, 1.0])
        f.add(Torus(root + up * 0.3 * hs, _n(up), 0.45 * hs, rf(0.16 * hs)), k=0.05)  # band
        tail = [root + up * 0.2 * hs, root + up * 1.0 * hs + Rh @ np.array([0, 0.4, 0]) * hs, root + Rh @ np.array([0, 1.6, 0.2]) * hs,
                root + Rh @ np.array([0, 2.3, -1.6]) * hs, root + Rh @ np.array([0, 2.4, -3.6]) * hs]
        tube(f, tail, [0.5 * hs, 0.48 * hs, 0.45 * hs, 0.38 * hs, rf(0.24 * hs)], k=0.15)


KIT = Kender()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/kender.py", "race": {"key": "kender", "name": "Kender"}}
# ///
