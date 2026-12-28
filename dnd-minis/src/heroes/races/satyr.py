"""Satyr: fey of the wild places, human-height: the naturalistic head with goat horns rising from the
forehead, sweeping up and back and turning out at the tips (growth rings), pointed goat ears, a short
goatee, tousled hair; shaggy lower legs ending in cloven hooves."""
from heroes.core import RaceKit


class Satyr(RaceKit):
    KEY = "satyr"
    NAME = "Satyr"
    RUST = True  # dnd-models/src/heroes/races/satyr.rs
    TAGS = {"race": "satyr", "creature_type": "fey", "features": ["goat horns", "hooves", "goatee", "pointed ears"]}
    COLOR = (140, 128, 112)


KIT = Satyr()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/satyr.py", "race": {"key": "satyr", "name": "Satyr"}}
# ///
