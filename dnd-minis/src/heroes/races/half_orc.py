"""Half-Orc: human height, heavier build. The naturalistic head with orcish features: a heavy bossed brow
with frown furrows, a broad flat nose, a strong jutting jaw with a thick lower lip, two short lower tusks
rising past the upper lip, and slightly pointed ears; short hair."""
import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed.canine import _tip
from detailed.parts import bezier_tube_ops

from heroes.core import RaceKit
from heroes.races.human import natural_head
from heroes.races.variants import pointed_ear_ops

BODY = {"scale": 1.06, "head_scale": 1.12, "bulk": 1.1, "chest_mul": 1.08}
TAGS = {"race": "half-orc", "creature_type": "humanoid", "features": ["tusks", "pointed ears", "muscular"]}


def orcish_face(hero, P, tusk=1.0):
    hs, Rh = hero.hs, hero.Rh
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
    ops = [("add", E((0, -1.95, 0.55), (1.45, 0.52, 0.42)), 0.3),
           ("add", E((0, -2.4, -0.5), (0.68, 0.42, 0.38)), 0.22),
           ("add", E((0, -1.3, -1.6), (1.65, 1.2, 0.95)), 0.45),
           ("add", E((0, -2.3, -1.5), (0.95, 0.38, 0.28)), 0.2)]
    for sx in (-1, 1):
        ops.append(("add", E((sx * 0.8, -2.05, 0.72), (0.6, 0.45, 0.38)), 0.22))
        if not config.FDM:
            ops.append(("sub", Cone(P((sx * 0.22, -2.4, 1.0)), P((sx * 0.14, -2.45, 0.55)), 0.07 * hs), 0.04))
        ops += bezier_tube_ops(P((sx * 0.62, -2.25, -1.55)), P((sx * 0.78, -2.6, -1.15)), P((sx * 0.92, -2.5, -0.6 - 0.2 * (1 - tusk))),
                               rf(0.3 * hs * tusk), max(_tip(0.12), rf(0.12)), n=7, k=0.06)
    return ops


class HalfOrc(RaceKit):
    KEY = "half_orc"
    NAME = "Half-Orc"
    BODY = BODY
    TAGS = TAGS
    COLOR = (130, 134, 116)

    def head(self, hero, cover):
        hb, hd, P = natural_head(hero, cover, jaw=1.2, age=0.4, hair_n=40, hair_len=(0.9, 1.4), seed_off=24, ears=False)
        hd = hd + orcish_face(hero, P, tusk=0.8)
        if cover not in ("helm", "hood"):
            hd += pointed_ear_ops(hero, P, length=0.8, up=0.45, back=0.6, width=0.5)
        return hb, hd, P


KIT = HalfOrc()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/half_orc.py", "race": {"key": "half_orc", "name": "Half-Orc"}}
# ///
