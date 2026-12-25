"""Plasmoid: amorphous ooze-folk holding a humanoid shape: a smooth, featureless, gently drooping head
with two eye-spots and a faint mouth, a body surface rippled and dripping: drips running down from the jaw
and the hands, and the feet spreading into puddles on the base."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed.canine import _n
from detailed.goblin import texture

from heroes.core import RaceKit

BODY = {"scale": 1.0, "head_scale": 1.14, "bulk": 1.05, "chest_mul": 1.02, "belly": 0.4}
TAGS = {"race": "plasmoid", "creature_type": "ooze", "features": ["amorphous", "drips", "featureless face"]}


class Plasmoid(RaceKit):
    KEY = "plasmoid"
    NAME = "Plasmoid"
    BODY = BODY
    FEET = "bare"
    FLAGS = ("bald",)
    HEADGEAR = ("circlet", "goggles", "hat", "cap", "hood", "none")
    TAGS = TAGS
    COLOR = (136, 140, 134)

    def head(self, hero, cover):
        hero.flags.add("bald")
        J, hs, Rh = hero.J, hero.hs, hero.Rh
        C = J["head"]
        P = lambda q: C + Rh @ (np.asarray(q, float) * hs)
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        body = [("add", E((0, 0.1, 0.2), (1.9, 2.1, 2.2)), 0.0), ("add", E((0, -0.4, -1.1), (1.85, 1.8, 1.6)), 0.8)]  # drooping
        det = [("sub", Cone(P((-0.4, -2.05, -1.0)), P((0.4, -2.05, -1.0)), 0.06 * hs), 0.03)]
        for sx in (-1, 1):
            det.append(("sub", Sphere(P((sx * 0.6, -2.0, 0.1)), 0.3 * hs), 0.15))  # eye-spot
            det.append(("add", Sphere(P((sx * 0.6, -1.85, 0.1)), 0.22 * hs), 0.06))
        return body, det, P

    def head_detail(self, f, hero, P, cover):
        hs, Rh = hero.hs, hero.Rh
        rf = config.r_feature
        if not config.FDM:
            C = hero.J["head"]

            def where(X):
                return np.linalg.norm((X - C) @ Rh / hs, axis=1) < 2.8
            texture(f, where, 0.05, 0.7, hero.seed, band=0.3)  # gentle ripples
        for x in (-1.0, 0.2, 0.9):  # drips from the jaw
            q = f.surface_point(P((x, -0.6, -1.8)), Rh @ np.array([0, -0.3, -1.0]), t_max=4.0 * hs)
            if q is not None:
                f.add(Cone(q, q - np.array([0, 0, 0.8 * hs]), 0.36 * hs, 0.3), k=0.2)
                f.add(Sphere(q - np.array([0, 0, 0.85 * hs]), 0.34 * hs), k=0.1)

    def feet(self, f, hero):
        J, g, s = hero.J, hero.g, hero.s
        for sx in (-1, 1):
            an = J[("ankle", sx)]
            f.add(Cone(an + np.array([0, 0, 0.4 * s]), np.array([an[0], an[1], g + 0.3]), 0.85 * s, 1.0 * s), k=0.4)
            f.add(Ellipsoid(np.array([an[0], an[1] - 0.6 * s, g + 0.2]), np.array([1.6, 2.0, 0.4]) * s), k=0.5)  # puddle

    def hand_detail(self, f, hero, c, axis, back):
        f.add(Cone(np.asarray(c, float), np.asarray(c, float) - np.array([0, 0, 1.0 * hero.s]), 0.4 * hero.s, 0.3), k=0.2)
        f.add(Sphere(np.asarray(c, float) - np.array([0, 0, 1.05 * hero.s]), 0.34 * hero.s), k=0.1)


KIT = Plasmoid()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/plasmoid.py", "race": {"key": "plasmoid", "name": "Plasmoid"}}
# ///
