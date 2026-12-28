"""Myconid Sovereign, Large, 50 mm base (#1068): the towering elder of a mushroom circle, wading out of the dark with
a puffball smoking spores in its raised right hand and a root staff in its left, two sprouts at its feet.

- Cap: a broad, wavy, inrolled cap thrown back off the face, hollow beneath with radial gills (the Shrieker's cap
  functions, scaled), torn scabs over the crown and a ring of young pointed caps growing on it as a crown.
- Body: one swollen stalk split into two trunk legs, with sinuous fibres running down it; root toes grip the rock. A
  torn veil hangs as a mantle round the neck and a second as a skirt round the hips; bracket fungi shelve the shoulders.
- Face: two deep-set eyes under heavy folds of flesh, a slack crease of a mouth, no nose.
- Arms: long, with knotted elbows, three thick fingers and a thumb. The spores rise as a curling plume.
- Staff: a twisted root with brackets, its crook hung with a bell-cap lantern.
- Base (cave rock): two sprouts looking up, a cluster of toadstools and puffballs, an adventurer's skull.

FDM: fewer, thicker gills, thicker veils, fingers and plume.

No SRD stat block, so no hit points are engraved; original sculpt.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Myconid Sovereign", "diam": 50.0, "size": "L", "height": 50.0, "color": (186, 160, 172)}
TAGS = {"category": "monster", "race": "myconid", "creature_type": "plant", "role": "circle leader",
        "weapons": ["staff"], "gear": ["puffball", "bell-cap lantern"], "armor": "none",
        "features": ["fungus", "mushroom cap", "gills", "crown of young caps", "torn veil", "bracket fungi", "spore plume",
                     "two sprouts", "toadstools", "skull"],
        "pose": "striding, puffball raised in the right hand, staff in the left"}
INFO = {}


def build():
    return rustmodel.build("myconid_sovereign", INFO)  # dnd-models/src/models/myconid_sovereign.rs


def measure_height(m):
    """Top of the crown above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/myconid_sovereign.py",
#  "items": [
#   {"id": "detail:myconid_sovereign", "name": "Myconid Sovereign", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "environment": ["caves", "underdark"],
#     "features": ["bracket fungi", "crown of young caps", "fungus", "gills", "mushroom cap", "skull", "spore plume", "toadstools", "torn veil", "two sprouts"],
#     "gear": ["bell-cap lantern", "puffball"],
#     "pose": ["striding, puffball raised in the right hand, staff in the left"],
#     "race": ["myconid"],
#     "role": ["circle leader"],
#     "theme": ["mushroom"],
#     "weapons": ["staff"]}}
#  ]}
# ///
