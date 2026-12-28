"""Mammoth (#1088), Huge in the SRD, on the 50 mm Large base like the other Huge figures: an old woolly bull that has
walked through a hunting party, trunk flung up to trumpet, one forefoot coming down through the hunters' sled and
their spears still standing in his coat.

- Body: the woolly mammoth's outline, not an elephant's: a high domed crown, a dip at the neck, a tall shoulder hump
  and a back that slopes down to low hips, on four pillar legs with broad, nailed feet. Small ears, a short tail.
- Head: long, steep face with small lidded eyes under a heavy brow; the trunk leaves it in one line, dips and rises in
  an S, ringed with wrinkles, to a two-fingered tip. The tusks sweep down, out, forward and back in, with growth rings.
- Coat: some hundreds of separate guard-hair locks. Each starts on the skin, is walked down it step by step with the
  lie of the hair, and hangs free once the body curves away under it, so belly and throat carry a ragged skirt. A
  topknot falls over the brow. Fine strands are cut over the locks on resin.
- Ground: wind-packed snow banked round the feet, the broken sled, a dropped spear, ice crystals and rocks.

Statistics: name, size and hit points (HP 126) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Mammoth", "diam": 50.0, "size": "L", "height": 34.0, "color": (134, 104, 78)}
TAGS = {"category": "monster", "race": "mammoth", "creature_type": "beast", "role": "trampling bull",
        "weapons": ["gore", "tusks", "trample"], "gear": [], "armor": "none",
        "features": ["woolly coat", "curved tusks", "raised trunk", "domed head", "shoulder hump", "spears in its hide",
                     "crushed sled", "snow", "ice crystals"],
        "pose": "striding and trumpeting, trunk raised, one forefoot through a hunter's sled"}
INFO = {}


def build():
    return rustmodel.build("mammoth", INFO)  # dnd-models/src/models/mammoth.rs


def measure_height(m):
    """Top of the crown above the base top (the raised trunk is higher)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mammoth.py",
#  "items": [
#   {"id": "detail:mammoth", "name": "Mammoth", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/mammoth.jpg", "hp": 126, "armor_class": 13, "challenge": 6.0, "stat_block": "Mammoth (SRD 5.1)", "engraved": "HP 126",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["arctic", "grassland"],
#     "features": ["crushed sled", "curved tusks", "domed head", "ice crystals", "raised trunk", "shoulder hump", "snow", "spears in its hide", "woolly coat"],
#     "pose": ["striding and trumpeting, trunk raised, one forefoot through a hunter's sled"],
#     "race": ["mammoth"],
#     "role": ["trampling bull"],
#     "weapons": ["gore", "trample", "tusks"]}}
#  ]}
# ///
