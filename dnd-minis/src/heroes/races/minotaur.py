"""Minotaur: tall, heavily built bull-folk: the minotaur kit's bull head (a broad forehead, a short blunt
muzzle with flared nostrils and a nose ring, heavy brows, ears out to the sides) with thick oval-section
horns sweeping out and forward, a shaggy neck, and cloven hooves under shaggy fetlocks."""
import numpy as np

from detailkit import config
from detailkit.sdf import Ellipsoid
from detailed.canine import _n
from detailed.minotaur import bull_head_ops, hoof_ops as bull_hoof_ops

from heroes.races.beasthead import BeastHeaded

BODY = {"scale": 1.12, "head_scale": 1.08, "bulk": 1.15, "chest_mul": 1.12, "span_mul": 1.05, "hand_mul": 1.08}
TAGS = {"race": "minotaur", "creature_type": "humanoid", "features": ["bull head", "horns", "hooves"]}


class Minotaur(BeastHeaded):
    KEY = "minotaur"
    NAME = "Minotaur"
    BODY = BODY
    FEET = "hoof"
    FLAGS = ("muzzle", "horns")
    HEADGEAR = ("circlet", "none")
    TAGS = TAGS
    COLOR = (136, 118, 104)
    HEAD_S = 0.95
    HEAD_OFF = (0.0, 0.1, -0.2)
    CRANIUM = ((0, 0.3, 0.3), (2.0, 2.2, 1.9))

    def animal(self, hero, c, R, s, cover):
        body, det, info = bull_head_ops(c, R, s=s, jaw_open=4.0)
        P = lambda q: c + R @ (np.asarray(q, float) * s)
        body = list(body) + [("add", Ellipsoid(P((0, 1.0, -2.2)), np.array([2.0, 1.7, 1.6]) * s, R), 0.8)]  # shaggy neck
        return body, det, P

    def feet(self, f, hero):
        J = hero.J
        for sx in (-1, 1):
            fw = _n(np.array([J[("toe", sx)][0], J[("toe", sx)][1], 0.0]))
            ho, hd = bull_hoof_ops(J[("ankle", sx)], fw, hero.g + 0.1, s=1.05 * hero.s)
            for op, q, k in ho + hd:
                f.apply(q, op, k)


KIT = Minotaur()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/minotaur.py", "race": {"key": "minotaur", "name": "Minotaur"}}
# ///
