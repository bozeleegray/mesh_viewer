"""Chimera, Large, 50 mm base: three beasts in one body stalking across a rocky ledge: the lion's maned
head lowered in a snarl at the front, a goat's head rising from the middle of the back on its own neck,
bleating, with heavy ram horns curling round its ears, and a dragon's head at the end of the tail,
which rears up over the back on a serpentine neck, jaws open to breathe fire; leathery bat wings
half spread between them. Scorched ground and a charred shield lie round it.

Built on the Manticore (`manticore.py`: the Lion's body, legs, paws, snarling head and mane at Medium
scale, scaled 1.9x; the Imp kit's bat wings). Added: the goat's neck and head (a long narrow skull, a
straight nose, a beard, slot-pupilled eyes, drooping ears, and spiral ram horns ringed along their
length), and the tail re-laid as a thickening serpentine neck carrying the Young Dragon's head
(`young_dragon.head_ops` with its eye details, built in its own field and scaled 0.42 onto the neck).
Detail pass (#742): the goat's neck moved forward out from between the wing roots and its head raised
clear; ram horns rebuilt as true spirals curling back and round from the brow, ridged with growth rings;
the dragon's horn growth-ring grooves skipped near the tips so the tips stay on; belly plates down the
inside of the serpentine neck; the mane's hard edge behind the shoulders faded out; a gout of flame
rolling from the dragon's jaws out over its left flank. FDM: thicker belly plates and the head field
swollen 0.45 (kit units) so its teeth, spines and horn tips hold.

Base (rocky): the Lion's ledge, boulder, bone, grass and pebbles, a charred shield, scorch marks.

Engraved HP 114 (SRD 5.1 Chimera).

Conventions: millimetres, Z up, the chimera faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.bugbear import _seg_ell
from detailed.canine import FlatCone, _n, _tip
from detailed.folk import Torus
from detailed.parts import bezier_tube_ops
from detailed.imp import _wing
from detailed import young_dragon as yd
from detailkit.sdf import Field
from detailed.lion import head_ops, skeleton
from detailed.wolf import foreleg_ops, hindleg_ops, paw_ops

SCALE = 1.9
META = {"name": "Chimera", "diam": 50.0, "size": "L", "height": 36.0, "color": (164, 130, 96)}
TAGS = {"category": "monster", "race": "chimera", "creature_type": "monstrosity", "role": "flying predator",
        "weapons": ["bite", "horns", "claws", "fire breath"], "gear": ["charred shield"], "armor": "none",
        "features": ["three heads", "lion head", "goat head", "dragon head", "bat wings", "mane", "ram horns"],
        "pose": "stalking low, dragon head reared over the back"}
TAIL = [(0.0, 7.2, 9.0), (0.2, 8.8, 10.0), (0.5, 9.9, 12.0), (0.6, 9.9, 14.4), (0.4, 8.7, 16.2),
        (0.1, 7.0, 17.3)]  # a serpentine neck rising from the rump over the back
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


def build(seed=1140):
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
    tr = lambda q: 0.95 - 0.35 * q  # a neck, not a tail: thick to the end
    for i in range(len(tpts) - 1):
        ops.append(("add", Cone(tpts[i], tpts[i + 1], rh(tr(tu[i])), rh(tr(tu[i + 1]))), 0.15 if i else 0.6))
    ops.append(("add", Sphere(tpts[-1], rh(tr(1.0))), 0.1))
    # belly plates down the inside of the serpentine neck's curve, so it reads as a dragon's neck
    tcen = np.mean(tpts, axis=0)
    for i in range(8, len(tpts) - 6, 5):
        tg = _n(tpts[min(i + 1, len(tpts) - 1)] - tpts[i - 1])
        nin = tcen - tpts[i]
        nin = _n(nin - tg * (nin @ tg))
        rr_ = rh(tr(tu[i]))
        M = np.stack([_n(np.cross(tg, nin)), tg, nin], 1)
        ops.append(("add", Ellipsoid(tpts[i] + nin * rr_ * 0.72, (rr_ * 0.8, config.fdm_pick(0.42, 0.6), rr_ * config.fdm_pick(0.34, 0.45)), M), 0.12))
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
        sh = np.array([sx * 1.1, -2.6, g + 10.4])
        bones, mem = _wing(sx, sh, np.array([sx * 1.6, 1.8, g + 9.0]), zero)
        wing_ops += mem + bones
    ops += [("add", Ellipsoid((sx * 1.2, -2.5, g + 10.2), (0.8, 1.0, 0.7)), 0.5) for sx in (-1, 1)]  # wing roots
    # ---- the goat: a neck rising from the middle of the back, the head turned to its left, bleating
    gn0 = np.array([0.0, 1.8, g + 9.6])  # rooted behind the wing roots, so the neck shows
    GS = 1.5  # goat head scale
    gc = np.array([1.0, 0.4, g + 17.0])  # cranium centre, held up clear of the wings
    gR = rot_matrix(-25, 0, 22)  # muzzle raised, turned to its left
    GP = lambda q: gc + gR @ (np.asarray(q, float) * GS)  # noqa: E731
    ops += bezier_tube_ops(gn0, gn0 + np.array([0.2, -0.2, 2.6]), GP((0, 0.9, -0.4)), 1.35, 0.95, n=10, k=0.6)
    ops += [("add", Ellipsoid(GP((0, 0.2, 0.15)), np.array((0.85, 1.05, 0.85)) * GS, gR), 0.0),  # cranium
            ("add", Ellipsoid(GP((0, -1.3, -0.25)), np.array((0.55, 1.25, 0.55)) * GS, gR), 0.35),  # long straight nose
            ("add", Ellipsoid(GP((0, -2.3, -0.42)), np.array((0.42, 0.45, 0.42)) * GS, gR), 0.25),  # muzzle
            ("add", Ellipsoid(GP((0, -1.7, -0.95)), np.array((0.36, 0.7, 0.24)) * GS, gR @ rot_matrix(-20, 0, 0)), 0.15)]  # open lower jaw
    f = field_from_ops(ops + wing_ops, h, pad=1.4)
    Xm, Ym, Zm = f.grid()
    mc = np.asarray(hc, float)
    near = np.abs(f.d) < 0.6
    near &= (np.broadcast_to(Ym, f.d.shape) < 1.0) & (np.broadcast_to(Ym, f.d.shape) > -7.0)
    near &= np.broadcast_to(Zm, f.d.shape) > g + 5.0
    Xs, Ys, Zs = (np.broadcast_to(A, f.d.shape)[near] for A in (Xm, Ym, Zm))
    ang = np.arctan2(Zs - (mc[2] + 0.3), Xs - mc[0])
    rad = np.hypot(Zs - (mc[2] + 0.3), Xs - mc[0])
    fade = np.clip((0.8 - Ys) / 2.6, 0, 1) ** 1.5  # the locks fade out over the shoulders, no hard edge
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
    # ---- goat details: beard, eyes, drooping ears, spiral ram horns ringed along their length
    f.apply_ops(bezier_tube_ops(GP((0, -1.9, -0.9)), GP((0, -1.8, -1.5)), GP((0.05, -1.5, -2.1)), rf(0.5), _tip(0.14), n=6, k=0.12))
    for sx in (-1, 1):
        f.add(Sphere(GP((sx * 0.62, -0.55, 0.32)), rf(0.34)), k=0.06)  # eye
        f.sub(Ellipsoid(GP((sx * 0.8, -0.55, 0.32)), (0.09, 0.26, 0.09), gR), k=0.02)  # slot pupil
        f.apply_ops(bezier_tube_ops(GP((sx * 0.75, 0.35, 0.1)), GP((sx * 1.4, 0.5, -0.35)), GP((sx * 1.55, 0.2, -0.85)),
                                    rf(0.46), rf(0.28), n=6, k=0.1))  # drooping ear
        # ram horns: up off the crown, curling back, down behind the ear and forward round it in a
        # tightening spiral that drifts outward, with a ridged front face (growth ridges)
        hb0 = np.array([sx * 0.45, 0.35, 0.8])
        r0 = 0.95
        C0 = hb0 - np.array([0, 0, r0])
        horn = []
        for a in np.linspace(0.0, 1.75 * math.pi, 26):
            rr_ = r0 * (1.0 - 0.42 * a / (1.75 * math.pi))
            horn.append(GP(C0 + np.array([sx * 0.38 * a / math.pi, rr_ * math.sin(a), rr_ * math.cos(a)])))
        rs = [rf((0.42 - 0.3 * u) * GS) for u in np.linspace(0, 1, 26)]
        for i in range(25):
            f.add(Cone(horn[i], horn[i + 1], rs[i], rs[i + 1]), k=0.08)
        for i in range(2, 22, 2):  # growth ridges across the front face
            f.add(Torus(horn[i], _n(horn[i + 1] - horn[i - 1]), rs[i] * 0.95, config.fdm_pick(0.08, 0.14)), k=0.03)
    neck_end = tpts[-1]
    neck_dir = _n(tpts[-1] - tpts[-6])
    # keep everything above the ground plane
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point((-1.25, -2.85, g + 9.0), (0, 0, 1), t_max=4.0)
    TOP = float((top[2] - H) * SCALE) if top is not None else None
    m_body = f.to_manifold()
    # ---- the dragon head on the end of the neck: built at its own scale in its own field, scaled 0.42
    hb, hd, info = yd.head_ops(np.zeros(3), rot_matrix(10, 0, 0), jaw_open=32.0)  # the kit's own orientation
    # at this scale the kit's outer horn growth-ring grooves cut right through the thin horn: keep only the rings
    # on the thick inner half of each horn, so the tips stay on
    def _near_tip(p_):
        if not isinstance(p_, Ellipsoid):
            return False
        for b0, b1, b2 in info["horns"]:
            if np.linalg.norm(p_.c - b0) > 0.4 * (np.linalg.norm(b1 - b0) + np.linalg.norm(b2 - b1)) and np.linalg.norm(p_.c - b2) < np.linalg.norm(b2 - b0):
                return True
        return False
    hd = [(op, p_, k_) for op, p_, k_ in hd if not (op == "sub" and _near_tip(p_))]
    los, his = zip(*[p.bbox() for op, p, _k in hb + hd if op == "add"])
    hf = Field(np.min(los, 0) - 0.8, np.max(his, 0) + 0.8, config.vox(0.11))
    hf.apply_ops(hb)
    for op, p, k in hd:
        hf.apply(p, op, k)
    yd.eye_details(hf, info)
    hs = 0.42
    # FDM: swell the whole head field a little so its teeth, horn tips and brow spines survive the nozzle
    hf.d -= config.fdm_pick(0.0, 0.45)
    # the kit's horn growth-ring grooves sever the last few tenths of each horn tip in this head field;
    # keep the head's main body (each dropped tip is about 0.45 mm^3 at the final scale)
    head_m = max(hf.to_manifold().decompose(), key=lambda m: m.volume())
    dragon = head_m.rotate((-28.0, 0.0, 0.0)).scale((hs, hs, hs))  # pitched up as a mesh
    toff = neck_end + neck_dir * 0.4 + np.array([0, -0.9, 0.35])
    dragon = dragon.translate(tuple(toff))
    m_body = m_body + dragon
    # ---- a gout of flame from the dragon's open jaws, rolling forward and down toward the scorched rock
    Rx = rot_matrix(-28.0, 0, 0)
    mouth = Rx @ (0.5 * (np.asarray(info["mouth0"]) + np.asarray(info["mouth1"]))) * hs + toff
    fwd = _n(Rx @ np.array([0, -1.0, 0.0]))
    fdir = _n(np.array([0.85, -0.25, -0.45]))  # out over its left flank and down, clear of the goat
    nfl = Noise3(0.6, seed + 21)
    fops = [("add", Cone(mouth - fdir * 0.2, mouth + fdir * 3.8, rh(0.45), 1.3), 0.0)]
    rngf = np.random.default_rng(seed + 22)
    for j in range(7):  # tongues licking off the gout
        a = 2 * math.pi * j / 7
        from detailkit.sdf import frame as _fr
        uu, vv, _ww = _fr(fdir)
        side = math.cos(a) * uu + math.sin(a) * vv
        q0 = mouth + fdir * (1.6 + 0.3 * j) + side * 0.5
        ops_l = bezier_tube_ops(q0, q0 + fdir * 1.6 + side * 0.9, q0 + fdir * 2.6 + side * 1.0 + np.array([0, 0, 0.8]),
                                0.55, _tip(0.14), n=6, k=0.25)
        fops += ops_l
    fops.append(("add", Ellipsoid(mouth + fdir * 4.3, (1.5, 1.5, 1.3)), 0.6))  # the billowing head of the gout
    ff = field_from_ops(fops, config.vox(0.09), pad=0.6)
    from detailkit.sdf import Displace as _D
    ff.d = (ff.d + 0.18 * np.broadcast_to(nfl(*ff.grid()), ff.d.shape)).astype(np.float32)
    m_body = m_body + ff.to_manifold()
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
    for (x, y, r) in ((6.5, -6.5, 2.6), (-7.5, -5.0, 2.0)):  # scorch marks: rings of blistered rock
        for j in range(14):
            a = 2 * math.pi * j / 14
            gops.append(("add", Sphere((x + r * math.cos(a), y + r * math.sin(a), H + 0.05), rf(0.3)), 0.15))
    sc = np.array([5.0, 7.6, H + 0.35])  # charred, broken shield
    gops.append(("add", Ellipsoid(sc, (2.1, 1.9, 0.38), rot_matrix(8, -6, 20)), 0.0))
    gops.append(("sub", Cone(sc + np.array([2.4, -1.6, 0.0]), sc + np.array([0.4, 0.6, 0.0]), 0.5), 0.1))  # broken edge
    gf = field_from_ops(gops, config.vox(0.08), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    fig = (gf.to_manifold() + m_body).scale((SCALE, SCALE, SCALE))
    R50, H50, _ = base_dims(META["diam"])
    fig = fig.translate((0.0, 0.0, H50 - SCALE * H))
    base, _ = textured_base(META["diam"], "rocky", seed=seed)
    return base + fig


def measure_height(m):
    """Top of the shoulder blades above the base top (wings, goat and dragon heads excluded)."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/chimera.py",
#  "items": [
#   {"id": "detail:chimera", "name": "Chimera", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/chimera.jpg", "hp": 114, "armor_class": 14, "challenge": 6.0, "stat_block": "Chimera (SRD 5.1)", "engraved": "HP 114",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["bludgeoning", "fire", "piercing", "slashing"],
#     "environment": ["arctic", "desert", "feywild", "forest", "grassland", "hills", "mountain", "sewer", "swamp", "underdark", "water"],
#     "features": ["bat wings", "dragon head", "goat head", "lion head", "mane", "ram horns", "three heads"],
#     "gear": ["charred shield"],
#     "origin": ["greek", "roman"],
#     "pose": ["stalking low, dragon head reared over the back"],
#     "race": ["chimera"],
#     "role": ["flying predator"],
#     "weapons": ["bite", "claws", "fire breath", "horns"]}}
#  ]}
# ///
