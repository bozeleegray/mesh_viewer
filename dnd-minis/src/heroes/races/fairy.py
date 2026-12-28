"""Fairy: Small fey of the Feywild (16 mm to the crown) with two pairs of veined insect wings rising from the
shoulder blades (the upper pair long and pointed, the lower pair rounded, each a stiff membrane with raised
veins and a rim), pointed ears and long hair."""
from heroes.core import RaceKit


class Fairy(RaceKit):
    KEY = "fairy"
    NAME = "Fairy"
    RUST = True  # dnd-models/src/heroes/races/fairy.rs
    BODY = {"size": "S"}
    TAGS = {"race": "fairy", "creature_type": "fey", "features": ["insect wings", "pointed ears", "long hair"]}
    COLOR = (144, 138, 140)


KIT = Fairy()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/fairy.py", "race": {"key": "fairy", "name": "Fairy"}}
# ///
