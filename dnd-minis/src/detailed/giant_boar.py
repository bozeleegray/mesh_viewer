"""Giant Boar (#1088), Large, 50 mm base: the hunter has fled, and the sounder shares out what he left behind. The old boar paws
the ground, a snapped boar spear in his right shoulder and the seat of the hunter's breeches on his left tusk. One piglet wears
the hunter's helmet, one drags his boot away by the top, and one sleeps through it all on its father's back.

- Boar: the Boar's build at 1.6 times its size, higher in the shoulders, with longer and thicker tusks, a crest on end from the
  nape to the middle of the back, coarse bristles, a bite out of the left ear, scars on the right cheek, a tasseled tail.
- Breeches: waistband, a stitched patch, a torn lower edge and one brace with its button.
- Piglets: striped, with curled tails; the helmet is a dented kettle hat with a comb and a loose chin strap.
- Ground: forest floor, ploughed up in front of him, with a root laid bare, the other half of the spear, a mossy rock with
  mushrooms, ferns, grass, acorns and fallen leaves.

Head, ears, eyes, hooves, legs and crest are shared with the Boar (`dnd-models/src/kits/boar.rs`).

Statistics: name, size and hit points (HP 42) from the SRD 5.1 and 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an original
design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Giant Boar", "diam": 50.0, "size": "L", "height": 23.4, "color": (92, 72, 58)}
TAGS = {"category": "monster", "race": "giant boar", "creature_type": "beast", "role": "father of the sounder", "armor": "none",
        "weapons": ["tusks"], "gear": ["snapped boar spear", "torn breeches", "helmet", "boot"],
        "features": ["bristle crest", "striped piglets", "piglet in a helmet", "sleeping piglet", "cloven hooves", "scars",
                     "ferns", "mossy rock", "mushrooms", "acorns"],
        "pose": "pawing the ground with the right forehoof, head lowered to its left, a piglet asleep on its back"}
INFO = {}


def build():
    return rustmodel.build("giant_boar", INFO)  # dnd-models/src/models/giant_boar.rs


def measure_height(m):
    """Top of the withers above the base top (the bristle crest is higher)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_boar.py",
#  "items": [
#   {"id": "detail:giant_boar", "name": "Giant Boar", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 23.4, "hp": 42, "armor_class": 12, "challenge": 2.0, "stat_block": "Giant Boar (SRD 5.1)", "engraved": "HP 42",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["slashing"],
#     "environment": ["forest", "grassland", "hills"],
#     "features": ["acorns", "bristle crest", "cloven hooves", "ferns", "mossy rock", "mushrooms", "piglet in a helmet", "scars", "sleeping piglet", "striped piglets"],
#     "gear": ["boot", "helmet", "snapped boar spear", "torn breeches"],
#     "pose": ["pawing the ground with the right forehoof, head lowered to its left, a piglet asleep on its back"],
#     "race": ["giant boar"],
#     "role": ["father of the sounder"],
#     "weapons": ["tusks"]}}
#  ]}
# ///
