"""Air Genasi: born of the Elemental Plane of Air: slender human proportions, the naturalistic head with
fine features, and hair of streaming wind: long locks swept up and back as if in a gale, curling into
cloud-like swirls at their ends."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Sphere
from detailed.biped import tube
from detailed.canine import _n

from heroes.core import RaceKit
from heroes.races.human import natural_head

BODY = {"scale": 1.04, "head_scale": 1.1, "bulk": 0.92, "chest_mul": 0.94}
TAGS = {"race": "air genasi", "creature_type": "humanoid", "features": ["wind hair", "elemental"]}


class AirGenasi(RaceKit):
    KEY = "air_genasi"
    NAME = "Air Genasi"
    BODY = BODY
    HEADGEAR = ("circlet", "goggles", "none")
    TAGS = TAGS
    COLOR = (140, 142, 148)

    def head(self, hero, cover):
        hero.flags.add("bald")
        return natural_head(hero, cover, jaw=0.9, age=0.0, hair_n=0, seed_off=30)

    def head_detail(self, f, hero, P, cover):
        hs, Rh = hero.hs, hero.Rh
        rf = config.r_feature
        rng = np.random.default_rng(hero.seed + 31)
        f.add(Sphere(P((0, 0.45, 0.55)), 2.05 * hs), k=0.4)  # hair mass over the scalp
        for i in range(9):  # streaming locks, swept up and back, curling at the ends
            a = -1.1 + 2.2 * i / 8
            root = P((1.6 * math.sin(a), 0.6 + 1.4 * math.cos(a) * 0.4, 1.6))
            up = Rh @ _n(np.array([math.sin(a) * 0.5, 1.0, 0.9]))
            curl = Rh @ np.array([math.cos(a), 0, 0]) * (1 if i % 2 else -1)
            pts = [root]
            for t in np.linspace(0.25, 1.0, 5):
                ang = t * 3.4
                pts.append(root + up * (1.6 * t) * hs * 1.6 + (curl * math.sin(ang) + up * (1 - math.cos(ang)) * 0.2) * 0.7 * hs * t)
            tube(f, pts, [0.42 * hs, 0.38 * hs, 0.34 * hs, max(rf(0.26 * hs), 0.32), max(rf(0.22 * hs), 0.32), 0.32], k=0.15)
            f.add(Sphere(pts[-1], 0.42 * hs), k=0.12)  # cloud swirl at the tip


KIT = AirGenasi()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/air_genasi.py", "race": {"key": "air_genasi", "name": "Air Genasi"}}
# ///
