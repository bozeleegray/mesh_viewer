"""Leonin: lion-folk of Theros, tall and powerful: the lion kit's broad cat head (a short broad muzzle with
whisker pads and nose leather, a heavy brow, big eyes, rounded ears) framed by a thick mane falling over the
neck and shoulders; a tufted tail; claws."""
import numpy as np

from detailkit import config
from detailkit.sdf import Ellipsoid
from detailed.canine import FurRegion, fur_pass
from detailed.lion import head_ops as lion_head_ops

from heroes.races.beast import add_tail, tail_path
from heroes.races.beasthead import BeastHeaded

BODY = {"scale": 1.1, "head_scale": 1.1, "bulk": 1.08, "chest_mul": 1.06, "hand_mul": 1.06}
TAGS = {"race": "leonin", "creature_type": "humanoid", "features": ["lion head", "mane", "tail", "claws"]}


class Leonin(BeastHeaded):
    KEY = "leonin"
    NAME = "Leonin"
    BODY = BODY
    FLAGS = ("muzzle", "tail")
    TAGS = TAGS
    COLOR = (150, 128, 96)
    HEAD_S = 1.0
    HEAD_OFF = (0.0, -0.35, -0.15)
    CLAW = 0.55
    CRANIUM = ((0, 0.4, 0.4), (2.2, 2.3, 2.0))

    def animal(self, hero, c, R, s, cover):
        body, det, ears, info = lion_head_ops(c, R, s=s, jaw_open=4.0)
        self.c, self.R, self.s_ = c, R, s
        P = lambda q: c + s * (R @ np.asarray(q, float))
        mane = [("add", Ellipsoid(P((0, 2.1, -0.4)), np.array([2.7, 1.8, 2.7]) * s, R), 0.8),  # mane behind the face
                ("add", Ellipsoid(P((0, 1.2, -2.6)), np.array([2.4, 2.0, 2.0]) * s, R), 0.8)]
        return body + mane, det + ears, P

    def head_detail(self, f, hero, P, cover):
        s = self.s_
        regions = [FurRegion([(P((0, 1.3, 0.4)), P((0, 0.6, -3.4)), 3.2 * s)], (0, 0.3, -1.0), 0.5, 3.0, 0.16, hero.seed)]
        if self.tail_pts is not None:
            pts = self.tail_pts
            regions.append(FurRegion([(pts[-3], pts[-1], 1.2 * hero.s)], pts[-1] - pts[-3], 0.4, 2.6, 0.14, hero.seed + 2))
        fur_pass(f, regions, FurRegion([], (0, 0.3, -1.0), 0.45, 2.4, 0.0, hero.seed + 4), band=0.9)

    def extras(self, f, hero):
        pts = tail_path(hero, length=12.0, side=1.0, lift=0.8)
        add_tail(f, pts, config.r_haft(0.55 * hero.s), config.r_haft(0.45))
        f.add(Ellipsoid(pts[-1], np.array([0.9, 0.9, 0.9]) * hero.s), k=0.3)  # tuft
        self.tail_pts = pts


KIT = Leonin()
KIT.tail_pts = None


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/leonin.py", "race": {"key": "leonin", "name": "Leonin"}}
# ///
