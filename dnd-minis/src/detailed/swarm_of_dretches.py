"""Swarm of Dretches, Large, 50 mm base (#1165): ten dretches swarm over the fallen head of an angel's statue.

One has the crown to itself and howls with both arms up; two climb the stone cheeks like frogs on a wall; three come at
the viewer, two hold the flanks and two have gone round the back. The angel sleeps through it: closed eyes, waved hair,
a crack across the face, and behind the head a rayed stone halo of which a piece has broken off and stuck in the ground.

All ten come from one parametric dretch (`dretch` in the Rust file): pot belly with a roll of skin, hump with the knobs of
the spine, bandy legs, long arms, a wide hanging jaw with fangs, a snout, ragged ears and horns of which some are broken.
Where each stands, and where its hands and feet touch, is looked up on the surface of the scene (`kits/mob.rs`).

Base (rocky, the Abyss): a rise of cinders, boulders, a skull and bones.

Size and numbers from the Monster Manual (2024): Large swarm of Small fiends, CR 4, AC 12, 45 hit points. Original scene.

Conventions: millimeters, Z up, the front is -Y, x > 0 is the left side.
"""
from detailkit import rustmodel

META = {"name": "Swarm of Dretches", "diam": 50.0, "size": "L", "height": 30.0, "color": (146, 150, 112)}
TAGS = {"category": "monster", "race": "dretch", "creature_type": "fiend", "role": "swarm", "weapons": ["claws", "fangs"],
        "gear": ["fallen statue", "stone halo"], "armor": "none",
        "features": ["many bodies", "demon", "pot belly", "fangs", "ragged ears", "horns", "climbing"],
        "pose": "swarming over the fallen head of an angel's statue"}
INFO = {}


def build():
    return rustmodel.build("swarm_of_dretches", INFO)  # dnd-models/src/models/swarm_of_dretches.rs


def measure_height(m):
    """Crown of the dretch on top of the statue above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/swarm_of_dretches.py",
#  "items": [
#   {"id": "detail:swarm_of_dretches", "name": "Swarm of Dretches", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "hp": 45, "armor_class": 12, "challenge": 4.0, "stat_block": "Swarm of Dretches (Monster Manual 2024)", "engraved": "HP 45",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["slashing"],
#     "environment": ["abyss"],
#     "features": ["climbing", "demon", "fangs", "horns", "many bodies", "pot belly", "ragged ears"],
#     "gear": ["fallen statue", "stone halo"],
#     "immunity": ["poison"],
#     "pose": ["swarming over the fallen head of an angel's statue"],
#     "race": ["dretch"],
#     "resistance": ["bludgeoning", "cold", "fire", "lightning", "piercing", "slashing"],
#     "role": ["swarm"],
#     "weapons": ["claws", "fangs"]}}
#  ]}
# ///
