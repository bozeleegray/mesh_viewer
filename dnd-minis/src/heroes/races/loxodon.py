"""Loxodon: elephant-folk of Ravnica, tall and massive: an elephant head (a high domed brow, small eyes, a long
trunk falling in a soft curve to the chest with a wrinkled, ringed surface and a two-lipped tip, short tusks
curving forward, and large, flat, rounded ears with a rolled rim), wrinkled skin over the head."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed.biped import lerp, tube
from detailed.canine import _basis, _n
from detailed.folk import Torus
from detailed.goblin import texture

from heroes.core import RaceKit
from heroes.races.elemental import head_zone

BODY = {"scale": 1.12, "head_scale": 1.12, "bulk": 1.2, "chest_mul": 1.12, "belly": 0.5, "span_mul": 1.05, "hand_mul": 1.1}
TAGS = {"race": "loxodon", "creature_type": "humanoid", "features": ["trunk", "tusks", "large ears", "wrinkled skin"]}


class Loxodon(RaceKit):
    KEY = "loxodon"
    NAME = "Loxodon"
    BODY = BODY
    FLAGS = ("muzzle",)
    HEADGEAR = ("circlet", "none")
    TAGS = TAGS
    COLOR = (136, 134, 132)

    def head(self, hero, cover):
        J, hs, Rh = hero.J, hero.hs, hero.Rh
        rf = config.r_feature
        C = J["head"]
        P = lambda q: C + Rh @ (np.asarray(q, float) * hs)
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        body = [("add", E((0, 0.0, 0.6), (1.85, 2.0, 2.1)), 0.0),  # high domed brow
                ("add", E((0, -1.1, -0.5), (1.5, 1.4, 1.5)), 0.6)]
        trunk = [P((0, -1.9, -0.4)), P((0, -2.6, -1.6)), P((0, -2.7, -3.0)), P((0.1, -2.35, -4.2)), P((0.25, -2.6, -5.0))]
        body += [("add", Cone(a, b, ra * hs, rb * hs), 0.25) for a, b, ra, rb in
                 zip(trunk[:-1], trunk[1:], (0.85, 0.7, 0.58, 0.5), (0.7, 0.58, 0.5, 0.45))]
        det = []
        for sx in (-1, 1):
            det.append(("sub", Sphere(P((sx * 1.05, -1.55, 0.2)), 0.28 * hs), 0.08))
            det.append(("add", Sphere(P((sx * 1.0, -1.45, 0.2)), 0.22 * hs), 0.03))  # small eye
            t0, t1, t2 = P((sx * 0.6, -1.8, -1.3)), P((sx * 0.85, -2.55, -1.9)), P((sx * 0.8, -3.05, -1.4))
            det += [("add", Cone(t0, t1, max(rf(0.3 * hs), 0.32), max(rf(0.24 * hs), 0.32)), 0.08), ("add", Cone(t1, t2, max(rf(0.24 * hs), 0.32), 0.32), 0.06)]  # tusk
            if cover not in ("helm",):
                ec = P((sx * 2.4, 0.3, -0.2))
                n = _n(Rh @ np.array([sx * 0.35, -1.0, 0.0]))
                det.append(("add", Ellipsoid(ec, np.array([1.9 * hs, config.fdm_pick(0.4, 0.6), 2.2 * hs]), _basis(n, Rh @ np.array([0, 0, 1.0]))[:, [0, 2, 1]]), 0.3))  # big flat ear
                det.append(("add", Torus(ec + n * 0.15, n, 1.85 * hs, max(rf(0.16 * hs), 0.32)), 0.08))  # rolled rim
        tip = trunk[-1]
        det.append(("sub", Sphere(tip + Rh @ np.array([0, -0.2, -0.35]) * hs, 0.22 * hs), 0.03))  # trunk tip opening
        self.trunk = trunk
        return body, det, P

    def head_detail(self, f, hero, P, cover):
        hs = hero.hs
        if not config.FDM:
            for a, b in zip(self.trunk[:-1], self.trunk[1:]):  # rings round the trunk
                ax = _n(b - a)
                for t in np.linspace(0.15, 0.85, 3):
                    c = lerp(a, b, t)
                    f.sub(Torus(c, ax, 0.62 * hs, 0.07), k=0.03)
            texture(f, head_zone(hero, 2.8), 0.06, 0.4, hero.seed + 9, stretch=(1.0, 1.0, 0.5), band=0.3)  # wrinkles

    def skull(self, hero):
        return (0.0, 0.0, 0.6), (1.85, 2.0, 2.1)


KIT = Loxodon()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/loxodon.py", "race": {"key": "loxodon", "name": "Loxodon"}}
# ///
