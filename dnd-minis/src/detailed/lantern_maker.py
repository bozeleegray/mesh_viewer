"""Lantern Maker (#1763), Small gnome on a 25 mm base, a new NPC: she coaxes a firefly into a paper lantern.

The firefly sits on her raised finger, wing cases up, and she purses her lips and coos at it. In her other hand is the
lantern she wants it to move into: the door stands open on a small made bed with a pillow. The frog on her paper stack is
looking at the same firefly. Tinted spectacles, pointed ears, hair swept up into a bun with the glue brush through it and
scraps of paper stuck all over, rolled sleeves, kerchief, scalloped apron with paper rolls in the pocket, wire snips on a
cord. Base: planks with offcuts, a crooked pole with three lanterns on a string above the glue pot, a basket of rolled
paper and split cane. She belongs to the Lantern Market Platform of the Forest Treetop Village.

Engraved HP 4 (Commoner), the townsfolk stand-in: SRD 5.1 has no lantern maker.

Conventions: millimeters, Z up, she faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Lantern Maker", "diam": 25.0, "size": "S", "height": 19.6, "color": (206, 158, 92)}
TAGS = {"category": "npc", "race": "gnome", "creature_type": "humanoid", "role": "lantern maker", "armor": "none",
        "weapons": ["none"],
        "gear": ["paper lantern", "glue brush", "wire snips", "glue pot", "paper stack", "basket of rolled paper"],
        "features": ["tinted spectacles", "pointed ears", "hair full of paper scraps", "apron", "firefly", "frog",
                     "string of lanterns"],
        "pose": "a firefly on one raised finger, holding out an open lantern"}


def build():
    return rustmodel.build("lantern_maker")  # dnd-models/src/models/lantern_maker.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lantern_maker.py",
#  "items": [
#   {"id": "detail:lantern_maker", "name": "Lantern Maker", "kind": "npc", "size": "S", "base_mm": 25.0, "height_mm": 19.6, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["forest"],
#     "features": ["apron", "firefly", "frog", "hair full of paper scraps", "pointed ears", "string of lanterns", "tinted spectacles"],
#     "gear": ["basket of rolled paper", "glue brush", "glue pot", "paper lantern", "paper stack", "wire snips"],
#     "pose": ["a firefly on one raised finger, holding out an open lantern"],
#     "race": ["gnome"],
#     "role": ["lantern maker"]}}
#  ]}
# ///
