"""Tabaxi: feline humanoids, tall and lithe. The tabaxi rogue's cat head (a rounded cranium, a short muzzle
with whisker pads, a nose leather and a split upper lip, big eyes with slit pupils, tall ears with tufts and
inner fur) held level on a slim neck, fur over the head, the hands and a long curling tail, and claws at the
fingertips."""
import numpy as np

from detailkit import config
from detailkit.sdf import rot_matrix
from detailed.canine import FurRegion, _n, fur_pass
from detailed.tabaxi_rogue import CRANIUM as CAT_CRANIUM, HEAD_SC, cat_head_ops

from heroes.core import RaceKit
from heroes.races.beast import add_tail, claws, tail_path

BODY = {"scale": 1.08, "head_scale": 1.12, "bulk": 0.9, "leg_mul": 1.04, "chest_mul": 0.88}
TAGS = {"race": "tabaxi", "creature_type": "humanoid", "features": ["fur", "tail", "claws", "cat ears", "whiskers"]}


class Tabaxi(RaceKit):
    KEY = "tabaxi"
    NAME = "Tabaxi"
    BODY = BODY
    FLAGS = ("muzzle", "tail")
    HEADGEAR = ("circlet", "goggles", "none")
    TAGS = TAGS
    COLOR = (150, 132, 104)

    def head(self, hero, cover):
        J, hs, Rh = hero.J, hero.hs, hero.Rh
        sc = hs * HEAD_SC
        C = J["head"] + Rh @ np.array([0, -0.1 * hs, -0.45 * hs])
        body, det, fx, info = cat_head_ops(C, Rh, sc)
        self.info, self.sc, self.C = info, sc, C
        self.fx = fx
        return body, [], info["P"]

    def head_detail(self, f, hero, P, cover):
        J, s = hero.J, hero.s
        info, sc = self.info, self.sc
        regions = [FurRegion([(P((0, 1.0, 0.2)), P((0, -1.8, -0.5)), 2.9 * sc), (P((0, -1.9, -0.7)), P((0, -2.3, -0.8)), 1.4 * sc)],
                             hero.Rh @ np.array([0, 1.0, 0.3]), 0.36, 2.4, 0.10, hero.seed)]
        if self.tail is not None:
            pts, rr = self.tail
            regions.append(FurRegion([(pts[i], pts[i + 1], rr[i] + 0.6) for i in range(len(pts) - 1)], pts[-1] - pts[0], 0.4, 2.6, 0.14, hero.seed + 2))
        regions.append(FurRegion([(J[("hand", sx)], J[("wrist", sx)], 1.0 * s) for sx in (-1, 1)], (0, 0.2, -1.0), 0.38, 2.4, 0.1, hero.seed + 1))
        from detailed.canine import FurRegion as FR
        quiet = [(e, e, 0.8 * sc) for e in info["eyes"]] + [(info["nose"], info["nose"], 0.7 * sc)]
        fur_pass(f, regions, FR([], (0, 0.3, -1.0), 0.45, 2.4, 0.0, hero.seed + 4), quiet=quiet, band=0.9)
        from heroes.compose import apply_ops
        hb, det, fx, _info = cat_head_ops(self.C, hero.Rh, sc)
        apply_ops(f, det + fx, pad=1.0)

    def extras(self, f, hero):
        pts = tail_path(hero, length=13.0, side=1.0, lift=0.7)
        rr = add_tail(f, pts, config.r_haft(0.75 * hero.s), config.r_haft(0.5))
        self.tail = (pts, rr)

    def hand_detail(self, f, hero, c, axis, back):
        claws(f, hero, c, axis, back, length=0.5)

    def skull(self, hero):
        hs = hero.hs
        sc = hs * HEAD_SC
        return (0.0, -0.1, -0.45), tuple(r * sc / hs for r in CAT_CRANIUM)


KIT = Tabaxi()
KIT.tail = None


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/tabaxi.py", "race": {"key": "tabaxi", "name": "Tabaxi"}}
# ///
