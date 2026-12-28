"""Pegasus, Large, 50 mm base: the winged horse of Greek myth on Mount Helicon, rearing over the spring its hoof has
just struck from the rock. The Hippocrene, the "horse's spring" of the Muses, leaps after the striking hoof.

Detail pass: sculpted from scratch (it was the Horse kit at a trot with the Griffon's small wings, on a bare base).
- Body: rearing on bent hind legs, neck arched, head turned and tucked, mouth open; shoulder, forearm, barrel,
  quarter and gaskin muscles, tendons and hocks, feathered fetlocks, hooves with coronets.
- Wings: full-sized and raised, on a muscled arm that grows out of the shoulder; slotted primaries, secondaries,
  three rows of coverts on both faces and small feathers rolled over the leading edge.
- Mane and tail: wind-blown locks. The tail falls to the rock behind and braces the figure.
- Base: ledged rock split by the blow, a crescent hoofprint, the water surging up to the right forehoof out of a
  double splash crown in a rippled pool, and the Muses' lyre with a sprig of laurel.

Engraved HP 59 (SRD 5.1 Pegasus).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
from detailkit import rustmodel

META = {"name": "Pegasus", "diam": 50.0, "size": "L", "height": 44.0, "color": (236, 234, 228)}
TAGS = {"category": "monster", "race": "pegasus", "creature_type": "celestial", "role": "mount",
        "weapons": ["hooves"], "gear": [], "armor": "none",
        "features": ["feathered wings", "flowing mane", "horse", "spring", "lyre"],
        "pose": "rearing over a spring, wings raised"}
INFO = {}


def build():
    return rustmodel.build("pegasus", INFO)  # dnd-models/src/models/pegasus.rs


def measure_height(m):
    """Top of the poll above the base top (wings excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/pegasus.py",
#  "items": [
#   {"id": "detail:pegasus", "name": "Pegasus", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "preview": "dnd-minis/previews/detail/pegasus.jpg", "hp": 59, "armor_class": 12, "challenge": 2.0, "stat_block": "Pegasus (SRD 5.1)", "engraved": "HP 59",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "damage": ["bludgeoning"],
#     "environment": ["astral-plane", "feywild", "forest", "grassland", "hills", "mountain"],
#     "features": ["feathered wings", "flowing mane", "horse", "lyre", "spring"],
#     "origin": ["greek", "roman"],
#     "pose": ["rearing over a spring, wings raised"],
#     "race": ["pegasus"],
#     "role": ["mount"],
#     "weapons": ["hooves"]}}
#  ]}
# ///
