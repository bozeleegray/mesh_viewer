"""Rokurokubi, Medium, 25 mm base: the long-necked woman of Japanese folklore, an ordinary woman by day
whose neck stretches out while she sleeps, so her head can wander the house and lap the oil from the lamps.

Detail pass, sculpted from scratch. She kneels in seiza on a cushion, her body still and proper, while the
neck climbs out of her loosened collar, sweeps over in a high arch, drops behind her head and curls up into it.
The head hangs over a paper floor lantern (andon) with its tongue down in the oil dish.

Body: kimono folded over the thighs and under the knees, tabi soles behind, crossed collar bands set
back from the nape, broad patterned obi with cord, knot and drum bow (taiko), long hanging sleeves, plum
blossoms in relief. One hand rests on her lap, the other holds an open folding fan.
Head: narrow eyes, high smudged brows, shimada hairdo with combed strands, comb and hairpins.
Base: two tatami mats with cloth borders, a sake flask and cup, and a box pillow.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
from detailkit import rustmodel

META = {"name": "Rokurokubi", "diam": 25.0, "size": "M", "height": 27.0, "color": (196, 170, 160)}
TAGS = {"category": "monster", "race": "rokurokubi", "creature_type": "monstrosity", "role": "spirit",
        "weapons": [], "gear": ["kimono", "obi", "folding fan", "hair pins", "comb", "lantern", "sake flask"], "armor": "none",
        "features": ["long neck", "shimada hair", "long tongue", "lantern", "tatami"],
        "pose": "kneeling, neck arched over to a lantern"}
INFO = {}


def build():
    return rustmodel.build("rokurokubi", INFO)  # dnd-models/src/models/rokurokubi.rs


def measure_height(m):
    """Top of the neck arch above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/rokurokubi.py",
#  "items": [
#   {"id": "detail:rokurokubi", "name": "Rokurokubi", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.0, "preview": "dnd-minis/previews/detail/rokurokubi.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["urban"],
#     "features": ["lantern", "long neck", "long tongue", "shimada hair", "tatami"],
#     "gear": ["comb", "folding fan", "hair pins", "kimono", "lantern", "obi", "sake flask"],
#     "origin": ["japanese"],
#     "pose": ["kneeling, neck arched over to a lantern"],
#     "race": ["rokurokubi"],
#     "role": ["spirit"]}}
#  ]}
# ///
