"""Peluda (#2707), Large, 50 mm base: the Velue, "the shaggy one", of La Ferté-Bernard in France, which was refused a place on the ark
and survived the Flood. It lives by the river Huisne, and the washerwomen have found a use for its quills.

- Beast: the size of an ox, with a serpent's head and tail, the feet of a tortoise and a shaggy coat full of quills. It wears a clothes
  peg on its snout because of the socks, so its cheeks are blown up, its tongue hangs out and its eyes squint at the peg.
- Two lines between its quills: a shirt with a heart sewn on and a striped stocking in front, patched drawers with frilled cuffs behind.
  A nightcap has ended up on the highest quill.
- The tip of the tail, its only weak spot in the legend, wears a darned sock.
- A halfling washerwoman on an upturned tub hangs up the shirt and looks over her shoulder at the beast's face.
- Base: grass and the edge of the river, a washing stone with paddle and soap, suds, a duck, a basket heaped with washing, stones.

FDM: thicker cloth, quill tips, pegs, line and wickerwork, fewer locks, pleats and staves, larger pupils and grooves.

Creature of legend (no SRD statistics). The sculpt is an original design: no published artwork or miniature was used as a reference.

Conventions: millimeters, Z up; it stands along X with its head at -X, turned toward -Y.
"""
from detailkit import rustmodel

META = {"name": "Peluda", "diam": 50.0, "size": "L", "height": 26.2, "color": (104, 140, 78)}
TAGS = {"category": "monster", "race": "peluda", "creature_type": "dragon", "role": "reluctant drying rack", "armor": "none",
        "weapons": ["quills", "bite", "tail"], "gear": ["clothes peg", "washing line", "washtub", "laundry basket"],
        "features": ["quills", "shaggy coat", "serpent's head", "tortoise feet", "forked tongue", "halfling washerwoman", "duck"],
        "pose": "standing still with a peg on its snout while the washing is hung on its quills"}
INFO = {}


def build():
    return rustmodel.build("peluda", INFO)  # dnd-models/src/models/peluda.rs


def measure_height(m):
    """Top of the nightcap above the base top."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/peluda.py",
#  "items": [
#   {"id": "detail:peluda", "name": "Peluda", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 26.2, "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "environment": ["forest", "grassland", "swamp", "water"],
#     "features": ["duck", "forked tongue", "halfling washerwoman", "quills", "serpent's head", "shaggy coat", "tortoise feet"],
#     "gear": ["clothes peg", "laundry basket", "washing line", "washtub"],
#     "origin": ["french"],
#     "pose": ["standing still with a peg on its snout while the washing is hung on its quills"],
#     "race": ["peluda"],
#     "role": ["reluctant drying rack"],
#     "weapons": ["bite", "quills", "tail"]}}
#  ]}
# ///
