"""Modron Quadrone (#1067), Medium, 25 mm base: the archer and field officer of the clockwork servants of Mechanus, a cube
with a face on every side, four arms and four legs. It works two bows at once: one shoots level, the other in a high arc.

- Body: a cube in a riveted frame with chamfered posts and a sunk panel on every side. The rank plate has four strokes.
- Faces: an eye in a square riveted bezel over a grilled slot mouth. The right and left eyes sight along their own bow,
  the front one looks down, the back one is half closed.
- Lid: a toothed turret ring with a quiver of four arrows.
- Limbs: an arm and a leg at each corner, built like those of the Monodrone.
- Bows: recurved limbs with a cam wheel at each tip, drawn, each with an arrow on the string.
- Ground: four meshing gears, one under each foot, round a riveted hatch; a tadpole of chaos is wedged between the teeth
  of the front pair.

There is no SRD stat block. The sculpt is an original design: no published artwork or miniature was used as a
reference; the cube with four faces, arms and legs is the creature's general description.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Modron Quadrone", "diam": 25.0, "size": "M", "height": 17.0, "color": (168, 138, 88)}
TAGS = {"category": "monster", "race": "modron", "creature_type": "construct", "role": "clockwork archer and officer",
        "weapons": ["shortbow"], "gear": ["quiver turret", "arrows"], "armor": "plate",
        "features": ["cube body", "four faces", "four arms", "four legs", "two bows", "rivets", "ball joints",
                     "meshing gears", "tadpole"],
        "pose": "braced on four feet with two bows drawn at once, one aimed level and one high"}


def build():
    return rustmodel.build("modron_quadrone")  # dnd-models/src/models/modron_quadrone.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/modron_quadrone.py",
#  "items": [
#   {"id": "detail:modron_quadrone", "name": "Modron Quadrone", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/modron_quadrone.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["construct"],
#     "environment": ["astral-plane", "laboratory"],
#     "features": ["ball joints", "cube body", "four arms", "four faces", "four legs", "meshing gears", "rivets", "tadpole", "two bows"],
#     "gear": ["arrows", "quiver turret"],
#     "pose": ["braced on four feet with two bows drawn at once, one aimed level and one high"],
#     "race": ["modron"],
#     "role": ["clockwork archer and officer"],
#     "weapons": ["shortbow"]}}
#  ]}
# ///
