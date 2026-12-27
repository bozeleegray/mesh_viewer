"""Umber Hulk, Large, 50 mm base: a burrowing horror of the Underdark, part ape and part beetle, with four eyes whose
gaze scrambles the mind.

It has just broken through into a mine: it wades out of the rubble with the right claws raised, the left claws raking
low, and the mandibles spread wide.

Head: broad and flat, sunk between the shoulders, with plates swept back over the neck; a pair of great faceted eyes at
the sides and a pair of small lidded ones between them; a gaping maw with teeth in both jaws, two mouth feelers and
two serrated, hooked mandibles.
Body: a domed shell of overlapping plates over the back, chest plates and a banded belly (`_Plates`, an ellipsoid
whose surface steps at each plate edge). Limbs: huge plated arms with three digging claws and a thumb claw, and short
thick legs with three-toed feet.

Base (rocky): heaps of burst rock, an ore vein of crystals, and what the miners dropped: a pickaxe with its haft
snapped, a helmet and a lantern.

No SRD stat block, so the base is engraved with the name only. Size (Large) and habitat (Underdark) are from the
stat block summary at https://www.aidedd.org/monster/umber-hulk; the pose and the scene are original.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Umber Hulk", "diam": 50.0, "size": "L", "height": 38.0, "color": (128, 106, 84)}
TAGS = {"category": "monster", "race": "umber hulk", "creature_type": "monstrosity", "role": "burrower",
        "weapons": ["claws", "mandibles", "gaze"], "gear": [], "armor": "none",
        "features": ["four eyes", "hooked mandibles", "domed shell", "digging claws", "plated limbs", "mouth feelers"],
        "pose": "wading out of burst rock, right claws raised, left claws raking low"}
INFO = {}


def build():
    return rustmodel.build("umber_hulk", INFO)  # dnd-models/src/models/umber_hulk.rs


def measure_height(m):
    """Top of the head plates, without the raised claws, above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/umber_hulk.py",
#  "items": [
#   {"id": "detail:umber_hulk", "name": "Umber Hulk", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 38.0, "preview": "dnd-minis/previews/detail/umber_hulk.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["caves", "underdark"],
#     "features": ["digging claws", "domed shell", "four eyes", "hooked mandibles", "mouth feelers", "plated limbs"],
#     "pose": ["wading out of burst rock, right claws raised, left claws raking low"],
#     "race": ["umber hulk"],
#     "role": ["burrower"],
#     "weapons": ["claws", "gaze", "mandibles"]}}
#  ]}
# ///
