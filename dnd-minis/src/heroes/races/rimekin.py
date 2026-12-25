"""Rimekin: the ice-cold kin of Lorwyn's flamekin: gaunt and frost-bitten, a hollow-cheeked face of cracked
ice, a crown of jagged ice crystals rising from the scalp, frost crystals on the shoulders and short icicles
hanging from the brow and jaw."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid
from detailed.canine import _n
from detailed.wizard_mentor import Crystal

from heroes.core import RaceKit
from heroes.races.elemental import crack_texture, crystal_cluster, head_zone
from heroes.races.human import natural_head

BODY = {"scale": 1.05, "head_scale": 1.1, "bulk": 0.88, "chest_mul": 0.9}
TAGS = {"race": "rimekin", "creature_type": "humanoid", "features": ["ice crown", "icicles", "frost skin", "elemental"]}


class Rimekin(RaceKit):
    KEY = "rimekin"
    NAME = "Rimekin"
    BODY = BODY
    FLAGS = ("bald",)
    HEADGEAR = ("circlet", "goggles", "none")
    TAGS = TAGS
    COLOR = (136, 142, 150)

    def head(self, hero, cover):
        hero.flags.add("bald")
        hb, hd, P = natural_head(hero, cover, jaw=0.84, age=1.0, hair_n=0, seed_off=36)
        hs, Rh = hero.hs, hero.Rh
        for sx in (-1, 1):
            hd.append(("sub", Ellipsoid(P((sx * 0.95, -1.95, -1.0)), np.array([0.4, 0.24, 0.45]) * hs, Rh), 0.25))
        return hb, hd, P

    def head_detail(self, f, hero, P, cover):
        hs, Rh = hero.hs, hero.Rh
        crack_texture(f, hero, head_zone(hero, 3.0), hero.seed + 8, amp=0.07, cell=0.55)
        if cover in ("none", "circlet", "goggles"):
            for i in range(9):  # jagged crown of ice crystals
                a = -math.pi * 0.8 + 1.6 * math.pi * i / 8
                root = P((1.6 * math.sin(a), 0.3 + 1.6 * math.cos(a) * 0.8, 1.5))
                d = _n(Rh @ np.array([math.sin(a) * 0.4, math.cos(a) * 0.3 + 0.2, 1.0]))
                L = (1.6 + 0.9 * math.cos(a * 0.5)) * hs
                f.add(Crystal(root, d, 0.5 * hs, L * 0.7, L, alpha=30, spin=i * 17.0), k=0.05)
        for x in (-0.6, 0.0, 0.6):  # icicles from the jaw
            q = f.surface_point(P((x, -1.0, -1.4)), Rh @ np.array([0, -0.4, -1.0]), t_max=4.0 * hs)
            if q is not None:
                f.add(Cone(q, q + np.array([0, 0, -0.9 * hs]), 0.34, 0.3), k=0.08)

    def extras(self, f, hero):
        for sx in (-1, 1):
            q = f.surface_point(hero.J[("sh", sx)], hero.up_c + hero.side_c * sx * 0.5, t_max=5.0 * hero.s)
            if q is not None:
                crystal_cluster(f, q, hero.up_c + hero.side_c * sx * 0.5, s=hero.s * 0.7, n=3, seed=hero.seed + 3 * sx)


KIT = Rimekin()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/rimekin.py", "race": {"key": "rimekin", "name": "Rimekin"}}
# ///
