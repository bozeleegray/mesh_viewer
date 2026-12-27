"""Quaggoth (#1073), Medium, 25 mm base: a shaggy pale brute of the Underdark, half climbed down from a rock spire.

- Pose: hanging from the spire by its left hand, the left foot on a ledge and the right on the cave floor, leaning out
  over its prey with the jaws open and the long claws of the right hand spread to rake.
- Body: long arms, short bent legs, a deep chest; face, chest, hands and feet are bare. Coat of overlapping locks
  (`loft.lock`): a mantle over the shoulders, fringes on the arms, breeches, and a ruff round the head.
- Head: between bear and ape. Short broad muzzle, heavy brow, small round ears, four fangs, tongue.
- An escaped thrall: a broken shackle with three links of chain on the right wrist.
- Base: split cave rock, claw marks raked down the spire, a cluster of toadstools, a skull.

Kept distinct from the Yeti and the Abominable Yeti: Medium, no horns, climbing, on Underdark rock.
No SRD stat block, so the base carries the name only. Size Medium was not checked against the 2025 book.

Conventions: millimetres, Z up above the base top, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Quaggoth", "diam": 25.0, "size": "M", "height": 27.5, "color": (206, 204, 198)}
TAGS = {"category": "monster", "race": "quaggoth", "creature_type": "monstrosity", "role": "brute",
        "weapons": ["claws"], "gear": ["broken shackle", "chain"], "armor": "none",
        "features": ["shaggy fur", "fangs", "long claws", "rock spire", "toadstools", "skull"],
        "pose": "climbing down a rock spire, one clawed hand spread to rake"}
INFO = {}


def build():
    return rustmodel.build("quaggoth", INFO)  # dnd-models/src/models/quaggoth.rs


def measure_height(m):
    """Top of the skull above the base top (the spire and the raised hand excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/quaggoth.py",
#  "items": [
#   {"id": "detail:quaggoth", "name": "Quaggoth", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.5, "preview": "dnd-minis/previews/detail/quaggoth.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["caves", "underdark"],
#     "features": ["fangs", "long claws", "rock spire", "shaggy fur", "skull", "toadstools"],
#     "gear": ["broken shackle", "chain"],
#     "pose": ["climbing down a rock spire, one clawed hand spread to rake"],
#     "race": ["quaggoth"],
#     "role": ["brute"],
#     "weapons": ["claws"]}}
#  ]}
# ///
