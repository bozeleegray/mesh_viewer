"""Manticore, Large, 50 mm base: a lion-bodied monster with great bat wings half spread and a long tail
arched high over its back, the tail ending in a club bristling with iron-hard spikes, cocked to fling
a volley; it stalks low across a rocky ledge, maned head lowered, jaws open in a snarl, left forepaw
lifted mid-step. Spent spikes stand in the ground around it, one through a broken shield.

Built on the Lion (`lion.py`, itself on the Panther's body at Medium scale, scaled 1.9x onto a 50 mm
base): body, legs, paws, snarling feline head and layered mane are the Lion's. Added: two leathery bat
wings on the Imp kit (`imp._wing`: humerus, bowed forearm, clawed thumb, four finger bones, scalloped
hemmed membranes with tension ridges) rooted over the shoulder blades, and a tail that rises from the
rump in a high arc over the back, thickening to a club set with a crown of long spikes and a ring of
shorter ones.

Base (rocky): the Lion's ledge with a boulder; spent tail spikes driven into the rock, a broken
shield pinned by one of them, grass tufts and pebbles.

Engraved HP 68 (SRD 5.1 Manticore).

Conventions: millimetres, Z up, the manticore faces -Y, x > 0 is its left side.

Detail pass: the mane's lock ridges fade out over the shoulders (the Lion's mask stopped them at a hard
vertical edge); the tail thick at the root and tapering hard before the club; the wing roots moved
behind the shoulder blades, clear of the mane; the spent spikes flare to a broken, barbed butt (they
read as stakes). The face is kept a lion's.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.bugbear import _seg_ell
from detailed.canine import FlatCone, _n, _tip
from detailed.parts import bezier_tube_ops
from detailed.imp import _wing
from detailed.lion import head_ops, skeleton
from detailed.wolf import foreleg_ops, hindleg_ops, paw_ops

SCALE = 1.9
META = {"name": "Manticore", "diam": 50.0, "size": "L", "height": 34.0, "color": (172, 132, 92)}
TAGS = {"category": "monster", "race": "manticore", "creature_type": "monstrosity", "role": "flying predator",
        "weapons": ["bite", "claws", "tail spikes"], "gear": ["broken shield", "spent spikes"], "armor": "none",
        "features": ["bat wings", "mane", "spiked tail", "snarl", "fangs"], "pose": "stalking low, tail cocked over its back"}
TAIL = [(0.0, 7.2, 9.0), (0.1, 8.8, 10.2), (0.3, 9.8, 12.6), (0.4, 9.4, 15.0), (0.3, 7.6, 16.8), (0.2, 5.4, 17.4),
        (0.1, 3.6, 16.9)]  # rising from the rump in a high arc over the back
TOP = None


def catmull(ctrl, n=200):
    P = np.asarray(ctrl, float)
    C = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    pts = []
    for i in range(1, len(C) - 2):
        p0, p1, p2, p3 = C[i - 1], C[i], C[i + 1], C[i + 2]
        for t in np.linspace(0, 1, 30, endpoint=False):
            t2, t3 = t * t, t * t * t
            pts.append(0.5 * (2 * p1 + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2 + (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    pts.append(P[-1])
    pts = np.asarray(pts)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))])
    si = np.linspace(0, s[-1], n)
    return np.stack([np.interp(si, s, pts[:, k]) for k in range(3)], 1), si / s[-1]


def build(seed=1468):
    global TOP
    D = 25.0
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.08, 0.09))
    rh, rf = config.r_haft, config.r_feature
    g = H + 0.15
    S = skeleton(g)
    ops, det = [], []
    # ---- torso: deep chest, heavy shoulders, straight back, slim loin, rounded haunches
    ops += [("add", Ellipsoid((0, -1.0, g + 8.5), (2.25, 3.6, 2.4), rot_matrix(-3, 0, 0)), 0.0),  # ribcage
            ("add", Ellipsoid((0, -3.6, g + 7.8), (1.9, 1.7, 2.2)), 0.9),  # deep chest
            ("add", Ellipsoid((0, -4.5, g + 8.4), (1.4, 1.1, 1.5)), 0.6),  # point of the chest
            ("add", Ellipsoid((0, 2.6, g + 8.9), (1.75, 2.6, 1.75)), 0.9),  # slim loin
            ("add", Ellipsoid((0, 5.6, g + 9.0), (2.0, 2.0, 1.9), rot_matrix(-8, 0, 0)), 0.9)]  # rump
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 1.4, -3.0, g + 9.4), (0.8, 1.5, 1.8), rot_matrix(-30, sx * 10, 0)), 1.0))  # shoulder blade
        ops.append(("add", Ellipsoid((sx * 1.15, -2.9, g + 10.3), (0.55, 1.1, 0.4), rot_matrix(-20, 0, 0)), 0.9))  # blade tip, standing up in the stalk
        ops.append(("add", Ellipsoid((sx * 1.75, -3.3, g + 7.2), (0.9, 1.3, 1.7), rot_matrix(20, 0, 0)), 0.6))  # deltoid / triceps mass
        ops.append(("add", Ellipsoid((sx * 1.45, 5.2, g + 7.2), (1.15, 2.4, 2.4), rot_matrix(22, 0, 0)), 0.8))  # haunch
    # ---- neck, carried low and forward
    ops.append(("add", Cone((0, -3.8, g + 9.2), (0.25, -6.3, g + 8.4), 1.75, 1.35), 0.8))
    ops.append(("add", Ellipsoid((0.1, -5.0, g + 8.7), (1.6, 1.6, 1.5)), 0.7))
    # ---- legs
    for key in ("rf", "lf"):
        J = S[key]
        ops += foreleg_ops(J)
        sh, el, wr = (np.asarray(p, float) for p in J[:3])
        fwd = _n(np.cross((1, 0, 0), _n(wr - el)))
        if fwd[1] > 0:
            fwd = -fwd
        ops.append(("add", _seg_ell(el, wr, 0.3, (1.0, 1.05, 1.5), off=fwd * 0.15, up=fwd), 0.4))  # big cat forearm
        ops.append(("add", Cone(el, wr, 0.95, 0.72), 0.35))  # heavy wrist and lower forearm
    for key in ("lh", "rh"):
        ops += hindleg_ops(S[key])
        hp, st = np.asarray(S[key][0], float), np.asarray(S[key][1], float)
        ops.append(("add", _seg_ell(hp, st, 0.55, (1.15, 1.3, 1.8)), 0.6))  # thick thigh
    paws = [("rf", (0, -1, 0), (0, 0, 1), True, -1, False, 1.2), ("lh", (0, -1, 0), (0, 0, 1), False, 1, False, 1.1),
            ("rh", (0, -1, 0), (0, 0, 1), False, -1, False, 1.1),
            ("lf", (0, 0.34, -0.94), (0, -0.94, -0.34), True, 1, True, 1.15)]
    for key, f_, u_, front, side, pads, sc in paws:
        foot = np.array(S[key][-1], float)
        c = foot + np.array([0, 0.45, -0.35]) if key == "lf" else np.array([foot[0], foot[1] - 0.2, g - 0.1])
        b, d = paw_ops(c, f_, u_, s=sc, front=front, side=side, pads=pads)
        ops += b
        det += d
    # ---- tail: long and thick, nearly even to a rounded tip
    tpts, tu = catmull([(x, y, g + z) for x, y, z in TAIL])
    tr = lambda q: 1.0 * (1.0 - q) ** 1.3 + 0.24 + 0.5 * max(0.0, q - 0.84) / 0.16  # thick at the root, tapering hard, then swelling to the club
    for i in range(len(tpts) - 1):
        ops.append(("add", Cone(tpts[i], tpts[i + 1], rh(tr(tu[i])), rh(tr(tu[i + 1]))), 0.15 if i else 0.6))
    ops.append(("add", Sphere(tpts[-1], rh(tr(1.0))), 0.1))
    # ---- head
    hc, hR = S["head_c"], S["head_R"]
    hb, hd, he, info = head_ops(hc, hR)
    ops += hb
    # ---- mane: layered masses round the head and over the shoulders, hanging under the chest
    P = lambda q: hc + hR @ np.asarray(q, float)  # noqa: E731
    ops += [("add", Ellipsoid(P((0, 1.4, 0.1)), (2.9, 2.6, 2.7), hR), 0.8),
            ("add", Ellipsoid(P((0, 2.6, -0.5)), (2.6, 2.4, 2.4), hR), 0.8),
            ("add", Ellipsoid((0, -4.0, g + 8.3), (2.4, 2.4, 2.5)), 0.8),
            ("add", Ellipsoid((0, -3.2, g + 6.2), (1.5, 2.6, 1.2)), 0.7)]  # chest fringe
    # ---- bat wings rooted over the shoulder blades, half spread and raised
    zero = lambda X, Y, Z: 0.0 * X  # noqa: E731
    wing_ops = []
    for sx in (-1, 1):
        sh = np.array([sx * 1.2, -1.0, g + 10.2])  # rooted behind the shoulder blades, clear of the mane
        bones, mem = _wing(sx, sh, np.array([sx * 1.6, 1.8, g + 9.0]), zero)
        wing_ops += mem + bones
    ops += [("add", Ellipsoid((sx * 1.25, -1.0, g + 10.0), (0.85, 1.1, 0.75)), 0.5) for sx in (-1, 1)]  # wing roots
    f = field_from_ops(ops + wing_ops, h, pad=1.4)
    Xm, Ym, Zm = f.grid()
    mc = np.asarray(hc, float)
    near = np.abs(f.d) < 0.6
    near &= (np.broadcast_to(Ym, f.d.shape) < 1.0) & (np.broadcast_to(Ym, f.d.shape) > -7.0)
    near &= np.broadcast_to(Zm, f.d.shape) > g + 5.0
    Xs, Ys, Zs = (np.broadcast_to(A, f.d.shape)[near] for A in (Xm, Ym, Zm))
    ang = np.arctan2(Zs - (mc[2] + 0.3), Xs - mc[0])
    rad = np.hypot(Zs - (mc[2] + 0.3), Xs - mc[0])
    fade = np.clip((0.8 - Ys) / 2.6, 0, 1) ** 1.5  # the locks fade out over the shoulders instead of stopping at an edge
    locks = 0.12 * np.sin(14.0 * ang + 0.8 * Ys) * np.clip(rad / 3.0, 0, 1) * fade
    f.d[near] = (f.d[near] + locks).astype(np.float32)
    # ---- coat: short and sleek, fine streaks (resin) over a faint ripple
    X, Y, Z = f.grid()
    band = np.abs(f.d) < 0.5
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Z))
    n1, n2 = Noise3(1.6, seed), Noise3(0.45, seed + 1)
    disp = config.fdm_pick(0.035, 0.05) * n1(Xb, Yb, Zb)
    if not config.FDM:
        disp = disp + 0.008 * np.sin(26.0 * (Xb * 0.55 + Zb * 0.85) + 2.5 * n2(Xb, Yb * 0.3, Zb))
    f.d[band] = (f.d[band] + disp).astype(np.float32)
    for op, p, k in det + hd + he:
        f.apply(p, op, k)
    for op, p, k in wing_ops:  # wings over the coat, so the membranes stay smooth
        f.apply(p, op, k)
    # ---- tail club: a crown of long spikes pointing on along the tail and a ring of shorter ones
    tip = tpts[-1]
    td = _n(tpts[-1] - tpts[-6])
    from detailkit.sdf import frame as _frame3
    uu, vv, _w = _frame3(td)
    f.add(Ellipsoid(tip - td * 0.3, (1.0, 1.0, 1.0)), k=0.3)
    rngs = np.random.default_rng(seed + 3)
    for ring, (back, n, ln, tilt) in enumerate(((0.0, 6, 2.0, 0.55), (-0.75, 8, 1.3, 1.1))):
        for j in range(n):
            a = 2 * math.pi * j / n + ring * 0.4
            d = _n(td * math.cos(tilt) + (math.cos(a) * uu + math.sin(a) * vv) * math.sin(tilt))
            q0 = tip + td * back
            f.add(Cone(q0 + d * 0.5, q0 + d * (0.8 + ln * rngs.uniform(0.85, 1.1)), rf(0.36), _tip(0.1)), k=0.1)
    f.add(Cone(tip + td * 0.6, tip + td * 2.6, rf(0.42), _tip(0.1)), k=0.1)  # the leading spike
    # keep everything above the ground plane
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point((-1.25, -2.85, g + 9.0), (0, 0, 1), t_max=4.0)
    TOP = float((top[2] - H) * SCALE) if top is not None else None
    m_body = f.to_manifold()
    # ---- rocky ledge: a slab, a gnawed bone, grass tufts, pebbles
    T = H + 0.1
    gops = [("add", Ellipsoid((-6.6, 6.2, H + 0.4), (3.0, 2.2, 1.6), rot_matrix(0, 8, 30)), 0.2),  # weathered boulder
            ("add", Ellipsoid((-8.2, 3.6, H + 0.2), (1.6, 1.3, 1.1), rot_matrix(0, -10, 60)), 0.4),
            ("add", Ellipsoid((-5.0, 8.8, H + 0.1), (1.3, 1.1, 0.8), rot_matrix(0, 0, 10)), 0.35),
            ("sub", Ellipsoid((-4.6, 4.8, H + 2.4), (2.0, 2.0, 0.9), rot_matrix(0, 30, 30)), 0.2),  # fractured face
            ("sub", Cone((-9.4, 5.0, H + 2.2), (-5.0, 8.6, H + 1.6), 0.16), 0.05)]  # crack
    bc = np.array([-6.2, -6.6, T + 0.45])  # gnawed bone
    ba = _n(np.array([1.0, -0.5, 0.0]))
    gops.append(("add", Cone(bc - ba * 1.8, bc + ba * 1.8, rh(0.36), rh(0.32)), 0.1))
    for e in (-1, 1):
        for o in (-1, 1):
            gops.append(("add", Sphere(bc + ba * e * 1.9 + np.array([-ba[1], ba[0], 0]) * o * 0.3, rh(0.42)), 0.15))
    rng = np.random.default_rng(seed)
    for cx, cy in ((7.5, -6.0), (-9.0, -1.5), (4.0, -9.4)):
        for _ in range(9):
            a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0, 0.8)
            p0 = np.array([cx + r * math.cos(a), cy + r * math.sin(a), H - 0.2])
            lean = rng.uniform(20, 45)
            ln = rng.uniform(1.1, 1.8)
            d = np.array([math.cos(a) * math.sin(math.radians(lean)), math.sin(a) * math.sin(math.radians(lean)),
                          math.cos(math.radians(lean))])
            gops += bezier_tube_ops(p0, p0 + np.array([0, 0, ln * 0.55]) + d * ln * 0.15, p0 + d * ln,
                                    rf(0.3), rf(0.2), n=4, k=0.05)
    for (x, y, r) in [(9.4, 1.0, 0.7), (-2.0, -10.2, 0.6), (2.6, 10.4, 0.55)]:
        gops.append(("add", Ellipsoid((x, y, H), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    for (x, y, ax, ay) in ((7.0, -3.4, 0.35, -0.2), (8.4, 6.0, -0.2, 0.3), (-9.6, -3.6, -0.3, -0.25)):
        d = _n(np.array([ax, ay, 1.0]))
        p0 = np.array([x, y, H - 0.3])
        gops.append(("add", Cone(p0, p0 + d * 2.4, rf(0.36), rf(0.3)), 0.05))  # spent spike, driven in tip-down
        gops.append(("add", Cone(p0 + d * 1.7, p0 + d * 2.55, rf(0.32), rf(0.6)), 0.08))  # flaring to its broken butt
        side = _n(np.cross(d, (0, 0, 1.0)) + np.array([1e-6, 0, 0]))
        for a in (0.0, 2.1, 4.2):  # barbs raking back off the butt
            bd = side * math.cos(a) + np.cross(d, side) * math.sin(a)
            b0 = p0 + d * 2.3 + bd * 0.4
            gops.append(("add", Cone(b0, b0 + bd * 0.45 - d * 0.65, rf(0.26), _tip(0.1)), 0.04))
    sc = np.array([5.0, 7.6, H + 0.35])  # broken shield pinned by a spike
    gops.append(("add", Ellipsoid(sc, (2.1, 1.9, 0.38), rot_matrix(8, -6, 20)), 0.0))
    gops.append(("sub", Cone(sc + np.array([2.4, -1.6, 0.0]), sc + np.array([0.4, 0.6, 0.0]), 0.5), 0.1))  # broken edge
    gops.append(("add", Cone(sc + np.array([-0.4, 0.2, -0.5]), sc + np.array([-0.2, 0.5, 2.2]), rf(0.4), rf(0.34)), 0.1))
    gf = field_from_ops(gops, config.vox(0.08), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    fig = (gf.to_manifold() + m_body).scale((SCALE, SCALE, SCALE))
    R50, H50, _ = base_dims(META["diam"])
    fig = fig.translate((0.0, 0.0, H50 - SCALE * H))
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + fig


def measure_height(m):
    """Top of the shoulder blades above the base top (wings and tail excluded)."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/manticore.py",
#  "items": [
#   {"id": "detail:manticore", "name": "Manticore", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 34.0, "preview": "dnd-minis/previews/detail/manticore.jpg", "hp": 68, "armor_class": 14, "challenge": 3.0, "stat_block": "Manticore (SRD 5.1)", "engraved": "HP 68",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "coast", "desert", "forest", "grassland", "hills", "jungle", "mountain"],
#     "features": ["bat wings", "fangs", "mane", "snarl", "spiked tail"],
#     "gear": ["broken shield", "spent spikes"],
#     "origin": ["greek", "roman"],
#     "pose": ["stalking low, tail cocked over its back"],
#     "race": ["manticore"],
#     "role": ["flying predator"],
#     "weapons": ["bite", "claws", "tail spikes"]}}
#  ]}
# ///
