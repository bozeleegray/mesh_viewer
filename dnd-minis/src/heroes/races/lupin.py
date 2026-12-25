"""Lupin: wolf-folk of the Mists, halfway between a humanoid and a werewolf: the wolf kit's long wedge head
(a flat forehead dropping in a stop to a long muzzle, nose leather, lips over the teeth, deep-set eyes) with
short triangular ears laid back, a thick ruff of fur on the cheeks and neck, a bushy tail and claws."""
import numpy as np

from detailkit import config
from detailkit.sdf import Ellipsoid
from detailed.canine import FurRegion, fur_pass
from detailed.wolf import ear_ops as wolf_ear_ops, head_ops as wolf_head_ops

from heroes.races.beast import add_tail, tail_path
from heroes.races.beasthead import BeastHeaded

BODY = {"scale": 1.06, "head_scale": 1.1, "bulk": 1.05, "chest_mul": 1.04, "hand_mul": 1.06}
TAGS = {"race": "lupin", "creature_type": "humanoid", "features": ["wolf head", "fur", "tail", "claws"]}


class Lupin(BeastHeaded):
    KEY = "lupin"
    NAME = "Lupin"
    BODY = BODY
    FLAGS = ("muzzle", "tail")
    TAGS = TAGS
    COLOR = (128, 124, 118)
    HEAD_S = 1.05
    HEAD_OFF = (0.0, 0.2, -0.3)
    PITCH = -8.0
    CLAW = 0.55
    CRANIUM = ((0, 0.3, 0.3), (1.9, 2.0, 1.8))

    def animal(self, hero, c, R, s, cover):
        body, det, info = wolf_head_ops(c, R, s=s, jaw_open=6.0)
        self.s_ = s
        P = lambda q: c + R @ (np.asarray(q, float) * s)
        ruff = []
        for sx in (-1, 1):
            ruff.append(("add", Ellipsoid(P((sx * 1.5, 0.9, -0.9)), np.array([1.1, 1.2, 1.3]) * s, R), 0.8))
        ruff.append(("add", Ellipsoid(P((0, 1.0, -2.2)), np.array([2.2, 1.9, 1.8]) * s, R), 0.8))
        if cover not in ("helm", "hood"):
            det = det + wolf_ear_ops(c, R, s=s)
        return body + ruff, det, P

    def head_detail(self, f, hero, P, cover):
        s = self.s_
        regions = [FurRegion([(P((0, 1.0, 0.3)), P((0, -1.6, 0.3)), 2.4 * s), (P((0, 1.0, -1.0)), P((0, 0.8, -3.0)), 2.6 * s)],
                             hero.Rh @ np.array([0, 1.0, 0.0]), 0.4, 2.6, 0.13, hero.seed)]
        if self.tail_pts is not None:
            pts = self.tail_pts
            regions.append(FurRegion([(pts[i], pts[i + 1], 1.6 * hero.s) for i in range(len(pts) - 1)], pts[-1] - pts[0], 0.45, 2.6, 0.16, hero.seed + 2))
        fur_pass(f, regions, FurRegion([], (0, 0.3, -1.0), 0.45, 2.4, 0.0, hero.seed + 4), band=0.9)

    def extras(self, f, hero):
        pts = tail_path(hero, length=11.0, side=1.0, lift=0.6)
        add_tail(f, pts, config.r_haft(1.0 * hero.s), config.r_haft(0.6 * hero.s))
        self.tail_pts = pts


KIT = Lupin()
KIT.tail_pts = None


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/lupin.py", "race": {"key": "lupin", "name": "Lupin"}}
# ///
