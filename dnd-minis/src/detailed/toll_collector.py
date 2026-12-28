"""Toll Collector (#1688), Medium dwarf on a 25 mm base, a new NPC: behind her lowered barrier, one hand on the pole and the
other held out flat for the coin.

The one who has to pay is a snail that thought it could cross along the pole; it has drawn itself up to look at her, and she
has one eyebrow up. Braid laid round the head and two more over the shoulders, long coat with large buttons, badge of office
on a chain, coin box on a shoulder strap, tally stick and keys at the belt. Base: bridge planks, the barrier with its post,
fork and counterweight, a signboard with a coin, a lantern on a bollard. She belongs to the Toll Bridge of the rustic town.

Engraved HP 4 (Commoner), the townsfolk stand-in: SRD 5.1 has no toll collector.

Conventions: millimeters, Z up, she faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Toll Collector", "diam": 25.0, "size": "M", "height": 25.4, "color": (150, 120, 92)}
TAGS = {"category": "npc", "race": "dwarf", "creature_type": "humanoid", "role": "toll collector", "armor": "none",
        "weapons": ["none"],
        "gear": ["coin box", "tally stick", "ring of keys", "badge of office", "barrier pole"],
        "features": ["braided hair", "long coat", "large buttons", "snail",
                     "signboard with a coin", "lantern", "bridge planks"],
        "pose": "one palm out for the coin, a hand on the barrier"}


def build():
    return rustmodel.build("toll_collector")  # dnd-models/src/models/toll_collector.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/toll_collector.py",
#  "items": [
#   {"id": "detail:toll_collector", "name": "Toll Collector", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 25.4, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["urban", "water"],
#     "features": ["braided hair", "bridge planks", "lantern", "large buttons", "long coat", "signboard with a coin", "snail"],
#     "gear": ["badge of office", "barrier pole", "coin box", "ring of keys", "tally stick"],
#     "pose": ["one palm out for the coin, a hand on the barrier"],
#     "race": ["dwarf"],
#     "role": ["toll collector"]}}
#  ]}
# ///
