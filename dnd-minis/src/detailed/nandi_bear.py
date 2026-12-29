"""Nandi bear, Large, 50 mm base: the kerit of Nandi folklore in western Kenya, East Africa: a fierce animal with a
sloping back, more than 1.2 m high at the shoulder, with reddish hair and long feet, said to tear the scalps
from people. This one has collected headgear for years: it wears a sun helmet, a size too small, and has just
come upon a judge's wig, which it holds up on two claws.

- Tall shoulders with a hump and bristles, low hindquarters, a coat of fur locks and long, clawed feet; a head
  between bear and hyena, the tongue in the corner of the mouth.
- The collection: a stack of three hats, a bowler, a crested helmet and a knitted cap.

Base: highland soil with rocks and grass.

FDM: thicker tips, cords and hair; the finest grooves left out.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Nandi bear", "diam": 50.0, "size": "L", "height": 30.0, "color": (140, 78, 44)}
TAGS = {"category": "monster",
        "race": "nandi bear",
        "creature_type": "beast",
        "role": "scalp-taking predator",
        "weapons": ["claws", "bite"],
        "gear": ["sun helmet", "judge's wig"],
        "armor": "none",
        "features": ["sloping back", "shoulder hump", "shaggy fur", "long feet", "hat collection"],
        "pose": "on three legs, holding up a wig with its right forepaw"}
INFO = {}


def build():
    return rustmodel.build("nandi_bear", INFO)  # dnd-models/src/models/nandi_bear.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nandi_bear.py",
#  "items": [
#   {"id": "detail:nandi_bear", "name": "Nandi bear", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "environment": ["forest", "grassland", "hills", "mountain"],
#     "features": ["hat collection", "long feet", "shaggy fur", "shoulder hump", "sloping back"],
#     "gear": ["judge's wig", "sun helmet"],
#     "origin": ["african"],
#     "pose": ["on three legs, holding up a wig with its right forepaw"],
#     "race": ["nandi bear"],
#     "role": ["scalp-taking predator"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
