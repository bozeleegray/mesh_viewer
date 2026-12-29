"""Mule (#1087), Medium beast on a 25 mm base: a pack mule turns round and finds a goblin in its basket. The stowaway lays a finger on
its lips and offers a carrot; the mule has the carrot between its lips and is thinking about it.

- Mule: neck bent back past the left shoulder, long Roman-nosed head, eyes half shut, one long ear up and one turned to the goblin;
  clipped brush mane, barred legs, thin tail with a tuft. Halter with cheek rings, the lead tied up round its neck.
- Load: striped blanket, crossed pack saddle, breast strap and breeching, a bedroll rolled up in a spiral, a cask with hoops, tap and
  bung on the right side, a woven basket on the left, ropes over it all. A wren on the bedroll raises the alarm.
- Goblin: wears the basket's lid as a hat, grins, one finger on its lips, the carrot in its other hand.
- Ground: the provisions it threw out to make room: a loaf, three onions, a rolled map; hoofprints, stones, grass.

Statistics: name, size and hit points (HP 11) from the SRD 5.1 and 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an original
design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Mule", "diam": 25.0, "size": "M", "height": 25.1, "color": (112, 88, 68)}
TAGS = {"category": "monster", "race": "mule", "creature_type": "beast", "role": "mount", "armor": "none",
        "weapons": ["hooves"], "gear": ["pack saddle", "halter", "bedroll", "cask", "basket"],
        "features": ["long ears", "brush mane", "tufted tail", "goblin", "wren", "carrot"],
        "pose": "standing under its load, head turned back to a goblin in the basket that bribes it with a carrot"}
INFO = {}


def build():
    return rustmodel.build("mule", INFO)  # dnd-models/src/models/mule.rs


def measure_height(m):
    """Top of the head between the ears above the base top (ears excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mule.py",
#  "items": [
#   {"id": "detail:mule", "name": "Mule", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.1, "hp": 11, "armor_class": 10, "challenge": 0.125, "stat_block": "Mule (SRD 5.1)", "engraved": "HP 11",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning"],
#     "environment": ["grassland", "hills", "mountain", "urban"],
#     "features": ["brush mane", "carrot", "goblin", "long ears", "tufted tail", "wren"],
#     "gear": ["basket", "bedroll", "cask", "halter", "pack saddle"],
#     "pose": ["standing under its load, head turned back to a goblin in the basket that bribes it with a carrot"],
#     "race": ["mule"],
#     "role": ["mount"],
#     "weapons": ["hooves"]}}
#  ]}
# ///
