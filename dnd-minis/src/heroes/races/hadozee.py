"""Hadozee: simian sailors of wildspace: a monkey face (a heavy brow ridge, a short muzzle, deep-set eyes,
small round ears), fur over the head and the bare limbs, gliding membranes stretched from the forearms to
the hips, a long prehensile tail and hand-like bare feet."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed.biped import lerp
from detailed.canine import FurRegion, _basis, _n, fur_pass
from detailed.human import Blade, Inter, Plane

from heroes.core import RaceKit
from heroes.races.beast import add_tail, tail_path

BODY = {"scale": 0.98, "head_scale": 1.12, "bulk": 0.95, "arm_mul": 1.1, "leg_mul": 0.92}
TAGS = {"race": "hadozee", "creature_type": "humanoid", "features": ["monkey face", "fur", "gliding membranes", "tail"]}


class Hadozee(RaceKit):
    KEY = "hadozee"
    NAME = "Hadozee"
    BODY = BODY
    FEET = "bare"
    FLAGS = ("muzzle", "tail")
    HEADGEAR = ("circlet", "goggles", "cap", "hat", "none")
    TAGS = TAGS
    COLOR = (140, 126, 112)

    def head(self, hero, cover):
        J, hs, Rh = hero.J, hero.hs, hero.Rh
        C = J["head"]
        P = lambda q: C + Rh @ (np.asarray(q, float) * hs)
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        body = [("add", E((0, 0.3, 0.3), (1.8, 2.0, 1.85)), 0.0),
                ("add", E((0, -1.6, -0.7), (1.05, 1.0, 0.85)), 0.6),  # short muzzle
                ("add", E((0, -1.85, 0.4), (1.45, 0.5, 0.38)), 0.3)]  # heavy brow
        det = [("sub", Cone(P((-0.7, -2.45, -1.0)), P((0.7, -2.45, -1.0)), 0.07 * hs), 0.03)]
        for sx in (-1, 1):
            det.append(("sub", Sphere(P((sx * 0.6, -2.0, 0.0)), 0.36 * hs), 0.1))
            det.append(("add", Sphere(P((sx * 0.6, -1.82, -0.02)), 0.28 * hs), 0.04))
            det.append(("sub", Sphere(P((sx * 0.22, -2.55, -0.45)), 0.1 * hs), 0.02))  # nostril
            if cover not in ("helm", "hood"):
                det.append(("add", E((sx * 1.85, 0.2, -0.1), (0.3, 0.55, 0.6)), 0.15))  # round ear
        self.P = P
        return body, det, P

    def head_detail(self, f, hero, P, cover):
        hs, s = hero.hs, hero.s
        regions = [FurRegion([(P((0, 0.8, 0.6)), P((0, -0.8, 0.8)), 2.3 * hs)], hero.Rh @ np.array([0, 1.0, 0.0]), 0.38, 2.4, 0.1, hero.seed)]
        if self.tail is not None:
            pts = self.tail
            regions.append(FurRegion([(pts[i], pts[i + 1], 1.0 * s) for i in range(len(pts) - 1)], pts[-1] - pts[0], 0.38, 2.4, 0.1, hero.seed + 2))
        fur_pass(f, regions, FurRegion([], (0, 0.3, -1.0), 0.45, 2.4, 0.0, hero.seed + 4), band=0.85)

    def extras(self, f, hero):
        J, s = hero.J, hero.s
        t = config.fdm_pick(0.9, 1.05)
        for sx in (-1, 1):  # gliding membrane: forearm to hip, folded slack
            el, wr, hp = J[("elbow", sx)], J[("wrist", sx)], J[("hip", sx)]
            if wr[2] > J[("sh", sx)][2] - 1.0 * s:
                continue  # raised arm: membrane would stretch into a thin sheet
            a, b = lerp(el, wr, 0.6), hp + hero.side_c * sx * 0.6 * s
            d = b - a
            span = float(np.linalg.norm(d))
            if span > 6.0 * s:
                a = b - d * (6.0 * s / span)
            c = (a + b + J[("sh", sx)]) / 3 + hero.side_c * sx * 0.8 * s
            nrm = _n(np.cross(b - a, J[("sh", sx)] - a))
            L = float(np.linalg.norm(b - a))
            mid = lerp(lerp(a, b, 0.5), c, 0.6)  # the slack sheet bows out between forearm and hip
            f.add(Blade([a, mid, b], np.array([0.45 * s, 0.3 * L, 0.5 * s]), t, nrm), k=0.4)  # even thickness, rounded rim
        pts = tail_path(hero, length=14.0, side=-1.0, lift=1.2)
        add_tail(f, pts, config.r_haft(0.55 * s), config.r_haft(0.42))
        self.tail = pts

    def feet(self, f, hero):
        from heroes.races.beast import clawed_feet
        clawed_feet(f, hero, sf=1.1, toes=4)

    def skull(self, hero):
        return (0.0, 0.3, 0.3), (1.8, 2.0, 1.85)


KIT = Hadozee()
KIT.tail = None


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/hadozee.py", "race": {"key": "hadozee", "name": "Hadozee"}}
# ///
