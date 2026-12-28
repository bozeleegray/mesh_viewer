"""Giff: hippopotamus-folk of wildspace, huge and heavy: a hippo head (a massive, broad, squared muzzle with
nostrils raised on top, small eyes and small rounded ears set high, a wide mouth line with two short lower
tusks), a thick neck and a heavy body."""
from heroes.core import RaceKit


class Giff(RaceKit):
    KEY = "giff"
    NAME = "Giff"
    RUST = True  # dnd-models/src/heroes/races/giff.rs
    TAGS = {"race": "giff", "creature_type": "humanoid", "features": ["hippo head", "tusks", "massive"]}
    COLOR = (134, 128, 126)


KIT = Giff()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/giff.py", "race": {"key": "giff", "name": "Giff"}}
# ///
