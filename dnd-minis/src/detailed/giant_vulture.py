"""Giant Vulture (#1090), Large beast on a 50 mm base: the undertaker is early. It dangles a pocket watch in front of a dwarf who
sits up in his coffin and is not dead yet.

- Vulture: bent over the coffin in a top hat with a crape band and two ribbons down the back of its neck, wings folded like a cloak. Bare
  wrinkled neck out of a ruff, heavy lids, hooked bill with the watch chain on its tip, rows of feathers on the trunk, three rows of
  coverts on each wing, feathered thighs, scaled shanks. The watch says five to twelve.
- Dwarf: an arrow through his helm. He shouts, shoves the watch away with one hand and grips the edge of the coffin with the other. The
  coffin is a size too small: his boots hang over the foot end.
- Base: graveyard soil, a headstone that says RIP and has a question mark for the date, the coffin lid with hammer and nails laid ready,
  a heap of dug-up earth with the spade in it, stones, grass.

Statistics: name, size and hit points (HP 22) from the SRD 5.1 (Wizards of the Coast, CC-BY-4.0); the SRD 5.2 gives 25. The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Giant Vulture", "diam": 50.0, "size": "L", "height": 39.6, "color": (104, 92, 88)}
TAGS = {"category": "monster", "race": "vulture", "creature_type": "beast", "role": "scavenger", "armor": "none",
        "weapons": ["beak", "talons"],
        "gear": ["top hat", "pocket watch", "coffin", "headstone", "spade", "hammer and nails"],
        "features": ["bald head", "hooked beak", "feather ruff", "folded wings", "dwarf in a coffin", "arrow through a helm"],
        "pose": "bent over a coffin, showing a watch to a dwarf who is not dead yet"}
INFO = {}


def build():
    return rustmodel.build("giant_vulture", INFO)  # dnd-models/src/models/giant_vulture.rs


def measure_height(m):
    """Top of the hat above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_vulture.py",
#  "items": [
#   {"id": "detail:giant_vulture", "name": "Giant Vulture", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 39.6, "hp": 22, "armor_class": 10, "challenge": 1.0, "stat_block": "Giant Vulture (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["desert", "grassland", "hills"],
#     "features": ["arrow through a helm", "bald head", "dwarf in a coffin", "feather ruff", "folded wings", "hooked beak"],
#     "gear": ["coffin", "hammer and nails", "headstone", "pocket watch", "spade", "top hat"],
#     "pose": ["bent over a coffin, showing a watch to a dwarf who is not dead yet"],
#     "race": ["vulture"],
#     "role": ["scavenger"],
#     "weapons": ["beak", "talons"]}}
#  ]}
# ///
