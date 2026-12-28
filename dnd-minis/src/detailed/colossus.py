"""Colossus (#1116), on the 50 mm Large base: the bronze giant that carried a harbour's beacon has stepped off its plinth.
One foot still stands in the sea, the other comes down on a harbour tower. It is far larger than its base can show, so the
town and the ships at its feet give the scale.

- Body: a classical statue, bare chest and limbs, built of cast bronze plates: seams round the limbs and the trunk with a
  row of rivets beside each, and a torn-open flank that shows the iron frame inside.
- Head: stern, blank-eyed face, a cap of curls and a crown of sun rays, two of them snapped off.
- Clothing: a belt with a sun buckle, a kilt of straps draped over the raised thigh, a cloak pinned at the left shoulder.
- Hands: the right one holds up the beacon, a fire bowl on a stem; the left one has plucked a war galley out of the water.
- Ground: choppy sea with a splash round the shin and two small boats, a quay, houses, the tower split under the foot.

No stat block in SRD 5.1 or 5.2. The sculpt is an original design: no artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Colossus", "diam": 50.0, "size": "L", "height": 54.0, "color": (134, 172, 154)}
TAGS = {"category": "monster", "race": "colossus", "creature_type": "construct", "role": "harbour titan",
        "weapons": ["fist", "beacon fire"], "gear": ["fire bowl", "war galley", "cloak"], "armor": "none",
        "features": ["bronze plates", "rivets", "torn flank with iron frame", "sun-ray crown", "blank eyes", "strap kilt",
                     "tiny houses", "crushed tower", "boats", "waves"],
        "pose": "stepping out of the sea onto a harbour tower, beacon raised, a galley in the other hand"}
INFO = {}


def build():
    return rustmodel.build("colossus", INFO)  # dnd-models/src/models/colossus.rs


def measure_height(m):
    """Top of the head above the base top (the beacon is higher)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/colossus.py",
#  "items": [
#   {"id": "detail:colossus", "name": "Colossus", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 54.0, "preview": "dnd-minis/previews/detail/colossus.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "environment": ["coast", "ruins", "urban"],
#     "features": ["blank eyes", "boats", "bronze plates", "crushed tower", "rivets", "strap kilt", "sun-ray crown", "tiny houses", "torn flank with iron frame", "waves"],
#     "gear": ["cloak", "fire bowl", "war galley"],
#     "pose": ["stepping out of the sea onto a harbour tower, beacon raised, a galley in the other hand"],
#     "race": ["colossus"],
#     "role": ["harbour titan"],
#     "weapons": ["beacon fire", "fist"]}}
#  ]}
# ///
