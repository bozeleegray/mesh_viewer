"""Sea Elf: an elf of the deep water. Slender elven build and fine features; in place of leaf ears, finned
ears (a fan of four spines webbed between them, swept back); three gill slits down each side of the neck;
long hair swept back in heavy wet locks; webbing between the fingers of a gripping hand."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere
from detailed.bandit_kit import head_ops as natural_head_ops
from detailed.canine import _basis, _n
from detailed.elf_wizard import face_ops as elf_face_ops
from detailed.folk import hair_clumps

from heroes.core import RaceKit
from heroes.races.human import CRANIUM

BODY = {"scale": 1.04, "head_scale": 1.08, "bulk": 0.94, "leg_mul": 1.02}
TAGS = {"race": "sea elf", "creature_type": "humanoid", "features": ["finned ears", "gills", "webbed hands"]}


def fin_ear(hero, P, sx):
    """Finned ear: four spines fanning up and back from the ear root, webbed between them."""
    hs, Rh = hero.hs, hero.Rh
    rf = config.r_feature
    root = P((sx * 1.9, 0.25, -0.35))
    ops = []
    tips = []
    for j, (dy, dz) in enumerate(((0.6, 1.25), (1.15, 0.95), (1.45, 0.45), (1.5, -0.1))):
        tip = P((sx * 2.55, 0.25 + dy, -0.35 + dz))
        ops.append(("add", Cone(root, tip, rf(0.22 * hs), rf(0.12)), 0.08))
        tips.append(tip)
    nrm = _n(Rh @ np.array([sx * 1.0, -0.1, 0.0]))
    for a, b in zip(tips[:-1], tips[1:]):  # web between neighbouring spines
        c = (root + a + b) / 3.0
        ops.append(("add", Ellipsoid(c, np.array([0.55 * hs, config.fdm_pick(0.16, 0.5), 0.8 * hs]), _basis(nrm, (a + b) / 2 - root)[:, [0, 2, 1]]), 0.1))
    return ops


class SeaElf(RaceKit):
    KEY = "sea_elf"
    NAME = "Sea Elf"
    BODY = BODY
    TAGS = TAGS
    COLOR = (128, 140, 140)

    def head(self, hero, cover):
        J = hero.J
        hb, hd, P = natural_head_ops(J, hair=None, jaw=0.84, ears=False)
        face, _ears = elf_face_ops(J, P)
        hd = hd + face
        if cover not in ("helm", "hood"):
            for sx in (-1, 1):
                hd += fin_ear(hero, P, sx)
        rng = np.random.default_rng(hero.seed + 303)
        if not hero.has("bald") and cover in ("none", "circlet", "goggles", "hat", "cap", "skullcap"):
            hd += hair_clumps(P, hero.hs, rng, n=34, whorl=(0.0, -0.4, 2.3), fringe=False, length=(2.2, 3.2), r0=0.42, lift=0.02,
                              cranium=CRANIUM)
            hd.append(("add", Ellipsoid(P((0, 1.15, -1.5)), np.array([1.9, 1.3, 2.1]) * hero.hs, hero.Rh), 0.5))
        return hb, hd, P

    def extras(self, f, hero):
        J, s = hero.J, hero.s
        if hero.cover in ("helm",):
            return
        for sx in (-1, 1):  # gill slits down the side of the neck
            for j in range(3):
                c = J["neck"] + hero.Rc @ (np.array([sx * 0.95, -0.1, 0.55 - 0.32 * j]) * s)
                d = _n(hero.Rc @ np.array([sx * 1.0, -0.2, 0.0]))
                q = f.surface_point(c - d * 1.0 * s, d, t_max=3.0 * s)
                if q is not None:
                    f.sub(Cone(q - hero.fwd_c * 0.35 * s + hero.up_c * 0.05, q + hero.fwd_c * 0.35 * s - hero.up_c * 0.05, 0.07), k=0.03)

    def hand_detail(self, f, hero, c, axis, back):
        """Webbing between the fingers: a thin fin laid along the back of the knuckles."""
        ax = _n(axis)
        bk = _n(np.asarray(back, float) - ax * (np.asarray(back, float) @ ax))
        fw = np.cross(ax, bk)
        s = hero.s
        f.add(Ellipsoid(np.asarray(c, float) + fw * 0.7 * s + bk * 0.2 * s, np.array([0.3, 1.05, config.fdm_pick(0.3, 0.5)]) * np.array([s, s, 1.0]),
                        np.stack([fw, ax, bk], 1)), k=0.1)


KIT = SeaElf()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/sea_elf.py", "race": {"key": "sea_elf", "name": "Sea Elf"}}
# ///
