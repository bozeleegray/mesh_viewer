"""Squonk, Small, 25 mm base: the saddest animal of American folklore, from the hemlock forests of northern
Pennsylvania: its skin does not fit and is covered with warts and moles, so it hides and weeps, and it dissolves in
tears when it is cornered. It sits in its own puddle with a handkerchief at its snout. The bucket has run over, and
a fish has moved in.

- Rolls of loose skin that hang over one another, with warts and moles; one foot with webbed toes.
- Hanging head with drooping ears and jowls, bags under the eyes, tears down to the belly.

Base: the puddle with rings, the full bucket, the fish and a mossy stone.

FDM: fewer and larger warts, no seams in the smallest folds.

Folklore creature (no SRD statistics).

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Squonk", "diam": 25.0, "size": "S", "height": 12.1, "color": (150, 136, 112)}
TAGS = {"category": "monster",
        "race": "squonk",
        "creature_type": "monstrosity",
        "role": "weeping recluse",
        "weapons": [],
        "gear": ["handkerchief", "bucket"],
        "armor": "none",
        "features": ["ill-fitting skin", "warts", "tears", "webbed toes", "puddle", "fish"],
        "pose": "sitting in its own tears, a handkerchief at its snout"}
INFO = {}


def build():
    return rustmodel.build("squonk", INFO)  # dnd-models/src/models/squonk.rs


def measure_height(m):
    """Top of the figure without what it holds up, above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/squonk.py",
#  "items": [
#   {"id": "detail:squonk", "name": "Squonk", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 12.1, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest"],
#     "features": ["fish", "ill-fitting skin", "puddle", "tears", "warts", "webbed toes"],
#     "gear": ["bucket", "handkerchief"],
#     "origin": ["american"],
#     "pose": ["sitting in its own tears, a handkerchief at its snout"],
#     "race": ["squonk"],
#     "role": ["weeping recluse"]}}
#  ]}
# ///
