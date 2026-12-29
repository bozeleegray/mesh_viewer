"""Camel Driver (#1695), Medium human on a 25 mm base, a new NPC: he hangs on the halter with all his weight. The camel
does not get up: it has the other end of his turban between its teeth and is hauling too.

- Driver: both heels dug in, leaning back; turban coming undone, face veil pulled down round the neck, striped
  sleeveless coat over a long tunic, sash with a curved knife, waterskin on a strap; the driving stick in the left hand.
- Camel: couched, cut off at the edge of the base behind the breast; heavy lids, shaggy throat, folded forelegs, halter
  with tassels.
- Base: sand in wind ripples, thrown up under his heels, a saddlebag with a rolled blanket.

He belongs to the Camel Stable (`village:desert_camel_corral`). Engraved HP 16 (Scout), the stand-in named in the issue:
SRD 5.1 says that scouts "offer their services for a fee" and "serve as guides".

Conventions: millimeters, Z up, the base faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Camel Driver", "diam": 25.0, "size": "M", "height": 22.7, "color": (196, 160, 104)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "camel driver", "armor": "none",
        "weapons": ["dagger"], "gear": ["halter rope", "driving stick", "waterskin", "saddlebag", "turban", "robe",
        "sash"], "features": ["camel", "unwound turban", "curved knife", "face veil", "short beard", "wind ripples"],
        "pose": "leaning back on a halter rope"}
INFO = {}


def build():
    return rustmodel.build("camel_driver", INFO)  # dnd-models/src/models/camel_driver.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/camel_driver.py",
#  "items": [
#   {"id": "detail:camel_driver", "name": "Camel Driver", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 22.7, "hp": 16, "armor_class": 13, "challenge": 0.5, "stat_block": "Scout (SRD 5.1)", "engraved": "HP 16 (Scout)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["desert"],
#     "features": ["camel", "curved knife", "face veil", "short beard", "unwound turban", "wind ripples"],
#     "gear": ["driving stick", "halter rope", "robe", "saddlebag", "sash", "turban", "waterskin"],
#     "pose": ["leaning back on a halter rope"],
#     "race": ["human"],
#     "role": ["camel driver"],
#     "weapons": ["dagger"]}}
#  ]}
# ///
