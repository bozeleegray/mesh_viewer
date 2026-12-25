"""Duskling: nomadic fey of the forests, of Feywild descent: human-height and lithe, with pointed ears and
long hair; the face fine-boned with large eyes."""
import numpy as np

from detailkit.sdf import Ellipsoid, Sphere

from heroes.core import RaceKit
from heroes.races.human import natural_head
from heroes.races.variants import pointed_ear_ops

BODY = {"scale": 1.03, "head_scale": 1.1, "bulk": 0.93, "leg_mul": 1.03, "chest_mul": 0.94}
TAGS = {"race": "duskling", "creature_type": "fey", "features": ["pointed ears", "large eyes"]}


class Duskling(RaceKit):
    KEY = "duskling"
    NAME = "Duskling"
    BODY = BODY
    FLAGS = ("ears_through_hood",)
    TAGS = TAGS
    COLOR = (130, 134, 144)

    def head(self, hero, cover):
        hb, hd, P = natural_head(hero, cover, jaw=0.86, age=0.0, hair_n=56, hair_len=(2.0, 2.9), seed_off=23, ears=False)
        hs, Rh = hero.hs, hero.Rh
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        for sx in (-1, 1):
            hd.append(("add", E((sx * 0.64, -1.94, -0.02), (0.38, 0.3, 0.35)), 0.05))  # large eyes
        if cover not in ("helm",) and not (cover == "hood" and hero.cls.KEY != "rogue"):
            hd += pointed_ear_ops(hero, P, length=1.15, up=0.75, back=0.5, width=0.5)
        return hb, hd, P


KIT = Duskling()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/duskling.py", "race": {"key": "duskling", "name": "Duskling"}}
# ///
