"""Centaur, Large, 50 mm base: a wild-haired centaur warrior pausing mid-stride on a grassy rise, his
human torso twisted toward the front and a longbow fully drawn, the arrow nocked and the string at his
cheek. A quiver of arrows is slung across his back.

Horse body on the Horse kit (`horse.horse_ops`, no neck or head), with the right foreleg raised
mid-stride. Human torso on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `head_ops`): the
waist grows out of the horse's chest, which is merged with a broad transition. The torso is bare and
muscled under a leather baldric, with a mane of hair falling down the back and a short beard. Bow:
`folk.bow_ops`, drawn to the right cheek, with the arrow along the line. The hands are
`human.fist_ops`.

Base (earth): a grassy rise with tufts, a fallen arrow and stones.

Engraved HP 45 (SRD 5.1 Centaur).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Centaur", "diam": 50.0, "size": "L", "height": 36.0, "color": (150, 112, 80)}
TAGS = {"category": "monster", "race": "centaur", "creature_type": "monstrosity", "role": "archer",
        "weapons": ["longbow", "hooves"], "gear": ["quiver", "baldric"], "armor": "none",
        "features": ["horse body", "human torso", "beard", "long hair"], "pose": "drawing a longbow mid-stride"}
INFO = {}


def build():
    return rustmodel.build("centaur", INFO)  # dnd-models/src/models/centaur.rs


def measure_height(m):
    """Top of the head above the base top (bow excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/centaur.py",
#  "items": [
#   {"id": "detail:centaur", "name": "Centaur", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/centaur.jpg", "hp": 45, "armor_class": 12, "challenge": 2.0, "stat_block": "Centaur (SRD 5.1)", "engraved": "HP 45",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["feywild", "forest", "grassland"],
#     "features": ["beard", "horse body", "human torso", "long hair"],
#     "gear": ["baldric", "quiver"],
#     "origin": ["greek"],
#     "pose": ["drawing a longbow mid-stride"],
#     "race": ["centaur"],
#     "role": ["archer"],
#     "weapons": ["hooves", "longbow"]}}
#  ]}
# ///
