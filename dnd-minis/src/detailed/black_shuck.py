"""Black Shuck, Large, 50 mm base: the great black dog of East Anglian folklore, on the day it is best remembered for. On 4 August
1577 it broke into Holy Trinity, Blythburgh, in a thunderstorm, killed two of the congregation, brought the steeple
down through the roof, and left its claw marks burnt into the church door. Here it stalks out over that door, head
low and jaws open.

Body: lofted sections (`loft.Loft`) for the barrel, neck and skull, with separate muscles over the shoulder, forearm,
thigh and gaskin, and a trace of ribs under the coat. Eyes as big as saucers, a wrinkled muzzle, a full set of fangs and
a lolling tongue; the face is meshed on a finer grid than the rest and set into it.
Coat: every lock is a flat, S-curved blade (`loft.lock`): ruff, raised hackles, belly fringe, breeches and brush.

Base: the oak church door, torn off its hinges, with two rakes of four scorched claw marks; the bell from the fallen
steeple, cracked; a leaning headstone with a winged death's head; masonry and churchyard grass.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailed.canine import _n
from detailed.loft import Loft, cord
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Cone, Ellipsoid, Local, rot_matrix

META = {"name": "Black Shuck", "diam": 50.0, "size": "L", "height": 21.0, "color": (92, 94, 106)}
TAGS = {"category": "monster", "race": "black shuck", "creature_type": "fiend", "role": "omen",
        "weapons": ["bite", "claws"], "gear": [], "armor": "none",
        "features": ["saucer eyes", "shaggy", "gaunt", "raised hackles", "church door", "scorched claw marks",
                     "fallen bell", "gravestone"],
        "pose": "stalking, head low, jaws open"}
INFO = {}


def build():
    return rustmodel.build("black_shuck", INFO)  # dnd-models/src/models/black_shuck.rs


# used by other Python models

def _paw(f, wr, c, yaw, s=1.0):
    """A big splayed paw: c is the middle of the sole. `s` scales it."""
    a = math.radians(yaw)
    F, S = np.array([math.sin(a), -math.cos(a), 0]), np.array([math.cos(a), math.sin(a), 0])
    up = np.array([0, 0, 1.0])
    f.add(Cone(wr, c + up * 1.15 * s - F * 0.4, 1.2 * s, 1.35 * s), k=0.5)
    f.add(Ellipsoid(c + up * 0.85 * s, (1.75 * s, 1.75 * s, 0.95 * s), rot_matrix(0, 0, yaw)), k=0.5)
    for k, spread, L in ((-1.5, -0.3, 1.35), (-0.5, -0.09, 1.85), (0.5, 0.09, 1.85), (1.5, 0.3, 1.35)):
        d = _n(F + S * spread)
        r = c + S * k * 0.98 * s + F * 0.3 * s
        kn = r + d * L * 0.45 * s + up * 1.35 * s
        tip = r + d * L * s + up * 0.62 * s
        f.add(Cone(r + up * 1.0 * s, kn, 0.84 * s, 0.9 * s), k=0.22)
        f.add(Cone(kn, tip, 0.88 * s, 0.78 * s), k=0.12)
        cl = tip + d * 0.35 * s + up * 0.18 * s
        rt = config.fdm_pick(0.2, 0.42)
        f.add(cord([cl, cl + d * 0.75 * s + up * 0.08, cl + d * 1.3 * s - up * 0.65 * s], [0.46, max(rt, 0.38), rt]), k=0.08)


def _head(f, L):
    """Head in the frame L (x its left, -y toward the nose)."""
    P, up = L.p, L.R[:, 2]
    row = lambda y, z, w, a, b: (*P((0, y, z)), w * L.s, a * L.s, b * L.s)  # noqa: E731
    f.add(Loft([row(2.2, 0.0, 2.0, 1.6, 2.0), row(0, 0.25, 2.6, 1.9, 2.3), row(-2.0, 0.25, 2.3, 1.6, 2.0), row(-3.5, -0.1, 1.85, 1.5, 1.45),
                row(-5.4, -0.3, 1.62, 1.35, 1.25), row(-7.1, -0.35, 1.6, 1.3, 1.25), row(-8.1, -0.45, 1.2, 1.05, 0.95)], up, n=18), k=0.7)
    # lower jaw, swung open about the corner of the mouth
    J = Local(P((0, -0.6, -1.5)), L.R @ rot_matrix(33, 0, 0), L.s)
    jp = lambda y, z, w, a, b: (*J.p((0, y, z)), w * L.s, a * L.s, b * L.s)  # noqa: E731
    f.add(Loft([jp(0.8, 0.0, 2.1, 0.9, 1.3), jp(-1.6, -0.3, 1.85, 0.6, 1.35), jp(-4.0, -0.4, 1.5, 0.55, 1.1), jp(-5.9, -0.4, 1.38, 0.55, 1.0), jp(-7.0, -0.3, 1.0, 0.5, 0.8)], up, n=16), k=0.5)
    f.sub(J.ell((0, -4.0, 0.42), (0.92, 3.0, 0.5)), k=0.15)  # floor of the mouth
    f.sub(L.ell((0, -4.6, -1.75), (0.95, 2.9, 0.42)), k=0.15)  # palate
    f.sub(L.cone((0, -1.6, -1.7), (0, -4.0, -2.3), 0.85, 0.9), k=0.3)  # throat
    tr = config.fdm_pick(0.17, 0.36)
    for sx in (-1, 1):
        f.add(L.ell((sx * 1.75, -0.9, -0.95), (0.85, 1.75, 1.35)), k=0.5)  # jaw muscle
        f.add(L.cone((sx * 2.25, -0.8, -0.1), (sx * 1.6, -3.4, -0.25), 0.55, 0.4), k=0.35)  # cheekbone
        # flews: the upper lip, folded back off the teeth and joined to the lower one behind them
        f.add(cord([P(q) for q in ((sx * 1.62, -2.2, -2.3), (sx * 1.78, -3.4, -1.7), (sx * 1.68, -5.0, -1.4), (sx * 1.58, -6.9, -1.45), (sx * 0.95, -8.15, -1.2))], [0.42, 0.45, 0.45, 0.5, 0.4]), k=0.22)
        f.add(cord([P((sx * 1.62, -2.2, -2.3))] + [J.p(q) for q in ((sx * 1.62, -3.0, 0.1), (sx * 1.42, -4.8, 0.08), (sx * 1.2, -6.2, 0.08))], [0.42, 0.36, 0.33, 0.3]), k=0.2)
        # wrinkles up the side of the muzzle
        for j in range(4):
            y = -4.1 - 0.85 * j
            f.sub(cord([P((sx * x, y + dy, z)) for x, dy, z in ((0.25, 0.25, 1.15 - 0.05 * j), (1.0, 0.0, 0.8), (1.6, 0.15, 0.1), (1.7, 0.5, -0.6))], [0.12, 0.22, 0.22, 0.1]), k=0.18)
        # teeth
        for y, l, r in ((-7.4, 1.95, 0.5), (-6.3, 0.75, 0.36), (-5.4, 0.9, 0.4), (-4.45, 1.0, 0.43), (-3.5, 0.8, 0.4)):
            x = 1.22 if y > -7.0 else 1.08
            f.add(L.cone((sx * x, y, -1.35), (sx * (x + 0.05), y + 0.12 * l, -1.55 - l), r, tr), k=0.05)
        for y, l, r in ((-6.35, 1.75, 0.46), (-5.3, 0.75, 0.36), (-4.4, 0.85, 0.38), (-3.5, 0.75, 0.36)):
            x = 1.14 if y > -6.0 else 0.92
            f.add(J.cone((sx * x, y, 0.0), (sx * (x + 0.05), y + 0.1, 0.2 + l), r, tr), k=0.05)
        for x in (0.22, 0.62):
            f.add(L.cone((sx * x, -8.0 + 0.4 * x, -1.2), (sx * x, -8.05 + 0.4 * x, -1.95), 0.27, max(tr, 0.2)), k=0.04)
            f.add(J.cone((sx * x * 0.85, -7.05 + 0.4 * x, 0.0), (sx * x * 0.85, -7.05 + 0.4 * x, 0.6), 0.26, max(tr, 0.2)), k=0.04)
        # saucer eye: socket, great domed ball, lids, burning ring and pupil
        e = np.array([sx * 1.42, -2.75, 0.78])
        a = _n(np.array([sx * 0.62, -1.0, 0.18]))
        f.sub(L.ell(e + a * 0.5, (1.15, 1.0, 1.05)), k=0.3)
        f.add(L.sphere(e, 1.02), k=0.0)
        v = _n(np.array([0, 0, 1.0]) - a * a[2])
        w = np.cross(a, v)
        circ = lambda r, d, n=17: [P(e + a * d + r * (w * math.cos(q) + v * math.sin(q))) for q in np.linspace(0, 2 * math.pi, n)]  # noqa: B023,E731
        f.add(cord(circ(0.98, 0.32), [0.25] * 17), k=0.14)
        f.sub(cord(circ(0.5, 0.9), [0.13] * 17), k=0.05)
        # brow: heavy, drawn down to the nose
        f.add(L.cone((sx * 1.55, -1.2, 1.25), (sx * 0.55, -3.6, 1.35), 0.5, 0.42), k=0.6)
        # nostril
        f.add(L.ell((sx * 0.5, -8.25, 0.3), (0.62, 0.65, 0.58)), k=0.2)
        f.sub(L.ell((sx * 0.62, -8.85, 0.27), (0.27, 0.36, 0.23), rot_matrix(0, sx * 25, 0)), k=0.06)
        # ears laid back, the left one torn
        b, tip = np.array([sx * 1.75, 0.6, 1.5]), np.array([sx * 3.5, 4.0, 3.3])
        ax, op = _n(tip - b), _n(np.array([sx * 0.75, -0.9, 0.6]))
        op = _n(op - ax * (op @ ax))
        wd, ln = np.cross(ax, op), np.linalg.norm(tip - b)
        th = config.fdm_pick(0.42, 0.58)
        q = lambda t, dz=0.0: b + ax * ln * t + op * (dz - 0.3 * math.sin(math.pi * t))  # noqa: B023,E731
        f.add(Loft([(*P(q(t)), th, k, k) for t, k in zip(np.linspace(0, 1, 5), (1.15, 1.3, 1.1, 0.8, config.fdm_pick(0.35, 0.58)))], L.R @ wd, n=16, blade=True), k=0.25)
        f.sub(Loft([(*P(q(t, th + 0.2)), 0.36, k, k) for t, k in zip(np.linspace(0.08, 0.8, 4), (0.75, 0.85, 0.65, 0.4))], L.R @ wd, n=12, blade=True), k=0.15)
        if sx > 0:
            f.sub(L.cone(q(0.62) + wd * 1.5, q(0.55) + wd * 0.35, 0.62, 0.2), k=0.05)
    f.sub(L.cone((0, -8.95, 0.1), (0, -8.45, -1.2), 0.14), k=0.08)  # philtrum
    f.sub(L.cone((0, -0.6, 2.3), (0, -3.6, 1.35), 0.2, 0.25), k=0.4)  # furrow between the brows
    # tongue: up out of the floor, over the teeth on its left and hanging
    f.add(Loft([(*J.p(q), t, w, w) for q, t, w in (((0, -1.6, 0.2), 0.45, 0.7), ((0.05, -3.6, 0.5), 0.36, 0.9), ((0.25, -5.7, 0.95), 0.32, 0.95), ((0.5, -7.5, 0.7), 0.32, 1.05),
                                                   ((0.8, -8.1, -0.5), 0.33, 1.1), ((0.95, -7.9, -1.8), 0.33, 0.8))], L.R[:, 0], n=26, blade=True), k=0.06)


def measure_height(m):
    """Top of the skull above the base top (ears and hackles excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/black_shuck.py",
#  "items": [
#   {"id": "detail:black_shuck", "name": "Black Shuck", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 21.0, "preview": "dnd-minis/previews/detail/black_shuck.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["tomb"],
#     "features": ["church door", "fallen bell", "gaunt", "gravestone", "raised hackles", "saucer eyes", "scorched claw marks", "shaggy"],
#     "origin": ["britannic"],
#     "pose": ["stalking, head low, jaws open"],
#     "race": ["black shuck"],
#     "region": ["east anglian"],
#     "role": ["omen"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
