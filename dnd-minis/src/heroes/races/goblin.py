"""Goblin: Small (17 mm to the crown), with a wide head (a heavy brow, a wide jaw and muzzle with a broad
nose and a wide mouth with small fangs, deep-set eyes) and big, long, notched ears sticking out to the
sides; long arms and big hands and feet."""
from heroes.core import RaceKit


class Goblin(RaceKit):
    KEY = "goblin"
    NAME = "Goblin"
    RUST = True  # dnd-models/src/heroes/races/goblin.rs
    BODY = {"size": "S"}
    TAGS = {"race": "goblin", "creature_type": "humanoid", "features": ["big ears", "fangs"]}
    COLOR = (128, 136, 112)


KIT = Goblin()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/goblin.py", "race": {"key": "goblin", "name": "Goblin"}}
# ///
