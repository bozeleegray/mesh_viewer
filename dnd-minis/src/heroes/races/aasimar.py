"""Aasimar: mortals touched by the Upper Planes: human proportions with a noble cast of features, wavy hair,
and a radiant crown, a ring of short rays standing out behind the head on four spokes from the nape."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Sphere
from detailed.biped import tube
from detailed.canine import _n
from detailed.folk import Torus

from heroes.core import RaceKit
from heroes.races.human import natural_head

BODY = {"scale": 1.05, "head_scale": 1.12}
TAGS = {"race": "aasimar", "creature_type": "humanoid", "features": ["halo", "celestial"]}


class Aasimar(RaceKit):
    KEY = "aasimar"
    NAME = "Aasimar"
    BODY = BODY
    TAGS = TAGS
    COLOR = (148, 142, 132)

    def head(self, hero, cover):
        return natural_head(hero, cover, jaw=0.98, age=0.0, hair_n=58, hair_len=(1.6, 2.4), seed_off=17)

    def head_detail(self, f, hero, P, cover):
        if cover in ("hat", "hood", "helm"):
            return
        hs, Rh = hero.hs, hero.Rh
        rf = config.r_feature
        back = Rh @ np.array([0, 1.0, 0.15])
        c = P((0, 0.4, 0.7)) + _n(back) * 2.6 * hs
        R = 2.3 * hs
        f.add(Torus(c, _n(back), R, max(rf(0.18 * hs), 0.32)), k=0.04)
        u = _n(Rh @ np.array([1.0, 0, 0]))
        v = np.cross(_n(back), u)
        for i in range(8):  # short, blunt rays round the ring
            a = 2 * math.pi * i / 8
            d = u * math.cos(a) + v * math.sin(a)
            f.add(Cone(c + d * R, c + d * (R + (0.65 if i % 2 == 0 else 0.45) * hs), 0.38, 0.32), k=0.04)
        for a in (math.pi * 0.25, math.pi * 0.75, math.pi * 1.25, math.pi * 1.75):  # spokes to the back of the head
            d = u * math.cos(a) + v * math.sin(a)
            q = f.surface_point(P((0, 0.4, 0.4)), _n(back + d * 0.5), t_max=4.0 * hs)
            if q is not None:
                f.add(Cone(q - _n(back) * 0.2, c + d * R, max(rf(0.16 * hs), 0.32)), k=0.05)


KIT = Aasimar()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/aasimar.py", "race": {"key": "aasimar", "name": "Aasimar"}}
# ///
