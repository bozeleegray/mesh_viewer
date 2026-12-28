"""Sword Master (#1811), Medium NPC, 25 mm base: he blows on his soup, eyes shut, and with the other hand stops the sneak
attack of his smallest pupil with the soup ladle. The wooden sword cracks on it.

Bald crown, thin topknot, bushy brows, moustache and a beard down to the sash; practice jacket with the sleeves tied back by
a crossed cord, pleated trousers, sandals over tabi, a wooden sword in the sash that he does not need. The pupil lunges on
his toes, eyes squeezed shut, mouth wide open, the ends of his headband flying. Base: polished boards, a clay stove with the
soup pot, a tub with the broken swords of those who tried before, the halves of another on the floor.

Townsfolk NPC of the Training Hall (`village:jp_dojo`); the SRD has no sword master, so the base carries the Veteran
stand-in (HP 58).
"""
from detailkit import rustmodel

META = {"name": "Sword Master", "diam": 25.0, "size": "M", "height": 29.0, "color": (150, 140, 126)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "sword master", "armor": "none",
        "weapons": ["wooden sword"], "gear": ["soup ladle", "soup bowl", "soup pot", "clay stove", "tub of broken swords"],
        "features": ["bald crown", "topknot", "long beard", "tied-back sleeves", "pleated trousers", "attacking pupil"],
        "pose": "blowing on his soup while his ladle stops a sword"}


def build():
    return rustmodel.build("sword_master")  # dnd-models/src/models/sword_master.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sword_master.py",
#  "items": [
#   {"id": "detail:sword_master", "name": "Sword Master", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 29.0, "hp": 58, "armor_class": 17, "challenge": 3.0, "stat_block": "Veteran (SRD 5.1)", "engraved": "HP 58 (Veteran)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["urban"],
#     "features": ["attacking pupil", "bald crown", "long beard", "pleated trousers", "tied-back sleeves", "topknot"],
#     "gear": ["clay stove", "soup bowl", "soup ladle", "soup pot", "tub of broken swords"],
#     "pose": ["blowing on his soup while his ladle stops a sword"],
#     "race": ["human"],
#     "role": ["sword master"],
#     "weapons": ["wooden sword"]}}
#  ]}
# ///
