"""Manticore, Large, 50 mm base: a lion-bodied monster with great bat wings half spread and a long tail
arched high over its back, the tail ending in a club bristling with iron-hard spikes, cocked to fling
a volley; it stalks low across a rocky ledge, maned head lowered, jaws open in a snarl, left forepaw
lifted mid-step. Spent spikes stand in the ground around it, one through a broken shield.

Built on the Lion (`lion.py`, itself on the Panther's body at Medium scale, scaled 1.9x onto a 50 mm
base): body, legs, paws, snarling feline head and layered mane are the Lion's. Added: two leathery bat
wings on the Imp kit (`imp._wing`: humerus, bowed forearm, clawed thumb, four finger bones, scalloped
hemmed membranes with tension ridges) rooted over the shoulder blades, and a tail that rises from the
rump in a high arc over the back, thickening to a club set with a crown of long spikes and a ring of
shorter ones.

Base (rocky): the Lion's ledge with a boulder; spent tail spikes driven into the rock, a broken
shield pinned by one of them, grass tufts and pebbles.

Engraved HP 68 (SRD 5.1 Manticore).

Conventions: millimetres, Z up, the manticore faces -Y, x > 0 is its left side.

Detail pass: the mane's lock ridges fade out over the shoulders (the Lion's mask stopped them at a hard
vertical edge); the tail thick at the root and tapering hard before the club; the wing roots moved
behind the shoulder blades, clear of the mane; the spent spikes flare to a broken, barbed butt (they
read as stakes). The face is kept a lion's.
"""
from detailkit import rustmodel

META = {"name": "Manticore", "diam": 50.0, "size": "L", "height": 34.0, "color": (172, 132, 92)}
TAGS = {"category": "monster", "race": "manticore", "creature_type": "monstrosity", "role": "flying predator",
        "weapons": ["bite", "claws", "tail spikes"], "gear": ["broken shield", "spent spikes"], "armor": "none",
        "features": ["bat wings", "mane", "spiked tail", "snarl", "fangs"], "pose": "stalking low, tail cocked over its back"}
INFO = {}


def build():
    return rustmodel.build("manticore", INFO)  # dnd-models/src/models/manticore.rs


def measure_height(m):
    """Top of the shoulder blades above the base top (wings and tail excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/manticore.py",
#  "items": [
#   {"id": "detail:manticore", "name": "Manticore", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/manticore.jpg", "hp": 68, "armor_class": 14, "challenge": 3.0, "stat_block": "Manticore (SRD 5.1)", "engraved": "HP 68",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "coast", "desert", "forest", "grassland", "hills", "jungle", "mountain"],
#     "features": ["bat wings", "fangs", "mane", "snarl", "spiked tail"],
#     "gear": ["broken shield", "spent spikes"],
#     "origin": ["greek", "roman"],
#     "pose": ["stalking low, tail cocked over its back"],
#     "race": ["manticore"],
#     "role": ["flying predator"],
#     "weapons": ["bite", "claws", "tail spikes"]}}
#  ]}
# ///
