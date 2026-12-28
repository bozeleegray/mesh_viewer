"""Armorer (#1775), Medium dwarf on a 25 mm base, a new NPC: she judges a breastplate by its ring.

She has struck it once. The planishing hammer is just off the steel again; she listens with her eyes shut, her head laid
over so that the ear is at the shoulder of the plate, and holds the plate from behind by its far edge. The chin is bare,
cropped because of the sparks. Two thick braids, one in front and one behind; a leather apron full of burn holes, a pocket
with a scriber and a punch, tongs in the apron string, steel caps on the boots. The breastplate hangs over a stake anvil in
a block. Base: flagstones, an arming stand with a spectacle helm and shoulder plates, a keg of rivets, stray rivets, and a
mouse that has taken one and waits until she looks away. She belongs to the Forge Hall of the Mountain Stone Town.

Engraved HP 4 (Commoner), the townsfolk stand-in: SRD 5.1 has no armorer.

Conventions: millimeters, Z up. She faces -Y, turned 15 degrees to her left; the plate is on her left side.
"""
from detailkit import rustmodel

META = {"name": "Armorer", "diam": 25.0, "size": "M", "height": 20.7, "color": (134, 120, 108)}
TAGS = {"category": "npc", "race": "dwarf", "creature_type": "humanoid", "role": "armorer", "armor": "none",
        "weapons": ["hammer"],
        "gear": ["planishing hammer", "breastplate", "tongs", "stake anvil", "armor stand", "helm", "keg of rivets"],
        "features": ["leather apron", "burn holes", "braids", "beardless", "eyes shut", "mouse with a rivet"],
        "pose": "listening to the ring of a breastplate, hammer just lifted"}


def build():
    return rustmodel.build("armorer")  # dnd-models/src/models/armorer.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/armorer.py",
#  "items": [
#   {"id": "detail:armorer", "name": "Armorer", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 20.7, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["mountain"],
#     "features": ["beardless", "braids", "burn holes", "eyes shut", "leather apron", "mouse with a rivet"],
#     "gear": ["armor stand", "breastplate", "helm", "keg of rivets", "planishing hammer", "stake anvil", "tongs"],
#     "pose": ["listening to the ring of a breastplate, hammer just lifted"],
#     "race": ["dwarf"],
#     "role": ["armorer"],
#     "weapons": ["hammer"]}}
#  ]}
# ///
