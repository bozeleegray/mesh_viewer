"""Reed Cutter (#1801), Medium human on a 25 mm base, a new NPC: bent under a bundle of reeds longer than she is tall, she
rolls her eyes up at a noise behind her hat.

The noise is a bittern. It stands in the bundle with its bill straight up, as bitterns do among reeds, takes itself for one of
them and looks down at her with both eyes. Her left hand holds the rope over her shoulder, the sickle hangs from the right.
Wide cone of plaited reed over a knotted kerchief, work jacket crossed in front, sash, patched skirt over trousers bound
below the knee, wooden shoes. Base: mud with cut stubble, a puddle, the last standing reeds and a bulrush with a dragonfly
on it. She belongs to the Stilt Storehouse of the swamp village.

Engraved HP 4 (Commoner), the townsfolk stand-in: SRD 5.1 has no reed cutter.

Conventions: millimeters, Z up, she faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Reed Cutter", "diam": 25.0, "size": "M", "height": 42.4, "color": (178, 164, 112)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "reed cutter", "armor": "none",
        "weapons": ["sickle"],
        "gear": ["reed bundle", "sickle", "rope"],
        "features": ["straw hat", "kerchief", "wooden shoes", "bittern", "dragonfly", "stubble"],
        "pose": "bent under a bundle of reeds"}


def build():
    return rustmodel.build("reed_cutter")  # dnd-models/src/models/reed_cutter.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/reed_cutter.py",
#  "items": [
#   {"id": "detail:reed_cutter", "name": "Reed Cutter", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 42.4, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["swamp"],
#     "features": ["bittern", "dragonfly", "kerchief", "straw hat", "stubble", "wooden shoes"],
#     "gear": ["reed bundle", "rope", "sickle"],
#     "pose": ["bent under a bundle of reeds"],
#     "race": ["human"],
#     "role": ["reed cutter"],
#     "weapons": ["sickle"]}}
#  ]}
# ///
