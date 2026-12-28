"""Bariaur: celestials of Ysgard: from the waist up a humanoid with a pair of curling ram horns rising from
the brow, from the waist down the body of a sheep: a stockier horse-kit body covered in a dense, curly
fleece, slender legs with cloven hooves and a short tail. 40 mm base."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed.goblin import texture
from detailed.tiefling_warlock import horn_field, horn_spine

from heroes.races.variants import natural_head
from heroes.races.taur import TaurKit

BODY = {"scale": 0.98, "head_scale": 1.12, "leg_mul": 0.15, "bulk": 1.04, "size": "L", "diam": 40.0}
TAGS = {"race": "bariaur", "creature_type": "celestial", "features": ["ram horns", "sheep body", "fleece", "cloven hooves"]}


class Bariaur(TaurKit):
    KEY = "bariaur"
    NAME = "Bariaur"
    BODY = BODY
    FLAGS = ("taur", "horns")
    HEADGEAR = ("circlet", "goggles", "none")
    TAGS = TAGS
    COLOR = (150, 138, 122)
    SH = 0.86

    def head(self, hero, cover):
        return natural_head(hero, cover, jaw=1.0, age=0.3, hair_n=50, hair_len=(1.4, 2.2), seed_off=26)

    def head_detail(self, f, hero, P, cover):
        for sx in (-1, 1):
            hp, hr = horn_spine(P, sx, hero.hs)
            f.add(horn_field(hp, hr, hero.Rh @ np.array([sx * 1.0, 0, 0]), hero.seed + sx), k=0.12)

    def body_ops(self, hero):
        ops = super().body_ops(hero)
        S = lambda q: np.array([q[0] * self.SH, self.animal_y0() + q[1] * self.SH, hero.H + q[2] * self.SH])
        ops.append(("add", Ellipsoid(S((0, 0.8, 15.4)), np.array([4.8, 9.4, 4.9]) * self.SH), 1.0))  # fleece over the barrel
        return ops

    def extras(self, f, hero):
        S = lambda q: np.array([q[0] * self.SH, self.animal_y0() + q[1] * self.SH, hero.H + q[2] * self.SH])
        lo, hi = S((-6, -9, 10.0)), S((6, 12, 22))
        pel = hero.J["pelvis"]

        def where(X):  # the fleece: the animal body above the legs, behind the humanoid waist
            return (X[:, 2] > lo[2]) & (X[:, 2] < hi[2]) & (X[:, 1] > pel[1] + 1.5) & (np.abs(X[:, 0]) < 6 * self.SH)
        if not config.FDM:
            texture(f, where, 0.16, 0.35, hero.seed + 3, band=0.4)  # curly fleece
        root = self.info["tail_root"]
        f.add(Cone(root, root + np.array([0, 0.9, -1.6]) * self.SH, 0.8 * self.SH, 0.5 * self.SH), k=0.2)  # short tail
        for key, hc in self.info["hooves"].items():  # cloven hooves
            fw = np.array([0, -1.0, 0])
            if not config.FDM:
                f.sub(Cone(hc + fw * 1.2 * self.SH + np.array([0, 0, -0.1]), hc + fw * 0.2 * self.SH + np.array([0, 0, 1.0]) * self.SH, 0.1), k=0.03)


KIT = Bariaur()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/bariaur.py", "race": {"key": "bariaur", "name": "Bariaur"}}
# ///
