"""Owlbear (#73), Large, 50 mm base: reared up on its hind legs to threaten, the right forelimb
raised high and the left swiping forward with the claws spread, the head thrust forward and the
beak gaping in a roar.

Realism pass: a grizzly build rather than a plush toy. A long torso leaning forward from heavy
haunches: a tucked abdomen (no pot belly), a deep ribcage and broad chest, and the grizzly's big
shoulder hump of muscle rising behind the neck. Heavy forelimbs without joint balls: a deltoid and
triceps mass on the upper arm, a point of the elbow, a thick forearm with its muscle belly high on the
extensor side and a mass of long hanging fur behind. Bear forepaws: a broad flat paw with five short
toes in a shallow arc, long, curved, tapering claws spread in a swipe, digital, metacarpal and carpal
pads. Powerful hind legs: one thigh mass over the hamstrings and rump, a kneecap, a calf with an
Achilles tendon to the heel, and long plantigrade feet flat on the ground with five toes and short
claws.
Great-horned-owl head: a broad, flat-faced skull; a facial disc of two dishes with radiating
feather grooves, framed by a rim of two staggered rows of short pointed feathers; deep-set, forward
eyes with large pupils sunk in sockets under a heavy feathered brow ridge that drops in a V-shaped
scowl to the beak; a strongly hooked, laterally compressed raptor beak (cere with nostrils, the
culmen curving down to a sharp hook, the lower mandible dropped for an open gape whose corners run
back under the facial feathers); bristle feathers over the base of the beak; ear tufts of three
layers of curved, graded feathers rising from the outer ends of the brows.
Feathers and fur: carved overlapping feather rows (FeatherFur, scalloped tips staggered row to row)
on the crown, nape, throat and breast, small on the head and larger on the breast, grading into
directional lock fur (bugbear.LockFur) on the body: short on the paws and feet, long on the hump,
flanks, forearm backs and breeches.
Packed-earth base with a few stones.

Second realism pass: the ear tufts no longer fan out into eight separate feathers (they read as antlers
or fingers); the feathers lie bundled in one tapering tuft that sweeps back and out, only the tips
parting into feathered ends. The stub tail is smaller and tucked into the rump fur instead of standing
out as a ball, and the palm's metacarpal pad on the raised paw is a broad low bar instead of a lip.

Conventions: millimetres, Z up, the owlbear faces -Y, x > 0 is its left side.
"""
import math
import numpy as np

from detailkit import config, rustmodel
from detailkit.sdf import Cone, Ellipsoid, Noise3, Sphere, frame, rot_matrix
from detailed.bugbear import _seg_ell
from detailed.canine import FlatCone, _n, _smoothstep, fur_pass, paw_frame, surface_groove
from detailed.parts import bezier_tube_ops

META = {"name": "Owlbear", "diam": 50.0, "size": "L", "height": 45.0, "color": (150, 128, 104)}
TAGS = {"category": "monster", "race": "owlbear", "creature_type": "monstrosity", "role": "monster",
        "weapons": [], "gear": [], "armor": "none", "features": ["open mouth", "fur", "feathers", "claws", "beak"], "pose": "rearing"}
INFO = {}


def grad(f, p, e=None):
    """Unit outward normal of the field at p (central differences)."""
    e = f.h if e is None else e
    p = np.asarray(p, float)
    o = np.eye(3) * e
    g = np.array([f.sample([p + o[k]])[0] - f.sample([p - o[k]])[0] for k in range(3)])
    return _n(g) if np.linalg.norm(g) > 1e-9 else np.array([0, -1.0, 0])


def lerp(a, b, t):
    a = np.asarray(a, float)
    return a + (np.asarray(b, float) - a) * t


def bez(p0, p1, p2, t):
    p0, p1, p2 = (np.asarray(p, float) for p in (p0, p1, p2))
    return (1 - t) ** 2 * p0 + 2 * (1 - t) * t * p1 + t ** 2 * p2


def foreleg_ops(J, down):
    """Heavy bear forelimb: humerus, a deltoid / triceps mass, point of the elbow, a thick forearm
    with its muscle belly high on the extensor side, a mass of long hanging fur behind the forearm and
    a broad wrist. No joint spheres. J: shoulder, elbow, wrist; down: the side the fur hangs to."""
    sh, el, wr = (np.asarray(p, float) for p in J)
    down = _n(down)
    ops = [("add", Cone(sh, el, 4.0, 3.3), 1.0),  # upper arm
           ("add", Cone(el, wr, 3.2, 2.35), 0.8)]  # forearm
    ext = _n(np.cross(_n(el - sh), _n(wr - el)))  # normal of the arm plane
    back = _n(el - sh - _n(wr - el) * ((el - sh) @ _n(wr - el)))  # away from the elbow crook
    ops.append(("add", _seg_ell(sh, el, 0.35, (4.3, 4.4, 4.6), up=back), 1.2))  # deltoid / triceps mass
    ops.append(("add", _seg_ell(sh, el, 0.75, (3.2, 3.5, 2.6), off=back * 0.9, up=back), 0.9))  # triceps over the elbow
    ops.append(("add", Sphere(el + back * 2.0, 1.7), 0.8))  # point of the elbow (olecranon)
    ops.append(("add", _seg_ell(el, wr, 0.28, (3.3, 3.5, 3.5), off=back * 0.4, up=back), 0.9))  # forearm muscle belly
    ops.append(("add", _seg_ell(el, wr, 0.5, (2.2, 2.4, 3.6), off=down * 1.7 + back * 0.5, up=down), 0.9))  # hanging forearm fur
    ops.append(("add", _seg_ell(el, wr, 0.92, (2.7, 2.2, 1.7), up=ext), 0.6))  # broad wrist
    return ops


def hindleg_ops(J, sx):
    """Powerful bear hind leg: one thigh mass over the femur, hamstrings and rump, a kneecap, a calf
    (gastrocnemius) with an Achilles tendon down to the heel. J: hip, knee, ankle."""
    hp, kn, an = (np.asarray(p, float) for p in J)
    back = np.array([0, 1.0, 0.0])
    ops = [("add", Cone(hp, kn, 4.6, 3.4), 1.2),  # femur under the thigh
           ("add", Cone(kn, an, 3.2, 2.0), 0.9)]  # shin
    ops.append(("add", _seg_ell(hp, kn, 0.42, (4.0, 4.6, 5.8), off=np.array([sx * 0.4, 0.4, 0]), up=-back), 1.4))  # thigh
    ops.append(("add", Ellipsoid(hp + np.array([sx * 0.6, 2.2, -1.4]), (3.4, 3.5, 4.8), rot_matrix(-15, 0, 0)), 1.4))  # hamstrings / rump
    ops.append(("add", Sphere(kn - back * 1.4 + np.array([0, 0, 0.3]), 1.8), 0.8))  # kneecap
    ops.append(("add", _seg_ell(kn, an, 0.3, (2.6, 2.8, 3.4), off=back * 1.1, up=back), 1.0))  # calf
    ops.append(("add", Cone(lerp(kn, an, 0.45) + back * 1.5, an + back * 1.0 + np.array([0, 0, -0.7]), 1.3, 0.95), 0.6))  # Achilles
    return ops


def beak_ops(pts_fn, n, w0, w1, h0, h1, side, k=0.12):
    """Laterally compressed horn sheath along a curve: ellipsoids with half width w and half depth h
    (in the plane of the curve) tapering from the base to the tip."""
    ops = []
    ts = np.linspace(0.0, 1.0, n + 1)
    side = _n(side)
    for t0, t1 in zip(ts[:-1], ts[1:]):
        a, b = pts_fn(t0), pts_fn(t1)
        tm = 0.5 * (t0 + t1)
        tg = _n(b - a)
        pp = _n(np.cross(tg, side))
        sd = np.cross(pp, tg)
        Mx = np.stack([sd, pp, tg], 1)
        rad = (config.r_feature(w0 + (w1 - w0) * tm), config.r_feature(h0 + (h1 - h0) * tm),
               0.5 * np.linalg.norm(b - a) + 0.6 * config.r_feature(w0 + (w1 - w0) * tm))
        ops.append(("add", Ellipsoid(0.5 * (a + b), rad, Mx), k))
    return ops


def head_ops(c, R, s=1.0):
    """Great-horned-owl head. c: cranium centre; R: local-to-world rotation (local -Y forward); s:
    scale. Returns (body ops, detail ops, info). The disc, brow, beak and tufts are details applied
    after the fur pass."""
    C = np.asarray(c, float)
    P = lambda q: C + s * (R @ np.asarray(q, float))
    E = lambda q, rad, RR=None: Ellipsoid(P(q), np.asarray(rad, float) * s, R if RR is None else R @ RR)
    rf = config.r_feature
    body, det = [], []
    body.append(("add", E((0, 0.5, 0.4), (4.8, 4.0, 3.9)), 0.0))  # broad cranium
    body.append(("add", E((0, -1.5, -0.7), (4.7, 3.0, 3.7)), 1.2))  # flat face mass
    body.append(("add", E((0, 2.0, -2.6), (4.3, 3.6, 3.4)), 1.5))  # back of the head into the neck
    body.append(("add", E((0, -1.8, -3.6), (3.2, 2.6, 1.9)), 1.2))  # chin and throat under the beak
    for sx in (-1, 1):
        body.append(("add", E((sx * 3.55, -0.8, -1.3), (1.6, 2.6, 2.8)), 0.9))  # cheek ruff behind the disc
    # ---- details after the fur pass
    for sx in (-1, 1):
        det.append(("sub", Sphere(P((sx * 2.0, -7.55, -0.5)), 4.45 * s), 0.6))  # the two dishes of the facial disc
    det.append(("add", E((0, -3.75, 0.9), (0.85, 0.8, 1.7)), 0.5))  # feathered ridge between the dishes
    # beak: cere, a hooked upper mandible flattened side to side, the lower mandible dropped for the gape
    side = R @ np.array([1.0, 0, 0])
    det.append(("add", E((0, -4.15, 0.1), (1.0, 0.85, 0.8)), 0.3))  # cere
    for sx in (-1, 1):
        det.append(("sub", E((sx * 0.45, -4.85, 0.35), (0.16, 0.2, 0.12)), 0.04))  # nostrils in the cere
    u0, u1, u2 = P((0, -4.35, 0.15)), P((0, -6.9, 0.1)), P((0, -6.35, -3.05))
    det += beak_ops(lambda t: bez(u0, u1, u2, t), 14, 0.95 * s, 0.17 * s, 1.15 * s, 0.22 * s, side, k=0.12 * s)  # culmen and hook
    det.append(("add", E((0, -5.0, -0.75), (0.82, 1.0, 0.95)), 0.25))  # base of the upper mandible, deep
    l0, l1, l2 = P((0, -3.9, -1.95)), P((0, -5.1, -2.6)), P((0, -5.15, -4.15))
    det += beak_ops(lambda t: bez(l0, l1, l2, t), 9, 0.78 * s, 0.22 * s, 0.6 * s, 0.22 * s, side, k=0.1 * s)  # lower mandible
    det.append(("sub", E((0, -4.7, -2.0), (0.55, 1.15, 0.55), rot_matrix(-20, 0, 0)), 0.08))  # the open gape
    for sx in (-1, 1):
        det.append(("sub", Cone(P((sx * 0.75, -4.4, -1.55)), P((sx * 2.3, -3.25, -2.0)), 0.24 * s), 0.12))  # gape corners
    info = {"P": P, "R": R, "s": s, "skull": P((0, 1.0, 1.0)), "face": P((0, -2.0, 0.0)),
            "eyes": [P((sx * 1.95, -3.0, 0.15)) for sx in (-1, 1)], "nape": P((0, 2.6, -1.0)),
            "beak": P((0, -5.5, -1.5))}
    return body, det, info


def build():
    return rustmodel.build("owlbear", INFO)  # dnd-models/src/models/owlbear.rs


def measure_height(m):
    """Crown of the head above the base top (ear tufts excluded)."""
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/owlbear.py",
#  "items": [
#   {"id": "detail:owlbear", "name": "Owlbear", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 45.0, "hp": 59, "armor_class": 13, "challenge": 3.0, "stat_block": "Owlbear (SRD 5.1)", "engraved": "HP 59",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["feywild", "forest", "hills", "jungle", "mountain"],
#     "features": ["beak", "claws", "feathers", "fur", "open mouth"],
#     "pose": ["rearing"],
#     "race": ["owlbear"],
#     "role": ["monster"]}}
#  ]}
# ///
