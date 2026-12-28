"""Omukade, Medium, 25 mm base: the giant centipede of Japanese folklore, wound round Mount Mikami above Lake Biwa,
where it preyed on the dragon folk until Fujiwara no Hidesato shot it with an arrow wetted with his spit.

Detail pass: a jointed animal on a mountain in place of a stack of discs round a boulder.
- Pose: the tail lies at the foot of the mountain; the body winds up the slope on its own feet, crosses behind the
  summit and rears over it, legs fanned, head bent down towards the lake.
- Body: built in the frame of its own spine (`_trunk`): overlapping back plates with a raised hind lip, a keel,
  furrows and a spine at each hind corner, over soft flanks and belly plates.
- Legs: a jointed pair to every segment, each foot set on the slope; the last pair trails long.
- Head: ridged shield, bulging eyes, ringed antennae swept back, mandibles, and two sickle-shaped venom claws.
- The hero's arrow, with three vanes, stands in a plate of the neck (larger than the mountain's scale, to print).

Base: the mountain is one height field (`_Land`) with gullies, rock ledges and a flight of steps. At its foot are
a torii, wind-bent pines and the arched Seta bridge over the lake: they give the scale.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Omukade", "diam": 25.0, "size": "M", "height": 18.7, "color": (150, 70, 50)}
TAGS = {"category": "monster", "race": "omukade", "creature_type": "monstrosity", "role": "giant centipede",
        "weapons": ["bite", "venom claws"], "gear": [], "armor": "none",
        "features": ["giant centipede", "carapace", "armoured segments", "many legs", "venomous forcipules", "antennae",
                     "arrow wound", "mountain", "pines", "torii", "bridge", "lake"],
        "pose": "wound round a mountain, reared over the summit"}
INFO = {}


def build():
    return rustmodel.build("omukade", INFO)  # dnd-models/src/models/omukade.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/omukade.py",
#  "items": [
#   {"id": "detail:omukade", "name": "Omukade", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.7, "preview": "dnd-minis/previews/detail/omukade.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["mountain"],
#     "features": ["antennae", "armoured segments", "arrow wound", "bridge", "carapace", "giant centipede", "lake", "many legs", "mountain", "pines", "torii", "venomous forcipules"],
#     "origin": ["japanese"],
#     "pose": ["wound round a mountain, reared over the summit"],
#     "race": ["omukade"],
#     "role": ["giant centipede"],
#     "weapons": ["bite", "venom claws"]}}
#  ]}
# ///
