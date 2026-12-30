"""Tough Boss (#1081), Medium, 25 mm base: time is up.

She holds the hourglass where the debtor can see it, all the sand at the bottom. The warhammer has already come down once, next to
somebody's foot, as a courtesy.

A tall hat that has been sat on, a scar, a plait over the shoulder, a fur collar on a long coat, a breastplate with a raised fist, a
ring of keys to doors that are now hers, a heavy crossbow on the back; cobbles broken under the hammer.

Hit points 82, armor class 16 and challenge 4 from SRD 5.2. Warhammer and heavy crossbow are the gear in the stat block; the scene
is an original design.
Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Tough Boss", "diam": 25.0, "size": "M", "height": 29.1, "color": (108, 52, 48)}
TAGS = {"category": "npc",
        "race": "human",
        "creature_type": "humanoid",
        "role": "crime boss",
        "weapons": ["warhammer", "heavy crossbow"],
        "gear": ["breastplate", "hourglass", "tall hat", "long coat", "fur collar", "keys", "boots"],
        "armor": "plate",
        "features": ["plait", "scar", "broken cobblestones", "smile"],
        "pose": "hourglass held up, the other hand on a warhammer standing on its head"}
INFO = {}


def build():
    return rustmodel.build("tough_boss", INFO)  # dnd-models/src/models/tough_boss.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tough_boss.py",
#  "items": [
#   {"id": "detail:tough_boss", "name": "Tough Boss", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 29.1, "hp": 82, "armor_class": 16, "challenge": 4.0, "stat_block": "Tough Boss (SRD 5.2)", "engraved": "HP 82",
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["urban"],
#     "features": ["broken cobblestones", "plait", "scar", "smile"],
#     "gear": ["boots", "breastplate", "fur collar", "hourglass", "keys", "long coat", "tall hat"],
#     "pose": ["hourglass held up, the other hand on a warhammer standing on its head"],
#     "race": ["human"],
#     "role": ["crime boss"],
#     "weapons": ["heavy crossbow", "warhammer"]}}
#  ]}
# ///
