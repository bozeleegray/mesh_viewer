"""Tyrannosaurus Rex (#1091), Huge in the SRD, on the 50 mm Large base like the other Huge figures: the tyrant roaring
over an old kill, its right foot planted on the frill of a Triceratops skull.

- Body: a deep barrel chest carried high over the hips, a thick S-shaped neck, and a heavy tail held clear of the
  ground that swings to its left and stays inside the base.
- Head: deep and broad behind, with a narrower, blunt snout, eyes that look forward under rough brow bosses, a knobbly
  nasal ridge, and jaws dropped wide on thick conical teeth of uneven length. The stretched cheek joins the jaws.
- Limbs: pillar-like bird legs with padded three-toed feet and a dewclaw; tiny arms with two claws each.
- Skin: a mosaic of small scales with larger ones scattered through it, creases round the neck and tail root, cross
  scutes under the belly and tail, low knobs down the back, and three old claw scars on the left flank.
- Ground: the weathered skull with one brow horn snapped off, ribs standing out of the earth, ferns, and its own
  footprints in the mud behind it.

Statistics: name, size and hit points (HP 136) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Local, Noise3, Sphere, frame, rot_matrix
from detailed.canine import _n
from detailed.purple_worm import Sweep
from detailed.triceratops import fern, mud, track
from detailed.undead import tube_chunks
from detailed.young_dragon import catmull

META = {"name": "Tyrannosaurus Rex", "diam": 50.0, "size": "L", "height": 31.0, "color": (128, 104, 80)}
TAGS = {"category": "monster", "race": "tyrannosaurus rex", "creature_type": "beast", "role": "apex predator",
        "weapons": ["bite", "tail"], "gear": [], "armor": "none",
        "features": ["dinosaur", "theropod", "open jaws", "teeth", "tiny arms", "scaly hide", "tail", "claw scars",
                     "triceratops skull", "ribs", "ferns", "footprints"],
        "pose": "roaring with its head raised, one foot planted on a triceratops skull"}
HEAD_TOP = None
GAPE = 36.0  # degrees between the jaws


def head(L):
    """Skull and jaws in frame L (x side, y up, z forward). Returns (skin parts, parts added after the skin)."""
    M, H = [], []
    m = lambda p, k: M.append(("add", p, k))  # noqa: E731
    a = lambda p, k: H.append(("add", p, k))  # noqa: E731
    cut = lambda p, k: H.append(("sub", p, k))  # noqa: E731
    m(L.ell((0, 0.7, 1.2), (3.1, 2.8, 3.2)), 1.2)
    m(L.ell((0, 0.6, 5.0), (2.15, 2.25, 4.2)), 0.9)
    m(L.ell((0, 0.3, 8.6), (1.75, 1.75, 2.1)), 0.8)
    for sg in (-1, 1):
        m(L.ell((sg * 2.0, -0.4, 1.3), (1.3, 1.9, 2.0)), 0.8)  # jaw muscle
        m(L.ell((sg * 1.25, -0.35, 6.0), (0.95, 0.9, 3.7)), 0.6)  # tooth-bearing cheek bone
    M.append(("sub", L.box((0, -3.2, 7.4), (3.6, 2.15, 5.6)), 0.35))  # level the palate at y = -1.05
    J = Local(L.p((0, -1.1, 1.0)), L.R @ rot_matrix(GAPE, 0, 0), L.s)
    m(J.ell((0, -1.0, 3.4), (2.05, 1.25, 4.4)), 0.7)
    m(J.ell((0, -0.95, 7.1), (1.5, 1.15, 1.8)), 0.7)
    M.append(("sub", J.box((0, 1.65, 6.0), (3.4, 1.6, 4.6)), 0.3))
    M.append(("sub", J.ell((0, 0.15, 5.2), (1.05, 0.75, 3.4)), 0.25))
    for sg in (-1, 1):  # skin stretched across the corner of the mouth
        m(Cone(L.p((sg * 1.85, -0.9, 2.5)), J.p((sg * 1.6, -0.5, 2.5)), 0.6 * L.s, 0.6 * L.s), 0.5)
    # tongue, lifted at the tip
    W = catmull([(0, -0.6, 1.6), (0, -0.1, 3.6), (0, 0.05, 5.4), (0, 0.45, 6.9)], 5)
    for q in tube_chunks([J.p(p) for p in W], list(np.linspace(0.95, 0.6, len(W)) * L.s), 12, exact=True):
        a(q, 0.25)
    # teeth: thick cones of uneven length, longest a third of the way back from the snout
    r0, r1 = config.fdm_pick(0.52, 0.58), config.fdm_pick(0.2, 0.36)
    uw = lambda z: 1.9 - 0.02 * (z - 3) ** 2 if z < 7.5 else 1.5 * math.sqrt(max(0.0, 1 - ((z - 7.5) / 2.75) ** 2)) + 0.05  # noqa: E731
    lw = lambda z: 1.62 - 0.025 * (z - 3) ** 2 if z < 6.5 else 1.3 * math.sqrt(max(0.0, 1 - ((z - 6.5) / 2.3) ** 2)) + 0.05  # noqa: E731
    up = (1.1, 1.75, 1.35, 2.15, 1.75, 1.2)
    lo = (0.85, 1.3, 1.0, 1.6, 1.15)
    for sg in (-1, 1):
        for i, ln in enumerate(up):
            z = 3.3 + 1.24 * i
            x = sg * (uw(z) - 0.3)
            a(L.cone((x, -0.7, z), (x * 0.97, -1.05 - ln, z - 0.3), r0, r1), 0.1)
        for i, ln in enumerate(lo):
            z = 3.3 + 1.13 * i
            x = sg * (lw(z) - 0.28)
            a(J.cone((x, -0.4, z), (x * 0.97, 0.05 + ln, z - 0.25), r0, r1), 0.1)
        # eye: set in a socket that looks forward, slit pupil, lid below, heavy sloping brow above
        e = np.array([sg * 2.38, 0.95, 2.95])
        cut(L.ell(e + (sg * 0.7, 0, 0.35), (0.85, 0.85, 1.1)), 0.25)
        a(L.sphere(e + (sg * 0.02, 0, 0.1), 0.92), 0.0)
        cut(L.cone(e + (sg * 0.88, 0.32, 0.42), e + (sg * 0.88, -0.3, 0.42), 0.25), 0.04)
        a(L.cone(e + (sg * 0.35, -0.85, -0.7), e + (sg * 0.15, -0.8, 1.05), 0.34), 0.2)
        a(L.cone((sg * 2.75, 2.5, 1.5), (sg * 2.0, 2.05, 4.5), 0.52, 0.42), 0.4)
        for k, (x, y, z, q) in enumerate(((2.62, 2.75, 1.7, 0.55), (2.45, 2.75, 2.6, 0.6), (2.2, 2.6, 3.5, 0.55), (1.95, 2.35, 4.3, 0.42))):
            a(L.ell((sg * x, y, z), (q, q * 0.75, q), rot_matrix(0, 0, -25 * sg)), 0.25)  # horny lumps on the brow
        cut(L.ell((sg * 2.35, 0.95, 5.3), (0.55, 0.7, 1.25)), 0.45)  # hollow before the eye
        cut(L.ell((sg * 1.35, 0.95, 9.3), (0.5, 0.42, 0.62)), 0.15)  # nostril
        cut(L.ell((sg * 3.05, 0.9, -0.1), (0.35, 0.5, 0.45)), 0.2)  # ear
        for z in (4.9, 6.1, 7.3, 8.5):  # scales along the lip
            a(L.ell((sg * (uw(z) + 0.1), -0.55, z), (0.42, 0.42, 0.6)), 0.2)
    for i, z in enumerate(np.linspace(4.4, 9.2, 6)):  # nasal ridge
        y = 2.95 - 0.13 * max(z - 5.0, 0) ** 1.35
        a(L.ell(((-1) ** i * 0.22, y - 0.25, z), (0.62, 0.55, 0.62)), 0.25)
    return M, H


def foot(ball, yaw, drop, H, ln=4.1):
    """Three padded toes with claws spreading from the ball; drop: how far the toe tips sink below it."""
    M, C = [("add", Sphere(ball, 1.55), 0.7)], []
    for t, k in ((-34, 0.88), (0, 1.0), (34, 0.88)):
        g = math.radians(yaw + t)
        d = np.array([math.sin(g), -math.cos(g), 0.0])
        P = [ball + d * ln * k * s - (0, 0, drop * s) for s in (0.25, 0.62, 1.0)]
        M.append(("add", Cone(ball, P[2], 1.1, 0.75), 0.4))
        for p, r in zip(P, (1.12, 1.02, 0.9)):
            M.append(("add", Sphere(p, r), 0.3))
        c = P[2] + d * 0.55 + (0, 0, 0.15)
        for q in tube_chunks([c, c + d * 0.8 - (0, 0, 0.1), c + d * 1.5 - (0, 0, 0.6)], [0.66, 0.5, config.fdm_pick(0.3, 0.45)], 4, exact=True):
            C.append(("add", q, 0.12))
    return M, C


def leg(sg, hip, knee, ankle, ball, yaw, drop, H):
    hip, knee, ankle, ball = (np.asarray(p, float) for p in (hip, knee, ankle, ball))
    u, v, w = frame(knee - hip, up=(0, -1, 0))
    R = np.column_stack([u, v, w])
    n = float(np.linalg.norm(knee - hip))
    M = [("add", Ellipsoid(hip + (knee - hip) * 0.36, (2.9, 4.3, 0.74 * n + 0.8), R), 1.3),
         ("add", Cone(hip + (knee - hip) * 0.4, knee, 3.0, 1.95), 0.9),
         ("add", Cone(knee, ankle, 1.9, 1.15), 0.7)]
    u, v, w = frame(ankle - knee, up=(0, 1, 0))
    M.append(("add", Ellipsoid(knee + (ankle - knee) * 0.34 + v * 0.45, (1.75, 2.05, 0.46 * np.linalg.norm(ankle - knee)),
                               np.column_stack([u, v, w])), 0.8))  # calf
    M += [("add", Sphere(ankle, 1.35), 0.5), ("add", Cone(ankle, ball, 1.2, 1.4), 0.6)]
    F, C = foot(ball, yaw, drop, H)
    g = math.radians(yaw)
    back = np.array([-math.sin(g), math.cos(g), 0])
    p = ball + (ankle - ball) * 0.3 + (-sg * 0.9, 0, 0) + back * 0.7  # dewclaw
    C.append(("add", Cone(p, p + (-sg * 0.75, 0, -0.75) + back * 0.35, 0.55, config.fdm_pick(0.32, 0.45)), 0.2))
    return M + F, C


def arm(sg, V):
    """Tiny arm, folded, with two hooked claws."""
    lo = config.fdm_pick(0.3, 0.46)
    s, e, w = V(sg * 3.9, -8.2, 15.0), V(sg * 5.3, -7.7, 12.9), V(sg * 4.9, -10.2, 12.3)
    M = [("add", Ellipsoid(s, (1.5, 1.7, 1.9)), 0.8), ("add", Cone(s, e, 1.15, 0.85), 0.4), ("add", Cone(e, w, 0.85, 0.7), 0.3)]
    C = []
    for o in (-0.55, 0.55):
        k = w + (sg * o, -0.95, -0.2)
        C += [("add", Cone(w, k, 0.6, 0.52), 0.15), ("add", Cone(k, k + (0, -0.6, -0.75), 0.48, lo), 0.1)]
    return M, C


def skin(f, seed, H, sw, L):
    """Scale mosaic with feature scales, neck and tail-root creases and belly scutes."""
    near = np.nonzero(np.abs(f.d) < 0.9)
    ax = f.axes()
    P = np.stack([ax[k][near[k]] for k in range(3)], 1)
    rng = np.random.default_rng(seed)

    def lattice(a, jit):
        g = [np.arange(f.lo[k] - a, f.lo[k] + f.h * f.n[k] + a, a) for k in range(3)]
        q = np.stack(np.meshgrid(*g, indexing="ij"), -1).reshape(-1, 3)
        return q + rng.uniform(-jit, jit, q.shape) * a

    a = config.fdm_pick(0.82, 1.35)
    d, _ = cKDTree(lattice(a, 0.38)).query(P, k=2, workers=-1)
    gap = np.clip((d[:, 1] - d[:, 0]) / (0.34 * a), 0, 1)
    disp = 0.16 * (gap * (2 - gap)) - 0.09
    b = cKDTree(lattice(3.9, 0.45)).query(P, workers=-1)[0]
    disp += 0.22 * np.clip(1 - (b / 0.95) ** 2, 0, 1) ** 0.7
    n = Noise3(3.0, seed + 3)(*P.T)
    fine = np.linspace(0, sw.L, int(sw.L / 0.1) + 2)
    C, T, D = (np.stack([np.interp(fine, sw.s, A[:, k]) for k in range(3)], 1) for A in (sw.P, sw.T, sw.D))
    i = cKDTree(C).query(P, workers=-1)[1]
    v = P - C[i]
    s = fine[i] + (v * T[i]).sum(1)
    under = np.clip((-(v * D[i]).sum(1) / (np.linalg.norm(v, axis=1) + 1e-6) - 0.78) / 0.12, 0, 1)
    trunk = np.clip((P[:, 2] - H - 9.0) / 1.5, 0, 1)
    disp = disp * (1 - 0.75 * under * trunk) + 0.2 * under * trunk * (np.abs(np.sin(s * math.pi / 1.5)) ** 0.6 - 0.6)  # belly scutes
    fold = np.zeros(len(P))
    for s0, dep in ((2.6, 0.18), (4.1, 0.22), (5.7, 0.18), (22.5, 0.22), (24.3, 0.22), (26.2, 0.18)):
        u = s - s0 - 0.8 * n
        fold += dep * (0.6 * np.exp(-((u + 0.7) / 0.45) ** 2) - np.exp(-(u / 0.27) ** 2))
    disp += fold * trunk * (1 - under)
    z = P[:, 2] - H
    disp -= 0.15 * np.clip(np.sin(z * 4.2 + 2.2 * n), 0, 1) ** 3 * np.clip((8.5 - z) / 1.5, 0, 1) * np.clip((z - 1.8) / 0.6, 0, 1)
    q = (P - L.c) @ L.R / L.s
    disp *= 1 - 0.55 * np.clip((q[:, 2] - 1.0) / 2.0, 0, 1)  # quieter on the face
    f.d[near] -= disp.astype(np.float32)


def old_skull(L):
    """Weathered Triceratops skull lying on the ground: frame x side, y up, z toward the beak."""
    lo = config.fdm_pick(0.34, 0.5)
    tilt = rot_matrix(16, 0, 0)
    fc = np.array([0, 2.35, -3.6])
    O = [("add", L.ell((0, 0.0, -2.9), (5.0, 1.75, 4.2)), 0.5), ("add", L.ell(fc, (5.4, 0.95, 4.3), tilt), 0.6),
         ("add", L.ell((0, 1.7, 0.6), (2.35, 2.0, 3.0)), 0.8), ("add", L.ell((0, 1.2, 4.2), (1.5, 1.75, 2.9)), 0.7)]
    for t in np.radians(np.linspace(160, 380, 12)):  # studs round the frill (z < 0 is its rear)
        d = np.array([math.cos(t), 0, math.sin(t)])
        p = lambda k: fc + tilt @ (d * (5.4, 0, 4.3) * k)  # noqa: E731,B023
        O.append(("add", L.cone(p(0.9), p(1.1), 0.85, lo + 0.1), 0.3))
    for t in np.radians(np.linspace(190, 350, 7)):  # grooves on the bone
        d = np.array([math.cos(t), 0, math.sin(t)])
        O.append(("sub", L.cone(fc + tilt @ (d * (2.6, 0, 2.0) + (0, 1.0, 0)), fc + tilt @ (d * (4.6, 0, 3.6) + (0, 0.68, 0)), 0.2, 0.26), 0.15))
    W = catmull([(0, 1.8, 6.0), (0, 1.5, 7.2), (0, 0.3, 7.9)], 5)  # hooked beak
    for q in tube_chunks([L.p(p) for p in W], list(np.linspace(1.05, 0.5, len(W)) * L.s), 12, exact=True):
        O.append(("add", q, 0.3))
    O.append(("add", L.cone((0, 2.5, 4.6), (0, 4.0, 5.3), 0.85, lo), 0.3))
    for sg in (-1, 1):
        O.append(("sub", L.ell((sg * 2.15, 1.9, 1.5), (1.0, 0.9, 0.95)), 0.15))
        O.append(("sub", L.ell((sg * 1.45, 1.45, 4.9), (0.7, 0.8, 1.05)), 0.15))
        O.append(("add", L.ell((sg * 2.3, 0.6, 0.2), (0.8, 0.7, 1.3)), 0.3))
        W = catmull([(sg * 1.35, 2.9, 1.7), (sg * 1.9, 4.5, 2.6), (sg * 2.5, 5.6, 4.6), (sg * 2.5, 6.0, 7.0)], 6)
        r = np.linspace(1.05, lo, len(W))
        if sg > 0:  # snapped off, with a slanting break
            W, r = W[:8], r[:8]
        for q in tube_chunks([L.p(p) for p in W], list(r * L.s), 10, exact=True):
            O.append(("add", q, 0.3))
        if sg > 0:
            O.append(("sub", L.ell(W[-1] + (0.2, 0.75, 0.3), (0.9, 0.55, 0.9), rot_matrix(25, 0, 20)), 0.05))
    return O


def ribs(c, yaw, H):
    """Curved ribs of the kill standing out of the earth, one broken short."""
    O = []
    R = rot_matrix(0, 0, yaw)
    r = config.fdm_pick(0.5, 0.62)
    for i, k in enumerate((0.8, 1.0, 0.5, 0.92)):
        P = catmull([(i * 2.1, 0, -0.5), (i * 2.1 + 0.2, 1.7, 2.3), (i * 2.1 + 0.4, 1.4, 4.5), (i * 2.1 + 0.5, -0.4, 6.1), (i * 2.1 + 0.5, -2.4, 6.5)], 6)
        P = P[:max(4, int(len(P) * (0.5 if k == 0.5 else 1)))]
        Q = [np.array([c[0], c[1], H]) + R @ (np.asarray(p) * (1, max(k, 0.8), max(k, 0.8))) for p in P]
        for q in tube_chunks(Q, list(np.linspace(r + 0.18, r - 0.06, len(Q))), 12, exact=True):
            O.append(("add", q, 0.15))
    for i in range(9):  # half-buried backbone, a spine standing on each vertebra
        q = np.array([c[0], c[1], H]) + R @ np.array([-1.0 + i * 1.05, -0.3, 0.35])
        O.append(("add", Ellipsoid(q, (0.62, 0.95, 0.85), R), 0.12))
        O.append(("add", Cone(q, q + (0, 0, 1.25), 0.5, r - 0.05), 0.1))
    return O


def build(seed=1091):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    h = config.vox(config.fdm_pick(0.155, 0.165))
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    f = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 34.0), h)

    ops, hard = [], []
    m = lambda p, k: ops.append(("add", p, k))  # noqa: E731
    # spine from the back of the head to the tail tip
    sw = Sweep([V(-0.7, -9.0, 25.2), V(-0.2, -7.6, 22.4), V(0, -5.2, 19.6), V(0, -1.0, 17.8), V(0.2, 4.0, 17.4), V(0.9, 9.0, 17.2),
                V(3.2, 13.6, 16.4), V(7.4, 16.8, 15.2), V(12.4, 16.8, 14.0), V(16.6, 13.6, 13.2), V(19.0, 8.8, 13.2), V(19.6, 5.0, 13.8)],
               [3.0, 3.5, 4.6, 5.3, 5.0, 4.3, 3.5, 2.75, 2.1, 1.55, 1.05, 0.62], [(0, 0, 1)] * 12)
    for q in tube_chunks(sw.P, list(sw.r), 12, exact=True):
        m(q, 0.8)
    m(Ellipsoid(V(0, -4.4, 17.0), (5.2, 5.6, 6.0), rot_matrix(-32, 0, 0)), 1.5)  # chest
    m(Ellipsoid(V(0, 0.4, 15.6), (4.7, 6.2, 4.9)), 1.5)  # belly
    m(Ellipsoid(V(0.2, 4.6, 17.6), (4.4, 5.6, 5.1)), 1.5)  # hips
    m(Ellipsoid(V(0.4, 9.0, 15.8), (3.0, 5.0, 3.4), rot_matrix(-6, 0, -6)), 1.2)  # muscle from tail to thigh
    m(Ellipsoid(V(-0.4, -8.8, 21.4), (2.3, 2.3, 3.6), rot_matrix(-20, 0, 0)), 1.2)  # throat
    for M_, C_ in (leg(1, V(4.0, 3.8, 16.2), V(6.0, -1.2, 10.4), V(6.2, 5.0, 5.8), V(6.4, 2.4, 1.35), 10, 0.45, H),
                   leg(-1, V(-3.9, 2.6, 16.2), V(-6.2, -4.6, 12.4), V(-6.2, -2.6, 7.6), V(-6.1, -6.6, 4.9), -14, 0.5, H),
                   arm(1, V), arm(-1, V)):
        ops += M_
        hard += C_
    u, v, w = frame(_n((-0.22, -1.0, 0.10)))
    L = Local(V(-0.8, -9.4, 25.8), np.column_stack([u, v, w]), 1.0)
    M_, H_ = head(L)
    ops += M_
    hard += H_
    f.apply_ops(ops)
    skin(f, seed, H, sw, L)
    for s in np.arange(6.5, sw.L - 3.0, 1.75):  # low knobs down the back
        p, t, d, sd, r = sw.at(s)
        q = f.surface_point(p, d, t_max=9.0)
        if q is not None and np.linalg.norm(q - p) < 1.9 * r:
            k = 0.36 + 0.055 * r
            hard.append(("add", Ellipsoid(q, (k, k * 1.35, k), np.column_stack([sd, t, d])), 0.25))
    for o in (0.0, 1.3, 2.6):  # old claw scars on the left flank
        P = [f.surface_point(V(0.5, -4.6 + o + t * 2.2, 20.6 - t * 4.4), (1, 0, 0), t_max=12.0) for t in np.linspace(0, 1, 7)]
        P = [p for p in P if p is not None]
        for p, q in zip(P[:-1], P[1:]):
            hard.append(("sub", Cone(p, q, 0.36), 0.15))
    d = _n((-0.42, -0.9, 0))
    u, v, w = frame(d)
    hard += old_skull(Local(V(-7.6, -10.6, 0.0), np.column_stack([u, v, w]), 1.0))
    hard += ribs((8.0, -15.4), 28, H)
    for c, n, ln in (((17.8, -3.6), 7, 4.4), ((-17.6, -1.8), 7, 4.8), ((-3.4, 19.2), 6, 4.0), ((14.6, 9.4), 6, 3.6)):
        hard += fern(c, H, n, ln, rng.uniform(0, 1), rng)
    hard += mud(np.array([-12.6, 13.0]), np.array([-9.0, 6.2]), 4.4, H)
    hard += track((-12.2, 12.6), -14, H) + track((-9.2, 6.6), -8, H)
    for _ in range(26):  # stones
        t, q = rng.uniform(0, 2 * math.pi), rng.uniform(9, 21.5)
        x, y, g = q * math.cos(t), q * math.sin(t), rng.uniform(0.45, 1.0)
        if math.hypot(x + 11, y - 10) < 8.5:
            continue
        hard.append(("add", Ellipsoid((x, y, H + 0.25), (g, 0.8 * g, 0.7 * g), rot_matrix(0, 0, rng.uniform(0, 180))), 0.12))
    f.apply_ops(hard)

    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2), f.d.shape)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    man = f.to_manifold()
    HEAD_TOP = float(man.bounding_box()[5] - H)
    base, _ = textured_base(D, "earth", seed=seed)
    parts = sorted((base + man).decompose(), key=lambda q: -q.volume())
    for q in parts[1:]:  # only sub-millimetre crumbs cut off by the rim may be dropped
        if q.volume() > 0.5:
            raise RuntimeError(f"detached piece of {q.volume():.2f} mm3 at {q.bounding_box()}")
    return parts[0]


def measure_height(m):
    """Top of the brow above the base top."""
    return HEAD_TOP
