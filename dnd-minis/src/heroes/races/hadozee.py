"""Hadozee: simian sailors of wildspace: a monkey face (a heavy brow ridge, a short muzzle, deep-set eyes,
small round ears), fur over the head and the bare limbs, gliding membranes stretched from the forearms to
the hips, a long prehensile tail and hand-like bare feet."""
from heroes.core import RaceKit


class Hadozee(RaceKit):
    KEY = "hadozee"
    NAME = "Hadozee"
    RUST = True  # dnd-models/src/heroes/races/hadozee.rs
    TAGS = {"race": "hadozee", "creature_type": "humanoid", "features": ["monkey face", "fur", "gliding membranes", "tail"]}
    COLOR = (140, 126, 112)


KIT = Hadozee()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/hadozee.py", "race": {"key": "hadozee", "name": "Hadozee"}}
# ///
