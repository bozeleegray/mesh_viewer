"""Shifter: humanoids with a bestial heritage: human proportions, a little rangier; a feral face (a heavier
brow, a broad flat nose, prominent canines over the lower lip), tufted pointed ears swept back, thick
sideburns flaring down the jaw into a ruff, and a wild mane of hair."""
from heroes.core import RaceKit


class Shifter(RaceKit):
    KEY = "shifter"
    NAME = "Shifter"
    RUST = True  # dnd-models/src/heroes/races/shifter.rs
    TAGS = {"race": "shifter", "creature_type": "humanoid", "features": ["fangs", "pointed ears", "sideburns", "claws"]}
    COLOR = (138, 128, 116)


KIT = Shifter()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/shifter.py", "race": {"key": "shifter", "name": "Shifter"}}
# ///
