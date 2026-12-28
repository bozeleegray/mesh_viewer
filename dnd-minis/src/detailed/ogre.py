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

from detailed.canine import _basis, _n
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Cone, Ellipsoid, Sphere, frame

META = {"name": "Ogre", "diam": 50.0, "size": "L", "height": 50.0, "color": (150, 140, 112)}
TAGS = {"category": "monster", "race": "ogre", "creature_type": "giant", "role": "brute",
        "weapons": ["greatclub"], "gear": ["belt", "skulls", "bones"], "armor": "none", "features": ["tusks", "scars",
        "hide flaps", "muscular"], "pose": "lumbering"}
INFO = {}


def build():
    return rustmodel.build("ogre", INFO)  # dnd-models/src/models/ogre.rs


# used by other Python models

def grad(f, p):
    p = np.asarray(p, float)
    o = np.eye(3) * f.h
    g = np.array([f.sample([p + o[k]])[0] - f.sample([p - o[k]])[0] for k in range(3)])
    return _n(g) if np.linalg.norm(g) > 1e-9 else np.array([0, -1.0, 0])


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


def measure_height(m):
    """Crown of the head above the base top."""
    return INFO["head_top"]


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
