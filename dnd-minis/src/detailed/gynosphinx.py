"""Gynosphinx, Large, 50 mm base: a lion-bodied sphinx with the serene head of a woman and great
feathered wings, crouched watchful on a desert ruin with one forepaw raised, her calm face framed by a
heavy fall of braided hair under a jewelled circlet with a rearing cobra on the brow.

Body, legs, paws, tail and feathered wings on the Androsphinx kit (itself on the Griffon / Manticore / Lion
kit, scaled x1.9 onto the 50 mm base): the lion's forepaws (the left raised), hind paws and tufted tail; the
Griffon's feathered wings raised half open. Head: a woman's composed face (a fine brow, almond eyes, a
straight slender nose, full lips, a rounded chin), no beard; a circlet with a central jewel and a uraeus;
long beaded braids falling over the chest and a mass of hair down the back of the neck (the mane-lock
texture of the Manticore, read here as hair).

Base (rocky): a desert ruin with a broken obelisk carved with glyph bands, a boulder, a bone and pebbles.

Engraved HP 136 (SRD 5.1 Gynosphinx).

Conventions: millimetres, Z up, the sphinx faces -Y, x > 0 is its left side.
"""
import math
import numpy as np

from detailkit.sdf import Cone
from detailed.canine import _n
from detailed.mummy import Band
from detailkit import rustmodel

META = {"name": "Gynosphinx", "diam": 50.0, "size": "L", "height": 34.0, "color": (196, 168, 118)}
TAGS = {"category": "monster", "race": "sphinx", "creature_type": "monstrosity", "role": "guardian",
        "weapons": ["claws", "spells"], "gear": ["circlet", "uraeus", "obelisk"], "armor": "none",
        "features": ["feathered wings", "human head", "braided hair", "lion body"], "pose": "crouched watchful, forepaw raised"}
INFO = {}


def feather_wing_ops(sx, sh):
    """Feathered wing: arm bones, coverts, secondaries and a fan of primaries. Returns ops."""
    z = lambda x, y, zz: sh + np.array([sx * x, y, zz])  # noqa: E731
    el, wr, hd = z(2.6, 1.4, 1.5), z(5.0, 0.8, 3.1), z(6.9, 0.2, 4.6)
    span = _n(hd - wr)
    nrm = _n(np.cross(span, np.array([0, 1.0, -0.6]))) * sx
    back = _n(np.cross(nrm, span)) * sx
    if back[1] < 0:
        back = -back
    ops = [("add", Cone(sh, el, 0.62, 0.48), 0.3), ("add", Cone(el, wr, 0.48, 0.38), 0.2), ("add", Cone(wr, hd, 0.38, 0.28), 0.15)]
    hh = 0.17
    for i in range(9):  # primaries
        t = i / 8
        root = hd + (wr - hd) * t * 0.9
        ph = math.radians(8 + 70 * t)
        d = _n(span * math.cos(ph) + back * math.sin(ph))
        L = 3.8 - 1.0 * t
        ops.append(("add", Band(root + d * L * 0.5 + nrm * 0.04 * i, nrm, L * 0.5, 0.5, hh, side=d), 0.05))
    for i in range(7):  # secondaries along the forearm
        t = i / 6
        root = wr + (el - wr) * t
        d = _n(back - span * 0.15)
        L = 3.1 - 0.4 * t
        ops.append(("add", Band(root + d * L * 0.5 - nrm * 0.04 * i, nrm, L * 0.5, 0.55, hh, side=d), 0.05))
    for i in range(3):  # tertials by the body
        root = el + (sh - el) * (i / 3)
        d = _n(back + np.array([0, 0, -0.3]))
        ops.append(("add", Band(root + d * 1.2, nrm, 1.3, 0.55, hh, side=d), 0.05))
    for a, b in ((sh, el), (el, wr), (wr, hd)):  # coverts over the arm
        m = (a + b) / 2 + back * 0.8
        ops.append(("add", Band(m, nrm, float(np.linalg.norm(b - a)) * 0.6, 1.1, hh + 0.12, side=_n(b - a)), 0.3))
    return ops


def build():
    return rustmodel.build("gynosphinx", INFO)  # dnd-models/src/models/gynosphinx.rs


def measure_height(m):
    """Top of the shoulder blades above the base top (wings, head and tail excluded)."""
    return INFO["top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gynosphinx.py",
#  "items": [
#   {"id": "detail:gynosphinx", "name": "Gynosphinx", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/gynosphinx.jpg", "hp": 136, "armor_class": 17, "challenge": 11.0, "stat_block": "Gynosphinx (SRD 5.1)", "engraved": "HP 136",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["slashing"],
#     "environment": ["desert", "ruins"],
#     "features": ["braided hair", "feathered wings", "human head", "lion body"],
#     "gear": ["circlet", "obelisk", "uraeus"],
#     "immunity": ["psychic"],
#     "origin": ["egyptian", "greek"],
#     "pose": ["crouched watchful, forepaw raised"],
#     "race": ["sphinx"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["guardian"],
#     "weapons": ["claws", "spells"]}}
#  ]}
# ///
