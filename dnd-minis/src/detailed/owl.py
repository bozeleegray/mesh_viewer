"""Owl (#1090), Tiny, 25 mm base: a wizard's horned owl that has just landed on a stack of spell books with the mail.

- Pose: standing on one foot on the books, one wing thrown up for balance, the other folded; the raised foot holds a sealed
  scroll out to the reader; the head is turned and tilted.
- Head: ear tufts, V-shaped brow, two facial discs with radial feathers behind big ringed eyes, hooked bill.
- Plumage: overlapping rows on breast and back, coverts and flight feathers on both wings, feathered legs, short tail.
- Base: floorboards, three books with raised bands, corner irons and a bookmark, a candle that has run, an inkpot with a
  quill, a loose page, and a mouse keeping very still.

SRD stat block: Owl, HP 1 (5.1 and 5.2). Conventions: millimetres, Z up above the base top, it faces -Y, x > 0 is its left.
"""
from detailkit import rustmodel

META = {"name": "Owl", "diam": 25.0, "size": "S", "height": 18.5, "color": (164, 132, 98)}
TAGS = {"category": "monster", "race": "owl", "creature_type": "beast", "role": "familiar",
        "weapons": ["talons"], "gear": ["scroll", "spell books", "candle", "inkpot", "quill"], "armor": "none",
        "features": ["feathered wings", "ear tufts", "facial discs", "big eyes", "hooked beak", "talons", "mouse", "wax seal"],
        "pose": "landing on a stack of spell books on one foot, one wing raised, a sealed scroll held out in the other foot"}
INFO = {}


def build():
    return rustmodel.build("owl", INFO)  # dnd-models/src/models/owl.rs


def measure_height(m):
    """Crown of the head above the base top (ear tufts and wing excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/owl.py",
#  "items": [
#   {"id": "detail:owl", "name": "Owl", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 18.5, "preview": "dnd-minis/previews/detail/owl.jpg", "hp": 1, "armor_class": 11, "challenge": 0.0, "stat_block": "Owl (SRD 5.1)", "engraved": "HP 1",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["slashing"],
#     "environment": ["arctic", "forest", "jungle"],
#     "features": ["big eyes", "ear tufts", "facial discs", "feathered wings", "hooked beak", "mouse", "talons", "wax seal"],
#     "gear": ["candle", "inkpot", "quill", "scroll", "spell books"],
#     "pose": ["landing on a stack of spell books on one foot, one wing raised, a sealed scroll held out in the other foot"],
#     "race": ["owl"],
#     "role": ["familiar"],
#     "weapons": ["talons"]}}
#  ]}
# ///
