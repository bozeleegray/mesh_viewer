"""Sphinx of Secrets (#1079), Large, 50 mm base. It sits like a cat, wings raised, a single claw at its lips. Beside it
stands the riddle, carved in stone. The last visitor is still thinking; by now it is a skeleton with a very long
beard.

A calm human face that looks at the visitor from the corner of its eyes, a striped headcloth with a jewel, a broad
collar of beads, a lion's body, feathered wings. Base: sand, the tablet with a question mark, two books under the left
paw, a sealed scroll, the foot of a broken column, the block with the tally of the days.

Size, hit points 136, armor class 16 and challenge 8 from the Monster Manual (2024), as listed on aidedd.org; the
riddle is its Curse of the Riddle.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Sphinx of Secrets", "diam": 50.0, "size": "L", "height": 35.2, "color": (196, 164, 112)}
TAGS = {"category": "monster",
        "race": "sphinx",
        "creature_type": "celestial",
        "role": "guardian",
        "weapons": [],
        "gear": ["headcloth", "broad collar", "books", "sealed scroll", "stone tablet"],
        "armor": "none",
        "features": ["lion body", "human face", "feathered wings", "question mark", "thinking skeleton", "long beard", "broken column"],
        "pose": "sitting, a claw at its lips"}
INFO = {}


def build():
    return rustmodel.build("sphinx_of_secrets", INFO)  # dnd-models/src/models/sphinx_of_secrets.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sphinx_of_secrets.py",
#  "items": [
#   {"id": "detail:sphinx_of_secrets", "name": "Sphinx of Secrets", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 35.2, "hp": 136, "armor_class": 16, "challenge": 8.0, "stat_block": "Sphinx of Secrets (Monster Manual 2024)", "engraved": "HP 136",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "damage": ["psychic", "radiant", "slashing"],
#     "environment": ["desert", "ruins"],
#     "features": ["broken column", "feathered wings", "human face", "lion body", "long beard", "question mark", "thinking skeleton"],
#     "gear": ["books", "broad collar", "headcloth", "sealed scroll", "stone tablet"],
#     "immunity": ["psychic"],
#     "pose": ["sitting, a claw at its lips"],
#     "race": ["sphinx"],
#     "resistance": ["necrotic", "radiant"],
#     "role": ["guardian"]}}
#  ]}
# ///
