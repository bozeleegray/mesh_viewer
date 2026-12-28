"""Harengon: rabbit-folk of the Feywild: a rounded rabbit head (a short, soft muzzle with a split upper lip,
a small nose, puffed cheeks, big eyes set to the sides) with long upright ears cupped in front, fur over the
head, a round tail, and long bare rabbit feet."""
from heroes.core import RaceKit


class Harengon(RaceKit):
    KEY = "harengon"
    NAME = "Harengon"
    RUST = True  # dnd-models/src/heroes/races/harengon.rs
    TAGS = {"race": "harengon", "creature_type": "humanoid", "features": ["rabbit ears", "fur", "tail", "long feet"]}
    COLOR = (146, 138, 126)


KIT = Harengon()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/harengon.py", "race": {"key": "harengon", "name": "Harengon"}}
# ///
