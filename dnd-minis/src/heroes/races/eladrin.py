"""Eladrin: fey elves of the seasons. Elven build and fine features with long, high-swept ears; long hair
woven with the season: oak and maple leaves tucked through it and a pair of slender budding branches
rising from behind the temples."""
from heroes.core import RaceKit


class Eladrin(RaceKit):
    KEY = "eladrin"
    NAME = "Eladrin"
    RUST = True  # dnd-models/src/heroes/races/eladrin.rs
    TAGS = {"race": "eladrin", "creature_type": "humanoid", "features": ["pointed ears", "leaves in hair", "branches"]}
    COLOR = (136, 140, 122)


KIT = Eladrin()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/eladrin.py", "race": {"key": "eladrin", "name": "Eladrin"}}
# ///
