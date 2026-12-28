"""Beholder Zombie, Large, 50 mm base: an eye tyrant that died and was not allowed to stay down. It drags itself through
a graveyard a hand's breadth off the ground, listing to one side, belly split, its guts trailing over the graves.

Body: the Beholder's plated sphere (`ChitinBody`, 88 plates), rolled and sagging. Rot has opened it: the flank is torn to
the ribs (`_wound`, `_ribs`), the crown is broken open over the folds of the brain, and the plates round the wounds have
curled up into ragged lips. The central eye is clouded, with no pupil, under a drooping lid; pus runs from it.
The jaw hangs unhinged on one side: strings of sinew cross the torn cheek, the gums are gapped and the teeth broken, and
the tongue hangs to the ground.
Eyestalks: four are still alive, for the four eye rays of the stat block; three droop, dead; three are rotted stumps
with the bone showing.

It rests on the coils of its own gut, heaped over a fallen gravestone. Base (earth): two leaning gravestones, a hand clawing
out of a grave, a skull, bones, fungus and slime.

No SRD stat block, so the base is engraved with the name only. Size, the slow hover and the number of eye rays are from
https://www.aidedd.org/monster/beholder-zombie. The sculpt is an original design.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Beholder Zombie", "diam": 50.0, "size": "L", "height": 27.0, "color": (138, 146, 112)}
TAGS = {"category": "monster", "race": "beholder", "creature_type": "undead", "role": "rotting eye tyrant",
        "weapons": ["bite", "eye rays"], "gear": [], "armor": "none",
        "features": ["clouded central eye", "exposed ribs", "exposed brain", "trailing entrails", "hanging jaw", "dead eyestalks"],
        "pose": "dragging itself over the graves"}
INFO = {}


def build():
    return rustmodel.build("beholder_zombie", INFO)  # dnd-models/src/models/beholder_zombie.rs


def measure_height(m):
    """Top of the body, without the eyestalks, above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/beholder_zombie.py",
#  "items": [
#   {"id": "detail:beholder_zombie", "name": "Beholder Zombie", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 27.0, "preview": "dnd-minis/previews/detail/beholder_zombie.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["shadowfell", "tomb", "underdark", "urban"],
#     "features": ["clouded central eye", "dead eyestalks", "exposed brain", "exposed ribs", "hanging jaw", "trailing entrails"],
#     "pose": ["dragging itself over the graves"],
#     "race": ["beholder"],
#     "role": ["rotting eye tyrant"],
#     "weapons": ["bite", "eye rays"]}}
#  ]}
# ///
