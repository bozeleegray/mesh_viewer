"""Wolf (#67), Medium, 25 mm base: a lean grey wolf stalking with its left fore paw raised (pads
showing) and the right hind leg pushing off, head low and level with the shoulders, snarling.

Realism pass: lean grey-wolf build with a deep, laterally narrow keel chest down to the elbows, a
sharp tuck-up into a slim loin and a sloping croup; long legs set close under the narrow chest.
Canine legs without joint balls: point of shoulder, upper arm, point of elbow, a forearm with its
muscle belly on the upper front, flat carpus with the carpal pad behind, a short sloping pastern and
compact oval paws (four arched toes, claws, dewclaw, digital and metacarpal pads); hindquarters as
one smooth thigh mass, gaskin with its muscle belly, an Achilles tendon to the point of the hock and a
long, near-vertical metatarsus. Long wedge head (a copy of the canine kit's head, stretched): flat
forehead dropping in a defined stop to a long, tapering muzzle, nose leather with comma nostrils and
a philtrum, transverse snarl wrinkles across the nose bridge and side wrinkles, the upper lip curled
off the canines, almond eyes under a furrowed brow. Short, broad-based triangular ears with rounded
tips, a deep inner cup and guard-hair tufts, set back for the snarl. Directional lock fur
(bugbear.LockFur) graded by region, carved into the coat rather than stuck on: velvet on the muzzle,
short and close on the face and lower legs, medium on the body (the saddle uses the body's pattern,
only deeper, so there is no seam along the back), the coat carried down over the upper legs, longer
hanging feathering behind the forearms (over a feathering volume) and on the breeches, long tiers in
the neck ruff, chest bib and swept-back cheek ruff. A bushy, straight-hanging tail brush reaching the
hocks, its long locks parted by shallow V grooves that twist slightly down the tail and converge on
the pointed tip. Earth-and-pebble base with grass tufts."""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Sphere, field_from_ops, frame, rot_matrix
from detailed.bugbear import LockFur, _seg_ell, first_hit
from detailed.canine import FlatCone, _n, _tip, fur_pass, paw_frame, surface_details
from detailed.membrane import polyline
from detailed.parts import bezier_tube_ops

META = {"name": "Wolf", "diam": 25.0, "size": "M", "height": 19.0, "color": (162, 156, 146)}
TAGS = {"category": "monster", "race": "wolf", "creature_type": "beast", "role": "animal",
        "weapons": [], "gear": [], "armor": "none", "features": ["snarl", "fur", "claws", "tail"],
        "pose": "stalking"}
HEAD_TOP = None


def lerp(a, b, t):
    a = np.asarray(a, float)
    return a + (np.asarray(b, float) - a) * t


# ------------------------------------------------------------------ skeleton
def skeleton(H):
    g = H + 0.15  # paw soles sit just into the textured ground
    S = {"g": g}
    S["head_c"] = np.array([0.4, -6.0, g + 16.0])
    S["head_R"] = rot_matrix(-10.0, 0.0, 12.0)
    # legs: front = point of shoulder, elbow, carpus, paw; hind = hip, stifle, hock, paw.
    # The chest is narrow, so the legs stand close together under it (x ~ +-1.5).
    S["rf"] = [(-1.55, -4.1, g + 11.2), (-1.5, -2.5, g + 8.1), (-1.5, -3.0, g + 2.3), (-1.5, -3.55, g + 0.85)]
    S["lf"] = [(1.55, -4.1, g + 11.2), (1.65, -2.9, g + 8.1), (1.7, -5.0, g + 5.7), (1.7, -4.75, g + 4.25)]
    S["lh"] = [(1.55, 6.0, g + 11.6), (1.75, 4.0, g + 7.5), (1.7, 7.3, g + 3.75), (1.65, 6.75, g + 0.85)]
    S["rh"] = [(-1.55, 6.0, g + 11.6), (-1.75, 4.6, g + 7.2), (-1.7, 8.25, g + 3.9), (-1.7, 8.5, g + 1.0)]
    return S


# ------------------------------------------------------------------ legs
def foreleg_ops(J):
    """Upper arm, point of elbow, forearm with its muscle belly, flat carpus with the carpal pad on the
    back, and a short sloping pastern. No joint spheres: the segments blend smoothly."""
    sh, el, wr, pw = (np.asarray(p, float) for p in J)
    rh = config.r_haft
    ops = [("add", Cone(sh, el, 1.1, 0.82), 0.45),  # upper arm (humerus) under the shoulder muscles
           ("add", Cone(el, wr, 0.9, rh(0.56)), 0.3),  # forearm
           ("add", Cone(wr, pw, rh(0.56), rh(0.53)), 0.18)]  # pastern
    fwd = _n(np.cross((1, 0, 0), _n(wr - el)))  # cranial side of the forearm
    if fwd[1] > 0:
        fwd = -fwd
    ops.append(("add", _seg_ell(sh, el, 0.35, (0.95, 1.05, 1.6), off=fwd * 0.2, up=fwd), 0.5))  # triceps / brachium
    ops.append(("add", _seg_ell(el, wr, 0.24, (0.84, 0.95, 1.75), off=fwd * 0.1, up=fwd), 0.35))  # forearm muscle belly
    ops.append(("add", Sphere(el - fwd * 0.55 + _n(wr - el) * 0.1, 0.48), 0.3))  # point of the elbow (olecranon)
    ops.append(("add", _seg_ell(el, wr, 0.3, (0.5, 0.5, 1.4), off=-fwd * 0.45, up=fwd), 0.35))  # feathering behind the forearm
    ops.append(("add", _seg_ell(el, wr, 0.97, (0.56, 0.58, 0.5), up=fwd), 0.15))  # carpus, flattened
    ops.append(("add", Sphere(wr - fwd * 0.38 + _n(el - wr) * 0.05, 0.27), 0.1))  # carpal pad behind the wrist
    return ops


def hindleg_ops(J):
    """Thigh mass, gaskin with its muscle belly, Achilles tendon to the point of the hock, and a long
    metatarsus (the hock is a flat joint, not a ball)."""
    hp, st, hk, pw = (np.asarray(p, float) for p in J)
    rh = config.r_haft
    ops = [("add", Cone(hp, st, 1.35, 0.85), 0.5),  # femur under the thigh
           ("add", Cone(st, hk, 0.95, rh(0.56)), 0.3),  # gaskin (second thigh)
           ("add", Cone(hk, pw, rh(0.62), rh(0.56)), 0.15)]  # metatarsus
    back = np.array([0, 1.0, 0.0])
    ax = _n(hk - st)
    ops.append(("add", _seg_ell(st, hk, 0.26, (0.72, 0.98, 1.4), off=back * 0.3, up=-back), 0.35))  # gaskin muscle belly
    ops.append(("add", Cone(st + (hk - st) * 0.3 + back * 0.6, hk + back * 0.42 + (0, 0, 0.1), 0.42, 0.3), 0.3))  # Achilles
    ops.append(("add", Sphere(hk + back * 0.38 + ax * 0.08, 0.34), 0.18))  # point of the hock (calcaneus)
    ops.append(("add", Sphere(st - back * 0.35, 0.5), 0.3))  # stifle / kneecap
    return ops


def paw_ops(c, f, u, s=1.0, front=True, side=1, pads=False):
    """Compact oval canine paw (after canine.paw_ops, tightened): sole centre c, toe direction f,
    dorsal direction u. Four arched toes, the middle two longest and close together, short claws, a
    dewclaw on the inner side of a forepaw; digital and a heart-shaped metacarpal pad when the sole
    shows. Returns (body ops, detail ops)."""
    M = paw_frame(f, u)
    P = lambda q: np.asarray(c, float) + s * (M @ np.asarray(q, float))
    rf = config.r_feature
    body, det = [], []
    body.append(("add", Ellipsoid(P((0, -0.15, 0.55)), np.array([0.72, 0.98, 0.55]) * s, M), 0.0))
    xs = np.array([-0.47, -0.16, 0.16, 0.47])
    fy = (0.6, 0.9, 0.9, 0.6)
    for x, y in zip(xs, fy):  # four toes, knuckles arched up
        body.append(("add", Ellipsoid(P((x, y, 0.4)), np.array([0.25, 0.36, 0.34]) * s, M), 0.14 * s))
        det.append(("add", Cone(P((x, y + 0.28, 0.42)), P((x * 1.04, y + 0.5, 0.1)), rf(0.15 * s), rf(0.1 * s)), 0.04))
    for x in (-0.31, 0.0, 0.31):  # clefts between the toes on the dorsal side
        det.append(("sub", Cone(P((x, 0.58, 0.85)), P((x, 1.2, 0.5)), 0.07 * s), 0.06 * s))
    if front:  # dewclaw on the inner side, above the paw
        dx = -side * 0.6
        body.append(("add", Sphere(P((dx, -0.45, 1.3)), 0.22 * s), 0.12 * s))
        det.append(("add", Cone(P((dx * 1.05, -0.35, 1.25)), P((dx * 1.12, -0.1, 0.95)), rf(0.13 * s), rf(0.1 * s)), 0.04))
    if pads:
        det.append(("add", Ellipsoid(P((0, -0.2, 0.06)), np.array([0.46, 0.36, 0.2]) * s, M), 0.05 * s))
        for x, y in zip(xs, fy):
            det.append(("add", Ellipsoid(P((x * 0.95, y - 0.02, 0.08)), np.array([0.2, 0.22, 0.14]) * s, M), 0.03 * s))
    return body, det


# ------------------------------------------------------------------ head
def head_ops(c, R, s=1.0, w=0.9, mh=0.92, jaw_open=22.0, stretch=0.16):
    """Long wedge-shaped snarling wolf head, after canine.head_ops: narrower skull, a flat forehead that
    drops in a defined stop to the muzzle bridge, and the muzzle stretched forward (every point ahead of
    the stop is pushed forward by `stretch` times its distance from it) so it tapers long and straight
    to the nose. Ears are left to ear_ops. Returns (body ops, detail ops, info)."""
    C = np.asarray(c, float)
    st = lambda q: np.array([q[0], q[1] + stretch * min(0.0, q[1] + 1.5), q[2]])
    P = lambda q: C + s * (R @ st(np.asarray(q, float)))
    Rl = lambda rx=0.0, ry=0.0, rz=0.0: R @ rot_matrix(rx, ry, rz)
    E = lambda q, rad, rr=None: Ellipsoid(P(q), np.asarray(rad, float) * s, R if rr is None else rr)
    rf = config.r_feature
    body, det, eyes, grooves = [], [], [], []
    body.append(("add", E((0, 0.15, 0.0), (1.6 * w, 2.0, 1.55)), 0.0))  # cranium
    body.append(("add", E((0, 1.25, 0.7), (0.45 * w, 1.0, 0.42)), 0.35 * s))  # occiput
    body.append(("add", E((0, -1.1, 0.55), (1.2 * w, 0.95, 0.8)), 0.45 * s))  # forehead, flat
    for sx in (-1, 1):
        body.append(("add", E((sx * 0.62 * w, -1.55, 0.72), (0.55, 0.45, 0.32), Rl(0, sx * 20, 0)), 0.2 * s))  # brow ridge
        body.append(("add", E((sx * 1.15 * w, -0.85, -0.55), (0.9 * w, 1.15, 0.85)), 0.45 * s))  # cheeks / zygomatic arch
        body.append(("add", E((sx * 1.4 * w, 0.35, -0.85), (0.8 * w, 1.2, 0.95), Rl(0, 0, sx * 15)), 0.45 * s))  # cheek ruff
    # muzzle: a straight bridge below the forehead (the stop), tapering to the nose
    for q, rad in (((0, -2.45, -0.3), (0.95 * mh, 1.1, 0.88 * mh)), ((0, -3.55, -0.42), (0.75 * mh, 1.05, 0.7 * mh)),
                   ((0, -4.55, -0.48), (0.56 * mh, 0.75, 0.56 * mh))):
        body.append(("add", E(q, rad), 0.4 * s))
    # snarl: the upper lip rolled up off the teeth, curling highest over the canine
    for sx in (-1, 1):
        body += bezier_tube_ops(P((sx * 0.92 * mh, -2.2, -0.62)), P((sx * 0.86 * mh, -3.6, -0.3)),
                                P((sx * 0.48 * mh, -4.75, -0.6)), 0.2 * s, 0.15 * s, n=8, k=0.18 * s)
    Rm = Rl(jaw_open * 0.5, 0, 0)
    body.append(("sub", Ellipsoid(P((0, -3.9, -1.25)), np.array([0.78 * mh, 2.4, 0.42]) * s, Rm), 0.12 * s))
    piv = np.array([0, -1.0, -0.9])
    Rj0 = rot_matrix(jaw_open, 0, 0)
    J = lambda q: C + s * (R @ (st(piv) + Rj0 @ (st(np.asarray(q, float)) - st(piv))))
    Rj = Rl(jaw_open, 0, 0)
    for q, rad in (((0, -2.3, -1.45), (0.85 * mh, 1.2, 0.5 * mh)), ((0, -3.45, -1.55), (0.66 * mh, 1.05, 0.42 * mh)),
                   ((0, -4.35, -1.55), (0.5 * mh, 0.6, 0.36 * mh))):
        body.append(("add", Ellipsoid(J(q), np.asarray(rad) * s, Rj), 0.3 * s))
    body.append(("add", Ellipsoid(J((0, -3.3, -1.15)), np.array([0.42 * mh, 1.3, 0.2]) * s, Rj), 0.1 * s))  # tongue
    # ---- crisp details (after the fur pass)
    det.append(("add", E((0, -4.98, -0.12), (0.46 * mh, 0.36, 0.33)), 0.1 * s))  # nose leather
    for sx in (-1, 1):
        det.append(("sub", E((sx * 0.19, -5.3, -0.16), (0.1, 0.16, 0.11), Rl(0, 0, sx * 35)), 0.04 * s))  # comma nostrils
        det.append(("sub", Cone(P((sx * 0.25, -5.28, -0.2)), P((sx * 0.4, -5.15, -0.33)), 0.06 * s), 0.03 * s))
    det.append(("sub", Cone(P((0, -5.32, -0.22)), P((0, -5.02, -0.6)), 0.055 * s), 0.04 * s))  # philtrum
    for sx in (-1, 1):
        eyes.append((P((sx * 0.28 * w, -0.95, 0.3)), R @ _n((sx * 0.6 * w, -1.0, 0.22))))
        body.append(("add", Ellipsoid(P((sx * 0.68 * w, -1.75, 0.92)), np.array([0.5, 0.28, 0.2]) * s, Rl(0, sx * 25, sx * 18)), 0.22 * s))
        for k in range(3):  # side snarl wrinkles, from the nose bridge back toward the cheek
            o = P((0, -2.7 - 0.42 * k, -0.35))
            grooves.append((o, R @ _n((sx * 0.7, -0.2, 1.0)), R @ _n((sx * 1.0, 0.3, 0.1))))
        det += bezier_tube_ops(P((sx * 0.8 * mh, -2.4, -0.92)), P((sx * 0.74 * mh, -3.6, -0.92)),
                               P((sx * 0.36 * mh, -4.8, -0.92)), 0.22 * s, 0.18 * s, n=7, k=0.08 * s)
        det += bezier_tube_ops(J((sx * 0.64 * mh, -2.5, -1.0)), J((sx * 0.58 * mh, -3.6, -1.08)),
                               J((sx * 0.28 * mh, -4.55, -1.08)), 0.2 * s, 0.17 * s, n=7, k=0.08 * s)
        det.append(("add", Cone(P((sx * 0.52 * mh, -4.15, -0.9)), P((sx * 0.47 * mh, -4.3, -1.75)), rf(0.29 * s), _tip(0.08 * s)), 0.05 * s))
        det.append(("add", Cone(J((sx * 0.41 * mh, -4.0, -1.05)), J((sx * 0.39 * mh, -3.85, -0.35)), rf(0.28 * s), _tip(0.08 * s)), 0.05 * s))
        for k in range(3):
            yk = -3.55 + 0.45 * k
            det.append(("add", Cone(P((sx * 0.68 * mh, yk, -0.92)), P((sx * 0.68 * mh, yk + 0.05, -1.28)), rf(0.22 * s), _tip(0.1 * s)), 0.04 * s))
            det.append(("add", Cone(J((sx * 0.54 * mh, yk + 0.1, -1.05)), J((sx * 0.54 * mh, yk + 0.1, -0.74)), rf(0.2 * s), _tip(0.1 * s)), 0.04 * s))
    for k in range(4):  # transverse snarl wrinkles across the nose bridge
        o = P((0, -2.6 - 0.42 * k, -0.35))
        grooves.append((o, R @ _n((-0.55, 0, 1.0)), R @ _n((0.55, 0, 1.0))))
    for k in range(6):  # incisors, upper and lower
        x = (-0.42 + 0.168 * k) * mh
        det.append(("add", Sphere(P((x, -4.82 + 0.06 * abs(k - 2.5), -0.98)), rf(0.16 * s)), 0.04 * s))
        det.append(("add", Sphere(J((x * 0.85, -4.55 + 0.05 * abs(k - 2.5), -0.98)), rf(0.15 * s)), 0.04 * s))
    info = {"eyes": eyes, "grooves": grooves, "scar": [], "s": s, "nose": P((0, -5.1, -0.2)), "muzzle0": P((0, -2.3, -0.4)),
            "muzzle1": P((0, -4.9, -0.6)), "jaw0": J((0, -2.3, -1.3)), "jaw1": J((0, -4.5, -1.3)), "brow": P((0, -1.5, 0.7)),
            "skull": P((0, 0.4, 0.3)), "nape": P((0, 1.6, 0.2))}
    return body, det, info


def ear_ops(c, R, s=1.0):
    """Short, broad-based triangular ears with rounded tips, set high on the skull and laid back and out
    for the snarl; each deeply cupped forward-out with a ridge of guard hair rising from the base of the
    cup. Added after the fur pass so the blade stays clean."""
    C = np.asarray(c, float)
    P = lambda q: C + s * (R @ np.asarray(q, float))
    rf = config.r_feature
    ops = []
    for sx in (-1, 1):
        b0 = P((sx * 0.95, 0.55, 1.15))
        tip = P((sx * 1.45, 1.45, 2.75))
        opening = R @ _n((sx * 0.45, -1.0, 0.35))
        side = np.cross(opening, tip - b0)
        t = config.fdm_pick(0.72, 1.15)
        ops.append(("add", FlatCone(b0, tip, 0.98 * s, rf(0.22 * s), t, side=side, rr=0.3 * t), 0.25 * s))
        ops.append(("add", Ellipsoid(b0 - opening * 0.15 * s + R @ np.array([0, 0.2, -0.2]) * s, np.array([0.72, 0.62, 0.5]) * s, R), 0.25 * s))
        cut = opening * (t * 0.5 + 0.1 * s)
        ops.append(("sub", FlatCone(b0 + (tip - b0) * 0.12 + cut, b0 + (tip - b0) * 0.8 + cut, 0.66 * s, 0.12 * s, 0.6 * s, side=side), 0.15 * s))
        ax = _n(tip - b0)
        wv = _n(side - ax * (side @ ax))
        for o in (-0.22, 0.18):  # guard-hair tufts rising from the base of the cup
            q0 = b0 + ax * 0.25 * s + wv * o * s + opening * 0.08 * s
            ops += bezier_tube_ops(q0, q0 + ax * 0.45 * s + opening * 0.04 * s, q0 + ax * 0.8 * s - wv * o * 0.4 * s,
                                   rf(0.17), rf(0.15), n=5, k=0.05)
    return ops


# ------------------------------------------------------------------ build
def build(seed=21, body_only=False, coat=1.0, ruff=1.0):
    """body_only: return just the figure (no base or ground), for reuse at other scales.
    coat: multiplier on the lock size and tier depth of the body coat, ruff, bib, breeches and tail (a
    shaggier winter coat above 1); ruff: multiplier on the ruff mass and the reach of its long fur.
    The defaults give the Wolf itself."""
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.095)
    S = skeleton(H)
    g = S["g"]
    ops, det = [], []
    # ---- torso: deep, narrow keel chest to the elbows, sharp tuck-up, slim loin, sloping croup
    ops += [("add", Ellipsoid((0, -1.5, g + 11.5), (2.05, 3.8, 3.15), rot_matrix(-6, 0, 0)), 0.0),  # ribcage, narrow and deep
            ("add", Ellipsoid((0, -3.2, g + 10.0), (1.45, 2.1, 2.0)), 0.9),  # keel of the brisket, down between the elbows
            ("add", Ellipsoid((0, -4.3, g + 11.1), (1.35, 1.2, 1.5)), 0.7),  # point of the chest (prosternum)
            ("add", Ellipsoid((0, -2.3, g + 14.0), (1.4, 2.2, 0.95)), 0.8),  # withers
            ("add", Ellipsoid((0, 1.6, g + 11.6), (1.8, 1.9, 2.05), rot_matrix(18, 0, 0)), 0.9),  # last ribs rising to the tuck
            ("add", Ellipsoid((0, 3.3, g + 12.95), (1.55, 2.6, 1.5)), 0.9),  # slim loin, tucked up
            ("add", Ellipsoid((0, 6.0, g + 12.75), (1.85, 2.3, 2.0), rot_matrix(-12, 0, 0)), 0.9)]  # croup, sloping
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 1.35, -2.7, g + 12.3), (0.85, 1.9, 2.6), rot_matrix(-25, 0, 0)), 0.7))  # shoulder blade
        ops.append(("add", Ellipsoid((sx * 1.4, 5.5, g + 10.5), (1.0, 2.3, 2.5), rot_matrix(24, 0, 0)), 0.8))  # thigh, one smooth mass
    # ---- neck under the ruff
    ops.append(("add", Cone((0, -3.4, g + 13.0), (0.3, -5.3, g + 15.0), 1.85, 1.5), 0.8))
    ops.append(("add", Ellipsoid((0.1, -4.2, g + 13.6), np.array([2.1, 2.0, 2.4]) * ruff, rot_matrix(-25, 0, 0)), 0.8))  # ruff mass
    ops.append(("add", Ellipsoid((0.05, -4.8, g + 11.6), (1.5, 1.2, 1.5)), 0.7))  # chest bib
    # ---- legs
    for key in ("rf", "lf"):
        ops += foreleg_ops(S[key])
    for key in ("lh", "rh"):
        ops += hindleg_ops(S[key])
    pw = [("rf", (0, -1, 0), (0, 0, 1), True, -1, False), ("lh", (0, -1, 0), (0, 0, 1), False, 1, False),
          ("lf", (0, 0.34, -0.94), (0, -0.94, -0.34), True, 1, True), ("rh", (0, -0.8, -0.6), (0, -0.6, 0.8), False, -1, False)]
    for key, f_, u, front, side, pads in pw:
        foot = np.array(S[key][-1], float)
        if key == "lf":
            c = foot + np.array([0, 0.45, -0.35])
        elif key == "rh":
            c = foot + np.array([0, -0.4, -0.75])  # on its toes, heel raised, pushing off
        else:
            c = np.array([foot[0], foot[1] - 0.2, g - 0.1])
        b, d = paw_ops(c, f_, u, s=1.0, front=front, side=side, pads=pads)
        ops += b
        det += d
    # ---- tail: thin at the root, a bushy brush hanging straight down to the hocks
    tail = [(0, 8.0, g + 13.3), (0.15, 9.3, g + 11.6), (0.3, 10.0, g + 8.7), (0.45, 10.35, g + 5.9)]
    ops += bezier_tube_ops(tail[0], (0.1, 9.2, g + 12.6), tail[1], 0.95, 1.3, n=6, k=0.3)
    ops += bezier_tube_ops(tail[1], (0.25, 9.9, g + 10.3), tail[2], 1.3, 1.4, n=6, k=0.3)
    ops += bezier_tube_ops(tail[2], (0.4, 10.15, g + 7.2), tail[3], 1.4, config.r_haft(0.6), n=6, k=0.3)
    # ---- head
    hc, hR = S["head_c"], S["head_R"]
    hb, hd, info = head_ops(hc, hR)
    ops += hb
    det += hd
    f = field_from_ops(ops, h, pad=1.4)
    # ---- fur: directional locks graded by region
    neck0, neck1 = np.array([0, -3.4, g + 13.3]), np.array([0.25, -5.2, g + 15.0])
    Jn = {k: [np.asarray(p, float) for p in S[k]] for k in S if k in ("rf", "lf", "lh", "rh")}
    # lower legs: short and close from mid-forearm / mid-gaskin down; the upper-leg coat overlaps it so
    # the fur grades down the leg instead of stopping at the elbow and stifle
    LF = [(lerp(Jn[k][1], Jn[k][2], 0.5), Jn[k][3], 1.05) for k in ("rf", "lf")] + \
         [(lerp(Jn[k][1], Jn[k][2], 0.55), Jn[k][3], 1.0) for k in ("lh", "rh")]
    UF = [(Jn[k][0], lerp(Jn[k][1], Jn[k][2], 0.4), 1.25) for k in ("rf", "lf")] + \
         [(Jn[k][1], lerp(Jn[k][1], Jn[k][2], 0.45), 1.25) for k in ("lh", "rh")]
    C = lambda caps, flow, w_, l_, a_, sd: LockFur(caps, flow, w_ * coat, l_ * coat, a_ * coat, sd)  # noqa: E731  coat-scaled
    regions = [
        LockFur([(info["muzzle0"], info["muzzle1"], 1.1)], hR @ np.array([0, 1.0, 0.3]), 0.2, 0.32, 0.03, seed),  # muzzle: velvet
        LockFur([(hc, info["skull"], 1.7), (info["brow"], info["muzzle0"], 1.0)], hR @ np.array([0, 1.0, 0.2]), 0.24, 0.45, 0.06, seed + 1),
        C([(neck0, neck1, 2.9 * ruff)], (0, 0.85, -0.5), 0.5, 1.5, 0.28, seed + 9),  # neck ruff: long tiers back and down
        C([((0, -5.0, g + 12.6), (0, -4.6, g + 10.2), 1.8 * ruff)], (0, 0.25, -0.97), 0.48, 1.4, 0.26, seed + 3),  # chest bib: down
        LockFur([(hc + hR @ np.array([sx * 1.4, 0.3, -0.85]), hc + hR @ np.array([sx * 1.5, 1.2, -1.0]), 0.9) for sx in (-1, 1)],
                hR @ _n((0, 1.0, -0.3)), 0.4 * coat, 1.1 * coat, 0.2 * coat, seed + 10),  # cheek ruff: swept back
        LockFur([(lerp(Jn[k][1], Jn[k][2], 0.05), lerp(Jn[k][1], Jn[k][2], 0.55), 0.8) for k in ("rf", "lf")] +
                [((sx * 1.5, 7.3, g + 11.0), (sx * 1.65, 6.0, g + 7.6), 1.0) for sx in (-1, 1)],
                (0, 0.2, -1.0), 0.42 * coat, 1.2 * coat, 0.2 * coat, seed + 11),  # forearm feathering and breeches: longer, hanging
        C([((0, -2.6, g + 14.2), (0, 1.5, g + 13.8), 1.9)], (0, 0.95, -0.3), 0.4, 0.95, 0.17, seed + 9),  # saddle: the body coat, deeper (same pattern, no seam)
        C(UF, (0, 0.3, -1.0), 0.36, 0.8, 0.12, seed + 5),  # upper legs: the body coat carried down
        LockFur(LF, (0, 0.15, -1.0), 0.22, 0.38, 0.035, seed + 6),  # lower legs: short and close
        C([((sx * 1.4, 5.6, g + 11.6), (sx * 1.7, 4.6, g + 7.6), 1.9) for sx in (-1, 1)], (0, 0.45, -0.9), 0.4, 0.95, 0.15, seed + 7),
        C([(np.asarray(tail[0]), np.asarray(tail[1]), 1.7), (np.asarray(tail[1]), np.asarray(tail[3]), 1.7)],
          (0.05, 0.35, -0.94), 0.5, 1.5, 0.24, seed + 8),  # tail: down along it
    ]
    body_fur = C([], (0, 0.95, -0.3), 0.4, 0.95, 0.12, seed + 9)
    quiet = [(info["muzzle1"], info["nose"], 0.75), (info["jaw0"], info["jaw1"], 0.75), (info["muzzle0"], info["muzzle1"], 0.5)]
    fur_pass(f, regions, body_fur, quiet=quiet, band=0.8)
    for op, p, k in det:
        f.apply(p, op, k)
    surface_details(f, info)
    # tail brush: long locks parted by V grooves that run down the tail from the root, twisting slightly
    # and converging on the pointed tip; the tiered lock fur above crosses them into shingled locks
    tp = polyline([np.asarray(q, float) for q in tail])
    for j in range(7):
        a0 = 2 * math.pi * j / 7
        pts = []
        for u in np.linspace(0.3, 0.97, 13):
            c = tp(u)
            tg = _n(tp(min(u + 0.04, 1.0)) - tp(max(u - 0.04, 0.0)))
            uu, vv, _w = frame(tg)
            a = a0 + 0.5 * u + 0.25 * math.sin(7 * u + j)
            dv = math.cos(a) * uu + math.sin(a) * vv
            hit = first_hit(f, c, dv, t_max=3.0)
            if hit is not None:
                pts.append(hit + dv * 0.04)  # shallow V: the locks part, the brush stays solid
        for q0, q1 in zip(pts[:-1], pts[1:]):
            f.sub(Cone(q0, q1, config.fdm_pick(0.12, 0.2)), k=0.06)
    # ears last, so no ruff lock lands on them
    for op, p, k in ear_ops(hc, hR):
        f.apply(p, op, k)
    # keep everything above the ground plane and inside the base
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    global HEAD_TOP
    top = f.surface_point(hc, (0, 0, 1))  # crown of the head on its centre line (between the ears)
    HEAD_TOP = float(top[2] - H) if top is not None else None
    m_body = f.to_manifold()
    if body_only:
        return m_body
    # ---- ground: grass tufts
    gops = []
    rng = np.random.default_rng(seed)
    for cx, cy in ((-7.5, 4.0), (6.5, -6.5), (-4.0, -9.0), (7.8, 3.5)):
        for _ in range(10):
            a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0, 0.9)
            p0 = np.array([cx + r * math.cos(a), cy + r * math.sin(a), H - 0.2])
            lean = rng.uniform(20, 45)
            ln = rng.uniform(1.2, 2.0)
            d = np.array([math.cos(a) * math.sin(math.radians(lean)), math.sin(a) * math.sin(math.radians(lean)),
                          math.cos(math.radians(lean))])
            mid = p0 + np.array([0, 0, ln * 0.55]) + d * ln * 0.15
            gops += bezier_tube_ops(p0, mid, p0 + d * ln, config.r_feature(0.32), config.r_feature(0.22), n=4, k=0.05)
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    base, _ = textured_base(D, "earth", seed=seed)
    return base + ground.to_manifold() + m_body


def measure_height(m):
    """Crown of the head above the base top (ears excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wolf.py",
#  "items": [
#   {"id": "detail:wolf", "name": "Wolf", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/wolf.jpg", "hp": 11, "armor_class": 13, "challenge": 0.25, "stat_block": "Wolf (SRD 5.1)", "engraved": "HP 11",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["arctic", "forest", "grassland", "hills"],
#     "features": ["claws", "fur", "snarl", "tail"],
#     "pose": ["stalking"],
#     "race": ["wolf"],
#     "role": ["animal"]}}
#  ]}
# ///
