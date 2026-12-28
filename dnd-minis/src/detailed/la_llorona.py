"""La Llorona, Medium, 25 mm base: the Weeping Woman of Hispanic American (Latin American) folklore, a vengeful
ghost who roams near bodies of water mourning the children she drowned in the river; whoever hears her crying
suffers misfortune or death. She is caught here in the middle of her wail, wading after them against the current.

Detail pass (modelled from scratch; she was a plain column of a skirt under a dome of a veil):
- Woman: she leans into the river with her head thrown back, a gaunt face with hollow eyes, tears down both cheeks
  and a mouth stretched wide. One hand drags the veil from her face, the other gropes out over the water.
- Gown: wet cloth clinging to the forward thigh, heavy folds winding down from the sash to a hem that spreads on the
  river, with a train drawn out by the current. Trumpet sleeves hang dripping, the reaching one hollow.
- Veil and hair: a mantilla blown back off her head in deep folds with a scalloped hem; long wet locks over
  her breast and shoulder.
- Base: the river parting round her, a bank with reeds, cattails and stones, and what is left of the children:
  a pair of small shoes set side by side by a candle, and a paper boat on the water.

Folklore ghost (no SRD statistics).

Conventions: millimetres, Z up, she faces -Y, x > 0 is her left side.
"""
import math

import numpy as np

from scipy.ndimage import distance_transform_edt
from detailed.canine import _n, _smoothstep
from detailed.loft import Loft, cord
from detailkit import config, rustmodel
from detailkit.sdf import Ellipsoid, Noise2

META = {"name": "La Llorona", "diam": 25.0, "size": "M", "height": 23.0, "color": (214, 216, 220)}
TAGS = {"category": "monster", "race": "la llorona", "creature_type": "undead", "role": "ghost",
        "weapons": [], "gear": ["dress", "veil"], "armor": "none",
        "features": ["long hair", "veil", "wet dress", "wailing", "tears", "river", "reeds", "paper boat", "child's shoes", "candle"],
        "pose": "wading, head thrown back in a wail, dragging off her veil, reaching out"}
WATER = 0.85  # river surface above the base top
TRAIN = math.radians(118)  # bearing of the train, from the front (-Y) toward her left (+X)
INFO = {}


def tube(pts, rs):
    """`cord`, never thinner than 1.05 mm on FDM."""
    return cord(pts, [config.fdm_pick(r, max(r, 0.53)) for r in rs])


def band(rows, side, t=0.27):
    """Flat strip of wet cloth through rows of (x, y, z, half width)."""
    t = config.fdm_pick(t, 0.4)
    return Loft([(*q[:3], t, max(q[3], t), max(q[3], t)) for q in rows], side, n=4 * len(rows), blade=True)


def drip(q, l):
    """Water running off a hem: a short neck and a hanging drop."""
    q = np.asarray(q, float)
    r = config.fdm_pick(0.31, 0.5)
    return Loft([(*(q + (0, 0, z)), a, a, a) for z, a in ((0.4, 0.45), (-0.35 * l, r), (-l, 1.15 * r))], None, n=8, cap=1.0)


def hand(w, d, pn, thumb, fan, curl):
    """Thin, long-fingered hand from the wrist w along d. pn: palm side; thumb: side of the thumb; fan: degrees between
    the fingers; curl: bend of each finger toward the palm, degrees per joint."""
    d = _n(d)
    pn = _n(np.asarray(pn, float) - (np.asarray(pn, float) @ d) * d)
    sd = np.cross(pn, d)
    sd = sd if sd @ np.asarray(thumb, float) > 0 else -sd
    M = np.stack([sd, np.cross(d, sd), d], 1)
    r = config.fdm_pick(0.29, 0.5)
    ops = [("add", Ellipsoid(w + d * 0.72, (0.72, 0.4, 0.92), M), 0.2), ("add", tube([w - d * 0.4, w + d * 0.4], [0.47, 0.5]), 0.2)]
    for i, (L, c) in enumerate(zip((0.94, 1.05, 1.0, 0.82), curl)):
        g = math.radians(fan * (1.5 - i))
        o = d * math.cos(g) + sd * math.sin(g)
        q = [w + d * 0.7 + sd * 0.3 * (1.5 - i), w + d * (1.35 - 0.07 * abs(i - 1)) + sd * 0.38 * (1.5 - i) - pn * 0.08]
        for k, l in enumerate((0.95, 0.72, 0.62)):
            a = math.radians(c * (k + 0.5))
            q.append(q[-1] + L * l * (o * math.cos(a) + pn * math.sin(a)))
        ops.append(("add", cord(q, [0.3, 0.35, r + 0.04, r + 0.02, r]), 0.05))
    q = [w + d * 0.3 + sd * 0.35, w + d * 0.75 + sd * 0.85 + pn * 0.2, w + d * 1.35 + sd * 1.2 + pn * 0.42, w + d * 1.95 + sd * 1.3 + pn * 0.6]
    return ops + [("add", cord(q, [0.36, 0.4, 0.34, r]), 0.12)]


def river(f, H, seed):
    """Current from the front right, parting round everything that stands in it and closing behind."""
    X, Y, Z = f.grid()
    k = int(round((H + 1.0 - f.lo[2]) / f.h))
    dr = (distance_transform_edt(f.d[:, :, k] > 0) * f.h)[:, :, None]
    x, y = np.broadcast_arrays(X[:, :, :1], Y[:, :, :1])
    n1, n2 = Noise2(2.6, seed), Noise2(0.8, seed + 1)
    c, s = math.sin(TRAIN), -math.cos(TRAIN)
    a = -x * s + y * c + 0.55 * n1(x * 0.7, y * 0.7) + 0.9 * np.exp(-(dr / 2.0) ** 2)  # across the flow
    w = WATER + 0.1 * np.sin(a * 2.9 + 1.2 * n1(x * 0.5 + 9, y * 0.5)) + 0.05 * np.sin(a * 6.1 + 2 * n1(x, y + 5)) + 0.07 * n1(x, y + 20)
    w = w + 0.16 * np.cos(dr * 2 * math.pi / 1.25) * np.exp(-dr / 1.6) + 0.22 * np.exp(-(dr / 0.5) ** 2)
    w = w + 0.12 * np.clip(1 - (n2(x, y) / 0.5) ** 2, 0, 1) ** 2 * np.exp(-(dr / 0.9) ** 2)
    w = w * (1 - 0.6 * _smoothstep(9.8, 11.6, np.hypot(x, y)))
    f.d = np.minimum(f.d, 0.8 * (Z - H - w)).astype(np.float32)


def ground_z(f, x, y):
    """Height of the top of field f at (x, y)."""
    z = np.arange(f.lo[2], f.lo[2] + f.h * (f.n[2] - 1), f.h * 0.5)
    d = f.sample(np.stack([np.full_like(z, x), np.full_like(z, y), z], 1))
    i = np.nonzero(d < 0)[0]
    return z[i[-1]] if len(i) else f.lo[2]


def build():
    return rustmodel.build("la_llorona", INFO)  # dnd-models/src/models/la_llorona.rs


def measure_height(m):
    """Top of the head above the base top."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/la_llorona.py",
#  "items": [
#   {"id": "detail:la_llorona", "name": "La Llorona", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 23.0, "preview": "dnd-minis/previews/detail/la_llorona.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["urban", "water"],
#     "features": ["candle", "child's shoes", "long hair", "paper boat", "reeds", "river", "tears", "veil", "wailing", "wet dress"],
#     "gear": ["dress", "veil"],
#     "origin": ["latin american"],
#     "pose": ["wading, head thrown back in a wail, dragging off her veil, reaching out"],
#     "race": ["la llorona"],
#     "role": ["ghost"]}}
#  ]}
# ///
