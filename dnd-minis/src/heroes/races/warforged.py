"""Warforged: living constructs of wood, stone and metal: a helmeted head of plates (a smooth face plate
with a brow ridge, deep eye slits and a mouth grille, cheek plates, a raised crest down the crown), and a
body of plates over fibrous bundles: segmented plates on the shoulders, ridged cable bundles on the bare
forearms, a plated sternum and rivets at the joints."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere
from detailed.biped import grad, lerp, tube
from detailed.canine import _basis, _n

from heroes.core import RaceKit

BODY = {"scale": 1.06, "head_scale": 1.06, "bulk": 1.08, "chest_mul": 1.06, "hand_mul": 1.05}
TAGS = {"race": "warforged", "creature_type": "construct", "features": ["construct", "plates", "face plate", "cables"]}


class Warforged(RaceKit):
    KEY = "warforged"
    NAME = "Warforged"
    BODY = BODY
    FLAGS = ("bald",)
    HEADGEAR = ("circlet", "goggles", "hood", "skullcap", "none")
    TAGS = TAGS
    COLOR = (130, 130, 128)

    def head(self, hero, cover):
        hero.flags.add("bald")
        J, hs, Rh = hero.J, hero.hs, hero.Rh
        rf = config.r_feature
        C = J["head"]
        P = lambda q: C + Rh @ (np.asarray(q, float) * hs)
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        body = [("add", E((0, 0.3, 0.2), (1.8, 2.15, 2.1)), 0.0),
                ("add", E((0, -1.0, -0.8), (1.45, 1.35, 1.45)), 0.4),
                ("add", Box(P((0, -1.9, -0.4)), np.array([1.05, 0.45, 1.45]) * hs, 0.35 * hs, Rh), 0.25)]  # face plate
        det = [("add", Box(P((0, -2.2, 0.55)), np.array([1.15, 0.28, 0.2]) * hs, 0.12 * hs, Rh), 0.08)]  # brow ridge
        for sx in (-1, 1):
            det.append(("sub", Box(P((sx * 0.55, -2.35, 0.15)), np.array([0.4, 0.3, 0.1]) * hs, 0.05, Rh), 0.03))  # eye slit
            det.append(("add", Box(P((sx * 1.35, -1.2, -0.7)), np.array([0.3, 0.9, 0.9]) * hs, 0.2 * hs, Rh), 0.15))  # cheek plate
        for z in (-1.15, -1.4, -1.65):
            det.append(("sub", Box(P((0, -2.35, z)), np.array([0.5, 0.3, 0.05]) * hs, 0.03, Rh), 0.02))  # mouth grille
        if cover in ("none", "circlet", "goggles"):
            pts = [P((0, -1.8 + 3.2 * u, 1.55 + 0.9 * math.sin(math.pi * u * 0.9))) for u in np.linspace(0, 1, 7)]
            det += [("add", Cone(a, b, rf(0.3 * hs), rf(0.26 * hs)), 0.1) for a, b in zip(pts[:-1], pts[1:])]  # crest
        return body, det, P

    def extras(self, f, hero):
        J, s = hero.J, hero.s
        rf = config.r_feature
        b = hero.body["bulk"]
        bare_fore = hero.cls.KEY in ("barbarian", "monk", "druid", "artificer")
        for sx in (-1, 1):
            el, wr = J[("elbow", sx)], J[("wrist", sx)]
            if bare_fore:  # ridged cable bundles along the forearm
                ax = _n(wr - el)
                u = _n(np.cross(ax, (0, 0, 1.0)))
                v = np.cross(ax, u)
                for k in range(6):
                    a = 2 * math.pi * k / 6
                    d = u * math.cos(a) + v * math.sin(a)
                    pts = [q for q in (f.surface_point(lerp(el, wr, t), d, t_max=2.5 * s * b) for t in np.linspace(0.15, 0.85, 5)) if q is not None]
                    if len(pts) > 2:
                        tube(f, pts, [rf(0.2)] * len(pts), k=0.1)
            q = f.surface_point(el, _n(el - lerp(J[("sh", sx)], wr, 0.5)), t_max=2.5 * s * b)
            if q is not None:  # rivet at the elbow joint
                f.add(Sphere(q, max(rf(0.28), 0.3)), k=0.04)
        if hero.cls.KEY in ("barbarian", "monk"):  # plated sternum
            q = f.surface_point(J["chest"], hero.fwd_c, t_max=5.0 * s * b)
            if q is not None:
                nq = grad(f, q)
                f.add(Box(q + nq * 0.1, np.array([0.9, 2.2, 0.3]) * np.array([s, s, 1.0]), 0.25, _basis(nq, hero.up_c)), k=0.1)

    def skull(self, hero):
        return (0.0, 0.3, 0.2), (1.8, 2.15, 2.1)


KIT = Warforged()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/warforged.py", "race": {"key": "warforged", "name": "Warforged"}}
# ///
