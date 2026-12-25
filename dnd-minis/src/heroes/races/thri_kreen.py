"""Thri-kreen: insectoid nomads: a mantis-like head (a triangular chitin head, large faceted compound eyes,
mandibles closing over the mouth, two long segmented antennae swept back), chitin plates on the bare limbs,
and a second pair of arms below the first, folded at the waist with clawed three-fingered hands."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed.biped import lerp, tube
from detailed.canine import _n, _tip
from detailed.goblin import texture
from detailed.human import two_bone

from heroes.core import RaceKit

BODY = {"scale": 1.04, "head_scale": 1.0, "bulk": 0.9, "chest_mul": 0.95, "leg_mul": 1.04}
TAGS = {"race": "thri-kreen", "creature_type": "monstrosity", "features": ["four arms", "compound eyes", "mandibles", "antennae", "chitin"]}


class ThriKreen(RaceKit):
    KEY = "thri_kreen"
    NAME = "Thri-kreen"
    BODY = BODY
    FLAGS = ("muzzle", "four_arms")
    HEADGEAR = ("circlet", "none")
    TAGS = TAGS
    COLOR = (132, 136, 118)

    def head(self, hero, cover):
        J, hs, Rh = hero.J, hero.hs, hero.Rh
        rf = config.r_feature
        C = J["head"]
        P = lambda q: C + Rh @ (np.asarray(q, float) * hs)
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        body = [("add", E((0, 0.2, 0.6), (1.9, 1.7, 1.5)), 0.0),
                ("add", E((0, -1.2, -0.6), (1.1, 1.3, 1.3)), 0.6),  # tapering face
                ("add", E((0, -1.8, -1.5), (0.7, 0.8, 0.6)), 0.4)]
        det = []
        for sx in (-1, 1):
            det.append(("add", E((sx * 1.3, -0.9, 0.5), (0.75, 0.9, 0.85)), 0.15))  # compound eye
            m0, m1 = P((sx * 0.55, -2.0, -1.7)), P((sx * 0.15, -2.5, -2.0))
            det.append(("add", Cone(m0, m1, max(rf(0.3 * hs), 0.32), 0.3), 0.08))  # mandible
            a0 = P((sx * 0.55, -1.2, 1.6))
            pts = [a0 + Rh @ np.array([sx * 0.3 * u, 1.6 * u, 1.8 * math.sin(u * 1.4)]) * hs for u in np.linspace(0, 1.0, 6)]
            det += [("add", Cone(a, b, 0.32, 0.3), 0.05) for a, b in zip(pts[:-1], pts[1:])]  # antenna
        self.P = P
        return body, det, P

    def head_detail(self, f, hero, P, cover):
        if config.FDM:
            return
        hs, Rh = hero.hs, hero.Rh
        for sx in (-1, 1):  # faceted eyes
            c = P((sx * 1.3, -0.9, 0.5))

            def where(X, c=c):
                return np.linalg.norm(X - c, axis=1) < 0.9 * hs
            texture(f, where, 0.06, 0.18, hero.seed + sx, band=0.2)

    def extras(self, f, hero):
        J, s = hero.J, hero.s
        rf = config.r_feature
        for sx in (-1, 1):  # lower arm pair, folded at the waist
            sh = hero.Pc((sx * 3.0, -0.3, -1.8))
            hand = hero.Pp((sx * 1.2, -3.2, 2.2))
            el, hand2 = two_bone(sh, hand, 4.2 * s, 4.0 * s, (sx * 1.0, 0.3, -0.6))
            tube(f, [sh, el, hand2], [0.75 * s, 0.55 * s, 0.5 * s], k=0.3)
            f.add(Sphere(el, 0.6 * s), k=0.2)
            fw = _n(hand2 - el)
            for j in (-1, 0, 1):  # three clawed fingers
                d = _n(fw + np.cross(fw, (0, 0, 1.0)) * j * 0.4 + np.array([0, 0, -0.2]))
                f.add(Cone(hand2, hand2 + d * 1.1 * s, max(rf(0.24 * s), 0.3), 0.3), k=0.08)
            if not config.FDM:  # chitin plate seams
                for t in (0.3, 0.7):
                    from detailed.folk import Torus
                    f.sub(Torus(lerp(sh, el, t), _n(el - sh), 0.72 * s, 0.07), k=0.02)

    def skull(self, hero):
        return (0.0, 0.2, 0.6), (1.9, 1.7, 1.5)


KIT = ThriKreen()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/thri_kreen.py", "race": {"key": "thri_kreen", "name": "Thri-kreen"}}
# ///
