"""Flamekin: elemental folk of Lorwyn whose bodies burn with living fire: a gaunt head of cracked, rocky
skin crowned by a towering mane of flame, and flames licking up from the shoulders and wrists."""
import math

import numpy as np

from detailkit import config
from detailed.biped import tube
from detailed.canine import _n

from heroes.core import RaceKit
from heroes.races.elemental import crack_texture, flame_crown, head_zone
from heroes.races.human import natural_head

BODY = {"scale": 1.04, "head_scale": 1.1, "bulk": 0.92, "chest_mul": 0.94}
TAGS = {"race": "flamekin", "creature_type": "humanoid", "features": ["flame mane", "rocky skin", "elemental"]}


def flame_tongues(f, hero, c, up, n=3, h=1.6, seed=0):
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    for j in range(n):
        d = _n(np.asarray(up, float) + rng.normal(0, 0.3, 3))
        side = _n(np.cross(d, (1.0, 0.2, 0.1)))
        L = h * (0.7 + 0.5 * rng.random()) * hero.s
        pts = [c, c + d * L * 0.4 + side * 0.25 * hero.s, c + d * L * 0.75 - side * 0.2 * hero.s, c + d * L + side * 0.15 * hero.s]
        tube(f, pts, [0.45 * hero.s, 0.36 * hero.s, 0.32, 0.3], k=0.12)


class Flamekin(RaceKit):
    KEY = "flamekin"
    NAME = "Flamekin"
    BODY = BODY
    FLAGS = ("bald",)
    HEADGEAR = ("circlet", "goggles", "none")
    TAGS = TAGS
    COLOR = (146, 124, 108)

    def head(self, hero, cover):
        hero.flags.add("bald")
        return natural_head(hero, cover, jaw=0.86, age=0.8, hair_n=0, seed_off=35)

    def head_detail(self, f, hero, P, cover):
        crack_texture(f, hero, head_zone(hero, 3.0), hero.seed + 7, amp=0.1, cell=0.4)
        flame_crown(f, hero, P, n=13, height=3.3, seed=hero.seed + 1, spread=1.05)

    def extras(self, f, hero):
        J = hero.J
        for sx in (-1, 1):
            q = f.surface_point(J[("sh", sx)], hero.up_c + hero.side_c * sx * 0.4, t_max=5.0 * hero.s)
            if q is not None:
                flame_tongues(f, hero, q, hero.up_c + hero.side_c * sx * 0.3, n=3, h=1.6, seed=hero.seed + sx)


KIT = Flamekin()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/flamekin.py", "race": {"key": "flamekin", "name": "Flamekin"}}
# ///
