"""Leonin: lion-folk of Theros, tall and powerful: the lion kit's broad cat head (a short broad muzzle with
whisker pads and nose leather, a heavy brow, big eyes, rounded ears) framed by a thick mane falling over the
neck and shoulders; a tufted tail; claws."""
from heroes.core import RaceKit


class Leonin(RaceKit):
    KEY = "leonin"
    NAME = "Leonin"
    RUST = True  # dnd-models/src/heroes/races/leonin.rs
    TAGS = {"race": "leonin", "creature_type": "humanoid", "features": ["lion head", "mane", "tail", "claws"]}
    COLOR = (150, 128, 96)


KIT = Leonin()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/leonin.py", "race": {"key": "leonin", "name": "Leonin"}}
# ///
