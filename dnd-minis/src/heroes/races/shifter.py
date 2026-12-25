"""Shifter: humanoids with a bestial heritage: human proportions, a little rangier; a feral face (a heavier
brow, a broad flat nose, prominent canines over the lower lip), tufted pointed ears swept back, thick
sideburns flaring down the jaw into a ruff, and a wild mane of hair."""
import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere

from heroes.core import RaceKit
from heroes.races.beast import claws
from heroes.races.human import natural_head
from heroes.races.variants import pointed_ear_ops

BODY = {"scale": 1.05, "head_scale": 1.12, "bulk": 1.0, "arm_mul": 1.03}
TAGS = {"race": "shifter", "creature_type": "humanoid", "features": ["fangs", "pointed ears", "sideburns", "claws"]}


class Shifter(RaceKit):
    KEY = "shifter"
    NAME = "Shifter"
    BODY = BODY
    TAGS = TAGS
    COLOR = (138, 128, 116)

    def head(self, hero, cover):
        hb, hd, P = natural_head(hero, cover, jaw=1.1, age=0.3, hair_n=70, hair_len=(1.8, 2.8), seed_off=27, ears=False)
        hs, Rh = hero.hs, hero.Rh
        rf = config.r_feature
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        hd = hd + [("add", E((0, -1.98, 0.5), (1.4, 0.45, 0.36)), 0.25), ("add", E((0, -2.45, -0.6), (0.62, 0.38, 0.36)), 0.2)]
        for sx in (-1, 1):
            hd.append(("add", Cone(P((sx * 0.38, -2.25, -1.38)), P((sx * 0.4, -2.28, -1.85)), rf(0.15 * hs), rf(0.07)), 0.03))  # canine
            if cover not in ("helm",):
                hd.append(("add", E((sx * 1.45, -0.9, -1.4), (0.5, 0.75, 1.1)), 0.35))  # sideburn
                hd.append(("add", E((sx * 1.2, -0.6, -2.4), (0.6, 0.7, 0.7)), 0.35))  # ruff
        if cover not in ("helm", "hood"):
            hd += pointed_ear_ops(hero, P, length=0.9, up=0.5, back=0.75, width=0.55)
            for sx in (-1, 1):
                tip = P((sx * 1.92, 0.25, -0.3)) + Rh @ np.array([sx * 0.95 * 0.9, 0.75 * 0.9, 0.5 * 0.9]) * hs
                hd.append(("add", Cone(tip, tip + Rh @ np.array([sx * 0.1, 0.2, 0.45]) * hs, rf(0.18), rf(0.1)), 0.04))  # ear tuft
        return hb, hd, P

    def hand_detail(self, f, hero, c, axis, back):
        claws(f, hero, c, axis, back, length=0.35)


KIT = Shifter()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/shifter.py", "race": {"key": "shifter", "name": "Shifter"}}
# ///
