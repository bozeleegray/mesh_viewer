"""Arcanaloth, Medium, 25 mm base: a jackal-headed fiend scholar who deals in secrets and binding contracts, looking up
from an open ledger with the quill already on the page and a knowing half-snarl.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`), hidden by two robes modelled as one solid: a pleated
inner robe and an open, heavier over-robe with a raised border, bell sleeves, a scalloped shoulder cape, a sash with a scroll case, and an amulet.
Head built here: long parted muzzle with teeth, lidded eyes, tall cupped ears (one ringed) and a layered ruff. A brush
of a tail sweeps out from under the hem.

Hands: the clawed left hand carries the ledger from below; the right hand holds a long plume whose nib rests on the page.

Base (flagstone): a stack of books under a guttering candle, sealed scrolls and an unrolled contract with its wax seal.

Arcanaloth has no stat block in SRD 5.1 or 5.2, so the base carries the name only. The sculpt is original.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import numpy as np

from detailed.canine import _n
from detailed.folk import Torus
from detailkit import config, rustmodel
from detailkit.sdf import Cone, Ellipsoid, Sphere, rot_matrix

META = {"name": "Arcanaloth", "diam": 25.0, "size": "M", "height": 27.4, "color": (128, 92, 74)}
TAGS = {"category": "monster", "race": "yugoloth", "creature_type": "fiend", "role": "spellcaster",
        "weapons": ["claws", "spells"], "gear": ["ledger", "quill", "robes", "amulet", "scrolls", "books"], "armor": "none",
        "features": ["jackal head", "tall ears", "fangs", "claws", "bushy tail", "bell sleeves"],
        "pose": "writing in an open ledger, looking up"}
INFO = {}


def _book(B, hw, hh, t):
    """Open book in frame B (x across, y up the page, z out of the page); hw page width, hh half height, t thickness."""
    ops = [("add", B.box((0, 0, -0.1), (0.55, hh + 0.2, 0.45), 0.2), 0.0)]
    for sx in (-1, 1):
        R = rot_matrix(0, -sx * 11, 0)
        o = R @ np.array([sx * hw / 2, 0, 0])
        ops += [("add", B.box(o, (hw / 2 + 0.2, hh + 0.25, config.fdm_pick(0.36, 0.56)), 0.12, R), 0.05),
                ("add", B.box(o + R @ np.array([0, 0, 0.3 + t / 2]), (hw / 2, hh, t / 2 + 0.15), 0.12, R), 0.03),
                ("add", B.ell(o + R @ np.array([-sx * hw * 0.12, 0, 0.3 + t]), (hw * 0.4, hh * 0.98, 0.32), R), 0.15)]
        for j in range(5):                                                        # lines of writing
            y = hh * (0.66 - 0.33 * j)
            x1 = hw * (0.78 if j != 4 else 0.5)
            z = 0.3 + t + 0.28
            a, b = (R @ np.array([sx * x, y, z]) for x in ((0.24 * hw, x1) if sx > 0 else (x1, 0.24 * hw)))
            ops.append(("sub", B.cone(a, b, 0.15), 0.04))
        for dz in config.fdm_pick((0.38, 0.72), ()):                                                   # page edges
            a, b = (R @ np.array([sx * (hw + 0.05), y, dz]) for y in (-hh, hh))
            ops.append(("sub", B.cone(a, b, 0.09), 0.03))
    return ops


def _scroll(a, b, r):
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = _n(b - a)
    ops = [("add", Cone(a, b, r), 0.0)]
    for e, s in ((a, -1), (b, 1)):
        ops += [("sub", Sphere(e + d * s * (r + 0.55), r * 0.95), 0.05), ("add", Sphere(e + d * s * r * 0.35, r * 0.42), 0.05)]
    m = (a + b) / 2
    ops.append(("add", Torus(m, d, r + 0.02, config.fdm_pick(0.22, 0.32)), 0.05))
    ops.append(("add", Ellipsoid(m + (0, 0, r), (0.6, 0.6, 0.35)), 0.06))
    return ops


def build():
    return rustmodel.build("arcanaloth", INFO)  # dnd-models/src/models/arcanaloth.rs


def measure_height(m):
    """Top of the skull above the base top (ears excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/arcanaloth.py",
#  "items": [
#   {"id": "detail:arcanaloth", "name": "Arcanaloth", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 27.4, "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["abyss", "nine-hells"],
#     "features": ["bell sleeves", "bushy tail", "claws", "fangs", "jackal head", "tall ears"],
#     "gear": ["amulet", "books", "ledger", "quill", "robes", "scrolls"],
#     "pose": ["writing in an open ledger, looking up"],
#     "race": ["yugoloth"],
#     "role": ["spellcaster"],
#     "weapons": ["claws", "spells"]}}
#  ]}
# ///
