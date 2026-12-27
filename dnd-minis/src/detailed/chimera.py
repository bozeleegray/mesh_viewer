"""Chimera, Large, 50 mm base: three beasts in one body stalking across a rocky ledge: the lion's maned
head lowered in a snarl at the front, a goat's head rising from the middle of the back on its own neck,
bleating, with heavy ram horns curling round its ears, and a dragon's head at the end of the tail,
which rears up over the back on a serpentine neck, jaws open to breathe fire; leathery bat wings
half spread between them. Scorched ground and a charred shield lie round it.

Built on the Manticore (`manticore.py`: the Lion's body, legs, paws, snarling head and mane at Medium
scale, scaled 1.9x; the Imp kit's bat wings). Added: the goat's neck and head (a long narrow skull, a
straight nose, a beard, slot-pupilled eyes, drooping ears, and spiral ram horns ringed along their
length), and the tail re-laid as a thickening serpentine neck carrying the Young Dragon's head
(`young_dragon.head_ops` with its eye details, built in its own field and scaled 0.42 onto the neck).
Detail pass (#742): the goat's neck moved forward out from between the wing roots and its head raised
clear; ram horns rebuilt as true spirals curling back and round from the brow, ridged with growth rings;
the dragon's horn growth-ring grooves skipped near the tips so the tips stay on; belly plates down the
inside of the serpentine neck; the mane's hard edge behind the shoulders faded out; a gout of flame
rolling from the dragon's jaws out over its left flank. FDM: thicker belly plates and the head field
swollen 0.45 (kit units) so its teeth, spines and horn tips hold.

Base (rocky): the Lion's ledge, boulder, bone, grass and pebbles, a charred shield, scorch marks.

Engraved HP 114 (SRD 5.1 Chimera).

Conventions: millimetres, Z up, the chimera faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Chimera", "diam": 50.0, "size": "L", "height": 36.0, "color": (164, 130, 96)}
TAGS = {"category": "monster", "race": "chimera", "creature_type": "monstrosity", "role": "flying predator",
        "weapons": ["bite", "horns", "claws", "fire breath"], "gear": ["charred shield"], "armor": "none",
        "features": ["three heads", "lion head", "goat head", "dragon head", "bat wings", "mane", "ram horns"],
        "pose": "stalking low, dragon head reared over the back"}
INFO = {}


def build():
    return rustmodel.build("chimera", INFO)  # dnd-models/src/models/chimera.rs


def measure_height(m):
    """Top of the shoulder blades above the base top (wings, goat and dragon heads excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/chimera.py",
#  "items": [
#   {"id": "detail:chimera", "name": "Chimera", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/chimera.jpg", "hp": 114, "armor_class": 14, "challenge": 6.0, "stat_block": "Chimera (SRD 5.1)", "engraved": "HP 114",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["bludgeoning", "fire", "piercing", "slashing"],
#     "environment": ["arctic", "desert", "feywild", "forest", "grassland", "hills", "mountain", "sewer", "swamp", "underdark", "water"],
#     "features": ["bat wings", "dragon head", "goat head", "lion head", "mane", "ram horns", "three heads"],
#     "gear": ["charred shield"],
#     "origin": ["greek", "roman"],
#     "pose": ["stalking low, dragon head reared over the back"],
#     "race": ["chimera"],
#     "role": ["flying predator"],
#     "weapons": ["bite", "claws", "fire breath", "horns"]}}
#  ]}
# ///
