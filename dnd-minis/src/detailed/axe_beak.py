"""Axe Beak, Large, 50 mm base: the tall, flightless, bad-tempered bird of the plains, come back to its nest.

Detail pass, sculpted from scratch. A goblin was robbing the nest. The bird has run him down: its right foot is stamped
on his back, and the long neck is coming over and down to bring the axe on his head while he claws after the stolen egg.

Kept distinct from the Giant Axe Beak (tall, upright, one foot on a chopped trunk): this one is lean, level and fast,
its back pitched forward, its neck thrown out in front and its tail cocked high.

- Beak: the giant's axe-head plate (`giant_axe_beak._Axe`), leaner, thinning to a cutting edge with a bevel line and nicks,
  over a dropped lower mandible with a tongue; a horny casque runs back over the skull.
- Plumage: short shingles on the neck, long shaggy plumes on the body like an emu's, breeches to the heel, a mane down the
  nape, a cocked fan tail and stubby wings thrown up and back.
- Legs: bare shanks with scutes, and four-toed feet (`roc._foot`) that take hold of whatever is under them.
- Goblin: flat on his belly, one arm stretched out, one hand clawing the ground, bare feet kicking, a pouch on
  his belt; the head is the Goblin (scimitar)'s (`goblin_scimitar.head_ops`).
- Base: a woven nest with two eggs and a chick breaking out of a third, the egg rolling away from the goblin's fingers, his
  sack with a smashed egg beside it, his knife, long grass and stones.
In FDM the feathers, fingers, twigs and grass are fewer and thicker, and the finest relief is left out.

SRD 5.1 stat block: Axe Beak, HP 19.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side; z = 0 at the base top while building.
"""
from detailkit import rustmodel

META = {"name": "Axe Beak", "diam": 50.0, "size": "L", "height": 32.0, "color": (150, 120, 84)}
TAGS = {"category": "monster", "race": "axe beak", "creature_type": "beast", "role": "beast",
        "weapons": ["beak", "talons"], "gear": [], "armor": "none",
        "features": ["axe beak", "flightless bird", "vestigial wings", "long legs", "feathers", "talons", "grass", "nest with eggs",
                     "hatching chick", "pinned goblin thief"],
        "pose": "one foot stamped on a goblin egg thief, neck driving the beak down"}
INFO = {}


def build():
    return rustmodel.build("axe_beak", INFO)  # dnd-models/src/models/axe_beak.rs


def measure_height(m):
    """Top of the casque above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/axe_beak.py",
#  "items": [
#   {"id": "detail:axe_beak", "name": "Axe Beak", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 32.0, "preview": "dnd-minis/previews/detail/axe_beak.jpg", "hp": 19, "armor_class": 11, "challenge": 0.25, "stat_block": "Axe Beak (SRD 5.1)", "engraved": "HP 19",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["slashing"],
#     "environment": ["forest", "grassland", "hills", "jungle", "swamp"],
#     "features": ["axe beak", "feathers", "flightless bird", "grass", "hatching chick", "long legs", "nest with eggs", "pinned goblin thief", "talons", "vestigial wings"],
#     "pose": ["one foot stamped on a goblin egg thief, neck driving the beak down"],
#     "race": ["axe beak"],
#     "role": ["beast"],
#     "weapons": ["beak", "talons"]}}
#  ]}
# ///
