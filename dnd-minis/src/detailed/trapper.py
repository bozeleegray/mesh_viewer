"""Trapper (#1789), half-orc, Medium NPC, 25 mm base: she limps home, a hand on the knee and the crossbow over the shoulder.
Her own trap has bitten her snowshoe in two. One hare hangs at her belt; another watches from the stump.

- Pose: bent forward on the hurt left leg, the left hand on its knee, the boot sunk in the snow; the right foot still on its
  snowshoe. The right hand holds the stock of the crossbow, the bow is behind the shoulder. She glares at the hare.
- Clothes: short parka with toggles, fur boots, hood made of the head of a wolf. Tusks, a scar through the right eyebrow.
- Gear: crossbow, a hare and a second trap at the belt.
- Base: deep snow with the prints of snowshoes; the trap, shut on the front half of the left snowshoe, the tail half behind
  her; a stump with a living hare on it.

Townsfolk NPC of the Log Cabin (`village:arctic_log_cabin`); the SRD has no trapper, so the base carries the Scout
stand-in (HP 16).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Trapper", "diam": 25.0, "size": "M", "height": 24.1, "color": (120, 118, 112)}
TAGS = {"category": "npc", "race": "half-orc", "creature_type": "humanoid", "role": "trapper", "armor": "none",
        "weapons": ["light crossbow"], "gear": ["spring trap", "dead hare", "snowshoe", "parka", "fur boots"],
        "features": ["wolf-head hood", "tusks", "scarred brow", "broken snowshoe", "hare on a stump", "snowshoe tracks"],
        "pose": "limping, one hand on the knee, the crossbow over the shoulder"}
INFO = {}


def build():
    return rustmodel.build("trapper", INFO)  # dnd-models/src/models/trapper.rs


def measure_height(m):
    """Top of the headgear above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/trapper.py",
#  "items": [
#   {"id": "detail:trapper", "name": "Trapper", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 24.1, "hp": 16, "armor_class": 13, "challenge": 0.5, "stat_block": "Scout (SRD 5.1)", "engraved": "HP 16 (Scout)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["arctic"],
#     "features": ["broken snowshoe", "hare on a stump", "scarred brow", "snowshoe tracks", "tusks", "wolf-head hood"],
#     "gear": ["dead hare", "fur boots", "parka", "snowshoe", "spring trap"],
#     "pose": ["limping, one hand on the knee, the crossbow over the shoulder"],
#     "race": ["half-orc"],
#     "role": ["trapper"],
#     "weapons": ["light crossbow"]}}
#  ]}
# ///
