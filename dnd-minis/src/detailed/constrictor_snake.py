"""Constrictor Snake (new monster), Large, 50 mm base: a great constrictor wound round a broken
temple column in a ruin, its tail coiled on the flagstones, its body spiralling up the shaft and its
head reared out over the front, jaws open, ready to strike and wrap.

Snake: one seamless tapering tube along a Catmull-Rom path, thickest at mid-body; the tail tip
lies on the floor and coils once round the plinth, then the body climbs the column in two tight,
low-pitched turns. Where it presses on the stone the body is flattened against it, and the muscle
swells between the turns. The neck leaves the column and arches forward to the head. Each body
sample carries its own frame: the belly faces the column on the climb and the floor elsewhere, so
the back and its pattern always face outward.

Head: a broad wedge with an open mouth (upper jaw, dropped lower jaw with a gular fold under the
chin), recurved teeth in both jaws, a forked tongue, eyes under brow scales, a row of enlarged
lip scales (supralabials) with heat pits between them, and nostrils at the snout tip.

Skin: dorsal saddle blotches down the back, each a raised plate ringed by a dark-border groove;
broad belly scutes (transverse grooves) wherever the underside shows; and overlapping dorsal scale
rows (resin; FDM keeps the saddles and scutes).

Column: a fluted drum shaft with entasis (a slight swelling below mid-height) on a square plinth,
broken off at the top in a jagged slant, with weathering cracks, a climbing ivy vine and moss at
its foot. A chipped fallen drum and a fallen capital (abacus and echinus) lie beside it.

Base: flagstone, rubble blocks, pebbles, a shed skin fragment, and a victim's dropped round
shield and torch.

Engraved HP 13 (SRD 5.1 Constrictor Snake).

Conventions: millimetres, Z up, the snake faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.imp import _Cyl

META = {"name": "Constrictor Snake", "diam": 50.0, "size": "L", "height": 28.0, "color": (128, 120, 88)}
TAGS = {"category": "monster", "race": "constrictor snake", "creature_type": "beast", "role": "grappler",
        "weapons": ["bite", "constrict"], "gear": ["column", "shield", "torch"], "armor": "none",
        "features": ["coils", "fangs", "forked tongue", "scales", "belly scutes", "saddle pattern"],
        "pose": "coiled round a column, reared"}
COL = np.array([2.0, 4.0])
R_COL = 3.3
PITCH = 0.85  # rise per control step of the climb (13 degrees of turn per mm of rise)
CLIMB0 = 8   # control step where the climb starts
TOP = None


def col_r(z, H):
    """Column radius at height z: entasis, a slight swelling a third of the way up, tapering above."""
    t = np.clip((z - H) / 20.0, 0.0, 1.0)
    return R_COL * (1.0 + 0.055 * np.sin(np.pi * np.minimum(t * 1.4, 1.0)) - 0.04 * t)


def catmull(ctrl, n=700):
    P = np.asarray(ctrl, float)
    C = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    pts = []
    for i in range(1, len(C) - 2):
        p0, p1, p2, p3 = C[i - 1], C[i], C[i + 1], C[i + 2]
        for t in np.linspace(0, 1, 24, endpoint=False):
            t2, t3 = t * t, t * t * t
            pts.append(0.5 * (2 * p1 + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2 + (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    pts.append(P[-1])
    pts = np.asarray(pts)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))])
    si = np.linspace(0, s[-1], n)
    return np.stack([np.interp(si, s, pts[:, k]) for k in range(3)], 1), si / s[-1]


def snake_path(H):
    cx, cy = COL
    ctrl = [(cx + 13.0, cy - 9.0, H + 0.75), (cx + 10.6, cy - 2.0, H + 0.95), (cx + 7.6, cy + 5.6, H + 1.25)]
    # one coil round the plinth on the floor, then two tight turns climbing the shaft
    for k in range(1, 30):
        a = math.radians(70 + k * 26)
        z = H + 1.5 if k < CLIMB0 else H + 1.5 + (k - CLIMB0) * PITCH
        t = min(k / 11.0, 1.0)
        hug = col_r(z, H) + 1.45  # pressed in: the body centre sits inside one body radius of the stone
        r = (R_COL + 4.8) * (1 - t) + hug * t
        ctrl.append((cx + r * math.cos(a), cy + r * math.sin(a), z))
    last = np.array(ctrl[-1])
    # the neck leaves the column close over the broken top and arches forward
    ctrl += [tuple(last + np.array([-2.3, -1.6, 1.5])), tuple(last + np.array([-3.4, -5.0, 2.5])),
             tuple(last + np.array([-3.3, -8.9, 1.2]))]
    return ctrl


def radius(u):
    k = np.array([(0.0, 0.5), (0.1, 1.0), (0.3, 1.75), (0.55, 2.0), (0.8, 1.75), (0.92, 1.35), (1.0, 1.25)])
    return float(np.interp(u, k[:, 0], k[:, 1]))


def body_frames(pts, H):
    """Per-sample (tangent, side, belly) frames. The belly faces the column axis where the body hugs
    the shaft and the floor elsewhere, blended over a short distance."""
    cx, cy = COL
    n = len(pts)
    T = np.zeros((n, 3))
    T[1:-1] = pts[2:] - pts[:-2]
    T[0], T[-1] = pts[1] - pts[0], pts[-1] - pts[-2]
    T /= np.linalg.norm(T, axis=1, keepdims=True)
    B, S = np.zeros((n, 3)), np.zeros((n, 3))
    for i, (p, t) in enumerate(zip(pts, T)):
        rad = math.hypot(p[0] - cx, p[1] - cy)
        w = float(np.clip((col_r(p[2], H) + 2.6 - rad) / 1.0, 0, 1)) * float(np.clip((p[2] - H - 2.4) / 1.5, 0, 1))
        inward = np.array([cx - p[0], cy - p[1], 0.0]) / max(rad, 1e-6)
        b = w * inward + (1 - w) * np.array([0, 0, -1.0])
        B[i] = b
    # smooth along the body, then make each belly vector perpendicular to the tangent; where the
    # body runs nearly vertical the projection is short, so carry the previous frame over instead
    K = 9
    Bs = np.stack([np.convolve(np.pad(B[:, k], K, mode="edge"), np.ones(2 * K + 1) / (2 * K + 1), "same")[K:-K]
                   for k in range(3)], 1)
    prev = None
    for i, t in enumerate(T):
        b = Bs[i] - t * (Bs[i] @ t)
        if np.linalg.norm(b) < 0.35 and prev is not None:
            b = prev - t * (prev @ t)
        B[i] = _n(b)
        prev = B[i]
        S[i] = np.cross(t, B[i])
    return T, S, B


def build(seed=13):
    global TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.12, 0.13))
    rh, rf = config.r_haft, config.r_feature
    cx, cy = COL
    ctrl = snake_path(H)
    pts, u = catmull(ctrl)
    T, S, B = body_frames(pts, H)
    # muscle swelling between the turns of the climb (where the body arches off the stone)
    climb = np.array([(math.hypot(p[0] - cx, p[1] - cy) < col_r(p[2], H) + 2.4) and p[2] > H + 2.4 for p in pts])
    s_len = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))])
    swell = 1.0 + 0.07 * climb * np.sin(s_len / 2.2) ** 2
    rad = np.array([radius(x) for x in u]) * swell
    ops = []
    step = 2
    for i in range(0, len(pts) - step, step):
        ops.append(("add", Cone(pts[i], pts[i + step], rad[i], rad[i + step]), 0.25))
    # head: a broad wedge, mouth open
    nk = pts[-1]
    hd = _n(pts[-1] - pts[-8])
    side = _n(np.cross(hd, (0, 0, 1.0)))
    up = np.cross(side, hd)
    Rh = np.stack([side, hd, up], 1)
    hc = nk + hd * 1.6
    ops.append(("add", Ellipsoid(hc + up * 0.35, (1.9, 2.9, 1.0), Rh @ rot_matrix(12, 0, 0)), 0.5))  # upper jaw / skull
    ops.append(("add", Ellipsoid(hc - hd * 0.9 + up * 0.1, (2.05, 1.4, 1.15), Rh), 0.6))  # jaw muscles behind the eyes
    jaw_d = _n(hd - up * 0.85)
    jside = side
    jup = np.cross(jside, jaw_d)
    Rj = np.stack([jside, jaw_d, jup], 1)
    ops.append(("add", Ellipsoid(nk + jaw_d * 1.9 - up * 0.6, (1.6, 2.4, 0.55), Rj), 0.4))  # dropped lower jaw
    f = field_from_ops(ops, h, pad=2.0)
    # pressed against the stone: the body flattens where it bears on the column
    zc0, zc1 = H + 1.5 + 0.5, H + 1.5 + (29 - CLIMB0) * PITCH + 1.2
    f.sub(_Cyl(np.array([cx, cy, (zc0 + zc1) / 2]), (0, 0, 1.0), R_COL - 0.15, (zc1 - zc0) / 2, 0.3), k=0.7)
    # mouth cavity
    f.sub(Ellipsoid(hc + hd * 0.9 - up * 0.55, (1.2, 1.7, 0.45), Rh @ rot_matrix(-15, 0, 0)), k=0.2)
    # recurved teeth: a root segment down from the jaw, a hooked tip turned back toward the throat
    for sx in (-1, 1):
        for k in range(5):
            q = hc + hd * (2.05 - 0.48 * k) + side * sx * (1.22 - 0.07 * k) + up * 0.18
            q1 = q - up * 0.5
            f.add(Cone(q, q1, rf(0.19), rf(0.14)), k=0.05)
            f.add(Cone(q1, q1 - up * 0.42 - hd * 0.3, rf(0.14), rf(0.07)), k=0.03)
        for k in range(4):  # lower-jaw teeth, curving up and back
            q = nk + jaw_d * (3.6 - 0.55 * k) + jside * sx * (1.05 - 0.08 * k) - up * 0.55 + jup * 0.38
            q1 = q + jup * 0.38
            f.add(Cone(q - jup * 0.15, q1, rf(0.17), rf(0.12)), k=0.04)
            f.add(Cone(q1, q1 + jup * 0.3 - jaw_d * 0.28, rf(0.12), rf(0.06)), k=0.03)
    t0 = nk + jaw_d * 1.5 - up * 0.45  # rooted in the floor of the mouth
    t1 = hc + hd * 3.6 - up * 1.15
    f.add(Cone(t0, t1, rh(0.32), rh(0.28)), k=0.1)
    for sx in (-1, 1):
        f.add(Cone(t1, t1 + hd * 1.0 + side * sx * 0.55 - up * 0.2, rh(0.27), rf(0.12)), k=0.05)  # fork
    for sx in (-1, 1):
        e = hc + side * sx * 1.45 + up * 0.75 - hd * 0.3
        f.add(Sphere(e, 0.5), k=0.1)  # eye
        f.add(Ellipsoid(e + up * 0.35 - hd * 0.05, (0.6, 0.7, 0.25), Rh), k=0.15)  # brow scale
        f.sub(Sphere(hc + hd * 2.6 + side * sx * 0.55 + up * 0.55, 0.2), k=0.02)  # nostril
        # supralabials: a row of enlarged, slightly domed lip scales, heat pits in the gaps between them
        for k in range(6):
            a = hc + hd * (2.25 - 0.55 * k) + side * sx * (1.55 - 0.05 * k) + up * 0.32
            n_out = _n(side * sx + up * 0.15)
            Rl = np.stack([hd, np.cross(n_out, hd), n_out], 1)
            f.add(Ellipsoid(a - n_out * 0.12, (0.3, config.fdm_pick(0.26, 0.32), 0.16), Rl), k=0.04)
            if k < 4:
                f.sub(Sphere(a - hd * 0.27 + n_out * 0.08 - up * 0.08, 0.15), k=0.02)
        # infralabials along the lower jaw
        for k in range(5):
            a = nk + jaw_d * (3.5 - 0.6 * k) + jside * sx * 1.25 - up * 0.62
            n_out = _n(jside * sx - jup * 0.2)
            Rl = np.stack([jaw_d, np.cross(n_out, jaw_d), n_out], 1)
            f.add(Ellipsoid(a - n_out * 0.12, (0.32, 0.24, 0.15), Rl), k=0.04)
    # gular fold: a groove down the chin, and a cross-fold where the jaw meets the throat
    chin0 = nk + jaw_d * 3.6 - up * 0.6 - jup * 0.5
    chin1 = nk + jaw_d * 0.6 - up * 0.6 - jup * 0.6
    for a, b in ((chin0, chin1),):
        pa = f.surface_point(a + jup * 0.9, -jup, t_max=2.0)
        pb = f.surface_point(b + jup * 0.9, -jup, t_max=2.0)
        if pa is not None and pb is not None:
            f.sub(Cone(pa, pb, config.fdm_pick(0.12, 0.22)), k=0.05)
    # ---- skin: saddles with dark-border grooves on the back
    ds = s_len[1] - s_len[0]
    groove_r = config.fdm_pick(0.13, 0.22)
    for i in range(34, len(pts) - 26, 22):
        t, sd, b = T[i], S[i], B[i]
        dors = -b
        r = rad[i]
        # a flat plate would stand off the outside of a tight bend (the arch of the neck): shorten it
        # along the body there, and seat it deeper
        kap = float(np.linalg.norm(T[min(i + 6, len(T) - 1)] - T[max(i - 6, 0)]) / max(s_len[min(i + 6, len(T) - 1)] - s_len[max(i - 6, 0)], 1e-6))
        shrink = 1.0 / (1.0 + 4.0 * max(kap - 0.2, 0.0) * r)
        q = pts[i] + dors * r * (0.8 - 0.15 * (1 - shrink))
        f.add(Ellipsoid(q, (r * 0.75, r * 0.9 * shrink, config.fdm_pick(0.35, 0.45)), np.stack([sd, t, dors], 1)), k=0.3)
        ring = []
        for th in np.linspace(0, 2 * math.pi, 22):
            j = int(np.clip(i + round(r * 1.05 * math.cos(th) / ds), 0, len(pts) - 1))
            phi = 1.0 * math.sin(th)
            dv = _n(-B[j] * math.cos(phi) + S[j] * math.sin(phi))
            p = f.surface_point(pts[j], dv, t_max=4.0)
            if p is not None:
                ring.append(p - dv * 0.02)
        for a_, b_ in zip(ring[:-1], ring[1:]):
            f.sub(Cone(a_, b_, groove_r), k=0.04)
    # ---- belly scutes: transverse grooves wherever the underside is in the open
    for i in range(20, len(pts) - 12, 3 if not config.FDM else 4):
        bp = pts[i] + B[i] * rad[i]
        if bp[2] < H + 0.9 or math.hypot(bp[0] - cx, bp[1] - cy) < col_r(bp[2], H) + 0.4:
            continue
        arc = []
        for phi in np.linspace(-1.0, 1.0, 7):
            dv = _n(B[i] * math.cos(phi) + S[i] * math.sin(phi))
            p = f.surface_point(pts[i], dv, t_max=4.0)
            if p is not None:
                arc.append(p)
        for a_, b_ in zip(arc[:-1], arc[1:]):
            f.sub(Cone(a_, b_, config.fdm_pick(0.09, 0.2)), k=0.03)
    # ---- overlapping dorsal scale rows (resin): each scale a low plate tipped back along the body
    if not config.FDM:
        for i in range(24, len(pts) - 14, 4):
            t, sd, b = T[i], S[i], B[i]
            r = rad[i]
            off = 0.5 * ((i // 4) % 2)
            for kk in np.arange(-3.0, 3.01, 1.0):
                phi = (kk + off) * 0.33
                dv = _n(-b * math.cos(phi) + sd * math.sin(phi))
                p = pts[i] + dv * r
                Rs = np.stack([np.cross(dv, t), t, dv], 1) @ rot_matrix(-14, 0, 0)
                f.add(Ellipsoid(p - dv * 0.08 + t * 0.12, (0.34, 0.42, 0.13), Rs), k=0.05)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point(hc, (0, 0, 1), t_max=4.0)
    TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    # ---- column: plinth, fluted shaft with entasis broken in a jagged slant, cracks, ivy, moss
    T0 = H + 0.1
    z_top = H + 1.5 + (29 - CLIMB0) * PITCH - 0.2
    gops = [("add", Box((cx, cy, T0 + 0.6), (R_COL + 1.25, R_COL + 1.25, 0.65), 0.2), 0.0),
            ("add", Box((cx, cy, T0 + 1.45), (R_COL + 0.75, R_COL + 0.75, 0.3), 0.15), 0.1)]  # plinth and step
    zs = np.linspace(T0, z_top + 0.6, 9)
    for z0, z1 in zip(zs[:-1], zs[1:]):  # shaft with entasis, as stacked frustums
        gops.append(("add", Cone((cx, cy, z0), (cx, cy, z1), col_r(z0, H), col_r(z1, H)), 0.1))
    Rb = rot_matrix(18, -10, 0)  # slant break: everything above a tilted plane through z_top - 0.4
    gops.append(("sub", Box(np.array([cx, cy, z_top + 1.0]) + Rb @ np.array([0, 0, 1.6]), (R_COL + 3, R_COL + 3, 3.0), 0.0, Rb), 0.3))
    rng = np.random.default_rng(seed)
    for k in range(6):  # chips off the broken top
        a = rng.uniform(0, 2 * math.pi)
        gops.append(("sub", Sphere((cx + R_COL * math.cos(a), cy + R_COL * math.sin(a), z_top - rng.uniform(0.0, 1.6)), rng.uniform(0.6, 1.1)), 0.2))
    if not config.FDM:
        for k in range(16):  # flutes, following the entasis
            a = 2 * math.pi * k / 16
            c_ = np.array([math.cos(a), math.sin(a), 0.0])
            for z0, z1 in zip(zs[:-1], zs[1:]):
                z0c, z1c = max(z0, T0 + 2.0), min(z1, z_top - 1.8)
                if z1c <= z0c:
                    continue
                q0 = np.array([cx, cy, z0c]) + c_ * col_r(z0c, H)
                q1 = np.array([cx, cy, z1c]) + c_ * col_r(z1c, H)
                gops.append(("sub", Cone(q0, q1, 0.32), 0.05))
    # weathering cracks: jagged lines down the shaft (back and left, where the coils leave stone bare)
    cr = config.fdm_pick(0.16, 0.3)
    for a0, z0, n in ((math.radians(250), z_top - 0.8, 6), (math.radians(20), T0 + 9.5, 5), (math.radians(160), T0 + 6.0, 4)):
        prev = None
        a = a0
        z = z0
        for j in range(n):
            q = np.array([cx + col_r(z, H) * math.cos(a), cy + col_r(z, H) * math.sin(a), z])
            if prev is not None:
                gops.append(("sub", Cone(prev, q, cr), 0.03))
            prev = q
            a += rng.uniform(-0.18, 0.18)
            z -= rng.uniform(0.7, 1.2)
    # ivy: a vine climbing the back of the shaft, with leaves pressed to the stone
    vine = []
    for j in range(16):
        z = T0 + 1.6 + j * 0.85
        a = math.radians(95 + 10 * math.sin(j * 0.9) + 2.5 * j)
        vine.append(np.array([cx + (col_r(z, H) + 0.15) * math.cos(a), cy + (col_r(z, H) + 0.15) * math.sin(a), z]))
    for a_, b_ in zip(vine[:-1], vine[1:]):
        gops.append(("add", Cone(a_, b_, config.fdm_pick(0.32, 0.5), config.fdm_pick(0.3, 0.5)), 0.1))
    for j in range(1, 15, 2):
        p = vine[j]
        rad_out = _n(np.array([p[0] - cx, p[1] - cy, 0.0]))
        tang = np.cross((0, 0, 1.0), rad_out)
        sgn = 1 if j % 4 == 1 else -1
        lc = p + tang * sgn * 0.9 + rad_out * 0.05 + np.array([0, 0, 0.2])
        Rl = np.stack([tang, np.array([0, 0, 1.0]), rad_out], 1) @ rot_matrix(0, 0, sgn * 30)
        gops.append(("add", Ellipsoid(lc, (0.75, 0.95, config.fdm_pick(0.34, 0.52)), Rl), 0.1))
        gops.append(("add", Ellipsoid(lc + Rl @ np.array([0, 0.75, 0.0]), (0.35, 0.45, config.fdm_pick(0.3, 0.5)), Rl), 0.15))  # leaf tip lobe
    # moss: lumpy cushions at the foot of the column and on the plinth step
    for a in (math.radians(120), math.radians(200), math.radians(320)):
        mc = np.array([cx + (R_COL + 0.9) * math.cos(a), cy + (R_COL + 0.9) * math.sin(a), T0 + 1.8])
        nz = Noise3(0.35, seed + int(a * 10))
        gops.append(("add", Displace(Ellipsoid(mc, (1.3, 1.1, config.fdm_pick(0.55, 0.7)), rot_matrix(0, 0, math.degrees(a))),
                                      lambda X, Y, Z, nz=nz: 0.12 * nz(X, Y, Z), 0.12), 0.25))
    dc = np.array([-12.0, 9.0, T0 + 2.0])  # fallen drum on its side
    gops.append(("add", _Cyl(dc, _n(np.array([1.0, 0.6, 0.0])), 2.4, 1.9, 0.25), 0.0))
    gops.append(("sub", Sphere(dc + np.array([1.4, 1.6, 1.8]), 1.1), 0.2))  # chip
    # fallen capital: a square abacus and flaring echinus, lying upside down behind the column
    cc = np.array([11.5, 15.5, T0 + 1.42])
    Rc = rot_matrix(180, 0, 35)  # upside down: abacus on the flags, echinus and necking up
    gops.append(("add", Box(cc + Rc @ np.array([0, 0, 0.9]), (2.6, 2.6, 0.55), 0.15, Rc), 0.0))  # abacus
    gops.append(("add", Cone(cc + Rc @ np.array([0, 0, 0.4]), cc + Rc @ np.array([0, 0, -1.0]), 2.4, 1.8), 0.2))  # echinus
    gops.append(("add", Cone(cc + Rc @ np.array([0, 0, -1.0]), cc + Rc @ np.array([0, 0, -1.6]), 1.85, 1.8), 0.05))  # necking
    gops.append(("sub", Sphere(cc + Rc @ np.array([2.4, 2.2, 1.2]), 1.0), 0.2))  # broken corner
    # rubble: squarish blocks with chipped corners
    for (x, y, sx_, sy_, sz_, yaw) in [(-17.0, 3.0, 1.6, 1.2, 0.9, 20), (-6.0, 17.5, 1.3, 1.0, 0.8, -35),
                                       (17.5, 4.5, 1.1, 0.9, 0.7, 50), (-15.5, -12.5, 0.9, 0.8, 0.6, 10)]:
        Rr = rot_matrix(0, 0, yaw)
        bc = np.array([x, y, T0 + sz_ - 0.1])
        gops.append(("add", Box(bc, (sx_, sy_, sz_), 0.25, Rr), 0.15))
        gops.append(("sub", Sphere(bc + Rr @ np.array([sx_, sy_, sz_]), 0.6), 0.15))
    for (x, y, r) in [(-15.0, -6.0, 0.9), (16.0, 10.0, 0.8), (-4.0, -18.0, 0.7), (6.0, 18.0, 0.6), (-9.0, 15.0, 0.55)]:
        gops.append(("add", Ellipsoid((x, y, H), (r, r * 0.85, r * 0.6), rot_matrix(0, 0, x * 13)), 0.2))
    sk = np.array([-11.0, -12.0, T0 + 0.25])  # shed skin: a flattened crumpled strip
    for k in range(6):
        q = sk + np.array([1.2 * k, 0.6 * math.sin(k * 1.3), 0])
        gops.append(("add", Ellipsoid(q, (0.9, 0.75, config.fdm_pick(0.3, 0.5)), rot_matrix(0, 0, 20 * k)), 0.3))
    # a victim's round shield, dropped face-up and tilted on the rubble: rim, boss, planks
    shc = np.array([-16.0, -4.5, T0 + 1.2])
    Rsh = rot_matrix(-14, 18, 0)
    nsh = Rsh @ np.array([0, 0, 1.0])
    th = config.fdm_pick(0.35, 0.55)
    gops.append(("add", _Cyl(shc, nsh, 3.4, th, 0.1), 0.0))
    for a_ in np.linspace(0, 2 * math.pi, 24, endpoint=False):  # rim
        p0 = shc + Rsh @ np.array([3.25 * math.cos(a_), 3.25 * math.sin(a_), 0.0])
        p1 = shc + Rsh @ np.array([3.25 * math.cos(a_ + 2 * math.pi / 24), 3.25 * math.sin(a_ + 2 * math.pi / 24), 0.0])
        gops.append(("add", Cone(p0, p1, config.fdm_pick(0.42, 0.6)), 0.05))
    gops.append(("add", Sphere(shc + nsh * 0.2, 1.05), 0.15))  # boss
    for k in (-2, -1, 1, 2):  # plank seams
        a_ = shc + Rsh @ np.array([k * 1.1, -2.9, th])
        b_ = shc + Rsh @ np.array([k * 1.1, 2.9, th])
        gops.append(("sub", Cone(a_, b_, config.fdm_pick(0.1, 0.2)), 0.02))
    # a dropped torch: a haft with a pitch-wrapped head, the bands as grooves
    tc0, tc1 = np.array([3.0, -18.5, T0 + 0.55]), np.array([9.5, -15.0, T0 + 0.6])
    gops.append(("add", Cone(tc0, tc1, rh(0.5), rh(0.45)), 0.05))
    ta = _n(tc1 - tc0)
    hc_t = tc1 + ta * 1.0
    gops.append(("add", Ellipsoid(hc_t + np.array([0, 0, 0.3]), (0.95, 1.5, 0.9), np.stack([np.cross(ta, (0, 0, 1.0)), ta, (0, 0, 1.0)], 1)), 0.2))
    for k in (-1, 0, 1):
        q = hc_t + ta * (0.6 * k) + np.array([0, 0, 0.3])
        gops.append(("sub", _Cyl(q, ta, 1.2, config.fdm_pick(0.08, 0.15), 0.02), 0.02))
        gops.append(("add", _Cyl(q, ta, 0.82, config.fdm_pick(0.1, 0.18), 0.02), 0.02))
    gf = field_from_ops(gops, config.vox(0.11), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + gf.to_manifold() + m_body


def measure_height(m):
    """Top of the reared head above the base top."""
    return TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/constrictor_snake.py",
#  "items": [
#   {"id": "detail:constrictor_snake", "name": "Constrictor Snake", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/constrictor_snake.jpg", "hp": 13, "armor_class": 12, "challenge": 0.25, "stat_block": "Constrictor Snake (SRD 5.1)", "engraved": "HP 13",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["forest", "jungle", "swamp", "water"],
#     "features": ["belly scutes", "coils", "fangs", "forked tongue", "saddle pattern", "scales"],
#     "gear": ["column", "shield", "torch"],
#     "pose": ["coiled round a column, reared"],
#     "race": ["constrictor snake"],
#     "role": ["grappler"],
#     "weapons": ["bite", "constrict"]}}
#  ]}
# ///
