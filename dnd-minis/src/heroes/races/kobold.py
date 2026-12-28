"""Kobold: Small draconic reptiles (15 mm to the crown, long tail): a reptilian head (a rounded braincase, a
long tapering snout with raised nostrils over a separate lower jaw, brow ridges over round eyes, a row of
small spines down the crown) with two horns swept back from the skull table; shingled scales on the head,
neck and tail; a long tapering tail lying on the base; clawed hands and bare clawed feet."""
from heroes.core import RaceKit


class Kobold(RaceKit):
    KEY = "kobold"
    NAME = "Kobold"
    RUST = True  # dnd-models/src/heroes/races/kobold.rs
    BODY = {"size": "S"}
    TAGS = {"race": "kobold", "creature_type": "humanoid", "features": ["horns", "scales", "tail", "claws", "snout"]}
    COLOR = (136, 122, 108)


KIT = Kobold()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/kobold.py", "race": {"key": "kobold", "name": "Kobold"}}
# ///
