"""Zmey Gorynych, Large, 50 mm base: the three-headed, fire-breathing dragon of Slavic folklore (the Slavic
dragon: Russian zmey, Ukrainian zmiy, Bulgarian zmei). In the Russian bylina he breaks his truce with the
bogatyr Dobrynya Nikitich and carries off the princess Zabava; in the wonder tales the many-headed zmei comes
to the Kalinov Bridge over the burning river Smorodina, where a hero waits for him at midnight. Here he has
come to the bridge: reared on his hind legs, wings spread, the right forefoot crushing down on the bridge's
cap beam, the left one raised to strike, the three heads fanned out over the river.

Built here:
- Trunk, central neck and tail: one seamless spline tube; two side necks of the same kind fan out from a
  broad chest, each with its own belly plates, scales and dorsal spines.
- Heads (the Young Dragon's, `young_dragon.head_ops`): the middle one highest and roaring, the right one
  snapping down at the bridge, the left one hissing with its jaws parted.
- Wings on a wider, higher spread than the Young Dragon's: arm, four fingers, billowing membrane, creases.
- The bridge: a cap beam on two posts, an iron band at each end, three deck logs broken off over the river,
  the stump of the next trestle standing in it.
- The Smorodina: a channel with raised banks across the front, wave ridges and tongues of flame.
- The last hero's gear on his left: a kite shield with a rim and boss lying on a rock, a pointed helmet with
  a nose guard, a sword driven into the ground.

FDM: thicker membranes, spines, claws and flames.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Zmey Gorynych", "diam": 50.0, "size": "L", "height": 38.0, "color": (120, 66, 52)}
TAGS = {"category": "monster", "race": "zmey", "creature_type": "dragon", "role": "three-headed dragon",
        "weapons": ["bites", "claws", "fire breath"], "gear": ["shield", "helmet", "sword"], "armor": "scale",
        "features": ["three heads", "horns", "open mouth", "scales", "wings", "claws", "tail", "spines",
                     "log bridge", "burning river"],
        "pose": "rearing over a broken bridge, one claw raised, three heads fanned out"}
INFO = {}


def build():
    return rustmodel.build("zmey", INFO)  # dnd-models/src/models/zmey.rs


def measure_height(m):
    """Crown of the middle skull above the base top (horns, crest and wings excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/zmey.py",
#  "items": [
#   {"id": "detail:zmey", "name": "Zmey Gorynych", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 38.0, "preview": "dnd-minis/previews/detail/zmey.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["dragon"],
#     "environment": ["forest", "hills", "mountain"],
#     "features": ["burning river", "claws", "horns", "log bridge", "open mouth", "scales", "spines", "tail", "three heads", "wings"],
#     "gear": ["helmet", "shield", "sword"],
#     "origin": ["slavic"],
#     "pose": ["rearing over a broken bridge, one claw raised, three heads fanned out"],
#     "race": ["zmey"],
#     "role": ["three-headed dragon"],
#     "weapons": ["bites", "claws", "fire breath"]}}
#  ]}
# ///
