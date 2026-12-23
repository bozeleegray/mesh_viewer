"""Lamassu, Large, 50 mm base: the winged, human-headed guardian of the gates of Assyria, striding
forward on a palace pavement, great feathered wings swept up and back from its shoulders, a calm,
bearded man's face under a tall horned crown, its long beard and mane dressed in rows of tight curls.

Body on the Horse kit (`horse.horse_ops`, neck=False) as the powerful striding beast body, with a thick
neck added rising to the head. Wings: the Gynosphinx's feathered wings (`gynosphinx.feather_wing_ops`)
scaled up (`vrock._scaled`), swept back. Head: a broad man's face (heavy brow, almond eyes, a strong
straight nose, full lips), a long rectangular beard of stacked curl rows, a mane of curls falling behind,
and a tall cylindrical crown bound by three pairs of horns curving round it and a rosette band.

Base (flagstone): the gate pavement with a carved rosette tile and a low threshold step.

Mythological guardian (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.gynosphinx import feather_wing_ops
from detailed.horse import horse_ops
from detailed.solar import _Rot
from detailed.vrock import _scaled

META = {"name": "Lamassu", "diam": 50.0, "size": "L", "height": 44.0, "color": (196, 176, 136)}
TAGS = {"category": "monster", "race": "lamassu", "creature_type": "celestial", "role": "guardian",
        "weapons": ["hooves"], "gear": ["horned crown"], "armor": "none",
        "features": ["feathered wings", "human head", "curled beard", "horned crown"], "pose": "striding"}
HEAD_TOP = None


def build(seed=705):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.13)
    rf = config.r_feature
    s = 1.3
    y0 = 3.6
    S = lambda q: np.array([q[0] * s, y0 + q[1] * s, H + q[2] * s])  # noqa: E731
    ops, info = horse_ops(H, raise_fore=-1, s=s, y0=y0, neck=False)
    # thick neck rising forward to the head
    nb, hcen = S((0, -8.4, 17.6)), S((0, -12.4, 26.4))
    ops.append(("add", Cone(nb, hcen - np.array([0, -1.0, 2.4]), 3.6, 2.6), 1.2))
    ops.append(("add", Ellipsoid(S((0, -9.6, 20.6)), np.array([3.2, 2.8, 3.6])), 1.0))  # dewlap / throat
    # wings swept up and back
    for sx in (-1, 1):
        sh = S((sx * 2.4, -5.4, 19.8))
        w = feather_wing_ops(sx, np.zeros(3))
        Rw = rot_matrix(-20, 0, 0)
        ops += _scaled([(op, _Rot(p, Rw), k) for op, p, k in w], sh, 2.1)
        ops.append(("add", Ellipsoid(sh, np.array([1.8, 2.4, 1.6])), 0.8))  # wing root
    f = field_from_ops(ops, h, pad=6.0)
    # head
    hc = hcen
    Rh = rot_matrix(8, 0, 0)
    P = lambda q: hc + Rh @ np.asarray(q, float)  # noqa: E731
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float), Rh)  # noqa: E731
    f.add(E((0, 0.3, 0.4), (2.4, 2.7, 2.6)), k=0.4)  # cranium
    f.add(E((0, -1.2, -0.6), (2.0, 1.6, 2.0)), k=0.6)  # face
    f.add(E((0, -2.6, 0.8), (1.7, 0.55, 0.4)), k=0.3)  # heavy brow
    f.add(Cone(P((0, -2.9, 0.6)), P((0, -3.4, -0.6)), 0.38, 0.5), k=0.2)  # straight nose
    f.add(E((0, -2.75, -1.25), (0.75, 0.32, 0.25)), k=0.15)  # full lips
    for sx in (-1, 1):
        f.sub(E((sx * 0.8, -2.7, 0.3), (0.5, 0.3, 0.26)), k=0.08)  # almond sockets
        f.add(Sphere(P((sx * 0.8, -2.55, 0.28)), 0.3), k=0.04)
    # long rectangular beard of stacked curl rows
    f.add(Box(P((0, -2.4, -3.6)), np.array([1.9, 0.9, 2.2]), 0.4, Rh), k=0.4)
    for row in range(5):
        for col in range(5):
            q = P((-1.6 + 0.8 * col, -3.25, -1.9 - 0.85 * row))
            f.add(Sphere(q, 0.42), k=0.05)  # curls
    # mane of curls behind the head
    for row in range(4):
        for col in range(6):
            a = math.pi * (0.15 + 0.7 * col / 5)
            q = P((math.cos(a) * 2.6, 1.2 + math.sin(a) * 1.0, -0.4 - 1.0 * row))
            f.add(Sphere(q, 0.5), k=0.08)
    # tall horned crown
    cb = P((0, 0.2, 2.6))
    f.add(Cone(cb, cb + Rh @ np.array([0, 0, 4.2]), 2.3, 2.3), k=0.1)
    f.add(Torus(cb + Rh @ np.array([0, 0, 4.0]), Rh @ np.array([0, 0, 1.0]), 2.3, rf(0.5)), k=0.05)  # rim
    for j in range(8):  # rosette band
        a = 2 * math.pi * j / 8
        f.add(Sphere(cb + Rh @ np.array([math.cos(a) * 2.3, math.sin(a) * 2.3, 3.4]), 0.35), k=0.03)
    for z in (0.6, 1.6, 2.6):  # three pairs of horns curving round the crown
        for sx in (-1, 1):
            pts = [cb + Rh @ np.array([sx * 0.4, 2.2, z]), cb + Rh @ np.array([sx * 2.2, 1.0, z + 0.1]),
                   cb + Rh @ np.array([sx * 2.4, -1.0, z + 0.3]), cb + Rh @ np.array([sx * 1.0, -2.4, z + 0.5])]
            for a, b in zip(pts[:-1], pts[1:]):
                f.add(Cone(a, b, 0.42, 0.36), k=0.08)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(hc[2] + 2.7 - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # rosette tile and threshold step
    gops = []
    rc = np.array([-14.0, -12.0, H + 0.2])
    gops.append(("add", Box(rc, np.array([3.4, 3.4, 0.3]), 0.1, rot_matrix(0, 0, 20)), 0.05))
    for j in range(8):
        a = 2 * math.pi * j / 8
        gops.append(("add", Ellipsoid(rc + np.array([math.cos(a) * 1.4, math.sin(a) * 1.4, 0.35]), (0.7, 0.4, 0.2), rot_matrix(0, 0, math.degrees(a))), 0.05))  # petals
    gops.append(("add", Sphere(rc + np.array([0, 0, 0.45]), 0.5), 0.05))
    gops.append(("add", Box(np.array([0, 19.0, H + 0.6]), np.array([12.0, 2.0, 0.6]), 0.2), 0.05))  # threshold step
    ground = field_from_ops(gops, config.vox(0.12), pad=0.8)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top (crown and wings excluded)."""
    return HEAD_TOP
