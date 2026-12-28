"""Centaur: a humanoid torso, arms and head rising from the chest of a horse's body (the horse kit without
neck or head: barrel, deep chest, withers, hindquarters, muscled shoulders and haunches, jointed legs with
knees, hocks, fetlocks and hooves), a long hair tail falling from the dock; the human half has the
naturalistic head with a mane of long hair. Large, 50 mm base."""
import numpy as np

from heroes.races.variants import natural_head
from heroes.races.taur import TaurKit

BODY = {"scale": 1.04, "head_scale": 1.12, "leg_mul": 0.15, "bulk": 1.04, "size": "L", "diam": 50.0}
TAGS = {"race": "centaur", "creature_type": "fey", "features": ["horse body", "hooves", "tail", "long hair"]}


class Centaur(TaurKit):
    KEY = "centaur"
    NAME = "Centaur"
    BODY = BODY
    TAGS = TAGS
    COLOR = (146, 122, 100)
    SH = 1.12

    def head(self, hero, cover):
        return natural_head(hero, cover, jaw=1.05, age=0.3, hair_n=64, hair_len=(2.0, 3.2), seed_off=25)

    def extras(self, f, hero):
        self.tail(f, hero, n=5, length=7.5, seed=hero.seed)


KIT = Centaur()


# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/centaur.py", "race": {"key": "centaur", "name": "Centaur"}}
# ///
