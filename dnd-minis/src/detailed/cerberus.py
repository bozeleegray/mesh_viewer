"""Cerberus, Large, 50 mm base: the three-headed hound of Hades, planted on the threshold of the underworld in front
of its broken gate. Its serpent tail rears over its back and snakes stand up out of its mane.

Detail pass: sculpted at 50 mm in place of the Death Dog enlarged 1.85 times with a third head.
- Heads: three heavy mastiff-wolf heads on their own long necks, fanned well apart: the middle one high and roaring,
  its left one turned out and barking, its right one low, growling over a dead man who tried to crawl out.
- Body: broad chest with a shoulder mass for the three necks, ribs over a tucked belly, thighs, hocks and tendons,
  under a layered coat; pointed locks of mane round the neck roots and down the chest.
- Snakes: a scaled serpent for a tail (`_Snake`: diamond scales and belly plates measured in the frame of its spine),
  striking forward over the back, and small snakes along the napes and the spine.
- Iron: a studded collar on each neck; the chain on the left one is snapped, its end lying on the ground.

Base (rocky): a cracked marble threshold; the gate frame of two fluted Doric columns, the left one still carrying a
stump of the lintel and one barred leaf, the right one broken off, its drum rolled away and its leaf torn down; the
dead man, obols (the ferryman's fare) and the honey-cake with which the Sibyl got past.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Cerberus", "diam": 50.0, "size": "L", "height": 30.7, "color": (128, 114, 108)}
TAGS = {"category": "monster", "race": "cerberus", "creature_type": "monstrosity", "role": "guardian",
        "weapons": ["bites", "serpent tail"], "gear": ["iron collars", "broken chain"], "armor": "none",
        "features": ["three heads", "serpent tail", "mane of snakes", "snarl", "claws", "broken gate", "honey-cake"],
        "pose": "planted before the gate, three heads fanned out and snarling"}
INFO = {}


def build():
    return rustmodel.build("cerberus", INFO)  # dnd-models/src/models/cerberus.rs


def measure_height(m):
    """Crown of the middle head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cerberus.py",
#  "items": [
#   {"id": "detail:cerberus", "name": "Cerberus", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.7, "preview": "dnd-minis/previews/detail/cerberus.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["nine-hells", "tomb"],
#     "features": ["broken gate", "claws", "honey-cake", "mane of snakes", "serpent tail", "snarl", "three heads"],
#     "gear": ["broken chain", "iron collars"],
#     "origin": ["greek", "roman"],
#     "pose": ["planted before the gate, three heads fanned out and snarling"],
#     "race": ["cerberus"],
#     "role": ["guardian"],
#     "weapons": ["bites", "serpent tail"]}}
#  ]}
# ///
