"""Half-Elf (with the Khoravar of Eberron): human proportions and the naturalistic head with softened elven
traits: straight brows, defined cheekbones, a narrower chin and short pointed ears whose tops extend up and
back; medium strand-clump hair over the brow."""
import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid

from heroes.core import RaceKit
from heroes.races.human import natural_head

BODY = {"scale": 1.04, "head_scale": 1.12, "bulk": 0.97}
TAGS = {"race": "half-elf", "creature_type": "humanoid", "features": ["pointed ears"]}


def half_elf_features(hero, P, cover):
    hs, Rh = hero.hs, hero.Rh
    rf = config.r_feature
    up_h = Rh @ np.array([0, 0, 1.0])
    ops = []
    for sx in (-1, 1):
        ops.append(("add", Cone(P((sx * 0.22, -2.1, 0.44)), P((sx * 1.02, -2.02, 0.5)), rf(0.15 * hs), rf(0.13 * hs)), 0.06))  # straight brows
        ops.append(("add", Ellipsoid(P((sx * 1.0, -1.6, -0.4)), np.array([0.5, 0.42, 0.28]) * hs, Rh), 0.22))  # cheekbones
        if cover not in ("helm", "hood"):
            top = P((sx * 1.99, 0.2, 0.28))
            tip = top + Rh @ np.array([sx * 0.15, 0.3, 0.0]) * hs + up_h * 0.6 * hs
            ops.append(("add", Cone(top - up_h * 0.25 * hs, tip, rf(0.3 * hs), rf(0.2)), 0.1))  # short pointed ear top
    return ops


class HalfElf(RaceKit):
    KEY = "half_elf"
    NAME = "Half-Elf"
    BODY = BODY
    TAGS = TAGS
    COLOR = (142, 136, 128)

    def head(self, hero, cover):
        hb, hd, P = natural_head(hero, cover, jaw=0.9, hair_n=48, hair_len=(1.2, 1.9), seed_off=7)
        return hb, hd + half_elf_features(hero, P, cover), P


KIT = HalfElf()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/half_elf.py", "race": {"key": "half_elf", "name": "Half-Elf"}}
# ///
