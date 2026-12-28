"""Signal Watcher (#1792), Medium NPC, 25 mm base: she hugs her spear, stamps one foot over the brazier and keeps her eyes on
the horizon. Her scarf has frozen stiff in the wind, and a snow bunting uses it as a perch.

- Pose: standing on the right foot, the left one raised, both arms wrapped round the spear with each mitten on the other
  arm; the spear leans past her head on the left. Her head is turned to her right, over the parapet.
- Clothes: three layers, each hem edged with fur (parka, short coat, mantle), the hood up; a scarf wound three times over
  mouth and neck, its end stiff as a board with waves, fringe and icicles; fur boots.
- Gear: spyglass through the belt on her left, signal horn on a cord on her right.
- Base: stamped snow, a parapet of ice blocks in two courses with snow and icicles, a brazier with flames.

Townsfolk NPC of the Ice and Stone Watchtower (`village:arctic_watchtower`); the SRD has no signal watcher, so the base carries the
Guard stand-in (HP 11).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Signal Watcher", "diam": 25.0, "size": "M", "height": 25.1, "color": (128, 138, 154)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "lookout", "armor": "none",
        "weapons": ["spear"], "gear": ["spyglass", "signal horn", "scarf", "fur mantle", "mittens", "fur boots"],
        "features": ["frozen scarf", "snow bunting on the scarf", "icicles", "ice-block parapet", "brazier", "hood", "fur trim"],
        "pose": "stamping one foot for warmth with both arms wrapped round her spear"}
INFO = {}


def build():
    return rustmodel.build("signal_watcher", INFO)  # dnd-models/src/models/signal_watcher.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/signal_watcher.py",
#  "items": [
#   {"id": "detail:signal_watcher", "name": "Signal Watcher", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 25.1, "hp": 11, "armor_class": 16, "challenge": 0.125, "stat_block": "Guard (SRD 5.1)", "engraved": "HP 11 (Guard)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["arctic"],
#     "features": ["brazier", "frozen scarf", "fur trim", "hood", "ice-block parapet", "icicles", "snow bunting on the scarf"],
#     "gear": ["fur boots", "fur mantle", "mittens", "scarf", "signal horn", "spyglass"],
#     "pose": ["stamping one foot for warmth with both arms wrapped round her spear"],
#     "race": ["human"],
#     "role": ["lookout"],
#     "weapons": ["spear"]}}
#  ]}
# ///
