"""Shadow (new monster), Medium, 25 mm base: an undead silhouette of living darkness peeling up off
a crypt floor, gaunt and stooped, reaching forward with long clawed hands to drain the strength of
the living. Printed solid, darkness is told as form: a featureless smoky body whose edges fray into
drifting wisps, and its own flat shadow still lying on the floor behind it, which it rises out of.

Body: a gaunt, elongated humanoid (Gnoll lean-arm kit, `gnoll.lean_arm_ops`, `raised_claw_hand`)
with a narrow hunched trunk, the head thrust forward on a long neck; arms too long, both reaching
forward, the left higher, fingers splayed and hooked. A smooth, faceless head with two hollow eye
sockets and a pale ember point in each. Below the waist the body has no legs: it thins and twists
down into three smoke tendrils that run back along the floor and merge into the flat cast shadow.

Surface: a low, soft smoke noise over the whole body (fBm displacement), and wisps peeling off the
shoulders, elbows, the back of the head and the trailing edge of the arms, each a thin curling
tube drifting back and up.

Floor (flagstone, a crypt): the cast shadow, a raised flat silhouette of a man lying on the stones
behind, joined to the tendrils at its feet; a guttered candle stub with a drip of wax, a fallen
silver holy symbol, and a scatter of bone fragments.

Engraved HP 16 (SRD 5.1 Shadow).

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailed.canine import _n
from detailkit import config, rustmodel
from detailkit.sdf import Ellipsoid

META = {"name": "Shadow", "diam": 25.0, "size": "M", "height": 26.0, "color": (96, 98, 108)}
TAGS = {"category": "monster", "race": "shadow", "creature_type": "undead", "role": "drainer",
        "weapons": ["claws"], "gear": ["candle", "holy symbol", "bones"], "armor": "none",
        "features": ["smoke", "wisps", "eye embers", "cast shadow", "faceless", "claws"],
        "pose": "rising, reaching"}
INFO = {}


def _ribbon(f, p0, d, up, L, sign=1.0, w0=0.95, n=26, curl=1.0, twist=0.6):
    """A flat smoke ribbon peeling off at p0: it drifts along d, then rolls up at its tip like a
    scroll (turning about the axis across d and up). Built as a chain of flattened ellipsoids,
    wide across the curl axis, a printable sheet thick."""
    d, up = _n(d), _n(up)
    ax = _n(np.cross(d, up) + 1e-6)
    th = config.fdm_pick(0.34, 0.76)
    wmin = config.fdm_pick(0.34, 0.76)
    head, p = d.copy(), np.asarray(p0, float)
    ds = L / n
    for i in range(n):
        t = i / (n - 1)
        a = sign * ds * curl * (0.2 + 3.2 * t ** 2)  # curvature rises toward the tip
        c, sn = math.cos(a), math.sin(a)
        head = _n(head * c + np.cross(ax, head) * sn + ax * np.dot(ax, head) * (1 - c))
        q = p + head * ds
        tw = twist * t
        wdir = _n(ax * math.cos(tw) + np.cross(head, ax) * math.sin(tw))
        ndir = _n(np.cross(head, wdir))
        M = np.stack([wdir, ndir, head], 1)
        w = max(wmin, w0 * (1 - t) ** 0.5 + 0.32 * t)
        f.add(Ellipsoid((p + q) / 2, (w, th, ds * 0.9 + th), M), k=0.12)
        p = q


def build():
    return rustmodel.build("shadow", INFO)  # dnd-models/src/models/shadow.rs


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/shadow.py",
#  "items": [
#   {"id": "detail:shadow", "name": "Shadow", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 26.0, "hp": 16, "armor_class": 12, "challenge": 0.5, "stat_block": "Shadow (SRD 5.1)", "engraved": "HP 16",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["necrotic"],
#     "environment": ["caves", "ruins", "shadowfell", "tomb", "underdark", "urban"],
#     "features": ["cast shadow", "claws", "eye embers", "faceless", "smoke", "wisps"],
#     "gear": ["bones", "candle", "holy symbol"],
#     "immunity": ["necrotic", "poison"],
#     "pose": ["rising, reaching"],
#     "race": ["shadow"],
#     "resistance": ["acid", "bludgeoning", "cold", "fire", "lightning", "piercing", "slashing", "thunder"],
#     "role": ["drainer"],
#     "vulnerability": ["radiant"],
#     "weapons": ["claws"]}}
#  ]}
# ///
