"""Modron Pentadrone (#1067), Large, 50 mm base: the overseer of the clockwork servants of Mechanus, a five-sided drum with
a face on every side, five arms and five legs. It has picked up a Monodrone that fell out of step. Held upside down by one
leg, the Monodrone salutes. The snail it had stopped for sits on the overseer's lid, where none of the five eyes can see it.

- Body: a five-sided drum in a riveted frame with a sunk panel on every side, between two five-pointed star plates whose
  points roof the shoulders and carry the hips. The rank plate has five strokes.
- Faces: an eye in a square riveted bezel over a grilled slot mouth. One looks at the culprit, one at the book, one at the
  hourglass, one at the standard; the one at the back left is half asleep.
- Lid: five gas nozzles, a bolted pressure dome and a butterfly key, which its own back arm is winding.
- Hands: the Monodrone, the open book of rules, the key, an hourglass on a handle, and a standard with a five-pointed star
  in a toothed ring.
- Ground: a sun gear that drives five planet gears, one under each foot; floor bolts and a small cog the Monodrone lost.

There is no SRD stat block. The sculpt is an original design: no published artwork or miniature was used as a
reference; the five faces, arms and legs and the gas are the creature's general description.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Modron Pentadrone", "diam": 50.0, "size": "L", "height": 31.0, "color": (168, 138, 88)}
TAGS = {"category": "monster", "race": "modron", "creature_type": "construct", "role": "clockwork overseer",
        "gear": ["standard", "hourglass", "rule book", "winding key", "gas nozzles"], "armor": "plate",
        "features": ["five-sided body", "five faces", "five arms", "five legs", "star plates", "rivets", "ball joints",
                     "sun and planet gears", "captured monodrone", "snail"],
        "pose": "braced on five feet, dangling a saluting monodrone by one leg while it winds itself up"}


def build():
    return rustmodel.build("modron_pentadrone")  # dnd-models/src/models/modron_pentadrone.rs


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/modron_pentadrone.py",
#  "items": [
#   {"id": "detail:modron_pentadrone", "name": "Modron Pentadrone", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 31.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["construct"],
#     "environment": ["astral-plane", "laboratory"],
#     "features": ["ball joints", "captured monodrone", "five arms", "five faces", "five legs", "five-sided body", "rivets", "snail", "star plates", "sun and planet gears"],
#     "gear": ["gas nozzles", "hourglass", "rule book", "standard", "winding key"],
#     "pose": ["braced on five feet, dangling a saluting monodrone by one leg while it winds itself up"],
#     "race": ["modron"],
#     "role": ["clockwork overseer"]}}
#  ]}
# ///
