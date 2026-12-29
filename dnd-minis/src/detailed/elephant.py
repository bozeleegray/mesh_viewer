"""Elephant (#1088), Huge in the SRD, on the 50 mm Large base like the other Huge figures: an old savanna bull that the
ivory hunters came for. Ears spread, he comes down on a dropped shield, a hunter's spear already in the curl of his
trunk; the egret on his back has seen it all before.

- Body: the African elephant's outline, not the Mammoth's: high shoulders, a hollow back, high hips, a low round crown.
  Shoulder blades, hip bones and backbone show through the hide of an old animal. Four pillar legs with nailed feet.
- Head: ears spread wide in threat, each a broad leaf with its upper rim folded back, veins on the front and tears in
  the edge; lidded eyes, hollow temples. The tusks run forward and up; the left one is worn shorter. The ringed trunk
  drops, rises in front of the face and goes once round the spear, which is snapped at one end.
- Hide: level wrinkles crossed by short upright ones, deeper low on the legs (resin only).
- Ground: trodden soil, a round shield split in two under the left forefoot, a kettle helmet, a termite mound with
  openings, rocks and dry grass.

Eye, tusk, trunk and leg are shared with the Mammoth (`dnd-models/src/kits/pachyderm.rs`).

Statistics: name, size and hit points (HP 76) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Elephant", "diam": 50.0, "size": "L", "height": 27.5, "color": (128, 122, 116)}
TAGS = {"category": "monster", "race": "elephant", "creature_type": "beast", "role": "old bull",
        "weapons": ["gore", "tusks", "trample"], "gear": [], "armor": "none",
        "features": ["spread ears", "torn ears", "tusks", "raised trunk", "wrinkled hide", "spear in its trunk",
                     "egret on its back", "split shield", "kettle helmet", "termite mound", "dry grass"],
        "pose": "advancing with ears spread, a hunter's spear in its raised trunk, one forefoot through a shield"}
INFO = {}


def build():
    return rustmodel.build("elephant", INFO)  # dnd-models/src/models/elephant.rs


def measure_height(m):
    """Top of the crown above the base top (the raised trunk and the egret are higher)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/elephant.py",
#  "items": [
#   {"id": "detail:elephant", "name": "Elephant", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 27.5, "hp": 76, "armor_class": 12, "challenge": 4.0, "stat_block": "Elephant (SRD 5.1)", "engraved": "HP 76",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["grassland", "jungle"],
#     "features": ["dry grass", "egret on its back", "kettle helmet", "raised trunk", "spear in its trunk", "split shield", "spread ears", "termite mound", "torn ears", "tusks", "wrinkled hide"],
#     "pose": ["advancing with ears spread, a hunter's spear in its raised trunk, one forefoot through a shield"],
#     "race": ["elephant"],
#     "role": ["old bull"],
#     "weapons": ["gore", "trample", "tusks"]}}
#  ]}
# ///
