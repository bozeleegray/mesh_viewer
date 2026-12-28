"""Aasimar: mortals touched by the Upper Planes: human proportions with a noble cast of features, wavy hair,
and a radiant crown, a ring of short rays standing out behind the head on four spokes from the nape."""
from heroes.core import RaceKit


class Aasimar(RaceKit):
    KEY = "aasimar"
    NAME = "Aasimar"
    RUST = True  # dnd-models/src/heroes/races/aasimar.rs
    TAGS = {"race": "aasimar", "creature_type": "humanoid", "features": ["halo", "celestial"]}
    COLOR = (148, 142, 132)


KIT = Aasimar()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/aasimar.py", "race": {"key": "aasimar", "name": "Aasimar"}}
# ///
