"""Owlin: owl-folk of Strixhaven: a round owl head with a facial disc framing big forward-facing eyes, a
short hooked beak and feathered ear tufts, feather texture, folded wings on the back, and feathered legs
ending in taloned feet."""
from heroes.core import RaceKit


class Owlin(RaceKit):
    KEY = "owlin"
    NAME = "Owlin"
    RUST = True  # dnd-models/src/heroes/races/owlin.rs
    TAGS = {"race": "owlin", "creature_type": "humanoid", "features": ["owl head", "facial disc", "wings", "feathers", "talons"]}
    COLOR = (142, 132, 118)


KIT = Owlin()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/owlin.py", "race": {"key": "owlin", "name": "Owlin"}}
# ///
