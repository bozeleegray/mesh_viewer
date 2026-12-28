"""Spider Priestess (#1833), drow, Medium NPC, 25 mm base: she lets the temple's spider walk from hand to hand over her head.
Its young have just hatched; they climb the web of her skirt, and the first of them stands on her veil and reaches for its
mother.

- Pose: both arms raised, the right hand higher, palms up; head laid back to watch, a small smile. Four of the spider's legs
  stand on the hand ahead, four on the hand behind; its thread is still fast to her right wrist.
- Clothes: a halter gown whose skirt has eight ribs with web between them, a girdle, a spider of silver on the breast, a
  sheathed ritual dagger at the left hip, armlets, bracelets, and a veil of web down her back to the floor.
- Base: stone floor with a web let into it, a candle stand on eight jointed legs, three egg sacs, one of them open, and a rat
  wrapped in silk.

Townsfolk NPC of the Spider Temple (`village:ud_spider_temple`); the SRD has no spider priestess, so the base carries the
Priest stand-in (HP 27).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Spider Priestess", "diam": 25.0, "size": "M", "height": 22.5, "color": (118, 96, 140)}
TAGS = {"category": "npc", "race": "drow", "creature_type": "humanoid", "role": "priest", "armor": "none",
        "weapons": ["dagger"], "gear": ["spider pendant", "ritual dagger", "candle stand", "armlets", "girdle"],
        "features": ["large spider", "veil of web", "web skirt", "spiderlings", "egg sacs", "wrapped rat", "pointed ears",
                     "bare arms", "web inlay"],
        "pose": "letting a spider walk from hand to hand over her head"}
INFO = {}


def build():
    return rustmodel.build("spider_priestess", INFO)  # dnd-models/src/models/spider_priestess.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/spider_priestess.py",
#  "items": [
#   {"id": "detail:spider_priestess", "name": "Spider Priestess", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 22.5, "hp": 27, "armor_class": 13, "challenge": 2.0, "stat_block": "Priest (SRD 5.1)", "engraved": "HP 27 (Priest)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["temple", "underdark", "urban"],
#     "features": ["bare arms", "egg sacs", "large spider", "pointed ears", "spiderlings", "veil of web", "web inlay", "web skirt", "wrapped rat"],
#     "gear": ["armlets", "candle stand", "girdle", "ritual dagger", "spider pendant"],
#     "pose": ["letting a spider walk from hand to hand over her head"],
#     "race": ["drow"],
#     "role": ["priest"],
#     "weapons": ["dagger"]}}
#  ]}
# ///
