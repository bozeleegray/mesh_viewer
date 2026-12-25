"""Verdan: goblinoid-descended folk changed by chaos magic: a lean build, a smooth, hairless, rounded head
with large, wide-set eyes, a small nose, a wide thin mouth, and very large, long ears swept out and back."""
import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed.bandit_kit import head_ops as natural_head_ops

from heroes.core import RaceKit
from heroes.races.variants import pointed_ear_ops

BODY = {"scale": 0.86, "head_scale": 1.28, "bulk": 0.9, "size": "M", "ankle": 1.3}
TAGS = {"race": "verdan", "creature_type": "humanoid", "features": ["big ears", "big eyes", "hairless"]}


class Verdan(RaceKit):
    KEY = "verdan"
    NAME = "Verdan"
    BODY = BODY
    FLAGS = ("bald",)
    HEADGEAR = ("hat", "cap", "skullcap", "circlet", "goggles", "none")
    TAGS = TAGS
    COLOR = (128, 138, 122)

    def head(self, hero, cover):
        hero.flags.add("bald")
        J, hs, Rh = hero.J, hero.hs, hero.Rh
        hb, hd, P = natural_head_ops(J, hair=None, jaw=0.85, ears=False)
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        hd = list(hd)
        for sx in (-1, 1):
            hd.append(("add", E((sx * 0.7, -1.88, 0.0), (0.46, 0.34, 0.42)), 0.06))  # large eyes
        if cover not in ("helm", "hood"):
            hd += pointed_ear_ops(hero, P, length=1.7, up=0.35, back=0.6, width=0.6)
        return hb, hd, P


KIT = Verdan()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/verdan.py", "race": {"key": "verdan", "name": "Verdan"}}
# ///
