"""Giant Badger (#1992), Medium, 25 mm base: the badger rears at the mouth of its sett to defend its cub from an adder. One forepaw
pins the snake's body to the ground, the other is drawn back to strike, claws spread, and the jaws are open. The adder has
wound its tail round the planted foreleg and gapes up at the badger's throat. The cub looks out of the hole, paws on the lip.

Badger: a broad, low trunk swept along a spline and covered in overlapping pointed locks, long on the flanks; a wedge of a head with
the dark bands from the nose over eye and ear raised above the pale stripes; small round ears; five long digging claws on
each forefoot. Adder: rows of scales and the zigzag down its back.

Base: trodden earth torn by the hind claws, and the bank of the sett with its tunnel, roots, stones, grass and mushrooms.

Engraved HP 13 (SRD 5.1 Giant Badger).

Conventions: millimeters, Z up, the badger faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Giant Badger", "diam": 25.0, "size": "M", "height": 14.0, "color": (128, 122, 116)}
TAGS = {"category": "monster", "race": "giant badger", "creature_type": "beast", "role": "brawler",
        "weapons": ["bite", "claws"], "gear": [], "armor": "none",
        "features": ["face stripes", "digging claws", "coarse fur", "snarl", "cub", "adder", "sett", "roots", "mushrooms"],
        "pose": "rearing at its sett, one forepaw pinning an adder and the other drawn back to strike"}
_INFO = {}


def build():
    return rustmodel.build("giant_badger", _INFO)


def measure_height(m):
    """Top of the head above the base top."""
    return _INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_badger.py",
#  "items": [
#   {"id": "detail:giant_badger", "name": "Giant Badger", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 14.0, "preview": "dnd-minis/previews/detail/giant_badger.jpg", "hp": 13, "armor_class": 10, "challenge": 0.25, "stat_block": "Giant Badger (SRD 5.1)", "engraved": "HP 13",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["forest", "grassland"],
#     "features": ["adder", "coarse fur", "cub", "digging claws", "face stripes", "mushrooms", "roots", "sett", "snarl"],
#     "pose": ["rearing at its sett, one forepaw pinning an adder and the other drawn back to strike"],
#     "race": ["giant badger"],
#     "role": ["brawler"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
