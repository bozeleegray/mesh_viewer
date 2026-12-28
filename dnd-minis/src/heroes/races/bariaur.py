"""Bariaur: celestials of Ysgard: from the waist up a humanoid with a pair of curling ram horns rising from
the brow, from the waist down the body of a sheep: a stockier horse-kit body covered in a dense, curly
fleece, slender legs with cloven hooves and a short tail. 40 mm base."""
from heroes.core import RaceKit


class Bariaur(RaceKit):
    KEY = "bariaur"
    NAME = "Bariaur"
    RUST = True  # dnd-models/src/heroes/races/bariaur.rs
    BODY = {"size": "L", "diam": 40.0}
    TAGS = {"race": "bariaur", "creature_type": "celestial", "features": ["ram horns", "sheep body", "fleece", "cloven hooves"]}
    COLOR = (150, 138, 122)


KIT = Bariaur()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/bariaur.py", "race": {"key": "bariaur", "name": "Bariaur"}}
# ///
