"""Modron Monodrone (#1067), Medium, 25 mm base: the lowest rank of the clockwork servants of Mechanus, a ball with one
eye, two arms, two legs and a pair of small metal wings. It can hold one order at a time, and the order was to march.
A snail is crossing the gear in front of it, so it has stopped with one foot in the air to look.

- Body: a spherical shell of riveted plates with an equator band, tipped forward and a little sideways so that the
  eye looks at the snail. One tally stroke on the brow plate for its rank.
- Eye: a big glassy ball in a riveted bezel with iris rings, a sunk pupil and a heavy upper lid. Under it a small
  slot mouth with a grille.
- Limbs: ball joints, banded tubes, flared greaves and three-toed feet; three-fingered hands. The right hand has a
  javelin planted on the floor, the left is up, palm out: halt.
- Wings: five overlapping metal vanes each, on a toothed pivot at the back, either side of a round gear-case cover.
- Ground: the floor of Mechanus, one large spoked gear meshing with three others that run on under the rim.

There is no SRD stat block. The sculpt is an original design: no published artwork or miniature was used as a
reference; one eye, spherical body, limbs and wings are the creature's general description.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""

from detailkit import rustmodel

META = {"name": "Modron Monodrone", "diam": 25.0, "size": "M", "height": 24.0, "color": (176, 146, 92)}
TAGS = {"category": "monster", "race": "modron", "creature_type": "construct", "role": "lowest-ranking clockwork soldier",
        "weapons": ["javelin"], "gear": [], "armor": "plate",
        "features": ["spherical body", "single eye", "metal vane wings", "rivets", "ball joints", "meshing gears", "snail"],
        "pose": "halted in mid-step with one foot raised over a snail, left palm up, javelin planted"}


def build():
    return rustmodel.build("modron_monodrone")  # dnd-models/src/models/modron_monodrone.rs

# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/modron_monodrone.py",
#  "items": [
#   {"id": "detail:modron_monodrone", "name": "Modron Monodrone", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["construct"],
#     "environment": ["astral-plane", "laboratory"],
#     "features": ["ball joints", "meshing gears", "metal vane wings", "rivets", "single eye", "snail", "spherical body"],
#     "pose": ["halted in mid-step with one foot raised over a snail, left palm up, javelin planted"],
#     "race": ["modron"],
#     "role": ["lowest-ranking clockwork soldier"],
#     "weapons": ["javelin"]}}
#  ]}
# ///
