"""Kobold: Small draconic reptiles (15 mm to the crown, long tail): a reptilian head (a rounded braincase, a
long tapering snout with raised nostrils over a separate lower jaw, brow ridges over round eyes, a row of
small spines down the crown) with two horns swept back from the skull table; shingled scales on the head,
neck and tail; a long tapering tail lying on the base; clawed hands and bare clawed feet."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed.canine import _n
from detailed.parts import bezier_tube_ops

from heroes.core import RaceKit
from heroes.races.beast import add_tail, claws, clawed_feet, scales, tail_path

BODY = {"scale": 0.6, "head_scale": 1.45, "torso_mul": 0.95, "leg_mul": 0.95, "bulk": 0.92, "size": "S", "ankle": 1.3, "hand_mul": 1.1}
TAGS = {"race": "kobold", "creature_type": "humanoid", "features": ["horns", "scales", "tail", "claws", "snout"]}


class Kobold(RaceKit):
    KEY = "kobold"
    NAME = "Kobold"
    BODY = BODY
    FEET = "bare"
    FLAGS = ("muzzle", "horns", "tail")
    HEADGEAR = ("circlet", "goggles", "none")
    TAGS = TAGS
    COLOR = (136, 122, 108)

    def head(self, hero, cover):
        J, hs, Rh = hero.J, hero.hs, hero.Rh
        rf = config.r_feature
        C = J["head"]
        P = lambda q: C + Rh @ (np.asarray(q, float) * hs)
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        body = [("add", E((0, 0.3, 0.3), (1.4, 1.55, 1.3)), 0.0),
                ("add", E((0, -1.55, -0.3), (0.78, 1.7, 0.62)), 0.55),  # snout
                ("add", E((0, -3.0, -0.25), (0.58, 0.55, 0.5)), 0.35),  # rostrum
                ("add", E((0, -1.3, -0.88), (0.62, 1.55, 0.3)), 0.15),  # lower jaw
                ("add", E((0, 0.4, -0.8), (1.2, 1.0, 0.8)), 0.5)]  # jaw muscles
        det = [("sub", Cone(P((-0.62, -2.2, -0.62)), P((0.62, -2.2, -0.62)), 0.06 * hs), 0.03)]
        for sx in (-1, 1):
            det.append(("add", E((sx * 0.62, -0.9, 0.55), (0.48, 0.55, 0.28)), 0.15))  # brow ridge
            det.append(("sub", Sphere(P((sx * 0.75, -1.05, 0.25)), 0.36 * hs), 0.1))
            det.append(("add", Sphere(P((sx * 0.75, -0.9, 0.22)), 0.3 * hs), 0.04))
            det.append(("add", Sphere(P((sx * 0.28, -3.35, 0.1)), 0.18 * hs), 0.06))  # raised nostril
            det.append(("sub", Sphere(P((sx * 0.28, -3.48, 0.12)), 0.08 * hs), 0.02))
            det += bezier_tube_ops(P((sx * 0.55, -0.1, 0.8)), P((sx * 1.05, 1.9, 1.7)), P((sx * 1.55, 3.5, 0.9)),
                                   rf(0.42 * hs), rf(0.17 * hs), n=9, k=0.08)
        for i in range(4):  # crown spines
            q = P((0, 0.4 + 0.7 * i, 1.45 - 0.25 * i))
            det.append(("add", Cone(q, q + Rh @ np.array([0, 0.4, 0.5]) * hs, rf(0.2 * hs), rf(0.12)), 0.05))
        self.C = C
        return body, det, P

    def head_detail(self, f, hero, P, cover):
        hs, s = hero.hs, hero.s
        J = hero.J
        big = [(J["neck"] - hero.up_c * 1.0 * s, J["neck"] + hero.up_c * 1.0 * s, 1.6 * s)]
        fine = [(P((0, 0.4, 0.3)), P((0, -2.9, -0.3)), 1.7 * hs)]
        if self.tail is not None:
            pts = self.tail
            big.append((pts[0], pts[len(pts) // 2], 1.4 * s))
            fine.append((pts[len(pts) // 2], pts[-1], 1.0 * s))
        scales(f, hero, big, fine, hero.seed)

    def extras(self, f, hero):
        pts = tail_path(hero, length=12.0, side=-1.0, lift=0.8)
        add_tail(f, pts, config.r_haft(0.85 * hero.s), config.r_haft(0.4))
        self.tail = pts

    def feet(self, f, hero):
        clawed_feet(f, hero, sf=1.15)

    def hand_detail(self, f, hero, c, axis, back):
        claws(f, hero, c, axis, back, length=0.55)

    def skull(self, hero):
        return (0.0, 0.3, 0.3), (1.4, 1.55, 1.3)


KIT = Kobold()
KIT.tail = None


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/kobold.py", "race": {"key": "kobold", "name": "Kobold"}}
# ///
