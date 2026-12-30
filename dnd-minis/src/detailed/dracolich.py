"""Dracolich (#1123), Huge, 50 mm base: it has been dead for six hundred years and has not missed a day at the hoard.

The strongbox under its claw is the last thing it still wants. The last knight who asked for it looks out between the ribs as
from a cell.

A backbone of single vertebrae from the skull to the sting of the tail, ribs down to the breastbone, jointed legs with claws,
embers in the sockets, horns, a crown it does not take off, wings with the skin in holes; five heaps of coins, the knight's
sword and a shield with a bite out of it.

Size, hit points 225, armor class 20 and challenge 17 from the Monster Manual (2024), as listed on aidedd.org; no such stat
block in SRD 5.1 or 5.2. The book gives Huge or Gargantuan; this one is Huge and fills the wide base; the scene is an original
design.
Original sculpt.

The height is the intended one: the figure has not been built yet.

Conventions: millimeters, Z up, the figure faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Dracolich", "diam": 50.0, "size": "H", "height": 36.5, "color": (196, 188, 160)}
TAGS = {"category": "monster",
        "race": "dracolich",
        "creature_type": "undead",
        "role": "guardian of a hoard",
        "weapons": ["claws", "breath weapon"],
        "gear": ["crown", "strongbox", "coins", "sword", "shield", "goblet"],
        "armor": "none",
        "features": ["skeleton", "tattered wings", "horns", "glowing eyes", "hoard", "skeleton in its ribs"],
        "pose": "standing over its hoard with a forefoot on a strongbox, wings raised"}
INFO = {}


def build():
    return rustmodel.build("dracolich", INFO)  # dnd-models/src/models/dracolich.rs


def measure_height(m):
    """Crown of the skull above the base top, without the crown and the wings."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/dracolich.py",
#  "items": [
#   {"id": "detail:dracolich", "name": "Dracolich", "kind": "monster", "size": "H", "base_mm": 50.0, "height_mm": 36.5, "hp": 225, "armor_class": 20, "challenge": 17.0, "stat_block": "Dracolich (Monster Manual 2024)", "engraved": "HP 225",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["necrotic", "psychic", "slashing"],
#     "environment": ["ruins", "shadowfell", "tomb"],
#     "features": ["glowing eyes", "hoard", "horns", "skeleton", "skeleton in its ribs", "tattered wings"],
#     "gear": ["coins", "crown", "goblet", "shield", "strongbox", "sword"],
#     "immunity": ["necrotic", "poison"],
#     "pose": ["standing over its hoard with a forefoot on a strongbox, wings raised"],
#     "race": ["dracolich"],
#     "role": ["guardian of a hoard"],
#     "weapons": ["breath weapon", "claws"]}}
#  ]}
# ///
