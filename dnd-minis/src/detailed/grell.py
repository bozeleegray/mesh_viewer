"""Grell, Medium, 25 mm base: a floating brain with a beak has dropped out of the dark on a halfling torchbearer. It
lifts them off the cave floor, limp with its poison, and opens its beak over their head.

Body: two cerebral hemispheres, each with a temporal lobe, parted by a deep fissure and covered in winding round folds;
a ridged cerebellum behind. The beak grows out of folds of skin: a long hooked upper half with growth lines (resin) and
nostrils over a shorter lower one, the tongue between.
Tentacles: ten, in a ring under the brain, folded on their inner side (resin). One is wound twice round the halfling's
chest and arm, one round the wrist; two are spread to strike and one lifts behind, with two rows of barbs and a claw at
the end; two wind down the stalagmite that carries the print; three reach the floor.
Halfling: head fallen on the shoulder, mouth open, curls, pointed ears, hooded cloak, belt with purse, breeches, bare
hairy feet with the toes down.

Base (rocky): the torch, still burning, the halfling's short sword, three stalagmites, a skull, two bones, stones.

No SRD stat block, so the base is engraved with the name only. Size, the ten tentacles, the beak, the paralyzing poison
and the hover are from the stat block summary at https://www.aidedd.org/monster/grell.

Conventions: millimetres, Z up, the beak faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Grell", "diam": 25.0, "size": "M", "height": 28.9, "color": (148, 150, 112)}
TAGS = {"category": "monster", "race": "grell", "creature_type": "aberration", "role": "ambusher",
        "weapons": ["beak", "tentacles"], "gear": ["torch", "sword", "cloak"], "armor": "none",
        "features": ["exposed brain", "hooked beak", "ten tentacles", "barbs", "halfling victim", "skull", "stalagmite",
                     "cave base"],
        "pose": "hovering, lifting its prey"}
INFO = {}


def build():
    return rustmodel.build("grell", INFO)  # dnd-models/src/models/grell.rs


def measure_height(m):
    """Top of the brain above the base top."""
    return INFO["height"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/grell.py",
#  "items": [
#   {"id": "detail:grell", "name": "Grell", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 28.9, "preview": "dnd-minis/previews/detail/grell.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["aberration"],
#     "environment": ["caves", "underdark"],
#     "features": ["barbs", "cave base", "exposed brain", "halfling victim", "hooked beak", "skull", "stalagmite", "ten tentacles"],
#     "gear": ["cloak", "sword", "torch"],
#     "pose": ["hovering, lifting its prey"],
#     "race": ["grell"],
#     "role": ["ambusher"],
#     "weapons": ["beak", "tentacles"]}}
#  ]}
# ///
