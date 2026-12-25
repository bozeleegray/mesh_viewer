"""Troll, Large, 50 mm base: a gaunt, rangy, hunched brute lunging forward, the left claw
reaching low across the ground for its prey, the right arm flung up and back for a raking swipe, head
thrust out on a long neck with the jaws open.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `head_ops`) scaled to
Large with stretched arms (`arm_mul`) and legs: narrow hips, a hollow belly with ribs showing, a hunched
upper back with a row of spine knobs, sinewy arms down to knees, knobbly elbows and knees. Warty, lumpy
hide (wart bumps scattered over the body). Hands: long-fingered, knuckled, clawed (`ghoul._hand`) scaled
up; feet: splayed three-toed clawed feet.

Head: a long drooping hooked nose, a low heavy brow, small deep-set eyes, an underslung jaw open in a
snarl with jagged fangs up and down and two lower tusks, big ragged ears sweeping back, and a lank mane
of matted hair hanging off the back of the skull and down the neck.

Base (rocky): gnawed bones and a skull, and its own severed hand, already regrowing, crawling off by
itself: a stump with nubs of new flesh.

Detail pass (#759): a cleaner lunge, with the pelvis raised and the rear leg driven back so neither knee
touches the ground; ribs as soft ridges that follow the flank, with intercostal hollows, so they read as skin
over bone; sinew on the long limbs (forearm flexor and extensor bellies with tendons to the wrist, the two
calf heads, the Achilles tendon, quadriceps bellies); warts in clusters of varied size, flattened against
the hide, some pitted, with satellite beads, over a low-noise leathery skin texture; a deeper, wider gape
with a tongue and throat, uneven fangs with long corner canines, and heavier tusks; the mane in clumps of
twisted, tangled locks; the severed hand's wound shows the two forearm bones and strings of new sinew.

Engraved HP 84 (SRD 5.1 Troll).

Conventions: millimetres, Z up, the troll faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Noise3, OpList, Sphere, field_from_ops
from detailed.canine import _n, _tip
from detailed.ghoul import _hand
from detailed.human import arm_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.parts import bezier_tube_ops, bone_ops, skull_ops

META = {"name": "Troll", "diam": 50.0, "size": "L", "height": 50.0, "color": (104, 128, 92)}
TAGS = {"category": "monster", "race": "troll", "creature_type": "giant", "role": "brute",
        "weapons": ["claws", "bite"], "gear": [], "armor": "none",
        "features": ["long arms", "long nose", "warty hide", "fangs", "regeneration", "severed hand"],
        "pose": "lunging crouch, claws raised"}
HEAD_TOP = None


def _frame(ax, v):
    """Rotation whose z column is ax and y column lies along v (made orthogonal)."""
    z = _n(np.asarray(ax, float))
    y = np.asarray(v, float) - z * np.dot(v, z)
    y = _n(y) if np.linalg.norm(y) > 1e-6 else _n(np.cross(z, (1.0, 0, 0)))
    return np.stack([np.cross(y, z), y, z], 1)


def _foot(ops, an, fwd, s):
    """Splayed three-toed clawed foot."""
    f = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.array([-f[1], f[0], 0.0])
    g = an[2] - 1.5 * s
    ops.append(("add", Ellipsoid(np.array([an[0], an[1], g + 0.75 * s]) + f * 1.1 * s, np.array([1.1, 2.3, 0.75]) * s,
                                 np.stack([sd, f, np.array([0, 0, 1.0])], 1)), 0.6 * s))
    ops.append(("add", Sphere(an - f * 0.6 * s + np.array([0, 0, -0.5 * s]), 0.85 * s), 0.4 * s))  # heel
    for a in (-1, 0, 1):
        d = _n(f + sd * a * 0.45)
        b = np.array([an[0], an[1], g + 0.6 * s]) + f * 2.2 * s + sd * a * 0.7 * s
        k = b + d * 1.4 * s + np.array([0, 0, 0.15 * s])
        t = k + d * 1.0 * s + np.array([0, 0, -0.35 * s])
        ops.append(("add", Cone(b, k, 0.5 * s, 0.4 * s), 0.25 * s))
        ops.append(("add", Sphere(k, 0.42 * s), 0.15 * s))
        ops.append(("add", Cone(k, t, 0.38 * s, 0.3 * s), 0.12 * s))
        ops.append(("add", Cone(t, t + d * 0.9 * s + np.array([0, 0, -0.55 * s]), 0.28 * s, _tip(0.14)), 0.06 * s))  # claw


def build(seed=8484):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.15)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 1.75, "pelvis": (0.0, 4.0, Z(23.5)), "pelvis_rot": (22, 0, 0), "chest_rot": (30, 0, 6),
            "head_rot": (-48, 0, -8), "arm_mul": 1.35, "leg_mul": 1.1, "span_mul": 0.92, "torso_mul": 1.08, "head_scale": 1.0,
            "ankle": {-1: (-6.5, 18.5, Z(3.0)), 1: (6.5, -5.0, Z(3.0))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.25, -1.0, 0.0)},
            "knee_pole": {-1: (-0.4, -1.0, 0.0), 1: (0.4, -1.0, 0.0)},
            "hand": {-1: (-15.0, 0.0, Z(43.0)), 1: (8.0, -17.0, Z(7.5))},
            "elbow_pole": {-1: (-1.0, 0.6, -0.4), 1: (0.9, 0.3, 0.2)}}
    J = solve_pose(pose)
    s = J["s"]
    ops, det = [], []
    ops += torso_ops(J, belly=-0.7, chest_mul=0.86)
    Pp = lambda q: J["pelvis"] + J["Rp"] @ (np.asarray(q, float) * s)  # noqa: E731
    Pc = lambda q: J["chest"] + J["Rc"] @ (np.asarray(q, float) * s)  # noqa: E731
    ops.append(("add", Ellipsoid(Pc((0, 1.2, 1.4)), np.array([3.2, 1.8, 2.6]) * s, J["Rc"]), 1.0 * s))  # hunched upper back
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.82, bare_forearm=True)
        ops += leg_ops(J, sx, trouser=0.82)
        ops.append(("add", Sphere(J[("elbow", sx)], 0.95 * s), 0.3 * s))  # knobbly elbows
        ops.append(("add", Sphere(J[("knee", sx)] + np.array([0, -0.4, 0]) * s, 1.1 * s), 0.3 * s))  # knobbly knees
        _foot(ops, J[("ankle", sx)], J[("toe", sx)], s * 0.85)
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=1.15)
    ops += hb
    det += hd
    hs = J["hs"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, J["Rh"])  # noqa: E731
    hops = OpList()
    for sx in (-1, 1):
        wr, hd_ = J[("wrist", sx)], J[("hand", sx)]
        fwd = _n(hd_ - J[("elbow", sx)])
        palm = np.array([0.0, -0.3, -1.0]) if sx == 1 else np.array([0.6, -1.0, 0.2])
        _hand(hops, wr, fwd, palm, s=s * 1.25, spread=22.0, curl=30.0, talon=1.15)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(56.0)), h)
    f.apply_ops(ops)
    for op, p, k in det + hops.ops:
        f.apply(p, op, k)
    # ---- ribs on the flanks and a hollow belly
    # each rib is a soft ridge that follows the curve of the flank, with a shallow intercostal hollow under it,
    # so it reads as skin stretched over bone rather than slats laid on top
    for sx in (-1, 1):
        for j in range(4):
            pts = []
            for t in np.linspace(0.0, 1.0, 6):
                a = math.radians(-70 + 75 * t)  # from the sternum side round to the flank
                q = Pc((sx * (1.3 + 1.6 * math.sin(math.radians(90) * t)), -1.9 * math.cos(a) * 0.95 + 0.3 * t,
                        0.1 - 0.7 * j - 0.35 * t))
                tp = f.surface_point(J["chest"] + (q - J["chest"]) * 0.4, q - J["chest"], t_max=10.0)
                if tp is not None:
                    pts.append(tp)
            r = rf(0.24 * s * (1.0 - 0.08 * j))
            for a, b in zip(pts[:-1], pts[1:]):
                f.add(Cone(a, b, r, r * 0.9), k=0.5)
            for a, b in zip(pts[1:-2], pts[2:-1]):  # hollow between this rib and the next
                d = np.array([0, 0, -0.35 * s])
                f.sub(Cone(a + d, b + d, rf(0.16 * s), rf(0.16 * s)), k=0.35)
    f.sub(Ellipsoid(Pp((0, -2.4, 2.4)), np.array([1.6, 0.6, 1.2]) * s, J["Rp"]), k=0.6)
    # ---- sinew on the long limbs: forearm tendons, flexor and extensor bellies, calf heads, Achilles, quads
    for sx in (-1, 1):
        el, wr = J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(wr - el)
        side = _n(np.cross(ax, (0, 0, 1.0)) + 1e-6)
        up = np.cross(side, ax)
        for v, w in ((side, 0.45), (-side, 0.45), (up, 0.3), (-up, 0.35)):
            o = el + (wr - el) * 0.25
            tp0 = f.surface_point(o, v, t_max=6.0)
            tp1 = f.surface_point(el + (wr - el) * 0.92, v, t_max=6.0)
            if tp0 is not None and tp1 is not None:
                f.add(Ellipsoid(tp0 * 0.6 + tp1 * 0.4 - v * 0.25 * s, np.array([w, w, 1.6]) * s, _frame(ax, v)), k=0.35)
                f.add(Cone(tp0 * 0.45 + tp1 * 0.55 - v * 0.12 * s, tp1 - v * 0.15 * s, rf(0.14 * s), rf(0.11 * s)), k=0.3)  # tendon to the wrist
        kn, an, hp = J[("knee", sx)], J[("ankle", sx)], J[("hip", sx)]
        ax = _n(an - kn)
        back = _n(np.cross(np.cross(ax, (0, 1.0, 0)), ax)) if abs(ax[1]) < 0.95 else np.array([0, 1.0, 0])
        if back[1] < 0:
            back = -back
        sd = _n(np.cross(ax, back))
        for v in (sd, -sd):  # the two heads of the calf muscle
            tp = f.surface_point(kn + (an - kn) * 0.3, _n(back + 0.6 * v), t_max=6.0)
            if tp is not None:
                f.add(Ellipsoid(tp - back * 0.35 * s, np.array([0.55, 0.5, 1.5]) * s, _frame(ax, back)), k=0.35)
        t0 = f.surface_point(kn + (an - kn) * 0.55, back, t_max=6.0)
        t1 = f.surface_point(an + np.array([0, 0, 0.6]) * s, back, t_max=6.0)
        if t0 is not None and t1 is not None:
            f.add(Cone(t0 - back * 0.2, t1 + back * 0.05, rf(0.32 * s), rf(0.25 * s)), k=0.3)  # Achilles tendon
        ax = _n(kn - hp)
        fr = _n(np.cross(np.cross(ax, (0, -1.0, 0)), ax))
        if fr[1] > 0:
            fr = -fr
        for v, w in ((fr, 0.0), (_n(fr + 0.8 * np.cross(ax, fr)), 0.15), (_n(fr - 0.8 * np.cross(ax, fr)), 0.3)):
            tp = f.surface_point(hp + (kn - hp) * (0.6 + w * 0.3), v, t_max=7.0)
            if tp is not None:  # quadriceps bellies above the knee
                f.add(Ellipsoid(tp - v * 0.5 * s, np.array([0.75, 0.7, 2.0]) * s, _frame(ax, v)), k=0.45)
    # ---- spine knobs down the hunched back
    for j in range(8):
        t = j / 7
        q = Pc((0, 2.4 - 0.4 * t, 2.6 - 4.6 * t))
        tp = f.surface_point(q - J["Rc"] @ np.array([0, 1.5, 0]) * s, J["Rc"] @ np.array([0, 1.0, 0.25]), t_max=8.0)
        if tp is not None:
            f.add(Sphere(tp, rf(0.6 - 0.25 * t)), k=0.25)
    # ---- the head: long hooked nose, snarl, fangs, tusks, ears, mane
    f.add(Cone(P((0, -2.1, 0.2)), P((0, -3.6, -1.15)), rf(0.45 * hs), rf(0.34 * hs)), k=0.3)
    f.add(Cone(P((0, -3.6, -1.15)), P((0, -3.4, -1.45)), rf(0.34 * hs), rf(0.2 * hs)), k=0.15)
    f.add(E((0, -2.0, 0.55), (1.45, 0.45, 0.35)), k=0.3)  # low heavy brow
    f.add(E((0, -1.1, -3.05), (1.35, 1.15, 0.6)), k=0.4)  # underslung lower jaw, dropped wide open
    f.add(E((0, -1.6, -2.2), (1.25, 0.75, 0.85)), k=0.35)  # lips and cheeks framing the gape
    f.sub(E((0, -1.5, -2.2), (0.95, 1.3, 0.62)), k=0.12)  # the open mouth, cut deep back into the head
    f.sub(E((0, -0.6, -2.1), (0.6, 0.7, 0.38)), k=0.1)  # throat
    f.add(E((0, -1.2, -2.72), (0.55, 0.85, 0.16)), k=0.12)  # tongue lying in the lower jaw
    for j in range(5):  # jagged, uneven fangs: long canines at the corners
        x = -0.72 + 0.36 * j
        ln = 0.5 if j in (0, 4) else 0.3 + 0.08 * (j % 2)
        f.add(Cone(P((x, -2.05, -1.62)), P((x * 1.05, -2.12, -1.62 - ln)), rf(0.16 * hs), _tip(0.08)), k=0.03)  # upper
        f.add(Cone(P((x * 0.95, -1.95, -2.75)), P((x, -2.05, -2.75 + ln * 0.8)), rf(0.15 * hs), _tip(0.08)), k=0.03)  # lower
    for sx in (-1, 1):
        f.add(Cone(P((sx * 0.95, -1.8, -2.8)), P((sx * 1.2, -2.3, -1.5)), rf(0.28 * hs), _tip(0.12)), k=0.05)  # tusks
        b0 = P((sx * 1.8, 0.3, -0.1))
        f.add(Cone(b0, P((sx * 3.9, 1.6, 0.6)), rf(0.65 * hs), _tip(0.2)), k=0.3)  # ragged swept-back ears
        f.add(Cone(P((sx * 2.6, 0.8, 0.2)), P((sx * 3.1, 1.2, -0.4)), rf(0.3 * hs), _tip(0.15)), k=0.1)  # a notch tag
    for j in range(7):  # lank matted mane: uneven clumps of twisted, tangled locks off the back of the skull
        a = math.radians(-115 + 230 * j / 6 + rng.uniform(-10, 10))
        q0 = P((1.7 * math.sin(a), 0.6 + 1.2 * math.cos(a), 1.6 - 0.4 * abs(math.sin(a))))
        out = _n(J["Rh"] @ np.array([0.6 * math.sin(a), 1.0, 0.2]))
        ln = rng.uniform(4.5, 9.0)
        sway = _n(np.cross(out, (0, 0, 1.0)) + 1e-6) * rng.uniform(-1.6, 1.6)
        q2 = q0 + out * ln * 0.55 + np.array([0, 0, -ln * 0.75]) + sway
        f.apply_ops(bezier_tube_ops(q0, q0 + out * 1.7, q2, rf(0.75), rf(0.35), n=9, k=0.25))  # the clump
        nl = int(rng.integers(2, 4))
        for i in range(nl):  # locks twisting round it and straying from the clump
            ph = 2 * math.pi * i / nl + rng.uniform(0, 1)
            e1 = _n(np.cross(out, (0, 0, 1.0)) + 1e-6)
            e2 = _n(np.cross(out, e1))
            off = lambda t: (e1 * math.cos(ph + 4.0 * t) + e2 * math.sin(ph + 4.0 * t)) * rf(0.45)  # noqa: E731
            l2 = ln * rng.uniform(0.7, 1.15)
            p2 = q0 + out * l2 * 0.55 + np.array([0, 0, -l2 * 0.75]) + sway * rng.uniform(0.6, 1.5) + off(1.0) * 2.0
            f.apply_ops(bezier_tube_ops(q0 + off(0.0), q0 + out * 1.9 + off(0.5), p2, rf(0.38), rf(0.22), n=8, k=0.12))
    # ---- warts and lumps over the hide
    origins = [J["chest"], J["pelvis"]] + [J[(k, sx)] * 0.5 + J[(k2, sx)] * 0.5 for sx in (-1, 1)
                                           for k, k2 in (("sh", "elbow"), ("elbow", "wrist"), ("hip", "knee"), ("knee", "ankle"))]
    for i in range(150):  # warts in clusters: a few big flattened lumps, many small beads, some pitted
        o = origins[rng.integers(len(origins))]
        d = _n(rng.normal(size=3))
        tp = f.surface_point(o, d, t_max=6.0)
        if tp is None or tp[2] <= Z(3.0):
            continue
        r = float(np.clip(rng.lognormal(math.log(0.38), 0.4), 0.25, 1.1))
        flat = rng.uniform(0.35, 0.8)  # height over width: lumps are flattened against the hide
        f.add(Ellipsoid(tp - d * r * flat * 0.35, np.array([r, r * rng.uniform(0.75, 1.0), max(r * flat, rf(0.25))]),
                        _frame(d, _n(rng.normal(size=3)))), k=0.2 + 0.2 * r)
        if r > 0.6 and rng.random() < 0.4:
            f.sub(Sphere(tp + d * r * flat * 0.55, 0.18), k=0.08)  # pitted crown
        if rng.random() < 0.35:  # satellite beads around it
            for _ in range(int(rng.integers(1, 4))):
                d2 = _n(d + rng.normal(size=3) * 0.18)
                tp2 = f.surface_point(o, d2, t_max=6.0)
                if tp2 is not None and tp2[2] > Z(3.0):
                    f.add(Sphere(tp2 - d2 * 0.08, rf(rng.uniform(0.25, 0.35))), k=0.12)
    # coarse leathery hide: low-amplitude noise over the skin, in a thin band around the surface only
    n1, n2 = Noise3(1.6, seed + 3), Noise3(0.55, seed + 4)
    band = np.abs(f.d) < 0.6
    Xb, Yb, Zb = [np.broadcast_to(g, f.d.shape)[band] for g in f.grid()]
    f.d[band] = (f.d[band] + 0.09 * n1(Xb, Yb, Zb) + 0.04 * np.abs(n2(Xb, Yb, Zb))).astype(np.float32)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=6.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- rocky ground: gnawed bones, a skull, and the troll's own severed hand regrowing as it crawls away
    gops = []
    gops += bone_ops((-15.0, -8.0, Z(0.6)), (-9.0, -13.5, Z(0.6)), r=0.7, knob=1.2)
    gops += bone_ops((12.0, 10.0, Z(0.5)), (17.5, 5.5, Z(0.5)), r=0.6, knob=1.0)
    gops += skull_ops((-16.5, 4.0, Z(1.7)), yaw=40, pitch=-15, scale=0.9)
    gops.append(("add", Ellipsoid((-16.5, 4.0, Z(0.4)), (1.8, 1.8, 0.6)), 0.3))
    sh = OpList()
    wc = np.array([14.0, -9.5, Z(1.3)])
    _hand(sh, wc, np.array([-0.6, -0.8, -0.15]), np.array([0, 0, -1.0]), s=s * 1.2, spread=26.0, curl=38.0, talon=1.15)
    gops += sh.ops
    stump_b = wc + np.array([0.9, 1.2, 0.2])
    gops.append(("add", Cone(wc, stump_b, 1.15, 1.3), 0.4))  # severed wrist
    gops.append(("add", Ellipsoid(stump_b + np.array([0.2, 0.3, 0.1]), (1.4, 0.9, 1.4)), 0.4))  # stump end
    sd = _n(stump_b - wc)
    face = stump_b + sd * 1.0 + np.array([0.2, 0.3, 0.1])  # the cut face
    gops.append(("sub", Sphere(face + sd * 0.55, 1.0), 0.25))  # raw concave wound
    for dx, dz, r in ((-0.35, 0.05, 0.42), (0.4, -0.05, 0.34)):  # the two forearm bones jutting from the wound
        b0 = face + np.array([dx, 0, dz]) - sd * 0.6
        b1 = b0 + sd * 1.7
        gops.append(("add", Cone(b0, b1, rf(r), rf(r * 0.9)), 0.08))
        gops.append(("add", Sphere(b1, rf(r * 1.12)), 0.1))  # bone end
    for j in range(6):  # sinews and strings of new flesh reaching out of the wound
        a = 2 * math.pi * j / 6 + 0.4
        e1 = _n(np.cross(sd, (0, 0, 1.0)))
        e2 = np.cross(sd, e1)
        rr = e1 * math.cos(a) + e2 * math.sin(a)
        p0 = face + rr * 0.85
        p2 = p0 + sd * rng.uniform(0.9, 1.8) + rr * 0.6 + np.array([0, 0, -0.4 if rr[2] < 0 else 0.0])
        gops += bezier_tube_ops(p0, p0 + sd * 0.7 + rr * 0.2, p2, rf(0.26), rf(0.18), n=6, k=0.08)
        if j % 2 == 0:
            gops.append(("add", Sphere(p2, rf(0.32)), 0.1))  # a budding nub at its end
    ground = field_from_ops(gops, config.vox(0.1), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top (the raised arm excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/troll.py",
#  "items": [
#   {"id": "detail:troll", "name": "Troll", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/troll.jpg", "hp": 84, "armor_class": 15, "challenge": 5.0, "stat_block": "Troll (SRD 5.1)", "engraved": "HP 84",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["arctic", "caves", "feywild", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "swamp", "underdark"],
#     "features": ["fangs", "long arms", "long nose", "regeneration", "severed hand", "warty hide"],
#     "origin": ["norse"],
#     "pose": ["lunging crouch, claws raised"],
#     "race": ["troll"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
