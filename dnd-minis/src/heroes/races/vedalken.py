"""Vedalken: tall, slender and hairless, with long limbs, an elongated, high-domed cranium with two shallow
ridges running back from the brow, a narrow face, a thin nose and small close-set ears."""
from heroes.core import RaceKit


class Vedalken(RaceKit):
    KEY = "vedalken"
    NAME = "Vedalken"
    RUST = True  # dnd-models/src/heroes/races/vedalken.rs
    TAGS = {"race": "vedalken", "creature_type": "humanoid", "features": ["hairless", "elongated skull"]}
    COLOR = (126, 134, 146)


KIT = Vedalken()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/vedalken.py", "race": {"key": "vedalken", "name": "Vedalken"}}
# ///
