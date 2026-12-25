"""Autognome: a mechanical gnome: Small (17 mm to the crown) with a big round metal head (riveted seams, two
round glass eyes in rimmed sockets, a grille mouth, a dome cap with a small exhaust stack and a tuning
key), riveted plates over the joints, and a winding key on the back."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere
from detailed.biped import grad, lerp
from detailed.canine import _basis, _n
from detailed.folk import Torus

from heroes.core import RaceKit

BODY = {"scale": 0.66, "head_scale": 1.5, "size": "S", "bulk": 1.04, "ankle": 1.3}
TAGS = {"race": "autognome", "creature_type": "construct", "features": ["construct", "rivets", "glass eyes", "winding key"]}


class Autognome(RaceKit):
    KEY = "autognome"
    NAME = "Autognome"
    BODY = BODY
    FLAGS = ("bald",)
    HEADGEAR = ("goggles", "hat", "cap", "none")
    TAGS = TAGS
    COLOR = (132, 128, 122)

    def head(self, hero, cover):
        hero.flags.add("bald")
        J, hs, Rh = hero.J, hero.hs, hero.Rh
        rf = config.r_feature
        C = J["head"]
        P = lambda q: C + Rh @ (np.asarray(q, float) * hs)
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        body = [("add", E((0, 0.0, 0.0), (2.1, 2.1, 2.1)), 0.0), ("add", E((0, -0.8, -1.2), (1.7, 1.4, 1.1)), 0.4)]
        det = []
        fwd = Rh @ np.array([0, -1.0, 0])
        for sx in (-1, 1):
            ec = P((sx * 0.8, -1.9, 0.2))
            det.append(("add", Torus(ec, fwd, 0.5 * hs, max(rf(0.14 * hs), 0.3)), 0.05))  # eye rim
            det.append(("add", Sphere(ec - fwd * 0.05, 0.42 * hs), 0.04))  # glass eye
        for z in (-1.0, -1.25, -1.5):
            det.append(("sub", Box(P((0, -2.1, z)), np.array([0.65, 0.3, 0.05]) * hs, 0.03, Rh), 0.02))  # grille
        for a in np.linspace(-math.pi * 0.85, math.pi * 0.85, 9):  # riveted seam over the crown
            det.append(("add", Sphere(P((2.13 * math.sin(a), -0.1, 2.13 * math.cos(a) * 0.98)), max(rf(0.14 * hs), 0.3)), 0.03))
        if cover in ("none", "goggles"):
            stack = P((0.9, 0.6, 1.8))
            det.append(("add", Cone(stack, stack + Rh @ np.array([0.15, 0.2, 1.1]) * hs, 0.32 * hs, 0.36 * hs), 0.08))  # exhaust stack
            key = P((-0.8, 0.3, 2.0))
            det.append(("add", Cone(key, key + Rh @ np.array([0, 0, 0.8]) * hs, rf(0.16 * hs)), 0.05))
            det.append(("add", Ellipsoid(key + Rh @ np.array([0, 0, 1.0]) * hs, np.array([0.55, 0.15 if not config.FDM else 0.3, 0.35]) * hs, Rh), 0.05))
        return body, det, P

    def extras(self, f, hero):
        J, s = hero.J, hero.s
        rf = config.r_feature
        q = f.surface_point(J["chest"], -hero.fwd_c, t_max=5.0 * s * hero.girth)
        if q is not None and not hero.has("pack_back"):  # winding key on the back
            back = -hero.fwd_c
            f.add(Cone(q, q + back * 1.2 * s, rf(0.25), rf(0.25)), k=0.06)
            M = _basis(back, hero.up_c)
            for sg in (-1, 1):
                f.add(Ellipsoid(q + back * 1.4 * s + M[:, 0] * sg * 0.7 * s, np.array([0.7 * s, 0.45 * s, config.fdm_pick(0.3, 0.5)]),
                                np.stack([M[:, 0], M[:, 1], M[:, 2]], 1)), k=0.05)
        for sx in (-1, 1):
            for jn in ("elbow", "knee"):
                c = J[(jn, sx)]
                q = f.surface_point(c - hero.fwd_c * 0.0, _n(np.array([sx * 1.0, -0.6, 0.0])), t_max=3.0 * s)
                if q is not None:
                    f.add(Sphere(q, max(rf(0.25), 0.3)), k=0.04)  # joint rivet

    def skull(self, hero):
        return (0.0, 0.0, 0.0), (2.1, 2.1, 2.1)


KIT = Autognome()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/autognome.py", "race": {"key": "autognome", "name": "Autognome"}}
# ///
