"""Lizard (#1092), Tiny beast on a 25 mm base: it plays dragon. The hoard is small change, the wings are two holly leaves, the fire is a
burning match, and the captive princess is getting away.

- Lizard: lies across its hoard on bandy legs, chest raised, chin up, eyes half shut under heavy brows, very pleased with itself. Rows of
  scales, a crest, a stripe along each flank, long toes with claws, each foot on a coin of its own; the tail runs round the heap.
- Costume: the holly leaves stand up like bat wings, tied on with thread and a bow; a burning match between the teeth; a lost finger ring
  with a big stone for a crown.
- Hoard: coins with stars or square holes, a button that it takes for a coin, the key to somebody's drawer.
- Princess: a snail in a pointed hat with a veil. She flees past the front of the hoard at full speed, out of breath, looking back; her
  trail shows how far she has come.

Lizard and snail are shown over life size next to the coins so that they print.

Statistics: name, size and hit points (HP 2) from the SRD 5.1 and 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an original design:
no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Lizard", "diam": 25.0, "size": "S", "height": 11.1, "color": (118, 156, 74)}
TAGS = {"category": "monster", "race": "lizard", "creature_type": "beast", "role": "would-be dragon", "armor": "none",
        "weapons": ["bite", "burning match"], "gear": ["holly leaf wings", "ring", "coins", "button", "key"],
        "features": ["scales", "crest", "long tail", "claws", "snail princess", "hoard"],
        "pose": "lying on a hoard of small change with leaves for wings and a burning match in its teeth, playing dragon"}
INFO = {}


def build():
    return rustmodel.build("lizard", INFO)  # dnd-models/src/models/lizard.rs


def measure_height(m):
    """Top of the skull above the base top (crown, wings and flame excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lizard.py",
#  "items": [
#   {"id": "detail:lizard", "name": "Lizard", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 11.1, "hp": 2, "armor_class": 10, "challenge": 0.0, "stat_block": "Lizard (SRD 5.1)", "engraved": "HP 2",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["desert", "forest", "grassland", "hills", "jungle", "ruins", "swamp", "urban"],
#     "features": ["claws", "crest", "hoard", "long tail", "scales", "snail princess"],
#     "gear": ["button", "coins", "holly leaf wings", "key", "ring"],
#     "pose": ["lying on a hoard of small change with leaves for wings and a burning match in its teeth, playing dragon"],
#     "race": ["lizard"],
#     "role": ["would-be dragon"],
#     "weapons": ["bite", "burning match"]}}
#  ]}
# ///
