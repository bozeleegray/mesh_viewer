"""Ninki Nanka, Large, 50 mm base: the dragon of the swamps along the lower Gambia in Mandinka folklore of West
Africa: nine meters long, with scales like mirrors, the neck of a giraffe, the head of a horse and three horns.
Its stare is deadly, unless a mirror turns it back. It has met a mirror and is rather taken with what it sees;
the person who holds it up looks at the ground.

- Low body with a long tail round the base, short legs with webbed, clawed feet, and flat lozenges as scales,
  each tilted a little; ringed horns and a neatly combed mane.
- The person with the mirror has turned away, hat over the eyes, both fists on the frame.

Base: mangrove swamp: a mud islet, water with rings, a young mangrove on stilt roots, breathing roots and reeds.

FDM: thicker tips, cords and hair; the finest grooves left out.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ninki Nanka", "diam": 50.0, "size": "L", "height": 34.0, "color": (86, 120, 96)}
TAGS = {"category": "monster",
        "race": "ninki nanka",
        "creature_type": "dragon",
        "role": "swamp dragon with a deadly stare",
        "weapons": ["stare", "bite"],
        "gear": ["mirror"],
        "armor": "none",
        "features": ["mirror scales", "giraffe's neck", "horse's head", "three horns", "mangrove", "person with a mirror"],
        "pose": "bending its neck to look into a mirror"}
INFO = {}


def build():
    return rustmodel.build("ninki_nanka", INFO)  # dnd-models/src/models/ninki_nanka.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ninki_nanka.py",
#  "items": [
#   {"id": "detail:ninki_nanka", "name": "Ninki Nanka", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "environment": ["swamp", "water"],
#     "features": ["giraffe's neck", "horse's head", "mangrove", "mirror scales", "person with a mirror", "three horns"],
#     "gear": ["mirror"],
#     "origin": ["african"],
#     "pose": ["bending its neck to look into a mirror"],
#     "race": ["ninki nanka"],
#     "role": ["swamp dragon with a deadly stare"],
#     "weapons": ["bite", "stare"]}}
#  ]}
# ///
