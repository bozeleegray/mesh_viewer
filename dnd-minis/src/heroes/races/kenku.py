"""Kenku: flightless crow-folk: a crow's head (a long, straight, heavy beak with a slight hook, side eyes,
a sleek feathered crown), feather texture, vestigial folded wings on the back, and scaly legs ending in
taloned feet."""
from heroes.core import RaceKit


class Kenku(RaceKit):
    KEY = "kenku"
    NAME = "Kenku"
    RUST = True  # dnd-models/src/heroes/races/kenku.rs
    TAGS = {"race": "kenku", "creature_type": "humanoid", "features": ["beak", "feathers", "talons", "vestigial wings"]}
    COLOR = (118, 118, 122)


KIT = Kenku()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/kenku.py", "race": {"key": "kenku", "name": "Kenku"}}
# ///
