"""Hoko, Medium, 25 mm base: the tree spirit of Japanese folklore (from the Hakutakuzu and the Soushenji), the
spirit of a thousand-year-old camphor tree that looks like a tailless black dog with a human face. Cut the tree
and it bleeds; cook the Hoko and it tastes like dog. It stands at the foot of its ancient, gnarled camphor tree,
half stepping out of a hollow in the trunk between the great buttress roots, its strangely human face turned
to the viewer.

Built directly as one signed-distance field in the 25 mm frame: a massive, twisted camphor trunk with bark
ridges, a dark hollow, flaring buttress roots, a sawn-off stump of a limb weeping sap, and a sacred straw rope
(shimenawa) tied round it; the Hoko is a lean, tailless dog body with a deep chest, ridge
of rough fur along the back, thin legs with paws, and a man's face: brow, deep-set eyes, a nose, a thin mouth,
a beard of fur and small ears.

Base (rocky): a forest floor of roots and stones.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Hoko", "diam": 25.0, "size": "M", "height": 20.0, "color": (70, 55, 40)}
TAGS = {"category": "monster", "race": "hoko", "creature_type": "fey", "role": "tree spirit",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["tailless dog body", "human face", "ancient camphor tree", "shimenawa rope"],
        "pose": "stepping out from between the buttress roots of its tree"}
INFO = {}


def build():
    return rustmodel.build("hoko", INFO)  # dnd-models/src/models/hoko.rs


def measure_height(m):
    """Top of the camphor tree above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hoko.py",
#  "items": [
#   {"id": "detail:hoko", "name": "Hoko", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 20.0, "preview": "dnd-minis/previews/detail/hoko.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest"],
#     "features": ["ancient camphor tree", "human face", "shimenawa rope", "tailless dog body"],
#     "origin": ["japanese"],
#     "pose": ["stepping out from between the buttress roots of its tree"],
#     "race": ["hoko"],
#     "role": ["tree spirit"]}}
#  ]}
# ///
