"""Changeling: shapechangers in their true form: slender, with a smooth, pale, almost featureless face (a
faint ridge of a nose without nostril wings, shallow eye sockets with large blank eyes, thin lips), and
fine, straight white hair falling to the shoulders."""
from heroes.core import RaceKit


class Changeling(RaceKit):
    KEY = "changeling"
    NAME = "Changeling"
    RUST = True  # dnd-models/src/heroes/races/changeling.rs
    TAGS = {"race": "changeling", "creature_type": "humanoid", "features": ["blank eyes", "pale"]}
    COLOR = (146, 144, 142)


KIT = Changeling()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/changeling.py", "race": {"key": "changeling", "name": "Changeling"}}
# ///
