"""Goliath: giant-kin, tall and massive (36 mm to the crown, broad shoulders, heavy limbs). A bald head with
a jutting brow ridge, a strong square jaw and a broad flat nose; the skin marked with lithoderms: raised,
stone-like plates in irregular patches over the crown, the brow, the shoulders and the forearms, each with
a sunken rim."""
from heroes.core import RaceKit


class Goliath(RaceKit):
    KEY = "goliath"
    NAME = "Goliath"
    RUST = True  # dnd-models/src/heroes/races/goliath.rs
    TAGS = {"race": "goliath", "creature_type": "humanoid", "features": ["bald", "lithoderms", "tall", "muscular"]}
    COLOR = (130, 128, 124)


KIT = Goliath()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/goliath.py", "race": {"key": "goliath", "name": "Goliath"}}
# ///
