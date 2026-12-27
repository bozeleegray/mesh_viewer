"""Plague Zombie, Medium, 25 mm base: a victim of the pestilence thrown on the dead-cart too late or too early, bloated
with it, walking the street and ringing the corpse-collector's own bell.

Second detail pass, sculpted from scratch:
- Pose: a lurching step with one foot dragged behind, bell swung up beside the head, the other hand clawing at the viewer.
- Body: taut, sagging belly with a rent and a loop of gut, ribs bared in the right flank, blotched skin.
- Buboes: clusters of different sizes at the neck, armpits, groin and belly, some burst into craters that weep.
- Head: lolling to one side; one socket empty, one eye bulging, no nose, the cheek rotted off the teeth, the jaw hanging;
  the band that tied the jaw shut for burial has slipped and trails from the crown.
- Winding sheet: torn panels of unequal length off a rope at the hips, a band over the shoulder, a train on the ground.
- Base: a cobbled street with a wheel off the dead-cart, a house door with the plague cross, a trodden beak mask, two rats.
In FDM the fingers, teeth, spokes and rags are thicker and fewer, and the weeping runs and veins are left out.

Generic undead (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
from detailkit import rustmodel

META = {"name": "Plague Zombie", "diam": 25.0, "size": "M", "height": 23.2, "color": (132, 136, 104)}
TAGS = {"category": "monster", "race": "zombie", "creature_type": "undead", "role": "brute",
        "weapons": ["slam"], "gear": ["burial wrap", "plague bell"], "armor": "none",
        "features": ["bloated", "buboes", "sores", "slack jaw", "exposed ribs"],
        "pose": "lurching forward, ringing a plague bell and reaching"}
INFO = {}


def build():
    return rustmodel.build("plague_zombie", INFO)  # dnd-models/src/models/plague_zombie.rs


def measure_height(m):
    """Crown of the head above the base top (raised bell excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/plague_zombie.py",
#  "items": [
#   {"id": "detail:plague_zombie", "name": "Plague Zombie", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 23.2, "hp_note": "Undead", "engraved": "Undead",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban"],
#     "features": ["bloated", "buboes", "exposed ribs", "slack jaw", "sores"],
#     "gear": ["burial wrap", "plague bell"],
#     "pose": ["lurching forward, ringing a plague bell and reaching"],
#     "race": ["zombie"],
#     "role": ["brute"],
#     "weapons": ["slam"]}}
#  ]}
# ///
