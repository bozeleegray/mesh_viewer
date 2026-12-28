"""Intellect Devourer, Tiny, 25 mm base: an aberration of the Underdark, a living brain that walks on four
clawed, beast-like legs. It hunts thinking creatures by the scent of their minds, eats the brain of a stunned
victim and takes its place inside the skull. It has found a good one: a wizard who has dozed off over his
spellbook, cheek on his fist, mouth open. The devourer has climbed the pile of books behind him, lifts the hat off
his bald head by its tip and tests the skull with the claws of the other paw. Only the owl on the desk has noticed.

Brain: two cerebral hemispheres parted by a deep fissure and covered in winding folds of even width, temporal
lobes low on the sides, a finely ridged cerebellum behind. It has no eyes and no face.
Legs: on a pad of sinew under the brain, each with a muscled upper part, a lean lower part with tendons and veins
(resin), a knuckled paw and four hooked claws (three on FDM).
Wizard: closed lids, long brows and moustache, a beard that spreads over the page, a quill slipping out of his hand.

Base (floorboards): a desk with panels and knobs, an open spellbook with lines of writing (resin), a candle, the
owl, a pile of six books, two more with the skull of an earlier host on top, a tub of scrolls, loose sheets.

No SRD stat block, so the base is engraved with the name only. Size (Tiny) and habitat are from the stat block
summary at https://www.aidedd.org/monster/intellect-devourer. Shown larger than true scale, as the other Tiny
figures are, so that it prints and handles.

Conventions: millimetres, Z up, the front faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Intellect Devourer", "diam": 25.0, "size": "S", "height": 22.9, "color": (168, 128, 122)}
TAGS = {"category": "monster", "race": "intellect devourer", "creature_type": "aberration", "role": "body thief",
        "weapons": ["claws"], "gear": [], "armor": "none",
        "features": ["exposed brain", "four clawed legs", "sleeping wizard", "wizard hat", "owl", "pile of books", "desk",
                     "spellbook", "candle", "skull", "scrolls", "wooden floor"],
        "pose": "perched on a pile of books, lifting the hat off a sleeping wizard"}
INFO = {}


def build():
    return rustmodel.build("intellect_devourer", INFO)  # dnd-models/src/models/intellect_devourer.rs


def measure_height(m):
    """Top of the brain above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/intellect_devourer.py",
#  "items": [
#   {"id": "detail:intellect_devourer", "name": "Intellect Devourer", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 22.9, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["caves", "underdark"],
#     "features": ["candle", "desk", "exposed brain", "four clawed legs", "owl", "pile of books", "scrolls", "skull", "sleeping wizard", "spellbook", "wizard hat", "wooden floor"],
#     "pose": ["perched on a pile of books, lifting the hat off a sleeping wizard"],
#     "race": ["intellect devourer"],
#     "role": ["body thief"],
#     "weapons": ["claws"]}}
#  ]}
# ///
