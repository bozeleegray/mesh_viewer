"""Court Herald (#1723), Medium NPC, 25 mm base: a half-elf herald sounding a guest's arrival on the long trumpet.

- Pose: weight on the left leg, head turned and tipped back, cheeks full, the trumpet raised in the left hand, the right
  fist on the hip.
- Dress: a tabard open at the sides, quartered with lilies and towers in relief front and back; hose, soft pointed
  shoes, puffed sleeves with tight cuffs; a soft cap with a long plume over swept-back hair and pointed ears.
- Gear: long trumpet with a swallow-tailed banner, a scroll case on the hip.
- Base: palace paving with inlaid lozenges, a banner pole with a hanging pennant, a rose thrown from the crowd.

No Court Herald in the SRD: hit points of the Noble, the stand-in named in the issue.
Conventions: millimetres, Z up above the base top, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Court Herald", "diam": 25.0, "size": "M", "height": 26.4, "color": (92, 108, 150)}
TAGS = {"category": "npc", "race": "half-elf", "creature_type": "humanoid", "role": "herald",
        "weapons": [], "gear": ["long trumpet", "scroll case"], "armor": "none",
        "features": ["tabard", "heraldry", "feathered cap", "pointed ears", "trumpet banner", "banner pole", "rose"],
        "pose": "sounding a raised trumpet, fist on the hip"}
INFO = {}


def build():
    return rustmodel.build("court_herald", INFO)  # dnd-models/src/models/court_herald.rs


def measure_height(m):
    """Crown of the cap above the base top (the trumpet, plume and pole excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/court_herald.py",
#  "items": [
#   {"id": "detail:court_herald", "name": "Court Herald", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 26.4, "preview": "dnd-minis/previews/detail/court_herald.jpg", "hp": 9, "armor_class": 15, "challenge": 0.125, "stat_block": "Noble (SRD 5.1)", "engraved": "HP 9 (Noble)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["urban"],
#     "features": ["banner pole", "feathered cap", "heraldry", "pointed ears", "rose", "tabard", "trumpet banner"],
#     "gear": ["long trumpet", "scroll case"],
#     "pose": ["sounding a raised trumpet, fist on the hip"],
#     "race": ["half-elf"],
#     "role": ["herald"]}}
#  ]}
# ///
