"""Yale (#2666), Large, 50 mm base: the eale of Pliny and the medieval bestiaries, an antelope with a boar's tusks and long horns
that it can swivel one by one. A halfling has asked it the way, because the signpost is broken.

- Yale: antelope's trunk and cloven hooves, raised round spots on the flanks, a short stiff mane, an elephant's thin tail with a
  tuft, boar's tusks, a goatee and a very sure smile.
- The left horn points forward, the right one back; both are ringed on the lower half and turn in a socket. Each eye looks along the
  horn of its own side.
- A bird sits on the front horn and points a third way with its wing.
- The halfling, barefoot with knapsack and bedroll, scratches its curls with one brow raised. The map hangs from its hand to the
  ground and runs on over the grass; the route on it crosses itself.
- Signpost: a splintered post, one board that hangs by a nail and points at the ground, one board in the grass.
- A snail knows the way and has set off.
- Base: grass with a trodden road that forks, tufts, stones, toadstools.

FDM: thicker horn tips, tusks, feathers, map, boards and stalks, fewer rings and tufts, larger pupils and grooves.

Creature of legend (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up; it stands along X with its head at -X, turned toward -Y.
"""
from detailkit import rustmodel

META = {"name": "Yale", "diam": 50.0, "size": "L", "height": 30.7, "color": (176, 132, 84)}
TAGS = {"category": "monster", "race": "yale", "creature_type": "monstrosity", "role": "confident guide", "armor": "none",
        "weapons": ["horns", "tusks"], "gear": ["map", "signpost", "knapsack", "bedroll"],
        "features": ["swiveling horns", "spots", "goatee", "bird", "halfling", "snail"],
        "pose": "giving a lost halfling directions, one horn pointing forward and one back"}
INFO = {}


def build():
    return rustmodel.build("yale", INFO)  # dnd-models/src/models/yale.rs


def measure_height(m):
    """Top of the bird's head above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/yale.py",
#  "items": [
#   {"id": "detail:yale", "name": "Yale", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.7, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["grassland", "hills"],
#     "features": ["bird", "goatee", "halfling", "snail", "spots", "swiveling horns"],
#     "gear": ["bedroll", "knapsack", "map", "signpost"],
#     "origin": ["roman"],
#     "pose": ["giving a lost halfling directions, one horn pointing forward and one back"],
#     "race": ["yale"],
#     "role": ["confident guide"],
#     "weapons": ["horns", "tusks"]}}
#  ]}
# ///
