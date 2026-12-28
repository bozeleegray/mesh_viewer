"""Gumball Seer, Medium, 25 mm base: a coin-worked oracle who has stood at the crossroads longer than the road has. Put a
copper in the slot and it reads the gumball that rolls out. A goblin wanted its fortune without paying and has its arm
stuck up the chute to the elbow, one foot braced on the machine. The Seer has it by the ear between two brass fingers,
holds up the gumball that rolled out, and puts out its tongue: a slip of paper that says it saw this coming.

Head: a globe of gumballs in a brass cage; two are its eyes, under brass lids, one its nose, and the mouth is a slot for
fortunes. A gadrooned lid with a crescent, a kerchief sewn with coins. Below it a star-patterned, fringed shawl, a robe
drawn back like a curtain from the cast front with its coin slot, key and chute, telescoping brass arms, a candy cane
over the elbow.

Base: piped frosting with gumballs, the coins of those who paid, a signpost with wafer boards. Original design. Stand-in
stat block: Priest. FDM: plain shawl and slip, fewer and thicker fingers, coins and tassels.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Gumball Seer", "diam": 25.0, "size": "M", "height": 30.5, "color": (196, 92, 84)}
TAGS = {"category": "npc", "race": "automaton", "creature_type": "construct", "role": "oracle",
        "weapons": [], "gear": ["coin slot", "shawl", "cane", "gumballs", "kerchief", "fortune slip"], "armor": "none",
        "features": ["glass globe head", "gumball eyes", "brass arms", "goblin with its arm stuck in the chute", "signpost"],
        "pose": "holding a goblin thief by the ear, a gumball held up to read"}


def build():
    return rustmodel.build("candy_gumball_seer")  # dnd-models/src/models/candy_gumball_seer.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_gumball_seer.py",
#  "items": [
#   {"id": "detail:candy_gumball_seer", "name": "Gumball Seer", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 30.5, "hp": 27, "armor_class": 13, "challenge": 2.0, "stat_block": "Priest (SRD 5.1)", "engraved": "HP 27 (Priest)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "damage": ["bludgeoning"],
#     "environment": ["feywild", "grassland"],
#     "features": ["brass arms", "glass globe head", "goblin with its arm stuck in the chute", "gumball eyes", "signpost"],
#     "gear": ["cane", "coin slot", "fortune slip", "gumballs", "kerchief", "shawl"],
#     "pose": ["holding a goblin thief by the ear, a gumball held up to read"],
#     "race": ["automaton"],
#     "role": ["oracle"],
#     "theme": ["candy"]}}
#  ]}
# ///
