"""Warforged: living constructs of wood, stone and metal: a helmeted head of plates (a smooth face plate
with a brow ridge, deep eye slits and a mouth grille, cheek plates, a raised crest down the crown), and a
body of plates over fibrous bundles: segmented plates on the shoulders, ridged cable bundles on the bare
forearms, a plated sternum and rivets at the joints."""
from heroes.core import RaceKit


class Warforged(RaceKit):
    KEY = "warforged"
    NAME = "Warforged"
    RUST = True  # dnd-models/src/heroes/races/warforged.rs
    TAGS = {"race": "warforged", "creature_type": "construct", "features": ["construct", "plates", "face plate", "cables"]}
    COLOR = (130, 130, 128)


KIT = Warforged()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/warforged.py", "race": {"key": "warforged", "name": "Warforged"}}
# ///
