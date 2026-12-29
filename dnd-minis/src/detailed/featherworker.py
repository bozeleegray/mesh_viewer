"""Featherworker (#1706), human, Medium NPC, 25 mm base: she holds up the finished headdress, and the parrot on the shield
stand pulls a plume out of it. The parrot has one tail feather left and two stubs: it is taking back its own.

- Pose: both hands carry the band of the headdress from below at head height, off to her left; she looks past it at the
  thief, one eyebrow raised.
- Headdress: band with bosses and a carved medallion, a row of short feathers, a fan of tall plumes with eyes, and a gap where
  the stolen plume was; its quill still sits in the band.
- Clothes: wrapped skirt with a stepped border, sash, bodice, short cape with two rows of feathers, bead collar, ear spools,
  arm bands, sandals. The bone needle is stuck through her bun, the thread still in its eye.
- Base: paving with a border of carved signs, a tray of sorted feathers, a glue pot with its brush, the stand with the round
  feather shield, fallen feathers.

Townsfolk NPC of the Featherworker's Workshop (`village:jungle_feather_worker`); the SRD has no featherworker, so the base
carries the Commoner stand-in (HP 4).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Featherworker", "diam": 25.0, "size": "M", "height": 22.1, "color": (58, 140, 112)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "featherworker", "armor": "none",
        "weapons": [], "gear": ["feather headdress", "bone needle", "glue pot", "feather tray", "feather shield"],
        "features": ["parrot", "feather cape", "ear spools", "bead collar", "carved border"],
        "pose": "holding up a headdress while a parrot pulls a plume from it"}
INFO = {}


def build():
    return rustmodel.build("featherworker", INFO)  # dnd-models/src/models/featherworker.rs


def measure_height(m):
    """Top of the head above the base top; the headdress and the parrot are higher."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/featherworker.py",
#  "items": [
#   {"id": "detail:featherworker", "name": "Featherworker", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 22.1, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["jungle", "urban"],
#     "features": ["bead collar", "carved border", "ear spools", "feather cape", "parrot"],
#     "gear": ["bone needle", "feather headdress", "feather shield", "feather tray", "glue pot"],
#     "pose": ["holding up a headdress while a parrot pulls a plume from it"],
#     "race": ["human"],
#     "role": ["featherworker"]}}
#  ]}
# ///
