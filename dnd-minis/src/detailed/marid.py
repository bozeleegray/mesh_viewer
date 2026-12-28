"""Marid, Large, 50 mm base: a proud genie of the elemental plane of water, standing in a twisting waterspout
in front of a great breaking wave, the right fist planting a trident and the left palm holding up a globe of water.

Body on the human kit (the Djinni's frame, scale 1.75), bare-chested. Below the waist: overlapping fish scales over
the hips, then a fluted waterspout (`elemental.Vortex`) flaring into the sea, with spray. Behind: a wave
(`elemental.CurlSheet`) that rises from the back of the base and curls toward the shoulders, with flow lines and foam
claws along its lip. Head: heavy brows, a spined fin crest from brow to nape, fin ears, a coral circlet with a pearl,
a beard of curling water locks and long barbels. Fins on the forearms, a necklace of pearls with a scallop shell.

Base: a ringed sea surface with a wrecked ship's wheel, two starfish and a half-drowned chest.

No SRD stat block, so the base is engraved with the name only.

Conventions: millimetres, Z up, the marid faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Marid", "diam": 50.0, "size": "L", "height": 46.0, "color": (78, 128, 150)}
TAGS = {"category": "monster", "race": "marid", "creature_type": "elemental", "role": "noble",
        "weapons": ["trident", "water globe"], "gear": ["trident", "circlet", "pearl necklace", "ship's wheel", "chest"],
        "armor": "none", "features": ["waterspout tail", "breaking wave", "head fin", "fin ears", "scales", "beard"],
        "pose": "trident planted, holding up a globe of water"}
INFO = {}


def build():
    return rustmodel.build("marid", INFO)  # dnd-models/src/models/marid.rs


def measure_height(m):
    """Top of the skull, without the fin, circlet or trident, above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/marid.py",
#  "items": [
#   {"id": "detail:marid", "name": "Marid", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 46.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "environment": ["coast", "plane-of-water", "water"],
#     "features": ["beard", "breaking wave", "fin ears", "head fin", "scales", "waterspout tail"],
#     "gear": ["chest", "circlet", "pearl necklace", "ship's wheel", "trident"],
#     "pose": ["trident planted, holding up a globe of water"],
#     "race": ["marid"],
#     "role": ["noble"],
#     "weapons": ["trident", "water globe"]}}
#  ]}
# ///
