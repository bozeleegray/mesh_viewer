"""Verdan: goblinoid-descended folk changed by chaos magic: a lean build, a smooth, hairless, rounded head
with large, wide-set eyes, a small nose, a wide thin mouth, and very large, long ears swept out and back."""
from heroes.core import RaceKit


class Verdan(RaceKit):
    KEY = "verdan"
    NAME = "Verdan"
    RUST = True  # dnd-models/src/heroes/races/verdan.rs
    TAGS = {"race": "verdan", "creature_type": "humanoid", "features": ["big ears", "big eyes", "hairless"]}
    COLOR = (128, 138, 122)


KIT = Verdan()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/verdan.py", "race": {"key": "verdan", "name": "Verdan"}}
# ///
