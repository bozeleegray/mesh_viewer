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
from detailed.young_dragon import arclen, catmull
from detailkit import rustmodel

META = {"name": "Purple Worm", "diam": 50.0, "size": "L", "height": 44.0, "color": (124, 88, 142)}
TAGS = {"category": "monster", "race": "purple worm", "creature_type": "monstrosity", "role": "burrowing devourer",
        "weapons": ["bite", "tail stinger"], "gear": ["mine track", "pickaxe"], "armor": "none",
        "features": ["segmented body", "three-lobed jaws", "rings of teeth", "collar spikes", "venom stinger",
                     "eyeless"],
        "pose": "erupting through a mine floor, jaws spread over its prey"}
INFO = {}


class Sweep:
    """A spline body: points, radii, arc length and a frame (tangent T, dorsal D, side S) at each point."""

    def __init__(self, ctrl, radii, dorsal, n=12):
        self.P = catmull(ctrl, n)
        self.s = arclen(self.P)
        u = np.linspace(0, len(ctrl) - 1, len(self.P))
        self.r = np.interp(u, np.arange(len(ctrl)), radii)
        T = np.gradient(self.P, axis=0)
        self.T = T / np.linalg.norm(T, axis=1)[:, None]
        hint = np.array([np.interp(u, np.arange(len(ctrl)), np.asarray(dorsal, float)[:, k]) for k in range(3)]).T
        D = hint - self.T * (hint * self.T).sum(1)[:, None]
        self.D = D / np.linalg.norm(D, axis=1)[:, None]
        self.S = np.cross(self.D, self.T)
        self.L = self.s[-1]

    def at(self, s):
        return tuple(np.array([np.interp(s, self.s, A[:, k]) for k in range(3)]) for A in (self.P, self.T, self.D, self.S)) \
            + (float(np.interp(s, self.s, self.r)),)

    def rings(self, pitch):
        """Arc lengths of the segment joints: each segment is `pitch` body radii long."""
        out, s = [0.0], 0.0
        while s < self.L:
            s += max(pitch * float(np.interp(s, self.s, self.r)), 1.3)
            out.append(s)
        return np.array(out)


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
#   {"id": "detail:purple_worm", "name": "Purple Worm", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "preview": "dnd-minis/previews/detail/purple_worm.jpg", "hp": 247, "armor_class": 18, "challenge": 15.0, "stat_block": "Purple Worm (SRD 5.1)", "engraved": "HP 247",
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
