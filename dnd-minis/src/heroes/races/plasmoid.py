"""Plasmoid: amorphous ooze-folk holding a humanoid shape: a smooth, featureless, gently drooping head
with two eye-spots and a faint mouth, a body surface rippled and dripping: drips running down from the jaw
and the hands, and the feet spreading into puddles on the base."""
from heroes.core import RaceKit


class Plasmoid(RaceKit):
    KEY = "plasmoid"
    NAME = "Plasmoid"
    RUST = True  # dnd-models/src/heroes/races/plasmoid.rs
    TAGS = {"race": "plasmoid", "creature_type": "ooze", "features": ["amorphous", "drips", "featureless face"]}
    COLOR = (136, 140, 134)


KIT = Plasmoid()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/plasmoid.py", "race": {"key": "plasmoid", "name": "Plasmoid"}}
# ///
