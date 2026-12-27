"""Giant Wolf Spider (#1094), Medium, 25 mm base: a mother reared up over her burrow, her brood riding on her back.

The two front pairs of legs are thrown up in threat, the two hind pairs brace on the ground. A crowd of spiderlings clings to the
abdomen; one has climbed onto the carapace and one is late, hauling itself up a hind leg. The empty egg sac still hangs at the
spinnerets. The burrow has a silk-lined collar of twigs and pebbles, and a goblin's skull and spear that came too close.

Legs come from the forward kinematics and podomeres of giant_spider.py. Eyes as in the family Lycosidae: four small ones in a row
over the jaws, two large ones above them looking forward and two more set back on top; a pale band runs down the carapace.

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. V(x, y, z) takes z above the base top.
"""
from detailkit import rustmodel

META = {"name": "Giant Wolf Spider", "diam": 25.0, "size": "M", "height": 17.7, "color": (142, 124, 104)}
TAGS = {"category": "monster", "race": "giant wolf spider", "creature_type": "beast", "role": "animal", "weapons": [], "gear": [], "armor": "none",
        "features": ["fangs", "many legs", "spiderlings", "egg sac", "burrow", "web", "goblin skull"],
        "pose": "reared up over her burrow with the front legs raised, her brood on her back"}
INFO = {}


def build():
    return rustmodel.build("giant_wolf_spider", INFO)  # dnd-models/src/models/giant_wolf_spider.rs


def measure_height(m):
    """Tip of the raised front legs above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_wolf_spider.py",
#  "items": [
#   {"id": "detail:giant_wolf_spider", "name": "Giant Wolf Spider", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.7, "preview": "dnd-minis/previews/detail/giant_wolf_spider.jpg", "hp": 11, "armor_class": 13, "challenge": 0.25, "stat_block": "Giant Wolf Spider (SRD 5.1)", "engraved": "HP 11",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["coast", "desert", "feywild", "forest", "grassland", "hills", "ruins"],
#     "features": ["burrow", "egg sac", "fangs", "goblin skull", "many legs", "spiderlings", "web"],
#     "pose": ["reared up over her burrow with the front legs raised, her brood on her back"],
#     "race": ["giant wolf spider"],
#     "role": ["animal"]}}
#  ]}
# ///
