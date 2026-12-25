"""Tiefling: human proportions with an infernal heritage. The naturalistic head given tiefling features
(brows low at the nose sweeping up to sharp outer points, high hard cheekbones over hollow cheeks, a narrow
pointed chin, a smirk, long flat leaf ears swept back) and ram horns rooted at the top of the brow,
sweeping up and back over the skull and curling down behind the ears to blunt points beside the temples,
with an elliptic section and growth grooves; slicked-back hair; a long tail from the small of the back,
round to the right, its spade tip lying on the base."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid
from detailed import bandit_kit as bk
from detailed.arms import Plate
from detailed.canine import _n
from detailed.human import Diff, Union
from detailed.tiefling_warlock import face_ops as tiefling_face_ops, horn_field, horn_spine

from heroes.core import RaceKit
from heroes.races.beast import add_tail, tail_path

BODY = {"scale": 1.04, "head_scale": 1.14}
TAGS = {"race": "tiefling", "creature_type": "humanoid", "features": ["horns", "tail", "pointed ears"]}


def spade_tail(f, hero, side=-1.0, length=14.0):
    pts = tail_path(hero, length=length, side=side)
    rr = add_tail(f, pts, config.r_haft(0.78 * hero.s), config.r_haft(0.42))
    td = _n(np.array([pts[-1][0] - pts[-2][0], pts[-1][1] - pts[-2][1], 0.0]))
    sp_c = pts[-1] + td * 0.8 + np.array([0, 0, -0.1])
    lim = hero.R_top - 2.4
    r = math.hypot(sp_c[0], sp_c[1])
    if r > lim:
        td = _n(np.array([-sp_c[1], sp_c[0], 0.0]) * (1 if side < 0 else -1))
        sp_c = pts[-1] + td * 0.8
    sdv = np.cross((0, 0, 1.0), td)
    k = max(0.8, hero.s)
    spade = [(-0.3 * k, 0.0), (0.35 * k, 0.8 * k), (0.9 * k, 1.0 * k), (1.55 * k, 0.55 * k), (2.15 * k, 0.0),
             (1.55 * k, -0.55 * k), (0.9 * k, -1.0 * k), (0.35 * k, -0.8 * k)]
    f.add(Plate(sp_c, td, sdv, spade, config.fdm_pick(0.7, 1.1), rr=0.15), k=0.1)
    if not config.FDM:
        f.sub(Cone(sp_c + td * 0.1 + np.array([0, 0, 0.38]), sp_c + td * 1.8 * k + np.array([0, 0, 0.38]), 0.07), k=0.02)


class Tiefling(RaceKit):
    KEY = "tiefling"
    NAME = "Tiefling"
    BODY = BODY
    FLAGS = ("horns", "tail")
    HEADGEAR = ("circlet", "goggles", "none")
    TAGS = TAGS
    COLOR = (134, 120, 130)

    def head(self, hero, cover):
        J = hero.J
        hs, Rh = hero.hs, hero.Rh
        hb, hd, P = bk.head_ops(J, hair=None, jaw=0.84, ears=False)
        face, ears = tiefling_face_ops(J, P)
        hd = list(hd) + face + ears
        if not hero.has("bald"):
            cap = Union([Ellipsoid(P((0, 0.42, 0.42)), np.array([1.97, 2.32, 2.02]) * hs, Rh),
                         Ellipsoid(P((0, 1.05, -1.2)), np.array([1.9, 1.35, 2.0]) * hs, Rh)], k=0.5 * hs)
            brow_cut = Union([Ellipsoid(P((0, -2.25, -0.55)), np.array([1.8, 1.55, 2.05]) * hs, Rh),
                              Ellipsoid(P((0, -0.6, -2.0)), np.array([2.6, 1.6, 1.25]) * hs, Rh)], k=0.4 * hs)
            hd.append(("add", Diff(cap, brow_cut, 0.25 * hs), 0.15))
        return hb, hd, P

    def head_detail(self, f, hero, P, cover):
        for sx in (-1, 1):
            hp, hr = horn_spine(P, sx, hero.hs)
            f.add(horn_field(hp, hr, hero.Rh @ np.array([sx * 1.0, 0, 0]), hero.seed + sx), k=0.12)

    def extras(self, f, hero):
        spade_tail(f, hero, side=-1.0)


KIT = Tiefling()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/tiefling.py", "race": {"key": "tiefling", "name": "Tiefling"}}
# ///
