"""Myconid Sprout (#1068), Small, 25 mm base: the gardener's child has a bed of its own. It has planted an adventurer's boot and
waters it from a borrowed tankard, hoping for an adventurer; so far a toadstool has come up through the toe.

- Sprout: pot belly and stub legs with root toes, big eyes on the boot, brows up, the tongue out in the corner of the mouth;
  a bell cap too big for it, pushed back, with scabs and deep gills; the torn skin of the egg it hatched from round its hips.
- Arms: the left hand on the side of the tankard, the right one under it, three fingers and a thumb each.
- Bed: the boot with its burst toe, a spoon and a skeleton's hand, each in its own hill of soil. The other boot lies behind.
- Ground: cave rock, toadstools and puffballs.

Bell cap and fingers are shared with the Myconid Adult (`dnd-models/src/kits/fungi.rs`).

There is no SRD stat block. The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Myconid Sprout", "diam": 25.0, "size": "S", "height": 20.0, "color": (178, 160, 142)}
TAGS = {"category": "monster", "race": "myconid", "creature_type": "plant", "role": "gardener's apprentice",
        "weapons": [], "gear": ["tankard"], "armor": "none",
        "features": ["fungus", "mushroom cap", "gills", "bracket fungi", "planted boot", "planted spoon", "skeletal hand",
                     "toadstools"],
        "pose": "watering a planted boot from a tankard held in both hands, tongue out"}
INFO = {}


def build():
    return rustmodel.build("myconid_sprout", INFO)  # dnd-models/src/models/myconid_sprout.rs


def measure_height(m):
    """Top of the cap above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/myconid_sprout.py",
#  "items": [
#   {"id": "detail:myconid_sprout", "name": "Myconid Sprout", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 20.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "environment": ["caves", "underdark"],
#     "features": ["bracket fungi", "fungus", "gills", "mushroom cap", "planted boot", "planted spoon", "skeletal hand", "toadstools"],
#     "gear": ["tankard"],
#     "pose": ["watering a planted boot from a tankard held in both hands, tongue out"],
#     "race": ["myconid"],
#     "role": ["gardener's apprentice"],
#     "theme": ["mushroom"]}}
#  ]}
# ///
