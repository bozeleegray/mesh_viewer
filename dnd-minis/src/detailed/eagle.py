"""Eagle, Small, 25 mm base: a golden eagle perched on a crag, wings half open, its hooked bill and talons ready.

- Pose: standing on both feet on the crag, wings lifted and mantled, the neck held high and turned, the head sharp and
  alert, the bill open a little.
- Head: feathered crown and cheeks, brow ridge above a fierce eye, hooked bill with a cere and a nostril slot; a ruff of
  lance-shaped feathers round the neck.
- Wings: primaries fingered at the tip, secondaries and two rows of coverts; a short wedge tail behind the rock.
- Base: a crag of rock with loose stones at its foot.

SRD stat block: Eagle, HP 3 (SRD 5.1; the 2024 revision gives 4). Conventions: millimetres, Z up above the base top, it
faces -Y, x > 0 is its left.
"""
from detailkit import rustmodel

META = {"name": "Eagle", "diam": 25.0, "size": "S", "height": 18.0, "color": (120, 90, 60)}
TAGS = {"category": "monster", "race": "eagle", "creature_type": "beast", "role": "beast",
        "weapons": ["beak", "talons"], "gear": [], "armor": "none",
        "features": ["feathered wings", "hooked beak", "neck ruff", "talons", "crag"],
        "pose": "perched on a crag with wings half open"}
INFO = {}


def build():
    return rustmodel.build("eagle", INFO)  # dnd-models/src/models/eagle.rs


def measure_height(m):
    """Top of the raised neck above the base top (wings excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/eagle.py",
#  "items": [
#   {"id": "detail:eagle", "name": "Eagle", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 18.0, "hp": 3, "armor_class": 12, "challenge": 0.0, "stat_block": "Eagle (SRD 5.1)", "engraved": "HP 3",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["slashing"],
#     "environment": ["arctic", "forest", "grassland", "hills", "mountain"],
#     "features": ["crag", "feathered wings", "hooked beak", "neck ruff", "talons"],
#     "pose": ["perched on a crag with wings half open"],
#     "race": ["eagle"],
#     "role": ["beast"],
#     "weapons": ["beak", "talons"]}}
#  ]}
# ///
