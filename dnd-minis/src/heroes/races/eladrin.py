"""Eladrin: fey elves of the seasons. Elven build and fine features with long, high-swept ears; long hair
woven with the season: oak and maple leaves tucked through it and a pair of slender budding branches
rising from behind the temples."""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Sphere
from detailed.biped import lerp, tube
from detailed.canine import _n
from detailed.druid import long_ell

from heroes.core import RaceKit
from heroes.races.elf import elf_head

BODY = {"scale": 1.05, "head_scale": 1.07, "bulk": 0.92, "leg_mul": 1.04, "chest_mul": 0.94}
TAGS = {"race": "eladrin", "creature_type": "humanoid", "features": ["pointed ears", "leaves in hair", "branches"]}


class Eladrin(RaceKit):
    KEY = "eladrin"
    NAME = "Eladrin"
    BODY = BODY
    FLAGS = ("ears_through_hood",)
    TAGS = TAGS
    COLOR = (136, 140, 122)

    def head(self, hero, cover):
        return elf_head(hero, cover, jaw=0.82, hair_n=56, hair_len=(2.2, 3.2))

    def head_detail(self, f, hero, P, cover):
        if cover in ("helm", "hood", "hat", "skullcap", "cap") or hero.has("bald"):
            return
        hs, Rh = hero.hs, hero.Rh
        rf = config.r_feature
        rng = np.random.default_rng(hero.seed + 404)
        ctr = P((0, 0.3, 0.2))
        for i in range(9):  # leaves tucked into the hair
            a = rng.uniform(-2.4, 2.4)
            e = rng.uniform(0.1, 0.9)
            d = _n(Rh @ np.array([math.sin(a) * math.cos(e), math.cos(a) * math.cos(e) * 0.9 + 0.2, math.sin(e)]))
            q = f.surface_point(ctr, d, t_max=5.0 * hs)
            if q is None:
                continue
            tg = _n(np.cross(d, Rh @ np.array([0, 0, 1.0])) + rng.normal(0, 0.3, 3))
            f.add(long_ell(q + tg * 0.45 * hs, tg, d, 0.6 * hs, 0.32 * hs, config.fdm_pick(0.45, 1.0)), k=0.06)
        if cover == "circlet":
            return
        for sx in (-1, 1):  # slender budding branches from behind the temples
            root = P((sx * 1.45, 0.1, 1.45))
            mid = P((sx * 1.95, 0.6, 2.55))
            tip = P((sx * 2.05, 1.35, 3.35))
            tube(f, [root, mid, tip], [rf(0.24 * hs), rf(0.19 * hs), rf(0.15 * hs)], k=0.08)
            br = lerp(root, mid, 0.7)
            f.add(Cone(br, br + Rh @ np.array([sx * 0.5, -0.4, 0.6]) * hs, rf(0.17 * hs), rf(0.13 * hs)), k=0.06)
            for q in (tip, br + Rh @ np.array([sx * 0.5, -0.4, 0.6]) * hs):
                f.add(Sphere(q, rf(0.24 * hs)), k=0.05)  # buds


KIT = Eladrin()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/eladrin.py", "race": {"key": "eladrin", "name": "Eladrin"}}
# ///
