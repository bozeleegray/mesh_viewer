"""Tortle: turtle-folk: a domed carapace on the back (raised scutes with grooved seams, a rim of marginal
scutes, a flared lower edge), a beaked turtle head (a rounded skull, a hooked horny beak, heavy-lidded eyes)
on a thick neck, scaly skin on the head and neck, thick limbs, and stubby bare clawed feet."""
from heroes.core import RaceKit


class Tortle(RaceKit):
    KEY = "tortle"
    NAME = "Tortle"
    RUST = True  # dnd-models/src/heroes/races/tortle.rs
    TAGS = {"race": "tortle", "creature_type": "humanoid", "features": ["shell", "beak", "scales"]}
    COLOR = (130, 134, 116)


KIT = Tortle()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/tortle.py", "race": {"key": "tortle", "name": "Tortle"}}
# ///
