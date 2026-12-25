"""Changeling: shapechangers in their true form: slender, with a smooth, pale, almost featureless face (a
faint ridge of a nose without nostril wings, shallow eye sockets with large blank eyes, thin lips), and
fine, straight white hair falling to the shoulders."""
import numpy as np

from detailkit import config
from detailkit.sdf import Ellipsoid, Sphere
from detailed.bandit_kit import head_ops as natural_head_ops
from detailed.folk import hair_clumps

from heroes.core import RaceKit
from heroes.races.human import CRANIUM

BODY = {"scale": 1.04, "head_scale": 1.1, "bulk": 0.9, "chest_mul": 0.92}
TAGS = {"race": "changeling", "creature_type": "humanoid", "features": ["blank eyes", "pale"]}


class Changeling(RaceKit):
    KEY = "changeling"
    NAME = "Changeling"
    BODY = BODY
    TAGS = TAGS
    COLOR = (146, 144, 142)

    def head(self, hero, cover):
        J = hero.J
        hb, hd, P = natural_head_ops(J, hair=None, jaw=0.86, ears=cover not in ("helm", "hood"), masked=False)
        hs, Rh = hero.hs, hero.Rh
        E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh)
        keep = []
        for op in hd:  # drop the nostril wings, nostrils, philtrum and lid creases: a smooth face
            prim = op[1]
            c = getattr(prim, "c", None)
            if c is not None:
                ql = (np.asarray(c) - J["head"]) @ Rh / hs
                if ql[1] < -2.2 and -1.2 < ql[2] < -0.7:
                    continue
            keep.append(op)
        hd = keep
        for sx in (-1, 1):
            hd.append(("add", E((sx * 0.62, -1.95, -0.03), (0.4, 0.3, 0.33)), 0.06))  # large blank eyes
        hd.append(("add", E((0, -1.9, -0.9), (1.2, 0.5, 0.7)), 0.4))  # smooth midface
        if cover in ("none", "circlet", "goggles", "hat", "cap", "skullcap") and not hero.has("bald"):
            rng = np.random.default_rng(hero.seed + 707)
            hd += hair_clumps(P, hs, rng, n=44, whorl=(0.0, 0.3, 2.4), fringe=False, length=(2.4, 3.2), r0=0.3, lift=0.03, cranium=CRANIUM)
            hd.append(("add", Ellipsoid(P((0, 1.0, -1.4)), np.array([1.9, 1.3, 1.9]) * hs, Rh), 0.5))
        return hb, hd, P


KIT = Changeling()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/changeling.py", "race": {"key": "changeling", "name": "Changeling"}}
# ///
