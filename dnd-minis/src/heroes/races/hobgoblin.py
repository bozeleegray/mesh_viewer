"""Hobgoblin: disciplined goblinoids of human height, broad-shouldered. The hobgoblin kit's head (a heavy
brow, a flat broad nose, a strong jaw with small lower tusks, swept-back pointed ears) with a short
crest of hair when the head is bare."""
from heroes.core import RaceKit


class Hobgoblin(RaceKit):
    KEY = "hobgoblin"
    NAME = "Hobgoblin"
    RUST = True  # dnd-models/src/heroes/races/hobgoblin.rs
    TAGS = {"race": "hobgoblin", "creature_type": "humanoid", "features": ["pointed ears", "tusks"]}
    COLOR = (136, 124, 112)


KIT = Hobgoblin()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/hobgoblin.py", "race": {"key": "hobgoblin", "name": "Hobgoblin"}}
# ///
