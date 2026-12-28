"""Reborn: the dead brought back to life, stitched together: a gaunt, sunken face (hollow cheeks and eyes,
a thin mouth), lank thin hair, and stitched seams with raised cross-stitches across the face, round the
neck and on the bare forearms."""
from heroes.core import RaceKit


class Reborn(RaceKit):
    KEY = "reborn"
    NAME = "Reborn"
    RUST = True  # dnd-models/src/heroes/races/reborn.rs
    TAGS = {"race": "reborn", "creature_type": "humanoid", "features": ["stitches", "gaunt"]}
    COLOR = (132, 134, 130)


KIT = Reborn()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/reborn.py", "race": {"key": "reborn", "name": "Reborn"}}
# ///
