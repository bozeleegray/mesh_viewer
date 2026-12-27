"""Baroness Bittersweet, Medium, 25 mm base: the villain of the candy realm, who tasted sugar once and swore that no
one else would. She stands in a gown of pleated wrapper with dark chocolate poured over it, splinters of the same
chocolate for a collar and crown, a whisk for a scepter, and on her palm a single truffle that she would like you to
try.

Body on the human kit (`human.py`). Built here with the confectionery kit (`candy.py`, #481): gown and poured
chocolate, shard collar, hair piped up into a peak, balloon whisk caging a cocoa pod.

Base: piped frosting under a creeping pool of chocolate, broken squares and cocoa beans. Original design and character.
Stand-in stat block: Mage.

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Baroness Bittersweet", "diam": 25.0, "size": "M", "height": 29.0, "color": (112, 70, 58)}
TAGS = {"category": "monster", "race": "human", "creature_type": "humanoid", "role": "villain",
        "weapons": ["whisk scepter", "poisoned truffle"], "gear": ["gown", "crown", "cocoa pod"], "armor": "none",
        "features": ["chocolate-coated gown", "shard collar", "piped hair"], "pose": "offering a truffle, scepter in hand"}
INFO = {}


def build():
    return rustmodel.build("candy_bitter_baroness", INFO)  # dnd-models/src/models/candy_bitter_baroness.rs


def measure_height(m):
    """Crown of the head above the base top (hair excluded)."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/candy_bitter_baroness.py",
#  "items": [
#   {"id": "detail:candy_bitter_baroness", "name": "Baroness Bittersweet", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 29.0, "preview": "dnd-minis/previews/detail/candy_bitter_baroness.jpg", "hp": 40, "armor_class": 12, "challenge": 6.0, "stat_block": "Mage (SRD 5.1)", "engraved": "HP 40 (Mage)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["feywild", "urban"],
#     "features": ["chocolate-coated gown", "piped hair", "shard collar"],
#     "gear": ["cocoa pod", "crown", "gown"],
#     "pose": ["offering a truffle, scepter in hand"],
#     "race": ["human"],
#     "role": ["villain"],
#     "theme": ["candy"],
#     "weapons": ["poisoned truffle", "whisk scepter"]}}
#  ]}
# ///
