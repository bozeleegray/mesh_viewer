"""Dragonborn: tall and broad, born of dragons. The lizardfolk kit's reptile head (a flat skull table, a long
scaled snout with a rostrum, a separate lower jaw under the lip line, rows of teeth, raised nostrils, brow
ridges over lidded eyes, tympana) raised on a thick dragon neck, two long horns swept back from the skull
table and a frill of three spines on each side behind the jaw; shingled scales on the neck, fine granules
on the head; clawed hands with talons."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid
from detailed.canine import _n
from detailed.lizardfolk import head_details, head_ops as lizard_head_ops
from detailed.parts import bezier_tube_ops

from heroes.core import RaceKit
from heroes.races.beast import claws, scales

BODY = {"scale": 1.08, "head_scale": 1.12, "bulk": 1.1, "chest_mul": 1.08, "hand_mul": 1.08}
TAGS = {"race": "dragonborn", "creature_type": "humanoid", "features": ["horns", "scales", "claws", "frill"]}


class Dragonborn(RaceKit):
    KEY = "dragonborn"
    NAME = "Dragonborn"
    BODY = BODY
    FLAGS = ("muzzle", "horns")
    HEADGEAR = ("circlet", "none")
    TAGS = TAGS
    COLOR = (138, 126, 112)

    @staticmethod
    def frame(hero):
        Rh, s = hero.Rh, hero.s
        hc = hero.J["head"] + Rh @ np.array([0, 0.4, 0.3]) + np.array([0, -0.15, 1.7 * s])
        hR = Rh @ np.array([[1, 0, 0], [0, math.cos(0.08), -math.sin(0.08)], [0, math.sin(0.08), math.cos(0.08)]])
        return hc, hR

    def head(self, hero, cover):
        J = hero.J
        Rh, s = hero.Rh, hero.s
        hc, hR = self.frame(hero)
        hb, hinfo = lizard_head_ops(hc, hR)
        self.hc, self.hR, self.hinfo = hc, hR, hinfo
        PH = lambda q: hc + hR @ np.asarray(q, float)
        neck1 = hc + hR @ np.array([0, 1.2, -0.7])
        self.neck1 = neck1
        hb = list(hb) + [("add", Cone(J["neck"] - hero.up_c * 0.6 * s, neck1, 1.75 * s * hero.body["bulk"], 1.5), 0.8)]
        if config.FDM:
            hb.append(("add", Ellipsoid(PH((0, -1.6, -0.95)), (0.9, 2.4, 0.62), hR), 0.2))
        return hb, [], PH

    def head_detail(self, f, hero, P, cover):
        J = hero.J
        rf = config.r_feature
        hc, hR = self.hc, self.hR
        PH = P
        scales(f, hero, [(J["neck"] - hero.up_c * 1.2 * hero.s, self.neck1, 2.3 * hero.s)], [self.hinfo["head"]], hero.seed)
        head_details(f, hc, hR)
        for sx in (-1, 1):
            for op, q, k in bezier_tube_ops(PH((sx * 0.85, 1.2, 0.95)), PH((sx * 1.25, 2.6, 1.55)), PH((sx * 1.45, 3.9, 2.45)),
                                            rf(0.5), rf(0.3), n=10, k=0.12):
                f.apply(q, op, k)
            for a, b, r0 in (((1.45, 1.0, -0.35), (2.0, 2.7, -0.15), 0.36), ((1.3, 1.2, -0.95), (1.75, 2.75, -1.25), 0.32),
                             ((1.05, 1.3, -1.45), (1.35, 2.6, -2.0), 0.3)):
                f.add(Cone(PH((sx * a[0], a[1], a[2])), PH((sx * b[0], b[1], b[2])), rf(r0 + 0.04), rf(0.28)), k=0.1)

    def skull(self, hero):
        hs = hero.hs
        hc, _hR = self.frame(hero)
        q = np.linalg.solve(hero.Rh, hc - hero.J["head"]) / hs + np.array([0, 0.65, 0.3]) / hs
        return tuple(q), (1.7 / hs, 1.85 / hs, 1.3 / hs)

    def hand_detail(self, f, hero, c, axis, back):
        claws(f, hero, c, axis, back, length=0.7)


KIT = Dragonborn()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/dragonborn.py", "race": {"key": "dragonborn", "name": "Dragonborn"}}
# ///
