"""Githzerai: slender and ascetic (5e: speckled skin in yellow, green or brown shades), the gith face with
pronounced cheekbones and a small flattened nose, plain pointed ears, and a head shaved but for a single
braid at the back of the crown.
Sources (#1320): dnd5e.wikidot.com/lineage:githzerai; greyhawkonline.com/greyhawkwiki/Githzerai."""
from heroes.core import RaceKit


class Githzerai(RaceKit):
    KEY = "githzerai"
    NAME = "Githzerai"
    RUST = True  # dnd-models/src/heroes/races/githzerai.rs
    TAGS = {"race": "githzerai", "creature_type": "humanoid", "features": ["pointed ears", "flat nose", "shaved head", "braid"]}
    COLOR = (138, 146, 118)


KIT = Githzerai()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/githzerai.py", "race": {"key": "githzerai", "name": "Githzerai"}}
# ///
