"""Nightmare, Large, 50 mm base: a gaunt fiend-horse launching into a charge off its hind legs, screaming, its
mane, tail and fetlocks streaming fire, over ground that splits and burns where its hooves strike.

A nightmare is a pegasus whose wings were torn off: two ragged stumps with the snapped bone showing stand
behind the withers, and charred flight feathers lie on the ground.

Body: lofted sections (`Loft`: a centreline with an egg-shaped cross-section) for the barrel, neck, head and
jaw, with separate muscles over the shoulder, forearm, haunch and gaskin. The ribs, the knuckled spine and the
hip bones are laid on the loft's own surface. The legs run joint by joint, with tendons behind the cannons.
Head: open jaws with incisors, fangs and cheek teeth, flared nostrils, a cheek ridge, laid-back ears and
burning eyes in sunken sockets.

Fire: every tongue is a flat, S-curved blade (`_tongue`) which swells near its root and tapers to a point. The
mane is three overlapping rows along the crest, the tail a rising plume, and each fetlock has a swept ring.
A burst of flame out of the main fissure rises to the folded forehoof.

Base: cooled crust plates with lava channels between them, tilted slabs, hoofprints and three burnt feathers.

Engraved HP 68 (SRD 5.1 Nightmare).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Nightmare", "diam": 50.0, "size": "L", "height": 38.0, "color": (112, 90, 88)}
TAGS = {"category": "monster", "race": "nightmare", "creature_type": "fiend", "role": "mount",
        "weapons": ["hooves", "fire"], "gear": [], "armor": "none",
        "features": ["fiery mane", "fiery tail", "burning hooves", "ember eyes", "fangs", "torn wing stumps", "horse"],
        "pose": "launching into a charge, screaming"}
INFO = {}


def build():
    return rustmodel.build("nightmare", INFO)  # dnd-models/src/models/nightmare.rs


def measure_height(m):
    """Top of the skull above the base top (mane flames excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nightmare.py",
#  "items": [
#   {"id": "detail:nightmare", "name": "Nightmare", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 38.0, "preview": "dnd-minis/previews/detail/nightmare.jpg", "hp": 68, "armor_class": 13, "challenge": 3.0, "stat_block": "Nightmare (SRD 5.1)", "engraved": "HP 68",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["bludgeoning", "fire"],
#     "environment": ["abyss", "nine-hells", "shadowfell"],
#     "features": ["burning hooves", "ember eyes", "fangs", "fiery mane", "fiery tail", "horse", "torn wing stumps"],
#     "immunity": ["fire"],
#     "pose": ["launching into a charge, screaming"],
#     "race": ["nightmare"],
#     "role": ["mount"],
#     "weapons": ["fire", "hooves"]}}
#  ]}
# ///
