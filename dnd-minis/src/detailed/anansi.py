"""Anansi, Medium, 25 mm base: the spider and trickster of the Akan people of West Africa, god of stories and
wisdom in African folklore, who gathered all the wisdom of the world in a pot and wanted to keep it for himself.
He sits on the pot so that nobody else gets any, a string figure between two of his hands, one finger raised to
explain it and one hand on his heart.

- Spider's body with four walking legs on the pot and four arms, a cloth over one shoulder; a human face with
  two extra eyes, a short beard and a patterned cap.
- His son Ntikuma, a small spider with a laughing face, stands at the bottom and points up.

Base: the pot of wisdom with a web in relief, a zigzag band and the rope he carried it with, on trodden earth.

FDM: thicker tips, cords and teeth; the finest grooves left out.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, he faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Anansi", "diam": 25.0, "size": "M", "height": 21.8, "color": (134, 92, 52)}
TAGS = {"category": "monster",
        "race": "anansi",
        "creature_type": "fey",
        "role": "trickster and owner of all stories",
        "weapons": ["webs", "wits"],
        "gear": ["pot of wisdom", "cap", "shoulder cloth"],
        "armor": "none",
        "features": ["eight limbs", "human face", "string figure", "web relief", "small spider son"],
        "pose": "seated on a pot, a string figure between two hands, one finger raised"}
INFO = {}


def build():
    return rustmodel.build("anansi", INFO)  # dnd-models/src/models/anansi.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/anansi.py",
#  "items": [
#   {"id": "detail:anansi", "name": "Anansi", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.8, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest", "jungle", "urban"],
#     "features": ["eight limbs", "human face", "small spider son", "string figure", "web relief"],
#     "gear": ["cap", "pot of wisdom", "shoulder cloth"],
#     "origin": ["african"],
#     "pose": ["seated on a pot, a string figure between two hands, one finger raised"],
#     "race": ["anansi"],
#     "role": ["trickster and owner of all stories"],
#     "weapons": ["webs", "wits"]}}
#  ]}
# ///
