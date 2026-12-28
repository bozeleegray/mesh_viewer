"""Earth Genasi: born of the Elemental Plane of Earth: sturdy and broad, with skin like weathered stone
(a cracked, pitted texture over the head), a heavy brow, and clusters of quartz crystals growing from the
crown and the shoulders."""
from heroes.core import RaceKit


class EarthGenasi(RaceKit):
    KEY = "earth_genasi"
    NAME = "Earth Genasi"
    RUST = True  # dnd-models/src/heroes/races/earth_genasi.rs
    TAGS = {"race": "earth genasi", "creature_type": "humanoid", "features": ["stone skin", "crystals", "elemental", "bald"]}
    COLOR = (134, 128, 120)


KIT = EarthGenasi()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/earth_genasi.py", "race": {"key": "earth_genasi", "name": "Earth Genasi"}}
# ///
