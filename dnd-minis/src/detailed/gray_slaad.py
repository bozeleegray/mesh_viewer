"""Gray Slaad (#1078), Medium, 25 mm base. Gray slaadi go among people in human shape. This one is on its way home from a
ball. It raises its face in greeting as others raise a hat; the claws of the other hand stay behind its back, where
they belong in company.

A toad's head on a ruff, a doublet with buttons and slashed shoulders, breeches that have burst at the knee, half a
cape, webbed feet; the human face has a mustache, parted hair and nothing in it. Base: plates of the ground of Limbo,
a sealed invitation, a shoe that did not hold.

Size, hit points 150, armor class 18 and challenge 9 from the Monster Manual (2024), as listed on aidedd.org; the mask
stands for its Shape-Shift.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Gray Slaad", "diam": 25.0, "size": "M", "height": 26.0, "color": (132, 134, 138)}
TAGS = {"category": "monster",
        "race": "slaad",
        "creature_type": "aberration",
        "role": "infiltrator",
        "weapons": [],
        "gear": ["human mask", "doublet", "ruff", "half cape", "invitation", "shoe"],
        "armor": "none",
        "features": ["toad", "webbed feet", "claws", "warts", "human face in its hand"],
        "pose": "raising its human face like a hat"}
INFO = {}


def build():
    return rustmodel.build("gray_slaad", INFO)  # dnd-models/src/models/gray_slaad.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gray_slaad.py",
#  "items": [
#   {"id": "detail:gray_slaad", "name": "Gray Slaad", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "hp": 150, "armor_class": 18, "challenge": 9.0, "stat_block": "Gray Slaad (Monster Manual 2024)", "engraved": "HP 150",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "damage": ["necrotic", "slashing"],
#     "environment": ["astral-plane", "urban"],
#     "features": ["claws", "human face in its hand", "toad", "warts", "webbed feet"],
#     "gear": ["doublet", "half cape", "human mask", "invitation", "ruff", "shoe"],
#     "pose": ["raising its human face like a hat"],
#     "race": ["slaad"],
#     "resistance": ["acid", "cold", "fire", "lightning", "thunder"],
#     "role": ["infiltrator"]}}
#  ]}
# ///
