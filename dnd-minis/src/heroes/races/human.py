"""Human: the reference proportions (31.5 mm to the crown at scale 1.04), the naturalistic head of the
bandit kit (open eyes under lids, nostril wings, lips, rolled-rim ears), tousled strand-clump hair when
the head is bare or wears a circlet, a short cropped cap of hair under a hat, and nothing under a helm
or hood."""
from heroes.core import RaceKit


class Human(RaceKit):
    KEY = "human"
    NAME = "Human"
    RUST = True  # dnd-models/src/heroes/races/human.rs
    TAGS = {"race": "human", "creature_type": "humanoid", "features": []}


KIT = Human()

# /// mesh_viewer
# {"path": "dnd-minis/src/heroes/races/human.py", "race": {"key": "human", "name": "Human"}}
# ///
