"""Half-Orc: human height, heavier build. The naturalistic head with orcish features: a heavy bossed brow
with frown furrows, a broad flat nose, a strong jutting jaw with a thick lower lip, two short lower tusks
rising past the upper lip, and slightly pointed ears; short hair."""
from heroes.core import RaceKit


class HalfOrc(RaceKit):
    KEY = "half_orc"
    NAME = "Half-Orc"
    RUST = True  # dnd-models/src/heroes/races/half_orc.rs
    TAGS = {"race": "half-orc", "creature_type": "humanoid", "features": ["tusks", "pointed ears", "muscular"]}
    COLOR = (130, 134, 116)


KIT = HalfOrc()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/half_orc.py", "race": {"key": "half_orc", "name": "Half-Orc"}}
# ///
