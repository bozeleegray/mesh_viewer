"""Hexblood: mortals marked by a hag's bargain. Human proportions with hag-touched features (a long, hooked
nose, a sharp chin, a sly mouth) and an eldercross: a living garland that rises from the temples and wraps
behind the head, twisted thorny vines with leaves, with long hair beneath it."""
from heroes.core import RaceKit


class Hexblood(RaceKit):
    KEY = "hexblood"
    NAME = "Hexblood"
    RUST = True  # dnd-models/src/heroes/races/hexblood.rs
    TAGS = {"race": "hexblood", "creature_type": "fey", "features": ["eldercross", "hooked nose", "vines"]}
    COLOR = (130, 136, 126)


KIT = Hexblood()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/hexblood.py", "race": {"key": "hexblood", "name": "Hexblood"}}
# ///
