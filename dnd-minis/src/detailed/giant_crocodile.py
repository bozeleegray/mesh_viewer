"""Giant Crocodile (#1092), Huge beast on the 50 mm base of the other Huge figures: crocodile tears. It mourns the adventurer it is about to
swallow, who is still there to object.

- Crocodile: sits upright at the grave, a top hat held to its breast, a band of mourning on the right arm, a handkerchief at the left eye.
  Jaws wide open in a sob, brows drawn up in the middle, tears down cheeks and snout. Keeled plates down the back, banded belly, pebbled
  hide, clawed hands and feet, a crested tail round its left side.
- The deceased: lies on its tongue and looks out between the jaws, one arm on the lower jaw, a finger raised: he is not dead yet.
- Plover: the bird said to pick crocodiles' teeth. It stands on the bitten helmet in a clerical collar and reads the eulogy.
- Base: mud with a puddle of tears; a headstone with RIP over a crossed knife and fork, a mound with three flowers, a wreath against a
  stone, reeds, grass.

Statistics: name, size and hit points (HP 85) from the SRD 5.1 (Wizards of the Coast, CC-BY-4.0); the SRD 5.2 gives the same. The sculpt
is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Giant Crocodile", "diam": 50.0, "size": "L", "height": 37.6, "color": (104, 122, 78)}
TAGS = {"category": "monster", "race": "crocodile", "creature_type": "beast", "role": "predator", "armor": "none",
        "weapons": ["bite", "tail"], "gear": ["top hat", "handkerchief", "headstone", "wreath", "book", "helmet"],
        "features": ["open jaws", "teeth", "scutes", "crested tail", "tears", "swallowed adventurer", "plover"],
        "pose": "sitting at a grave in tears, hat in hand, the deceased still between its jaws"}
INFO = {}


def build():
    return rustmodel.build("giant_crocodile", INFO)  # dnd-models/src/models/giant_crocodile.rs


def measure_height(m):
    """Top of the eye sockets above the base top (brows and reeds excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_crocodile.py",
#  "items": [
#   {"id": "detail:giant_crocodile", "name": "Giant Crocodile", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 37.6, "hp": 85, "armor_class": 14, "challenge": 5.0, "stat_block": "Giant Crocodile (SRD 5.1)", "engraved": "HP 85",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["swamp", "water"],
#     "features": ["crested tail", "open jaws", "plover", "scutes", "swallowed adventurer", "tears", "teeth"],
#     "gear": ["book", "handkerchief", "headstone", "helmet", "top hat", "wreath"],
#     "pose": ["sitting at a grave in tears, hat in hand, the deceased still between its jaws"],
#     "race": ["crocodile"],
#     "role": ["predator"],
#     "weapons": ["bite", "tail"]}}
#  ]}
# ///
