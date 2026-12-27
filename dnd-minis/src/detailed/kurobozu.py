"""Kurobozu, Medium, 25 mm base: the black monk of Japanese folklore, a pitch-black figure like a shaven-headed
monk that creeps into houses at night to suck the breath of sleepers and lick their faces with its long tongue.
It leans in over a sleeper on a futon, one hand planted on the bedding, the other spread over them, its robe
turning to smoke behind it.

Detail pass:
- Monk: a figure that reads as a monk. A robe with deep folds, a pleated kesa slung from the left shoulder
  round the back to the right hip, wide hanging sleeves and a string of prayer beads (it was a melted lump with
  tubes for arms).
- Head: a big smooth shaven skull with no eyes, only sunken hollows where they should be, and a wide mouth; the
  tongue uncoils down to the sleeper's face.
- Smoke: the hem breaks up into curling wisps that roll away over the mats.
- Sleeper: a face on a pillow, frowning in sleep, hair in a topknot, one arm flung out over a quilt with folds.
- Base: tatami mats with cloth borders and a woven grain, a paper lantern (andon) and an upset teacup.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Kurobozu", "diam": 25.0, "size": "M", "height": 17.0, "color": (70, 70, 80)}
TAGS = {"category": "monster", "race": "kurobozu", "creature_type": "undead", "role": "breath thief",
        "weapons": [], "gear": ["prayer beads"], "armor": "none",
        "features": ["black monk", "featureless head", "long tongue", "smoke body"],
        "pose": "leaning over a sleeper on a futon, tongue reaching"}
HEAD_TOP = None


def build():
    global HEAD_TOP
    info = {}
    m = rustmodel.build("kurobozu", info)  # dnd-models/src/models/kurobozu.rs
    HEAD_TOP = info["head_top"]
    return m


def measure_height(m):
    """Top of the bowed head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kurobozu.py",
#  "items": [
#   {"id": "detail:kurobozu", "name": "Kurobozu", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/kurobozu.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban"],
#     "features": ["black monk", "featureless head", "long tongue", "smoke body"],
#     "gear": ["prayer beads"],
#     "origin": ["japanese"],
#     "pose": ["leaning over a sleeper on a futon, tongue reaching"],
#     "race": ["kurobozu"],
#     "role": ["breath thief"]}}
#  ]}
# ///
