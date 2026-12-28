"""Mayor (#46), Medium, 25 mm base: a pompous village mayor standing chest-out and leaning back, his left fist
planted on his hip and a sealed proclamation scroll raised in his right hand.

Head: a fleshy face with full cheeks, a double chin, raised brows, a big nose and a waxed moustache whose
tips curl up into spirals; short hair at the sides under a soft cap (a puffed crown, a rolled band, a
jewelled brooch) with a long plume sweeping back from it (quill and vane with barb grooves). Body: a
round belly under an embroidered waistcoat (scrollwork panels, a row of buttons, pocket flaps); a
knee-length coat open at the front, with a deep fur collar, fur facings down both front edges, fur at the
hem and fur cuffs on wide sleeves, all with directional fur clumps; a belt with a buckle low under the
belly and a purse hanging from it. Chain of office: alternating links laid over the collar and down the
chest to a large medallion (beaded rim, tower emblem). Hose and buckled shoes. Scroll: a rolled sheet
with the end edge showing, a ribbon and a hanging wax seal. Flagstone base.

Realism pass: a naturalistic, aged head (open eyes under lids, crow's feet, nasolabial folds, ears,
short hair under the cap) keeps the fleshy cheeks, double chin and curled moustache, with a bulbous
nose tip, two forehead lines under the raised brows and a crease between the jowls and the cheeks.
Hose over modelled legs (kneecaps, calves, slim ankles) with garters tied below the knee in a bow;
the coat has flapped hip pockets with three buttons each, a seam up the back, two waist buttons over
a centre-back vent and two buttons on each cuff. Base: an inkwell with a quill standing in it and two
coins. FDM keeps the earlier head and an unvented coat, and drops the cuff buttons, the back seam and
the face's extra cuts, which fall below 1 mm.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Mayor", "diam": 25.0, "size": "M", "height": 31.0, "color": (140, 120, 110)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "mayor",
        "weapons": [], "gear": ["scroll", "purse", "chain of office", "belt", "inkwell", "quill"], "armor": "none",
        "features": ["cap", "short hair", "moustache", "coat", "fur", "plump", "garters", "wrinkles"], "pose": "standing"}
INFO = {}


def build():
    return rustmodel.build("mayor", INFO)  # dnd-models/src/models/mayor.rs


def measure_height(m):
    """Crown of the skull above the base top (the cap and plume rise above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mayor.py",
#  "items": [
#   {"id": "detail:mayor", "name": "Mayor", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/mayor.jpg", "hp": 9, "armor_class": 15, "challenge": 0.125, "stat_block": "Noble (SRD 5.1)", "engraved": "HP 9 (Noble)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["urban"],
#     "features": ["cap", "coat", "fur", "garters", "moustache", "plump", "short hair", "wrinkles"],
#     "gear": ["belt", "chain of office", "inkwell", "purse", "quill", "scroll"],
#     "pose": ["standing"],
#     "race": ["human"],
#     "role": ["mayor"]}}
#  ]}
# ///
