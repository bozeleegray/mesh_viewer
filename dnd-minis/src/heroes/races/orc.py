"""Orc: tall and powerful. The orc kit's prognathous head (a heavy bossed brow with frown furrows, deep-set
hooded eyes, a broad flat nose with flared nostrils, a massive jaw and underslung chin with a thick jutting
lower lip, two lower tusks splaying out past the upper lip), long swept-back notched ears with iron rings
in the left one, and a crest of swept-back locks over a bound queue when the head is bare."""
from heroes.core import RaceKit


class Orc(RaceKit):
    KEY = "orc"
    NAME = "Orc"
    RUST = True  # dnd-models/src/heroes/races/orc.rs
    TAGS = {"race": "orc", "creature_type": "humanoid", "features": ["tusks", "long ears", "mohawk", "muscular"]}
    COLOR = (126, 132, 112)


KIT = Orc()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/orc.py", "race": {"key": "orc", "name": "Orc"}}
# ///
