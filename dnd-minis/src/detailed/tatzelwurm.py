"""Tatzelwurm, Medium, 25 mm base: the "clawed worm" of Alpine folklore rearing from a scree slope, a
thick, scaly serpent body coiled over the rocks behind it, two stout clawed forelegs braced on a boulder,
and a hissing cat's head: ears flattened back, jaws wide on long fangs.

Body: one tube along a spline (`undead.Tube`), thick at the shoulders and tapering to the tail tip,
coiled once round a boulder, with belly scutes (raised bands on the underside) and rows of overlapping
back scales (flattened discs). Forelegs: short, muscular, with a bent elbow and a broad paw with four
hooked claws. Head: a broad cat skull with a short muzzle, round eyes with slit pupils, ears laid back,
whisker pads, an open mouth with two long upper fangs and lower fangs.

Base (rocky): alpine scree: a boulder, flat stones, and two edelweiss flowers.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Sphere, field_from_ops, rot_matrix
from detailed.canine import FlatCone, _n
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.magma_mephit import crust_fn
from detailed.undead import Tube, spline

META = {"name": "Tatzelwurm", "diam": 25.0, "size": "M", "height": 15.0, "color": (120, 110, 84)}
TAGS = {"category": "monster", "race": "tatzelwurm", "creature_type": "monstrosity", "role": "ambusher",
        "weapons": ["bite", "claws"], "gear": [], "armor": "none",
        "features": ["serpent body", "cat head", "forelegs", "scales", "fangs"], "pose": "rearing, hissing"}
HEAD_TOP = None


def build(seed=1779):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.08)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    rock = crust_fn(seed, amp=0.2, crack=0.08, cell=1.4)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 20.0), h)
    bc = np.array([1.6, 3.6, H + 2.2])
    f.add(Displace(Ellipsoid(bc, (4.4, 3.6, 2.8)), rock, 0.3), k=0.0)  # boulder for the coil
    fb = np.array([-0.4, -3.6, H + 1.4])
    f.add(Displace(Ellipsoid(fb, (3.0, 2.2, 1.6)), rock, 0.3), k=0.0)  # boulder the forelegs brace on
    # body: tail tip -> coil round the boulder -> rearing chest
    ctrl = [np.array([8.6, -3.4, H + 0.6]), np.array([7.8, 2.6, H + 1.2]), np.array([4.6, 8.4, H + 2.4]),
            np.array([-2.6, 7.6, H + 2.6]), np.array([-4.8, 2.2, H + 3.2]), np.array([-2.4, -0.6, H + 5.4]),
            np.array([0.0, -1.6, H + 8.6]), np.array([0.2, -3.0, H + 11.2])]
    Q = spline(ctrl, 8)
    n = len(Q)
    rr = [0.45 + 1.85 * (i / (n - 1)) ** 0.55 for i in range(n)]
    f.add(Tube(Q, rr), k=0.3)
    for i in range(4, n - 3, 2):  # belly scutes and back scales
        d = _n(Q[i + 1] - Q[i - 1])
        up = _n(np.array([0, 0, 1.0]) - d * d[2])
        if abs(d[2]) > 0.8:
            up = _n(np.array([0, 1.0, 0]) - d * d[1])
        f.add(Torus(Q[i] - up * rr[i] * 0.25, d, rr[i] * 0.9, rf(0.28)), k=0.06)
        for sg in (-0.6, 0.0, 0.6):
            side = np.cross(d, up)
            nrm = _n(up + side * sg)
            q = Q[i] + nrm * rr[i] * 0.98
            f.add(_FlatEllipse(q, d, np.cross(nrm, d), nrm, rr[i] * 0.42, rr[i] * 0.32, config.fdm_pick(0.2, 0.28)), k=0.04)
    chest = Q[-6]
    # forelegs braced on the front boulder
    for sx in (-1, 1):
        sh = chest + np.array([sx * 1.6, -0.6, -0.6])
        el = sh + np.array([sx * 1.6, -0.8, -2.4])
        paw = np.array([sx * 1.6 - 0.4, -4.4, H + 3.0])
        f.add(Tube([sh, el, paw], [1.05, 0.8, 0.7]), k=0.3)
        f.add(Ellipsoid(el, (0.9, 0.9, 1.1)), k=0.3)
        f.add(Ellipsoid(paw + np.array([0, -0.3, -0.1]), (0.95, 1.1, 0.5)), k=0.2)
        for a in (-30, -10, 10, 30):
            d = rot_matrix(0, 0, a) @ np.array([0, -1.0, 0])
            c0 = paw + d * 0.9 + np.array([0, 0, -0.1])
            f.add(Tube([c0, c0 + d * 0.5 + np.array([0, 0, -0.2]), c0 + d * 0.7 + np.array([0, 0, -0.7])], [rf(0.3), rf(0.25), rf(0.2)]), k=0.03)  # hooked claws
    # cat head
    hc = Q[-1] + np.array([0, -1.0, 0.6])
    Rh = rot_matrix(-15, 0, 10)
    P = lambda q: hc + Rh @ np.asarray(q, float)  # noqa: E731
    f.add(Ellipsoid(hc, (2.2, 2.0, 1.8), Rh), k=0.5)  # broad skull
    f.add(Ellipsoid(P((0, -1.6, -0.6)), (1.3, 1.0, 0.9), Rh), k=0.3)  # short muzzle
    for sx in (-1, 1):
        f.add(Ellipsoid(P((sx * 0.55, -2.3, -0.5)), (0.6, 0.45, 0.45), Rh), k=0.15)  # whisker pads
        f.add(Sphere(P((sx * 0.9, -1.4, 0.55)), 0.48), k=0.05)  # round eyes
        f.sub(Cone(P((sx * 0.9, -1.9, 0.95)), P((sx * 0.9, -1.9, 0.15)), rf(0.1), rf(0.1)), k=0.02) if not config.FDM else None  # slit pupils
        b0, tip = P((sx * 1.3, 0.4, 1.2)), P((sx * 2.6, 1.6, 1.3))
        f.add(FlatCone(b0, tip, 0.85, rf(0.2), config.fdm_pick(0.6, 0.8), side=Rh @ np.array([0, 0, 1.0]), rr=0.2), k=0.15)  # ears laid back
        f.add(Cone(P((sx * 0.5, -2.2, -1.0)), P((sx * 0.5, -2.25, -2.0)), rf(0.32), rf(0.2)), k=0.03)  # long upper fangs
        f.add(Cone(P((sx * 0.45, -1.9, -2.2)), P((sx * 0.45, -2.0, -1.6)), rf(0.26), rf(0.2)), k=0.02)  # lower fangs
    f.sub(Ellipsoid(P((0, -1.9, -1.3)), (0.85, 0.9, 0.55), Rh), k=0.08)  # open mouth
    f.add(Ellipsoid(P((0, -1.4, -2.2)), (0.9, 0.8, 0.35), Rh), k=0.2)  # dropped lower jaw
    f.add(Sphere(P((0, -2.65, -0.15)), 0.35), k=0.05)  # nose
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    HEAD_TOP = float(hc[2] + 1.8 - H)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m_fig = max(parts, key=lambda q: q.volume())
    # scree, edelweiss
    gops = []
    for _ in range(9):
        c = rng.uniform(-9.5, 9.5, 2)
        if np.hypot(*c) > 10.0:
            continue
        r = rng.uniform(0.6, 1.2)
        gops.append(("add", Displace(Ellipsoid((c[0], c[1], H + 0.15), (r * 1.4, r, r * 0.4), rot_matrix(0, 0, rng.uniform(0, 180))), rock, 0.1), 0.15))
    for c in ((-7.0, -6.0), (6.6, -7.2)):
        b = np.array([c[0], c[1], H])
        gops.append(("add", Cone(b, b + np.array([0, 0, 1.4]), 0.25, 0.22), 0.03))
        for k_ in range(6):
            a = 2 * math.pi * k_ / 6
            d = np.array([math.cos(a), math.sin(a), 0.15])
            gops.append(("add", Cone(b + np.array([0, 0, 1.45]), b + np.array([0, 0, 1.45]) + d * 0.95, 0.3, rf(0.2)), 0.04))  # star petals
        gops.append(("add", Sphere(b + np.array([0, 0, 1.6]), 0.35), 0.03))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top (ears excluded)."""
    return HEAD_TOP
