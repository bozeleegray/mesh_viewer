"""Pixiu, Medium, 25 mm base: the winged guardian beast of Chinese legend, with the head of a Chinese dragon on
the body of a lion, protruding eyes, sharp teeth, deer-like antlers (one on the male, the tianlu, who goes
out into the world to search for gold; two on the female, the bixie) and a split tail hanging low over its
rear. It has a voracious appetite for gold, silver and jewels alone, and brings its master money in its mouth.
Stone pixiu guarded the tombs of Han emperors. This is a tianlu guarding a tomb hoard, in the pose of the
Han tomb statues: chest thrust out, haunches low, neck arched and head raised, a cash coin in its jaws, one
forepaw planted on a silver ingot on top of a heap of coins.

- Body: deep chest with throat plates, slim loin, low haunches, a ridge of spines from the crown of the neck
  to the rump, scales over the flanks and thighs (resin and FDM) and raised curls on shoulder and hip.
- Head: a large dragon's head with a long snout, flared nostrils, curled brows, protruding eyes, fangs and
  rows of teeth, whiskers, a beard, a mane of separate curled locks and one branching antler.
- Wings: rooted at the shoulders and swept up and back, three rows of feathers under a curled leading edge.
- Tail: hangs behind the haunches and splits into two curled tufts that rest on the floor.
- Ground: flagstones of the tomb, a heap of cash coins and ingots, a stack and scatter of coins and a jade
  bi disc.

FDM: thicker feathers and spines; no square holes cut through the coins.

Myth creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.bugbear import _seg_ell
from detailed.canine import FlatCone, _n, _tip
from detailed.chuul import Cyl
from detailed.nian import _Bounds
from detailed.parts import bezier_tube_ops
from detailed.wolf import foreleg_ops, hindleg_ops, paw_ops

META = {"name": "Pixiu", "diam": 25.0, "size": "M", "height": 15.0, "color": (190, 160, 96)}
TAGS = {"category": "monster", "race": "pixiu", "creature_type": "celestial", "role": "guardian",
        "weapons": ["bite", "claws"], "gear": ["coin"], "armor": "none",
        "features": ["dragon head", "single antler", "wings", "protruding eyes", "fangs", "forked tail", "gold"],
        "pose": "chest out, head raised, paw on a silver ingot, coin in its jaws"}
TOP = None
HEAD_S = 1.22  # scale of the head


def _ingot(ops, c, a, k=1.0):
    """A boat-shaped silver ingot: a hull with upturned ends and a domed centre."""
    iR = rot_matrix(0, 0, a)
    ops.append(("add", Ellipsoid(c, np.array([1.25, 0.75, 0.48]) * k, iR), 0.0))
    for e in (-1, 1):
        ops.append(("add", Ellipsoid(c + iR @ np.array([e * 1.0, 0, 0.42]) * k, np.array([0.42, 0.66, 0.34]) * k,
                                     iR @ rot_matrix(0, -e * 30, 0)), 0.25 * k))
    ops.append(("add", Ellipsoid(c + np.array([0, 0, 0.48]) * k, np.array([0.48, 0.44, 0.42]) * k), 0.15 * k))


def _coin(ops, c, R, r=0.85, t=None, hole=True):
    """A cash coin lying on face c (normal R z), on resin with its square hole."""
    t = config.fdm_pick(0.55, 0.7) if t is None else t
    ax = R @ np.array([0, 0, 1.0])
    ops.append(("add", Cyl(c, c + ax * t, r, r), 0.03))
    if hole:
        e = r * 0.24
        ops.append(("sub", Box(c + ax * t * 0.5, (e, e, t + 0.3), 0.03, R), 0.02))


def _spiral(f, centre, out, r, width, turns=1.6, start=0.0, hand=1):
    """A raised curl laid on the surface of field f, round `centre`, seen along `out`."""
    out = _n(out)
    u = _n(np.cross(out, (0, 0, 1.0)))
    v = np.cross(u, out)
    pts = []
    for q in np.linspace(0, 1, 26):
        a = start + hand * turns * 2 * math.pi * q
        rad = r * (1.0 - 0.82 * q)
        p = np.asarray(centre, float) + (u * math.cos(a) + v * math.sin(a)) * rad
        s = f.surface_point(p, out, t_max=5.0)
        pts.append(None if s is None else s - out * width * 0.25)
    for a, b in zip(pts, pts[1:]):
        if a is not None and b is not None and np.linalg.norm(a - b) < r:
            f.apply(Cone(a, b, width, width), "add", 0.08)


# ------------------------------------------------------------------ head
def head_ops(c, R, s=HEAD_S, jaw_open=26.0):
    """A Chinese dragon's head (local -Y forward, +X the figure's left) with a coin in its jaws.
    Returns (body ops, detail ops)."""
    C = np.asarray(c, float)
    P = lambda q: C + s * (R @ np.asarray(q, float))  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(q), np.asarray(rad, float) * s, R if rr is None else R @ rr)  # noqa: E731
    rf = config.r_feature
    body, det = [], []
    body += [("add", E((0, 0.3, 0.15), (1.1, 1.3, 1.0)), 0.0),  # cranium
             ("add", E((0, -0.6, 0.45), (0.95, 0.8, 0.6)), 0.35 * s),  # forehead
             ("add", E((0, -1.75, -0.05), (0.7, 1.3, 0.48)), 0.3 * s),  # long snout
             ("add", E((0, -2.75, 0.08), (0.76, 0.55, 0.5)), 0.25 * s)]  # broad end of the snout
    for sx in (-1, 1):
        body.append(("add", E((sx * 0.85, -0.45, -0.32), (0.55, 0.85, 0.6)), 0.35 * s))  # cheeks
    body.append(("sub", E((0, -2.0, -0.72), (0.9, 1.6, 0.34), rot_matrix(jaw_open * 0.45, 0, 0)), 0.08 * s))  # gape
    piv = np.array([0, -0.25, -0.6])
    Rj0 = rot_matrix(jaw_open, 0, 0)
    J = lambda q: C + s * (R @ (piv + Rj0 @ (np.asarray(q, float) - piv)))  # noqa: E731
    Rj = R @ Rj0
    body.append(("add", Ellipsoid(J((0, -1.5, -0.9)), np.array([0.66, 1.3, 0.3]) * s, Rj), 0.2 * s))  # lower jaw
    body.append(("add", Ellipsoid(J((0, -2.55, -0.86)), np.array([0.46, 0.4, 0.3]) * s, Rj), 0.2 * s))  # chin
    body.append(("add", Ellipsoid(J((0, -1.7, -0.68)), np.array([0.36, 0.95, 0.16]) * s, Rj), 0.06 * s))  # tongue
    for sx in (-1, 1):
        det.append(("add", Sphere(P((sx * 0.36, -3.02, 0.3)), 0.31 * s), 0.08 * s))  # flared nostrils
        det.append(("sub", Sphere(P((sx * 0.4, -3.32, 0.3)), 0.13 * s), 0.03 * s))
        # protruding eyes under heavy brows that curl up at the outer end
        ec = np.array([sx * 0.74, -1.02, 0.46])
        det.append(("sub", Sphere(P(ec + np.array([0, -0.05, 0])), 0.54 * s), 0.08 * s))  # socket
        det.append(("add", Sphere(P(ec), 0.42 * s), 0.02 * s))  # eyeball
        if not config.FDM:
            det.append(("sub", Sphere(P(ec + np.array([sx * 0.17, -0.42, 0.0])), 0.12 * s), 0.02 * s))  # pupil
        det += bezier_tube_ops(P((sx * 0.18, -1.35, 0.9)), P((sx * 0.8, -1.35, 1.25)), P((sx * 1.3, -0.55, 0.98)),
                               rf(0.25 * s), rf(0.2 * s), n=8, k=0.06 * s)
        det.append(("add", Sphere(P((sx * 1.3, -0.45, 1.12)), rf(0.24 * s)), 0.05 * s))
        # fangs and rows of pointed teeth
        det.append(("add", Cone(P((sx * 0.55, -2.8, -0.3)), P((sx * 0.56, -2.82, -1.2)), rf(0.24 * s), _tip(0.1 * s)), 0.03 * s))
        det.append(("add", Cone(J((sx * 0.46, -2.55, -0.8)), J((sx * 0.5, -2.62, -0.2)), rf(0.23 * s), _tip(0.1 * s)), 0.03 * s))
        for k in range(4):
            yk = -2.25 + 0.42 * k
            det.append(("add", Cone(P((sx * 0.62, yk, -0.36)), P((sx * 0.62, yk, -0.74)), rf(0.19 * s), _tip(0.09 * s)), 0.02 * s))
            det.append(("add", Cone(J((sx * 0.54, yk + 0.2, -0.82)), J((sx * 0.55, yk + 0.2, -0.46)), rf(0.18 * s), _tip(0.09 * s)), 0.02 * s))
        # lip line
        det += bezier_tube_ops(P((sx * 0.72, -2.95, -0.22)), P((sx * 0.85, -1.7, -0.45)), P((sx * 1.05, -0.5, -0.45)),
                               rf(0.2 * s), rf(0.18 * s), n=8, k=0.06 * s)
        # long whiskers sweeping out and back, curled at the tip
        w0, w1, w2 = P((sx * 0.68, -2.75, 0.02)), P((sx * 2.0, -2.5, 0.25)), P((sx * 2.05, -1.0, -0.55))
        det += bezier_tube_ops(w0, w1, w2, rf(0.2 * s), rf(0.16 * s), n=10, k=0.04 * s)
        det += bezier_tube_ops(w2, P((sx * 2.05, -0.55, -0.95)), P((sx * 1.7, -0.85, -0.75)), rf(0.16 * s), rf(0.15 * s),
                               n=6, k=0.04 * s)
        # small pointed ears laid back
        b0, tip = P((sx * 0.85, 0.45, 0.6)), P((sx * 1.95, 1.15, 1.15))
        opening = R @ _n((sx * 0.4, -0.7, 0.5))
        det.append(("add", FlatCone(b0, tip, 0.48 * s, rf(0.2 * s), config.fdm_pick(0.6, 1.1),
                                    side=np.cross(opening, tip - b0), rr=0.2), 0.15 * s))
    # beard: three curling locks under the chin
    for x, ln in ((-0.38, 0.8), (0.0, 1.15), (0.38, 0.8)):
        det += bezier_tube_ops(J((x, -2.25, -1.0)), J((x * 1.6, -2.3, -1.4 - ln * 0.6)), J((x * 1.8, -1.4, -1.35 - ln * 0.55)),
                               0.24 * s, rf(0.14 * s), n=8, k=0.08 * s)
    # the coin, held upright between the front fangs
    cR = R @ rot_matrix(90, 0, 0)  # face forward
    _coin(det, P((0, -2.98, -0.82)), cR, r=0.66 * s, t=config.fdm_pick(0.7, 0.95), hole=not config.FDM)
    return body, det


def antler_ops(c, R, s=HEAD_S):
    """The single branching antler of a tianlu, from the crown, with a ridged burr at the root."""
    C = np.asarray(c, float)
    P = lambda q: C + s * (R @ np.asarray(q, float))  # noqa: E731
    rf = config.r_feature
    a0, a1, a2 = P((0, -0.15, 0.95)), P((0, 0.0, 3.0)), P((0, 1.75, 3.55))
    ops = bezier_tube_ops(a0, a1, a2, 0.4 * s, rf(0.22 * s), n=14, k=0.1 * s)
    for i in range(7):
        a = 2 * math.pi * i / 7
        ops.append(("add", Sphere(P((0.4 * math.cos(a), -0.15 + 0.4 * math.sin(a), 1.2)), rf(0.16 * s)), 0.05 * s))
    q = lambda t: (1 - t) ** 2 * a0 + 2 * (1 - t) * t * a1 + t * t * a2  # noqa: E731
    for t, mid, end in ((0.3, (0, -0.85, 0.2), (0, -1.05, 1.15)), (0.62, (0, -0.35, 0.55), (0, -0.3, 1.3))):
        b = q(t)
        ops += bezier_tube_ops(b, b + R @ np.array(mid) * s, b + R @ np.array(end) * s, rf(0.27 * s), rf(0.17 * s),
                               n=8, k=0.06 * s)
    return ops


def wing_ops(sx, root):
    """One wing swept up and back from the shoulder: a thick curled leading edge and three rows of
    feathers lying in a plane that leans outward."""
    root = np.asarray(root, float)
    X = lambda x, y, z: root + np.array([sx * x, y, z])  # noqa: E731
    lead = [X(0, 0, 0), X(1.6, 0.3, 2.8), X(2.7, 3.2, 4.2)]
    q = lambda t: (1 - t) ** 2 * lead[0] + 2 * (1 - t) * t * lead[1] + t * t * lead[2]  # noqa: E731
    rf = config.r_feature
    ops = bezier_tube_ops(*lead, 0.66, rf(0.3), n=14, k=0.15)
    th = config.fdm_pick(0.78, 1.15)
    nrm = _n(np.array([sx * 1.0, -0.3, -0.35]))
    # long flight feathers, then shorter coverts over them, each row standing a little proud of the last
    for row, (n, ln, w, off) in enumerate(((8, 4.3, 0.64, 0.0), (7, 2.6, 0.62, 0.24), (6, 1.35, 0.56, 0.46))):
        for i in range(n):
            t = 0.08 + 0.9 * i / (n - 1)
            b = q(t) + nrm * off
            d = np.array([sx * (0.1 + 0.25 * t), 0.55 + 0.45 * t, -0.95 + 1.25 * t])
            d = _n(d - nrm * (d @ nrm))
            L = ln * (0.72 + 0.4 * math.sin(math.pi * min(t * 0.85 + 0.1, 1.0)))
            side = np.cross(nrm, d)
            ops.append(("add", FlatCone(b - d * 0.15, b + d * L, w, rf(0.4), th, side=side, rr=0.18), 0.03))
            if not config.FDM and row == 0:  # quill down each flight feather
                ops.append(("add", Cone(b + nrm * th * 0.5, b + d * L * 0.85 + nrm * th * 0.5, 0.12, 0.1), 0.03))
    # the whorl at the wing's root
    u = _n(np.cross(nrm, (0, 0, 1.0)))
    v = np.cross(u, nrm)
    c = q(0.12) + nrm * 0.65
    pts = [c + (u * math.cos(a) + v * math.sin(a)) * 0.95 * (1 - a / 12.0) for a in np.linspace(0, 9.0, 22)]
    for a, b in zip(pts, pts[1:]):
        ops.append(("add", Cone(a, b, rf(0.24), rf(0.24)), 0.05))
    return ops


# ------------------------------------------------------------------ build
def build(seed=8888):
    global TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.082, 0.09))
    rf, rh = config.r_feature, config.r_haft
    g = H + 0.15
    V = lambda x, y, z: np.array([x, y, g + z], float)  # noqa: E731

    # ---- torso: thrust-out chest, slim loin, haunches low
    ops = [("add", Ellipsoid(V(0, -1.6, 6.9), (2.15, 2.6, 2.6), rot_matrix(-24, 0, 0)), 0.0),  # ribcage
           ("add", Ellipsoid(V(0, -3.0, 6.6), (1.85, 1.6, 2.2), rot_matrix(-15, 0, 0)), 0.8),  # chest
           ("add", Ellipsoid(V(0, 1.2, 6.4), (1.45, 2.4, 1.6), rot_matrix(-18, 0, 0)), 0.9),  # loin
           ("add", Ellipsoid(V(0, 3.9, 5.6), (1.9, 2.0, 1.9)), 0.9)]  # rump
    legs = {"rf": [(-1.75, -2.5, 6.8), (-2.2, -1.7, 4.0), (-2.15, -3.6, 1.6), (-2.15, -4.1, 0.75)],
            "lf": [(1.75, -2.8, 7.0), (2.4, -3.0, 4.4), (2.2, -5.3, 4.4), (2.2, -5.9, 3.65)],
            "rh": [(-1.6, 3.9, 5.8), (-2.55, 1.6, 3.5), (-2.3, 5.4, 1.9), (-2.3, 4.6, 0.75)],
            "lh": [(1.6, 3.9, 5.8), (2.55, 2.8, 3.4), (2.3, 6.8, 1.8), (2.3, 6.1, 0.75)]}
    legs = {k: [V(*p) for p in v] for k, v in legs.items()}
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(V(sx * 1.55, -2.1, 7.2), (0.95, 1.35, 1.9), rot_matrix(12, sx * 8, 0)), 0.7))
        ops.append(("add", Ellipsoid(V(sx * 1.55, 3.6, 5.0), (1.15, 2.0, 2.1), rot_matrix(30, 0, 0)), 0.7))
    for key in ("rf", "lf"):
        J = legs[key]
        ops += foreleg_ops(J)
        ops.append(("add", Cone(J[0], J[1], 1.15, 0.9), 0.45))
        ops.append(("add", Cone(J[1], J[2], 0.95, 0.74), 0.35))
        ops.append(("add", Cone(J[2], J[3], 0.72, 0.72), 0.2))
    for key in ("lh", "rh"):
        ops += hindleg_ops(legs[key])
        ops.append(("add", _seg_ell(legs[key][0], legs[key][1], 0.55, (1.1, 1.25, 1.75)), 0.55))
        ops.append(("add", Cone(legs[key][2], legs[key][3], 0.68, 0.66), 0.25))
    # ---- neck arched up from the chest
    neck = [V(0, -2.6, 7.9), V(0, -5.0, 9.8), V(0, -4.5, 11.8)]
    ops += bezier_tube_ops(*neck, 1.75, 1.0, n=10, k=0.5)
    # ---- head, raised and turned a little to its left
    hc = V(0.15, -5.0, 12.4)
    hR = rot_matrix(-2.0, 0.0, 17.0)
    hb, hd = head_ops(hc, hR)
    paw_det = []
    for key, f_, u_, side, pads, sc in (("rf", (-0.1, -1, 0), (0, 0, 1), -1, False, 1.25),
                                        ("rh", (-0.1, -1, 0), (0, 0, 1), -1, False, 1.15),
                                        ("lh", (0.1, -1, 0), (0, 0, 1), 1, False, 1.15),
                                        ("lf", (0.05, -1, -0.2), (0, -0.2, 1), 1, False, 1.2)):
        foot = legs[key][-1]
        c = foot + np.array([0, -0.2, -0.85])
        b, d = paw_ops(c, f_, u_, s=sc, front=key[1] == "f", side=side, pads=pads)
        ops += b
        paw_det += d
    extra = antler_ops(hc, hR) + [o for sx in (-1, 1) for o in wing_ops(sx, V(sx * 1.35, -1.8, 8.3))]
    boxes = [p.bbox() for op, p, _ in extra if op == "add"]
    boxes += [Sphere(hc, 4.8 * HEAD_S).bbox(), Sphere(V(0, 8.0, 2.0), 4.0).bbox()]  # mane, tail
    ops.append(("add", _Bounds(np.min([b[0] for b in boxes], 0), np.max([b[1] for b in boxes], 0)), 0.0))
    f = field_from_ops(ops, h, pad=1.4)

    # ---- scales over flanks and thighs
    X, Y, Z = f.grid()
    Xf, Yf, Zf = (np.broadcast_to(A, f.d.shape) for A in (X, Y, Z))
    band = (np.abs(f.d) < 0.5) & (Zf > g + 2.6) & (Yf > -2.6) & (Yf < 5.6)
    Xb, Yb, Zb = Xf[band], Yf[band], Zf[band]
    sz = config.fdm_pick(1.05, 1.3)
    ang = np.arctan2(np.abs(Xb), Zb - (g + 5.8)) * 2.4 / sz  # round the body from the spine
    row = np.floor(ang)
    u = (Yb / sz + 0.5 * np.mod(row, 2)) % 1.0 - 0.5
    lap = np.clip((ang - row) - (1.0 - 3.2 * u * u) * 0.45, -0.5, 0.5)  # distance to the scalloped edge
    groove = np.exp(-(lap / 0.14) ** 2)
    fade = np.clip((Yb + 2.6) / 1.0, 0, 1) * np.clip((5.6 - Yb) / 0.8, 0, 1) * np.clip((Zb - (g + 2.6)) / 0.8, 0, 1)
    f.d[band] = (f.d[band] + config.fdm_pick(0.13, 0.16) * groove * fade).astype(np.float32)
    # ---- short coat ripple elsewhere
    band = np.abs(f.d) < 0.4
    f.d[band] = (f.d[band] + 0.025 * Noise3(1.3, seed)(Xf[band], Yf[band], Zf[band])).astype(np.float32)

    # ---- throat and chest plates: grooves across the front of the neck and chest
    bez = lambda t: (1 - t) ** 2 * neck[0] + 2 * (1 - t) * t * neck[1] + t * t * neck[2]  # noqa: E731
    path = [V(0, -2.6, 4.4), V(0, -3.6, 5.3), V(0, -4.1, 6.4), V(0, -4.3, 7.6)] + [bez(t) for t in (0.4, 0.55, 0.7, 0.85)]
    for p in path:
        pts = []
        for a in np.linspace(-55, 55, 11):
            d = np.array([math.sin(math.radians(a)), -math.cos(math.radians(a)), -0.15])
            s = f.surface_point(np.array([0.0, p[1] + 0.9, p[2] + 0.15 * abs(a) / 55]), _n(d), t_max=5.0)
            pts.append(s if s is not None and abs(s[0]) < 1.75 else None)
        for a, b in zip(pts, pts[1:]):
            if a is not None and b is not None and np.linalg.norm(a - b) < 1.2:
                f.apply(Cone(a, b, 0.13, 0.13), "sub", 0.08)

    # ---- raised curls on shoulders and hips
    for sx in (-1, 1):
        out = (sx, -0.1, 0.05)
        _spiral(f, V(0, -1.9, 6.6), out, 1.25, rf(0.22), start=math.pi / 2, hand=sx)
        _spiral(f, V(0, 3.7, 5.1), out, 1.35, rf(0.22), start=-math.pi / 2, hand=-sx)

    # ---- spine ridge from the back of the neck to the root of the tail
    for k in range(11):
        y = -1.2 + 0.6 * k
        s = f.surface_point(V(0, y, 6.0), (0, 0, 1), t_max=8.0)
        if s is None:
            continue
        L = 0.8 - 0.025 * k
        f.apply(FlatCone(s + (0, -0.05, -0.3), s + (0, 0.55, L), 0.42, rf(0.18), config.fdm_pick(0.6, 1.0),
                         side=np.array([0, 1.0, -0.4]), rr=0.15), "add", 0.08)

    for op, p, k in paw_det:
        f.apply(p, op, k)
    for op, p, k in hb:
        f.apply(p, op, max(k, 0.25))

    # ---- mane: separate curled locks in two ranks behind the jaws, lying back down the neck
    P = lambda q: hc + HEAD_S * (hR @ np.asarray(q, float))  # noqa: E731
    lrng = np.random.default_rng(seed)
    for rank, (yy, rad, ln, r0) in enumerate(((0.55, 0.95, 2.0, 0.42), (1.2, 0.75, 1.8, 0.4))):
        for a in (-150, -112, -74, -38, 38, 74, 112, 150) if rank == 0 else (-128, -90, -52, 52, 90, 128):
            ca, sa = math.cos(math.radians(a)), math.sin(math.radians(a))  # a: from the crown round the sides
            b = P((rad * sa, yy, rad * ca))
            m = P((sa * (rad + 0.95), yy + 0.9, ca * (rad + 0.55) - 0.45))
            e = P((sa * (rad + 0.6), yy + ln, ca * (rad + 0.75) - 0.4 + lrng.uniform(-0.15, 0.15)))
            for op, p, k in bezier_tube_ops(b, m, e, r0 * HEAD_S, rf(0.3), n=10, k=0.12):
                f.apply(p, op, k)
            curl = e + (e - m) * 0.22 + hR @ np.array([sa * 0.3, -0.25, ca * 0.45])
            for op, p, k in bezier_tube_ops(e, e + (e - m) * 0.45, curl, rf(0.3), rf(0.28), n=6, k=0.05):
                f.apply(p, op, k)
    for op, p, k in hd + antler_ops(hc, hR):
        f.apply(p, op, k)

    # ---- wings
    for sx in (-1, 1):
        root = V(sx * 1.35, -1.8, 8.3)
        for op, p, k in wing_ops(sx, root):
            f.apply(p, op, k)
        f.apply(Ellipsoid(root + (sx * 0.1, 0.1, -0.15), (0.75, 1.15, 0.75), rot_matrix(30, 0, 0)), "add", 0.45)

    # ---- tail: hanging from the rump, split into two curled tufts resting on the floor
    fork = V(0, 7.4, 3.0)
    for op, p, k in bezier_tube_ops(V(0, 5.3, 6.2), V(0, 7.9, 6.0), fork, 0.62, 0.48, n=14, k=0.2):
        f.apply(p, op, k)
    for sx in (-1, 1):
        e = V(sx * 1.9, 8.1, 0.45)
        for op, p, k in bezier_tube_ops(fork, V(sx * 0.6, 7.6, 0.9), e, 0.5, rf(0.34), n=10, k=0.15):
            f.apply(p, op, k)
        # tuft: three flame locks curling off the end
        for dx, dy, z in ((1.7, -0.2, 0.55), (1.4, 0.9, 1.0), (0.5, 1.35, 0.4)):
            m = e + (sx * dx * 0.7, dy * 0.9, 0.0)
            tip = e + (sx * dx * 0.75, dy * 0.8, z + 0.5)
            for op, p, k in bezier_tube_ops(e, m + (sx * 0.3, 0.2, 0), tip, rh(0.45), rf(0.18), n=9, k=0.12):
                f.apply(p, op, k)

    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    TOP = float(g + 9.2 - H)
    m_body = f.to_manifold()

    # ---- the hoard
    T = H + 0.1
    lf = legs["lf"][-1]
    heap = np.array([lf[0], lf[1] - 0.7, H])
    under = lf[2] - 0.85  # sole of the raised paw
    gops = [("add", Ellipsoid(heap, (2.5, 2.3, under - H - 0.85)), 0.0)]
    rng = np.random.default_rng(seed + 5)
    hh = under - H - 0.85  # height of the heap under its coins
    for n, r, zf in ((11, 0.9, 0.3), (7, 0.62, 0.72), (3, 0.3, 0.95)):  # three rings of coins bedded in the heap
        for i in range(n):
            a = 2 * math.pi * i / n + rng.uniform(-0.2, 0.2)
            x, y = 2.45 * r * math.cos(a), 2.25 * r * math.sin(a)
            tilt = rot_matrix(-math.sin(a) * 40 * r, math.cos(a) * 40 * r, rng.uniform(0, 90))
            c = heap + (x, y, hh * zf - 0.2)
            gops.append(("add", Cyl(c, c + tilt @ np.array([0, 0, 0.62]), 0.78, 0.78), 0.03))
            if not config.FDM:  # raised square and rim of the coin's face
                top = c + tilt @ np.array([0, 0, 0.62])
                gops.append(("add", Box(top, (0.24, 0.24, 0.13), 0.04, tilt), 0.02))
                gops.append(("sub", Box(top, (0.1, 0.1, 0.3), 0.02, tilt), 0.02))
    _ingot(gops, np.array([heap[0], lf[1] - 0.2, under - 0.6]), 10, k=1.3)
    _ingot(gops, np.array([-5.4, -6.2, H + 0.45]), 38, k=1.0)
    _ingot(gops, np.array([7.3, 1.2, H + 0.45]), -65, k=0.9)
    for cx, cy, n in ((6.4, -5.8, 5), (7.6, -4.0, 3), (-7.6, 1.0, 4)):  # stacks
        for j in range(n):
            _coin(gops, np.array([cx + rng.uniform(-0.12, 0.12), cy + rng.uniform(-0.12, 0.12),
                                  H + j * config.fdm_pick(0.56, 0.7)]),
                  rot_matrix(0, 0, rng.uniform(0, 90)), hole=j == n - 1 and not config.FDM)
    for x, y, a in ((-3.0, -8.8, 20), (-1.6, -9.4, 65), (0.2, -8.3, 5), (-7.0, -3.6, 40), (5.0, 6.6, 75),
                    (8.6, -1.6, 12), (-6.6, 5.6, 30), (4.4, -9.0, 50)):
        _coin(gops, np.array([x, y, H - 0.02]), rot_matrix(rng.uniform(-7, 7), rng.uniform(-7, 7), a), hole=not config.FDM)
    bi = np.array([-6.0, 3.3, H + 0.15])  # jade bi disc with its grain pattern
    gops.append(("add", Cyl(bi, bi + (0, 0, 0.55), 1.7, 1.7), 0.05))
    gops.append(("sub", Cyl(bi - (0, 0, 0.5), bi + (0, 0, 1.2), 0.55, 0.55), 0.05))
    for n, r in ((7, 0.95), (12, 1.35)):
        for i in range(n):
            a = 2 * math.pi * i / n
            gops.append(("add", Sphere(bi + (r * math.cos(a), r * math.sin(a), 0.55), rf(0.3)), 0.03))
    gf = field_from_ops(gops, config.vox(0.07), pad=0.6)
    Xg, Yg, Zg = gf.grid()
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(Zg, gf.d.shape)).astype(np.float32)
    gf.d = np.maximum(gf.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)

    base, _ = textured_base(D, "flagstone", seed=seed)
    m = base + gf.to_manifold() + m_body
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 3) for p in parts)[-5:])
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the shoulders above the base top (wings, head and antler excluded)."""
    return TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/pixiu.py",
#  "items": [
#   {"id": "detail:pixiu", "name": "Pixiu", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/pixiu.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["tomb"],
#     "features": ["dragon head", "fangs", "forked tail", "gold", "protruding eyes", "single antler", "wings"],
#     "gear": ["coin"],
#     "origin": ["chinese"],
#     "pose": ["chest out, head raised, paw on a silver ingot, coin in its jaws"],
#     "race": ["pixiu"],
#     "role": ["guardian"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
