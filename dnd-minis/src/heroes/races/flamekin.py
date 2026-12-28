"""Flamekin: elemental folk of Lorwyn whose bodies burn with living fire: a gaunt head of cracked, rocky
skin crowned by a towering mane of flame, and flames licking up from the shoulders and wrists."""
from heroes.core import RaceKit


class Flamekin(RaceKit):
    KEY = "flamekin"
    NAME = "Flamekin"
    RUST = True  # dnd-models/src/heroes/races/flamekin.rs
    TAGS = {"race": "flamekin", "creature_type": "humanoid", "features": ["flame mane", "rocky skin", "elemental"]}
    COLOR = (146, 124, 108)


KIT = Flamekin()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/flamekin.py", "race": {"key": "flamekin", "name": "Flamekin"}}
# ///
