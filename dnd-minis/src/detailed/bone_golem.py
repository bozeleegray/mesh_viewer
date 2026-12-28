"""Bone Golem, Large, 50 mm base: the dead of a whole catacomb, raised as one body, tearing itself out of the wall they were stacked in.

Detail pass, sculpted from scratch:
- Pose: hunched forward on a fist the size of a man, the other arm thrown up with its claw open; the trailing leg is still
  half in the heap of bones that pours out of the burst wall.
- Body: every limb is a thick sheaf of thigh and shin bones round a core, each with its own knuckle ends, bound with rope at
  the wrists, thigh and shin. A beast's rib cage is packed with skulls that look out between the ribs; skulls make up the
  shoulders, the leading knee and the whole of the planted fist. A bare backbone with tall spines runs from the pelvis to the neck.
- Head: one great skull with ringed bull's horns, the jaw dropped open.
- Relics of those who tried before: a sword driven into its back, a shield split under its fist.
- Base: flagstones cracked round the fist, and an ossuary wall stacked as in the Paris catacombs, thigh-bone ends in courses
  with a row of skulls between them, in a broken stone frame.
In FDM the bones are thicker and fewer, and the ribs are closed by a deeper core.

Generic construct (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import numpy as np

from detailed.canine import _n
from detailed.rusalka import _limb
from detailed.yokai_kit import A, axes
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Ellipsoid, Local, rot_matrix

META = {"name": "Bone Golem", "diam": 50.0, "size": "L", "height": 36.4, "color": (196, 186, 160)}
TAGS = {"category": "monster", "race": "bone golem", "creature_type": "construct", "role": "brute",
        "weapons": ["fists", "claws"], "gear": [], "armor": "none",
        "features": ["bones", "skulls", "horns", "rib cage"],
        "pose": "tearing itself out of an ossuary wall, one fist planted, one claw raised"}
INFO = {}


def build():
    return rustmodel.build("bone_golem", INFO)  # dnd-models/src/models/bone_golem.rs


# used by other figures
def _facing(c, n, s, up=(0, 0, 1.0), roll=0.0):
    """Frame of a skull at c that looks along n."""
    n = _n(A(n))
    up = A(up) if abs(n @ _n(A(up))) < 0.95 else A(0, -1.0, 0.1)
    z = _n(up - n * (up @ n))
    R = np.stack([np.cross(-n, z), -n, z], 1)
    return Local(c, R @ rot_matrix(0, roll, 0), s)


def _long_bone(f, a, b, r, k=0.06, claw=False):
    """A thigh or shin bone: waisted shaft with a pair of knuckles at each end (or a claw at b)."""
    r = max(r, config.fdm_pick(0.36, 0.62))
    d = b - a
    L = float(np.linalg.norm(d))
    M = axes(d)
    f.add(_limb([a, a + d * 0.25, a + d * 0.75, b], [r * 1.2, r * 0.92, r * 0.92, 0.3 if claw else r * 1.2], 4), k=k)
    for e, s in ((a, 1), (b, -1)):
        if claw and s < 0:
            continue
        for q in (-1, 1):
            f.add(Ellipsoid(e + M[:, 0] * q * r * 0.8 + M[:, 2] * s * min(0.2 * r, L / 9), (r * 1.05, r * 1.25, r * 1.2), M), k=0.08)


def measure_height(m):
    """Top of the skull above the base top (horns and the raised claw excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/bone_golem.py",
#  "items": [
#   {"id": "detail:bone_golem", "name": "Bone Golem", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.4, "preview": "dnd-minis/previews/detail/bone_golem.jpg", "hp_note": "Construct", "engraved": "Construct",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "environment": ["tomb"],
#     "features": ["bones", "horns", "rib cage", "skulls"],
#     "pose": ["tearing itself out of an ossuary wall, one fist planted, one claw raised"],
#     "race": ["bone golem"],
#     "role": ["brute"],
#     "weapons": ["claws", "fists"]}}
#  ]}
# ///
