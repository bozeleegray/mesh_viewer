"""Aarakocra: bird-folk of the high places: an eagle-like head (a rounded crown, a strong hooked beak with a
cere, side eyes under heavy brows, swept-back crest feathers), feather texture, a pair of folded wings on the
back with long primaries reaching the calves, and scaly legs ending in taloned feet."""
from heroes.core import RaceKit


class Aarakocra(RaceKit):
    KEY = "aarakocra"
    NAME = "Aarakocra"
    RUST = True  # dnd-models/src/heroes/races/aarakocra.rs
    TAGS = {"race": "aarakocra", "creature_type": "humanoid", "features": ["beak", "wings", "feathers", "talons"]}
    COLOR = (140, 130, 116)


KIT = Aarakocra()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/aarakocra.py", "race": {"key": "aarakocra", "name": "Aarakocra"}}
# ///
