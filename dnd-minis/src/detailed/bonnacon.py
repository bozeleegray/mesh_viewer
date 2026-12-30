"""Bonnacon (#2596), Large, 50 mm base: the beast of the medieval bestiaries (after Pliny's bonasus), a bull with a horse's mane
and horns curled back on themselves. The horns are no use to it, so it defends itself from behind.

- Beast: a humped bull on cloven hooves, a mane falling to both sides, a forelock, inward-curling horns, half-shut eyes and one
  corner of the mouth turned up. Its tail is hoisted out of the way.
- The blast: a growing cloud with licks of flame from under the tail, a drip and a puddle below it.
- Hunter: on one knee behind a splattered round shield, peering round it in a kettle helmet, one eye screwed shut, pinching
  their nose.
- A skunk sits watching with its tail up, to learn how it is done.
- Base: tussocky grass, the hunter's dropped spear, stones, toadstools.

FDM: thicker horns, legs, flames and tips, fewer locks of mane.

Creature of legend (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Bonnacon", "diam": 50.0, "size": "L", "height": 21.4, "color": (128, 90, 58)}
TAGS = {"category": "monster", "race": "bonnacon", "creature_type": "monstrosity", "role": "rear-guard skirmisher", "armor": "none",
        "weapons": ["burning dung", "hooves"], "gear": ["round shield", "kettle helmet", "spear"],
        "features": ["curled horns", "horse mane", "bull body", "cloven hooves", "fiery blast", "hunter", "skunk"],
        "pose": "looking smugly at the viewer while its blast breaks on a hunter's shield"}
INFO = {}


def build():
    return rustmodel.build("bonnacon", INFO)  # dnd-models/src/models/bonnacon.rs


def measure_height(m):
    """Top of the horns above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bonnacon.py",
#  "items": [
#   {"id": "detail:bonnacon", "name": "Bonnacon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 21.4, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest", "grassland", "hills"],
#     "features": ["bull body", "cloven hooves", "curled horns", "fiery blast", "horse mane", "hunter", "skunk"],
#     "gear": ["kettle helmet", "round shield", "spear"],
#     "origin": ["greek", "roman"],
#     "pose": ["looking smugly at the viewer while its blast breaks on a hunter's shield"],
#     "race": ["bonnacon"],
#     "role": ["rear-guard skirmisher"],
#     "weapons": ["burning dung", "hooves"]}}
#  ]}
# ///
