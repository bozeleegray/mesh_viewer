"""Minotaur: tall, heavily built bull-folk: the minotaur kit's bull head (a broad forehead, a short blunt
muzzle with flared nostrils and a nose ring, heavy brows, ears out to the sides) with thick oval-section
horns sweeping out and forward, a shaggy neck, and cloven hooves under shaggy fetlocks."""
from heroes.core import RaceKit


class Minotaur(RaceKit):
    KEY = "minotaur"
    NAME = "Minotaur"
    RUST = True  # dnd-models/src/heroes/races/minotaur.rs
    TAGS = {"race": "minotaur", "creature_type": "humanoid", "features": ["bull head", "horns", "hooves"]}
    COLOR = (136, 118, 104)


KIT = Minotaur()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/minotaur.py", "race": {"key": "minotaur", "name": "Minotaur"}}
# ///
