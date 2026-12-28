"""Tabaxi: feline humanoids, tall and lithe. The tabaxi rogue's cat head (a rounded cranium, a short muzzle
with whisker pads, a nose leather and a split upper lip, big eyes with slit pupils, tall ears with tufts and
inner fur) held level on a slim neck, fur over the head, the hands and a long curling tail, and claws at the
fingertips."""
from heroes.core import RaceKit


class Tabaxi(RaceKit):
    KEY = "tabaxi"
    NAME = "Tabaxi"
    RUST = True  # dnd-models/src/heroes/races/tabaxi.rs
    TAGS = {"race": "tabaxi", "creature_type": "humanoid", "features": ["fur", "tail", "claws", "cat ears", "whiskers"]}
    COLOR = (150, 132, 104)


KIT = Tabaxi()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/tabaxi.py", "race": {"key": "tabaxi", "name": "Tabaxi"}}
# ///
