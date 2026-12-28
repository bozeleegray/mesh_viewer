"""Giant Lizard, Large, 50 mm base: a goblin tried to saddle it by the tail, and the tail came off. The goblin sits on
the paving with the thrashing tail in its arms, screaming; the lizard comes back for it, head first down a broken column.

Lizard: one body swept along a line that winds down the column and lifts off it at the neck, so that the head looks out
level over the goblin. Mouth open in a hiss: teeth, a forked tongue, throat blown up; eyes with slit pupils under heavy
brows, eardrum, the big round cheek scale of an iguana. Pebbled scales, larger ones in bands across the back, folds of
skin on the flanks, a crest of leaf-shaped spines, tallest on the nape. Four bent legs, five long toes each, arched to
the knuckle, the claws in the flutes. At the top the stump of the tail: a ring of flesh points round the end of the spine.
Goblin: thrown on its seat, bare feet in the air, both arms round the tail, whose tip whips up over its head; ears
drooping, topknot on end, fur collar, belt. A halter is left round the lizard's neck.

Base (flagstones): the fluted column on its plinth, broken off in a jagged edge; one of its drums on its side, the
capital, rubble, weeds; the saddle with its girth, buckle and stirrup.

Engraved HP 19 (SRD 5.1 Giant Lizard).

Conventions: millimetres, Z up, the scene faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Giant Lizard", "diam": 50.0, "size": "L", "height": 31.6, "color": (126, 120, 92)}
TAGS = {"category": "monster", "race": "giant lizard", "creature_type": "beast", "role": "mount",
        "weapons": ["bite"], "gear": ["saddle", "halter"], "armor": "none",
        "features": ["pebbled scales", "forked tongue", "dorsal crest", "claws", "shed tail", "goblin", "broken column",
                     "ruins base"],
        "pose": "climbing head first down a column at a goblin"}
INFO = {}


def build():
    return rustmodel.build("giant_lizard", INFO)  # dnd-models/src/models/giant_lizard.rs


def measure_height(m):
    """Break of the tail, the highest part of the lizard, above the base top."""
    return INFO["height"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/giant_lizard.py",
#  "items": [
#   {"id": "detail:giant_lizard", "name": "Giant Lizard", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 31.6, "hp": 19, "armor_class": 12, "challenge": 0.25, "stat_block": "Giant Lizard (SRD 5.1)", "engraved": "HP 19",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["coast", "desert", "forest", "grassland", "jungle", "ruins", "swamp", "underdark"],
#     "features": ["broken column", "claws", "dorsal crest", "forked tongue", "goblin", "pebbled scales", "ruins base", "shed tail"],
#     "gear": ["halter", "saddle"],
#     "pose": ["climbing head first down a column at a goblin"],
#     "race": ["giant lizard"],
#     "role": ["mount"],
#     "weapons": ["bite"]}}
#  ]}
# ///
