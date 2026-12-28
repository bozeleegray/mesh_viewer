"""Lighthouse Keeper (#1693), Medium NPC, 25 mm base: an old woman on the gallery of her lighthouse, braced against a
gale, a storm lantern held high in her right hand, the left cupped at her mouth as she calls out to a ship.

The wind blows from her right front to her left rear (`WIND`), and everything loose follows it: the skirt of the storm
coat is pressed against her right leg and streams off her left, a front flap and a back tail (`Flap`) fly out, her
grey braid whips behind her and the lantern swings on its bail.

Coat: an elliptical profile swept up a leaning centre line (`Coat`), folds that deepen on the lee side, a buttoned
front that parts over the thighs, a turned-up collar, belt and turned-back cuffs. A brass spyglass is pushed through the
belt. Head: an aged, shouting face under a ribbed knitted cap with a rolled edge.

Lantern: a round fount, a globe with a flame and guard wires, two side tubes, a vented cap, a bail.

Base (gallery): two rings of dressed stones, a curved section of iron railing behind her with a gull bracing
on the top rail, a coil of rope and an oil can.

Townsfolk NPC; the SRD has no lighthouse keeper, so the base carries the Commoner stand-in (HP 4).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side. V(x, y, z) takes z above the base top.
"""
import math
import numpy as np

from detailkit import rustmodel
from detailkit.sdf import Func, smax

META = {"name": "Lighthouse Keeper", "diam": 25.0, "size": "M", "height": 27.1, "color": (92, 108, 124)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "lighthouse keeper",
        "weapons": ["none"], "gear": ["storm lantern", "spyglass", "oil can", "rope"], "armor": "none",
        "features": ["old woman", "knitted cap", "storm coat", "braid", "sea boots", "gallery railing", "gull", "wind-blown"],
        "pose": "leaning into the gale, lantern raised, calling out"}
INFO = {}

# used by other figures


class Disc(Func):
    """Flat-ended round section of a turned part, from a to b with radii ra and rb and slightly eased edges."""

    def __init__(self, a, b, ra, rb=None, ease=0.1):
        self.a, self.b, self.ra, self.rb, self.e = np.asarray(a, float), np.asarray(b, float), ra, ra if rb is None else rb, ease
        self.L = float(np.linalg.norm(self.b - self.a))
        self.u = (self.b - self.a) / self.L
        m = max(self.ra, self.rb)
        super().__init__(self._d, np.minimum(self.a, self.b) - m, np.maximum(self.a, self.b) + m)

    def _d(self, X, Y, Z):
        dx, dy, dz = X - self.a[0], Y - self.a[1], Z - self.a[2]
        t = dx * self.u[0] + dy * self.u[1] + dz * self.u[2]
        r = np.sqrt(np.maximum(dx * dx + dy * dy + dz * dz - t * t, 0))
        k = (self.rb - self.ra) / self.L
        side = (r - self.ra - k * np.clip(t, 0, self.L)) / math.sqrt(1 + k * k)
        return smax(side, np.maximum(-t, t - self.L), self.e)


def turned(L, rows):
    """Discs along the z axis of L: rows of (z0, z1, r0, r1)."""
    return [Disc(L.p((0, 0, a)), L.p((0, 0, b)), ra * L.s, rb * L.s) for a, b, ra, rb in rows]


def build():
    return rustmodel.build("lighthouse_keeper", INFO)  # dnd-models/src/models/lighthouse_keeper.rs


def measure_height(m):
    """Top of the cap above the base top."""
    return INFO["crown"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/lighthouse_keeper.py",
#  "items": [
#   {"id": "detail:lighthouse_keeper", "name": "Lighthouse Keeper", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 27.1, "preview": "dnd-minis/previews/detail/lighthouse_keeper.jpg", "hp": 4, "armor_class": 10, "challenge": 0.0, "stat_block": "Commoner (SRD 5.1)", "engraved": "HP 4 (Commoner)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["bludgeoning"],
#     "environment": ["coast"],
#     "features": ["braid", "gallery railing", "gull", "knitted cap", "old woman", "sea boots", "storm coat", "wind-blown"],
#     "gear": ["oil can", "rope", "spyglass", "storm lantern"],
#     "pose": ["leaning into the gale, lantern raised, calling out"],
#     "race": ["human"],
#     "role": ["lighthouse keeper"]}}
#  ]}
# ///
