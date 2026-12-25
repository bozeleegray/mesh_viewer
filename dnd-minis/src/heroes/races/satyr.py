"""Satyr: fey of the wild places, human-height: the naturalistic head with goat horns rising from the
forehead, sweeping up and back and turning out at the tips (growth rings), pointed goat ears, a short
goatee, tousled hair; shaggy lower legs ending in cloven hooves."""
import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid
from detailed.biped import lerp
from detailed.canine import FurRegion, _n, fur_pass
from detailed.satyr import _hoof_ops, _horn

from heroes.core import RaceKit
from heroes.races.human import natural_head
from heroes.races.variants import pointed_ear_ops

BODY = {"scale": 1.02, "head_scale": 1.12, "bulk": 0.96}
TAGS = {"race": "satyr", "creature_type": "fey", "features": ["goat horns", "hooves", "goatee", "pointed ears"]}


class Satyr(RaceKit):
    KEY = "satyr"
    NAME = "Satyr"
    BODY = BODY
    FEET = "hoof"
    FLAGS = ("horns",)
    HEADGEAR = ("circlet", "goggles", "none")
    TAGS = TAGS
    COLOR = (140, 128, 112)

    def head(self, hero, cover):
        hb, hd, P = natural_head(hero, cover, jaw=0.95, age=0.2, hair_n=50, hair_len=(1.2, 1.9), seed_off=28, ears=False)
        hs, Rh = hero.hs, hero.Rh
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        hd = hd + pointed_ear_ops(hero, P, length=1.0, up=0.1, back=0.45, width=0.5)  # goat ears, out to the sides
        hd.append(("add", E((0, -1.9, -2.2), (0.55, 0.5, 0.75)), 0.3))  # goatee
        return hb, hd, P

    def head_detail(self, f, hero, P, cover):
        for sx in (-1, 1):
            _horn(f, P, sx, s=hero.hs / 1.19)

    def feet(self, f, hero):
        J, s = hero.J, hero.s
        for sx in (-1, 1):
            kn, an = J[("knee", sx)], J[("ankle", sx)]
            fw = _n(np.array([J[("toe", sx)][0], J[("toe", sx)][1], 0.0]))
            f.add(Ellipsoid(lerp(kn, an, 0.55), np.array([1.15, 1.15, 2.2]) * s, np.eye(3)), k=0.5)  # shaggy shank
            bottom = np.array([an[0], an[1], hero.g + 0.05]) + fw * 0.3 * s
            adds, cuts = _hoof_ops(an + np.array([0, 0, 0.1]), bottom, fw)
            for op, q, k in adds + cuts:
                f.apply(q, op, k)
        caps = [(lerp(J[("knee", sx)], J[("ankle", sx)], 0.1), J[("ankle", sx)] + np.array([0, 0, 0.4]), 1.5 * s) for sx in (-1, 1)]
        fur_pass(f, [FurRegion(caps, (0, 0.1, -1.0), 0.42, 2.6, 0.14, hero.seed)], FurRegion([], (0, 0, -1.0), 0.4, 2.4, 0.0, hero.seed + 1), band=0.9)


KIT = Satyr()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/satyr.py", "race": {"key": "satyr", "name": "Satyr"}}
# ///
