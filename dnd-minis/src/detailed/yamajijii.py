"""Yama-jijii, Medium, 25 mm base: the mountain old man of Japanese (Tosa) folklore, a shaggy hermit with one great eye and
one leg, who hops through the deep mountains, leaves a line of single footprints in the snow and has a voice that
shakes the forest.

Second detail pass (#77), sculpted from scratch:
- Pose: he has just landed on a snowy boulder, his one leg coiled under him and the heel still up. He leans over it on
  a gnarled branch, throws the other arm wide and bellows.
- Head: one huge eye under a shaggy brow, a broad hooked nose, and a mouth stretched open round a tongue and a few
  crooked teeth; wild hair streaming back, moustache and a long beard blown aside.
- Body: a wiry, bare old chest, a tiered straw cape and skirt, a rope belt with a gourd, and a load of firewood roped
  across his back.
- Base: the shout has split a chopping log down the middle; splinters fly out of the cleft and the snow round it is
  thrown into rings. Single footprints lead up from behind, past a cut stump and a young pine laden with snow.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up from the top of the base, he faces -Y, x > 0 is his left side.
"""
from detailkit import rustmodel

META = {"name": "Yama-jijii", "diam": 25.0, "size": "M", "height": 23.0, "color": (170, 160, 140)}
TAGS = {"category": "monster", "race": "yamajijii", "creature_type": "fey", "role": "mountain hermit",
        "weapons": [], "gear": ["walking branch", "firewood bundle", "straw cape", "gourd"], "armor": "none",
        "features": ["one great eye", "one leg", "shattering shout", "long white beard", "wild hair", "split log",
                     "single footprints", "snow", "snow-laden pine"],
        "pose": "landed on a boulder on his one leg, leaning on a branch, bellowing at a log that splits apart"}
INFO = {}


def build():
    return rustmodel.build("yamajijii", INFO)  # dnd-models/src/models/yamajijii.rs


def measure_height(m):
    """Crown of the head above the base top (hair and branch excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yamajijii.py",
#  "items": [
#   {"id": "detail:yamajijii", "name": "Yama-jijii", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 23.0, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["arctic", "forest", "mountain"],
#     "features": ["long white beard", "one great eye", "one leg", "shattering shout", "single footprints", "snow", "snow-laden pine", "split log", "wild hair"],
#     "gear": ["firewood bundle", "gourd", "straw cape", "walking branch"],
#     "origin": ["japanese"],
#     "pose": ["landed on a boulder on his one leg, leaning on a branch, bellowing at a log that splits apart"],
#     "race": ["yamajijii"],
#     "role": ["mountain hermit"]}}
#  ]}
# ///
