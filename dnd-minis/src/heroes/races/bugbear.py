"""Bugbear: big, hairy goblinoids: tall (35 mm to the crown), long-armed and stooped, with a bearish head (a
heavy brow ridge, a broad muzzle with a big nose, small eyes, big rounded ears) and strand fur over the head
and the bare hands."""
import numpy as np

from detailkit import config
from detailed.bugbear import CRANIUM as BB_CRANIUM, head_ops as bb_head_ops

from heroes.core import RaceKit
from heroes.races.beast import claws

BODY = {"scale": 1.12, "head_scale": 1.1, "bulk": 1.15, "chest_mul": 1.1, "arm_mul": 1.12, "hand_mul": 1.12, "span_mul": 1.04}
TAGS = {"race": "bugbear", "creature_type": "humanoid", "features": ["fur", "long arms", "claws", "big ears"]}


class Bugbear(RaceKit):
    KEY = "bugbear"
    NAME = "Bugbear"
    BODY = BODY
    FLAGS = ("muzzle",)
    HEADGEAR = ("skullcap", "circlet", "goggles", "none")
    TAGS = TAGS
    COLOR = (140, 124, 104)

    def head(self, hero, cover):
        c = hero.J["head"] + hero.Rh @ np.array([0, 0.1, -0.1]) * hero.hs
        body, det, ears, info = bb_head_ops(c, hero.Rh)
        self.info = info
        P = lambda q: c + hero.Rh @ np.asarray(q, float)
        return body, det + ears, P

    def skull(self, hero):
        c, r = BB_CRANIUM
        hs = hero.hs
        return (c[0] / hs, (c[1] + 0.1 * hs) / hs, (c[2] - 0.1 * hs) / hs), tuple(x / hs for x in r)

    def hand_detail(self, f, hero, c, axis, back):
        claws(f, hero, c, axis, back, length=0.5)


KIT = Bugbear()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/bugbear.py", "race": {"key": "bugbear", "name": "Bugbear"}}
# ///
