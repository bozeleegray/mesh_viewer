"""Snow Golem (#2754), Large, 50 mm base. Children build snowmen, so this one builds men.

- Golem: three balls of snow with a knitted scarf, a battered top hat, a face of coal and branches for arms. The right hand presses a
  carrot onto an adventurer's nose; the left one holds up its thumb, one eye shut, as a painter checks the proportions. The carrot was
  its own: a robin has moved into the hole in its face. Its buttons are the shields of earlier visitors, an arrow sits in the hat and
  one in its back.
- Adventurer in front on its right, packed in snow up to the neck: bucket on the head, their own sword for an arm with a mitten on the
  pommel, a twig for the other, boots sticking out. They squint at the carrot with clenched teeth.
- Halfling in front on its left, the finished work: pine cone for a nose, cooking pot for a hat, eyes turned to heaven.
- Base: snow with the track of the rolled ball, a heap of coal and a carrot for the next man.

FDM: thicker twigs, feathers, tips and rims, two fingers instead of three on the fist, larger pupils and grooves.

Generic construct (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y; the golem stands behind the middle, the adventurer at -X, the halfling at +X.
"""
from detailkit import rustmodel

META = {"name": "Snow Golem", "diam": 50.0, "size": "L", "height": 42.5, "color": (226, 236, 244)}
TAGS = {"category": "monster", "race": "snow golem", "creature_type": "construct", "role": "sculptor", "armor": "none",
        "weapons": ["fists"], "gear": ["top hat", "scarf", "carrot", "bucket", "shields"],
        "features": ["balls of snow", "face of coal", "branch arms", "icicles", "robin in the nose hole", "packed adventurer", "packed halfling"],
        "pose": "pressing a carrot onto the nose of an adventurer packed in snow, one thumb up, one eye shut"}
INFO = {}


def build():
    return rustmodel.build("snow_golem", INFO)  # dnd-models/src/models/snow_golem.rs


def measure_height(m):
    """Rim of the top hat above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/snow_golem.py",
#  "items": [
#   {"id": "detail:snow_golem", "name": "Snow Golem", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 42.5, "hp_note": "Construct", "engraved": "Construct",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "environment": ["arctic", "forest", "mountain"],
#     "features": ["balls of snow", "branch arms", "face of coal", "icicles", "packed adventurer", "packed halfling", "robin in the nose hole"],
#     "gear": ["bucket", "carrot", "scarf", "shields", "top hat"],
#     "pose": ["pressing a carrot onto the nose of an adventurer packed in snow, one thumb up, one eye shut"],
#     "race": ["snow golem"],
#     "role": ["sculptor"],
#     "weapons": ["fists"]}}
#  ]}
# ///
