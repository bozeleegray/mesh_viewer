"""Duergar: grey dwarves of the Underdark. Dwarven build and features, gaunter: a bald, ridged skull, a
deeper brow over sunken eyes, slightly pointed ears drawn back, hollow cheeks and furrowed skin; a long
beard with plaits (shorter and forked for casters and musicians)."""
from heroes.core import RaceKit


class Duergar(RaceKit):
    KEY = "duergar"
    NAME = "Duergar"
    RUST = True  # dnd-models/src/heroes/races/duergar.rs
    TAGS = {"race": "duergar", "creature_type": "humanoid", "features": ["beard", "braids", "bald", "pointed ears", "stout"]}
    COLOR = (124, 124, 126)


KIT = Duergar()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/duergar.py", "race": {"key": "duergar", "name": "Duergar"}}
# ///
