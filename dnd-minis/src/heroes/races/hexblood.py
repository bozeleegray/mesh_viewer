"""Hexblood: mortals marked by a hag's bargain. Human proportions with hag-touched features (a long, hooked
nose, a sharp chin, a sly mouth) and an eldercross: a living garland that rises from the temples and wraps
behind the head, twisted thorny vines with leaves, with long hair beneath it."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed.biped import lerp, tube
from detailed.canine import _n
from detailed.druid import long_ell

from heroes.core import RaceKit
from heroes.races.human import natural_head

BODY = {"scale": 1.03, "head_scale": 1.12, "bulk": 0.95}
TAGS = {"race": "hexblood", "creature_type": "fey", "features": ["eldercross", "hooked nose", "vines"]}


class Hexblood(RaceKit):
    KEY = "hexblood"
    NAME = "Hexblood"
    BODY = BODY
    TAGS = TAGS
    COLOR = (130, 136, 126)

    def head(self, hero, cover):
        hb, hd, P = natural_head(hero, cover, jaw=0.9, age=0.4, hair_n=54, hair_len=(2.0, 3.0), seed_off=19)
        hs, Rh = hero.hs, hero.Rh
        hd = hd + [("add", Cone(P((0, -2.3, 0.1)), P((0, -2.95, -0.75)), 0.24 * hs, 0.3 * hs), 0.12),  # long hooked nose
                   ("add", Cone(P((0, -2.95, -0.75)), P((0, -2.7, -1.05)), 0.3 * hs, 0.2 * hs), 0.1),
                   ("add", Sphere(P((0, -1.95, -2.15)), 0.32 * hs), 0.25)]  # sharp chin
        return hb, hd, P

    def head_detail(self, f, hero, P, cover):
        if cover in ("helm", "hood"):
            return
        hs, Rh = hero.hs, hero.Rh
        rf = config.r_feature
        rng = np.random.default_rng(hero.seed + 808)
        for sx in (-1, 1):  # two twisted vines from each temple, rising and wrapping behind the head
            for j in range(2):
                pts = []
                for t in np.linspace(0, 1, 12):
                    a = math.radians(-60 + 200 * t)  # from the temple round the back
                    z = 1.0 + 1.0 * math.sin(math.pi * t) * (1.0 if j == 0 else 0.7) + 0.12 * math.sin(9 * t + j)
                    pts.append(P((sx * 2.05 * math.cos(a * 0.5) * (1 + 0.08 * j), -0.9 + 2.9 * t, z)))
                tube(f, pts, [rf(0.22 * hs)] * len(pts), k=0.08)
                for i in range(1, 11, 2):  # thorns
                    d = _n(pts[i] - P((0, 0.3, 0.5)))
                    f.add(Cone(pts[i], pts[i] + d * 0.4 * hs + Rh @ np.array([0, 0, 0.2]) * hs, rf(0.16 * hs), rf(0.08)), k=0.03)
            for i in range(3):  # leaves
                q = P((sx * 1.95, -0.4 + 0.9 * i, 1.7 + 0.2 * i))
                d = _n(Rh @ np.array([sx * 0.5, 0.4, 0.8]))
                f.add(long_ell(q + d * 0.4 * hs, d, _n(q - P((0, 0.3, 0.5))), 0.6 * hs, 0.3 * hs, config.fdm_pick(0.45, 1.0)), k=0.05)


KIT = Hexblood()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/hexblood.py", "race": {"key": "hexblood", "name": "Hexblood"}}
# ///
