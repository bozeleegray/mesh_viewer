"""Lupin: wolf-folk of the Mists, halfway between a humanoid and a werewolf: the wolf kit's long wedge head
(a flat forehead dropping in a stop to a long muzzle, nose leather, lips over the teeth, deep-set eyes) with
short triangular ears laid back, a thick ruff of fur on the cheeks and neck, a bushy tail and claws."""
from heroes.core import RaceKit


class Lupin(RaceKit):
    KEY = "lupin"
    NAME = "Lupin"
    RUST = True  # dnd-models/src/heroes/races/lupin.rs
    TAGS = {"race": "lupin", "creature_type": "humanoid", "features": ["wolf head", "fur", "tail", "claws"]}
    COLOR = (128, 124, 118)


KIT = Lupin()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/lupin.py", "race": {"key": "lupin", "name": "Lupin"}}
# ///
