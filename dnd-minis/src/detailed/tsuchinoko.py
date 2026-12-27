"""Tsuchinoko, Small, 25 mm base: the fat snake cryptid of Japanese folklore, a short, stout serpent as thick as a
beer bottle with a thin neck and a rat-like tail, said to leap a metre into the air, roll down slopes with its
tail in its mouth, snore, chirp, and drink sake. It lies draped over a mossy stump in a mountain meadow, head up
and grinning, a toppled sake bottle beside it, under a villager's reward poster nailed to a post.

Detail pass:
- Body: one smooth, flattened, bottle-fat barrel bent over the stump, with a pinched neck and a thin tail (it was
  a stack of rings).
- Skin (`_snakeskin`): rows of overlapping diamond scales that shrink with the body toward the neck and tail,
  dark saddle blotches sunk along the back, and broad belly scutes.
- Head: a triangular viper's head with heavy brows, slit eyes, a wide open grin with two fangs, and a forked
  tongue (from the front the old one read as a mushroom).
- Base (earth): the stump has cut rings, bark and roots; blades of grass in tufts (they were cones), a mushroom,
  the bottle's rope and spilt sake, a cup.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Tsuchinoko", "diam": 25.0, "size": "S", "height": 11.0, "color": (120, 110, 70)}
TAGS = {"category": "monster", "race": "tsuchinoko", "creature_type": "beast", "role": "cryptid",
        "weapons": ["fangs"], "gear": ["sake bottle"], "armor": "none",
        "features": ["fat snake", "thin tail", "grinning head"],
        "pose": "draped over a stump, head raised"}
INFO = {}


def build():
    return rustmodel.build("tsuchinoko", INFO)  # dnd-models/src/models/tsuchinoko.rs


def measure_height(m):
    """Top of the raised head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tsuchinoko.py",
#  "items": [
#   {"id": "detail:tsuchinoko", "name": "Tsuchinoko", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 11.0, "preview": "dnd-minis/previews/detail/tsuchinoko.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "environment": ["grassland", "mountain"],
#     "features": ["fat snake", "grinning head", "thin tail"],
#     "gear": ["sake bottle"],
#     "origin": ["japanese"],
#     "pose": ["draped over a stump, head raised"],
#     "race": ["tsuchinoko"],
#     "role": ["cryptid"],
#     "weapons": ["fangs"]}}
#  ]}
# ///
