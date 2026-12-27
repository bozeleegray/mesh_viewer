"""Umibozu, Large, 50 mm base: the sea monk of Japanese folklore, a vast, smooth, black shape that rises out
of a calm night sea to capsize boats. Its bald dome of a head bears down on a fishing boat; one huge hand has
the boat by the stern and is dragging it under, the other rears out of the swell to strike.

Detail pass:
- Body: every mass goes through `Field.apply_ops`, which widens each window to the blends that reach it. The
  old one-at-a-time blends stopped at the window edges and left ledges across the chest, flanks and back.
- Face: round, bulging eyes under lids that wrap the eyeball and slant to the brow (they were flat plates
  hovering in front of it), and the barest crease for a mouth.
- Water: runnels sheeting down the skull, shoulders and arms, drips under the raised forearm.
- Arms: two, with real hands (palm, thumb, four jointed fingers, slight webs).
- Sea: a heightfield of sharp-crested wavelets heaped up round the body, with ragged foam at the waterline.
- Boat: a lapstrake hull, bow kicked up and stern awash, with thwarts, a snapped mast and a boatman cowering
  under his straw hat. The legend's ladle (it asks for one, to swamp the boat) and a bucket are adrift.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config, rustmodel
from detailkit.sdf import Cone, Ellipsoid, Func, Sphere, frame, smax
from detailed.undead import Tube

META = {"name": "Umibozu", "diam": 50.0, "size": "L", "height": 28.0, "color": (52, 60, 70)}
TAGS = {"category": "monster", "race": "umibozu", "creature_type": "elemental", "role": "omen",
        "weapons": ["slam"], "gear": ["ladle"], "armor": "none",
        "features": ["giant bald head", "glowing eyes", "sea", "boat", "boatman", "grasping hand"],
        "pose": "rising from the sea, dragging a boat under"}
INFO = {}


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


# still used by storm_giant.py; the boat of this figure is in the Rust file
def _boat(c, M, L=7.4):
    """Lapstrake fishing boat in the frame M (u to the bow, v across, w up) about c."""
    wall = config.fdm_pick(0.8, 1.6)

    def fn(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        u, v, w = (M[0, i] * dx + M[1, i] * dy + M[2, i] * dz for i in range(3))
        t = np.clip(u / L, -1.0, 1.0)
        half = 2.75 * np.where(t > -0.2, np.sqrt(np.clip(1.0 - ((t + 0.2) / 1.2) ** 2, 0, 1)), 1.0 - 0.35 * (t + 0.2) ** 2)
        keel = -1.7 + 1.5 * np.clip(t, 0, 1) ** 3  # the forefoot rises to the stem
        top = 1.15 + 1.35 * np.clip(t + 0.1, 0, 2) ** 2 + 0.3 * t * t
        q = np.clip((w - keel) / np.maximum(top - keel, 0.3), 0.0, 1.0)
        lap = 0.16 * (1.0 - np.mod(q * 4.0, 1.0))
        hb = half * q ** 0.42
        out = smax(smax(np.abs(v) - hb - lap, keel - w, 0.1), np.maximum(w - top, np.abs(u) - L), 0.1)
        inn = np.maximum(np.maximum(np.abs(v) - hb + wall, keel + 0.9 - w), np.abs(u + 0.2) - L + wall + 0.2)
        return smax(out, -inn, 0.1) * 0.75
    P = lambda q: c + M @ np.asarray(q, float)  # noqa: E731
    r = config.r_feature
    ops = [("add", Func(fn, c - L - 1.5, c + L + 1.5), 0.0),
           ("add", Tube([P((L * 0.86, 0, -0.4)), P((L * 0.97, 0, 1.2)), P((L * 1.04, 0, 3.4))], config.fdm_pick([0.5, 0.5, 0.42], [0.65, 0.65, 0.6])), 0.12)]  # stem post
    for u in (-1.2, 3.3):  # thwarts
        hw = 2.75 * math.sqrt(1 - ((u / L + 0.2) / 1.2) ** 2) - 0.2
        ops.append(("add", Tube([P((u, -hw, 0.75)), P((u, hw, 0.75))], [config.fdm_pick(0.42, 0.56)] * 2), 0.08))
    m0 = P((1.9, 0, -0.9))
    ops.append(("add", Tube([m0, P((1.75, 0.1, 3.0)), P((1.6, 0.2, 5.0))], [0.5, 0.46, 0.42]), 0.12))  # snapped mast
    for a, b, h in ((0.22, 0.1, 6.1), (-0.2, -0.12, 5.7), (0.0, 0.26, 5.5)):
        ops.append(("add", Cone(P((1.6 + a * 0.5, 0.2 + b * 0.5, 4.7)), P((1.55 + a, 0.2 + b, h)), r(0.3), r(0.2)), 0.05))
    # the boatman, crouched against the forward thwart, his hat tipped back to look up
    k = P((3.7, 0.1, 0.9))
    up = np.array([0, 0, 1.0])
    ops += [("add", Ellipsoid(k + up * 0.5, (0.95, 0.9, 1.35)), 0.15), ("add", Sphere(k + up * 2.0, 0.66), 0.12)]
    for sx in (-1, 1):  # arms flung over the head
        sh = k + up * 1.25 + M[:, 1] * 0.75 * sx
        ops.append(("add", Tube([sh, sh + M[:, 1] * 0.75 * sx + up * 0.5, sh + M[:, 1] * 0.45 * sx + up * 1.55 - M[:, 0] * 0.5], [r(0.36)] * 3), 0.1))
    ax = _n(np.array([0.3, -0.25, 1.0]))
    hc = k + up * 2.35
    for i in range(6):  # conical straw hat, stepped by its courses
        ops.append(("add", Ellipsoid(hc + ax * 0.2 * i, (1.5 - 0.23 * i, 1.5 - 0.23 * i, 0.3), np.stack(frame(ax), 1)), 0.05))
    return ops


def build():
    return rustmodel.build("umibozu", INFO)  # dnd-models/src/models/umibozu.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/umibozu.py",
#  "items": [
#   {"id": "detail:umibozu", "name": "Umibozu", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/umibozu.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "environment": ["water"],
#     "features": ["boat", "boatman", "giant bald head", "glowing eyes", "grasping hand", "sea"],
#     "gear": ["ladle"],
#     "origin": ["japanese"],
#     "pose": ["rising from the sea, dragging a boat under"],
#     "race": ["umibozu"],
#     "role": ["omen"],
#     "weapons": ["slam"]}}
#  ]}
# ///
