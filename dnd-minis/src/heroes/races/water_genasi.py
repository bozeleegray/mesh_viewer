"""Water Genasi: born of the Elemental Plane of Water: lithe human proportions, smooth skin with fine ripple
lines over the cheeks and brow, and hair of flowing water: heavy, wave-crested locks falling over the back
and shoulders, with droplets beading along them."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Sphere
from detailed.biped import tube
from detailed.canine import _n

from heroes.core import RaceKit
from heroes.races.human import natural_head
from heroes.races.variants import head_line

BODY = {"scale": 1.04, "head_scale": 1.1, "bulk": 0.95}
TAGS = {"race": "water genasi", "creature_type": "humanoid", "features": ["water hair", "ripples", "elemental"]}


class WaterGenasi(RaceKit):
    KEY = "water_genasi"
    NAME = "Water Genasi"
    BODY = BODY
    HEADGEAR = ("circlet", "goggles", "none")
    TAGS = TAGS
    COLOR = (124, 138, 146)

    def head(self, hero, cover):
        hero.flags.add("bald")
        return natural_head(hero, cover, jaw=0.9, age=0.0, hair_n=0, seed_off=34)

    def head_detail(self, f, hero, P, cover):
        hs, Rh = hero.hs, hero.Rh
        rf = config.r_feature
        f.add(Sphere(P((0, 0.45, 0.55)), 2.05 * hs), k=0.4)
        for i in range(9):  # wave-crested locks falling down the back
            a = -1.2 + 2.4 * i / 8
            root = P((1.7 * math.sin(a), 0.6 + 1.2 * math.cos(a) * 0.5, 1.2))
            down = Rh @ _n(np.array([math.sin(a) * 0.4, 0.8, -1.0]))
            side = Rh @ np.array([math.cos(a), 0, 0])
            pts = [root + down * (t * 4.2 * hs) + side * math.sin(t * 6.0 + i) * 0.35 * hs for t in np.linspace(0, 1, 7)]
            tube(f, pts, [0.5 * hs, 0.48 * hs, 0.44 * hs, 0.4 * hs, 0.36 * hs, max(0.3 * hs, 0.32), 0.32], k=0.18)
            f.add(Sphere(pts[-1] + down * 0.2 * hs, 0.36 * hs), k=0.1)  # droplet at the tip
        if not config.FDM:  # ripple lines over the cheeks and brow
            for z in (0.85, 1.1):
                pts = head_line(f, hero, P, [(x, -2.0, z + 0.08 * math.sin(x * 4)) for x in np.linspace(-0.9, 0.9, 7)])
                for a_, b_ in zip(pts[:-1], pts[1:]):
                    f.sub(Cone(a_, b_, 0.05), k=0.02)


KIT = WaterGenasi()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/water_genasi.py", "race": {"key": "water_genasi", "name": "Water Genasi"}}
# ///
