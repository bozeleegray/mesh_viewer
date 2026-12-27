"""Intellect Devourer, Tiny, 25 mm base: an aberration of the Underdark, a living brain that walks on four
clawed, beast-like legs. It hunts thinking creatures by the scent of their minds, eats the brain of a stunned
victim and takes its place inside the skull. Here it stalks over the cave floor and has just come to its last
host: the right forepaw is hooked over the broken rim of an empty skull, the left braced, the haunches bunched
to spring.

Brain: two cerebral hemispheres parted by a deep fissure and covered in winding folds of even width, temporal
lobes low on the sides, a finely ridged cerebellum behind. It has no eyes and no face.
Legs: on a pad of sinew under the brain, each with a muscled upper part, a lean lower part with tendons, a
knuckled paw and four hooked claws (three on FDM).

Base (rocky): the opened skull with the lifted cap of the cranium beside it, stalagmites and stones.

No SRD stat block, so the base is engraved with the name only. Size (Tiny) and habitat are from the stat block
summary at https://www.aidedd.org/monster/intellect-devourer. Shown larger than true scale, as the other Tiny
figures are, so that it prints and handles.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Intellect Devourer", "diam": 25.0, "size": "S", "height": 17.0, "color": (168, 128, 122)}
TAGS = {"category": "monster", "race": "intellect devourer", "creature_type": "aberration", "role": "body thief",
        "weapons": ["claws"], "gear": [], "armor": "none",
        "features": ["exposed brain", "four clawed legs", "opened skull", "stalagmites", "cave base"],
        "pose": "stalking, one forepaw hooked over an opened skull"}
INFO = {}


def build():
    return rustmodel.build("intellect_devourer", INFO)  # dnd-models/src/models/intellect_devourer.rs


def measure_height(m):
    """Top of the brain above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/intellect_devourer.py",
#  "items": [
#   {"id": "detail:intellect_devourer", "name": "Intellect Devourer", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/intellect_devourer.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["caves", "underdark"],
#     "features": ["cave base", "exposed brain", "four clawed legs", "opened skull", "stalagmites"],
#     "pose": ["stalking, one forepaw hooked over an opened skull"],
#     "race": ["intellect devourer"],
#     "role": ["body thief"],
#     "weapons": ["claws"]}}
#  ]}
# ///
