"""Badger (#1089), Tiny beast on a 25 mm base: a badger that has dug its way into a lost dwarf mine and gone into business. It sits on
its own spoil heap in the dwarf's helmet, the candle lit, leans on the dwarf's pickaxe and judges a gold nugget at arm's length. The
mole whose tunnel this was has come up in its spectacles to protest, both hands thrown up.

- Badger: a pear of a body under overlapping pointed locks, the dark bands from the nose over eye and ear raised above the pale
  stripes, small round ears either side of the helmet, long digging claws, pads on the upturned palm and the soles.
- Dwarf's things: helmet with a comb and rivets, a dripping candle stuck to its front; pickaxe with a point and a chisel end, its
  cracked haft bound with cord; a hooped pail of nuggets.
- Ground: spoil heap, molehill with clods, loose nuggets, grass, toadstools.

The badger is shown well over life size, and the mole over life size again, so that they print.

Statistics: name, size and hit points (HP 3) from the SRD 5.1 (Wizards of the Coast, CC-BY-4.0); the SRD 5.2 gives 5. The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Badger", "diam": 25.0, "size": "S", "height": 17.2, "color": (124, 120, 116)}
TAGS = {"category": "monster", "race": "badger", "creature_type": "beast", "role": "prospector", "armor": "none",
        "weapons": ["bite", "pickaxe"], "gear": ["dwarf helmet", "candle", "gold nugget", "pail"],
        "features": ["face stripes", "digging claws", "coarse fur", "mole", "molehill", "spectacles", "mushrooms"],
        "pose": "sitting on its spoil heap, leaning on a pickaxe and holding up a gold nugget"}
INFO = {}


def build():
    return rustmodel.build("badger", INFO)  # dnd-models/src/models/badger.rs


def measure_height(m):
    """Crown of the helmet above the base top (the candle is higher)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/badger.py",
#  "items": [
#   {"id": "detail:badger", "name": "Badger", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 17.2, "hp": 3, "armor_class": 10, "challenge": 0.0, "stat_block": "Badger (SRD 5.1)", "engraved": "HP 3",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["forest", "grassland", "hills"],
#     "features": ["coarse fur", "digging claws", "face stripes", "mole", "molehill", "mushrooms", "spectacles"],
#     "gear": ["candle", "dwarf helmet", "gold nugget", "pail"],
#     "pose": ["sitting on its spoil heap, leaning on a pickaxe and holding up a gold nugget"],
#     "race": ["badger"],
#     "role": ["prospector"],
#     "weapons": ["bite", "pickaxe"]}}
#  ]}
# ///
