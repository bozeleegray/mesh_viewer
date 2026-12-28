"""Duskling: nomadic fey of the forests, of Feywild descent: human-height and lithe, with pointed ears and
long hair; the face fine-boned with large eyes."""
from heroes.core import RaceKit


class Duskling(RaceKit):
    KEY = "duskling"
    NAME = "Duskling"
    RUST = True  # dnd-models/src/heroes/races/duskling.rs
    TAGS = {"race": "duskling", "creature_type": "fey", "features": ["pointed ears", "large eyes"]}
    COLOR = (130, 134, 144)


KIT = Duskling()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/duskling.py", "race": {"key": "duskling", "name": "Duskling"}}
# ///
