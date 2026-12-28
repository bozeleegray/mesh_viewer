"""Abura-sumashi, Small, 25 mm base: the oil-presser of the Kusazumi pass on Amakusa in Japanese folklore, said to be the
ghost of an oil thief. An old woman crossing the pass told her grandchild that a thing dangling an oil bottle used to come
out here. "It still does!" said a voice, and there it was.

Second detail pass, sculpted from scratch; it joins the best of the two versions made for #73 (#1671 and #1674):
- Pose: sprung out onto a boulder of the pass, leaning over its edge on a gnarled staff and dangling the stolen oil
  bottle by its cord in the traveller's face; the oil runs out of the tipped neck and splashes on the path.
- Head: a big, lopsided potato with dents, warts and shoots opening their leaves; one eye popping, the other squinting
  under a heavy brow, a bulbous nose, jug ears and a wide crooked grin with a few teeth left.
- Dress: a straw raincoat (mino) of four layered tiers flaring behind it, a plaited straw collar with a knotted cord,
  straw over the shoulders of its sleeves, a straw skirt hung from a rope under a bare pot belly, and straw sandals.
- Base: the paved pass road with the boulder, a crooked, mossy marker stone, mountain grass, and what the travellers
  dropped when they ran: a burst paper lantern on its stick, a sandal and, behind the boulder, a sedge hat.
In FDM the straw, fingers and grass are fewer and thicker, and the finest creases, ribs and carving are left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailed.canine import _n
from detailed.rusalka import _limb
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Ellipsoid, Sphere

META = {"name": "Abura-sumashi", "diam": 25.0, "size": "S", "height": 19.9, "color": (176, 150, 100)}
TAGS = {"category": "monster", "race": "abura-sumashi", "creature_type": "fey", "role": "thief",
        "weapons": ["staff"], "gear": ["straw raincoat", "straw skirt", "straw sandals", "oil bottle", "gnarled staff"], "armor": "none",
        "features": ["potato head", "sprouting eyes", "crooked grin", "pot belly", "pouring oil", "boulder", "stone pass marker",
                     "dropped lantern", "dropped straw hat", "lost sandal"],
        "pose": "leaning off a boulder on a staff, dangling a stolen bottle of lamp oil"}
INFO = {}


def build():
    return rustmodel.build("abura_sumashi", INFO)  # dnd-models/src/models/abura_sumashi.rs


# used by other figures
def _grip(f, wr, axis, c, rp, turn):
    """Fist round a pole of radius rp through c along axis; turn: +1 or -1, the way the fingers close."""
    pick = config.fdm_pick
    ax = _n(axis)
    u = wr - c
    u = _n(u - ax * float(u @ ax))
    v = np.cross(ax, u) * turn
    r = pick(0.5, 0.58)
    f.add(_limb([wr, wr * 0.4 + (c + u * (rp + 0.6)) * 0.6], [0.95, 1.05]), k=0.3)
    f.add(Ellipsoid(c + u * (rp + 0.6) + v * 0.25, (1.35, 0.8, 0.75), np.stack([ax, np.cross(u, ax), u], 1)), k=0.3)

    def arc(z, a0, a1, rr, rad):
        P = [c + ax * z + (u * math.cos(a) + v * math.sin(a)) * rr for a in np.linspace(math.radians(a0), math.radians(a1), 6)]
        f.add(_limb(P, rad, 3), k=0.05)
        for q in (1, 3):
            f.add(Sphere(P[q], max(rad[q] * 1.14, 0.3)), k=0.05)  # knuckles
    for i in range(4):
        z = (1.5 - i) * pick(0.86, 0.95)
        arc(z, 30, (255, 270, 262, 240)[i], rp + r * 0.75, [r, r * 1.08, r, r, r * 0.94, r * 0.8])
    arc(1.5 * 0.86 + 0.75, -10, -165, rp + r * 0.8, [r * 1.1, r * 1.15, r * 1.05, r, r, r * 0.85])


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/abura_sumashi.py",
#  "items": [
#   {"id": "detail:abura_sumashi", "name": "Abura-sumashi", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 19.9, "preview": "dnd-minis/previews/detail/abura_sumashi.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["mountain"],
#     "features": ["boulder", "crooked grin", "dropped lantern", "dropped straw hat", "lost sandal", "pot belly", "potato head", "pouring oil", "sprouting eyes", "stone pass marker"],
#     "gear": ["gnarled staff", "oil bottle", "straw raincoat", "straw sandals", "straw skirt"],
#     "origin": ["japanese"],
#     "pose": ["leaning off a boulder on a staff, dangling a stolen bottle of lamp oil"],
#     "race": ["abura-sumashi"],
#     "role": ["thief"],
#     "weapons": ["staff"]}}
#  ]}
# ///
