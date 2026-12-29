"""Castle Lord (#1810), Medium NPC, 25 mm base: from her folding stool she directs the battle with the war fan. On the map
before her feet a mouse is already eating the enemy's position.

- Pose: seated, the fan thrust forward in the right hand, the left one on her knee.
- Clothes: armor of laced rows of small plates with shoulder and thigh plates and shin guards, an open surcoat with a crest,
  helmet with a neck guard and a large crescent, hair tied behind; short sword in the sash.
- Base: trodden earth, a folding stool, a crest curtain on two poles, a map with four stones on its corners, the mouse.

NPC of the Castle Keep (`village:jp_castle_keep`); the SRD has no castle lord, so the base carries the Noble stand-in
(HP 9).

Conventions: millimeters, Z up, the base faces -Y, x > 0 is the figure's left side.
"""
from detailkit import rustmodel

META = {"name": "Castle Lord", "diam": 25.0, "size": "M", "height": 19.0, "color": (132, 58, 54)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "castle lord", "armor": "scale",
        "weapons": ["short sword"],
        "gear": ["war fan", "map", "folding stool", "crest curtain"],
        "features": ["crescent-crested helmet", "surcoat", "shoulder plates", "mouse on the map"],
        "pose": "seated, thrusting a war fan forward"}
INFO = {}


def build():
    return rustmodel.build("castle_lord", INFO)  # dnd-models/src/models/castle_lord.rs


def measure_height(m):
    """Top of the helmet above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/castle_lord.py",
#  "items": [
#   {"id": "detail:castle_lord", "name": "Castle Lord", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "hp": 9, "armor_class": 15, "challenge": 0.125, "stat_block": "Noble (SRD 5.1)", "engraved": "HP 9 (Noble)",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["urban"],
#     "features": ["crescent-crested helmet", "mouse on the map", "shoulder plates", "surcoat"],
#     "gear": ["crest curtain", "folding stool", "map", "war fan"],
#     "pose": ["seated, thrusting a war fan forward"],
#     "race": ["human"],
#     "role": ["castle lord"],
#     "weapons": ["short sword"]}}
#  ]}
# ///
