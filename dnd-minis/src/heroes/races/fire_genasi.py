"""Fire Genasi: born of the Elemental Plane of Fire: human proportions, sharp features, hair of living flame
(twisting tongues rising from the scalp, tallest at the crown) and fine ember cracks over the skin of the
head."""
import numpy as np

from heroes.core import RaceKit
from heroes.races.elemental import crack_texture, flame_crown, head_zone
from heroes.races.human import natural_head

BODY = {"scale": 1.04, "head_scale": 1.12, "bulk": 0.98}
TAGS = {"race": "fire genasi", "creature_type": "humanoid", "features": ["flame hair", "ember skin", "elemental"]}


class FireGenasi(RaceKit):
    KEY = "fire_genasi"
    NAME = "Fire Genasi"
    BODY = BODY
    HEADGEAR = ("circlet", "goggles", "none")
    TAGS = TAGS
    COLOR = (150, 126, 110)
    FLAME_H = 2.6

    def head(self, hero, cover):
        hero.flags.add("bald")
        return natural_head(hero, cover, jaw=0.92, age=0.1, hair_n=0, seed_off=33)

    def head_detail(self, f, hero, P, cover):
        crack_texture(f, hero, head_zone(hero, 2.6), hero.seed + 6, amp=0.05, cell=0.35)
        flame_crown(f, hero, P, n=11, height=self.FLAME_H, seed=hero.seed)


KIT = FireGenasi()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/fire_genasi.py", "race": {"key": "fire_genasi", "name": "Fire Genasi"}}
# ///
