"""Ship Chandler (#1740), Small gnome on a 25 mm base, a new NPC: half buried in the goods for one voyage.

A double block with its hook rides in the crook of her right arm, and its tackle runs down to a hook block on the deck.
One coil of rope hangs across her chest, another from the left shoulder. She leans away from the weight and lifts a
lantern with her left hand to look for whatever is still missing. Short pipe, headscarf over curls, a braid down the
back, ear rings, rolled sleeves, a long belted coat with six stuffed pockets (candles, tar brush, tally book, line,
rag), sea boots. Base: caulked deck boards, the order list unrolled over them, a small anchor leaning on a keg, three
tiers of biscuit tins with a gull on top. She belongs to the Chandlery of the Coastal Fishing Village.

Engraved HP 4 (Commoner), the townsfolk stand-in: SRD 5.1 has no ship chandler.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Ship Chandler", "diam": 25.0, "size": "S", "height": 14.5, "color": (92, 122, 140)}
TAGS = {"category": "npc", "race": "gnome", "creature_type": "humanoid", "role": "ship chandler", "armor": "none",
        "weapons": ["none"],
        "gear": ["block and tackle", "lantern", "rope coils", "pipe", "candles", "tar brush", "tally book", "anchor",
                 "keg", "tins", "order list"],
        "features": ["pointed ears", "headscarf", "braid", "rolled sleeves", "many pockets", "ear rings", "gull"],
        "pose": "leaning away from the block in the crook of her arm, a lantern held high"}


def build():
    return rustmodel.build("ship_chandler")  # dnd-models/src/models/ship_chandler.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ship_chandler.py",
#  "items": [
#   {"id": "detail:ship_chandler", "name": "Ship Chandler", "kind": "npc", "size": "S", "base_mm": 25.0, "height_mm": 14.5, "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["coast", "urban"],
#     "features": ["braid", "ear rings", "gull", "headscarf", "many pockets", "pointed ears", "rolled sleeves"],
#     "gear": ["anchor", "block and tackle", "candles", "keg", "lantern", "order list", "pipe", "rope coils", "tally book", "tar brush", "tins"],
#     "pose": ["leaning away from the block in the crook of her arm, a lantern held high"],
#     "race": ["gnome"],
#     "role": ["ship chandler"]}}
#  ]}
# ///
