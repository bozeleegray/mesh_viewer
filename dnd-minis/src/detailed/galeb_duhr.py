"""Galeb Duhr, Medium, 25 mm base: a boulder that wakes up. It has slept on its hillside long enough for moss to cap
it and a wind-bent pine to root in its crown; now it has got to its feet, beckons with one great open hand, and rests
the other on a small boulder at its side that is just opening its eyes at the call.

Body: one squat, faceted boulder (`Facet`: smooth intersection of random planes round an ellipsoid) that is all face:
a broken slab brow, pebble eyes in deep sockets, a wedge of a nose, a wide cracked mouth with block teeth and a beard
of hanging moss. Stubby legs and heavy arms are stacks of separate faceted stones with clefts at the joints. Cracks
run over the back and sides, and moss is grown on the faces that look up (`_moss`).

Base (rocky): the waking boulder, the bed the sleeper tore itself out of, loose stones, toadstools and grass.

No SRD stat block, so the base is engraved with the name only. Size and the boulder-animating ability are from the
stat block summary at https://www.aidedd.org/monster/galeb-duhr. The sculpt is an original design.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""

from detailkit import rustmodel

META = {"name": "Galeb Duhr", "diam": 25.0, "size": "M", "height": 17.7, "color": (146, 140, 124)}
TAGS = {"category": "monster", "race": "galeb duhr", "creature_type": "elemental", "role": "stone guardian",
        "weapons": ["fists"], "gear": [], "armor": "none",
        "features": ["boulder body", "moss beard", "pine sapling", "waking boulder"], "pose": "beckoning, hand on a waking boulder"}
INFO = {}


def build():
    return rustmodel.build("galeb_duhr", INFO)  # dnd-models/src/models/galeb_duhr.rs


def measure_height(m):
    """Top of the boulder (without the pine) above the base top."""
    return INFO["head_top"]

# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/galeb_duhr.py",
#  "items": [
#   {"id": "detail:galeb_duhr", "name": "Galeb Duhr", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.7, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "environment": ["hills", "mountain", "plane-of-earth"],
#     "features": ["boulder body", "moss beard", "pine sapling", "waking boulder"],
#     "pose": ["beckoning, hand on a waking boulder"],
#     "race": ["galeb duhr"],
#     "role": ["stone guardian"],
#     "weapons": ["fists"]}}
#  ]}
# ///
