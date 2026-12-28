"""Kithkin: the small hobbit-like folk of Lorwyn: Small (19 mm to the crown) and round-faced, with soft
cheeks, a small upturned nose, small pointed ears, and short curly hair; they go barefoot."""
from heroes.core import RaceKit


class Kithkin(RaceKit):
    KEY = "kithkin"
    NAME = "Kithkin"
    RUST = True  # dnd-models/src/heroes/races/kithkin.rs
    BODY = {"size": "S"}
    TAGS = {"race": "kithkin", "creature_type": "humanoid", "features": ["curly hair", "pointed ears", "bare feet"]}
    COLOR = (144, 134, 120)


KIT = Kithkin()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/kithkin.py", "race": {"key": "kithkin", "name": "Kithkin"}}
# ///
