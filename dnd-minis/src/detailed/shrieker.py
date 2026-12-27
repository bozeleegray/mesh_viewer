"""Shrieker, Medium, 25 mm base: a giant cave fungus, a squat, swollen stalk crowned by a broad,
lumpy cap. Its pale stem is split by a ragged vertical mouth-slit that gapes as it shrieks, sound
rings rippling out across the cave floor. It is ringed by a cluster of lesser toadstools and puffballs.

Detail pass:
- Cap: thrown back off the mouth so the gills show, with an irregular, wavy rim and an inrolled lip that is
  part of the flesh (it was a dome sitting on a plain torus). True hollow underneath with radial gills, every
  other one short. Torn, flattened scabs in rings over the crown: the old warts were probed downward from
  above the cap, and `Field.surface_point` returns the last exit along a ray, so they ended up underneath.
- Stalk: a bowed stem with sinuous fibres, a swollen foot and root cords gripping the rock; a torn veil skirt.
- Mouth: a ragged gash with rolled lips of varying thickness, a ribbed throat and strands of flesh across it.
- Base: the shriek's ripples are three tapering arcs thrown forward of the mouth; bent-stemmed toadstools and
  pored puffballs stand wholly inside the plate (the old ones were sliced flat at its edge); a victim's skull.

Engraved HP 13 (SRD 5.1 Shrieker).

Conventions: millimetres, Z up, its mouth faces -Y, x > 0 is its left side.
"""
import math
import numpy as np
from detailkit import config, rustmodel
from detailkit.sdf import Func, Sphere, frame, smax, smin
from detailed.canine import _n
from detailed.undead import Tube

META = {"name": "Shrieker", "diam": 25.0, "size": "M", "height": 17.0, "color": (196, 170, 150)}
TAGS = {"category": "monster", "race": "shrieker", "creature_type": "plant", "role": "alarm",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["fungus", "mushroom cap", "gills", "mouth slit", "toadstools", "skull"], "pose": "shrieking"}
INFO = {}


class _Local(Func):
    """fn(u, v, w) in the frame R (columns u, v, w) about c, valid within radius r of c."""

    def __init__(self, c, R, fn, r):
        c = np.asarray(c, float)

        def world(X, Y, Z):
            dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
            return fn(*(R[0, i] * dx + R[1, i] * dy + R[2, i] * dz for i in range(3)))
        super().__init__(world, c - r, c + r)


def _rim(a):
    """Cap outline: relative radius at azimuth a, irregular with one deep lobe."""
    return 1.0 + 0.035 * np.sin(2 * a + 0.6) + 0.03 * np.sin(5 * a + 1.9) + 0.018 * np.sin(9 * a)


def _shell(rc, hc, zu, wob=0.0):
    """Cap flesh: the upper part of an ellipsoid (radius rc, height hc), hollowed below into a shallow cone zu
    deep at the rim, which leaves an inrolled lip round the edge."""
    def fn(u, v, w):
        a = np.arctan2(v, u)
        r = np.sqrt(u * u + v * v) / _rim(a)
        w = w - wob * (r / rc) ** 2 * np.sin(3 * a + 0.8)  # the rim rises and falls
        k0 = np.sqrt((r / rc) ** 2 + (w / hc) ** 2)
        k1 = np.sqrt((r / rc ** 2) ** 2 + (w / hc ** 2) ** 2) + 1e-6
        dome = k0 * (k0 - 1.0) / k1
        lip = np.sqrt((r - rc + 0.55) ** 2 + (w + 0.1) ** 2) - 0.75
        under = (zu * np.clip(1.0 - r / rc, 0.0, 1.0) - w) * 0.95
        return smin(smax(dome, under, 0.25), lip, 0.4) * 0.92
    return fn


def _gills(rc, zu, n, w0):
    """Radial gills hanging from the hollow, every other one short, their lower edges level with the lip."""
    def fn(u, v, w):
        a = np.arctan2(v, u)
        r = np.sqrt(u * u + v * v) / _rim(a)
        w = w - 0.45 * (r / rc) ** 2 * np.sin(3 * a + 0.8)
        d = None
        for off, r_in in ((0.0, 0.0), (math.pi / n, 0.62 * rc)):
            t = np.mod(a + off + math.pi / n, 2 * math.pi / n) - math.pi / n
            side = np.abs(t) * r - w0 / 2
            q = np.maximum(np.maximum(side, r_in - r), r - rc + 0.6)
            d = q if d is None else np.minimum(d, q)
        low = -0.12 - 0.5 * np.sin(np.clip(r / rc, 0, 1) * math.pi) - w  # bellied lower edge
        return np.maximum(np.maximum(d, low), w - zu * np.clip(1.0 - r / rc, 0, 1) - 0.5) * 0.9
    return fn


def _toadstool(x, y, H, hh, rc, lean):
    """A lesser toadstool: a bent stem swollen at the foot and a domed cap with a nipple, flat beneath."""
    q = np.array([x, y, H - 0.2])
    d = np.array([lean[0], lean[1], 0.0])
    st = config.r_haft(rc * 0.36)
    top = q + d * 0.6 + np.array([0, 0, hh])
    axis = _n(np.array([lean[0] * 0.5, lean[1] * 0.5, 1.0]))
    ops = [("add", Tube([q, q + d * 0.45 + np.array([0, 0, hh * 0.35]), q + d * 0.7 + np.array([0, 0, hh * 0.7]), top],
                        [st * 1.5, st * 1.1, st, st]), 0.2)]
    M = np.stack(frame(axis), 1)

    def cap(u, v, w):
        r = np.sqrt(u * u + v * v)
        k0 = np.sqrt((r / rc) ** 2 + (w / (rc * 0.85)) ** 2)
        k1 = np.sqrt((r / rc ** 2) ** 2 + (w / (rc * 0.85) ** 2) ** 2) + 1e-6
        return smax(k0 * (k0 - 1.0) / k1, -0.12 * rc - w, 0.2)
    ops.append(("add", _Local(top, M, cap, rc * 1.1), 0.1))
    ops.append(("add", Sphere(top + axis * rc * 0.78, rc * 0.24), 0.25))
    return ops


def build():
    return rustmodel.build("shrieker", INFO)  # dnd-models/src/models/shrieker.rs


def measure_height(m):
    """Top of the cap above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/shrieker.py",
#  "items": [
#   {"id": "detail:shrieker", "name": "Shrieker", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/shrieker.jpg", "hp": 13, "armor_class": 5, "challenge": 0.0, "stat_block": "Shrieker (SRD 5.1)", "engraved": "HP 13",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["plant"],
#     "environment": ["caves", "forest", "swamp", "underdark"],
#     "features": ["fungus", "gills", "mouth slit", "mushroom cap", "skull", "toadstools"],
#     "pose": ["shrieking"],
#     "race": ["shrieker"],
#     "role": ["alarm"],
#     "theme": ["mushroom"]}}
#  ]}
# ///
