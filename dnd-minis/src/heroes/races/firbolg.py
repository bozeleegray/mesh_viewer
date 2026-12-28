"""Firbolg: gentle giant-kin of the forest, tall and heavy (35 mm to the crown, a round belly). A broad face
with a wide, bovine nose (a flat bridge widening to a broad muzzle with big nostrils), a heavy brow, and
large drooping ears pointing out and down; long hair and a braided beard."""
from heroes.core import RaceKit


class Firbolg(RaceKit):
    KEY = "firbolg"
    NAME = "Firbolg"
    RUST = True  # dnd-models/src/heroes/races/firbolg.rs
    TAGS = {"race": "firbolg", "creature_type": "humanoid", "features": ["bovine nose", "large ears", "beard", "tall"]}
    COLOR = (134, 136, 124)


KIT = Firbolg()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/firbolg.py", "race": {"key": "firbolg", "name": "Firbolg"}}
# ///
