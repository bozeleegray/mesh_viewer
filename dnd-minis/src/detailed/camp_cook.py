"""Camp Cook (#1850), Medium NPC, 25 mm base: a half-orc defending his pot with a ladle.

He bellows down at a dog that has come begging: the ladle is up and dripping behind his head, the left arm is hooked round
the cauldron and his bare belly is pressed against it. Head and shoulders turn from the pot toward the dog.

Clothes: a sleeveless vest with a shaggy trim, open over the belly (`Body`, elliptical rows swept up a leaning centre line,
with the vest as a raised layer), a knotted sash with a cleaver and a salt pouch, an apron, baggy trousers, boots, bandanna.

Base: the pot on three hearthstones over a fire, a ram's skull and gnawed bones, the dog, a chopping block with a joint of
mutton and an onion, trodden steppe grass.

Townsfolk NPC; the SRD has no camp cook, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Camp Cook", "diam": 25.0, "size": "M", "height": 22.0, "color": (150, 128, 84)}
TAGS = {"category": "npc", "race": "half-orc", "creature_type": "humanoid", "role": "cook",
        "weapons": ["cleaver"], "gear": ["ladle", "cleaver", "salt pouch", "cauldron", "chopping block"], "armor": "none",
        "features": ["bandanna", "tusks", "huge belly", "begging dog", "cooking fire", "ram skull", "mutton bones"],
        "pose": "bellowing at a begging dog, ladle raised, one arm round the pot"}
INFO = {}


def build():
    return rustmodel.build("camp_cook", INFO)  # dnd-models/src/models/camp_cook.rs


def measure_height(m):
    """Top of the bandanna above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/camp_cook.py",
#  "items": [
#   {"id": "detail:camp_cook", "name": "Camp Cook", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/camp_cook.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["grassland"],
#     "features": ["bandanna", "begging dog", "cooking fire", "huge belly", "mutton bones", "ram skull", "tusks"],
#     "gear": ["cauldron", "chopping block", "cleaver", "ladle", "salt pouch"],
#     "pose": ["bellowing at a begging dog, ladle raised, one arm round the pot"],
#     "race": ["half-orc"],
#     "role": ["cook"],
#     "weapons": ["cleaver"]}}
#  ]}
# ///
