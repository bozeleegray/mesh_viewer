"""Locathah: fish-folk: a fish head (a broad, rounded skull flowing into the neck, a wide mouth with thick
lips, round lidless eyes on the sides, a dorsal fin from the crown down the back of the neck, fanned cheek
fins), fine scales over the head and neck, gill slits, webbed hands and bare webbed feet."""
import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed.arms import Plate
from detailed.biped import lerp
from detailed.canine import _n

from heroes.core import RaceKit
from heroes.races.beast import scales
from heroes.races.sea_elf import SeaElf

BODY = {"scale": 1.0, "head_scale": 1.12, "bulk": 1.02, "chest_mul": 1.04}
TAGS = {"race": "locathah", "creature_type": "humanoid", "features": ["fish head", "fins", "scales", "gills", "webbed hands"]}


class Locathah(SeaElf):
    KEY = "locathah"
    NAME = "Locathah"
    BODY = BODY
    FEET = "bare"
    FLAGS = ("muzzle",)
    HEADGEAR = ("circlet", "goggles", "none")
    TAGS = TAGS
    COLOR = (130, 138, 128)

    def head(self, hero, cover):
        J, hs, Rh = hero.J, hero.hs, hero.Rh
        rf = config.r_feature
        C = J["head"] + Rh @ np.array([0, 0.1, -0.2]) * hs
        P = lambda q: C + Rh @ (np.asarray(q, float) * hs)
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        body = [("add", E((0, 0.2, 0.2), (1.8, 2.2, 1.9)), 0.0),
                ("add", E((0, -1.2, -0.5), (1.55, 1.3, 1.35)), 0.6),
                ("add", E((0, 0.8, -1.6), (1.7, 1.5, 1.3)), 0.8)]  # flowing into the neck
        det = [("add", E((0, -2.35, -0.95), (0.95, 0.38, 0.3)), 0.12),  # thick upper lip
               ("add", E((0, -2.25, -1.35), (0.9, 0.38, 0.32)), 0.12),  # lower lip
               ("sub", Cone(P((-0.9, -2.55, -1.15)), P((0.9, -2.55, -1.15)), 0.08 * hs), 0.03)]
        for sx in (-1, 1):
            det.append(("add", Sphere(P((sx * 1.35, -1.25, 0.4)), 0.5 * hs), 0.08))  # round side eye
            det.append(("sub", Sphere(P((sx * 1.72, -1.35, 0.45)), 0.14 * hs), 0.02))  # pupil
        self.C = C
        return body, det, P

    def head_detail(self, f, hero, P, cover):
        hs, Rh = hero.hs, hero.Rh
        t = config.fdm_pick(0.6, 0.9)
        scales(f, hero, [], [(P((0, 0.2, 0.2)), P((0, -1.5, -0.6)), 2.2 * hs), (hero.J["neck"], P((0, 0.8, -1.6)), 1.8 * hero.s)], hero.seed)
        pts = [P((0, -0.6 + 2.0 * u, 2.0 - 2.6 * u ** 1.5)) for u in np.linspace(0, 1, 6)]
        for i, (a, b) in enumerate(zip(pts[:-1], pts[1:])):  # dorsal fin
            up = _n(lerp(a, b, 0.5) - P((0, 0.4, -0.4)))
            hgt = (0.9 - 0.12 * i) * hs
            Lg = float(np.linalg.norm(b - a))
            f.add(Plate(lerp(a, b, 0.5), _n(b - a), up, [(-Lg / 2 - 0.1, -0.3), (Lg / 2 + 0.1, -0.3), (Lg / 2, hgt * 0.7), (-Lg / 2, hgt)], t, rr=0.12), k=0.08)
        for sx in (-1, 1):  # fanned cheek fins
            root = P((sx * 1.6, -0.2, -0.6))
            for j, (dy, dz) in enumerate(((0.9, 0.6), (1.2, 0.0), (0.9, -0.6))):
                tip = root + Rh @ np.array([sx * 0.6, dy, dz]) * hs
                f.add(Cone(root, tip, config.r_feature(0.2 * hs), config.r_feature(0.12)), k=0.06)
            f.add(Ellipsoid(root + Rh @ np.array([sx * 0.35, 0.7, 0.0]) * hs, np.array([config.fdm_pick(0.16, 0.5), 0.8 * hs, 0.75 * hs]), Rh), k=0.08)

    def feet(self, f, hero):
        from heroes.races.beast import clawed_feet
        clawed_feet(f, hero, sf=1.15, toes=3)

    def skull(self, hero):
        return (0.0, 0.3, 0.0), (1.8, 2.2, 1.9)


KIT = Locathah()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/locathah.py", "race": {"key": "locathah", "name": "Locathah"}}
# ///
