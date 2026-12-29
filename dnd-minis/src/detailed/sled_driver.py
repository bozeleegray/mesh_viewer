"""Sled Driver (#1702), Medium human on a 25 mm base, a new NPC: he points the way with the stock of his whip, and the
lead dog knows a better one. Only his grip on the harness keeps them on the same snow; the pup on the sled sides with
the dog.

- Driver: leaning away from the pull, hooded fur coat with toggles, frosted beard with icicles, wrapped boots, knife,
  two snowshoes crossed on the back, the lash of the whip caught up in loops.
- Dog: chest low, hind legs stretched, tongue flying, tail curled over the back; collar, girth and traces with a handle
  on top.
- Base: packed snow with runner tracks, the upturned nose of the sled with a corded bundle, cut off at the edge.

He belongs to the Sled Kennel and Shed (`village:arctic_kennel`). Engraved HP 16 (Scout), the stand-in named in the
issue: SRD 5.1 says that scouts "offer their services for a fee" and "serve as guides".

Conventions: millimeters, Z up, the base faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Sled Driver", "diam": 25.0, "size": "M", "height": 23.2, "color": (120, 98, 78)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "sled driver", "armor": "hide",
        "weapons": ["whip", "knife"], "gear": ["harness line", "snowshoes", "fur coat", "hood", "sled"], "features":
        ["lead dog", "pup on the sled", "frosted beard", "wrapped boots", "fur trim", "runner tracks"], "pose":
        "holding back a dog and pointing the way with a whip stock"}
INFO = {}


def build():
    return rustmodel.build("sled_driver", INFO)  # dnd-models/src/models/sled_driver.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sled_driver.py",
#  "items": [
#   {"id": "detail:sled_driver", "name": "Sled Driver", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 23.2, "hp": 16, "armor_class": 13, "challenge": 0.5, "stat_block": "Scout (SRD 5.1)", "engraved": "HP 16 (Scout)",
#    "tags": {
#     "armor": ["hide"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["arctic", "mountain"],
#     "features": ["frosted beard", "fur trim", "lead dog", "pup on the sled", "runner tracks", "wrapped boots"],
#     "gear": ["fur coat", "harness line", "hood", "sled", "snowshoes"],
#     "pose": ["holding back a dog and pointing the way with a whip stock"],
#     "race": ["human"],
#     "role": ["sled driver"],
#     "weapons": ["knife", "whip"]}}
#  ]}
# ///
