"""Giant Eagle (#1090), Large beast on a 50 mm base: the air taxi. A halfling with a ring asks for the obvious shortcut, and the eagle points
at the sign: no volcanoes.

- Eagle: upright at its rank in a driver's cap with a chequered band, a taximeter on a strap round its breast (999, the flag down), an
  upholstered seat over a suitcase on its back. Heavy lids, deep hooked bill, pointed hackles, rows of feathers on the trunk, scaled
  shanks. The right wing is folded; the left one is held out like an arm, its first feather on the rim of the sign.
- Sign: a volcano that throws up smoke, struck out by a bar.
- Halfling: big bare feet, breeches, cloak and staff. He looks up at the eagle, explains, and holds up the ring.
- Base: a ledge of bare rock in low steps, his pack with bedroll and frying pan, a nest with the eagle's chick in a cap that is too big,
  rocks, grass.

The ring is shown well over its size so that it prints.

Statistics: name, size and hit points (HP 26) from the SRD 5.1 and 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an original
design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Giant Eagle", "diam": 50.0, "size": "L", "height": 37.9, "color": (138, 98, 56)}
TAGS = {"category": "monster", "race": "eagle", "creature_type": "beast", "role": "mount", "armor": "none",
        "weapons": ["beak", "talons"],
        "gear": ["driver's cap", "taximeter", "passenger seat", "suitcase", "road sign", "backpack", "frying pan"],
        "features": ["feathered wings", "hooked beak", "talons", "halfling with a ring", "chick in a nest"],
        "pose": "refusing a fare: one wing points at a sign that forbids volcanoes"}
INFO = {}


def build():
    return rustmodel.build("giant_eagle", INFO)  # dnd-models/src/models/giant_eagle.rs


def measure_height(m):
    """Button of the cap above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_eagle.py",
#  "items": [
#   {"id": "detail:giant_eagle", "name": "Giant Eagle", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 37.9, "hp": 26, "armor_class": 13, "challenge": 1.0, "stat_block": "Giant Eagle (SRD 5.1)", "engraved": "HP 26",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["coast", "forest", "grassland", "hills", "mountain"],
#     "features": ["chick in a nest", "feathered wings", "halfling with a ring", "hooked beak", "talons"],
#     "gear": ["backpack", "driver's cap", "frying pan", "passenger seat", "road sign", "suitcase", "taximeter"],
#     "pose": ["refusing a fare: one wing points at a sign that forbids volcanoes"],
#     "race": ["eagle"],
#     "role": ["mount"],
#     "weapons": ["beak", "talons"]}}
#  ]}
# ///
