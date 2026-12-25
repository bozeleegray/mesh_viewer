"""Fairy: Small fey of the Feywild (16 mm to the crown) with two pairs of veined insect wings rising from the
shoulder blades (the upper pair long and pointed, the lower pair rounded, each a stiff membrane with raised
veins and a rim), pointed ears and long hair."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone
from detailed.arms import Plate
from detailed.biped import lerp, tube
from detailed.canine import _n

from heroes.core import RaceKit
from heroes.races.human import natural_head
from heroes.races.variants import pointed_ear_ops

BODY = {"scale": 0.62, "head_scale": 1.42, "size": "S", "bulk": 0.9, "ankle": 1.3, "leg_mul": 1.02}
TAGS = {"race": "fairy", "creature_type": "fey", "features": ["insect wings", "pointed ears", "long hair"]}


class Fairy(RaceKit):
    KEY = "fairy"
    NAME = "Fairy"
    BODY = BODY
    FLAGS = ("wings", "no_cloak", "no_raven", "ears_through_hood")
    TAGS = TAGS
    COLOR = (144, 138, 140)

    def head(self, hero, cover):
        hb, hd, P = natural_head(hero, cover, jaw=0.86, age=0.0, hair_n=56, hair_len=(2.0, 3.0), seed_off=37, ears=False)
        if cover not in ("helm",) and not (cover == "hood" and hero.cls.KEY != "rogue"):
            hd = hd + pointed_ear_ops(hero, P, length=1.0, up=0.7, back=0.5, width=0.48)
        return hb, hd, P

    def extras(self, f, hero):
        s = hero.s
        up, back, side = hero.up_c, -hero.fwd_c, hero.side_c
        t = config.fdm_pick(0.68, 1.05)
        rf = config.r_feature
        for sx in (-1, 1):
            root = hero.Pc((sx * 0.7, 2.0, 1.0))
            for j, (L, W, ang, tilt) in enumerate(((9.0, 2.6, 30, 0.35), (6.0, 2.4, -20, 0.45))):
                a = math.radians(ang)
                d = _n(up * math.sin(a + 0.9) + side * sx * math.cos(a + 0.9) * 0.9 + back * tilt)
                tip = root + d * L * s
                rr = math.hypot(tip[0], tip[1])
                if rr > hero.R_top - 0.6:
                    tip[:2] *= (hero.R_top - 0.6) / rr
                    d = _n(tip - root)
                    L = float(np.linalg.norm(tip - root)) / s
                nrm = _n(np.cross(d, side * sx) if j == 0 else np.cross(d, up))
                if nrm @ back < 0:
                    nrm = -nrm
                w = _n(np.cross(nrm, d))
                poly = [(0.0, -0.25 * s)] + [(L * s * u, W * s * math.sin(math.pi * u) ** (0.7 if j else 0.9) * (1.0 - 0.3 * u)) for u in np.linspace(0.1, 1.0, 8)] + \
                       [(L * s * u, -0.45 * W * s * math.sin(math.pi * u) ** 0.8) for u in np.linspace(0.95, 0.1, 7)]
                f.add(Plate(root, d, w, poly, t, rr=0.15), k=0.08)  # membrane
                for v in (0.0, 0.35, -0.2):  # raised veins
                    pts = [root + d * (L * s * u) + w * (v * W * s * math.sin(math.pi * u)) + nrm * t * 0.45 for u in np.linspace(0.05, 0.9, 6)]
                    tube(f, pts, [rf(0.15)] * len(pts), k=0.04)


KIT = Fairy()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/fairy.py", "race": {"key": "fairy", "name": "Fairy"}}
# ///
