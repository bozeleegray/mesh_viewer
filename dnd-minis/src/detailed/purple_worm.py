"""Purple Worm, Gargantuan in the SRD, on the 50 mm Large base like the other Huge and larger figures: a
tunnelling giant erupting through the floor of an abandoned mine, its head arched over the prey below.

Built here:
- Body: one swept tube with relief in body coordinates (arc length, angle round the body): overlapping ring
  segments, thick armour bands over the back, soft doubled wrinkles on the belly, a row of breathing pores along
  each flank and a keel of blunt knobs down the spine.
- Head: eyeless; a collar of backswept digging spikes, then three armoured jaw lobes opening round a throat
  ringed with inward-pointing teeth.
- A loop of the body arching back out of the ground behind, and the tail rising beside it with a venom bulb
  and a hooked stinger.
- Mine floor: heaved slabs and rubble round each breach, a broken track (rails and sleepers) snapped upward by
  the eruption, a dropped pickaxe and a few crystals.

Statistics: name, size and hit points (HP 247) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is
an original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailed.canine import _n
from detailed.undead import tube_chunks
from detailkit import rustmodel

META = {"name": "Purple Worm", "diam": 50.0, "size": "L", "height": 44.0, "color": (124, 88, 142)}
TAGS = {"category": "monster", "race": "purple worm", "creature_type": "monstrosity", "role": "burrowing devourer",
        "weapons": ["bite", "tail stinger"], "gear": ["mine track", "pickaxe"], "armor": "none",
        "features": ["segmented body", "three-lobed jaws", "rings of teeth", "collar spikes", "venom stinger",
                     "eyeless"],
        "pose": "erupting through a mine floor, jaws spread over its prey"}
INFO = {}


def spike(base, d, length, r0, r1, bend=None):
    """A slightly curved horn as cone primitives, bending toward `bend`."""
    d = _n(d)
    b = np.zeros(3) if bend is None else np.asarray(bend, float)
    pts = [base + d * length * t + b * length * t * t for t in (0, 0.35, 0.7, 1.0)]
    rs = np.interp((0, 0.35, 0.7, 1.0), (0, 1), (r0, r1))
    return tube_chunks(pts, list(rs), 6, exact=True)


def build():
    return rustmodel.build("purple_worm", INFO)  # dnd-models/src/models/purple_worm.rs


def measure_height(m):
    """Top of the arched neck above the base top."""
    return INFO["head_top"]

# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/purple_worm.py",
#  "items": [
#   {"id": "detail:purple_worm", "name": "Purple Worm", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "hp": 247, "armor_class": 18, "challenge": 15.0, "stat_block": "Purple Worm (SRD 5.1)", "engraved": "HP 247",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing"],
#     "environment": ["caves", "underdark"],
#     "features": ["collar spikes", "eyeless", "rings of teeth", "segmented body", "three-lobed jaws", "venom stinger"],
#     "gear": ["mine track", "pickaxe"],
#     "pose": ["erupting through a mine floor, jaws spread over its prey"],
#     "race": ["purple worm"],
#     "role": ["burrowing devourer"],
#     "weapons": ["bite", "tail stinger"]}}
#  ]}
# ///
