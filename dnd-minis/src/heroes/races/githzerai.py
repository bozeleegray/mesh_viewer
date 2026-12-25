"""Githzerai: slender and ascetic (5e: speckled skin in yellow, green or brown shades), the gith face with
pronounced cheekbones and a small flattened nose, plain pointed ears, and a head shaved but for a single
braid at the back of the crown.
Sources (#1320): dnd5e.wikidot.com/lineage:githzerai; greyhawkonline.com/greyhawkwiki/Githzerai."""
import numpy as np

from detailkit import config
from detailkit.sdf import Sphere
from detailed.biped import tube

from heroes.core import RaceKit
from heroes.races.githyanki import gith_ears, gith_face
from heroes.races.human import natural_head

BODY = {"scale": 1.03, "head_scale": 1.04, "bulk": 0.82, "leg_mul": 1.03, "arm_mul": 1.03, "chest_mul": 0.88}
TAGS = {"race": "githzerai", "creature_type": "humanoid", "features": ["pointed ears", "flat nose", "shaved head", "braid"]}


class Githzerai(RaceKit):
    KEY = "githzerai"
    NAME = "Githzerai"
    BODY = BODY
    FLAGS = ("bald",)
    TAGS = TAGS
    COLOR = (138, 146, 118)

    def head(self, hero, cover):
        hero.flags.add("bald")
        hb, hd, P = natural_head(hero, cover, jaw=0.84, age=0.15, ears=False, hair_n=0, seed_off=29)
        hd = hd + gith_face(hero, P)
        if cover not in ("helm", "hood"):
            hd += gith_ears(hero, P, serrated=False)
        self.braid = None
        if cover in ("none", "circlet", "goggles"):
            hs = hero.hs
            pts = [P((0.0, 1.55 + 0.35 * t, 1.6 - 3.4 * t)) for t in np.linspace(0, 1, 9)]
            r = config.r_haft(0.36 * hs)
            for i, p in enumerate(pts):  # braid: alternating plaits along the hanging strand
                hd.append(("add", Sphere(p + hero.Rh @ np.array([0.12 * (-1) ** i, 0, 0]) * hs, r * (1.15 - 0.25 * i / 8)), 0.12))
            hd.append(("add", Sphere(P((0.0, 1.5, 1.85)), 0.5 * hs), 0.2))  # braid root
        return hb, hd, P


KIT = Githzerai()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/githzerai.py", "race": {"key": "githzerai", "name": "Githzerai"}}
# ///
