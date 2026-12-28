"""Shadar-kai: gaunt elves of the Shadowfell. A slender elven build; a lean face (deeper hollows under high
cheekbones, sunken eyes); a shaved head with a single crest of spiked locks from brow to nape; ritual
piercings (two rings through each long ear, a stud in the brow) and grooved tattoo lines across the
cheeks."""
from heroes.core import RaceKit


class ShadarKai(RaceKit):
    KEY = "shadar_kai"
    NAME = "Shadar-kai"
    RUST = True  # dnd-models/src/heroes/races/shadar_kai.rs
    TAGS = {"race": "shadar-kai", "creature_type": "humanoid", "features": ["pointed ears", "piercings", "tattoos", "crest"]}
    COLOR = (122, 122, 130)


KIT = ShadarKai()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/shadar_kai.py", "race": {"key": "shadar_kai", "name": "Shadar-kai"}}
# ///
