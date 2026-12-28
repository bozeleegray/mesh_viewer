"""Tiefling: human proportions with an infernal heritage. The naturalistic head given tiefling features
(brows low at the nose sweeping up to sharp outer points, high hard cheekbones over hollow cheeks, a narrow
pointed chin, a smirk, long flat leaf ears swept back) and ram horns rooted at the top of the brow,
sweeping up and back over the skull and curling down behind the ears to blunt points beside the temples,
with an elliptic section and growth grooves; slicked-back hair; a long tail from the small of the back,
round to the right, its spade tip lying on the base."""
from heroes.core import RaceKit


class Tiefling(RaceKit):
    KEY = "tiefling"
    NAME = "Tiefling"
    RUST = True  # dnd-models/src/heroes/races/tiefling.rs
    TAGS = {"race": "tiefling", "creature_type": "humanoid", "features": ["horns", "tail", "pointed ears"]}
    COLOR = (134, 120, 130)


KIT = Tiefling()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/tiefling.py", "race": {"key": "tiefling", "name": "Tiefling"}}
# ///
