"""Vulture (#1090), Medium, 25 mm base: a big carrion bird on a rock, wings half open, robbing a dead adventurer.

- Pose: hunched on both feet, wings lifted and mantled, the bare neck looped down over the edge of the rock; an amulet on
  its chain hangs from the beak, just pulled off the skeleton below.
- Head: bald and wrinkled, heavy hooked bill, nostril slot, brow ridge; a ruff of lance-shaped feathers round the neck.
- Wings: primaries fingered at the tip, secondaries and two rows of coverts; a short wedge tail behind the rock.
- Base: sand with a skull, ribs standing out of it, a sword and a few stones.

SRD stat block: Vulture, HP 5 (5.1 and 5.2). Conventions: millimetres, Z up above the base top, it faces -Y, x > 0 is its left.
"""
from detailkit import rustmodel

META = {"name": "Vulture", "diam": 25.0, "size": "M", "height": 19.0, "color": (132, 116, 100)}
TAGS = {"category": "monster", "race": "vulture", "creature_type": "beast", "role": "beast",
        "weapons": ["beak"], "gear": [], "armor": "none",
        "features": ["feathered wings", "bald head", "hooked beak", "neck ruff", "talons", "stolen amulet", "skull", "ribs", "sword", "boulder"],
        "pose": "hunched on a rock with wings half open, an amulet in its beak"}
INFO = {}


def build():
    return rustmodel.build("vulture", INFO)  # dnd-models/src/models/vulture.rs


def measure_height(m):
    """Top of the bent neck above the base top (wings excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/vulture.py",
#  "items": [
#   {"id": "detail:vulture", "name": "Vulture", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/vulture.jpg", "hp": 5, "armor_class": 10, "challenge": 0.0, "stat_block": "Vulture (SRD 5.1)", "engraved": "HP 5",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["desert", "grassland", "hills"],
#     "features": ["bald head", "boulder", "feathered wings", "hooked beak", "neck ruff", "ribs", "skull", "stolen amulet", "sword", "talons"],
#     "pose": ["hunched on a rock with wings half open, an amulet in its beak"],
#     "race": ["vulture"],
#     "role": ["beast"],
#     "weapons": ["beak"]}}
#  ]}
# ///
