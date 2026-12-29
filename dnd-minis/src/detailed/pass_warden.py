"""Pass Warden (#1778), Medium goliath on a 25 mm base, a new NPC: nobody passes without papers, and the notice says so.
A kid of the mountain goats is just eating the part with the seal.

- Warden: halberd grounded at the right side, the left arm stretched out with the palm open; bear mantle over mail,
  tabard, scars of frost and claws, one braid from the crown; pouch for the seals, horn.
- Goat kid: on its hind legs against the post, a strip of the notice in its mouth.
- Base: slabs and the threshold of the gate under blown snow, the foot of the iron portcullis with icicles, the post
  with the bitten notice.

She belongs to the Pass Gatehouse (`village:mtn_gatehouse`). Engraved HP 11 (Guard), the stand-in named in the issue:
SRD 5.1 says that guards "include members of a city watch, sentries in a citadel or fortified town".

Conventions: millimeters, Z up, the base faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Pass Warden", "diam": 25.0, "size": "M", "height": 25.8, "color": (122, 130, 142)}
TAGS = {"category": "npc", "race": "goliath", "creature_type": "humanoid", "role": "guard", "armor": "mail",
        "weapons": ["halberd"], "gear": ["fur mantle", "seal pouch", "horn", "bracers"], "features": ["portcullis",
        "snow", "notice board", "goat kid", "scars", "braid"], "pose":
        "halberd grounded, holding out an open palm for papers"}
INFO = {}


def build():
    return rustmodel.build("pass_warden", INFO)  # dnd-models/src/models/pass_warden.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/pass_warden.py",
#  "items": [
#   {"id": "detail:pass_warden", "name": "Pass Warden", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 25.8, "hp": 11, "armor_class": 16, "challenge": 0.125, "stat_block": "Guard (SRD 5.1)", "engraved": "HP 11 (Guard)",
#    "tags": {
#     "armor": ["mail"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["mountain"],
#     "features": ["braid", "goat kid", "notice board", "portcullis", "scars", "snow"],
#     "gear": ["bracers", "fur mantle", "horn", "seal pouch"],
#     "pose": ["halberd grounded, holding out an open palm for papers"],
#     "race": ["goliath"],
#     "role": ["guard"],
#     "weapons": ["halberd"]}}
#  ]}
# ///
