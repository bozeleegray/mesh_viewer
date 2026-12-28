"""Half-Elf Sorcerer, Medium, 25 mm base: a young half-elf sorcerer in a casting stance on a flagstone floor.

Pose: left foot forward and turned out, right foot back, weight forward, chest and head turned toward
the casting side. The right arm is thrown out forward with an open, spread hand; from its palm a round,
jagged lightning bolt strikes the floor (three forks, a few crackle sparks at the palm, a scorch burst
at the strike point); the left hand holds a short carved wand pointing forward-down. Head: a young
half-elf face with short pointed ears and long hair blown up, back and sideways by the magic: 34 tapered,
flattened locks over the crown all streaming the same way, hugging the scalp and lifting at their pointed
tips (they were round tousled clumps), and 11 broad locks down the back, the lowest resting on the upper back. Robe: a folded under-robe and a slightly larger open outer coat with
a rolled edge whose hem is swept back and sideways by the wind, a stiff standing collar open in front,
billowing sleeves with hollow, turned cuffs and long drapes, a sash with a knot and two wind-blown
tails. An arcane ring with twelve raised runes is fused to the hem and held on the floor by three
flame-like wisps. Soft shoes.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailed.canine import _n
from detailkit import rustmodel
from detailkit.sdf import Func

META = {"name": "Half-Elf Sorcerer", "diam": 25.0, "size": "M", "height": 31.5, "color": (126, 118, 140)}
TAGS = {"category": "hero", "race": "half-elf", "creature_type": "humanoid", "role": "sorcerer",
        "weapons": ["wand"], "gear": ["sash", "arcane ring"], "armor": "none", "features": ["pointed ears",
        "long hair", "robe", "coat", "lightning", "magic effect"], "pose": "casting"}
INFO = {}


def build():
    return rustmodel.build("half_elf_sorcerer", INFO)  # dnd-models/src/models/half_elf_sorcerer.rs


# used by other Python models

def collar_shell(base, axis, fwd, h, r0, r1, th, cut_deg):
    """Standing collar: frustum shell round `axis` from base, radius r0 -> r1 over h, wall th, with a
    front sector of 2 * cut_deg cut away (toward fwd)."""
    base, axis = np.asarray(base, float), _n(axis)
    fw = _n(np.asarray(fwd, float) - axis * (np.asarray(fwd, float) @ axis))
    sd = np.cross(axis, fw)
    cc = math.cos(math.radians(cut_deg))

    def fn(X, Y, Z):
        dx, dy, dz = X - base[0], Y - base[1], Z - base[2]
        t = dx * axis[0] + dy * axis[1] + dz * axis[2]
        pu = dx * fw[0] + dy * fw[1] + dz * fw[2]
        pv = dx * sd[0] + dy * sd[1] + dz * sd[2]
        r = np.sqrt(pu * pu + pv * pv)
        rc = r0 + (r1 - r0) * np.clip(t / h, 0, 1)
        d = np.abs(r - rc) - th / 2
        d = np.maximum(d, np.maximum(-t, t - h))
        cosang = pu / np.maximum(r, 1e-6)
        return np.maximum(d, (cosang - cc) * 1.5)

    e = r1 + h + 1.0
    return Func(fn, base - e, base + e), fw, sd


def wedge_w(Z, z_waist, z_top, z_hem):
    """Width of the open front of the outer coat: narrow at the chest, 2 mm at the waist, 3 mm at the hem."""
    up = 0.5 + 2.1 * np.clip((z_top - Z) / (z_top - z_waist), 0, 1)
    dn = 2.6 + 0.8 * np.clip((z_waist - Z) / (z_waist - z_hem), 0, 1.2)
    return np.where(Z > z_waist, up, dn)


def measure_height(m):
    """Crown of the skull above the base top."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sorcerer.py",
#  "items": [
#   {"id": "detail:half_elf_sorcerer", "name": "Half-Elf Sorcerer", "kind": "hero", "size": "M", "base_mm": 25.0, "height_mm": 31.5, "preview": "dnd-minis/previews/detail/half_elf_sorcerer.jpg", "hp_note": "Player character", "engraved": "Player character",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "environment": ["any"],
#     "features": ["coat", "lightning", "long hair", "magic effect", "pointed ears", "robe"],
#     "gear": ["arcane ring", "sash"],
#     "pose": ["casting"],
#     "race": ["half-elf"],
#     "role": ["sorcerer"],
#     "weapons": ["wand"]}}
#  ]}
# ///
