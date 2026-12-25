"""Zmey Gorynych, Large, 50 mm base: the three-headed, fire-breathing dragon of Slavic folklore (the Slavic
dragon: Russian zmey, Ukrainian zmiy, Bulgarian zmei). In the Russian bylina he breaks his truce with the
bogatyr Dobrynya Nikitich and carries off the princess Zabava; in the wonder tales the many-headed zmei comes
to the Kalinov Bridge over the burning river Smorodina, where a hero waits for him at midnight. Here he has
come to the bridge: reared on his hind legs, wings spread, the right forefoot crushing down on the bridge's
cap beam, the left one raised to strike, the three heads fanned out over the river.

Built here:
- Trunk, central neck and tail: one seamless spline tube; two side necks of the same kind fan out from a
  broad chest, each with its own belly plates, scales and dorsal spines.
- Heads (the Young Dragon's, `young_dragon.head_ops`): the middle one highest and roaring, the right one
  snapping down at the bridge, the left one hissing with its jaws parted.
- Wings on a wider, higher spread than the Young Dragon's: arm, four fingers, billowing membrane, creases.
- The bridge: a cap beam on two posts, an iron band at each end, three deck logs broken off over the river,
  the stump of the next trestle standing in it.
- The Smorodina: a channel with raised banks across the front, wave ridges and tongues of flame.
- The last hero's gear on his left: a kite shield with a rim and boss lying on a rock, a pointed helmet with
  a nose guard, a sword driven into the ground.

FDM: thicker membranes, spines, claws and flames.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, Sphere, rot_matrix
from detailed import young_dragon as yd
from detailed.canine import FlatCone, _n, _tip
from detailed.folk import Torus
from detailed.membrane import bezier, membrane_ops, polyline
from detailed.parts import bezier_tube_ops
from detailed.undead import Tube, tube_chunks

META = {"name": "Zmey Gorynych", "diam": 50.0, "size": "L", "height": 38.0, "color": (120, 66, 52)}
TAGS = {"category": "monster", "race": "zmey", "creature_type": "dragon", "role": "three-headed dragon",
        "weapons": ["bites", "claws", "fire breath"], "gear": ["shield", "helmet", "sword"], "armor": "scale",
        "features": ["three heads", "horns", "open mouth", "scales", "wings", "claws", "tail", "spines",
                     "log bridge", "burning river"],
        "pose": "rearing over a broken bridge, one claw raised, three heads fanned out"}
HEAD_TOP = None
BEAM_Y, BEAM_Z, BEAM_R = -11.0, 7.6, 1.45  # the bridge's cap beam, along X
RIVER_Y = -15.2  # centre line of the river
# (cranium centre, pitch, yaw, jaw angle); positive yaw turns the head to his left (+X)
HEADS = [((0.0, -7.6, 37.4), 4.0, 0.0, 38.0),
         ((-10.4, -9.4, 27.0), 20.0, -34.0, 28.0),
         ((10.6, -8.6, 30.2), 2.0, 38.0, 15.0)]


def river_y(x):
    return RIVER_Y + 0.011 * x * x + 0.8 * np.sin(x * 0.22 + 0.6)  # bends round with the base's rim


def _dors(P, T, yaw):
    """Dorsal directions for a side neck: up and back, turned with the head by the neck's end."""
    out = []
    for i, t in enumerate(T):
        a = math.radians(yaw) * (1 - i / (len(T) - 1))
        hint = np.array([-0.8 * math.sin(a), 0.8 * math.cos(a), 0.6])
        out.append(_n(hint - t * (hint @ t)))
    return np.asarray(out)


def _tangents(P):
    T = np.gradient(P, axis=0)
    return T / np.linalg.norm(T, axis=1)[:, None]


def grip_arm(H):
    """Right foreleg reaching down, the toes hooked over the cap beam."""
    A = lambda x, y, z: np.array([-x, y, H + z])  # noqa: E731
    sh, el, wr = A(3.7, -2.6, 20.0), A(6.9, -3.4, 15.0), A(5.6, -8.2, 11.4)
    palm = A(5.4, BEAM_Y + 0.7, BEAM_Z + BEAM_R + 0.6)
    ops = [("add", Ellipsoid(A(3.9, -2.0, 20.0), (2.0, 2.3, 2.5)), 1.2),
           ("add", Ellipsoid(A(5.4, -3.0, 17.6), (1.4, 1.45, 2.0), rot_matrix(0, 32, 0)), 0.6),
           ("add", Ellipsoid(A(6.3, -5.4, 13.6), (1.05, 1.6, 1.05), rot_matrix(38, 0, 0)), 0.5),
           ("add", yd.limb_tube([sh, el, wr, palm], [1.6, 1.15, 0.9, 0.9], n_per=8, swell=((0.34, 0.06),)), 0.5),
           ("add", Ellipsoid(palm, (1.3, 1.35, 0.65)), 0.4)]
    det = []
    rr = BEAM_R + 0.4
    on = lambda x, a: np.array([x, BEAM_Y - rr * math.sin(a), H + BEAM_Z + rr * math.cos(a)])  # noqa: E731
    r = [q + config.fdm_pick(0.0, 0.1) for q in (0.58, 0.52, 0.48, 0.45)]
    for dx in (-1.25, 0.0, 1.25):
        pts = [on(palm[0] + dx * (0.7 + 0.2 * j), math.radians(a)) for j, a in enumerate((-12, 25, 62, 98))]
        ops.append(("add", yd.limb_tube(pts, r, swell=((1 / 3, 0.05), (2 / 3, 0.04))), 0.15))
        det += yd.claw_ops(pts[-1], _n(pts[-1] - pts[-2]), (0, 0.75, -0.65), 1.7, 0.42)
    tb = palm + np.array([0.9, 0.3, -0.1])
    te = on(palm[0] + 1.7, math.radians(-55))
    ops.append(("add", Tube([tb, te], [0.52, 0.45], exact=True), 0.2))
    det += yd.claw_ops(te, _n((0.1, 0.5, -0.8)), (0, -0.5, -0.8), 1.1, 0.38)
    return ops, det


def raised_arm(H):
    """Left foreleg raised to strike, the toes spread."""
    A = lambda x, y, z: np.array([x, y, H + z])  # noqa: E731
    sh, el, wr = A(3.7, -2.6, 20.0), A(8.4, -2.6, 16.6), A(9.8, -8.0, 18.6)
    palm = A(9.9, -9.9, 19.3)
    ops = [("add", Ellipsoid(A(3.9, -2.0, 20.0), (2.0, 2.3, 2.5)), 1.2),
           ("add", Ellipsoid(A(6.0, -2.6, 18.6), (2.1, 1.45, 1.4), rot_matrix(0, 34, 0)), 0.6),
           ("add", Ellipsoid(A(8.9, -4.6, 17.3), (1.05, 1.7, 1.05), rot_matrix(-20, 0, -14)), 0.5),
           ("add", yd.limb_tube([sh, el, wr, palm], [1.6, 1.15, 0.9, 0.95], n_per=8, swell=((0.34, 0.06),)), 0.5),
           ("add", Ellipsoid(palm, (1.35, 1.2, 0.75), rot_matrix(-20, 0, 0)), 0.4)]
    det = []
    r = [q + config.fdm_pick(0.0, 0.1) for q in (0.56, 0.5, 0.46)]
    for ang, lift in ((-34, 0.0), (0, 0.4), (34, 0.0)):
        a = math.radians(ang)
        d = np.array([math.sin(a), -math.cos(a), 0.0])
        p0 = palm + d * 0.7
        p1 = p0 + d * 1.5 + np.array([0, 0, 0.75 + lift])
        p2 = p1 + d * 1.35 + np.array([0, 0, -0.25])
        ops.append(("add", yd.limb_tube([p0, p1, p2], r, swell=((0.5, 0.05),)), 0.2))
        det += yd.claw_ops(p2, _n(p2 - p1), (0, 0.25, -0.95), 2.0, 0.44)
    te = palm + np.array([-1.5, 0.1, -0.9])
    ops.append(("add", Tube([palm + np.array([-0.6, 0.2, -0.2]), te], [0.52, 0.45], exact=True), 0.2))
    det += yd.claw_ops(te, _n((-0.5, -0.7, -0.4)), (0, 0, -1), 1.2, 0.38)
    return ops, det


def wing(sx, H):
    """One wing (sx = +1 left): wide and high, the trailing panel running down to the hip."""
    rf, rh = config.r_feature, config.r_haft
    Z = lambda x, y, z: np.array([sx * x, y, H + z])  # noqa: E731
    sh, el, wr = Z(2.6, 1.2, 21.6), Z(8.2, 5.4, 26.4), Z(13.2, 4.6, 34.0)
    tips = [Z(14.6, 3.4, 46.0), Z(20.6, 6.0, 41.6), Z(21.9, 8.4, 32.6), Z(18.8, 11.6, 22.6)]
    bend = [np.array([sx * 0.9, -0.6, 0.0]), np.array([0, -0.4, 0.9]), np.array([0, -0.2, 0.9]),
            np.array([sx * 0.7, 0.0, 0.3])]
    digits = [bezier(wr, (wr + tp) / 2 + bd, tp) for tp, bd in zip(tips, bend)]
    t = config.fdm_pick(0.85, 1.1)
    hint = (0, 1.0, -0.25)
    bones = [("add", yd.limb_tube([sh, el, wr], [1.35, 0.95, rh(0.78)], n_per=8, swell=((0.5, 0.08), (0.97, 0.14))), 0.4),
             ("add", Ellipsoid(sh + (el - sh) * 0.3, (1.45, 1.4, 1.45)), 0.7)]
    th = wr + np.array([sx * 0.1, -1.4, 0.9])
    bones.append(("add", Tube([wr, th], [0.55, 0.42], exact=True), 0.15))
    bones += yd.claw_ops(th, _n(th - wr), (0, 0, -1), 1.3, 0.38)
    for dg in digits:
        us = np.linspace(0, 1, 23)
        rs = [config.fdm_pick(0.0, 0.08) + rf(0.64 - 0.3 * u + sum(0.08 * math.exp(-((u - k) / 0.05) ** 2) for k in (0.3, 0.62)))
              for u in us]
        bones.append(("add", Tube(np.array([dg(u) for u in us]), rs, exact=True), 0.06))
        bones += yd.claw_ops(dg(1.0), _n(dg(1.0) - dg(0.95)), (0, 1.0, -0.3), 0.8, 0.34)
    mem = membrane_ops(polyline([sh, wr]), polyline([sh, el, wr]), t, nu=12, nv=5, sag=0.3, hint=hint, closed=True)
    for a, b, sc in zip(digits[:-1], digits[1:], (0.16, 0.18, 0.18)):
        mem += membrane_ops(a, b, t, nu=20, nv=10, scallop=sc, sag=0.8, hint=hint)
        nrm = _n(np.cross(a(1.0) - wr, b(1.0) - wr))
        nrm = nrm if nrm @ np.asarray(hint) > 0 else -nrm
        crease = np.array([0.5 * (a(u) + b(u)) + nrm * (0.8 * math.sin(0.5 * math.pi * min(1.0, u * 1.3)) + 0.05)
                           for u in np.linspace(0.12, 0.72, 13)])
        mem.append(("add", Tube(crease, [t * 0.5 + 0.2 - 0.14 * v for v in np.linspace(0, 1, 13)], exact=True), 0.25))
    mem += membrane_ops(polyline([sh, el, wr, tips[3]]), polyline([sh, Z(2.8, 3.4, 17.0), Z(3.1, 5.8, 12.4)]), t,
                        nu=24, nv=11, scallop=0.13, sag=0.9, hint=hint)
    return bones, mem


# ------------------------------------------------------------------ scenery
def log_ops(a, b, r, seed, k=0.0):
    """A debarked log, sawn square at both ends: a round bar with grain grooves along it and a slight waviness."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    ax = _n(b - a)
    e1 = _n(np.cross(ax, (0.3, 0.2, 1.0)))
    e2 = np.cross(ax, e1)
    L = float(np.linalg.norm(b - a))
    nz = Noise3(1.0, seed)

    def grain(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        d = [X - a[0], Y - a[1], Z - a[2]]
        u, v, w = (sum(c * e[i] for i, c in enumerate(d)) for e in (e1, e2, ax))
        body = np.sqrt(u * u + v * v) - r + 0.15 * nz(1.7 * u, 1.7 * v, 0.22 * w)
        rings = 0.07 * np.sin(np.sqrt(u * u + v * v) * 7.0)  # growth rings on the sawn ends
        return np.maximum(body, np.abs(w - L / 2) - L / 2 + rings)
    return [("add", Func(grain, np.minimum(a, b) - r - 0.2, np.maximum(a, b) + r + 0.2), k)]


def bridge_ops(H, seed):
    B = lambda x, y, z: np.array([x, y, H + z])  # noqa: E731
    ops = log_ops(B(-11.6, BEAM_Y, BEAM_Z), B(11.4, BEAM_Y, BEAM_Z), BEAM_R, seed)
    for sx in (-1, 1):
        ops += log_ops(B(sx * 9.2, BEAM_Y + 0.2, -0.5), B(sx * 9.0, BEAM_Y, BEAM_Z), 1.35, seed + 2 + sx, 0.15)
        ops.append(("add", Torus(B(sx * 10.6, BEAM_Y, BEAM_Z), (1, 0, 0), BEAM_R - 0.1, 0.4), 0.05))  # iron band
        # a knee brace from the post up to the beam
        ops.append(("add", Cone(B(sx * 9.0, BEAM_Y, 2.4), B(sx * 5.6, BEAM_Y, BEAM_Z - 0.6), 0.65), 0.15))
    deck = [(-1.0, -18.2, 7.4, 1.05), (1.4, -20.0, 5.9, 1.15), (4.0, -17.2, 8.2, 1.05)]
    for j, (x, y1, z1, r) in enumerate(deck):
        a, b = B(x, BEAM_Y + 1.7, BEAM_Z + BEAM_R + 0.75), B(x + 0.25 * j, y1, z1)
        ops += log_ops(a, b, r, seed + 5 + j, 0.12)
        d = _n(b - a)
        for i in range(4):  # splintered end
            an = 2 * math.pi * i / 4 + j
            o = np.array([math.cos(an), 0, math.sin(an)]) * r * 0.5
            ops.append(("add", Cone(b + o, b + o + d * (1.3 + 0.7 * ((i * 7 + j) % 3)), config.r_haft(0.5), _tip(0.2)), 0.1))
    # a trestle post in the river under the longest log: it carries the log, so nothing hangs free
    ops += log_ops(B(1.6, -18.6, -0.5), B(1.6, -18.3, 5.6), 1.0, seed + 11, 0.2)
    ops += log_ops(B(-6.4, -18.2, -0.5), B(-6.0, -18.4, 3.0), 1.1, seed + 12, 0.2)  # stump of its neighbour
    for i in range(3):
        an = 2.1 * i
        q = B(-6.0 + 0.5 * math.cos(an), -18.4 + 0.5 * math.sin(an), 3.4)
        ops.append(("add", Cone(q, q + np.array([0, 0, 1.2 + 0.5 * i]), config.r_haft(0.5), _tip(0.2)), 0.1))
    return ops


def river_ops(H, R_top, seed):
    """Water sheet with wave ridges, stony banks and tongues of flame."""
    n = Noise3(1.6, seed)

    def water(X, Y, Z):
        X, Y = np.broadcast_arrays(X, Y)
        v = Y - river_y(X)
        wav = 0.2 * np.sin(1.9 * v + 0.9 * np.sin(0.45 * X) + 1.2 * n(X, Y, np.zeros_like(X)))
        return np.maximum((Z - (H + 0.7 + wav)) * 0.85, np.abs(v) - 4.3)
    ops = [("add", Func(water, (-R_top, RIVER_Y - 6, H - 0.7), (R_top, RIVER_Y + 12, H + 1.2)), 0.1)]
    rng = np.random.default_rng(seed)
    rough = Noise3(0.8, seed + 1)
    for side in (-1, 1):
        for x in np.arange(-22.0, 22.1, 1.7):
            q = np.array([x + rng.uniform(-0.3, 0.3), river_y(x) + side * (4.5 + rng.uniform(-0.2, 0.3)), H + 0.35])
            if np.hypot(q[0], q[1]) < R_top - 0.8:
                rad = (rng.uniform(1.0, 1.5), rng.uniform(0.8, 1.1), rng.uniform(0.65, 1.05))
                ops.append(("add", Displace(Ellipsoid(q, rad, rot_matrix(0, 0, rng.uniform(-40, 40))),
                                            lambda X, Y, Z: 0.12 * rough(X, Y, Z), 0.15), 0.3))
    for x, dy, L, lean in ((-15.2, 0.4, 5.0, 1), (-13.4, -1.0, 3.4, -1), (-10.8, -2.4, 4.0, 1), (-3.6, -1.2, 3.6, -1),
                           (6.6, -2.6, 4.2, 1), (9.4, -1.6, 5.4, -1), (12.4, -0.2, 3.8, 1), (14.8, 0.8, 4.8, -1),
                           (6.8, 0.6, 3.0, -1)):
        p0 = np.array([x, river_y(x) + dy, H + 0.4])
        p1 = p0 + np.array([lean * 1.5, 0.2, L * 0.6])
        p2 = p0 + np.array([-lean * 0.5, -0.1, L])
        ops += bezier_tube_ops(p0, p1, p2, 1.0, _tip(0.16), n=12, k=0.12)
        q2 = p0 + np.array([-lean * 1.7, 0.1, L * 0.5])  # a smaller tongue beside it
        ops += bezier_tube_ops(p0, p0 + np.array([-lean * 0.4, 0, L * 0.3]), q2, 0.8, _tip(0.16), n=8, k=0.2)
    return ops


def gear_ops(H, seed):
    """The last hero's shield, helmet and sword."""
    G = lambda x, y, z: np.array([x, y, H + z])  # noqa: E731
    rough = Noise3(1.2, seed)
    ops = [("add", Displace(Ellipsoid(G(16.2, 3.6, 0.6), (3.0, 2.6, 2.6)), lambda X, Y, Z: 0.3 * rough(X, Y, Z), 0.35), 0.0)]
    # kite shield, its broad end up on the rock
    top, foot = G(15.2, 1.4, 3.7), G(12.6, -4.4, 0.7)
    ax = _n(foot - top)
    side = _n(np.cross(ax, (0, 0, 1)))
    nrm = _n(np.cross(side, ax))
    nrm = nrm if nrm[2] > 0 else -nrm
    ops.append(("add", FlatCone(top, foot, 2.7, 0.7, 1.1, side, rr=0.3), 0.1))
    inner = config.fdm_pick(0.5, 0.75)
    ops.append(("sub", FlatCone(top + nrm * 0.72, foot + nrm * 0.72 - ax * 0.5, 2.7 - inner, 0.45, 0.8, side, rr=0.1), 0.05))
    c = top + ax * 0.6 + nrm * 0.35
    ops.append(("add", Ellipsoid(c, (0.95, 0.95, 0.95)), 0.1))
    for d in (side, ax):  # iron straps crossing at the boss
        ops.append(("add", Cone(c - d * 1.9 - nrm * 0.1, c + d * 1.9 - nrm * 0.1, config.r_feature(0.32)), 0.05))
    # pointed helmet
    hc, hR = G(18.4, -3.6, 1.2), rot_matrix(-14, 16, 20)
    P = lambda q: hc + hR @ np.array(q, float)  # noqa: E731
    ops += [("add", Ellipsoid(P((0, 0, 0)), (1.75, 1.9, 1.9), hR), 0.05),
            ("add", Cone(P((0, 0, 1.0)), P((0, 0, 2.9)), 1.2, 0.42), 0.5),
            ("add", Cone(P((0, 0, 2.6)), P((0, 0, 3.9)), config.r_haft(0.45), _tip(0.22)), 0.1),
            ("add", Sphere(P((0, 0, 3.0)), 0.55), 0.05),
            ("add", Torus(P((0, 0, -0.3)), hR @ np.array([0, 0, 1.0]), 1.75, 0.34), 0.05),
            ("add", Cone(P((0, -1.85, 0.2)), P((0, -2.0, -1.5)), config.r_feature(0.36)), 0.05)]
    # sword driven into the ground
    s0, sd = G(20.6, 0.6, -0.4), _n((-0.16, -0.1, 1.0))
    sw = _n(np.cross(sd, (0.3, 1.0, 0)))
    ops += [("add", FlatCone(s0, s0 + sd * 6.4, 0.6, 0.75, config.fdm_pick(0.75, 1.1), sw, rr=0.25), 0.1),
            ("add", Cone(s0 + sd * 6.6 - sw * 1.6, s0 + sd * 6.6 + sw * 1.6, config.r_haft(0.45)), 0.1),
            ("add", Cone(s0 + sd * 6.6, s0 + sd * 8.9, config.r_haft(0.45)), 0.1),
            ("add", Sphere(s0 + sd * 9.2, 0.72), 0.1)]
    return ops


# ------------------------------------------------------------------ model
def build(seed=2171):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.162, 0.17))
    t_fin = config.fdm_pick(0.7, 1.1)
    grow = config.fdm_pick(0.0, 0.12)
    Z = lambda x, y, z: (x, y, H + z)  # noqa: E731
    # ---- heads
    hb, det, infos = [], [], []
    for c, pitch, yaw, jaw in HEADS:
        b, d, info = yd.head_ops(Z(*c), rot_matrix(0, 0, yaw) @ rot_matrix(pitch, 0, 0), jaw_open=jaw)
        hb.append(b)
        det += d
        infos.append(info)

    def nape(i, back, up=-0.4):
        c, pitch, yaw, _ = HEADS[i]
        return np.array(Z(*c)) + rot_matrix(0, 0, yaw) @ rot_matrix(pitch, 0, 0) @ np.array([0, back, up])
    # ---- central neck, trunk and tail
    P = yd.catmull([nape(0, 1.4), nape(0, 3.0, -1.6), Z(0, -3.2, 31.4), Z(0, -2.9, 27.2), Z(0, -2.9, 23.4), Z(0, -1.7, 19.6),
                    Z(0, 0.8, 15.6), Z(0, 3.6, 11.8), Z(0, 6.8, 8.4), Z(-0.4, 10.4, 5.0), Z(-3.0, 14.2, 2.7),
                    Z(-8.0, 16.4, 1.7), Z(-13.4, 14.2, 1.5), Z(-16.8, 9.2, 1.7), Z(-17.4, 4.0, 2.6), Z(-16.2, 0.2, 3.8)], 8)
    s, T = yd.arclen(P), _tangents(P)
    r = np.interp(s, [0, 3, 8, 13, 17, 21, 26, 30, 35, 44, 58, s[-1]],
                  [1.75, 1.85, 2.05, 2.6, 3.9, 4.2, 3.7, 3.0, 2.3, 1.6, 0.95, 0.55])
    r = np.maximum(r + grow, config.r_haft(0.5))
    dors = yd.dorsal_dirs(P, T)
    chains = [(P, r, s, T, dors)]
    # ---- side necks
    for i, sx in ((1, -1), (2, 1)):
        hx, hy, hz = HEADS[i][0]
        pts = [nape(i, 1.4), nape(i, 3.2, -1.2), Z(hx * 0.8, hy + 6.4, hz - 2.6), Z(sx * 5.6, -2.0, 23.6 + 0.2 * (hz - 27)),
               Z(sx * 2.8, -2.2, 20.4)]
        Pn = yd.catmull(pts, 8)
        sn, Tn = yd.arclen(Pn), _tangents(Pn)
        rn = np.interp(sn / sn[-1], [0, 0.3, 0.7, 1.0], [1.7, 1.75, 2.15, 2.9]) + grow
        chains.append((Pn, rn, sn, Tn, _dors(Pn, Tn, HEADS[i][2])))
    ops = [("add", tb, 0.1) for tb in tube_chunks(P, r, 20, exact=True)]
    ops += [("add", Ellipsoid(Z(0, -2.2, 19.6), (5.2, 3.9, 4.4), rot_matrix(22, 0, 0)), 1.5),  # broad chest
            ("add", Ellipsoid(Z(0, 0.6, 15.4), (4.3, 3.8, 4.1), rot_matrix(32, 0, 0)), 1.5),  # belly
            ("add", Ellipsoid(Z(0, 3.8, 11.4), (3.8, 3.5, 3.3), rot_matrix(40, 0, 0)), 1.2)]  # hips
    for Pn, rn, *_ in chains[1:]:
        ops.append(("add", Tube(Pn, list(rn), exact=True), 1.1))
    for b in hb:
        ops += [(b[0][0], b[0][1], 0.7)] + b[1:]
    for b, d in (yd.hind_leg(-1, H), yd.hind_leg(1, H), grip_arm(H), raised_arm(H)):
        ops += b
        det += d
    for c in chains:
        det += yd.dorsal_spines(*c, t_fin)
    det += yd.tail_spade(P, T, t_fin)
    for sx in (-1, 1):
        wb, wm = wing(sx, H)
        det += wb + wm
    # ---- the figure's field
    los, his = zip(*[p.bbox() for op, p, _k in ops + det if op == "add"])
    lo, hi = np.min(los, 0) - 1.0, np.max(his, 0) + 1.0
    lo[2] = max(lo[2], H - 1.0)
    f = Field(lo, hi, h)
    f.apply_ops(ops)
    quiet = [(info["mouth0"], info["mouth1"], 0.9) for info in infos]
    # the belly plates and scale flow follow whichever neck is nearest
    yd.scale_pass(f, *(np.concatenate([c[k] for c in chains]) for k in range(5)), quiet, seed=seed)
    for op, p, k in det:
        f.apply(p, op, k)
    for info in infos:
        yd.eye_details(f, info)
        for hn in info["horns"]:  # a core through each horn: the kit's ring grooves cut right across a tilted one
            for op, p, k in bezier_tube_ops(*hn, 0.68, config.fdm_pick(0.2, 0.5), n=14, k=0.05):
                f.apply(p, op, k)
    f.d -= config.fdm_pick(0.035, 0.02)  # a hair of growth for the tooth, claw and spine tips
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    top = f.surface_point(infos[0]["top"], (0, 0, 1), t_max=4.0)
    HEAD_TOP = float(top[2] - H) if top is not None else None
    fig = f.to_manifold()
    # ---- scenery
    sops = river_ops(H, R_top, seed) + bridge_ops(H, seed) + gear_ops(H, seed)
    los, his = zip(*[p.bbox() for op, p, _k in sops if op == "add"])
    g = Field(np.maximum(np.min(los, 0) - 0.6, (-R_top - 0.5, -R_top - 0.5, H - 1.0)), np.max(his, 0) + 0.6, config.vox(0.15))
    g.apply_ops(sops)
    X, Y, Zg = g.grid()
    g.d = np.maximum(g.d, (H - 0.6) - np.broadcast_to(Zg, g.d.shape))
    g.d = np.maximum(g.d, np.broadcast_to(np.hypot(X, Y), g.d.shape) - (R_top - 0.2)).astype(np.float32)
    g.d[g.d == 0] = 1e-4
    base, _ = textured_base(D, "rocky", seed=seed)
    out = base + g.to_manifold() + fig
    parts = out.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), [(round(p.volume(), 2), np.round(p.bounding_box(), 1)) for p in parts if p.volume() < 100])
        out = max(parts, key=lambda q: q.volume())
    return out


def measure_height(m):
    """Crown of the middle skull above the base top (horns, crest and wings excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/zmey.py",
#  "items": [
#   {"id": "detail:zmey", "name": "Zmey Gorynych", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 38.0, "preview": "dnd-minis/previews/detail/zmey.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["scale"],
#     "creature_type": ["dragon"],
#     "environment": ["forest", "hills", "mountain"],
#     "features": ["burning river", "claws", "horns", "log bridge", "open mouth", "scales", "spines", "tail", "three heads", "wings"],
#     "gear": ["helmet", "shield", "sword"],
#     "origin": ["slavic"],
#     "pose": ["rearing over a broken bridge, one claw raised, three heads fanned out"],
#     "race": ["zmey"],
#     "role": ["three-headed dragon"],
#     "weapons": ["bites", "claws", "fire breath"]}}
#  ]}
# ///
