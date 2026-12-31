"""Tizzie-Whizie (#2773), Tiny, 25 mm base: the shy water fairy of Windermere in the English Lake District, with the body of a hedgehog,
the tail of a squirrel, the wings of a bee and a pair of feelers. The boatmen of Bowness took visitors out to look for it, and lured it
with ginger biscuits and warm milk.

- Creature: sits with its soles toward the viewer and holds a cracked ginger biscuit nearly as large as itself, one bite taken. Stuffed
  cheeks, wide eyes, a milk moustache on the long snout, knobbed feelers, quills on head and back, four veined wings, a bushy tail that
  curls over behind it.
- Mug of milk at its left, with a second biscuit dunked in it and a drip down the side.
- Landing net behind the mug, upright in the ground, with a round hole bitten through the mesh.
- Base: lake shore with shingle, grass and crumbs.

FDM: thicker quills, feelers, wings, veins, threads and fingers, fewer quills, locks and threads, wider cracks.

Creature of folklore (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up, it faces -Y; the creature sits at -X, mug and net stand at +X.
"""
from detailkit import rustmodel

META = {"name": "Tizzie-Whizie", "diam": 25.0, "size": "T", "height": 24.9, "color": (142, 108, 78)}
TAGS = {"category": "monster", "race": "tizzie-whizie", "creature_type": "fey", "role": "biscuit thief", "armor": "none",
        "weapons": ["quills", "bite"], "gear": ["ginger biscuit", "mug of milk", "landing net"],
        "features": ["hedgehog quills", "squirrel tail", "bee wings", "feelers", "stuffed cheeks", "milk moustache", "tiny"],
        "pose": "sitting with a bitten ginger biscuit, a hole in the landing net behind it"}
INFO = {}


def build():
    return rustmodel.build("tizzie_whizie", INFO)  # dnd-models/src/models/tizzie_whizie.rs


def measure_height(m):
    """Upper edge of the landing net's hoop above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/tizzie_whizie.py",
#  "items": [
#   {"id": "detail:tizzie_whizie", "name": "Tizzie-Whizie", "kind": "monster", "size": "T", "base_mm": 25.0, "height_mm": 24.9, "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["forest", "hills", "water"],
#     "features": ["bee wings", "feelers", "hedgehog quills", "milk moustache", "squirrel tail", "stuffed cheeks", "tiny"],
#     "gear": ["ginger biscuit", "landing net", "mug of milk"],
#     "origin": ["britannic"],
#     "pose": ["sitting with a bitten ginger biscuit, a hole in the landing net behind it"],
#     "race": ["tizzie-whizie"],
#     "role": ["biscuit thief"],
#     "weapons": ["bite", "quills"]}}
#  ]}
# ///
