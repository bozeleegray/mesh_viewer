"""Ogre (#75), Large, 50 mm base: lumbering forward in mid stride, left leg leading, left fist swinging,
the right hand dragging a tree-trunk greatclub whose head scrapes the ground behind it.

Realism pass: a huge overhanging belly with a navel and a skin fold beneath it, sagging pectorals with
areolae, soft fat folds over the love handles; sternocleidomastoid cords, collarbones, a sloping
trapezius rolling into a thick neck, shoulder blades, lats, serratus and the spinal erectors either
side of a spine furrow. Muscled arms (deltoid caps, biceps, triceps, olecranon, elbow creases, forearm
extensor and flexor masses) with raised veins over the biceps and down the forearms; healed stitched
scars across the chest and the left upper arm; coarse hair on the breastbone, belly line, forearms and
shins. Legs with quadriceps, vastus medialis and lateralis, hamstrings, a kneecap, a two-headed calf,
Achilles tendon, tibial crest, ankle bones and creases behind the knee, over broad flat feet with
separate toes and toenails. Head: low sloping cranium, a heavy brow ridge with bosses, a furrowed
forehead and frown lines, deep-set small eyes with drooping lids and eye bags, cheekbones, crow's feet,
a broad flat nose, jowls and an underbite whose tusks curve up past a thick upper lip; big fleshy
human-shaped ears with a helix rim, antihelix, concha, tragus, a heavy lobe and cauliflower swellings.
Second realism pass: the arms no longer read as stacked sausages: the elbow is narrower than the
upper arm and forearm round it, with a smaller olecranon, a brachioradialis ridge running from above the
elbow down the outer forearm and a tendon taper into the wrist; the head is raised slightly off the chest.
Huge knuckled hand wrapped round the club (three phalanges per finger, joint wrinkles, thick nails, the
thumb over the fingers). A crude uneven hide strap belt stitched along both edges, buckle, knotted
rawhide thongs with hanging ends; two hide flaps hanging in irregular deep folds with a hem torn into
tongues and notches and a stitched repair, hung with trophies (two skulls, a pair of bones).
Greatclub: a crooked trunk with bark grain, knots and knot holes, lopped branch stubs and iron nails
driven through its head.

Conventions: millimetres, Z up, the ogre faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, frame, rot_matrix
from detailed.canine import FlatCone, FurRegion, _basis, _n, _tip
from detailed.membrane import Slab, membrane_ops, polyline
from detailed.parts import bezier_tube_ops, bone_ops, skull_ops
from detailed.biped import rays_points, tube
from detailed.orc_warrior import scar, vein

META = {"name": "Ogre", "diam": 50.0, "size": "L", "height": 50.0, "color": (150, 140, 112)}
TAGS = {"category": "monster", "race": "ogre", "creature_type": "giant", "role": "brute",
        "weapons": ["greatclub"], "gear": ["belt", "skulls", "bones"], "armor": "none", "features": ["tusks", "scars",
        "hide flaps", "muscular"], "pose": "lumbering"}
HEAD_TOP = None


def grad(f, p):
    p = np.asarray(p, float)
    o = np.eye(3) * f.h
    g = np.array([f.sample([p + o[k]])[0] - f.sample([p - o[k]])[0] for k in range(3)])
    return _n(g) if np.linalg.norm(g) > 1e-9 else np.array([0, -1.0, 0])


def _pts_fn(fn):
    """Wrap fn(P (N, 3)) as a field function fn(X, Y, Z) on broadcast grids."""
    def f(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        return fn(np.stack([X.ravel(), Y.ravel(), Z.ravel()], 1)).reshape(X.shape)
    return f


def _perp(d, axis):
    """Unit component of d perpendicular to axis."""
    a = _n(axis)
    d = np.asarray(d, float)
    return _n(d - a * (d @ a))


def _seg_ell(a, b, t, radii, off=(0, 0, 0), up=(0, -1, 0)):
    """Ellipsoid along segment a-b at fraction t (radii: side, `up`-ward, along the segment)."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    u, v, w = frame(b - a, up=_perp(up, b - a))
    return Ellipsoid(a + (b - a) * t + np.asarray(off, float), radii, np.stack([u, v, w], 1))


# ------------------------------------------------------------------ head
def ear_ops(P, R, s, sx):
    """Big, fleshy human-shaped ear set low beside the jaw hinge: a thick shell tilted back, a rolled
    helix rim, the antihelix ridge inside it, a hollow concha, a tragus and a heavy hanging lobe, the
    rim knotted by old cauliflower swellings. P maps head-local points; returns detail ops."""
    rf = config.r_feature
    Rl = rot_matrix(0, 0, -sx * 28) @ rot_matrix(-12, 0, 0)  # ear tilt in head-local axes
    Re = R @ Rl
    t = config.fdm_pick(0.42, 0.6)
    c = np.array([sx * 3.25, 0.55, -0.2])
    Q = lambda q: P(c + Rl @ np.asarray(q, float))  # ear-local (x out of the head) to world
    ops = [("add", Ellipsoid(Q((0, 0, 0)), np.array([t, 1.05, 1.55]) * s, Re), 0.3),  # shell
           ("add", Ellipsoid(Q((-sx * 0.35, -0.25, -0.15)), np.array([0.55, 0.7, 1.0]) * s, Re), 0.4)]  # root
    loc = lambda a, r=1.0, x=0.2: (sx * x, 0.95 * r * math.sin(a), 1.45 * r * math.cos(a))
    rim = [Q(loc(a)) for a in np.radians(np.arange(-35, 200, 18))]
    for p0, p1 in zip(rim[:-1], rim[1:]):
        ops.append(("add", Cone(p0, p1, rf(0.26 * s)), 0.1))  # helix
    anti = [Q(loc(a, 0.55, 0.3)) for a in np.radians(np.arange(10, 150, 28))]
    for p0, p1 in zip(anti[:-1], anti[1:]):
        ops.append(("add", Cone(p0, p1, rf(0.17 * s)), 0.08))  # antihelix
    ops.append(("add", Sphere(Q((sx * 0.1, 0.25, -1.75)), rf(0.55 * s)), 0.25))  # heavy lobe
    ops.append(("add", Sphere(Q((sx * 0.3, -0.8, -0.35)), rf(0.28 * s)), 0.1))  # tragus
    for a in (40, 120):  # cauliflower swellings on the rim
        ops.append(("add", Sphere(Q(loc(math.radians(a))), rf(0.36 * s)), 0.15))
    if not config.FDM:
        ops.append(("sub", Ellipsoid(Q((sx * 0.5, -0.15, -0.35)), np.array([0.25, 0.45, 0.55]) * s, Re), 0.1))  # concha
        ops.append(("sub", Ellipsoid(Q((sx * 0.5, 0.35, 0.75)), np.array([0.2, 0.35, 0.4]) * s, Re), 0.08))  # fossa
    return ops


def head_ops(c, R, s=1.0):
    """Ogre head. c: cranium centre; R: local-to-world rotation (local -Y forward); s: scale.
    Returns (body ops, detail ops, info)."""
    C = np.asarray(c, float)
    P = lambda q: C + R @ (s * np.asarray(q, float))
    E = lambda q, rad, rr=None: Ellipsoid(P(q), np.asarray(rad, float) * s, R if rr is None else R @ rr)
    rf = config.r_feature
    body, det = [], []
    body.append(("add", E((0, 0.6, 0.4), (3.4, 3.5, 3.2)), 0.0))  # low, sloping cranium
    body.append(("add", E((0, -2.45, 1.15), (2.9, 1.05, 0.95)), 0.7))  # heavy brow ridge, sloping back into the forehead
    for sx in (-1, 1):
        body.append(("add", E((sx * 1.5, -2.85, 0.95), (1.35, 0.9, 0.8)), 0.45))  # brow bosses over the eyes
        body.append(("add", E((sx * 2.55, -2.2, 0.65), (0.75, 0.8, 0.7)), 0.5))  # brow ends over the outer eye corners
        body.append(("add", E((sx * 2.25, -2.45, -0.45), (0.9, 0.85, 0.75)), 0.5))  # cheekbones under the eyes
        body.append(("add", E((sx * 2.0, -1.8, -0.8), (1.5, 1.6, 1.4)), 0.6))  # heavy cheeks
        body.append(("add", E((sx * 2.3, -1.2, -2.3), (1.3, 1.8, 1.3)), 0.6))  # jaw muscles (masseter)
    body.append(("add", E((0, -2.3, -0.9), (2.0, 1.6, 1.2)), 0.7))  # upper jaw / muzzle
    body.append(("add", E((0, -3.65, -0.15), (1.35, 0.85, 0.85)), 0.4))  # broad flat nose
    for sx in (-1, 1):
        body.append(("add", E((sx * 0.8, -3.6, -0.45), (0.6, 0.6, 0.5)), 0.25))  # flared nostril wings
    body.append(("add", Cone(P((0, -3.1, 0.85)), P((0, -3.7, 0.15)), 0.6 * s, 0.75 * s), 0.4))  # nose bridge
    body.append(("add", E((0, -2.5, -2.45), (3.0, 2.2, 1.5)), 0.7))  # massive lower jaw
    body.append(("add", E((0, -3.8, -2.85), (2.0, 1.1, 1.05)), 0.6))  # jutting, squared chin
    body.append(("add", E((0, -4.2, -1.7), (2.1, 0.6, 0.48)), 0.3))  # lower lip, in front of the upper
    # ---- details (after the skin pass)
    for sx in (-1, 1):
        det.append(("sub", Sphere(P((sx * 0.48, -4.45, -0.4)), 0.3 * s), 0.12))  # nostrils
        det.append(("sub", E((sx * 1.3, -3.1, 0.22), (0.75, 0.55, 0.55)), 0.2))  # deep eye sockets under the brow
        det.append(("add", Sphere(P((sx * 1.3, -2.85, 0.2)), 0.4 * s), 0.05))  # small eyes, set deep
        det.append(("sub", Sphere(P((sx * 1.3, -3.25, 0.2)), 0.13 * s), 0.03))  # pupil
        det.append(("add", E((sx * 1.3, -3.02, 0.5), (0.62, 0.3, config.fdm_pick(0.18, 0.3))), 0.1))  # heavy, drooping upper lids
        det.append(("add", E((sx * 1.3, -3.02, -0.14), (0.58, 0.27, config.fdm_pick(0.15, 0.28))), 0.1))  # baggy lower lids
        det.append(("add", E((sx * 1.35, -2.85, -0.55), (0.7, 0.35, 0.28)), 0.2))  # eye bags
        det.append(("sub", Cone(P((sx * 1.3, -3.85, -0.5)), P((sx * 2.2, -3.3, -1.7)), 0.12 * s), 0.06))  # nasolabial furrows
        # tusks: from the lower jaw, curving up and out past the upper lip
        det += bezier_tube_ops(P((sx * 1.2, -4.0, -1.8)), P((sx * 1.65, -4.7, -1.0)), P((sx * 1.85, -4.3, 0.45)),
                               rf(0.6), _tip(0.17), n=8, k=0.1)
        det += ear_ops(P, R, s, sx)
        det.append(("add", E((sx * 2.55, -2.9, -2.6), (1.0, 1.2, 1.15)), 0.6))  # sagging jowls beside the chin
        det.append(("add", E((sx * 2.35, -0.6, 1.5), (0.9, 1.5, 1.1)), 0.6))  # temples
        for k in range(3):  # crow's feet fanning from the outer eye corner
            a = math.radians(-35 + 30 * k)
            o = np.array([sx * 2.05, -2.55, 0.25])
            d = np.array([sx * math.cos(a) * 0.75, 0.55, math.sin(a) * 0.75])
            det.append(("sub", Cone(P(o), P(o + d), 0.07 * s, 0.04 * s), 0.04))
        det.append(("sub", Cone(P((sx * 0.25, -4.15, -0.75)), P((sx * 0.3, -4.2, -1.15)), 0.08 * s), 0.05))  # philtrum ridges
        det.append(("add", E((sx * 1.2, -3.7, -1.25), (0.95, 0.45, 0.32)), 0.25))  # thick upper lip over the tusk roots
    for k in range(4):  # stubby lower teeth between the tusks
        x = -0.6 + 0.4 * k
        det.append(("add", Cone(P((x, -4.25, -1.7)), P((x, -4.35, -1.25)), rf(0.24 * s), rf(0.18 * s)), 0.04))
    det.append(("sub", Cone(P((-1.8, -3.6, -1.3)), P((1.8, -3.6, -1.3)), 0.16 * s), 0.08))  # mouth line behind the lower lip
    rng = np.random.default_rng(7)
    for k in range(3):  # wavy forehead furrows, arching over the brow, deepest in the middle
        z0 = 1.95 + 0.38 * k
        pts = []
        for xx in np.linspace(-1.9 + 0.3 * k, 1.9 - 0.3 * k, 7):
            yy = -3.0 + 0.32 * k + 0.13 * xx * xx
            pts.append(P((xx, yy, z0 + 0.12 * math.sin(2.3 * xx + k) - 0.05 * xx * xx)))
        for a, b in zip(pts[:-1], pts[1:]):
            det.append(("sub", Cone(a, b, 0.1 * s), 0.05))
    det.append(("sub", Cone(P((-0.25, -3.35, 1.85)), P((-0.15, -3.25, 1.3)), 0.09 * s), 0.05))  # frown lines at the glabella
    det.append(("sub", Cone(P((0.25, -3.35, 1.85)), P((0.15, -3.25, 1.3)), 0.09 * s), 0.05))
    det.append(("sub", Cone(P((1.1, -2.0, 3.2)), P((2.4, -0.2, 2.8)), 0.13 * s), 0.06))  # old scar across the scalp
    info = {"warts": [(C, R @ _n(d)) for d in ((0.7, -1.0, 0.15), (-0.9, -0.8, -0.35), (-0.4, -0.6, 0.8),
                                                 (1.0, 0.1, 0.4), (0.5, -0.9, -0.5))]}
    return body, det, info


# ------------------------------------------------------------------ limbs
def arm_ops(J, sx):
    """Heavy arm through shoulder, elbow and wrist. Returns (ops, elbow crease info)."""
    S, E, W = (np.asarray(j, float) for j in J)
    ua, fa = E - S, W - E
    fr_u, out_u = _perp((0, -1, 0), ua), _perp((sx, 0, 0), ua)
    fr_f, out_f = _perp((0, -1, 0), fa), _perp((sx, 0, 0), fa)
    ops = [("add", Cone(S, E, 2.9, 2.0), 1.0),
           ("add", Sphere(E, 1.85), 0.6),  # elbow no wider than the arm round it (read as a sausage link)
           ("add", Cone(E, W, 2.1, 1.45), 0.8),
           ("add", _seg_ell(S, E, 0.12, (3.6, 3.7, 3.6), out_u * 0.9 + np.array([0, 0, 0.6])), 1.2),  # deltoid cap
           ("add", _seg_ell(S, E, 0.36, (2.4, 2.5, 2.7), out_u * 1.4), 0.9),  # deltoid insertion
           ("add", _seg_ell(S, E, 0.58, (2.2, 2.2, 3.0), fr_u * 1.05), 0.8),  # biceps
           ("add", _seg_ell(S, E, 0.45, (2.3, 2.3, 3.6), -fr_u * 1.0), 0.8),  # triceps
           ("add", Sphere(E - fr_u * 1.45, 0.95), 0.4),  # olecranon
           ("add", _seg_ell(E, W, 0.12, (1.5, 1.4, 2.6), out_f * 1.1 + fr_f * 0.6 + ua / np.linalg.norm(ua) * 0.6), 0.7),  # brachioradialis ridge
           ("add", _seg_ell(E, W, 0.7, (1.5, 1.2, 2.2), fr_f * 0.15), 0.6),  # tendons narrowing to the wrist
           ("add", _seg_ell(E, W, 0.25, (2.5, 2.3, 3.0), out_f * 0.5 - fr_f * 0.2), 0.8),  # forearm extensors
           ("add", _seg_ell(E, W, 0.3, (2.0, 2.0, 2.6), fr_f * 0.6 - out_f * 0.4), 0.7),  # flexors
           ("add", _seg_ell(E, W, 0.95, (1.65, 1.2, 1.2)), 0.5)]  # thick, flattened wrist
    return ops, (E, fr_u, ua)


def leg_ops2(J, sx):
    """Massive leg through hip, knee and ankle."""
    Hp, K, A = (np.asarray(j, float) for j in J)
    th, sh = K - Hp, A - K
    fr_t, fr_s = _perp((0, -1, 0), th), _perp((0, -1, 0), sh)
    out_t = _perp((sx, 0, 0), th)
    return [("add", Cone(Hp, K, 4.4, 2.9), 1.0),
            ("add", Sphere(K, 2.95), 0.6),
            ("add", Cone(K, A, 2.8, 2.25), 0.8),
            ("add", _seg_ell(Hp, K, 0.38, (4.4, 4.6, 5.4), out_t * 0.3), 1.2),  # thigh mass
            ("add", _seg_ell(Hp, K, 0.62, (3.2, 2.6, 3.8), fr_t * 1.6), 0.9),  # quadriceps
            ("add", _seg_ell(Hp, K, 0.72, (2.0, 2.2, 3.0), fr_t * 0.6 - out_t * 1.9), 0.8),  # vastus medialis
            ("add", Ellipsoid(K + fr_s * 2.1 - sh * 0.04, (1.35, 1.0, 1.4), _basis(fr_s, (0, 0, 1))), 0.7),  # kneecap
            ("add", _seg_ell(Hp, K, 0.55, (3.4, 2.8, 4.6), -fr_t * 1.5), 0.9),  # hamstrings
            ("add", _seg_ell(Hp, K, 0.45, (2.2, 3.0, 4.2), out_t * 2.0), 0.8),  # outer thigh (vastus lateralis)
            ("add", _seg_ell(K, A, 0.3, (1.7, 2.1, 3.2), -fr_s * 1.4 + out_t * 0.9), 0.7),  # calf, outer head
            ("add", _seg_ell(K, A, 0.34, (1.9, 2.3, 3.4), -fr_s * 1.5 - out_t * 0.9), 0.7),  # calf, inner head (lower, fuller)
            ("add", Cone(K - fr_s * 1.4 + sh * 0.55, A - fr_s * 1.35, 1.2, 0.95), 0.9),  # Achilles tendon
            ("add", _seg_ell(K, A, 0.45, (1.2, 1.3, 3.4), fr_s * 1.45), 0.5),  # tibial crest down the shin
            ("add", _seg_ell(K, A, 0.5, (1.9, 1.6, 3.0), fr_s * 0.7 - out_t * 0.3), 0.7),  # shin
            ("add", Sphere(A, 2.35), 0.8),  # thick ankle
            ("add", Sphere(A - out_t * 1.75 + np.array([0, 0, 0.3]), 0.85), 0.4),  # inner ankle bone
            ("add", Sphere(A + out_t * 1.8 - np.array([0, 0, 0.2]), 0.8), 0.4)]  # outer ankle bone, lower


# ------------------------------------------------------------------ hands and feet
def fist_ops(c, fwd, up, s=1.0):
    """Clenched fist: knuckles toward fwd, back of the hand toward up."""
    M = _basis(fwd, up)  # columns: side, up, fwd
    P = lambda q: np.asarray(c, float) + s * (M @ np.asarray(q, float))
    ops = [("add", Ellipsoid(P((0, 0, 0)), np.array([1.95, 1.6, 2.0]) * s, M), 0.4)]
    for k in range(4):
        x = -1.3 + 0.86 * k
        ops.append(("add", Sphere(P((x, 0.75, 1.6)), 0.66 * s), 0.15))  # big knuckles
        ops.append(("add", Cone(P((x, 0.5, 1.95)), P((x, -0.85, 1.85)), 0.6 * s), 0.15))  # curled fingers
        ops.append(("add", Cone(P((x, -0.85, 1.85)), P((x, -1.25, 0.6)), 0.55 * s), 0.15))
        ops.append(("add", Sphere(P((x, -0.15, 2.32)), 0.42 * s), 0.12))  # middle finger joints
    ops.append(("add", Cone(P((-1.95, -0.2, -0.5)), P((-1.0, -1.4, 1.3)), 0.66 * s), 0.25))  # thumb across the fingers
    ops.append(("add", Ellipsoid(P((-1.4, -0.4, -0.5)), np.array([0.9, 1.0, 1.3]) * s, M), 0.4))  # thumb pad
    return ops


def grip_ops(c, axis, out, rh, wrist=None, thumb_end=-1):
    """Huge hand gripping a haft of radius rh at c, back of the hand toward out: four fingers of three
    phalanges each wrapped round the haft (knuckles, finger joints, nails; the outer fingers shorter
    and the little finger thinner), a fleshy palm heel and thumb pad, and the thumb wrapped over the
    index and middle fingers at the thumb_end (-1 / +1 along axis). wrist: forearm end to bridge to."""
    u, v, w = frame(axis, up=out)
    c = np.asarray(c, float)
    M = np.stack([u, v, w], 1)
    rf = config.r_feature
    ops = [("add", Ellipsoid(c + v * (rh + 0.85) + u * 0.2, (1.75, 1.05, 2.75), M), 0.6),  # back of the hand
           ("add", Ellipsoid(c - u * (rh + 0.55) + v * 0.5, (1.0, 1.4, 2.4), M), 0.6)]  # heel of the palm
    if wrist is not None:
        ops.append(("add", Cone(np.asarray(wrist, float), c + v * (rh + 0.6) - w * thumb_end * 0.6, 1.75, 1.55), 0.8))
    for k in range(4):  # k = 0 index ... 3 little finger
        z = -thumb_end * (-1.95 + 1.3 * k)
        rr = (0.68, 0.7, 0.66, 0.58)[k]
        ln = (1.0, 1.06, 1.0, 0.86)[k]
        R0 = rh + rr * 0.95
        ring = lambda a, r=R0: c + w * z + r * (math.cos(a) * v + math.sin(a) * u)
        angs = [math.radians(q) for q in (-30, 30 + 40 * ln, 110 + 55 * ln, 160 + 85 * ln)]
        ops.append(("add", Sphere(ring(angs[0], R0 + 0.18), rr * 1.22), 0.15))  # knuckle
        for p, q in zip(angs[:-1], angs[1:]):
            ops.append(("add", Cone(ring(p), ring(q), rr, rr * 0.92), 0.1))
        for q in angs[1:3]:
            ops.append(("add", Sphere(ring(q, R0 + 0.06), rr * 1.06), 0.08))  # finger joints
            if not config.FDM:  # knuckle-skin wrinkles over the joints
                n_ = math.cos(q) * v + math.sin(q) * u
                ops.append(("sub", Cone(ring(q, R0 + rr * 0.95) - w * rr * 0.7, ring(q, R0 + rr * 0.95) + w * rr * 0.7, 0.07), 0.03))
        tip = ring(angs[3], R0 + rr * 0.55)
        if not config.FDM:
            ops.append(("add", Ellipsoid(tip, (0.42, 0.42, 0.2), _basis(_n(tip - c - w * z), w)), 0.05))  # thick nail
    zt = thumb_end * 2.6
    t0 = c - u * (rh + 0.7) + v * 0.4 + w * zt
    t1 = c - v * (rh + 0.85) - u * 0.2 + w * thumb_end * 1.5
    t2 = c - v * (rh + 0.55) + u * (rh * 0.7 + 0.4) + w * thumb_end * 0.9
    ops += [("add", Ellipsoid(c - u * (rh + 0.8) + v * 0.2 + w * thumb_end * 2.4, (1.1, 1.2, 1.5), M), 0.5),  # thumb pad
            ("add", Cone(t0, t1, 0.85, 0.78), 0.2), ("add", Cone(t1, t2, 0.78, 0.68), 0.12),  # thumb over the fingers
            ("add", Sphere(t1, 0.86), 0.1)]
    if not config.FDM:
        ops.append(("add", Ellipsoid(t2 - v * 0.45, (0.45, 0.2, 0.5), _basis(-v, w)), 0.05))  # thumbnail
    return ops


def foot_ops(ankle, fwd, side, s=1.0):
    """Broad flat bare foot: sole on the ground below the ankle, five toes with toenails.
    side: +1 left foot, -1 right foot (puts the big toe on the inner side)."""
    a = np.asarray(ankle, float)
    f = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.cross(f, (0, 0, 1)) * side  # toward the inner side
    g = a[2] - 3.0 * s
    c = a + f * 1.5 * s
    B = _basis((0, 0, 1), f)
    flat = lambda p, rad: Ellipsoid((p[0], p[1], g + rad[2] * 0.75), np.asarray(rad, float) * s, B)
    ops = [("add", flat(c, (2.9, 3.6, 1.3)), 0.8),  # broad sole
           ("add", flat(a - f * 0.6 * s, (2.1, 1.9, 1.55)), 0.8),  # heel
           ("add", Ellipsoid(a + f * 1.1 * s - np.array([0, 0, 1.2 * s]), np.array([2.0, 2.4, 1.4]) * s, B), 0.9)]  # instep
    det = []
    tips = []
    for k, (x, r, ln) in enumerate(((1.75, 0.92, 1.5), (0.75, 0.72, 1.55), (-0.1, 0.68, 1.4), (-0.9, 0.64, 1.2), (-1.7, 0.6, 1.0))):
        root = c + f * 2.4 * s + sd * x * s
        tip = root + f * ln * s + sd * x * 0.12 * s
        root[2], tip[2] = g + r * s * 1.1, g + r * s * 0.95
        ops.append(("add", Cone(root, tip, r * s * 1.05, r * s), 0.25))
        tips.append((tip, r))
        det.append(("add", Ellipsoid(tip - f * r * 0.15 * s + np.array([0, 0, r * 0.6 * s]),
                                     np.array([r * 0.62, r * 0.55, config.fdm_pick(0.22, 0.35)]) * s, _basis((0, 0, 1), f)), 0.06))  # toenail
    for (t0, r0), (t1, r1) in zip(tips[:-1], tips[1:]):  # clefts between the toes
        m = (t0 + t1) / 2 + f * 0.4 * s
        det.append(("sub", Cone(m - f * 1.2 * s + np.array([0, 0, 0.3]), m + f * 1.0 * s + np.array([0, 0, 0.3]), 0.17 * s), 0.08))
    return ops, det


# ------------------------------------------------------------------ club
def club_ops(grip, head_end, seed):
    """Tree-trunk greatclub from just above the grip to its head. Returns (ops, info)."""
    g, e = np.asarray(grip, float), np.asarray(head_end, float)
    ax = _n(e - g)
    u, v, w = frame(ax)
    L = float(np.linalg.norm(e - g))
    bark = FurRegion([], ax, 0.42, 5.0, 0.2, seed)
    disp = _pts_fn(bark.value)
    n2 = Noise3(2.5, seed + 3)
    P = lambda t, du=0.0, dv=0.0: g + ax * t + u * du + v * dv
    stations = [(-2.6, 1.45, 0, 0), (2.5, 1.6, 0.1, 0), (L * 0.42, 2.0, -0.35, 0.2), (L * 0.7, 2.55, 0.25, -0.2),
                (L - 3.0, 3.25, 0, 0.1), (L - 0.8, 2.9, 0, 0)]
    ops = []
    for (t0, r0, a0, b0), (t1, r1, a1, b1) in zip(stations[:-1], stations[1:]):
        ops.append(("add", Displace(Cone(P(t0, a0, b0), P(t1, a1, b1), r0, r1), disp, 0.3), 0.8))
    ops.append(("add", Displace(Ellipsoid(P(L - 2.6), (3.5, 3.4, 3.0), np.stack([u, v, ax], 1)), lambda X, Y, Z: disp(X, Y, Z) + 0.3 * n2(X, Y, Z), 0.6), 1.0))
    # lopped branch stubs
    for t, ang, ln, r in ((L * 0.5, 40, 2.2, 0.85), (L * 0.78, 200, 1.8, 0.95), (L * 0.25, 290, 1.4, 0.7)):
        d = math.cos(math.radians(ang)) * u + math.sin(math.radians(ang)) * v
        base = P(t)
        ops.append(("add", Cone(base, base + d * (2.0 + ln) + ax * 0.9, r * 1.3, r), 0.5))
        ops.append(("sub", Sphere(base + d * (2.0 + ln + 0.75) + ax * 0.9, 0.75 * r), 0.1))  # saw-cut face, slightly dished
    info = {"g": g, "ax": ax, "u": u, "v": v, "L": L,
            "knots": [(L * 0.35, 120), (L * 0.6, 330), (L * 0.15, 60)],
            "nails": [(L - 4.6 + 1.6 * (k % 4), 37 + 360 * k / 9.3) for k in range(10)]}
    return ops, info


def club_details(f, info):
    g, ax, u, v = info["g"], info["ax"], info["u"], info["v"]
    rf = config.r_feature
    for t, ang in info["knots"]:
        d = math.cos(math.radians(ang)) * u + math.sin(math.radians(ang)) * v
        p = f.surface_point(g + ax * t, d, t_max=6.0)
        if p is None:
            continue
        f.add(Ellipsoid(p, (0.9, 0.9, 1.3), _basis(d, ax)), k=0.4)  # knot swelling
        f.sub(Ellipsoid(p + d * 0.75, (0.42, 0.42, 0.65), _basis(d, ax)), k=0.12)  # knot hole
    for t, ang in info["nails"]:
        d = math.cos(math.radians(ang)) * u + math.sin(math.radians(ang)) * v
        p = f.surface_point(g + ax * t, d, t_max=8.0)
        if p is None:
            continue
        n = _n(d + ax * 0.15)
        f.add(Cone(p - n * 0.4, p + n * 1.7, rf(0.34), _tip(0.12)), k=0.05)  # iron spike
        f.add(Ellipsoid(p, np.array([0.55, 0.55, 0.15]), _basis(n, ax)), k=0.05)  # clenched burr where it exits


# ------------------------------------------------------------------ skin folds
def crease(f, o, dirs, r=0.22, depth=0.1, roll=None, t_max=15.0):
    """Skin crease traced over the surface: rays from o along dirs; optional rolled fold
    (offset vector) bulging beside the crease."""
    o = np.asarray(o, float)
    pts = []
    for d in dirs:
        d = _n(d)
        p = f.surface_point(o, d, t_max=t_max)
        if p is not None:
            pts.append((p, d))
    for (a, da), (b, db) in zip(pts[:-1], pts[1:]):
        if np.linalg.norm(b - a) > 3.0:
            continue
        if roll is not None:
            f.add(Cone(a + roll - da * 0.25, b + roll - db * 0.25, 0.55), k=0.35)
        f.sub(Cone(a + da * depth, b + db * depth, r), k=r * 0.6)


def _fan(center_az, span, el, n, up_tilt=0.0):
    """Ray directions on a horizontal-ish arc (azimuth from -Y, degrees)."""
    out = []
    for a in np.radians(np.linspace(center_az - span / 2, center_az + span / 2, n)):
        e = math.radians(el)
        out.append(np.array([math.sin(a) * math.cos(e), -math.cos(a) * math.cos(e), math.sin(e) + up_tilt]))
    return out


def hair_patch(f, o, dirs, flow, rng, ln=0.9, r=0.075, depth=0.05):
    """Coarse body hair: a short groove at each surface point hit from o along dirs, lying along flow
    (projected onto the surface) with a little random scatter in angle and length."""
    if config.FDM:
        return
    for d in dirs:
        p = f.surface_point(o, d, t_max=12.0)
        if p is None:
            continue
        n = grad(f, p)
        fl = _perp(np.asarray(flow, float) + rng.normal(0, 0.35, 3), n)
        L = ln * rng.uniform(0.6, 1.3)
        a = p + n * depth - fl * L * 0.5
        b = p + n * depth + fl * L * 0.5
        f.sub(Cone(a, b, r, r * 0.5), k=0.03)


def _cone_dirs(axis, half_deg, n, rng):
    """n random unit directions within half_deg of axis."""
    axis = _n(axis)
    u, v, w = frame(axis)
    out = []
    for _ in range(n):
        th = math.radians(half_deg) * math.sqrt(rng.uniform())
        ph = rng.uniform(0, 2 * math.pi)
        out.append(_n(w * math.cos(th) + math.sin(th) * (math.cos(ph) * u + math.sin(ph) * v)))
    return out


# ------------------------------------------------------------------ model
def build(seed=75):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.15)
    ops, det = [], []
    Z = lambda z: H + z
    # ---- torso: overhanging belly, sagging chest, hunched back, trapezius sloping into the neck
    ops += [("add", Ellipsoid((0, -3.0, Z(25.5)), (8.6, 8.2, 8.8)), 0.0),  # belly
            ("add", Ellipsoid((0, -4.4, Z(22.0)), (7.6, 6.6, 5.2)), 2.0),  # sagging lower belly
            ("add", Ellipsoid((0, 0.2, Z(33.5)), (9.6, 6.4, 6.0)), 2.5),  # chest
            ("add", Ellipsoid((0, 3.0, Z(38.0)), (7.5, 4.5, 4.5)), 2.5),  # back hump
            ("add", Ellipsoid((0, 1.6, Z(41.0)), (7.0, 4.3, 3.6)), 2.0),  # trapezius
            ("add", Ellipsoid((0, -1.2, Z(42.8)), (4.9, 4.4, 3.4)), 1.5),  # thick neck
            ("add", Ellipsoid((0, 1.9, Z(42.9)), (3.9, 1.7, 1.0)), 1.0),  # neck rolls at the nape
            ("add", Ellipsoid((0, 1.2, Z(44.2)), (3.0, 1.5, 0.8)), 0.9),
            ("add", Ellipsoid((0, 1.0, Z(20.5)), (7.5, 5.5, 4.5)), 2.5)]  # pelvis
    for sx in (-1, 1):
        ops += [("add", Ellipsoid((sx * 3.6, -4.6, Z(32.0)), (3.7, 2.1, 2.6)), 1.5),  # sagging pectorals
                ("add", Sphere((sx * 9.6, 0.6, Z(37.8)), 3.9), 2.0),  # shoulders
                ("add", Cone((sx * 2.4, 0.4, Z(43.6)), (sx * 8.4, 0.9, Z(39.8)), 2.6, 2.3), 2.0),  # trapezius slope
                ("add", Ellipsoid((sx * 6.6, 0.4, Z(22.5)), (3.0, 4.2, 3.6)), 2.0),  # love handles
                ("add", Ellipsoid((sx * 7.4, 2.2, Z(32.0)), (2.2, 3.0, 4.8)), 2.5),  # lats
                ("add", Ellipsoid((sx * 3.4, 3.8, Z(19.5)), (3.6, 3.0, 3.6)), 1.5)]  # buttocks
    for sx in (-1, 1):  # neck and shoulder girdle
        ops += [("add", Cone((sx * 3.2, -1.6, Z(45.4)), (sx * 1.0, -4.9, Z(39.6)), 1.05, 0.85), 0.9),  # sternocleidomastoid cords
                ("add", Cone((sx * 1.4, -3.6, Z(38.6)), (sx * 7.4, -1.6, Z(39.6)), 0.6, 0.5), 1.4),  # collarbones
                ("add", Ellipsoid((sx * 4.4, 4.9, Z(35.0)), (3.2, 1.5, 4.2), rot_matrix(0, 0, sx * 10)), 1.5),  # shoulder blades
                ("add", Ellipsoid((sx * 2.0, 4.6, Z(26.0)), (1.6, 1.6, 6.0)), 1.6),  # spinal erectors of the lower back
                ("add", Ellipsoid((sx * 7.6, -2.8, Z(28.8)), (1.8, 2.6, 3.4)), 1.6)]  # serratus / ribcage at the flank
    head_c = np.array([0.0, -3.7, Z(46.6)])  # raised and forward a little off the chest (second realism pass)
    head_R = rot_matrix(4, 0, 0) @ rot_matrix(0, 0, -6)
    hb, hd, hinfo = head_ops(head_c, head_R, s=1.22)
    ops += hb
    det += hd
    # ---- legs (stride: left forward, right back) and feet
    legs = {1: [(5.0, 0.5, Z(20.0)), (5.8, -3.5, Z(11.5)), (5.6, -4.3, Z(3.1))],
            -1: [(-5.0, 0.8, Z(20.0)), (-5.6, 2.8, Z(11.2)), (-5.6, 5.4, Z(3.1))]}
    for sx, J in legs.items():
        ops += leg_ops2(J, sx)
        fo, fd = foot_ops(J[2], (0.1 * sx, -1.0, 0), side=sx, s=1.1)
        ops += fo
        det += fd
    # ---- arms: right hanging, dragging the club; left swinging forward with a clenched fist
    arms = {-1: [(-9.6, 0.6, Z(37.8)), (-12.6, 1.4, Z(27.0)), (-12.6, -0.2, Z(18.2))],
            1: [(9.6, 0.6, Z(37.8)), (12.2, -3.0, Z(29.0)), (11.6, -7.2, Z(22.8))]}
    elbows = []
    for sx, J in arms.items():
        ao, el = arm_ops(J, sx)
        ops += ao
        elbows.append(el)
    ops += fist_ops((11.4, -8.6, Z(20.9)), (0.0, -0.75, -0.65), (0.6, -0.5, 0.6), s=1.2)
    fist_r = np.array([-12.7, -0.9, Z(16.0)])
    club_end = np.array([-12.2, 16.6, Z(2.3)])  # the head drags on the ground
    c_ops, cinfo = club_ops(fist_r, club_end, seed)
    grip = grip_ops(fist_r, club_end - fist_r, (-1.0, -0.2, 0.3), 1.55, wrist=arms[-1][2], thumb_end=-1)
    # ---- field
    los, his = zip(*[p.bbox() for op, p, _k in ops + det + c_ops + grip if op == "add"])
    lo, hi = np.min(los, 0) - 2.0, np.max(his, 0) + 2.0
    f = Field(lo, hi, h)
    f.apply_ops(ops)  # windows sized to the largest later blend radius (#99)
    # ---- hide: subtle large-scale variation and faint fine texture in a band around the skin
    idx = np.nonzero(np.abs(f.d) < 0.8)
    Pk = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    nA, nB = Noise3(5.0, seed), Noise3(1.2, seed + 1)
    f.d[idx] = (f.d[idx] + 0.2 * nA(Pk[:, 0], Pk[:, 1], Pk[:, 2]) + 0.025 * nB(Pk[:, 0], Pk[:, 1], Pk[:, 2])).astype(np.float32)
    for op, p, k in det:
        f.apply(p, op, k)
    # ---- skin folds: under the belly, under the pectorals, neck rolls, elbow creases
    crease(f, (0, -3.0, Z(25.5)), _fan(0, 200, -42, 21), r=0.3, depth=0.15, roll=np.array([0, 0, 0.55]))  # belly underside
    for sx in (-1, 1):
        crease(f, (sx * 3.6, -2.0, Z(31.0)), _fan(sx * 10, 70, -48, 8), r=0.22, depth=0.1)  # under the pectorals
    for z, span in ((Z(43.6), 80), (Z(44.8), 60)):
        crease(f, (0, -1.2, z), _fan(180, span, 0, 15), r=0.22, depth=0.06, t_max=8.0)  # creases between the neck rolls
    crease(f, (0, -1.6, Z(41.6)), _fan(0, 90, -10, 9), r=0.2, depth=0.1)  # under the double chin
    for E, fr_u, ua in elbows:
        for k, off in enumerate((-0.35, 0.35)):
            o = E + _n(ua) * off
            side = _n(np.cross(fr_u, ua))
            dirs = [_n(fr_u + side * t) for t in np.linspace(-0.9, 0.9, 6)]
            crease(f, o, dirs, r=0.17, depth=0.08)
    rng_h = np.random.default_rng(seed + 9)
    for sx in (-1, 1):
        nip = f.surface_point((sx * 3.8, -2.0, Z(31.0)), (sx * 0.15, -1, -0.25))
        if nip is not None:
            nn_ = grad(f, nip)
            f.add(Ellipsoid(nip - nn_ * 0.25, (0.8, 0.8, 0.32), _basis(nn_, (0, 0, 1))), k=0.3)  # areola
            f.add(Sphere(nip, 0.28), k=0.1)  # nipple
        # fat folds at the flanks above the belt, over the love handles
        crease(f, (sx * 4.0, 0.6, Z(23.6)), _fan(sx * 100, 45, -8, 7), r=0.3, depth=0.14)
    # spine furrow down the back between the erectors
    rays = [((0, 0.0, Z(z)), (0, 1, 0.05)) for z in np.linspace(23.0, 38.5, 6)]
    pts = [p + nn * 0.5 for p, nn in rays_points(f, rays, t_max=12.0)]
    if len(pts) > 2:
        tube(f, pts, 0.7, k=0.9, op="sub")
    # veins over the biceps and down the forearms; healed scars on the chest and the left upper arm
    for i, (sx, J) in enumerate(arms.items()):
        S_, E_, W_ = (np.asarray(j, float) for j in J)
        vein(f, E_ + (W_ - E_) * 0.05, W_ - E_, float(np.linalg.norm(W_ - E_)) * 0.85, (math.radians(-110 if sx < 0 else 110), 0.35), seed + i, r=0.2)
        vein(f, S_ + (E_ - S_) * 0.35, E_ - S_, float(np.linalg.norm(E_ - S_)) * 0.55, (math.radians(-90), 0.3), seed + 11 + i, r=0.2)
    scar(f, [((0, -1.0, Z(36.4 - 0.9 * k)), _n((-0.7 + 0.25 * k, -1, 0.0))) for k in range(7)])
    aS, aE = np.asarray(arms[1][0], float), np.asarray(arms[1][1], float)
    scar(f, [(aS + (aE - aS) * (0.25 + 0.08 * k), _n((1.0, -0.4 + 0.3 * k, 0.4))) for k in range(5)])
    # coarse hair: on the breastbone and down the belly line, the forearms and the shins
    hair_patch(f, (0, -1.0, Z(34.5)), _cone_dirs((0, -1, 0.05), 26, 70, rng_h), (0, 0, -1), rng_h, ln=1.0)
    hair_patch(f, (0, -2.0, Z(24.5)), _cone_dirs((0, -1, -0.15), 10, 18, rng_h), (0, 0, -1), rng_h, ln=0.8)
    for sx, J in arms.items():
        E_, W_ = np.asarray(J[1], float), np.asarray(J[2], float)
        for t in np.linspace(0.15, 0.85, 6):
            o = E_ + (W_ - E_) * t
            hair_patch(f, o, _cone_dirs(_perp((sx, -0.3, 0.2), W_ - E_), 55, 7, rng_h), W_ - E_, rng_h, ln=0.8)
    for sx, J in legs.items():
        K_, A_ = np.asarray(J[1], float), np.asarray(J[2], float)
        for t in np.linspace(0.15, 0.8, 5):
            hair_patch(f, K_ + (A_ - K_) * t, _cone_dirs(_perp((sx * 0.6, -1, 0), A_ - K_), 70, 7, rng_h), A_ - K_, rng_h, ln=0.85)
        # creases behind the knee
        crease(f, K_ + np.array([0, 0.5, 0.4]), _fan(180, 70, 0, 6), r=0.2, depth=0.08)
    # navel
    nav = f.surface_point((0, -3.0, Z(24.0)), (0, -1, 0.05))
    if nav is not None:
        f.sub(Ellipsoid(nav + np.array([0, -0.2, 0]), (0.55, 0.5, 0.8)), k=0.2)
    # a few warts on the face and shoulders only
    rng = np.random.default_rng(seed)
    wart_rays = list(hinfo["warts"])
    for sx in (-1, 1):
        for d in ((sx * 0.6, -0.2, 0.8), (sx * 0.9, 0.3, 0.35), (sx * 0.4, 0.6, 0.7)):
            wart_rays.append((np.array([sx * 9.6, 0.6, Z(37.8)]), _n(d)))
    for o, d in wart_rays:
        p = f.surface_point(o, d, t_max=15.0)
        if p is not None:
            f.add(Sphere(p - d * 0.12, rng.uniform(0.3, 0.45)), k=0.12)
    # ---- belt: a thick leather strap with a buckle and knotted cords
    belt = []
    for a in np.radians(np.arange(0, 360, 5)):
        dz = -1.2 * max(0.0, -math.sin(a))  # dips under the belly at the front
        dirv = np.array([math.cos(a), math.sin(a), 0])
        p = f.surface_point((0, 0.8, Z(19.3) + dz), dirv, t_max=15.0)
        if p is not None:
            belt.append((p, _n(dirv)))
    # crude hide strap: uneven width, its two edges stitched with a running thong
    wob = np.random.default_rng(seed + 4)
    hw = 1.25 + 0.18 * np.sin(np.linspace(0, 5 * math.pi, len(belt)) + wob.uniform(0, 6)) + wob.normal(0, 0.05, len(belt))
    edges = []
    for i, ((a, na), (b, nb)) in enumerate(zip(belt, belt[1:] + belt[:1])):
        tang = b - a
        Ls = float(np.linalg.norm(tang))
        if Ls < 1e-6:
            continue
        nrm = _n((na + nb) / 2)
        tang = _n(tang - nrm * (tang @ nrm))
        up = np.cross(tang, nrm)
        Rb = np.stack([tang, nrm, up], 1)
        edges.append(((a + b) / 2, nrm, tang, up, hw[i]))
    for (m0, n0, _t0, u0, w0), (m1, n1, _t1, u1, w1) in zip(edges, edges[1:] + edges[:1]):
        q = [m0 + n0 * 0.45 + u0 * w0, m1 + n1 * 0.45 + u1 * w1, m1 + n1 * 0.45 - u1 * w1, m0 + n0 * 0.45 - u0 * w0]
        f.add(Slab(q[0], q[1], q[2], 1.2), k=0.04)
        f.add(Slab(q[0], q[2], q[3], 1.2), k=0.04)
    if not config.FDM:
        for j, (m, nrm, tang, up, w_) in enumerate(edges):
            if j % 2:
                continue
            for e in (-1, 1):
                q = m + nrm * 0.98 + up * e * (w_ - 0.38)
                f.sub(Cone(q - tang * 0.22, q + tang * 0.22, 0.075), k=0.02)  # stitches along the edges
    # buckle at the front, a little off-centre
    fb = min(belt, key=lambda q: np.linalg.norm(q[1] - _n((-0.25, -1, 0))))
    bp, bn = fb
    bt = _n(np.cross((0, 0, 1), bn))
    Rb = np.stack([bt, bn, np.cross(bt, bn)], 1)
    bc = bp + bn * 1.15
    f.add(Box(bc, (1.7, config.fdm_pick(0.42, 0.6), 1.75), 0.25, Rb), k=0.1)
    f.sub(Box(bc + bn * config.fdm_pick(0.35, 0.6), (config.fdm_pick(1.0, 0.85), 0.4, config.fdm_pick(1.05, 0.9)), 0.15, Rb), k=0.05)
    f.add(Cone(bc + bt * 1.3 + bn * 0.05, bc - bt * 0.4 + bn * 0.1, config.r_haft(0.35)), k=0.05)  # prong
    f.add(Box(bp + bn * 0.8 - bt * 3.0 - np.array([0, 0, 1.4]), (0.95, config.fdm_pick(0.4, 0.6), 2.2), 0.3,
              rot_matrix(0, 0, 0) @ Rb), k=0.2)  # strap end tucked and hanging
    # rawhide thongs knotted at the hips, the loose ends hanging
    for sx in (-1, 1):
        kp = min(belt, key=lambda q: np.linalg.norm(q[1] - _n((sx, -0.35, 0))))
        kc = kp[0] + kp[1] * 1.15
        f.add(Ellipsoid(kc, (0.8, 0.75, 0.7)), k=0.2)
        f.add(Ellipsoid(kc + np.array([sx * 0.45, -0.3, 0.25]), (0.55, 0.5, 0.45)), k=0.15)  # second throw of the knot
        for j, (dx, ln) in enumerate(((-0.4, 3.4), (0.45, 2.6))):
            a0 = kc + np.array([dx, -0.2, -0.4])
            tube(f, [a0, a0 + np.array([sx * 0.3, -0.25, -ln * 0.5]), a0 + np.array([sx * 0.15 + 0.2 * j, -0.1, -ln])],
                 [config.r_haft(0.42), config.r_haft(0.38), config.r_haft(0.32)], k=0.12)
    # ---- loincloth: two hide flaps hanging from the belt in irregular folds, the hem torn into tatters
    th = config.fdm_pick(1.0, 1.2)
    nl = 19

    def flap(y_top, y_bot, z_top, z_bot, half, sgn, sd):
        r_ = np.random.default_rng(sd)
        ph = r_.uniform(0, 6.3, 3)
        fr = (1.3, 2.9, 5.1)
        am = (1.0, 0.6, 0.3)
        prof = lambda x: sum(a_ * math.sin(f_ * x + p_) for a_, f_, p_ in zip(am, fr, ph))
        tatter = r_.uniform(-0.6, 0.6, nl)
        lines = []
        for i in range(nl):
            x = (-1 + 2 * i / (nl - 1)) * half
            fold = prof(x) * sgn
            # ragged hem: long tongues with torn notches between them
            tongue = 0.9 * max(0.0, math.sin(i * 1.9 + ph[0])) ** 3
            zb = z_bot + tatter[i] - tongue + 0.25 * x / half
            pts = [(x, y_top(x), z_top), (x * 1.03, y_top(x) + sgn * 0.6 + fold * 0.25, z_top - 2.5),
                   (x * 1.06, y_bot(x) + fold * 0.7, (z_top + zb) / 2 - 1.0), (x * 1.1, y_bot(x) + sgn * 0.25 + fold, zb)]
            lines.append(polyline(pts))
        out = []
        for A, B in zip(lines[:-1], lines[1:]):
            out += membrane_ops(A, B, th, nu=12, nv=1, sag=0.0, hint=(0, sgn, 0))
        return out

    front = flap(lambda x: -6.2 - 0.03 * x, lambda x: -7.4 - 0.08 * (x + 3.6), Z(18.6), Z(8.4), 3.9, -1, seed + 21)
    back = flap(lambda x: 6.6, lambda x: 7.9 - 0.12 * x, Z(19.4), Z(9.5), 4.4, 1, seed + 22)
    for op, p, k in front + back:
        f.apply(p, op, k)
    # torn notches and a couple of holes in the hide
    for x, y, z, r in ((-1.6, -7.9, Z(8.2), 0.65), (1.4, -8.3, Z(8.0), 0.55),
                       (0.2, 8.4, Z(9.4), 0.65), (-2.8, 8.3, Z(9.7), 0.5)):
        f.sub(Ellipsoid((x, y, z), (r * 0.7, 1.5, r * 1.6)), k=0.12)
    if not config.FDM:  # a stitched repair across the back flap
        seam = [p for p, nn in rays_points(f, [((x, 4.0, Z(14.0) + 0.25 * x), (0, 1, 0)) for x in np.linspace(-3.0, 2.6, 8)], off=0.05, t_max=8.0)]
        for p0, p1 in zip(seam[:-1], seam[1:]):
            f.sub(Cone(p0, p1, 0.1), k=0.04)
            m_ = (p0 + p1) / 2
            f.sub(Cone(m_ + np.array([0, 0, -0.45]), m_ + np.array([0, 0, 0.45]), 0.08), k=0.03)
    trophies = []
    trophies += skull_ops((8.7, -1.2, Z(14.6)), yaw=-60, pitch=-10, scale=0.72, jaw=True)
    trophies += skull_ops((-3.6, 8.6, Z(15.0)), yaw=180 + 20, pitch=-5, scale=0.6, jaw=True)
    trophies += bone_ops((-8.4, -1.2, Z(17.0)), (-8.9, -0.4, Z(11.2)), r=0.5, knob=0.75)
    trophies += bone_ops((-8.2, 1.4, Z(17.0)), (-9.4, -1.6, Z(11.6)), r=0.5, knob=0.75)
    for a, b in (((8.4, -1.0, Z(18.6)), (8.7, -1.2, Z(16.2))), ((-3.6, 8.2, Z(19.0)), (-3.6, 8.6, Z(16.4))),
                 ((-8.0, -0.3, Z(19.0)), (-8.5, -0.3, Z(16.6)))):
        trophies.append(("add", Cone(a, b, config.r_haft(0.45)), 0.15))  # cords from the belt
    for op, p, k in trophies:
        f.apply(p, op, k)
    # ---- club and gripping hand
    for op, p, k in c_ops:
        f.apply(p, op, k)
    club_details(f, cinfo)
    for op, p, k in grip:
        f.apply(p, op, k)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    global HEAD_TOP
    top = f.surface_point(head_c, (0, 0, 1))
    HEAD_TOP = float(top[2] - H) if top is not None else None
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the head above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ogre.py",
#  "items": [
#   {"id": "detail:ogre", "name": "Ogre", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 50.0, "preview": "dnd-minis/previews/detail/ogre.jpg", "hp": 59, "armor_class": 11, "challenge": 2.0, "stat_block": "Ogre (SRD 5.1)", "engraved": "HP 59",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "damage": ["bludgeoning", "piercing"],
#     "environment": ["arctic", "caves", "coast", "desert", "feywild", "forest", "grassland", "hills", "jungle", "mountain", "plane-of-earth", "ruins", "swamp", "underdark"],
#     "features": ["hide flaps", "muscular", "scars", "tusks"],
#     "gear": ["belt", "bones", "skulls"],
#     "pose": ["lumbering"],
#     "race": ["ogre"],
#     "role": ["brute"],
#     "weapons": ["greatclub"]}}
#  ]}
# ///
