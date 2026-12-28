"""Bugbear: big, hairy goblinoids: tall (35 mm to the crown), long-armed and stooped, with a bearish head (a
heavy brow ridge, a broad muzzle with a big nose, small eyes, big rounded ears) and strand fur over the head
and the bare hands."""
from heroes.core import RaceKit


class Bugbear(RaceKit):
    KEY = "bugbear"
    NAME = "Bugbear"
    RUST = True  # dnd-models/src/heroes/races/bugbear.rs
    TAGS = {"race": "bugbear", "creature_type": "humanoid", "features": ["fur", "long arms", "claws", "big ears"]}
    COLOR = (140, 124, 104)


KIT = Bugbear()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/bugbear.py", "race": {"key": "bugbear", "name": "Bugbear"}}
# ///
