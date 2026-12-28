"""Butler (#1732), Medium human on a 25 mm base, a new NPC for the Noble's Manor: carrying a covered tray past something
he has chosen not to see.

Nose in the air, eyes shut, brows up. The tray stands on the fingertips of his left hand with a napkin over the forearm.
His right arm is behind his back, as it should be, and the hand is closed round a heavy candlestick. Tailcoat, wing
collar and bow tie, waistcoat with a watch chain, striped trousers, white gloves, the keys of the house at his waist.
Base: polished marble squares, the corner of a fringed rug with somebody lying under it, the boots sticking out (one
has a hole in its sole), and the snapped candle.

Engraved HP 4 (Commoner), the townsfolk stand-in: SRD 5.1 has no butler.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Butler", "diam": 25.0, "size": "M", "height": 25.5, "color": (92, 92, 104)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "gender": "male", "role": "butler",
        "armor": "none", "weapons": ["candlestick"], "gear": ["domed tray", "keys", "napkin", "candlestick", "watch chain"],
        "features": ["nose in the air", "closed eyes", "side whiskers", "tailcoat", "bow tie", "white gloves",
                     "body under a rug", "marble floor"],
        "pose": "striding past with a covered tray on the fingertips, a candlestick hidden behind the back"}


def build():
    return rustmodel.build("butler")  # dnd-models/src/models/butler.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/butler.py",
#  "items": [
#   {"id": "detail:butler", "name": "Butler", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 25.5, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban"],
#     "features": ["body under a rug", "bow tie", "closed eyes", "marble floor", "nose in the air", "side whiskers", "tailcoat", "white gloves"],
#     "gear": ["candlestick", "domed tray", "keys", "napkin", "watch chain"],
#     "pose": ["striding past with a covered tray on the fingertips, a candlestick hidden behind the back"],
#     "race": ["human"],
#     "role": ["butler"],
#     "weapons": ["candlestick"]}}
#  ]}
# ///
