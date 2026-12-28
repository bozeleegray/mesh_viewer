"""Dragonborn: tall and broad, born of dragons. The lizardfolk kit's reptile head (a flat skull table, a long
scaled snout with a rostrum, a separate lower jaw under the lip line, rows of teeth, raised nostrils, brow
ridges over lidded eyes, tympana) raised on a thick dragon neck, two long horns swept back from the skull
table and a frill of three spines on each side behind the jaw; shingled scales on the neck, fine granules
on the head; clawed hands with talons."""
from heroes.core import RaceKit


class Dragonborn(RaceKit):
    KEY = "dragonborn"
    NAME = "Dragonborn"
    RUST = True  # dnd-models/src/heroes/races/dragonborn.rs
    TAGS = {"race": "dragonborn", "creature_type": "humanoid", "features": ["horns", "scales", "claws", "frill"]}
    COLOR = (138, 126, 112)


KIT = Dragonborn()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/dragonborn.py", "race": {"key": "dragonborn", "name": "Dragonborn"}}
# ///
