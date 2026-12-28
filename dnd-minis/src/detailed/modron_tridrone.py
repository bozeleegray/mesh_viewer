"""Modron Tridrone (#1067), Medium, 25 mm base: the squad leader of the clockwork servants of Mechanus, a three-sided
pyramid standing on its point, with a face on every side, three arms and three legs. It can do three things at once,
and it is doing them: holding the squad's standard, timing the march with an hourglass and aiming a javelin.

- Body: an inverted, blunted three-sided pyramid in a riveted frame: corner posts, a rim band and a sunk panel on each
  side. The rank plate on the front of the rim has three strokes. On the lid a toothed wheel and a knob.
- Faces: an eye in a riveted bezel over a grilled slot mouth on every side. The lids differ: the front one is alert, the
  left one half closed, the right one wide open.
- Limbs: one arm and one leg at each corner, built like those of the Monodrone (ball joints, banded tubes, three toes,
  three fingers).
- Props: a standard with a spoked cogwheel and three pennant strips, an hourglass in a three-post cage, a javelin.
- Ground: a sun gear driving three planet gears, one under each foot, on riveted floor plates; a dropped spanner and nut.

There is no SRD stat block. The sculpt is an original design: no published artwork or miniature was used as a
reference; the inverted pyramid with three faces, arms and legs is the creature's general description.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Modron Tridrone", "diam": 25.0, "size": "M", "height": 21.0, "color": (168, 138, 88)}
TAGS = {"category": "monster", "race": "modron", "creature_type": "construct", "role": "clockwork squad leader",
        "weapons": ["javelin"], "gear": ["cogwheel standard", "hourglass"], "armor": "plate",
        "features": ["inverted pyramid body", "three faces", "three arms", "three legs", "rivets", "ball joints",
                     "planetary gears", "spanner"],
        "pose": "on three planted feet, standard in one hand, hourglass held out in the second, javelin aimed overhead in the third"}


def build():
    return rustmodel.build("modron_tridrone")  # dnd-models/src/models/modron_tridrone.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/modron_tridrone.py",
#  "items": [
#   {"id": "detail:modron_tridrone", "name": "Modron Tridrone", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/modron_tridrone.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["construct"],
#     "environment": ["astral-plane", "laboratory"],
#     "features": ["ball joints", "inverted pyramid body", "planetary gears", "rivets", "spanner", "three arms", "three faces", "three legs"],
#     "gear": ["cogwheel standard", "hourglass"],
#     "pose": ["on three planted feet, standard in one hand, hourglass held out in the second, javelin aimed overhead in the third"],
#     "race": ["modron"],
#     "role": ["clockwork squad leader"],
#     "weapons": ["javelin"]}}
#  ]}
# ///
