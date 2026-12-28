"""Goblin Shaman, Small, 25 mm base: the last ingredient. A crooked goblin witch-doctor stands on a flat rock beside his
cauldron, leaning on a staff, and with a wide grin holds a frog by one leg over the brew. A horned skull has risen out of
the steam to receive it, jaws open, one arm of vapor already at the frog.

He wears the horned skull of a goat as a cap with a crest of feathers, three plaits, an earring, a mantle of three rows of
feathers over hide, a cord of teeth with a small skull, a ragged skirt in two layers, and a gourd and a pouch on a double
rope belt. The staff is a crooked root with a crow's skull in its fork, feathers and beads hanging from the binding.

Base: the cauldron on a log fire in a ring of stones, froth running over its lip and a bony hand feeling its way out; a
woven basket on its side, its lid off, one frog looking out, one already outside and one behind the rock; bones,
toadstools, pebbles.

Generic goblin spellcaster (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Goblin Shaman", "diam": 25.0, "size": "S", "height": 17.0, "color": (108, 124, 76)}
TAGS = {"category": "monster", "race": "goblin", "creature_type": "humanoid", "role": "caster",
        "weapons": ["staff"],
        "gear": ["goat-skull headdress", "feather mantle", "tooth necklace", "hide skirt", "gourd", "pouch", "cauldron", "basket"],
        "armor": "hide",
        "features": ["pointed ears", "long nose", "fangs", "warts", "claws", "flames", "steam spirit", "frogs", "toadstools"],
        "pose": "holding a frog over a cauldron, leaning on a staff"}
INFO = {}


def build():
    return rustmodel.build("goblin_shaman", INFO)  # dnd-models/src/models/goblin_shaman.rs


def measure_height(m):
    """Top of the head above the base top (ears and the staff excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/goblin_shaman.py",
#  "items": [
#   {"id": "detail:goblin_shaman", "name": "Goblin Shaman", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 17.0, "hp_note": "Goblin caster", "engraved": "Goblin caster",
#    "tags": {
#     "armor": ["hide"],
#     "creature_type": ["humanoid"],
#     "environment": ["arctic", "caves", "desert", "feywild", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "sewer", "swamp", "underdark", "urban"],
#     "features": ["claws", "fangs", "flames", "frogs", "long nose", "pointed ears", "steam spirit", "toadstools", "warts"],
#     "gear": ["basket", "cauldron", "feather mantle", "goat-skull headdress", "gourd", "hide skirt", "pouch", "tooth necklace"],
#     "origin": ["britannic", "irish", "scottish"],
#     "pose": ["holding a frog over a cauldron, leaning on a staff"],
#     "race": ["goblin"],
#     "role": ["caster"],
#     "weapons": ["staff"]}}
#  ]}
# ///
