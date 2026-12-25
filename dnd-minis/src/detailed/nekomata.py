"""Nekomata, Medium, 25 mm base: the forked-tailed cat yokai of Japanese folklore, an old cat grown into
a sorcerous spirit that raises the dead and commands ghost-fire. It arches its back in an old graveyard,
fur on end, one forepaw raised to rake, its two bottle-brush tails curling apart.

Detail pass: its own body, no longer the Panther's (`panther.py`), which made it a smooth big cat.
- Pose: the arched, stiff-legged threat of a cornered cat, the head low and turned to its left, hissing.
- Coat: layered locks along the body, a crest of raised hackles from the nape to the tails, a cheek ruff, a bib,
  feathered elbows and hocks.
- Head: the Panther's snarling face (`panther.head_ops`), larger, with tall, ragged, flattened ears.
- Tails: two thick brushes of locks, swelling towards the tip, curling apart in S-curves.
- An old pet's cord collar with a round bell.

Base (earth): a graveyard. A skeletal arm claws out of a burst mound; a leaning, chipped gravestone on its plinth
stands behind; a torn paper lantern lies on its side; two hitodama (ghost-fires) rise on curling trails.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed import panther
from detailed.bodyfur import LockFur
from detailed.canine import FlatCone, _basis, _n, fur_pass, paw_ops
from detailed.folk import Torus
from detailed.undead import Tube, spline

META = {"name": "Nekomata", "diam": 25.0, "size": "M", "height": 14.0, "color": (92, 86, 94)}
TAGS = {"category": "monster", "race": "nekomata", "creature_type": "fey", "role": "trickster",
        "weapons": ["bite", "claws", "ghost-fire"], "gear": ["lantern", "bell collar"], "armor": "none",
        "features": ["two tails", "snarl", "ghost-fire", "fangs"], "pose": "back arched, paw raised, tails up"}
TOP = None


def _limb(pts, rs, n=6):
    Q = np.array(spline(pts, n))
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


def _lock(p, d, bend, ln, r):
    """A pointed lock of fur from p along d, its tip carried by `bend`."""
    p, d, bend = np.asarray(p, float), _n(d), np.asarray(bend, float)
    return _limb([p - d * 0.25, p + d * ln * 0.5 + bend * 0.25, p + d * ln + bend], [r * 1.05, r * 0.92, config.fdm_pick(0.31, 0.46)], 4)


def _hitodama(c0, sway, h, s=1.0):
    """Ghost-fire: a round flame with a drawn-out tip, on a trail that curls up from the ground."""
    c0, sw = np.asarray(c0, float), np.asarray(sway, float)
    up = np.array([0, 0, 1.0])
    b = c0 + up * h
    ops = [("add", _limb([c0 - up * 0.3, c0 + sw * 0.9 + up * h * 0.22, c0 - sw * 0.7 + up * h * 0.55, b], [0.85 * s, 0.52 * s, 0.55 * s, 0.95 * s]), 0.0),
           ("add", _limb([b, b + up * 0.9 * s + sw * 0.25, b + up * 2.3 * s + sw * 0.2, b + up * 3.9 * s - sw * 0.45], [1.3 * s, 1.12 * s, 0.68 * s, config.fdm_pick(0.31, 0.48)]), 0.3)]
    for a, z, l in ((0.4, 0.1, 1.9), (2.5, 0.5, 1.9), (4.4, -0.2, 1.7)):  # licks lying against the main flame
        d = np.array([math.cos(a), math.sin(a), 0])
        ops.append(("add", _limb([b + d * 0.55 * s + up * z, b + d * 0.95 * s + up * (z + 0.8), b + d * 0.72 * s + up * (z + l)], [0.75 * s, 0.55 * s, config.fdm_pick(0.31, 0.5)], 4), 0.25))
    return ops


def _bone_arm(c, H):
    """Skeletal forearm and clawing hand breaking out of a mound of earth."""
    rf = config.r_feature
    c = np.asarray(c, float)
    w = c + (-0.5, 0.5, 4.3)
    ops = [("add", Ellipsoid(c, (2.0, 1.8, 0.9)), 0.0)]
    for sg in (-1, 1):
        ops.append(("add", _limb([c + (sg * 0.45, 0, -0.2), c + (sg * 0.55 - 0.2, 0.15, 2.0), w + (sg * 0.36, 0, 0)], [0.42, 0.34, 0.42], 5), 0.05))
    ops.append(("add", Ellipsoid(w + (0, -0.1, 0.35), (0.75, 0.45, 0.5)), 0.12))
    for j, x in enumerate((-0.72, -0.26, 0.24, 0.7)):
        k = w + (x * 1.1, -0.25, 1.3 - 0.12 * abs(x))
        m = k + (x * 0.45, -0.75, 0.85 - 0.2 * abs(j - 1.4))
        t = m + (x * 0.2, -0.95, -0.35)
        ops += [("add", _limb([w + (x * 0.6, -0.1, 0.4), k], [rf(0.36), rf(0.4)], 2), 0.06), ("add", Sphere(k, rf(0.36)), 0.05),
                ("add", _limb([k, m], [rf(0.34), rf(0.3)], 2), 0.05), ("add", _limb([m, t], [rf(0.3), config.fdm_pick(0.31, 0.48)], 2), 0.05)]
    k = w + (1.0, -0.35, 0.5)
    ops += [("add", _limb([w + (0.4, -0.1, 0.2), k, k + (0.55, -0.6, 0.6)], [rf(0.3), rf(0.32), config.fdm_pick(0.31, 0.48)], 3), 0.05)]
    return ops


def _graveyard(H, R_top, seed):
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    nz = Noise3(0.9, seed + 3)
    g = Field((-R_top, -R_top, H - 0.6), (R_top, R_top, H + 13.0), config.vox(0.09))
    # ---- gravestone: a square pillar with a pyramid top on a plinth, leaning, one corner broken off
    M = rot_matrix(5, -9, 24)
    o = np.array([-5.6, 7.0, H])
    L = lambda x, y, z: o + M @ np.array([x, y, z])  # noqa: E731
    g.add(Box(L(0, 0, 0.6), np.array([1.95, 1.7, 0.75]), 0.12, M))
    g.add(Box(L(0, 0, 1.55), np.array([1.5, 1.3, 0.4]), 0.1, M), k=0.03)
    g.add(Box(L(0, 0, 4.6), np.array([1.15, 0.95, 3.2]), 0.1, M), k=0.03)
    def roof(X, Y, Z):
        d = [X - o[0], Y - o[1], Z - o[2]]
        u, v, w = (M[0, i] * d[0] + M[1, i] * d[1] + M[2, i] * d[2] for i in range(3))
        return np.maximum(np.maximum(np.abs(u) / 1.15, np.abs(v) / 0.95) + (w - 7.7) / 1.0 - 1.0, 7.4 - w) * 0.65
    g.add(Func(roof, L(0, 0, 8) - 2.2, L(0, 0, 8) + 2.2), k=0.02)
    g.sub(Box(L(0, -0.98, 4.7), np.array([0.72, 0.13, 2.5]), 0.04, M), k=0.03)  # panel with three carved signs
    for z in (6.2, 4.7, 3.2):
        for a, b in (((-0.42, 0.42), (0.42, 0.42)), ((0, 0.62), (0, -0.55)), ((-0.42, -0.1), (0.4, -0.1)), ((-0.05, -0.05), (-0.45, -0.55)), ((0.05, -0.05), (0.45, -0.55))):
            g.add(Tube([L(a[0], -0.86, z + a[1]), L(b[0], -0.86, z + b[1])], [config.fdm_pick(0.13, 0.17)] * 2), k=0.02)
    q = L(1.5, -1.0, 8.0)
    g.sub(Func(lambda X, Y, Z: np.abs(X - q[0]) * 0.7 + np.abs(Y - q[1]) * 0.6 + np.abs(Z - q[2]) * 0.6 - 1.15 + 0.2 * nz(X, Y, Z), q - 2.4, q + 2.4), k=0.03)
    g.sub(_limb([L(-1.2, -1.0, 5.6), L(-0.5, -1.05, 5.0), L(0.2, -1.0, 5.2), L(1.25, -1.0, 4.4)], [0.1, 0.13, 0.12, 0.09], 3), k=0.03)
    # ---- arm out of the earth, broken clods round it
    a0 = np.array([6.9, -6.0, H + 0.35])
    g.apply_ops(_bone_arm(a0, H))
    for j in range(9):
        a = 2 * math.pi * j / 9 + 0.2
        r = 1.9 + 0.35 * rng.uniform()
        g.add(Box(a0 + (r * math.cos(a), r * math.sin(a), 0.2 + 0.2 * rng.uniform()), np.array([0.55, 0.45, 0.35]) * rng.uniform(0.8, 1.25), 0.15,
                  rot_matrix(*(rng.uniform(-35, 35, 2)), math.degrees(a))), k=0.12)
    # ---- toppled paper lantern: ribbed, torn open at the side
    lc = np.array([-7.0, -5.4, H + 1.75])
    ax = _n(np.array([0.75, 0.66, -0.06]))
    LM = _basis(ax, (0, 0, 1))
    g.add(Ellipsoid(lc, (1.6, 1.6, 2.25), LM), k=0.03)
    for t in np.linspace(-1.75, 1.75, 8):
        g.add(Torus(lc + ax * t, ax, 1.6 * math.sqrt(1 - (t / 2.25) ** 2), 0.2), k=0.06)
    for sg in (-1, 1):
        g.add(Tube([lc + ax * sg * 1.95, lc + ax * sg * 2.45], [0.85, 0.85]), k=0.03)
        g.add(Torus(lc + ax * sg * 2.45, ax, 0.8, rf(0.26)), k=0.03)
    td = _n(np.array([0.15, -0.75, 0.75]))
    g.sub(Ellipsoid(lc + td * 1.55, (0.85, 0.75, 1.2), LM), k=0.06)  # the tear
    g.add(_limb([lc + td * 0.8, lc + td * 1.5 + (0, 0, 0.4), lc + td * 1.6 + (0.1, 0, 1.6), lc + td * 1.4 + (-0.2, 0.1, 2.5)], [0.65, 0.55, 0.4, config.fdm_pick(0.31, 0.5)]), k=0.12)
    g.add(_limb([lc + td * 0.9 + ax * 0.6, lc + td * 1.6 + ax * 0.55 + (0, 0, 0.5), lc + td * 1.6 + ax * 0.8 + (0, 0, 1.3)], [0.5, 0.42, config.fdm_pick(0.31, 0.5)], 4), k=0.12)
    # ---- ghost-fires
    g.apply_ops(_hitodama((8.6, 2.6, H), (0.9, 0.5, 0), 5.2, 0.92))
    g.apply_ops(_hitodama((-9.3, 1.0, H), (-0.35, 0.95, 0), 3.6, 0.8))
    # ---- grass and stones
    for cx, cy in ((2.6, -9.6), (-2.6, 9.6), (4.6, 8.8), (-3.0, -9.0)):
        for _ in range(6):
            a, ln = rng.uniform(0, 2 * math.pi), rng.uniform(1.3, 2.1)
            d = np.array([math.cos(a), math.sin(a), 0])
            p = np.array([cx, cy, H - 0.1]) + d * 0.35
            g.add(_limb([p, p + d * 0.3 + (0, 0, ln * 0.6), p + d * 1.0 + (0, 0, ln)], [0.36, rf(0.3), config.fdm_pick(0.3, 0.46)], 3), k=0.08)
    for x, y, r in ((0.6, -10.0, 0.7), (9.8, -2.0, 0.65), (1.4, 10.2, 0.6), (-10.2, -2.6, 0.5)):
        g.add(Ellipsoid((x, y, H + 0.2), (r, r * 0.8, r * 0.6)), k=0.1)
    if config.FDM:
        g.d -= 0.17
    X, Y, Z = g.grid()
    g.d = np.maximum(g.d, (H - 0.5) - np.broadcast_to(Z, g.d.shape)).astype(np.float32)
    g.d = np.maximum(g.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    return g.to_manifold()


def build(seed=1777):
    global TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    g = H + 0.2
    rf = config.r_feature
    P = lambda x, y, z: np.array([x, y, g + z])  # noqa: E731
    rng = np.random.default_rng(seed)
    f = Field((-8.2, -11.2, H - 0.3), (9.2, 11.4, H + 23.0), config.vox(config.fdm_pick(0.096, 0.105)))
    # ---- arched trunk
    back = [P(0.7, -5.4, 9.3), P(0.35, -3.9, 9.9), P(0, -2.0, 10.6), P(0, 0.4, 11.5), P(0, 2.7, 10.9), P(0, 4.4, 9.2)]
    ops = [("add", _limb(back, [1.35, 1.55, 1.85, 1.65, 1.6, 1.65]), 0.0),
           ("add", Ellipsoid(P(0, -2.2, 9.3), (1.75, 2.3, 2.6), rot_matrix(12, 0, 0)), 0.8),  # rib cage
           ("add", Ellipsoid(P(0.2, -4.0, 8.4), (1.35, 1.2, 1.7)), 0.7),  # breast
           ("add", Ellipsoid(P(0, 1.0, 9.9), (1.3, 1.9, 1.3)), 0.8)]
    # forelegs: right one planted, left one raised to rake
    fr = [P(-1.2, -2.9, 8.4), P(-1.55, -2.1, 5.2), P(-1.4, -3.3, 2.0), P(-1.4, -3.8, 0.95)]
    fl = [P(1.3, -3.2, 8.8), P(2.5, -3.5, 6.4), P(4.3, -5.4, 6.3), P(5.0, -6.3, 7.1)]
    for J in (fr, fl):
        sh, el, wr, pw = J
        sx = np.sign(sh[0])
        ops += [("add", Ellipsoid((sh + el) / 2 + (0, 0.2, 0.7), (0.85, 1.3, 1.9), rot_matrix(-12, 0, 0)), 0.5),
                ("add", _limb([sh, el], [1.0, 0.72]), 0.4), ("add", Sphere(el + (0, 0.35, 0), 0.5), 0.3),
                ("add", _limb([el, el + (wr - el) * 0.35, wr], [0.74, 0.76, 0.56]), 0.3), ("add", _limb([wr, pw], [0.56, 0.56]), 0.2)]
    hind = {}
    for sx in (-1, 1):
        dy = 0.0 if sx > 0 else -1.2
        J = [P(sx * 1.2, 4.0, 8.4), P(sx * 1.65, 2.3 + dy, 5.7), P(sx * 1.6, 5.3 + dy, 3.3), P(sx * 1.6, 4.7 + dy, 0.95)]
        hind[sx] = J
        hp, st, hk, pw = J
        ops += [("add", Ellipsoid(P(sx * 1.25, 3.5 + dy * 0.4, 7.7), (1.05, 1.9, 2.3), rot_matrix(24, 0, 0)), 0.6),
                ("add", _limb([hp, st], [1.35, 0.95]), 0.5), ("add", _limb([st, st + (hk - st) * 0.35, hk], [0.9, 0.82, 0.5]), 0.35),
                ("add", Sphere(hk + (0, 0.25, 0.05), 0.48), 0.2), ("add", _limb([hk, pw], [0.52, 0.52]), 0.2)]
    det = []
    for J, side, front in ((fr, -1, True), (hind[1], 1, False), (hind[-1], -1, False)):
        b, d = paw_ops(J[3] * (1, 1, 0) + (0, -0.35, g + 0.0), (0, -1, 0), (0, 0, 1), s=0.98, front=front, side=side)
        ops += b
        det += d
    b, _d = paw_ops(fl[3] + (0.1, -0.35, 0.1), (0.15, -0.72, 0.68), (0.1, 0.7, 0.7), s=1.2, front=True, side=1)
    ops += b
    f.apply_ops(ops)
    # ---- tails: two thick brushes
    root = P(0, 5.2, 9.4)
    tails = [[root, P(0.9, 6.9, 10.4), P(2.6, 8.2, 12.8), P(4.2, 7.9, 15.6), P(4.6, 6.6, 18.2), P(3.2, 5.4, 19.6), P(1.9, 5.8, 18.6)],
             [root, P(-0.9, 7.2, 10.2), P(-2.4, 8.8, 12.0), P(-4.2, 9.0, 14.0), P(-5.6, 7.8, 16.0), P(-5.4, 6.3, 17.9), P(-4.0, 5.9, 18.3)]]
    tq = []
    for T in tails:
        Q = np.array(spline(T, 7))
        rs = np.interp(np.linspace(0, 1, len(Q)), [0, 0.12, 0.4, 0.75, 0.92, 1], [1.0, 0.72, 0.85, 1.15, 0.9, 0.5])
        f.add(Tube(Q, rs, exact=True), k=0.3)
        tq.append((Q, rs))
    # ---- coat
    A = config.fdm_pick(0.17, 0.17)
    regs = [LockFur([(P(0, -4.2, 9.4), P(0, -0.5, 10.6), 2.6)], (0, 0.75, -0.66), 0.62, 1.7, A, seed),
            LockFur([(P(0, 0.4, 10.6), P(0, 3.4, 9.6), 2.6)], (0, 0.45, -0.9), 0.62, 1.7, A, seed + 1),
            LockFur([(P(0.2, -4.5, 8.4), P(0, -3.6, 6.8), 1.5)], (0, 0.1, -1), 0.6, 1.8, A * 1.2, seed + 2)]
    for sx in (-1, 1):
        regs.append(LockFur([(P(sx * 1.4, 3.4, 8.0), P(sx * 1.6, 2.6, 6.0), 1.6)], (0, 0.35, -0.94), 0.58, 1.6, A, seed + 3 + sx))
    n0 = 10
    for Q, rs in tq:
        for i in range(0, len(Q) - 6, 6):
            j = min(i + 6, len(Q) - 1)
            regs.append(LockFur([(Q[i], Q[j], rs[i:j + 1].max() + 0.25)], _n(Q[j] - Q[i]), 0.55, 1.5, A * 1.25, seed + n0))
            n0 += 1
    quiet = [(J[3], J[3] + (0, -1.2, -0.5), 1.0) for J in (fr, fl, hind[1], hind[-1])]
    fur_pass(f, regs, LockFur([], (0, 0.15, -1.0), 0.45, 1.2, 0.08, seed + 50), quiet=quiet, band=0.6)
    # ---- raised hackles along the back, tufts on the tails
    line = np.array(spline(back[1:] + [root], 6))
    for i in range(1, len(line) - 1):
        t = _n(line[i + 1] - line[i - 1])
        nrm = _n(np.cross(t, (1.0, 0, 0)))
        nrm = nrm if nrm[2] > 0 else -nrm
        tp = f.surface_point(line[i], nrm, t_max=3.5)
        if tp is None:
            continue
        for sx in (-0.42, 0.0, 0.42):
            q = tp + (sx, 0, -0.16 - 0.2 * abs(sx)) + t * rng.uniform(-0.2, 0.2)
            f.add(_lock(q, nrm + np.array([sx * 0.8, 0, 0]) + t * 0.35, t * 0.35, (1.15 - 0.8 * abs(sx)) * rng.uniform(0.85, 1.25), config.fdm_pick(0.48, 0.56)), k=0.12)
    for Q, rs in tq:
        for i in range(8, len(Q) - 1):
            t = _n(Q[i] - Q[i - 1])
            u = _n(np.cross(t, (0.3, 0.2, 1.0)))
            v = np.cross(t, u)
            for j in range(4):
                a = 2 * math.pi * (j + 0.5 * (i % 2)) / 4 + rng.uniform(-0.3, 0.3)
                d = u * math.cos(a) + v * math.sin(a)
                f.add(_lock(Q[i] + d * rs[i] * 0.8, d * 0.55 + t, d * 0.05, 0.95 * rng.uniform(0.85, 1.25), config.fdm_pick(0.44, 0.54)), k=0.12)
        t = _n(Q[-1] - Q[-3])
        f.add(_lock(Q[-1], t, (0, 0, 0.3), 1.6, 0.55), k=0.2)
    # feathering at the elbows, hocks and belly
    for q, d in ((fr[1] + (0, 0.5, 0), (0, 0.8, -0.6)), (fl[1] + (0.1, 0.5, -0.1), (0.2, 0.7, -0.7)), (hind[1][2] + (0, 0.3, 0.4), (0, 0.8, -0.5)), (hind[-1][2] + (0, 0.3, 0.4), (0, 0.8, -0.5))):
        for sx in (-0.3, 0, 0.3):
            f.add(_lock(q + (sx, 0, 0), np.array(d) + (sx * 0.6, 0, 0), (0, 0, -0.2), 1.0 + 0.2 * rng.uniform(), 0.36), k=0.15)
    f.apply_ops(det)
    # spread claws and pads of the raised paw
    pc = fl[3] + (0.1, -0.35, 0.1)
    pf, pu = _n(np.array([0.15, -0.72, 0.68])), _n(np.array([0.1, 0.7, 0.7]))
    ps = np.cross(pf, pu)
    for x in (-0.66, -0.22, 0.22, 0.66):
        q = pc + ps * x * 1.15 + pf * (1.35 - 0.3 * abs(x)) + pu * 0.35
        f.add(_limb([q - pf * 0.2, q + pf * 0.55 + ps * x * 0.25, q + pf * 1.0 + ps * x * 0.35 - pu * 0.55], [rf(0.36), rf(0.32), config.fdm_pick(0.31, 0.5)], 3), k=0.05)
    # ---- head
    s = 1.24
    c = P(1.15, -7.3, 9.3)
    HM = rot_matrix(-4, 0, 26)
    hb, hd, _ears, info = panther.head_ops(c, HM, s=s, jaw_open=34.0)
    for _o, p, _k in hb:  # leaner cheeks than the panther's
        if isinstance(p, Ellipsoid) and np.allclose(p.rad, np.array([0.72, 1.0, 0.72]) * s):
            p.rad = p.rad * (0.72, 0.9, 0.8)
    head = [("add", _limb([P(0.5, -4.6, 9.4), c + HM @ np.array([0, 0.9, -0.1])], [1.5, 1.45], 3), 0.0)] + hb
    f.apply_ops([(o, p, max(k, 0.5) if i == 0 else k) for i, (o, p, k) in enumerate(head)])
    L = lambda x, y, z: c + s * (HM @ np.array([x, y, z]))  # noqa: E731
    f.apply_ops(hd)
    for sx in (-1, 1):  # ears: tall, laid out and back, the edge torn
        t = config.fdm_pick(0.95, 1.25)
        b0, tip = L(sx * 0.98, 0.35, 0.8), L(sx * 2.25, 1.0, 2.35)
        op = HM @ _n(np.array([sx * 0.55, -0.75, 0.25]))
        side = np.cross(op, tip - b0)
        f.add(FlatCone(b0, tip, 0.85 * s, config.fdm_pick(0.14, 0.4), t, side=side, rr=0.3 * t), k=0.22)
        cut = op * (t * 0.5 + 0.1)
        f.sub(FlatCone(b0 + (tip - b0) * 0.12 + cut, b0 + (tip - b0) * 0.8 + cut, 0.56 * s, 0.1, 0.55, side=side), k=0.1)
        f.sub(Ellipsoid(b0 + (tip - b0) * 0.55 + _n(side) * 0.62 * (1 if sx > 0 else -1), (0.2, 0.2, 0.2)), k=0.04)
        for j in range(6):  # cheek ruff
            a = math.radians(-75 + 27 * j)
            d = HM @ np.array([sx * 0.75, 0.75, -0.25 + 0.55 * math.sin(a)])
            f.add(_lock(L(sx * (1.25 - 0.12 * abs(j - 3)), 0.15, -0.35 + 0.95 * math.sin(a)), d, (0, 0, -0.3), 1.25, 0.46), k=0.18)
        for j in range(3):  # brow whiskers
            q = L(sx * (0.55 + 0.25 * j), -1.15, 0.72)
            f.add(_lock(q, HM @ np.array([sx * (0.2 + 0.3 * j), 0.45, 0.9]), (0, 0, 0), 0.75, 0.36 if not config.FDM else 0.46), k=0.08)
    for j in range(9):  # bib under the jaw
        x = (-1 + 0.25 * j)
        q = P(0.55 + x * 1.0, -5.0 + 0.5 * abs(x), 8.2 + 0.5 * abs(x))
        f.add(_lock(q, (0.15 * x, -0.4, -1.0), (0, 0.3, 0), 1.7 - 0.5 * abs(x), 0.44), k=0.16)
    # ---- cord collar and bell
    n0 = P(0.55, -4.95, 9.3)
    ax = _n(c - P(0.2, -3.4, 9.6))
    u = _n(np.cross(ax, (0, 0, 1.0)))
    v = np.cross(u, ax)
    ring = []
    for a in np.linspace(0, 2 * math.pi, 37):
        d = u * math.cos(a) + v * math.sin(a)
        tp = f.surface_point(n0, d, t_max=2.9)
        ring.append(tp if tp is not None else n0 + d * 1.9)
    rr = np.array([np.linalg.norm(q - n0) for q in ring[:-1]])
    rr = np.array([np.median(np.roll(rr, 3 - i)[:7]) for i in range(len(rr))])
    pts = [n0 + (q - n0) / np.linalg.norm(q - n0) * (r + 0.05) for q, r in zip(ring, np.append(rr, rr[0]))]
    f.add(Tube(pts, [rf(0.34)] * len(pts)), k=0.05)
    bl = min(pts, key=lambda q: q[2] + 0.25 * abs(q[0] - 1.0)) + np.array([0.15, -0.55, -0.5])
    f.add(Sphere(bl, 0.82), k=0.05)
    f.add(Torus(bl, (0, 0, 1.0), 0.82, 0.14), k=0.03)
    f.sub(_limb([bl + (-0.45, -0.75, -0.35), bl + (0, -0.9, -0.42), bl + (0.45, -0.75, -0.35)], [0.12] * 3, 3), k=0.03)
    if config.FDM:
        f.d -= 0.09
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.2) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    tp = f.surface_point(P(0, 0.4, 11.5), (0, 0, 1), t_max=5)
    TOP = float(tp[2] - H) if tp is not None else 13.5
    m = max(f.to_manifold().decompose(), key=lambda q: q.volume())
    base, _ = textured_base(D, "earth", seed=seed)
    return base + _graveyard(H, R_top, seed) + m


def measure_height(m):
    """Top of the arched back above the base top."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/nekomata.py",
#  "items": [
#   {"id": "detail:nekomata", "name": "Nekomata", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 14.0, "preview": "dnd-minis/previews/detail/nekomata.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fey"],
#     "environment": ["mountain"],
#     "features": ["fangs", "ghost-fire", "snarl", "two tails"],
#     "gear": ["bell collar", "lantern"],
#     "origin": ["japanese"],
#     "pose": ["back arched, paw raised, tails up"],
#     "race": ["nekomata"],
#     "role": ["trickster"],
#     "weapons": ["bite", "claws", "ghost-fire"]}}
#  ]}
# ///
