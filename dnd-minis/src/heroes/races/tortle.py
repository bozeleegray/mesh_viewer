"""Tortle: turtle-folk: a domed carapace on the back (raised scutes with grooved seams, a rim of marginal
scutes, a flared lower edge), a beaked turtle head (a rounded skull, a hooked horny beak, heavy-lidded eyes)
on a thick neck, scaly skin on the head and neck, thick limbs, and stubby bare clawed feet."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed.biped import grad, lerp
from detailed.canine import _basis, _n
from detailed.folk import Torus
from detailed.human import Inter, Plane

from heroes.core import RaceKit
from heroes.races.beast import clawed_feet, scales

BODY = {"scale": 1.0, "head_scale": 1.08, "bulk": 1.15, "chest_mul": 1.12, "belly": 0.6, "leg_mul": 0.92}
TAGS = {"race": "tortle", "creature_type": "humanoid", "features": ["shell", "beak", "scales"]}


class Tortle(RaceKit):
    KEY = "tortle"
    NAME = "Tortle"
    BODY = BODY
    FEET = "bare"
    FLAGS = ("muzzle", "shell", "no_cloak")
    HEADGEAR = ("circlet", "goggles", "none")
    TAGS = TAGS
    COLOR = (130, 134, 116)

    def head(self, hero, cover):
        J, hs, Rh = hero.J, hero.hs, hero.Rh
        rf = config.r_feature
        C = J["head"] + Rh @ np.array([0, -0.3, -0.3]) * hs
        P = lambda q: C + Rh @ (np.asarray(q, float) * hs)
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        body = [("add", E((0, 0.2, 0.2), (1.6, 2.0, 1.55)), 0.0),
                ("add", E((0, -1.2, -0.4), (1.2, 1.2, 1.05)), 0.5),
                ("add", Cone(J["neck"] - hero.up_c * 1.0 * hero.s, P((0, 0.8, -0.9)), 1.35 * hero.s, 1.3 * hs), 0.6)]
        det = [("add", Cone(P((0, -2.0, 0.1)), P((0, -2.55, -0.55)), 0.5 * hs, 0.22 * hs), 0.12),  # hooked beak
               ("sub", Cone(P((-0.9, -1.8, -0.75)), P((0.9, -1.8, -0.75)), 0.07 * hs), 0.03)]
        for sx in (-1, 1):
            det.append(("sub", Sphere(P((sx * 0.85, -1.4, 0.35)), 0.36 * hs), 0.1))
            det.append(("add", Sphere(P((sx * 0.82, -1.28, 0.33)), 0.3 * hs), 0.04))
            det.append(("add", E((sx * 0.82, -1.4, 0.55), (0.42, 0.25, 0.14)), 0.06))  # heavy lid
        self.C = C
        return body, det, P

    def head_detail(self, f, hero, P, cover):
        scales(f, hero, [(hero.J["neck"] - hero.up_c * 1.0 * hero.s, P((0, 0.8, -0.9)), 1.6 * hero.s)],
               [(P((0, 0.2, 0.2)), P((0, -1.4, -0.4)), 1.9 * hero.hs)], hero.seed)

    def extras(self, f, hero):
        """Carapace: a dome on the back (shell thickness 1.2 mm), raised scutes and a marginal rim."""
        J, s = hero.J, hero.s
        rf = config.r_feature
        up, back, side = hero.up_c, -hero.fwd_c, hero.side_c
        c = hero.Pc((0, 1.2, -1.2))
        R = np.stack([side, back, up], 1)
        dome = Ellipsoid(c, np.array([4.0, 2.9, 4.8]) * s * hero.girth, R)
        f.add(Inter(dome, Plane(c - back * 0.6 * s, -back), 0.3), k=0.6)
        rim = []
        for a in np.linspace(-math.pi, math.pi, 41):
            o = c + (side * math.cos(a) * 3.6 + up * math.sin(a) * 4.4) * s * hero.girth
            q = f.surface_point(o + back * 3.5 * s, -back, t_max=8.0 * s)
            if q is not None:
                rim.append(q)
        for a_, b_ in zip(rim[:-1], rim[1:]):
            if np.linalg.norm(b_ - a_) < 2.0:
                f.add(Cone(a_, b_, config.fdm_pick(0.45, 0.6) * max(1.0, s)), k=0.2)
        for i, (x, z) in enumerate(((0, 2.4), (0, 0.6), (0, -1.2), (0, -3.0), (-2.0, 1.5), (2.0, 1.5), (-2.1, -0.6), (2.1, -0.6),
                                    (-1.8, -2.6), (1.8, -2.6))):
            o = c + (side * x + up * z) * s * hero.girth
            q = f.surface_point(o + back * 4.0 * s, -back, t_max=8.0 * s)
            if q is None:
                continue
            nq = grad(f, q)
            f.add(Ellipsoid(q - nq * 0.05, np.array([1.0, 1.0, 0.32]) * np.array([s, s, 1.0]), _basis(nq, up)), k=0.25)  # scute
            if not config.FDM:
                f.sub(Torus(q + nq * 0.12, nq, 1.05 * s, 0.08), k=0.03)  # seam

    def feet(self, f, hero):
        clawed_feet(f, hero, sf=1.2, toes=3)

    def skull(self, hero):
        return (0.0, -0.1, -0.1), (1.6, 2.0, 1.55)


KIT = Tortle()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/tortle.py", "race": {"key": "tortle", "name": "Tortle"}}
# ///
