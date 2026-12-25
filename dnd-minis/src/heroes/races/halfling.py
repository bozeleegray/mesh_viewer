"""Halfling: Small (20 mm to the crown), a big head, slightly short limbs. The naturalistic head given
halfling features: soft round cheeks, a rounded nose tip, leaf-pointed ear tips and a sly half-smile with a
crease and a dimple; a mop of short curls with tight ringlets at the brow and temples. Big bare feet with
hairy tufts on top (worn bare whatever the class)."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Ellipsoid
from detailed.bandit_kit import head_ops as natural_head_ops
from detailed.canine import _n
from detailed.folk import Torus, bare_foot_ops, hair_clumps
from detailed.halfling_rogue import face_ops as halfling_face_ops

from heroes.core import RaceKit

BODY = {"scale": 0.8, "head_scale": 1.32, "torso_mul": 0.95, "leg_mul": 0.92, "arm_mul": 0.95, "span_mul": 0.95,
        "bulk": 1.02, "belly": 0.3, "size": "S", "ankle": 1.25}
TAGS = {"race": "halfling", "creature_type": "humanoid", "features": ["curly hair", "bare feet", "hairy feet"]}


def hairy_feet(f, hero, sf, seed):
    """Bare feet with 16 flattened hair tufts per foot in three staggered rows, pointing forward-down."""
    J, g = hero.J, hero.g
    rng = np.random.default_rng(seed)
    tuft = np.array(config.fdm_pick((0.12, 0.08, 0.35), (0.55, 0.55, 0.9)))
    for sx in (-1, 1):
        an = J[("ankle", sx)]
        fw = _n(np.array([J[("toe", sx)][0], J[("toe", sx)][1], 0.0]))
        b, d = bare_foot_ops(an, fw, g + 0.05, s=sf)
        for op, q, k in b + d:
            f.apply(q, op, k)
        sd = np.cross(fw, (0, 0, 1.0))
        for row, (n_r, lat) in enumerate(((6, -0.3), (5, 0.0), (5, 0.3))):
            for j in range(n_r):
                dd = -0.2 + 2.7 * (j + (0.5 if row == 1 else 0.0) + 0.25) / n_r
                o = np.array([an[0], an[1], g + 0.3]) + fw * dd * sf + sd * (lat + rng.uniform(-0.05, 0.05)) * sf
                q = f.surface_point(o, np.array([0, 0, 1.0]), t_max=3.0)
                if q is None:
                    continue
                nq = f.sample(q[None])  # noqa: F841  (sampling keeps the field warm; the tuft follows the surface)
                from detailed.biped import grad
                nq = grad(f, q)
                zd = _n(nq * 0.3 + fw * 0.8 + np.array([0, 0, -0.3]))
                xd = _n(np.cross(nq, zd))
                f.add(Ellipsoid(q + zd * 0.2 - nq * 0.03, tuft, np.stack([xd, np.cross(zd, xd), zd], 1)), k=0.04)


class Halfling(RaceKit):
    KEY = "halfling"
    NAME = "Halfling"
    BODY = BODY
    FEET = "bare"
    FLAGS = ("ears_through_hood",)
    TAGS = TAGS
    COLOR = (140, 130, 116)

    def head(self, hero, cover):
        J = hero.J
        hb, hd, P = natural_head_ops(J, hair=None, jaw=0.95, ears=cover not in ("helm",) and not (cover == "hood" and hero.cls.KEY != "rogue"))
        face = halfling_face_ops(J, P)
        if cover in ("helm",) or (cover == "hood" and hero.cls.KEY != "rogue"):
            face = [o for o in face if not (o[0] == "add" and hasattr(o[1], "rb"))]
        hd = hd + face
        if not hero.has("bald") and cover not in ("helm", "hood"):
            rng = np.random.default_rng(hero.seed + 505)
            n = 300 if cover in ("none", "circlet", "goggles") else 90
            hd += hair_clumps(P, hero.hs, rng, n=n, length=(0.6, 1.0), r0=0.3, lift=0.2)[1:]
            hd.append(("add", Ellipsoid(P((0, 0.4, 0.55)), np.array([1.95, 2.25, 1.95]) * hero.hs, hero.Rh), 0.3))
            Ch, hs, Rh = J["head"], hero.hs, hero.Rh
            for i in range(14):  # ringlets at the brow and temples
                a = -1.1 + 2.2 * i / 13
                tip = P((1.6 * math.sin(a), -1.55 * math.cos(a) * 0.95, 0.95 - 0.25 * abs(a)))
                ax = _n(Rh @ np.array([rng.uniform(-0.6, 0.6), -1.0, rng.uniform(-0.6, 0.6)]))
                hd.append(("add", Torus(tip, ax, 0.17 * hs, config.fdm_pick(0.12, 0.3)), 0.04))
        return hb, hd, P

    def feet(self, f, hero):
        hairy_feet(f, hero, hero.s * 1.25, hero.seed)


KIT = Halfling()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/halfling.py", "race": {"key": "halfling", "name": "Halfling"}}
# ///
