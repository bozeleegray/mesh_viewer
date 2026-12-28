"""Death Knight Aspirant (#1118), Medium, 25 mm base: a knight in the hour of the black oath, no longer alive and not
yet a death knight.

- Pose: down on the right knee inside a ritual circle, both gauntlets on the grip of a sword driven through the
  flagstones, the bare head lifted to whatever is answering.
- Head: the right half is still a man, gaunt, with an ear and lank hair; the left half has already gone to bare skull,
  with an ember in the socket. The edge between them is torn.
- Harness: a breastplate embossed with a ribcage, plackart, fauld over mail, laminated pauldrons (iron thorns have burst
  through the left one), couters, flared gauntlets, winged poleyns, ridged greaves, lapped sabatons.
- Oath: a chain runs from the right wrist to a ring in the floor; two souls wind up the blade from the cracks.
- Cape: from both shoulders down the back, pooled over the trailing foot, its hem in tatters.
- Base: flagstones with the circle and its runes cut in them, burning candles, the helm he has taken off, a skull.

FDM: thicker chain, thorns, souls and cape; runes, teeth and the finest relief left out.

No SRD stat block, so the base carries the name only. The sculpt is an original design. The plate primitives (shell,
dome, lapped fingers) are those of the Death Knight; the harness, pose and head are its own.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. Heights are above the base top.
"""
import numpy as np
from scipy.ndimage import map_coordinates

from detailkit import rustmodel
from detailkit.sdf import Func

META = {"name": "Death Knight Aspirant", "diam": 25.0, "size": "M", "height": 19.0, "color": (122, 120, 134)}
TAGS = {"category": "monster", "race": "death knight", "creature_type": "undead", "role": "warrior",
        "weapons": ["longsword"], "gear": ["cape", "oath chain", "helm"], "armor": "plate",
        "features": ["half skull face", "burning eye", "ribcage breastplate", "iron thorns", "tattered cape",
                     "rising souls", "ritual circle", "candles"],
        "pose": "kneeling on one knee, both hands on a sword driven into a ritual circle, head raised"}
INFO = {}


class Sampled(Func):
    """A finished field as a primitive. Still used by the Knight (and through it the Berserker)."""

    def __init__(self, g):
        def fn(X, Y, Z):
            X, Y, Z = np.broadcast_arrays(X, Y, Z)
            c = np.stack([(q.ravel() - lo) / g.h for q, lo in zip((X, Y, Z), g.lo)])
            return map_coordinates(g.d, c, order=1, mode="nearest").reshape(X.shape)
        super().__init__(fn, g.lo + 0.4, g.lo + g.h * (g.n - 1) - 0.4)


def build():
    return rustmodel.build("death_knight_aspirant", INFO)  # dnd-models/src/models/death_knight_aspirant.rs


def measure_height(m):
    """Crown of the head above the base top (the thorns rise beside it)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/death_knight_aspirant.py",
#  "items": [
#   {"id": "detail:death_knight_aspirant", "name": "Death Knight Aspirant", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["plate"],
#     "creature_type": ["undead"],
#     "environment": ["ruins", "tomb"],
#     "features": ["burning eye", "candles", "half skull face", "iron thorns", "ribcage breastplate", "rising souls", "ritual circle", "tattered cape"],
#     "gear": ["cape", "helm", "oath chain"],
#     "pose": ["kneeling on one knee, both hands on a sword driven into a ritual circle, head raised"],
#     "race": ["death knight"],
#     "role": ["warrior"],
#     "weapons": ["longsword"]}}
#  ]}
# ///
