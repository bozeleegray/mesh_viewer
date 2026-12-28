"""Loxodon: elephant-folk of Ravnica, tall and massive: an elephant head (a high domed brow, small eyes, a long
trunk falling in a soft curve to the chest with a wrinkled, ringed surface and a two-lipped tip, short tusks
curving forward, and large, flat, rounded ears with a rolled rim), wrinkled skin over the head."""
from heroes.core import RaceKit


class Loxodon(RaceKit):
    KEY = "loxodon"
    NAME = "Loxodon"
    RUST = True  # dnd-models/src/heroes/races/loxodon.rs
    TAGS = {"race": "loxodon", "creature_type": "humanoid", "features": ["trunk", "tusks", "large ears", "wrinkled skin"]}
    COLOR = (136, 134, 132)


KIT = Loxodon()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/loxodon.py", "race": {"key": "loxodon", "name": "Loxodon"}}
# ///
