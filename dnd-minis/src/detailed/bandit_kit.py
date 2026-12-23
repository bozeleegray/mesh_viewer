"""Realism kit for the bandits (Bandit (daggers), Bandit (crossbow), Bandit Captain): human anatomy under
the clothes, a naturalistic face, knuckled gripping hands and cut leather boots. It is a layer over the
clothed human kit (`human.py`), posed from the same joint dict J (`human.solve_pose`), and leaves that
kit unchanged for its other importers.

- arms: three-headed deltoid, biceps and triceps, an olecranon at the elbow, brachioradialis and flexor
  mass tapering to a flattened wrist; under a sleeve every muscle is inflated by the sleeve factor and
  softened, so the cloth reads as cloth over an arm rather than as a tube.
- legs: quadriceps with the teardrop of the vastus medialis above the knee, hamstrings behind, a
  kneecap rather than a ball knee, a calf that bulges behind the upper shin and a slim ankle.
- torso: the human torso plus a sloping trapezius from the neck to each shoulder, a narrower neck with
  the sternocleidomastoid cords and an Adam's apple.
- head: an adult skull with a narrower cranium, temples, a brow ridge with a glabella notch, almond eyes
  set in sockets under the brow with upper and lower lids, a nose with bridge, tip and nostril wings,
  cheekbones, nasolabial folds, philtrum, separate upper and lower lips, a mandible with its angle under
  the ear and a defined chin; ears with a helix rim, a hollow concha and a lobe.
- hands: four three-segment fingers wrapped round a grip (knuckles, finger joints, nails) with the thumb
  over the index finger; an open, relaxed hand for pointing; FDM mode uses three thicker fingers.
- boots: heel block, instep, a tapered toe, a stitched welt and sole, a shaft with a fold at the ankle
  and an optional turned-down cuff.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Box, Cone, Ellipsoid, Sphere, frame, rot_matrix
from detailed.canine import _basis, _n, _tip

V3 = lambda *a: np.array(a, float)


def _perp(d, axis):
    a = _n(axis)
    d = np.asarray(d, float)
    return _n(d - a * (d @ a))


def seg_ell(a, b, t, radii, off=(0, 0, 0), up=(0, -1, 0)):
    """Ellipsoid along segment a-b at fraction t; radii (side, toward `up`, along the segment)."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    u, v, w = frame(b - a, up=_perp(up, b - a))
    return Ellipsoid(a + (b - a) * t + np.asarray(off, float), np.asarray(radii, float), np.stack([u, v, w], 1))


# ------------------------------------------------------------------ body
def torso_extra_ops(J):
    """Trapezius slopes, neck cords and Adam's apple; to add after human.torso_ops."""
    s, Rc = J["s"], J["Rc"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    neck = J["neck"]
    up = Rc @ V3(0, 0, 1)
    fwd = Rc @ V3(0, -1, 0)
    ops = []
    for sx in (-1, 1):
        sh = J[("sh", sx)]
        # trapezius: a sloping wedge from the side of the neck to the top of the shoulder
        ops.append(("add", Cone(neck + Rc @ (V3(sx * 0.55, 0.35, -0.1) * s), sh + up * 0.55 * s + Rc @ (V3(-sx * 0.4, 0.2, 0) * s),
                                0.85 * s, 0.75 * s), 0.6 * s))
        # sternocleidomastoid: from behind the ear down to the top of the sternum
        ear = J["head"] + J["Rh"] @ (V3(sx * 1.45, 0.25, -1.2) * J["hs"])
        ops.append(("add", Cone(ear, Pc((sx * 0.3, -0.95, 2.75)), 0.36 * s, 0.3 * s), 0.3 * s))
    ops.append(("add", Ellipsoid(neck + fwd * 0.75 * s - up * 0.15 * s + J["Rh"] @ V3(0, -0.15, 0.6) * s, V3(0.26, 0.24, 0.36) * s, Rc), 0.18 * s))
    return ops


def arm_ops(J, sx, sleeve=1.15, bare_forearm=False):
    """Arm from the shoulder to the wrist with modelled muscle groups (see module notes)."""
    s = J["s"]
    S, E, W = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
    ua, fa = E - S, W - E
    fl_u = _perp(fa, ua)  # flexion side of the upper arm (toward the forearm)
    fl_f = _perp(-ua, fa)  # flexion side of the forearm
    out_f = _n(np.cross(fa, fl_f)) * sx
    fwd = V3(0, -1, 0)
    m = 1.0 + 0.7 * (sleeve - 1.0)  # muscles under cloth: less inflated than the old tube sleeves
    mf = 1.0 if bare_forearm else m
    kk = 1.0 + 0.6 * (m - 1.0)  # looser cloth: softer blends
    sm = lambda r: np.asarray(r, float) * s * m
    ops = [("add", Cone(S, E, 0.98 * s * m, 0.74 * s * m), 0.45 * kk),
           ("add", Sphere(E, 0.74 * s * m), 0.3 * kk),
           ("add", Cone(E, W, 0.8 * s * mf, 0.5 * s * (1.0 + 0.5 * (mf - 1))), 0.35 * kk),
           ("add", seg_ell(S, E, 0.12, sm((1.08, 1.08, 1.3))), 0.45 * kk),  # deltoid, middle head
           ("add", seg_ell(S, E, 0.2, sm((0.75, 0.7, 1.25)), fwd * 0.55 * s), 0.35 * kk),  # deltoid, front head
           ("add", seg_ell(S, E, 0.2, sm((0.75, 0.7, 1.25)), -fwd * 0.55 * s), 0.35 * kk),  # deltoid, rear head
           ("add", seg_ell(S, E, 0.56, sm((0.78, 0.8, 1.35)), fl_u * 0.32 * s, up=fl_u), 0.35 * kk),  # biceps
           ("add", seg_ell(S, E, 0.45, sm((0.8, 0.8, 1.7)), -fl_u * 0.3 * s, up=fl_u), 0.4 * kk),  # triceps
           ("add", Sphere(E - fl_u * 0.45 * s * m, 0.48 * s * m), 0.25 * kk),  # olecranon
           ("add", seg_ell(E, W, 0.22, np.asarray((0.82, 0.78, 1.25)) * s * mf, (out_f * 0.3 + fl_f * 0.2) * s, up=fl_f), 0.35 * kk),  # brachioradialis
           ("add", seg_ell(E, W, 0.3, np.asarray((0.78, 0.72, 1.45)) * s * mf, (-out_f * 0.22 + fl_f * 0.12) * s, up=fl_f), 0.35 * kk),  # flexors
           ("add", seg_ell(E, W, 0.92, np.asarray((0.6, 0.42, 0.6)) * s, up=fl_f), 0.25)]  # flattened wrist
    return ops


def leg_ops(J, sx, trouser=1.06):
    """Leg from the hip to the ankle: quadriceps, vastus medialis, hamstrings, kneecap, calf."""
    s = J["s"]
    Hp, K, A = J[("hip", sx)], J[("knee", sx)], J[("ankle", sx)]
    th, sh = K - Hp, A - K
    toe = J[("toe", sx)]
    fwd_t = _perp(toe, th)  # front of the thigh (the knee points along the toe)
    fwd_s = _perp(toe, sh)
    inner = _perp(V3(-sx, 0, 0), th)
    m = trouser
    sm = lambda r: np.asarray(r, float) * s * m
    return [("add", Cone(Hp, K, 1.55 * s * m, 0.95 * s * m), 0.55),
            ("add", seg_ell(Hp, K, 0.42, sm((1.3, 1.25, 2.55)), fwd_t * 0.32 * s, up=fwd_t), 0.55),  # quadriceps
            ("add", seg_ell(Hp, K, 0.8, sm((0.62, 0.6, 0.95)), (fwd_t * 0.32 + inner * 0.45) * s, up=fwd_t), 0.35),  # vastus medialis
            ("add", seg_ell(Hp, K, 0.5, sm((1.15, 1.05, 2.3)), -fwd_t * 0.38 * s, up=fwd_t), 0.5),  # hamstrings
            ("add", Sphere(K, 0.9 * s * m), 0.4),
            ("add", Ellipsoid(K + fwd_s * 0.62 * s * m + _n(sh) * 0.1 * s, sm((0.52, 0.4, 0.55)), np.stack(frame(sh, up=fwd_s), 1)), 0.25),  # kneecap
            ("add", Cone(K, A, 0.92 * s * m, 0.62 * s), 0.4),
            ("add", seg_ell(K, A, 0.3, sm((0.98, 0.92, 1.75)), -fwd_s * 0.38 * s, up=fwd_s), 0.45),  # calf
            ("add", seg_ell(K, A, 0.86, V3(0.62, 0.6, 0.85) * s, -fwd_s * 0.12 * s, up=fwd_s), 0.3)]  # Achilles / slim ankle


def boot_ops(J, sx, ground, top=0.45, cuff=True, sole_fdm=0.16):
    """Cut leather boot; sole_fdm: half thickness (x scale) of the sole in FDM mode. Returns (body ops, detail ops)."""
    s = J["s"]
    K, A = J[("knee", sx)], J[("ankle", sx)]
    f = J[("toe", sx)]
    f = _n(V3(f[0], f[1], 0.0))
    sd = np.cross(f, V3(0, 0, 1))
    M = _basis(V3(0, 0, 1), f)  # columns: side, forward, up
    at = lambda p, z: V3(p[0], p[1], ground + z * s)
    tp = A + (K - A) * top
    body = [("add", Cone(A - (tp - A) * 0.05, tp, 0.8 * s, 0.98 * s), 0.25),  # shaft
            ("add", Ellipsoid(at(A - f * 0.4 * s, 0.95), V3(0.78, 0.88, 0.95) * s, M), 0.35),  # heel
            ("add", Cone(A - V3(0, 0, 0.25 * s), at(A + f * 1.75 * s, 0.78), 0.85 * s, 0.68 * s), 0.4),  # instep
            ("add", Ellipsoid(at(A + f * 1.45 * s, 0.58), V3(0.9, 1.55, 0.6) * s, M), 0.35),  # ball of the foot
            ("add", Ellipsoid(at(A + f * 2.45 * s + sd * 0.08 * s, 0.5), V3(0.72, 0.8, 0.48) * s, M), 0.3)]  # tapered toe
    det = []
    sole_c = at(A + f * 1.0 * s, 0.16)
    st = config.fdm_pick(0.16, sole_fdm)
    det.append(("add", Box(sole_c + f * 0.2 * s + V3(0, 0, 0.5 * (st - 0.16) * s), V3(0.98, 2.15, st) * s, 0.12 * s, M), 0.06))  # sole
    det.append(("add", Box(at(A - f * 0.45 * s, 0.32), V3(0.75, 0.62, 0.3) * s, 0.12 * s, M), 0.05))  # heel block
    # welt groove round the foot
    pts = [at(A + f * (1.0 + 2.0 * math.sin(q)) * s + sd * 0.95 * math.cos(q) * s * (0.85 if math.sin(q) > 0.6 else 1.0), 0.38)
           for q in np.radians(np.arange(-60, 241, 20))]
    for a, b in zip(pts[:-1], pts[1:]):
        det.append(("sub", Cone(a, b, 0.065 * s), 0.03))
    # slouch folds round the shaft above the ankle
    for k, z in enumerate((0.2, 0.42, 0.66)):
        c0 = A + (tp - A) * z
        a0 = math.radians(25 + 70 * k)
        for sg in (-1, 1):
            d0 = math.cos(a0) * f + sg * math.sin(a0) * sd
            d1 = math.cos(a0 + 1.0) * f + sg * math.sin(a0 + 1.0) * sd
            det.append(("sub", Cone(c0 + d0 * 0.88 * s, c0 + d1 * 0.9 * s + V3(0, 0, 0.18 * s), 0.07 * s), 0.05))
    if cuff:
        body.append(("add", Cone(tp - (tp - A) * 0.16, tp + (tp - A) * 0.04, 1.12 * s, 1.2 * s), 0.1))
    return body, det


# ------------------------------------------------------------------ head and face
def head_ops(J, masked=False, hair="short", jaw=1.0, age=0.0, ears=True):
    """Naturalistic adult head. Returns (body ops, detail ops, P) with P(local) -> world."""
    s = J["hs"]
    C, R = J["head"], J["Rh"]
    P = lambda q: C + R @ (np.asarray(q, float) * s)
    E = lambda q, r, rr=None: Ellipsoid(P(q), np.asarray(r, float) * s, R if rr is None else R @ rr)
    body = [("add", E((0, 0.3, 0.2), (1.82, 2.2, 2.15)), 0.0),  # cranium
            ("add", E((0, -0.95, -0.65), (1.42, 1.35, 1.45)), 0.6),  # midface
            ("add", E((0, -1.92, 0.42), (1.3, 0.36, 0.3)), 0.3),  # brow ridge
            ("add", E((0, -1.85, -1.95), (0.62 * jaw, 0.45, 0.5)), 0.35)]  # chin
    for sx in (-1, 1):
        body.append(("add", Cone(P((sx * 1.3, 0.15, -0.95)), P((sx * 1.2 * jaw, -0.55, -1.85)), 0.5 * s, 0.48 * s), 0.35))  # ramus
        body.append(("add", Cone(P((sx * 1.2 * jaw, -0.55, -1.85)), P((sx * 0.5, -1.72, -2.05)), 0.48 * s, 0.4 * s), 0.35))  # jaw line
        body.append(("add", E((sx * 1.0, -1.55, -0.45), (0.58, 0.55, 0.38), rot_matrix(0, 0, -sx * 20)), 0.3))  # cheekbone
    det = []
    det.append(("sub", Sphere(P((0, -2.32, 0.42)), 0.2 * s), 0.12))  # glabella notch
    for sx in (-1, 1):
        det.append(("sub", E((sx * 1.62, -0.75, 0.75), (0.32, 0.8, 0.6)), 0.3))  # temple
        det.append(("sub", E((sx * 0.62, -2.12, 0.0), (0.46, 0.34, 0.3)), 0.12))  # eye socket under the brow
        det.append(("add", Sphere(P((sx * 0.62, -1.9, -0.03)), 0.31 * s), 0.03))  # eyeball, filling the opening between the lids
        if not config.FDM:  # lids: below the FDM minimum feature, dropped there
            # lids frame an open eye: the upper lid sits high on the eyeball with its crease under the
            # brow, the lower lid low, so a band of eyeball shows between them instead of a shut slit
            det.append(("add", E((sx * 0.62, -2.0, 0.22), (0.4, 0.19, 0.1), rot_matrix(14, 0, 0)), 0.05))  # upper lid
            det.append(("add", E((sx * 0.62, -1.96, -0.27), (0.33, 0.13, 0.07)), 0.06))  # lower lid
            det.append(("sub", E((sx * 0.62, -2.13, 0.36), (0.36, 0.1, 0.05)), 0.04))  # lid crease
        if ears:
            det += ear_ops(P, R, s, sx)
    # nose: bridge, tip and (if visible) nostril wings
    det.append(("add", Cone(P((0, -2.15, 0.2)), P((0, -2.55, -0.72)), 0.2 * s, 0.27 * s), 0.12))
    det.append(("add", Sphere(P((0, -2.6, -0.78)), 0.27 * s), 0.1))
    if not masked:
        for sx in (-1, 1):
            det.append(("add", E((sx * 0.3, -2.36, -0.86), (0.2, 0.22, 0.17)), 0.08))  # nostril wing
            det.append(("sub", Sphere(P((sx * 0.17, -2.5, -1.02)), 0.09 * s), 0.03))  # nostril
            det.append(("sub", Cone(P((sx * 0.48, -2.28, -0.82)), P((sx * 0.68, -2.1, -1.45)), 0.07 * s), 0.05))  # nasolabial fold
        det.append(("sub", Cone(P((0, -2.42, -1.08)), P((0, -2.36, -1.27)), 0.07 * s), 0.04))  # philtrum
        lt = config.fdm_pick(1.0, 1.6)  # FDM: fuller lips that stay above the minimum feature
        det.append(("add", E((0, -2.22, -1.34), (0.5, 0.2, 0.11 * lt)), 0.05 * lt))  # upper lip
        det.append(("add", E((0, -2.16, -1.56), (0.42, 0.2, 0.14 * lt)), 0.05 * lt))  # lower lip
        det.append(("sub", Cone(P((-0.52, -2.3, -1.45)), P((0.52, -2.3, -1.45)), 0.06 * s), 0.03))  # mouth line
        det.append(("sub", E((0, -2.1, -1.83), (0.35, 0.12, 0.08)), 0.06))  # mentolabial groove
        if age > 0:
            for sx in (-1, 1):  # crow's feet and a deeper fold under the eye
                for dz in (-0.1, 0.08):
                    det.append(("sub", Cone(P((sx * 1.05, -1.82, dz)), P((sx * 1.35, -1.55, dz - 0.12)), 0.05 * s), 0.03))
    if hair == "short":
        body.append(("add", E((0, 0.45, 0.55), (1.92, 2.25, 2.0)), 0.3))
    return body, det, P


def ear_ops(P, R, s, sx):
    """Ear: a flat shell with a rolled helix rim, a hollow concha and a lobe."""
    c = (sx * 1.78, 0.3, -0.4)
    Re = R @ rot_matrix(0, 0, -sx * 20)
    t = config.fdm_pick(0.26, 0.5)
    ops = [("add", Ellipsoid(P(c), V3(t, 0.5, 0.78) * s, Re), 0.12)]
    rim = [P((sx * (1.82 + 0.1 * math.cos(a) ** 2), 0.3 + 0.48 * math.sin(a), -0.35 + 0.72 * math.cos(a))) for a in np.radians(np.arange(-20, 200, 22))]
    for a, b in zip(rim[:-1], rim[1:]):
        ops.append(("add", Cone(a, b, config.r_feature(0.12 * s)), 0.05))
    ops.append(("add", Sphere(P((sx * 1.85, 0.38, -1.1)), config.r_feature(0.2 * s)), 0.08))  # lobe
    if not config.FDM:
        ops.append(("sub", Ellipsoid(P((sx * 2.0, 0.22, -0.45)), V3(0.14, 0.24, 0.3) * s, Re), 0.05))  # concha
    return ops


def hair_strands(J, P, n=14, depth=0.07, front=-0.3, seed=1):
    """Shallow grooves combed back over a short-haired scalp. Returns detail ops."""
    s = J["hs"]
    rng = np.random.default_rng(seed)
    det = []
    for i in range(n):
        a = math.radians(-150 + 300 * i / max(n - 1, 1)) + rng.uniform(-0.08, 0.08)
        pts = []
        for u in np.linspace(0, 1, 5):
            th = math.radians(55 - 95 * u)  # from the hairline over the crown to the nape
            r = 2.25
            pts.append(P((math.sin(a) * r * math.cos(th) * 0.86, front + 0.4 + r * math.sin(-th + 0.2) * 0.9 + 0.5, 0.55 + r * math.cos(th) * 0.95 * math.cos(a * 0.3))))
        for p0, p1 in zip(pts[:-1], pts[1:]):
            det.append(("sub", Cone(p0, p1, depth * s), 0.04))
    return det


def mask_ops(J, P, top=-0.2):
    """Cloth face mask (with head_ops(masked=True)): the shape of human.mask_ops, but folded the way cloth
    tied over a face falls. The cloth hangs from the bridge of the nose, so the folds run diagonally
    from under the nose tip to the jaw (a V either side), and loose cloth sags in a shallow loop under
    the chin. The old horizontal folds sat at mouth height and read as a grinning mouth."""
    from detailed.human import mask_ops as _mask, tube_ops
    s = J["hs"]
    ops, _ = _mask(J, P, top=top, folds=0)
    cy, rr, cz, rz = -0.68, 1.9, -1.15, 1.8  # cloth ellipsoid of human.mask_ops (local head units)

    def on_cloth(a, z, out=0.03):  # point on the cloth at angle a round the face, height z
        f = math.sqrt(max(0.05, 1.0 - ((z - cz) / rz) ** 2))
        return P((math.sin(a) * 1.92 * f, cy - math.cos(a) * (rr * f + out), z))

    det = []
    rs = 1.0
    folds = ((0.18, -0.85, 0.95, -2.05, 0.085), (0.12, -1.3, 0.55, -2.15, 0.07))
    for sx in (-1, 1):
        # main diagonal fold from beside the nose tip down and out to the jaw, and a shorter one inside it
        # (FDM: the main fold only; the grooves leave ridges between them under the FDM minimum)
        for a0, z0, a1, z1, r in folds[:config.fdm_pick(2, 1)]:
            pts = [on_cloth(sx * (a0 + (a1 - a0) * u), z0 + (z1 - z0) * u - 0.12 * math.sin(math.pi * u)) for u in np.linspace(0, 1, 6)]
            rad = [r * s * rs * q for q in (0.4, 0.85, 1.0, 1.0, 0.8, 0.45)]
            det += [("sub",) + d[1:] for d in tube_ops(pts, rad, k=0.05 * s)]
    for k, (z, w) in enumerate(((-2.0, 0.7),)):  # a slack loop under the chin (a second, lower one cut the mask's bottom edge thin)
        pts = [on_cloth(a, z - 0.22 * math.cos(a * 1.6)) for a in np.linspace(-w, w, 7)]
        rad = [0.075 * s * rs * (0.45 + 0.55 * math.cos(a * 1.6 / w * 0.9)) for a in np.linspace(-w, w, 7)]
        det += [("sub",) + d[1:] for d in tube_ops(pts, rad, k=0.05 * s)]
    return ops, det


# ------------------------------------------------------------------ hands
def grip_ops(c, axis, out, rh, s=1.0, thumb_end=1, a1=245.0, nails=True):
    """Human hand gripping a haft of radius rh at c: back of the hand toward `out`, three-segment fingers
    wrapped round the haft (four on resin, three thicker ones on FDM) with knuckles, joints and nails,
    the thumb over the index finger at the `thumb_end` (+1 / -1 along axis) end. Returns ops."""
    c = np.asarray(c, float)
    u, v, w = frame(axis, up=out)
    nf = config.fdm_pick(4, 3)
    rf = config.fdm_pick(0.27, 0.5) * max(s, 0.9)
    sp = config.fdm_pick(0.52, 0.92) * s
    Mh = np.stack([u, v, w], 1)
    ops = [("add", Ellipsoid(c + v * (rh + 0.42 * s), V3(0.72, 0.42, nf * sp * 0.55 + 0.15) * s, Mh), 0.25 * s),  # back of the hand
           ("add", Ellipsoid(c + v * (rh + 0.2 * s) - w * thumb_end * 0.1 * s + u * 0.35 * s, V3(0.55, 0.5, 0.85) * s, Mh), 0.25 * s)]  # heel of the palm
    rr = rh + rf * 0.92
    ring = lambda z, a, r=rr: c + w * z + r * (math.cos(a) * v + math.sin(a) * u)
    for kf in range(nf):
        z = (kf - (nf - 1) / 2) * sp
        ln = 1.0 - 0.08 * abs(kf - (nf - 1) / 2 + 0.5 * thumb_end)  # outer fingers a touch shorter
        a0, j1, j2, ae = (math.radians(q) for q in (-35, 55, 140, a1 * ln))
        ops.append(("add", Sphere(ring(z, a0, rr + 0.1 * s), rf * 1.18), 0.08 * s))  # knuckle
        for p, q in ((a0, j1), (j1, j2), (j2, ae)):
            ops.append(("add", Cone(ring(z, p), ring(z, q), rf), 0.05 * s))
        for q in (j1, j2):
            ops.append(("add", Sphere(ring(z, q, rr + 0.03 * s), rf * 1.08), 0.04 * s))  # finger joints
        if nails and not config.FDM:
            tp = ring(z, ae, rr + rf * 0.6)
            ops.append(("add", Sphere(tp, 0.12 * s), 0.04))
        if not config.FDM:  # extensor tendon over the back of the hand
            ops.append(("add", Cone(c + v * (rh + 0.75 * s) - w * thumb_end * 0.6 * s + w * z * 0.4, ring(z, a0, rr + 0.22 * s), 0.08 * s), 0.06))
    zt = thumb_end * ((nf - 1) / 2 * sp + 0.25 * s)
    t0 = c + v * (rh + 0.3 * s) + u * (rh + 0.35 * s) + w * (zt - thumb_end * 0.4 * s)
    t1 = c + v * 0.05 * s - u * (rh + 0.35 * s) + w * (zt + thumb_end * 0.1 * s)
    ops.append(("add", Ellipsoid(c + v * (rh + 0.15 * s) + u * (rh + 0.35 * s) + w * (zt - thumb_end * 0.85 * s), V3(0.42, 0.38, 0.6) * s, Mh), 0.15 * s))  # thumb pad
    ops.append(("add", Cone(t0, t1, 0.3 * s, config.r_feature(0.25 * s)), 0.1 * s))  # thumb over the index finger
    ops.append(("add", Sphere((t0 + t1) / 2 + _n((t0 + t1) / 2 - c) * 0.08 * s, 0.28 * s), 0.05 * s))  # thumb joint
    return ops


def open_hand_ops(c, fwd, palm, s=1.0, curl=0.35, spread=0.12):
    """Relaxed open hand: fingers along fwd, slightly curled toward the palm; thumb apart."""
    f = _n(fwd)
    pn = _perp(palm, f)
    sd = np.cross(pn, f)
    c = np.asarray(c, float)
    M = np.stack([sd, pn, f], 1)
    ops = [("add", Ellipsoid(c, V3(0.82, 0.34, 0.85) * s, M), 0.18 * s)]
    rf = config.fdm_pick(0.2, 0.5) * s
    nf = config.fdm_pick(4, 3)
    for i in range(nf):
        x = (-0.54 + 1.08 * i / max(nf - 1, 1)) * s
        ln = (1.0 - 0.15 * abs(i - 1.2)) * s
        a = c + sd * x + f * 0.75 * s
        dirv = _n(f + sd * (x / s) * spread)
        b = a + dirv * 0.55 * ln + pn * 0.08 * s
        cc = b + _n(dirv + pn * curl) * 0.45 * ln
        d = cc + _n(dirv + pn * curl * 2.2) * 0.35 * ln
        ops += [("add", Cone(a, b, rf * 1.05, rf), 0.06 * s), ("add", Cone(b, cc, rf, rf * 0.95), 0.04 * s),
                ("add", Cone(cc, d, rf * 0.95, rf * 0.85), 0.04 * s), ("add", Sphere(a, rf * 1.15), 0.05 * s)]
    t0 = c - sd * 0.62 * s + pn * 0.12 * s
    t1 = t0 - sd * 0.45 * s + f * 0.55 * s + pn * 0.32 * s
    ops += [("add", Cone(t0, t1, 0.28 * s, 0.24 * s), 0.1 * s), ("add", Cone(t1, t1 + _n(f + pn * 0.6) * 0.5 * s, 0.24 * s, rf), 0.05 * s)]
    return ops


# ------------------------------------------------------------------ clothing cues
def garment_ops(J, chest=1.0):
    """Cloth laid over the torso: fills the hollows between the pectorals and over the sternum and
    spine so a jerkin or coat reads as a garment hanging from the chest, not as bare muscle."""
    s, Rc = J["s"], J["Rc"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    return [("add", Ellipsoid(Pc((0, -0.35, -0.2)), V3(3.15 * chest, 2.45 * chest, 3.0) * s, Rc), 1.0 * s),
            ("add", Ellipsoid(Pc((0, 0.5, -0.4)), V3(3.0, 2.2, 3.1) * s, Rc), 1.0 * s)]


def garment_details(f, J, seams=True, back_folds=4):
    """Armhole seams round both shoulders, a yoke seam across the shoulder blades and soft vertical
    drape folds down the back (applied directly to the field)."""
    from detailed.human import surface_ring
    s, Rc = J["s"], J["Rc"]
    up_c, fwd_c = Rc @ V3(0, 0, 1), Rc @ V3(0, -1, 0)
    rs = config.r_feature(0.1 * s)
    if seams:
        for sx in (-1, 1):
            sh, el = J[("sh", sx)], J[("elbow", sx)]
            c0 = sh + (el - sh) * 0.06 + Rc @ V3(-sx * 0.25, 0, 0) * s
            ring = surface_ring(f, c0, el - sh, up_c, 0.0, n=20, t_max=3.5)
            for a, b in zip(ring, ring[1:] + ring[:1]):
                if np.linalg.norm(b - a) < 1.2 * s:
                    f.add(Cone(a, b, rs), k=0.05 * s)
        yoke = surface_ring(f, J["chest"] + up_c * 1.2 * s, up_c, -fwd_c, 0.0, n=11, arc=(-1.1, 1.1), t_max=7.0)
        for a, b in zip(yoke[:-1], yoke[1:]):
            f.add(Cone(a, b, rs), k=0.05 * s)
    for i in range(back_folds):
        x = (i - (back_folds - 1) / 2) * 1.1
        pts = []
        for z in np.linspace(0.6, -3.6, 6):
            q = f.surface_point(J["chest"] + Rc @ V3(x * 0.6, 0, z) * s, Rc @ _n(V3(x * 0.18, 1.0, 0)), t_max=7.0)
            if q is not None:
                pts.append(q)
        for k, (a, b) in enumerate(zip(pts[:-1], pts[1:])):
            r = 0.07 + 0.05 * k / max(len(pts) - 2, 1)
            f.sub(Cone(a, b, r * s), k=0.12 * s)
