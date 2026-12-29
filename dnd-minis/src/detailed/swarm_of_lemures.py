"""Swarm of Lemures, Large, 50 mm base (#1166): a wave of molten flesh rolls over the last standard of a crusade.

The swarm is one mass: a pool with a rolled edge that rises to a crest, and ten lemures in it, sunk to the waist. Two at
the crest have the pole and pull it down; four break toward the viewer; the others spill to the sides and the back. Two
arms belong to lemures that are still under. The banner, torn along its hem, shows a sun.

All come from one parametric lemure (`lemure` in the Rust file): a slumping trunk with sagging rolls, boneless arms with a
pouch of skin and hooked fingers, a bald head with a slack mouth and one side of the face slid down, dripping.

Base (rocky, the Nine Hells): a kite shield and a great helm carried along at the edge, bubbles, bones, cinders.

Size and numbers from the Monster Manual (2024): Large swarm of Medium fiends, CR 3, AC 12, 45 hit points. Original scene.

Conventions: millimeters, Z up, the front is -Y, x > 0 is the left side.
"""
from detailkit import rustmodel

META = {"name": "Swarm of Lemures", "diam": 50.0, "size": "L", "height": 22.0, "color": (158, 104, 94)}
TAGS = {"category": "monster", "race": "lemure", "creature_type": "fiend", "role": "swarm", "weapons": ["claws"],
        "gear": ["banner", "shield", "helmet"], "armor": "none",
        "features": ["many bodies", "devil", "melting flesh", "folds", "drips", "claws"],
        "pose": "a wave of flesh rolling over a crusader's standard"}
INFO = {}


def build():
    return rustmodel.build("swarm_of_lemures", INFO)  # dnd-models/src/models/swarm_of_lemures.rs


def measure_height(m):
    """Crown of the highest lemure above the base top (the standard is higher)."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/swarm_of_lemures.py",
#  "items": [
#   {"id": "detail:swarm_of_lemures", "name": "Swarm of Lemures", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 22.0, "hp": 45, "armor_class": 12, "challenge": 3.0, "stat_block": "Swarm of Lemures (Monster Manual 2024)", "engraved": "HP 45",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["poison"],
#     "environment": ["nine-hells"],
#     "features": ["claws", "devil", "drips", "folds", "many bodies", "melting flesh"],
#     "gear": ["banner", "helmet", "shield"],
#     "immunity": ["fire", "poison"],
#     "pose": ["a wave of flesh rolling over a crusader's standard"],
#     "race": ["lemure"],
#     "resistance": ["bludgeoning", "cold", "piercing", "slashing"],
#     "role": ["swarm"],
#     "weapons": ["claws"]}}
#  ]}
# ///
