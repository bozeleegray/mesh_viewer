"""Grung: small, poisonous frog-folk: Small (14 mm to the crown) with a big, wide, flat frog head (a broad
mouth line from cheek to cheek, bulging eyes high on the head with lids, nostril bumps, a throat pouch),
smooth skin with a few glands, long thin limbs, sticky toe pads on the fingers' backs, and long webbed frog
feet."""
import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed.canine import _basis, _n

from heroes.core import RaceKit

BODY = {"scale": 0.56, "head_scale": 1.7, "torso_mul": 0.9, "leg_mul": 1.05, "arm_mul": 1.05, "bulk": 0.9, "size": "S",
        "ankle": 1.3, "hand_mul": 1.1}
TAGS = {"race": "grung", "creature_type": "humanoid", "features": ["frog head", "bulging eyes", "webbed feet", "smooth skin"]}


class Grung(RaceKit):
    KEY = "grung"
    NAME = "Grung"
    BODY = BODY
    FEET = "bare"
    FLAGS = ("muzzle",)
    HEADGEAR = ("circlet", "goggles", "none")
    TAGS = TAGS
    COLOR = (122, 138, 120)

    def head(self, hero, cover):
        J, hs, Rh = hero.J, hero.hs, hero.Rh
        C = J["head"] + Rh @ np.array([0, -0.2, -0.6]) * hs
        P = lambda q: C + Rh @ (np.asarray(q, float) * hs)
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        body = [("add", E((0, 0, 0), (2.1, 2.0, 1.3)), 0.0),  # wide flat head
                ("add", E((0, -0.8, -0.6), (1.9, 1.6, 0.85)), 0.5),
                ("add", E((0, 0.2, -1.1), (1.4, 1.2, 0.8)), 0.5)]  # throat pouch
        det = [("sub", Cone(P((-1.9, -0.6, -0.55)), P((0, -2.25, -0.55)), 0.08 * hs), 0.03),
               ("sub", Cone(P((0, -2.25, -0.55)), P((1.9, -0.6, -0.55)), 0.08 * hs), 0.03)]  # wide mouth line
        for sx in (-1, 1):
            det.append(("add", Sphere(P((sx * 0.95, -0.7, 1.0)), 0.62 * hs), 0.2))  # bulging eye
            det.append(("add", E((sx * 0.95, -0.75, 1.35), (0.6, 0.55, 0.22)), 0.06))  # lid
            det.append(("add", Sphere(P((sx * 0.3, -2.05, 0.2)), 0.16 * hs), 0.05))  # nostril bump
            for g in range(2):
                det.append(("add", Sphere(P((sx * (1.2 + 0.4 * g), 0.4 + 0.5 * g, 0.7)), 0.18 * hs), 0.06))  # glands
        return body, det, P

    def feet(self, f, hero):
        J, g, s = hero.J, hero.g, hero.s
        rf = config.r_feature
        for sx in (-1, 1):
            an = J[("ankle", sx)]
            fw = _n(np.array([J[("toe", sx)][0], J[("toe", sx)][1], 0.0]))
            side = np.cross(fw, (0, 0, 1.0))
            base = np.array([an[0], an[1], g + 0.35 * s])
            f.add(Cone(an, base, 0.55 * s, 0.6 * s), k=0.3)
            tips = []
            for j in (-1.0, -0.35, 0.35, 1.0):
                d = _n(fw + side * j * 0.45)
                tip = base + d * 2.6 * s
                f.add(Cone(base, tip, rf(0.32 * s), rf(0.22 * s)), k=0.15)
                f.add(Sphere(tip, rf(0.36 * s)), k=0.08)  # toe pad
                tips.append(tip)
            web = [(tips[i] + tips[i + 1]) / 2 * 0.6 + base * 0.4 for i in range(3)]
            for w in web:
                f.add(Ellipsoid(w, np.array([0.9 * s, 0.9 * s, config.fdm_pick(0.3, 0.5)]), _basis((0, 0, 1.0), fw)), k=0.15)  # webbing

    def skull(self, hero):
        return (0.0, -0.2, -0.6), (2.1, 2.0, 1.3)


KIT = Grung()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/grung.py", "race": {"key": "grung", "name": "Grung"}}
# ///
