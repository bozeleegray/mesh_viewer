"""Hyosube, Small, 25 mm base: the hairy river imp of Kyushu folklore, a kappa-kin that crosses the mountains in
autumn calling "hyo-hyo", covered in shaggy fur, bald-headed with a grinning, wrinkled face, that sneaks into eggplant
fields at night to gorge on the crop and bathes in the farmers' bathtubs; whoever sees it laugh catches a fever. It
crouches in an eggplant patch, a half-eaten eggplant in one long-fingered hand and another grabbed in the other,
laughing with its mouth wide open.

Built directly as one signed-distance field in the 25 mm frame: a small, crouching, pot-bellied body covered in
shaggy fur clumps, long gangly arms with knobbly elbows and long fingers, short bowed legs with big flat feet; a
bald, round head with a wrinkled brow, droopy ears, beady eyes, a big nose and a huge laughing mouth with teeth;
eggplant plants with leaves and hanging aubergines on bamboo stakes; a wooden bathtub (goemonburo) behind.

Base (earth): a farm field.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Hyosube", "diam": 25.0, "size": "S", "height": 11.0, "color": (110, 85, 60)}
TAGS = {"category": "monster", "race": "hyosube", "creature_type": "fey", "role": "river imp",
        "weapons": [], "gear": ["eggplants"], "armor": "none",
        "features": ["shaggy fur", "bald head", "laughing mouth", "long arms"],
        "pose": "crouched in an eggplant patch, eating, laughing"}
INFO = {}


def build():
    return rustmodel.build("hyosube", INFO)  # dnd-models/src/models/hyosube.rs


def measure_height(m):
    """Top of its bald head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hyosube.py",
#  "items": [
#   {"id": "detail:hyosube", "name": "Hyosube", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 11.0, "preview": "dnd-minis/previews/detail/hyosube.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["grassland", "water"],
#     "features": ["bald head", "laughing mouth", "long arms", "shaggy fur"],
#     "gear": ["eggplants"],
#     "origin": ["japanese"],
#     "pose": ["crouched in an eggplant patch, eating, laughing"],
#     "race": ["hyosube"],
#     "role": ["river imp"]}}
#  ]}
# ///
