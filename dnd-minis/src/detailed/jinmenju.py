"""Jinmenju, Medium, 25 mm base: the human-faced tree of Japanese folklore (Toriyama Sekien, after Chinese tales), a
tree that grows in deep mountain valleys and bears flowers shaped like human heads, which say nothing but laugh
constantly, and if they laugh too much they fall from the branch. A gnarled old tree spreads its branches over a
valley stream on the left edge of the base, hung with laughing human-headed fruits on stalks round its front and
sides, one fallen fruit lying at the water's edge.

Built directly as one signed-distance field in the 25 mm frame: a gnarled, twisting trunk with roots and bark
ridges; six spreading boughs, each with leaf sprays (fans of flat, pointed ovate leaves on short twigs) and
five-petalled blossoms. Ten head-fruits of different sizes (1.1-1.6) hang on stalks under the boughs, each with a
calyx of five sepals over its crown where the stalk joins, ears, cheeks, a nose, crow's-feet and nasolabial laugh
lines, and one of four expressions: giggling (crescent eyes, small open smile), guffawing (head thrown back,
raised brows, wide-open mouth with teeth and tongue), smirking (one eye half-lidded, lopsided grin, dimple) or
chortling (squeezed eyes, broad toothy grin); some with a hair cap, a tuft or a forelock. The stream is a channel
cut into the base with sloped banks, smooth water, ripple lines and a stepping stone; bank stones line it.

Base (rocky): a mountain valley.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Jinmenju", "diam": 25.0, "size": "M", "height": 19.0, "color": (110, 90, 60)}
TAGS = {"category": "monster", "race": "jinmenju", "creature_type": "plant", "role": "laughing tree",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["human-faced fruit", "gnarled tree", "laughing", "leaf sprays", "flowers", "calyx",
                     "laugh lines", "valley stream", "fallen fruit"],
        "pose": "spreading its boughs hung with laughing faces over a valley stream"}
INFO = {}


def build():
    return rustmodel.build("jinmenju", INFO)  # dnd-models/src/models/jinmenju.rs


def measure_height(m):
    """Top of the canopy above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/jinmenju.py",
#  "items": [
#   {"id": "detail:jinmenju", "name": "Jinmenju", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "environment": ["mountain"],
#     "features": ["calyx", "fallen fruit", "flowers", "gnarled tree", "human-faced fruit", "laugh lines", "laughing", "leaf sprays", "valley stream"],
#     "origin": ["chinese", "japanese"],
#     "pose": ["spreading its boughs hung with laughing faces over a valley stream"],
#     "race": ["jinmenju"],
#     "role": ["laughing tree"]}}
#  ]}
# ///
