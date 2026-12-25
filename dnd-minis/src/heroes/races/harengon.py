"""Harengon: rabbit-folk of the Feywild: a rounded rabbit head (a short, soft muzzle with a split upper lip,
a small nose, puffed cheeks, big eyes set to the sides) with long upright ears cupped in front, fur over the
head, a round tail, and long bare rabbit feet."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed.biped import lerp
from detailed.canine import FurRegion, _basis, _n, fur_pass

from heroes.core import RaceKit

BODY = {"scale": 0.98, "head_scale": 1.14, "bulk": 0.95, "leg_mul": 1.03, "foot_mul": 1.3}
TAGS = {"race": "harengon", "creature_type": "humanoid", "features": ["rabbit ears", "fur", "tail", "long feet"]}


class Harengon(RaceKit):
    KEY = "harengon"
    NAME = "Harengon"
    BODY = BODY
    FEET = "bare"
    FLAGS = ("muzzle",)
    HEADGEAR = ("circlet", "goggles", "none")
    TAGS = TAGS
    COLOR = (146, 138, 126)

    def head(self, hero, cover):
        J, hs, Rh = hero.J, hero.hs, hero.Rh
        rf = config.r_feature
        C = J["head"]
        P = lambda q: C + Rh @ (np.asarray(q, float) * hs)
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        body = [("add", E((0, 0.2, 0.3), (1.65, 1.9, 1.7)), 0.0),
                ("add", E((0, -1.45, -0.6), (1.05, 1.0, 0.85)), 0.6),  # soft muzzle
                ("add", E((0, -0.3, -1.1), (1.3, 1.2, 0.9)), 0.6)]
        det = [("add", Sphere(P((0, -2.35, -0.35)), 0.26 * hs), 0.1),  # nose
               ("sub", Cone(P((0, -2.4, -0.6)), P((0, -2.25, -1.1)), 0.07 * hs), 0.03)]  # split lip
        for sx in (-1, 1):
            det.append(("add", E((sx * 0.55, -1.95, -0.85), (0.5, 0.45, 0.42)), 0.2))  # puffed cheek
            det.append(("sub", Sphere(P((sx * 1.1, -1.15, 0.35)), 0.42 * hs), 0.1))
            det.append(("add", Sphere(P((sx * 1.05, -1.0, 0.33)), 0.38 * hs), 0.04))  # big side eye
            if cover not in ("helm", "hood"):
                root = P((sx * 0.6, 0.5, 1.55))
                tip = P((sx * 1.0, 1.3, 5.2))
                nr = _n(Rh @ np.array([sx * 0.2, -1.0, 0.1]))
                M = _basis(nr, tip - root)
                det.append(("add", Ellipsoid(lerp(root, tip, 0.5), np.array([0.7 * hs, 0.42 if not config.FDM else 0.55, 1.95 * hs]),
                                             np.stack([M[:, 0], M[:, 2], M[:, 1]], 1)), 0.2))
                if not config.FDM:
                    det.append(("sub", Ellipsoid(lerp(root, tip, 0.55) + nr * 0.3, np.array([0.4 * hs, 0.2, 1.4 * hs]),
                                                 np.stack([M[:, 0], M[:, 2], M[:, 1]], 1)), 0.1))  # cupped inner ear
        self.P = P
        return body, det, P

    def skull(self, hero):  # the rounded cranium, so a circlet sits on it
        return (0.0, 0.2, 0.3), (1.65, 1.9, 1.7)

    def head_detail(self, f, hero, P, cover):
        hs = hero.hs
        fur_pass(f, [FurRegion([(P((0, 0.6, 0.6)), P((0, -1.6, -0.6)), 2.4 * hs)], hero.Rh @ np.array([0, 1.0, 0.2]), 0.34, 2.2, 0.08, hero.seed)],
                 FurRegion([], (0, 0.3, -1.0), 0.4, 2.4, 0.0, hero.seed + 1), band=0.9)

    def feet(self, f, hero):
        J, g, s = hero.J, hero.g, hero.s
        rf = config.r_feature
        for sx in (-1, 1):
            an = J[("ankle", sx)]
            fw = _n(np.array([J[("toe", sx)][0], J[("toe", sx)][1], 0.0]))
            M = _basis((0, 0, 1), fw)
            c = np.array([an[0], an[1], g + 0.55 * s]) + fw * 1.4 * s
            f.add(Cone(an, c - fw * 1.2 * s, 0.7 * s, 0.75 * s), k=0.4)
            f.add(Ellipsoid(c, np.array([0.85, 2.4, 0.6]) * s, M), k=0.4)  # long foot
            for j in (-1, 0, 1):
                t = c + fw * 2.0 * s + np.cross(fw, (0, 0, 1.0)) * j * 0.45 * s
                f.add(Sphere(t - np.array([0, 0, 0.12 * s]), rf(0.34 * s)), k=0.15)  # toes

    def extras(self, f, hero):
        f.add(Sphere(hero.Pp((0, 2.4, 0.4)), 0.95 * hero.s), k=0.4)  # round tail


KIT = Harengon()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/harengon.py", "race": {"key": "harengon", "name": "Harengon"}}
# ///
