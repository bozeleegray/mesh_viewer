"""Basan, Medium, 25 mm base: the fire-breathing rooster of Japanese folklore (Iyo, Shikoku), a great
chicken-like bird with a crimson crest that lives in bamboo groves, comes out at night beating its wings with a
"basa-basa" sound and breathes a ghostly fire that burns nothing. It stands in a bamboo grove with its wings
flared and its neck stretched forward, crowing out a ribbon of cold flame, its huge crest and wattles flaring,
its long sickle tail feathers sweeping behind.

Built directly as one signed-distance field in the 25 mm frame: a heavy rooster body with layered hackle
feathers on the neck, wings half-opened with fanned flight feathers, long arching sickle tail feathers, strong
scaled legs with spurs and splayed toes, a head with a tall serrated crest, hanging wattles, a hooked beak
open, and a ribbon of flame tongues pouring from it; a few bamboo culms with nodes and leaf sprays.

Base (earth): a bamboo grove floor.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.faerie_dragon import _FlatEllipse
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Basan", "diam": 25.0, "size": "M", "height": 18.0, "color": (170, 80, 50)}
TAGS = {"category": "monster", "race": "basan", "creature_type": "monstrosity", "role": "fire breather",
        "weapons": [], "gear": [], "armor": "none",
        "features": ["giant rooster", "ghost fire breath", "crest and wattles", "sickle tail"],
        "pose": "wings flared, neck stretched, breathing a ribbon of flame"}
HEAD_TOP = None


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _feather(f, root, d, side, L, W, k=0.08):
    """A flat, pointed feather blade from root along d, width along side."""
    nrm = _n(np.cross(d, side))
    if config.FDM:  # a round-edged feather: a flat-cut rim is too thin at its edge for FDM
        f.add(Box(root + d * L * 0.5, np.array([L * 0.5, max(W, 0.55), 0.5]), 0.48, np.column_stack([d, side, nrm])), k=k)
        return
    f.add(_FlatEllipse(root + d * L * 0.5, d, side, nrm, L * 0.5, max(W, 0.42), 0.37), k=k)


def _sheet(f, Q, w0, nrm_hint, k=0.12, taper=True, grow=None, box=False):
    """A flat ribbon along path Q, its plane containing Q and lying across nrm_hint; widest at its middle
    (or tapering from w0 at its root), pointed at the tip."""
    th = config.fdm_pick(0.4, 0.56)
    n = len(Q)
    for i in range(n - 1):
        t = i / max(n - 2, 1)
        tg = _n(Q[i + 1] - Q[i])
        nn = _n(np.asarray(nrm_hint, float) - np.dot(nrm_hint, tg) * tg)
        pw = np.cross(nn, tg)
        if grow is not None:  # widening from w0 to grow along its length
            w = w0 + (grow - w0) * t
        else:
            w = max(th, w0 * ((1 - t) ** 0.7 if taper else math.sin(math.pi * min(0.95, 0.12 + 0.88 * t)) ** 0.6))
        seg = float(np.linalg.norm(Q[i + 1] - Q[i]))
        if box:  # an even-thickness plate (an ellipsoid thins toward its ends)
            f.add(Box((Q[i] + Q[i + 1]) / 2, np.array([seg * 0.5 + 0.1, w, th]), th * 0.9, np.column_stack([tg, pw, nn])), k=k)
        else:
            f.add(Ellipsoid((Q[i] + Q[i + 1]) / 2, (seg * 0.75 + th, w, th), np.column_stack([tg, pw, nn])), k=k)


def build(seed=1919):
    global HEAD_TOP
    R, H, R_top = base_dims(META["diam"])
    rf = config.r_feature
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 20.0), config.vox(0.078))
    nz = Noise3(0.6, seed)
    rng = np.random.default_rng(seed)
    G = H + 0.2
    fp = config.fdm_pick
    # ---- bamboo culms with nodes and leaf sprays
    for (x, y, h, lean) in ((-7.6, 4.2, 18.5, -0.15), (-5.4, 6.8, 17.0, 0.05), (7.4, 5.0, 18.0, 0.12)):
        b = np.array([x, y, G - 0.4])
        t = b + np.array([lean * h, 0, h])
        f.add(Cone(b, t, 0.75, 0.62), k=0.1)
        for z in np.arange(2.5, h - 0.5, 2.6):
            p = b + (t - b) * (z / h)
            f.add(Torus(p, _n(t - b), 0.72, fp(0.17, 0.28)), k=0.04)  # nodes
        tip = t
        nl = fp(6, 4)
        for j in range(nl):  # a spray of long, narrow, drooping leaves
            a_ = j * 2 * math.pi / nl + rng.uniform(-0.3, 0.3)
            d = np.array([math.cos(a_), math.sin(a_), 0])
            r0 = tip - np.array([0, 0, 0.5 + fp(0.25, 0.7) * (j % 2)])
            reach = 1.0
            while np.linalg.norm((r0 + d * 2.8 * reach)[:2]) > R_top - 1.0 and reach > 0.45:
                reach -= 0.05  # keep every leaf inside the base's rim (the rim clip would slice it thin)
            d = d * reach
            sd = np.array([-d[1], d[0], 0])
            if config.FDM:  # one straight, drooping capsule per leaf (a bent pair leaves a crevice at the bend)
                f.add(Tube([r0, r0 + d * 2.3 + np.array([0, 0, -0.8])], [0.52, 0.5]), k=0.12)
                continue
            for (p0, p1, b_) in ((r0, r0 + d * 1.6 + np.array([0, 0, 0.1]), 0.42), (r0 + d * 1.4 + np.array([0, 0, 0.1]), r0 + d * 2.6 + np.array([0, 0, -1.1]), 0.34)):
                u = _n(p1 - p0)
                if config.FDM:  # a round leaf: a flat leaf this narrow is all rim, too thin for FDM
                    f.add(Tube([p0, p1], [0.52, 0.5]), k=0.12)
                else:
                    f.add(_FlatEllipse((p0 + p1) / 2, u, sd, _n(np.cross(u, sd)), float(np.linalg.norm(p1 - p0)) * 0.55 + 0.1, b_, 0.3), k=0.1)  # long, narrow, drooping leaf
    for (x, y, a_) in ((-3.4, -6.5, 30), (3.8, -6.0, -60), (-6.0, -1.5, 100), (5.6, -1.0, 160), (1.6, -8.4, 10)):  # fallen leaves on the floor
        d = np.array([math.cos(math.radians(a_)), math.sin(math.radians(a_)), 0])
        if config.FDM:  # a low mound of a leaf, sunk into the floor
            f.add(Ellipsoid(np.array([x, y, G + 0.02]), (1.3, 0.5, 0.42), np.column_stack([d, np.array([-d[1], d[0], 0]), np.array([0, 0, 1.0])])), k=0.15)
        else:
            f.add(_FlatEllipse(np.array([x, y, G + 0.12]), d, np.array([-d[1], d[0], 0]), np.array([0, 0, 1.0]), 1.3, 0.38, 0.3), k=0.1)
    # ---- strong scaled legs with spurs and splayed toes
    bc = np.array([0.3, 0.8, G + 6.6])
    for sx in (-1, 1):
        th = bc + np.array([sx * 1.3, 0.3, -1.6])
        hk = np.array([sx * 1.4, 0.4, G + 2.6])
        ft = np.array([sx * 1.5, -0.2, G + 0.35])
        f.add(Ellipsoid(th, (1.0, 1.2, 1.4)), k=0.4)  # feathered thigh
        f.add(Tube([th, hk, ft], [0.65, fp(0.42, 0.55), fp(0.38, 0.52)]), k=0.25)
        for z in np.linspace(0.2, 0.85, 5):
            f.add(Torus(hk + (ft - hk) * z, _n(ft - hk), fp(0.38, 0.5), fp(0.1, 0.2)), k=0.02)  # leg scales
        f.add(Cone(hk + (ft - hk) * 0.5, hk + (ft - hk) * 0.5 + np.array([sx * 0.2, 0.9, 0.2]), fp(0.25, 0.46), rf(0.2)), k=0.04)  # spur
        for a in (-35, 0, 35):
            r = math.radians(a)
            d = np.array([math.sin(r), -math.cos(r), 0])
            f.add(Tube(spline([ft, ft + d * 1.2, ft + d * 1.8 + np.array([0, 0, -0.25])], 2), [fp(r_, 0.5) for r_ in (0.34, 0.33, 0.32, 0.32, 0.32)]), k=0.06)
        f.add(Cone(ft, ft + np.array([0, 1.0, -0.15]), fp(0.28, 0.48), rf(0.2)), k=0.04)  # hind toe
    # ---- heavy body, hackle feathers, neck stretched forward
    f.add(Displace(Ellipsoid(bc, (2.4, 3.2, 2.4), rot_matrix(-20, 0, 0)), lambda X, Y, Z: 0.05 * nz(X * 3, Y * 3, Z * 3), 0.06), k=0.5)
    nk = spline([bc + np.array([0, -1.8, 1.4]), bc + np.array([0, -3.2, 3.4]), bc + np.array([0, -4.8, 4.4])], 4)
    f.add(Tube(nk, [1.6, 1.45, 1.3, 1.2, 1.1, 1.0, 0.95, 0.9, 0.9]), k=0.5)
    for row in range(3):  # long, pointed, overlapping hackles draping back over the shoulders
        i = 2 + 2 * row
        p = nk[i]
        for j in range(9):
            a_ = math.radians(-160 + 40 * j + 20 * (row % 2))
            out = _n(np.array([math.cos(a_), 0.15, math.sin(a_) * 0.75 + 0.25]))
            d = _n(np.array([0, 1.0, -0.75]) + out * 0.55)
            root = p + out * (1.15 - 0.1 * row)
            _feather(f, root, d, _n(np.cross(d, out)), 2.4 - 0.2 * row, 0.5, k=0.1)
    Rb = rot_matrix(-20, 0, 0)
    br = np.array([2.4, 3.2, 2.4])
    for row in range(6):  # body feathers: overlapping rounded tips in offset rows, pointing back
        el = math.radians(-25 + 16 * row)
        for j in range(12):
            az = (j + 0.5 * (row % 2)) * 2 * math.pi / 12
            q = np.array([math.cos(az) * math.cos(el), math.sin(az) * math.cos(el), math.sin(el)])
            if q[1] < -0.55:
                continue  # leave the breast under the neck smooth
            pl = Rb @ (q * br)
            nrm = _n(Rb @ (q / br))
            back = _n(np.array([0, 1.0, -0.2]) - np.dot(np.array([0, 1.0, -0.2]), nrm) * nrm)
            tilt = _n(nrm + back * 0.3)
            f.add(Ellipsoid(bc + pl + back * 0.2, (0.85, 0.65, fp(0.22, 0.3)), np.column_stack([back, _n(np.cross(tilt, back)), tilt])), k=0.08)
    hc = nk[-1] + np.array([0, -0.6, 0.6])
    f.add(Ellipsoid(hc, (0.95, 1.2, 1.0)), k=0.3)
    cn = _n(np.array([math.sin(math.radians(28)), 0, math.cos(math.radians(28))]))  # the comb flops over to one side
    cs = np.array([0, 1.0, 0])
    cnr = _n(np.cross(cs, cn))
    cth = fp(0.32, 0.47)
    f.add(_FlatEllipse(hc + np.array([0, -0.1, 0.8]) + cn * 0.6, cs, cn, cnr, 1.3, 0.85, cth), k=0.15)  # large, floppy single comb
    for j in range(6):  # its points
        p = hc + np.array([0, -0.85 + 0.38 * j, 0.8]) + cn * (1.2 + 0.25 * math.sin(math.pi * j / 5))
        L = 0.9 + 0.5 * math.sin(math.pi * j / 5)
        f.add(_FlatEllipse(p + cn * L * 0.5 + cs * 0.1 * (j - 2.5), _n(cn + cs * 0.12 * (j - 2.5)), cs, cnr, L * 0.6, 0.34, cth), k=0.1)
    for sx in (-1, 1):  # hanging wattles
        f.add(Ellipsoid(hc + np.array([sx * 0.35, -0.8, -1.0]), (fp(0.35, 0.46), fp(0.3, 0.45), 0.65)), k=0.12)
        e = hc + np.array([sx * 0.75, -0.3, 0.25])
        f.add(Sphere(e, 0.26), k=0.03)
        f.sub(Sphere(e + np.array([sx * 0.15, -0.1, 0]), 0.15 if rf(0.15) == 0.15 else 0.17), k=0.02)
    f.add(Cone(hc + np.array([0, -0.9, 0.15]), hc + np.array([0, -2.0, -0.15]), fp(0.4, 0.52), rf(0.22)), k=0.1)  # upper beak
    f.add(Cone(hc + np.array([0, -0.9, -0.3]), hc + np.array([0, -1.7, -0.75]), fp(0.3, 0.48), rf(0.2)), k=0.08)  # lower beak, open
    HEAD_TOP = float(max(hc[2] + 2.3, G + 18.0) - H)
    # ---- the ribbon of ghostly flame pouring from the beak
    fl = spline([hc + np.array([0, -1.6, -0.3]), hc + np.array([0.5, -3.4, -0.9]), hc + np.array([-0.4, -4.4, -2.2]),
                 hc + np.array([0.6, -5.6, -4.2]), np.array([0.8, -7.4, G + 0.6])], 4)
    nf = len(fl)
    f.add(Tube(fl, [0.42 + 0.3 * i / (nf - 1) for i in range(nf)]), k=0.2)  # the stream's core (also a support)
    _sheet(f, fl, 0.5, np.array([1.0, 0, 0]), k=0.2, grow=2.0, box=True)  # the broad ribbon of flame itself, widening away from the beak
    for i in range(1, nf - 1):  # flickering tongues licking upward off the ribbon, longer away from the beak
        t = i / (nf - 1)
        d = _n(fl[i + 1] - fl[i - 1])
        side = _n(np.cross(d, np.array([0, 0, 1.0])))
        sg = 1 if i % 2 else -1
        ph = 1.3 * i
        L = 0.9 + 2.0 * t + 0.4 * math.sin(ph)
        out = _n(side * sg * 0.55 + np.array([0, 0, 1.0]) + d * 0.35)
        bend = side * sg * 0.45 * math.sin(ph + 1.0) + d * 0.3
        Q = spline([fl[i], fl[i] + out * L * 0.45, fl[i] + out * L * 0.8 + bend, fl[i] + out * L + bend * 1.8 + d * 0.3], 2)
        _sheet(f, Q, 0.55 + 0.55 * t, np.cross(out, d) + side * 0.3, k=0.18)
    # ---- wings half-opened, fanned flight feathers
    for sx in (-1, 1):
        sh = bc + np.array([sx * 2.0, -0.8, 1.2])
        wr = sh + np.array([sx * 2.6, 0.8, 1.6])
        f.add(Tube([sh, wr], [0.9, 0.55]), k=0.4)
        f.add(_FlatEllipse((sh + wr) / 2 + np.array([0, 0.8, -0.6]), _n(wr - sh), np.array([0, 0.4, -1.0]), _n(np.cross(_n(wr - sh), np.array([0, 0.4, -1.0]))), 1.8, 1.4, fp(0.35, 0.5)), k=0.25)  # coverts
        for j in range(6):
            a = math.radians(-10 + 20 * j)
            d = _n(np.array([sx * math.cos(a) * 0.8, 0.5, -math.sin(a) - 0.3]))
            _feather(f, wr - _n(wr - sh) * 0.45 * j, d, _n(np.cross(d, np.array([0, 1.0, 0]))), 3.0 - 0.25 * j, 0.45)
    # ---- long arching sickle tail feathers
    tr = bc + np.array([0, 2.8, 1.0])
    for j in range(5):  # long, broad, arching sickle feathers, each with a central shaft
        a_ = (j - 2) * 0.35
        Q = spline([tr, tr + np.array([math.sin(a_) * 1.0, 1.6, 2.8]), tr + np.array([math.sin(a_) * 1.8, 3.6, 2.4 - 0.4 * abs(j - 2)]),
                    tr + np.array([math.sin(a_) * 2.2, 4.6, 0.2 - 0.4 * abs(j - 2)])], 3)
        nn = np.array([math.cos(a_), -math.sin(a_) * 0.3, 0])
        _sheet(f, Q, 0.85, nn, k=0.1, taper=False)
        f.add(Tube([q + nn * fp(0.3, 0.42) for q in Q[1:-1]], [fp(0.15, 0.22)] * (len(Q) - 2)), k=0.04)  # shaft
        f.add(Tube([q - nn * fp(0.3, 0.42) for q in Q[1:-1]], [fp(0.15, 0.22)] * (len(Q) - 2)), k=0.04)
    # ---- clip to the base
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        big = [p for p in parts if p.volume() > 1.0]
        m = big[0]
        for p in big[1:]:
            m = m + p
    base, _ = textured_base(META["diam"], "earth", seed=seed)
    return base + m


def measure_height(m):
    """Top of the bamboo culms above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/basan.py",
#  "items": [
#   {"id": "detail:basan", "name": "Basan", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/basan.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["forest"],
#     "features": ["crest and wattles", "ghost fire breath", "giant rooster", "sickle tail"],
#     "origin": ["japanese"],
#     "pose": ["wings flared, neck stretched, breathing a ribbon of flame"],
#     "race": ["basan"],
#     "role": ["fire breather"]}}
#  ]}
# ///
