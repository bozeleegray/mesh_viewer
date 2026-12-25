"""Flesh Golem, Medium, 25 mm base: a hulking patchwork brute stitched together from corpses, lurching
forward out of a laboratory, the right fist swinging low, the bigger borrowed left arm reaching
out, a broken manacle and chain swinging from its wrist.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `boot_ops`) with a heavy,
lopsided build: a barrel chest, a hunch, a thick neck, and mismatched arms (the left one larger, with a
deltoid, biceps, triceps and forearm muscles). Skin: above the waist a patchwork of mismatched patches
(Worley cells) parted by seams, each with its own hide (pocked, wrinkled, or smooth and swollen). Stitched
seams (`orc_warrior.scar`) ring the left shoulder, the right elbow, the neck, the right thigh and the
wrists, and run across the chest in a Y and over the scalp. An iron plate is riveted over a patch of the
skull and iron staples bridge the chest seams. Head: a lopsided, heavy-browed skull with sunken eyes and
bags beneath, a slack open mouth with a drooping lower lip, and a ragged ear. Torn trousers ending in
ragged strips under a knotted, twisted rope belt, iron-shod boots; the right fist is clenched, the left a
big grasping hand (`_grasping_hand`: fanned, curled, separated fingers and an opposed thumb) with a
manacle round its wrist.

Base (flagstone): a broken chain lying on the floor and a toppled glass specimen jar with a rolled rim
and moulded bands, a pickled brain sliding out of its mouth onto the spill, and its lid rolled away.

Engraved HP 93 (SRD 5.1 Flesh Golem).

Conventions: millimetres, Z up, the golem faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from scipy.spatial import cKDTree

from detailkit.sdf import Cone, Ellipsoid, Field, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus
from detailed.human import arm_ops, boot_ops, fist_ops, head_ops, leg_ops, solve_pose, torso_ops
from detailed.orc_warrior import scar

META = {"name": "Flesh Golem", "diam": 25.0, "size": "M", "height": 25.0, "color": (150, 156, 128)}
TAGS = {"category": "monster", "race": "flesh golem", "creature_type": "construct", "role": "brute",
        "weapons": ["slam"], "gear": ["manacle", "chain", "iron plate", "staples"], "armor": "none",
        "features": ["stitches", "riveted plate", "mismatched limbs", "hunched"], "pose": "lurching forward"}
HEAD_TOP = None


def _ring(f, c, axis, r, n=10, t_max=4.0):
    """Stitched seam ringing a limb: rays out from c (inside the limb) round the axis."""
    a = _n(axis)
    u = _n(np.cross(a, (0.3, 0.2, 1.0)))
    v = np.cross(a, u)
    rays = [(np.asarray(c, float), math.cos(t) * u + math.sin(t) * v) for t in np.linspace(0, 2 * math.pi, n)]
    scar(f, rays, r=0.12)


def _cyl(a, b, r):
    """Flat-ended cylinder from a to b of radius r (a Func-free capped cylinder via Cone-like bbox)."""
    from detailkit.sdf import Func
    a, b = np.asarray(a, float), np.asarray(b, float)
    ax = b - a
    L = float(np.linalg.norm(ax))
    n = ax / L

    def fn(X, Y, Z):
        px, py, pz = X - a[0], Y - a[1], Z - a[2]
        t = px * n[0] + py * n[1] + pz * n[2]
        rad = np.sqrt(np.maximum(px * px + py * py + pz * pz - t * t, 0.0))
        dr, dz = rad - r, np.abs(t - 0.5 * L) - 0.5 * L
        return np.minimum(np.maximum(dr, dz), 0.0) + np.sqrt(np.maximum(dr, 0.0) ** 2 + np.maximum(dz, 0.0) ** 2)
    e = r + 0.1
    return Func(fn, np.minimum(a, b) - e, np.maximum(a, b) + e)


def _grasping_hand(c, fwd, palm, s, spread_deg=15.0, curl=(20.0, 26.0, 22.0)):
    """A big reaching, grasping hand: a broad palm, four separated three-jointed fingers fanned apart and
    curled toward the palm, an opposed thumb, knuckles and nails."""
    f = _n(fwd)
    pn = _n(np.asarray(palm, float) - f * (np.asarray(palm, float) @ f))
    sd = np.cross(pn, f)
    c = np.asarray(c, float)
    rr = config.fdm_pick(0.31, 0.58)
    ops = [("add", Ellipsoid(c, np.array([0.95, 0.45, 0.85]) * s, np.stack([sd, pn, f], 1)), 0.2 * s)]

    def rot(v, axis, deg):
        axis = _n(axis)
        a = math.radians(deg)
        return v * math.cos(a) + np.cross(axis, v) * math.sin(a) + axis * (axis @ v) * (1 - math.cos(a))
    for i in range(4):
        x = (-0.66 + 0.44 * i) * s
        d = rot(f, pn, (i - 1.5) * spread_deg)  # fanned apart
        p = c + sd * x + f * 0.75 * s
        ops.append(("add", Sphere(p - pn * 0.1 * s, rr * 1.25), 0.08))  # knuckle
        lens = (0.55, 0.42, 0.32)
        for j, (ln, cu) in enumerate(zip(lens, curl)):
            d = rot(d, np.cross(d, pn), -cu)  # curl toward the palm
            q = p + d * ln * s * (1.0 - 0.06 * abs(i - 1.5))
            ops.append(("add", Cone(p, q, rr * (1.12 - 0.04 * j), rr * (1.08 - 0.04 * j)), 0.05))
            p = q
        if not config.FDM:
            ops.append(("add", Ellipsoid(p - pn * 0.1, np.array([rr * 0.85, rr * 0.7, rr * 0.95]), np.stack([sd, pn, d], 1)), 0.03))  # nail
    t0 = c - sd * 0.75 * s + pn * 0.15 * s
    t1 = t0 - sd * 0.45 * s + f * 0.45 * s + pn * 0.35 * s
    t2 = t1 + sd * 0.15 * s + f * 0.35 * s + pn * 0.3 * s  # opposed, curling in under the fingers
    ops += [("add", Cone(t0, t1, rr * 1.15, rr * 1.05), 0.1), ("add", Cone(t1, t2, rr * 1.05, rr * 0.95), 0.05)]
    return ops


def build(seed=9393):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.09)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    pose = {"scale": 1.08, "pelvis": (0.0, 1.6, Z(12.6)), "pelvis_rot": (8, 0, -6), "chest_rot": (18, 0, -10),
            "head_rot": (-16, 0, 8), "span_mul": 1.06, "head_scale": 0.98, "torso_mul": 0.95, "leg_mul": 0.88,
            "ankle": {-1: (-2.9, 4.6, Z(1.4)), 1: (2.5, -1.6, Z(1.4))},
            "toe": {-1: (-0.3, -1.0, 0.0), 1: (0.2, -1.0, 0.0)},
            "hand": {-1: (-7.2, -1.6, Z(12.4)), 1: (4.6, -9.0, Z(19.0))},
            "elbow_pole": {-1: (-0.6, 0.8, 0.0), 1: (0.6, 0.2, -1.0)}}
    J = solve_pose(pose)
    s = J["s"]
    ops = torso_ops(J, belly=0.4, chest_mul=1.22)
    Pc = lambda q: J["chest"] + J["Rc"] @ (np.asarray(q, float) * s)  # noqa: E731
    ops.append(("add", Ellipsoid(Pc((0.4, 1.2, 1.8)), np.array([3.6, 1.8, 2.2]) * s, J["Rc"]), 1.0))  # hunch
    ops.append(("add", Cone(Pc((0, 0.3, 2.2)), J["neck"] + np.array([0, 0, 1.2]), 1.55 * s, 1.35 * s), 0.6))  # thick neck
    ops += arm_ops(J, -1, sleeve=0.98, bare_forearm=True)
    ops += arm_ops(J, 1, sleeve=1.25, bare_forearm=False)
    ops.append(("add", Sphere(J[("sh", 1)], 1.75 * s), 0.8))  # the bigger borrowed shoulder
    shL, elL, wrL = J[("sh", 1)], J[("elbow", 1)], J[("wrist", 1)]
    ua, fa_ = _n(elL - shL), _n(wrL - elL)
    out_ = _n(np.cross(ua, fa_)) if np.linalg.norm(np.cross(ua, fa_)) > 1e-3 else np.array([1.0, 0, 0])
    fr_ = _n(np.cross(out_, ua))
    Mu = np.stack([out_, fr_, ua], 1)
    ops += [("add", Ellipsoid(shL + ua * 0.9 * s + out_ * 0.4 * s, np.array([1.05, 1.0, 1.4]) * s, Mu), 0.5),  # deltoid
            ("add", Ellipsoid(shL + (elL - shL) * 0.55 - fr_ * 0.55 * s, np.array([0.8, 0.75, 1.4]) * s, Mu), 0.45),  # biceps
            ("add", Ellipsoid(shL + (elL - shL) * 0.5 + fr_ * 0.6 * s, np.array([0.85, 0.75, 1.5]) * s, Mu), 0.45)]  # triceps
    Mf = np.stack([out_, _n(np.cross(out_, fa_)), fa_], 1)
    ops += [("add", Ellipsoid(elL + (wrL - elL) * 0.28 + out_ * 0.35 * s, np.array([0.85, 0.75, 1.3]) * s, Mf), 0.4),  # forearm extensors
            ("add", Ellipsoid(elL + (wrL - elL) * 0.3 - out_ * 0.3 * s, np.array([0.7, 0.7, 1.1]) * s, Mf), 0.4)]  # flexors
    det = []
    for sx in (-1, 1):
        ops += leg_ops(J, sx, trouser=1.15)
        b, d = boot_ops(J, sx, cuff=False, top=0.38, ground=Z(0.0))
        ops += b
        det += d
    # right fist clenched, left hand open and reaching
    fb, fd = fist_ops(J[("hand", -1)], _n(np.cross(J[("hand", -1)] - J[("elbow", -1)], (0, 0, 1))),
                      _n(J[("hand", -1)] - J[("elbow", -1)] + np.array([0, 0, 0.5])), s=1.45, rh=0.0)
    ops += fb
    det += fd
    hl = J[("hand", 1)]
    ops += _grasping_hand(hl, _n(hl - J[("elbow", 1)]), np.array([0, -0.6, -0.8]), s=1.55)
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=1.15)
    ops += hb
    det += hd
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(27.0)), h)
    f.apply_ops(ops)
    for op, p, k in det:
        f.apply(p, op, k)
    hs = J["hs"]
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * hs, J["Rh"])  # noqa: E731
    # ---- the head: lumpy mismatched cranium, heavy brow, sunken eyes, slack jaw, ragged ear
    f.add(E((0.6, 0.5, 0.9), (1.7, 1.9, 1.5)), k=0.8)  # a lopsided bulge where the skull was patched
    f.add(E((0, -1.95, 0.45), (1.55, 0.5, 0.42)), k=0.3)  # heavy brow
    f.sub(E((0, -2.3, -1.55), (0.6, 0.3, 0.22)), k=0.12)  # slack mouth hanging open
    f.add(E((0.05, -2.15, -1.92), (0.55, 0.32, 0.3)), k=0.1)  # the heavy lower lip, drooping
    for sx in (-1, 1):  # sunken eyes: deep sockets, small eyes set far back, bags beneath
        f.sub(E((sx * 0.64, -1.82, 0.02), (0.44, 0.42, 0.38)), k=0.12)
        f.add(Sphere(P((sx * 0.64, -1.55, 0.0)), rf(0.25)), k=0.04)
        f.add(E((sx * 0.66, -1.85, -0.42), (0.42, 0.3, 0.3)), k=0.1)
    f.add(E((1.95, 0.25, -0.35), (0.42, 0.62, 0.85)), k=0.15)  # one ragged ear (the other cut off)
    f.add(E((-1.85, 0.2, -0.35), (0.35, 0.4, 0.4)), k=0.15)  # stump of the other
    # ---- patchwork skin above the waist: mismatched patches parted by seams, each a different hide
    idx = np.nonzero(np.abs(f.d) < 0.35)
    Pt = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    zw = J["pelvis"][2] + 0.6
    m_ = (Pt[:, 2] > zw) & (np.linalg.norm(Pt - hl, axis=1) > 2.8) & (np.linalg.norm(Pt - J[("hand", -1)], axis=1) > 2.2)  # not on the hands
    idx = tuple(i_[m_] for i_ in idx)
    Pt = Pt[m_]
    lo_, hi_ = Pt.min(0) - 1.0, Pt.max(0) + 1.0
    cell = 2.6
    seeds = lo_ + rng.random((int(np.prod((hi_ - lo_) / cell)) + 1, 3)) * (hi_ - lo_)
    dd, ii = cKDTree(seeds).query(Pt, k=2)
    edge = dd[:, 1] - dd[:, 0]
    sw = config.fdm_pick(0.2, 0.28)
    seam = np.clip((sw - edge) / sw, 0.0, 1.0)
    typ = ii[:, 0] % 3
    nf, nm = Noise3(0.25, seed + 5), Noise3(0.6, seed + 6)
    a_f = nf(Pt[:, 0], Pt[:, 1], Pt[:, 2])
    a_m = nm(Pt[:, 0], Pt[:, 1], Pt[:, 2])
    tex = np.where(typ == 1, 0.05 * np.clip(a_f * 1.6, 0.0, 1.0),  # pocked hide
                   np.where(typ == 2, 0.05 * (np.abs(a_m) - 0.25), -0.02 * a_m))  # wrinkled / smooth and swollen
    lift = np.where(typ == 2, -0.05, 0.0)  # some patches stand a little proud of their neighbours
    f.d[idx] = (f.d[idx] + config.fdm_pick(0.1, 0.13) * seam * seam * (3 - 2 * seam) + (1 - seam) * (tex + lift)).astype(np.float32)
    # ---- a riveted iron plate patched onto the skull, iron staples across the chest
    pc = P((-1.25, -0.2, 1.25))
    pn = _n(J["Rh"] @ np.array([-0.75, -0.1, 0.65]))
    f.add(Ellipsoid(pc, np.array([1.1, 1.0, 0.36]) * hs, np.stack([_n(np.cross(pn, (0, 0, 1))), _n(np.cross(pn, np.cross(pn, (0, 0, 1)))), pn], 1)), k=0.1)
    pu = _n(np.cross(pn, (0, 0, 1)))
    pv = np.cross(pn, pu)
    for a in np.linspace(0, 2 * math.pi, 7)[:-1]:
        f.add(Sphere(pc + (pu * math.cos(a) + pv * math.sin(a)) * 0.8 * hs + pn * 0.28, rf(0.3)), k=0.02)  # rivets, large enough to print
    for z in (0.9, 0.1):
        for sx in (-1, 1):
            q = f.surface_point(Pc((sx * 1.4, 0, z)), J["Rc"] @ np.array([0, -1.0, 0]), t_max=5.0)
            if q is not None:
                t = J["Rc"] @ np.array([sx * 0.45, 0, -0.2])
                f.add(Cone(q - t, q + t, rf(0.24)), k=0.03)  # iron staple bridging the seam
    # ---- stitched seams
    _ring(f, J[("sh", 1)] + (J[("elbow", 1)] - J[("sh", 1)]) * 0.12, J[("elbow", 1)] - J[("sh", 1)], 1.4)
    _ring(f, J[("elbow", -1)] + (J[("wrist", -1)] - J[("elbow", -1)]) * 0.12, J[("wrist", -1)] - J[("elbow", -1)], 1.0)
    for sx in (-1, 1):
        _ring(f, J[("wrist", sx)] - (J[("wrist", sx)] - J[("elbow", sx)]) * 0.08, J[("wrist", sx)] - J[("elbow", sx)], 0.8, n=8)
    _ring(f, J["neck"] + np.array([0, 0, 0.3]), J["Rc"] @ np.array([0, 0, 1.0]), 1.4, n=12)
    _ring(f, J[("hip", -1)] + (J[("knee", -1)] - J[("hip", -1)]) * 0.45, J[("knee", -1)] - J[("hip", -1)], 1.6, n=10)
    c0 = Pc((0, 0, 0.6))  # Y seam across the chest
    scar(f, [(c0, _n(J["Rc"] @ np.array([x, -1.0, 0.7 - 0.25 * i]))) for i, x in enumerate((-0.9, -0.55, -0.25, 0.0))])
    scar(f, [(c0, _n(J["Rc"] @ np.array([x, -1.0, 0.7 - 0.25 * i]))) for i, x in enumerate((0.9, 0.55, 0.25, 0.0))])
    scar(f, [(c0, _n(J["Rc"] @ np.array([0.0, -1.0, z]))) for z in (-0.05, -0.4, -0.75, -1.1, -1.45)])
    hc = J["head"]
    scar(f, [(hc, _n(J["Rh"] @ np.array([math.sin(a), -0.3 + 0.8 * math.cos(a) * 0.4, 1.0]))) for a in np.linspace(-1.2, 1.2, 7)])
    # ---- manacle with a broken chain swinging from the left wrist
    wl = J[("wrist", 1)]
    fa = _n(wl - J[("elbow", 1)])
    f.add(Torus(wl - fa * 0.3, fa, 0.95 * s * 0.75 + 0.35, rf(0.32)), k=0.05)
    q = wl - fa * 0.3 + np.array([0, 0, -1.0])
    for j in range(4):
        ax = np.array([1.0, 0, 0]) if j % 2 else np.array([0, 1.0, 0])
        f.add(Torus(q, ax, 0.5, rf(0.22)), k=0.02)
        q = q + _n(np.array([0.15, -0.25, -1.0])) * 0.78
    # ---- a knotted rope belt with hanging ends
    bc = J["pelvis"] + J["Rp"] @ np.array([0, 0, 1.25]) * s
    bn = J["Rp"] @ np.array([0, 0, 1.0])
    br = 2.75 * s
    rr_ = config.fdm_pick(0.31, 0.56)
    u_ = J["Rp"] @ np.array([1.0, 0, 0])
    v_ = J["Rp"] @ np.array([0, 1.0, 0])
    rad_ = []
    for k_ in range(41):  # the rope lies on the waist: find the surface round it
        a = 2 * math.pi * k_ / 40
        tp = f.surface_point(bc, u_ * math.cos(a) + v_ * math.sin(a), t_max=6.0)
        rad_.append(np.linalg.norm(tp - bc) if tp is not None else br)
    for ph in (0.0, math.pi):  # two twisted strands, continuous
        prev = None
        for k_ in range(41):
            a = 2 * math.pi * k_ / 40
            q = bc + (u_ * math.cos(a) + v_ * math.sin(a)) * (rad_[k_] + rr_ * 0.6) + bn * 0.24 * math.sin(6 * a + ph)
            if prev is not None:
                f.add(Cone(prev, q, rr_), k=0.06)
            prev = q
    kq = bc + (u_ * math.cos(-1.9) + v_ * math.sin(-1.9)) * (rad_[int(round((2 * math.pi - 1.9) / (2 * math.pi) * 40)) % 41] + 0.3)
    f.add(Sphere(kq, rr_ * 1.9), k=0.1)  # the knot
    for dx in (-0.25, 0.3):
        f.add(Cone(kq, kq + u_ * dx - bn * 2.2 + v_ * -0.3, rr_ * 1.1, rr_ * 0.95), k=0.08)  # hanging ends
    # ---- torn trouser hems: ragged hanging strips
    for sx in (-1, 1):
        kn, an = J[("knee", sx)], J[("ankle", sx)]
        hm = an + (kn - an) * 0.45
        for j in range(9):
            a = 2 * math.pi * j / 9 + rng.uniform(-0.2, 0.2)
            d = np.array([math.cos(a), math.sin(a), 0.0])
            p0 = hm + d * 1.08 * s
            ln = rng.uniform(0.6, 1.4)
            f.add(Ellipsoid(p0 + np.array([0, 0, -ln * 0.5]) + d * 0.08, (config.fdm_pick(0.42, 0.55), config.fdm_pick(0.3, 0.5), ln * 0.55),
                            rot_matrix(0, 0, math.degrees(a) + 90)), k=0.12)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(J["head"], (0, 0, 1), t_max=5.0)
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- broken chain on the floor, a toppled specimen jar
    gops = []
    q = np.array([-8.6, -3.0, Z(0.25)])
    for j in range(6):
        ax = np.array([0, 0, 1.0]) if j % 2 else np.array([0.5, -0.85, 0])
        gops.append(("add", Torus(q, ax, 0.6, config.fdm_pick(0.31, 0.56)), 0.02))
        q = q + np.array([0.55, -0.62, 0.0]) * 1.0
    jc = np.array([6.6, -5.2, Z(1.35)])
    ja = _n(np.array([1.0, -0.6, 0.0]))
    wall = config.fdm_pick(0.65, 1.0)
    gops += [("add", _cyl(jc - ja * 1.6, jc + ja * 1.4, 1.3), 0.0),  # glass jar on its side, flat-bottomed
             ("add", _cyl(jc + ja * 1.4, jc + ja * 1.75, 1.0), 0.15),  # shoulder and neck
             ("add", Torus(jc + ja * 1.8, ja, 1.0, config.fdm_pick(0.34, 0.5)), 0.05),  # the rolled glass rim
             ("sub", _cyl(jc - ja * 0.6, jc + ja * 2.3, 1.0 - wall), 0.05)]  # hollow: the open mouth
    for t_ in (-1.0, 0.4):
        gops.append(("add", Torus(jc + ja * t_, ja, 1.25, config.fdm_pick(0.31, 0.56)), 0.04))  # moulded bands
    oc = jc + ja * 2.9 + np.array([0, -0.3, -0.8])
    gops += [("add", Ellipsoid(oc, (0.85, 0.7, 0.55)), 0.15)]  # a pickled brain sliding out
    for k_ in range(5):
        a = math.pi * k_ / 4
        gops.append(("sub", Cone(oc + np.array([math.cos(a) * 0.9, math.sin(a) * 0.9, 0.35]), oc + np.array([-math.cos(a) * 0.9, -math.sin(a) * 0.9, 0.35]),
                                 config.fdm_pick(0.1, 0.18)), 0.03))  # its folds
    gops += [("add", Ellipsoid(jc + ja * 3.4 + np.array([0.2, -0.6, -1.15]), (1.6, 1.1, 0.25)), 0.2),  # the spill
             ("add", _cyl(np.array([9.4, -1.6, Z(0.0)]), np.array([9.4, -1.6, Z(config.fdm_pick(0.7, 1.05))]), 1.15), 0.0)]  # the lid, rolled away
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Crown of the head above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/flesh_golem.py",
#  "items": [
#   {"id": "detail:flesh_golem", "name": "Flesh Golem", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 25.0, "preview": "dnd-minis/previews/detail/flesh_golem.jpg", "hp": 93, "armor_class": 9, "challenge": 5.0, "stat_block": "Flesh Golem (SRD 5.1)", "engraved": "HP 93",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["construct"],
#     "damage": ["bludgeoning"],
#     "environment": ["any"],
#     "features": ["hunched", "mismatched limbs", "riveted plate", "stitches"],
#     "gear": ["chain", "iron plate", "manacle", "staples"],
#     "immunity": ["bludgeoning", "lightning", "piercing", "poison", "slashing"],
#     "pose": ["lurching forward"],
#     "race": ["flesh golem"],
#     "role": ["brute"],
#     "weapons": ["slam"]}}
#  ]}
# ///
