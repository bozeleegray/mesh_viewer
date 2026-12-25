"""Giff: hippopotamus-folk of wildspace, huge and heavy: a hippo head (a massive, broad, squared muzzle with
nostrils raised on top, small eyes and small rounded ears set high, a wide mouth line with two short lower
tusks), a thick neck and a heavy body."""
import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere

from heroes.core import RaceKit

BODY = {"scale": 1.12, "head_scale": 1.08, "bulk": 1.25, "chest_mul": 1.15, "belly": 0.8, "span_mul": 1.06, "hand_mul": 1.12}
TAGS = {"race": "giff", "creature_type": "humanoid", "features": ["hippo head", "tusks", "massive"]}


class Giff(RaceKit):
    KEY = "giff"
    NAME = "Giff"
    BODY = BODY
    FLAGS = ("muzzle",)
    HEADGEAR = ("circlet", "skullcap", "none")
    TAGS = TAGS
    COLOR = (134, 128, 126)

    def head(self, hero, cover):
        J, hs, Rh = hero.J, hero.hs, hero.Rh
        rf = config.r_feature
        C = J["head"]
        P = lambda q: C + Rh @ (np.asarray(q, float) * hs)
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        body = [("add", E((0, 0.3, 0.4), (1.8, 1.9, 1.6)), 0.0),
                ("add", E((0, -1.7, -0.6), (1.75, 1.6, 1.35)), 0.6),  # massive muzzle
                ("add", E((0, -2.4, -0.4), (1.6, 0.9, 1.1)), 0.4),
                ("add", E((0, 0.6, -1.7), (1.9, 1.6, 1.4)), 0.8)]  # thick neck
        det = [("sub", Cone(P((-1.5, -2.0, -1.0)), P((0, -3.25, -1.0)), 0.08 * hs), 0.03),
               ("sub", Cone(P((0, -3.25, -1.0)), P((1.5, -2.0, -1.0)), 0.08 * hs), 0.03)]
        for sx in (-1, 1):
            det.append(("add", Sphere(P((sx * 0.55, -2.6, 0.55)), 0.34 * hs), 0.12))  # raised nostril mound
            det.append(("sub", Sphere(P((sx * 0.55, -2.8, 0.7)), 0.13 * hs), 0.02))
            det.append(("add", Sphere(P((sx * 1.05, -0.9, 0.9)), 0.3 * hs), 0.06))  # small high eye
            if cover not in ("helm",):
                det.append(("add", E((sx * 1.2, 0.7, 1.6), (0.35, 0.3, 0.45)), 0.1))  # small ear
            det.append(("add", Cone(P((sx * 0.9, -2.75, -1.3)), P((sx * 1.0, -3.0, -0.75)), max(rf(0.24 * hs), 0.34), 0.32), 0.06))  # tusk
        return body, det, P

    def skull(self, hero):
        return (0.0, 0.3, 0.4), (1.8, 1.9, 1.6)


KIT = Giff()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/giff.py", "race": {"key": "giff", "name": "Giff"}}
# ///
