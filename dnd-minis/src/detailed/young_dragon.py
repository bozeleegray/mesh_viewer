"""Young Green Dragon (#74), Large, 50 mm base: the dragon rears up on its hind legs, forelimbs
clutching the top of a boulder in front of it, neck raised in an S-curve, jaws open in a roar and
wings half-spread in a V behind it. The tail sweeps down and curls round the back of the base,
ending in a spade.

Head: long snout with a nasal ridge and flared nostrils, heavy brow ridges, sunken eyes, two swept
horns with growth rings, cheek horns, a crest of spikes on the skull, fan frills behind the jaw and a
chin frill, open jaws with rows of teeth and a forked tongue. Body: overlapping-scale texture over the
hide (finer on the head, neck and limbs), transverse belly plates from the throat to the groin,
dorsal spines from the head to the tail tip. Wings: arm and four finger bones, membrane at least
0.8 mm thick (1.1 mm with --fdm) billowing between the fingers, with fold creases and a scalloped
trailing edge. Four clawed feet: the hind feet grip the rocky base, the forefeet the boulder.

Realism pass: the trunk, neck and tail are one seamless tube (exact round cones, no blend bulge every
sample); legs, fingers, toes and wing bones are seamless limbs swept through their joints, swelling a little
at knees, hocks and knuckles instead of joint balls; the belly scutes are shingled toward the tail with
edges bowed into a shallow chevron, each a little uneven; the wing fold creases are single tapering ridges.

Conventions: millimetres, Z up, the dragon faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, Sphere, rot_matrix
from detailed.canine import FlatCone, _basis, _n, _smoothstep, _tip, capsule_weight
from detailed.membrane import bezier, membrane_ops, polyline
from detailed.parts import bezier_tube_ops
from detailed.undead import Tube, tube_chunks

META = {"name": "Young Green Dragon", "diam": 50.0, "size": "L", "height": 36.0, "color": (96, 122, 86)}
TAGS = {"category": "monster", "race": "young green dragon", "creature_type": "dragon", "role": "dragon",
        "weapons": [], "gear": ["boulder"], "armor": "none", "features": ["horns", "open mouth", "scales", "wings",
        "claws", "tail", "spines"], "pose": "rearing"}
HEAD_TOP = None


# ------------------------------------------------------------------ curves
def catmull(pts, n_per=6):
    """Centripetal-free (uniform) Catmull-Rom through pts; returns a dense (N, 3) array."""
    P = np.asarray(pts, float)
    P = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    out = []
    for i in range(1, len(P) - 2):
        p0, p1, p2, p3 = P[i - 1], P[i], P[i + 1], P[i + 2]
        for t in np.linspace(0, 1, n_per, endpoint=False):
            t2, t3 = t * t, t * t * t
            out.append(0.5 * (2 * p1 + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2
                              + (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    out.append(P[-2])
    return np.asarray(out)


def tube_ops(pts, radii, k=0.3, joint_k=None):
    """Tapered tube through dense points pts with per-point radii."""
    ops = []
    for i in range(len(pts) - 1):
        ops.append(("add", Cone(pts[i], pts[i + 1], radii[i], radii[i + 1]), k if joint_k is None or i == 0 else joint_k))
    return ops


def limb_tube(joints, radii, n_per=6, swell=()):
    """Seamless limb through its joints (realism pass): a Catmull-Rom spline through the joints swept by
    exact round cones, the radius eased between the joint radii, with optional (u, extra) swellings for
    knuckles, so there is no joint ball or crease between segments."""
    Q = catmull(joints, n_per)
    m = len(Q) - 1
    knots = np.linspace(0.0, 1.0, len(joints))
    us = np.linspace(0.0, 1.0, m + 1)
    rs = np.interp(us, knots, radii)
    for u0, extra in swell:
        rs = rs + extra * np.exp(-((us - u0) / 0.06) ** 2)
    return Tube(Q, list(rs), exact=True)


def arclen(P):
    return np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))]


# ------------------------------------------------------------------ spine
def spine(H):
    """Spine from the back of the head to the tail tip: dense points, radii, arc length, tangents."""
    Z = lambda x, y, z: (x, y, H + z)
    ctrl = [Z(0, -5.0, 31.2), Z(0, -3.3, 29.0), Z(0, -2.3, 26.2), Z(0, -2.5, 23.4), Z(0, -1.7, 20.2),
            Z(0, 0.7, 16.2), Z(0, 3.4, 12.0), Z(0, 6.6, 8.6), Z(0, 10.2, 5.2), Z(2.0, 14.0, 2.7),
            Z(6.8, 16.6, 1.6), Z(12.2, 14.8, 1.4), Z(15.6, 10.4, 1.6), Z(16.4, 5.6, 2.0)]
    P = catmull(ctrl, 8)
    s = arclen(P)
    T = np.gradient(P, axis=0)
    T /= np.linalg.norm(T, axis=1)[:, None]
    # radius profile along the arc length (knots: neck root, chest, belly, hips, tail root, tip)
    sk = np.array([0.0, 4.0, 8.0, 11.5, 16.0, 21.0, 25.0, 30.0, 40.0, s[-1]])
    rk = np.array([1.75, 2.05, 2.5, 3.6, 3.9, 3.5, 2.75, 2.05, 1.25, 0.5])
    r = np.interp(s, sk, rk)
    # FDM: the seamless tube lost the blend bulge (k / 4) the old cone chain had at every joint; keep the tail
    # tip as stout as before
    r = np.maximum(r + config.fdm_pick(0.0, 0.12), config.r_haft(0.5))
    return P, r, s, T


def dorsal_dirs(P, T):
    """Unit dorsal direction at each spine point: back (+Y) and up, perpendicular to the tangent."""
    out = []
    for p, t in zip(P, T):
        w = np.clip((p[1] - 6.0) / 6.0, 0.0, 1.0)  # neck/torso: up-and-back; tail on the ground: up
        hint = (1 - w) * _n((0, 0.75, 0.66)) + w * np.array([0, 0, 1.0])
        d = hint - t * (hint @ t)
        out.append(_n(d))
    return np.asarray(out)


# ------------------------------------------------------------------ head
def head_ops(c, R, jaw_open=28.0):
    """Dragon head. c: cranium centre; R: local-to-world rotation (local -Y forward, +Z up).
    Returns (body ops, detail ops, info)."""
    C = np.asarray(c, float)
    P = lambda q: C + R @ np.asarray(q, float)
    E = lambda q, rad, rr=None: Ellipsoid(P(q), rad, R if rr is None else R @ rr)
    hinge = np.array([0, 1.0, -1.15])
    Rj = rot_matrix(jaw_open, 0, 0)
    J = lambda q: P(hinge + Rj @ (np.asarray(q, float) - hinge))
    EJ = lambda q, rad: Ellipsoid(J(q), rad, R @ Rj)
    rf, rh = config.r_feature, config.r_haft
    t_fin = config.fdm_pick(0.7, 1.1)
    body, det = [], []
    body.append(("add", E((0, 0.6, 0.25), (2.25, 2.55, 1.95)), 0.0))  # cranium
    body.append(("add", E((0, -2.9, -0.05), (1.65, 2.9, 1.25)), 0.9))  # muzzle
    body.append(("add", E((0, -5.7, -0.15), (1.28, 1.25, 1.0)), 0.6))  # snout tip
    body.append(("add", Cone(P((0, -6.1, 0.7)), P((0, -1.4, 1.6)), 0.42, 0.55), 0.45))  # nasal ridge
    for sx in (-1, 1):
        body.append(("add", E((sx * 1.3, -1.25, 1.1), (0.75, 1.75, 0.55), rot_matrix(0, sx * 10, sx * 8)), 0.45))  # brow ridge
        body.append(("add", E((sx * 1.55, -0.9, -0.65), (0.95, 1.7, 1.05)), 0.55))  # cheek / jaw muscle
        body.append(("add", E((sx * 0.62, -6.35, 0.5), (0.42, 0.55, 0.36)), 0.3))  # nostril flare
    body.append(("sub", E((0, -3.6, -1.35), (1.2, 3.4, 0.42), rot_matrix(jaw_open * 0.45, 0, 0)), 0.15))  # gape
    body.append(("add", EJ((0, -2.4, -1.75), (1.4, 3.6, 0.62)), 0.35))  # lower jaw
    body.append(("add", EJ((0, -5.5, -1.75), (0.95, 0.9, 0.55)), 0.3))  # chin
    body.append(("add", EJ((0, -1.6, -1.35), (0.75, 2.2, 0.25)), 0.12))  # tongue root
    body.append(("add", E((0, 1.6, -1.6), (1.4, 1.6, 1.0)), 0.7))  # throat
    # ---- crisp details (after the scale pass)
    for sx in (-1, 1):
        det.append(("sub", Ellipsoid(P((sx * 0.62, -6.72, 0.55)), (0.2, 0.26, 0.17), R @ rot_matrix(25, 0, sx * 25)), 0.06))  # nostrils
    # forked tongue
    for sx in (-1, 1):
        det += bezier_tube_ops(J((0, -3.4, -1.25)), J((sx * 0.15, -4.8, -1.0)), J((sx * 0.45, -5.9, -0.7)),
                               rf(0.32), _tip(0.12), n=6, k=0.06)
    # teeth: upper row pointing down, lower row pointing up, longer fangs at the front
    n_t = config.fdm_pick(7, 5)
    for sx in (-1, 1):
        for i in range(n_t):
            u = i / (n_t - 1)
            y = -6.3 + 4.9 * u
            x = sx * (0.95 + 0.45 * u)
            L = 0.95 if i == 1 else 0.6 - 0.15 * u
            det.append(("add", Cone(P((x, y, -0.95)), P((x * 0.97, y - 0.08, -0.95 - L)), rf(0.24), _tip(0.08)), 0.04))
            yl = -5.9 + 4.6 * u
            xl = sx * (0.82 + 0.4 * u)
            Ll = 0.85 if i == 1 else 0.5 - 0.12 * u
            det.append(("add", Cone(J((xl, yl, -1.3)), J((xl * 0.97, yl - 0.06, -1.3 + Ll)), rf(0.22), _tip(0.08)), 0.04))
    # main horns: swept back from the top of the skull, with growth rings
    horns = []
    for sx in (-1, 1):
        b0 = P((sx * 1.15, 1.3, 1.45))
        b1 = P((sx * 1.8, 4.1, 2.4))
        b2 = P((sx * 2.2, 7.0, 1.4))
        horns.append((b0, b1, b2))
        det += bezier_tube_ops(b0, b1, b2, 0.82, _tip(0.14), n=14, k=0.3)
        for t in (0.18, 0.32, 0.46, 0.6):
            q = bezier(b0, b1, b2)(t)
            r = 0.82 + (_tip(0.14) - 0.82) * t
            dq = _n(bezier(b0, b1, b2)(t + 0.01) - q)
            det.append(("sub", Ellipsoid(q, (r + 0.25, r + 0.25, 0.08), _basis(dq, (0, 0, 1))), 0.05))
        # cheek horns: three short spikes along the back of the jaw, pointing back and out
        for j, (y, z, L) in enumerate(((0.3, -1.0, 1.2), (1.3, -0.75, 1.5), (2.3, -0.45, 1.25))):
            a = P((sx * 1.95, y, z))
            det.append(("add", Cone(a, a + R @ np.array([sx * 0.55, L, -0.15 * j]), rf(0.42), _tip(0.1)), 0.15))
        # fan frill behind the jaw: three webbed fins
        for j, (dy, dz) in enumerate(((3.0, -1.6), (3.2, -0.6), (2.8, 0.5))):
            a = P((sx * 1.85, 1.4, -0.9 + 0.35 * j))
            b = a + R @ np.array([sx * 0.9, dy, dz])
            det.append(("add", FlatCone(a, b, 0.75, rf(0.22), t_fin, side=R @ np.array([0, -dz, dy]), rr=0.3 * t_fin), 0.2))
            det.append(("add", Cone(a, b, rf(0.3), _tip(0.12)), 0.08))  # fin ray
    # chin frill: a keel of short fins under the lower jaw
    for j in range(3):
        a = J((0, -4.6 + 1.3 * j, -2.1))
        b = a + R @ Rj @ np.array([0, 0.9, -1.0 + 0.15 * j])
        det.append(("add", FlatCone(a, b, 0.6, rf(0.2), t_fin, side=R @ np.array([0, 1.0, 0]), rr=0.3 * t_fin), 0.15))
    # skull crest: small spikes along the midline behind the brow
    for j in range(4):
        a = P((0, 1.0 + 1.0 * j, 1.75 - 0.25 * j))
        det.append(("add", FlatCone(a, a + R @ np.array([0, 0.75, 0.75 - 0.1 * j]), 0.5, rf(0.15), t_fin,
                                    side=R @ np.array([0, 1.0, 0]), rr=0.3 * t_fin), 0.12))
    eyes = [(P((sx * 0.4, -1.4, 0.6)), R @ _n((sx * 0.85, -0.45, 0.25))) for sx in (-1, 1)]
    info = {"eyes": eyes, "top": P((0, -0.6, 0.6)), "mouth0": P((0, -0.8, -1.2)), "mouth1": P((0, -5.4, -1.3)),
            "horns": horns}
    return body, det, info


def eye_details(f, info):
    for o, d in info["eyes"]:
        p = f.surface_point(o, d)
        if p is None:
            continue
        n = _n(d)
        Re = _basis(n, (0, 0, 1))
        f.sub(Ellipsoid(p + n * 0.05, np.array([0.62, 0.42, 0.42]), Re), k=0.1)  # socket under the brow
        f.add(Ellipsoid(p - n * 0.2, np.array([0.5, 0.36, 0.36]), Re), k=0.04)  # almond eye
        f.sub(Ellipsoid(p + n * 0.12, np.array([0.12, 0.34, 0.12]), Re), k=0.03)  # slit pupil


# ------------------------------------------------------------------ limbs
def claw_ops(a, d, down, L, r0):
    """Hooked claw from a along d, curling toward down."""
    a, d, down = (np.asarray(v, float) for v in (a, d, down))
    m = a + d * L * 0.6 + down * L * 0.05
    e = a + d * L * 0.85 + down * L * 0.6
    return bezier_tube_ops(a, m, e, config.r_feature(r0), _tip(0.1), n=7, k=0.05)


def hind_leg(sx, H):
    """Digitigrade hind leg standing on the base. Returns (body ops, detail ops)."""
    Z = lambda x, y, z: np.array([sx * x, y, H + z])
    hip, knee, hock, ball = Z(3.1, 4.0, 11.0), Z(5.4, -0.4, 7.4), Z(5.4, 4.6, 3.4), Z(5.6, 1.6, 1.0)
    ops = [("add", Ellipsoid(Z(4.0, 2.3, 9.3), (2.3, 3.6, 2.7), rot_matrix(-40, 0, sx * -6)), 1.2),  # thigh
           ("add", limb_tube([hip, knee, hock, ball], [2.0, 1.3, 0.92, 0.85], n_per=8, swell=((0.34, 0.08), (0.67, 0.06))), 0.6),
           ("add", Ellipsoid(Z(5.4, 2.0, 5.8), (1.15, 1.7, 1.3), rot_matrix(-30, 0, 0)), 0.6),  # calf
           ("add", Ellipsoid(Z(5.6, 0.9, 0.85), (1.25, 1.6, 0.75)), 0.45)]  # foot
    det = []
    g = H + 0.15
    for j, ang in enumerate((-28, 0, 28)):  # three forward toes, splayed
        a = math.radians(ang)
        d = np.array([sx * math.sin(a), -math.cos(a), 0.0])
        t0 = ball + np.array([0, 0, -0.2]) + d * 0.6
        t1 = t0 + d * 2.0 + np.array([0, 0, 0.15])
        t2 = t1 + d * 1.2
        t2[2] = g + 0.45
        ops.append(("add", limb_tube([t0, t1, t2], [0.62, 0.52, 0.45], swell=((0.5, 0.05),)), 0.3))
        det += claw_ops(t2 + d * 0.2, d, (0, 0, -1), 1.5, 0.42)
    # dew toe at the back of the foot
    db = ball + Z(0, 0.9, 0.3) - Z(0, 0, 0)
    de = db + np.array([sx * -0.3, 1.1, -0.6])
    ops.append(("add", Tube([db, de], [0.5, 0.42], exact=True), 0.25))
    det += claw_ops(de, _n((sx * -0.2, 1.0, -0.2)), (0, 0, -1), 1.0, 0.36)
    return ops, det


def rock_z(x, y, H):
    """Top of the boulder (analytic ellipsoid, before the noise) at (x, y)."""
    c, r = ROCK
    q = 1.0 - ((x - c[0]) / r[0]) ** 2 - ((y - c[1]) / r[1]) ** 2
    return H + c[2] + r[2] * math.sqrt(max(q, 0.0))


ROCK = ((0.6, -11.6, 3.6), (8.6, 6.4, 6.6))


def fore_leg(sx, H):
    """Forelimb reaching down to clutch the top of the boulder. Returns (body ops, detail ops)."""
    Z = lambda x, y, z: np.array([sx * x, y, H + z])
    sh, el, wr = Z(3.3, -2.6, 20.0), Z(5.5, -2.9, 15.8), Z(4.3, -7.4, 12.9)
    ops = [("add", Ellipsoid(Z(3.4, -1.9, 20.0), (1.8, 2.2, 2.4)), 1.2),  # shoulder
           ("add", Ellipsoid(Z(4.6, -3.0, 17.8), (1.25, 1.35, 1.9), rot_matrix(0, sx * 25, 0)), 0.6),  # biceps
           ("add", Ellipsoid(Z(5.0, -4.9, 14.8), (0.95, 1.4, 0.95), rot_matrix(50, 0, 0)), 0.5)]  # forearm
    det = []
    x0 = sx * 4.3
    palm = np.array([x0, -9.0, rock_z(x0, -9.0, H) + 0.75])
    ops += [("add", limb_tube([sh, el, wr, palm], [1.5, 1.05, 0.8, 0.85], n_per=8, swell=((0.34, 0.06),)), 0.5),
            ("add", Ellipsoid(palm, (1.15, 1.3, 0.6), rot_matrix(-15, 0, 0)), 0.4)]
    for j, dx in enumerate((-0.85, 0.0, 0.85)):  # three fingers curled over the front of the boulder
        x = x0 + dx * (1.0 + 0.25 * abs(dx))
        pts = []
        for y in (-9.9, -11.4, -12.9, -14.3):
            yy = y - 0.15 * (1 - abs(dx))
            pts.append(np.array([x + dx * 0.25 * (-9.9 - y) / 4.4, yy, rock_z(x, yy, H) + 0.42]))
        r = tuple(x + config.fdm_pick(0.0, 0.1) for x in (0.5, 0.45, 0.42, 0.4))  # FDM: stouter fingers (no joint bulge)
        ops.append(("add", limb_tube(pts, r, swell=((1 / 3, 0.04), (2 / 3, 0.035))), 0.15))
        d = _n(pts[-1] - pts[-2])
        det += claw_ops(pts[-1] + d * 0.25, d, (0, -0.3, -1.0), 1.5, 0.38)
    # thumb on the inner side, gripping the top
    tb = palm + np.array([-sx * 1.0, -0.4, 0.1])
    te = np.array([tb[0] - sx * 0.9, -10.8, rock_z(tb[0] - sx * 0.9, -10.8, H) + 0.4])
    ops.append(("add", Tube([tb, te], [0.48, 0.4], exact=True), 0.2))
    det += claw_ops(te, _n(te - tb), (0, 0, -1), 1.0, 0.34)
    return ops, det


# ------------------------------------------------------------------ wings
def wing(sx, H):
    """One wing (sx = +1 left, -1 right). Returns (bone ops, membrane ops)."""
    rf, rh = config.r_feature, config.r_haft
    Z = lambda x, y, z: np.array([sx * x, y, H + z])
    sh, el, wr = Z(2.3, 1.0, 21.4), Z(7.2, 4.6, 24.4), Z(11.6, 2.6, 30.2)
    tips = [Z(14.4, 0.2, 40.2), Z(19.4, 3.2, 35.6), Z(20.6, 7.6, 27.8), Z(17.0, 11.6, 19.6)]
    bend = [np.array([0, -0.6, 0.6]), np.array([0, -0.4, 0.5]), np.array([0, -0.2, 0.2]), np.array([0, 0.0, -0.2])]
    digits = [bezier(wr, (wr + tp) / 2 + bd, tp) for tp, bd in zip(tips, bend)]
    t_mem = config.fdm_pick(0.85, 1.1)
    hint = (0, 1.0, -0.25)
    bones, mem = [], []
    bones += [("add", limb_tube([sh, el, wr], [1.15, 0.86, rh(0.7)], n_per=8, swell=((0.5, 0.06), (0.97, 0.12))), 0.4),
              ("add", Ellipsoid(sh + (el - sh) * 0.35, (1.2, 1.2, 1.2)), 0.6)]  # wing muscle
    # wing thumb: a short hooked claw on the wrist, pointing forward
    th = wr + np.array([sx * 0.2, -1.2, 0.6])
    bones.append(("add", Tube([wr, th], [0.5, 0.4], exact=True), 0.15))
    bones += claw_ops(th, _n(th - wr), (0, 0, -1), 1.1, 0.36)
    for i, dg in enumerate(digits):
        # realism pass: one seamless finger bone, swelling slightly at the knuckles (no knuckle balls)
        us = np.linspace(0, 1, 23)
        pts = np.array([dg(u) for u in us])
        r0 = 0.6
        rs = [config.fdm_pick(0.0, 0.08) + rf(r0 - (r0 - 0.32) * u + sum(0.07 * math.exp(-((u - k) / 0.05) ** 2) for k in (0.3, 0.62))) for u in us]
        bones.append(("add", Tube(pts, rs, exact=True), 0.06))
        bones += claw_ops(dg(1.0), _n(dg(1.0) - dg(0.95)), (0, 1.0, -0.3), 0.8, 0.32)  # finger-tip talon
    # membranes: propatagium (shoulder to wrist), three panels between the fingers, and the
    # plagiopatagium from the last finger to the flank and thigh
    mem += membrane_ops(polyline([sh, wr]), polyline([sh, el, wr]), t_mem, nu=12, nv=5, sag=0.3, hint=hint, closed=True)
    mem += membrane_ops(digits[0], digits[1], t_mem, nu=18, nv=9, scallop=0.14, sag=0.6, hint=hint)
    mem += membrane_ops(digits[1], digits[2], t_mem, nu=18, nv=9, scallop=0.15, sag=0.7, hint=hint)
    mem += membrane_ops(digits[2], digits[3], t_mem, nu=18, nv=9, scallop=0.15, sag=0.7, hint=hint)
    flank = [Z(2.6, 3.2, 17.0), Z(3.0, 5.6, 12.6)]
    mem += membrane_ops(polyline([sh, el, wr, tips[3]]), polyline([sh] + flank), t_mem,
                        nu=22, nv=10, scallop=0.12, sag=0.8, hint=hint)
    # fold creases: soft ridges radiating from the wrist, midway between the fingers (on the back face)
    nrm = _n(np.cross(tips[1] - wr, tips[2] - wr)) * (1 if np.cross(tips[1] - wr, tips[2] - wr) @ np.asarray(hint) > 0 else -1)
    for a, b in zip(digits[:-1], digits[1:]):
        for frac in (0.5,):
            crease = np.array([0.5 * (a(u) + b(u)) + nrm * (t_mem * 0.5 + 0.05) for u in np.linspace(0.12, 0.7, 13)])
            us_c = np.linspace(0, 1, len(crease))
            mem.append(("add", Tube(crease, [rf(0.33 - 0.06 * u) for u in us_c], exact=True), 0.25))
    return bones, mem


# ------------------------------------------------------------------ surface
def scale_pass(f, P, r, s, T, dors, quiet, band=0.6, seed=0):
    """Overlapping scales over the hide (3-D Voronoi cells with a raised tail-side lip, finer on
    the head, neck and limbs) and transverse belly plates on the ventral side of the throat, chest
    and belly. P, r, s, T, dors: spine samples; quiet: capsules where the texture fades out."""
    idx = np.nonzero(np.abs(f.d) < band)
    X = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    tree = cKDTree(P)
    dist, j = tree.query(X)
    flow = T[j]
    rel = X - P[j]
    nr = np.linalg.norm(rel, axis=1) + 1e-9
    on_body = _smoothstep(1.6, 1.15, nr / r[j])  # 1 on the trunk, 0 on limbs, wings and head
    rng = np.random.default_rng(seed)

    def voronoi(sp, amp, tilt, salt):
        lo, hi = X.min(0) - sp, X.max(0) + sp
        g = [np.arange(lo[k], hi[k], sp) for k in range(3)]
        G = np.stack(np.meshgrid(*g, indexing="ij"), -1).reshape(-1, 3)
        G += np.random.default_rng(salt).uniform(-0.4, 0.4, G.shape) * sp
        d, i = cKDTree(G).query(X, k=2)
        gap = d[:, 1] - d[:, 0]
        edge = 1.0 - _smoothstep(0.0, 0.22 * sp, gap)
        lip = ((X - G[i[:, 0]]) * flow).sum(1) / sp  # -0.5 at the head-side edge .. +0.5 at the tail side
        return amp * edge - tilt * lip

    fine = voronoi(0.5, 0.075, 0.05, seed + 1)
    coarse = voronoi(0.8, 0.1, 0.07, seed + 2)
    disp = on_body * coarse + (1 - on_body) * fine
    # belly plates: ventral band of the throat, chest and belly (spine arc length 1 to 23 mm)
    vent = -(rel / nr[:, None] * dors[j]).sum(1)
    sj = s[j]
    w = _smoothstep(0.35, 0.7, vent) * on_body * _smoothstep(0.5, 2.0, sj) * _smoothstep(24.0, 21.0, sj)
    # realism pass: scutes shingled tail-ward, their edges bowed into a shallow chevron toward the flanks
    # (a straight periodic groove read as cut rings), each scute a little uneven, the seams fading out
    # where the plates run up into the side scales
    side = np.clip(1.0 - vent, 0.0, 1.0)
    pitch = np.interp(sj, (0, 8, 14, 24), (0.75, 0.95, 1.25, 1.1))
    sv = sj + 0.9 * pitch * side ** 1.3
    ph = (sv / pitch) % 1.0
    k_i = np.floor(sv / pitch)
    jit = 0.75 + 0.5 * np.modf(np.abs(np.sin(k_i * 12.9898) * 43758.5453))[0]
    # continuous shingle profile: each scute swells toward its tail-side edge, then rolls under into the
    # seam (no step, which rendered as a crack)
    hgt = _smoothstep(0.0, 0.8, ph) * (1.0 - _smoothstep(0.8, 1.0, ph))
    plate = jit * 0.14 * (0.5 - hgt)
    disp = disp * (1 - w) + plate * w
    if quiet:
        disp *= 1.0 - capsule_weight(X, quiet)
    f.d[idx] = (f.d[idx] + disp).astype(np.float32)


def dorsal_spines(P, r, s, T, dors, t_fin):
    """Row of swept-back dorsal spines from the back of the head to the tail tip."""
    ops = []
    s_end = s[-1]
    for sv in np.arange(1.0, s_end - 1.0, 1.15):
        i = int(np.searchsorted(s, sv))
        p, t, d, rr = P[i], T[i], dors[i], r[i]
        # height: low on the neck, tallest over the shoulders and hips, tapering along the tail
        L = float(np.interp(sv, (0, 6, 12, 20, 28, 45, s_end), (1.0, 1.5, 2.3, 2.1, 1.8, 1.0, 0.65)))
        base = p + d * (rr - 0.35)
        tip = base + d * L + t * L * 0.8
        ops.append(("add", FlatCone(base, tip, 0.3 * L + 0.2, config.r_feature(0.1), t_fin, side=t, rr=0.3 * t_fin), 0.2))
    return ops


def tail_spade(P, T, t_fin):
    p, t = P[-1], T[-1]
    side = _n(np.cross(t, (0, 0, 1)))
    a = p - t * 0.4
    c = p + t * 1.7
    tip = c + t * 2.3
    ops = [("add", FlatCone(a, c, 0.45, 1.65, t_fin + 0.2, side=side, rr=0.35), 0.25),
           ("add", FlatCone(c, tip, 1.65, config.r_feature(0.2), t_fin + 0.2, side=side, rr=0.35), 0.1)]
    for sg in (-1, 1):  # barbs at the back corners of the spade
        b0 = c + side * sg * 1.2
        ops.append(("add", FlatCone(b0, b0 - t * 1.1 + side * sg * 0.5, 0.45, config.r_feature(0.15), t_fin + 0.2, side=side, rr=0.35), 0.1))
    ops.append(("add", Cone(a, tip - t * 0.4, config.r_haft(0.5), 0.35), 0.15))  # midrib
    return ops


def rock_ops(H, seed):
    """Weathered boulder in front of the dragon, with a few stones round its foot."""
    n1, n2 = Noise3(2.0, seed), Noise3(0.6, seed + 1)
    strata = lambda X, Y, Z: 0.1 * np.sin(Z * 2.6 + 2.0 * n1(X * 0.6, Y * 0.6, Z * 0.3))
    disp = lambda X, Y, Z: 0.38 * n1(X, Y, Z) + 0.11 * n2(X, Y, Z) + strata(X, Y, Z)
    (cx, cy, cz), rad = ROCK
    ops = [("add", Displace(Ellipsoid((cx, cy, H + cz), rad, rot_matrix(0, 0, 8)), disp, 0.6), 0.0)]
    for (x, y, rd, rz) in ((-7.6, -16.2, (2.0, 1.5, 1.3), 30), (8.4, -15.4, (1.6, 1.3, 1.1), 60),
                           (-9.2, -8.6, (1.3, 1.1, 0.9), 10), (9.6, -8.8, (1.1, 0.9, 0.8), 0)):
        ops.append(("add", Displace(Ellipsoid((x, y, H + 0.2), rd, rot_matrix(0, 0, rz)), disp, 0.6), 0.5))
    return ops


# ------------------------------------------------------------------ model
def build(seed=74):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.13, 0.136))  # FDM parts are thicker: coarser voxel keeps the triangle count in range
    t_fin = config.fdm_pick(0.7, 1.1)
    P, r, s, T = spine(H)
    dors = dorsal_dirs(P, T)
    ops, det = [], []
    # ---- trunk, neck and tail along the spine
    ops += [("add", tb, 0.1) for tb in tube_chunks(P, r, 20, exact=True)]  # seamless trunk, neck and tail
    ops += [("add", Ellipsoid((0, -2.0, H + 19.6), (4.3, 3.6, 4.4), rot_matrix(22, 0, 0)), 1.5),  # chest
            ("add", Ellipsoid((0, 0.6, H + 15.6), (3.8, 3.5, 4.0), rot_matrix(32, 0, 0)), 1.5),  # belly
            ("add", Ellipsoid((0, 3.7, H + 11.6), (3.5, 3.3, 3.2), rot_matrix(40, 0, 0)), 1.2),  # hips
            ("add", Ellipsoid((0, -3.6, H + 24.0), (2.2, 2.2, 2.8), rot_matrix(-5, 0, 0)), 1.2)]  # neck base / throat
    head_c = np.array([0.0, -7.1, H + 33.6])
    head_R = rot_matrix(10, 0, 0)
    hb, hd, info = head_ops(head_c, head_R)
    ops += hb
    det += hd
    ops.append(("add", Tube(catmull([P[0], head_c + head_R @ np.array([0, 1.4, -0.4])], 4), list(np.linspace(r[0], 1.75, 5)),
                            exact=True), 0.7))
    for sx in (-1, 1):
        b, d = hind_leg(sx, H)
        ops += b
        det += d
        b, d = fore_leg(sx, H)
        ops += b
        det += d
    wings = []
    for sx in (-1, 1):
        wb, wm = wing(sx, H)
        wings += wb + wm
    spines = dorsal_spines(P, r, s, T, dors, t_fin)
    spade = tail_spade(P, T, t_fin)
    rock = rock_ops(H, seed)
    # ---- field
    los, his = zip(*[p.bbox() for op, p, _k in ops + det + wings + rock if op == "add"])
    lo, hi = np.min(los, 0) - 1.0, np.max(his, 0) + 1.0
    lo[2] = max(lo[2], H - 1.0)
    f = Field(lo, hi, h)
    f.apply_ops(ops)
    quiet = [(info["mouth0"], info["mouth1"], 0.9)]
    scale_pass(f, P, r, s, T, dors, quiet, seed=seed)
    f.apply_ops(rock)
    for op, p, k in det + spines + spade + wings:
        f.apply(p, op, k)
    eye_details(f, info)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    global HEAD_TOP
    top = f.surface_point(info["top"], (0, 0, 1), t_max=4.0)
    HEAD_TOP = float(top[2] - H) if top is not None else None
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the skull above the base top (horns and crest excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/young_dragon.py",
#  "items": [
#   {"id": "detail:young_dragon", "name": "Young Green Dragon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/young_dragon.jpg", "hp": 136, "armor_class": 18, "challenge": 8.0, "stat_block": "Young Green Dragon (SRD 5.1)", "engraved": "HP 136",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["dragon"],
#     "damage": ["piercing", "poison", "slashing"],
#     "environment": ["forest"],
#     "features": ["claws", "horns", "open mouth", "scales", "spines", "tail", "wings"],
#     "gear": ["boulder"],
#     "immunity": ["poison"],
#     "origin": ["germanic", "norse"],
#     "pose": ["rearing"],
#     "race": ["young green dragon"],
#     "role": ["dragon"]}}
#  ]}
# ///
