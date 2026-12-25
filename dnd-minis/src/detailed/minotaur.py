"""Minotaur, Large, 50 mm base: a bull-headed brute standing its ground in the labyrinth, head lowered
and horns forward, bellowing, its right fist round the haft of a great double-bitted axe planted on
the floor beside it and its left fist raised in a guard beside the head, elbow flung out and back.

Body (on the Ogre kit's limbs: `ogre.arm_ops`, `ogre.leg_ops2`, `ogre.grip_ops`, `ogre.fist_ops`) but
lean and heavily muscled instead of fat: a V-shaped torso with broad slab pectorals, a six-pack of
rectus segments between the obliques and serratus, lats flaring under the arms and a huge trapezius
hump rising into the bull neck. Thighs carved with the grooves between the quadriceps, the vastus
medialis teardrop, the IT band and the hamstrings, the calf split between its two heads, and coarse
hide hair over thighs, shins, hips and buttocks. Legs end in shaggy fetlocks over big cloven hooves
(scaled to carry the mass) with dewclaws behind.
Head: a broad bull skull lowered on the neck, a flat poll with a tangle of curls between the horn
roots, a short deep muzzle to a wide moist nose pad with flared nostrils and a ring through the septum,
side-set eyes under heavy brows, the lower jaw dropped in a bellow with a lip rim and the tongue lying
in the floor of the mouth, horizontal ears and thick horns of oval (flattened) section sweeping out,
forward and up to sharp tips, with raised growth ridges near the roots and lengthwise grain beyond.
Hide: faint large-scale variation; coarse hair on the chest, down the belly and on the forearms; a
bull's tail with a tuft.
Gear: a wrap of overlapping hide strips hung all round a thick belt (seamed edges, notched ragged hems,
ending above the knee) with a bronze disc buckle; a greataxe with a wrapped haft, a bronze butt cap and
two crescent bits bevelled to their edges.

Base (flagstone): the labyrinth floor with a broken stretch of block wall behind, its courses bedded
in recessed mortar, the blocks chipped at their edges and pitted, one fallen from the top course lying
tilted on the floor; rubble and a skull.

Engraved HP 76 (SRD 5.1 Minotaur).

Conventions: millimetres, Z up, the minotaur faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, Sphere, field_from_ops, frame, rot_matrix
from detailed.arms import Plate
from detailed.biped import lerp, tube
from detailed.canine import _basis, _n, _tip
from detailed.folk import Torus
from detailed.human import grip_wrap
from detailed.ogre import _cone_dirs, _perp, arm_ops, fist_ops, grip_ops, hair_patch, leg_ops2
from detailed.parts import bezier_tube_ops, skull_ops

META = {"name": "Minotaur", "diam": 50.0, "size": "L", "height": 52.0, "color": (132, 98, 74)}
TAGS = {"category": "monster", "race": "minotaur", "creature_type": "monstrosity", "role": "brute",
        "weapons": ["greataxe"], "gear": ["belt", "hide kilt", "nose ring"], "armor": "none",
        "features": ["bull head", "horns", "hooves", "tail", "muscular", "nose ring"],
        "pose": "standing its ground, bellowing, axe planted"}
HEAD_TOP = None


# ------------------------------------------------------------------ head
def bull_head_ops(c, R, s=1.0, jaw_open=18.0):
    """Bull head facing local -Y. Returns (body ops, detail ops, info)."""
    C = np.asarray(c, float)
    sq = lambda q: np.array([q[0], q[1] if q[1] > -1.5 else -1.5 + (q[1] + 1.5) * 0.68, q[2]])  # short, blunt muzzle
    P = lambda q: C + R @ (s * sq(np.asarray(q, float)))  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(q), np.asarray(rad, float) * s, R if rr is None else R @ rr)  # noqa: E731
    rf = config.r_feature
    body, det = [], []
    body += [("add", E((0, 0.2, 0.4), (2.5, 2.6, 2.3)), 0.0),  # cranium
             ("add", E((0, -1.2, 1.3), (2.3, 1.6, 1.1)), 0.7),  # broad flat forehead to the poll
             ("add", E((0, -3.0, -0.4), (1.75, 1.9, 1.45)), 0.9),  # upper muzzle
             ("add", E((0, -4.6, -0.9), (1.9, 1.3, 1.4)), 0.6),  # muzzle, deep and broad
             ("add", E((0, -5.6, -1.0), (2.0, 0.6, 1.3)), 0.4)]  # wide nose pad
    for sx in (-1, 1):
        body += [("add", E((sx * 1.85, -1.6, 0.45), (0.75, 0.9, 0.65)), 0.4),  # brow over the side-set eye
                 ("add", E((sx * 1.9, -0.4, -0.9), (0.95, 1.6, 1.3)), 0.6),  # cheek / masseter
                 ("add", E((sx * 1.3, -5.0, -0.8), (0.65, 0.75, 0.7)), 0.3)]  # nostril wing
    # lower jaw, hinged behind the cheek and dropped for the bellow
    piv = np.array([0, -0.6, -1.2])
    Rj = rot_matrix(jaw_open, 0, 0)
    J = lambda q: P(piv + Rj @ (np.asarray(q, float) - piv))  # noqa: E731
    body.append(("sub", Ellipsoid(P((0, -4.3, -1.9)), np.array([1.25, 2.2, 0.45]) * s, R @ rot_matrix(jaw_open * 0.5, 0, 0)), 0.15))
    body += [("add", Ellipsoid(J((0, -2.6, -2.15)), np.array([1.45, 2.3, 0.75]) * s, R @ Rj), 0.5),
             ("add", Ellipsoid(J((0, -4.4, -2.1)), np.array([1.1, 1.0, 0.6]) * s, R @ Rj), 0.4),
             ("add", Ellipsoid(J((0, -4.3, -1.62)), np.array([1.0, 0.5, 0.32]) * s, R @ Rj), 0.2)]  # lower lip rim
    # tongue lying in the floor of the mouth, behind the lip, its tip curled up against the lower teeth
    det += [("add", Ellipsoid(J((0, -2.9, -1.72)), np.array([0.72, 1.25, 0.26]) * s, R @ Rj @ rot_matrix(-6, 0, 0)), 0.12),
            ("add", Ellipsoid(J((0, -3.85, -1.6)), np.array([0.55, 0.38, 0.22]) * s, R @ Rj), 0.08),
            ("sub", Cone(J((0, -2.0, -1.47)), J((0, -3.8, -1.37)), 0.07 * s), 0.03)]  # median groove of the tongue
    for sx in (-1, 1):  # flat grinding teeth showing in the gape
        for k in range(3):
            det.append(("add", Ellipsoid(P((sx * 0.95, -4.0 - 0.55 * k, -1.85)), np.array([0.28, 0.25, 0.22]) * s, R), 0.04))
    # nostrils, eyes, brows
    for sx in (-1, 1):
        det.append(("sub", Ellipsoid(P((sx * 0.8, -6.15, -0.75)), np.array([0.42, 0.35, 0.3]) * s, R @ rot_matrix(0, 0, sx * 30)), 0.12))
        det.append(("add", Sphere(P((sx * 2.15, -2.0, 0.25)), 0.5 * s), 0.08))  # eye
        det.append(("add", E((sx * 2.1, -2.05, 0.68), (0.62, 0.55, 0.22)), 0.12))  # heavy upper lid
        det.append(("sub", Cone(P((sx * 0.9, -6.1, -1.4)), P((sx * 0.2, -6.15, -1.75)), 0.08 * s), 0.04))  # nose-pad crease
    det.append(("sub", Cone(P((0, -6.15, -0.6)), P((0, -6.1, -1.7)), 0.1 * s), 0.05))  # median groove of the nose
    # horizontal ears below the horn roots
    for sx in (-1, 1):
        b0, tip = P((sx * 2.3, 0.3, 0.9)), P((sx * 4.1, 0.7, 0.4))
        det.append(("add", Cone(b0, tip, 0.85 * s, rf(0.3)), 0.3))
        det.append(("sub", Ellipsoid(lerp(b0, tip, 0.55) + R @ np.array([0, -0.38, 0]) * s,
                                     np.array([0.85, 0.3, 0.42]) * s, R), 0.1))  # ear cup, opening forward
    # horns: thick roots on the poll, sweeping out, forward and up, ringed near the base
    horns = []
    for sx in (-1, 1):
        h0, h1, h2 = P((sx * 1.6, -0.5, 1.9)), P((sx * 6.0, -0.6, 2.6)), P((sx * 6.6, -2.8, 6.2))
        det += oval_horn_ops(h0, h1, h2, 1.45 * s, R @ np.array([0, 0, 1.0]), flat=0.7)
        horns.append((h0, h1, h2))
    curls = [P((x, y, 2.0 + 0.25 * math.cos(3 * x))) for x in np.linspace(-1.2, 1.2, 5) for y in (-1.4, -0.7, 0.0)]
    info = {"horns": horns, "curls": curls, "nose": P((0, -6.1, -1.0)), "top": P((0, -0.6, 1.8))}
    return body, det, info


def oval_horn_ops(h0, h1, h2, r0, up, flat=0.7, n=28):
    """Horn along a quadratic Bezier with an oval cross-section (flattened along up, the poll's normal),
    tapering to a point; flattening eases toward round at the tip."""
    h0, h1, h2 = (np.asarray(p, float) for p in (h0, h1, h2))
    ts = np.linspace(0, 1, n)
    pts = [(1 - t) ** 2 * h0 + 2 * (1 - t) * t * h1 + t * t * h2 for t in ts]
    ops = []
    for i, t in enumerate(ts[:-2]):
        tg = _n(pts[i + 1] - pts[i])
        seg = float(np.linalg.norm(pts[i + 1] - pts[i]))
        r = max(r0 * (1 - t) ** 1.15, _tip(0.2))
        fl = flat + (1 - flat) * t
        ops.append(("add", Ellipsoid(pts[i], np.array([r, r * fl, seg * 1.1 + 0.1]), _basis(tg, up)), 0.25))
    ops.append(("add", Cone(pts[-3], pts[-1] + _n(pts[-1] - pts[-2]) * 0.2, max(r0 * (1 - ts[-3]) ** 1.15, _tip(0.2)), _tip(0.16)), 0.1))
    return ops


# ------------------------------------------------------------------ hooves
def hoof_ops(ankle, fwd, g, s=1.0):
    """Shaggy fetlock over a cloven hoof standing on the ground plane g. Returns (ops, det)."""
    a = np.asarray(ankle, float)
    f = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.cross(f, (0, 0, 1))
    B = _basis((0, 0, 1), f)
    c = np.array([a[0], a[1], g]) + f * 0.8 * s
    ops = [("add", Cone(a, c + np.array([0, 0, 2.3 * s]) - f * 0.6 * s, 2.15 * s, 1.95 * s), 0.8),  # pastern
           ("add", Ellipsoid(a - f * 1.4 * s - np.array([0, 0, 0.6 * s]), np.array([1.4, 1.3, 1.6]) * s, B), 0.7)]  # fetlock joint
    det = []
    for sxx in (-1, 1):  # two claws of the cloven hoof, flat-soled, toes rounded
        q = c + sd * sxx * 1.05 * s
        det.append(("add", Ellipsoid(q + np.array([0, 0, 0.9 * s]), np.array([1.15, 2.2, 1.35]) * s, B @ rot_matrix(-12, 0, 0)), 0.25))
        det.append(("add", Ellipsoid(q + f * 0.9 * s + np.array([0, 0, 0.35 * s]), np.array([0.95, 1.2, 0.6]) * s, B), 0.3))
    det.append(("sub", Box(c + f * 1.6 * s + np.array([0, 0, 0.9 * s]), np.array([0.14, 1.6, 1.6]) * s, 0.05, B), 0.06))  # the cleft
    det.append(("add", Torus(c + np.array([0, 0, 2.25 * s]), (0, 0, 1), 1.95 * s, config.r_feature(0.22)), 0.1))  # coronet band
    for sxx in (-1, 1):  # dewclaws behind
        det.append(("add", Ellipsoid(a - f * 2.4 * s + sd * sxx * 0.8 * s - np.array([0, 0, 1.3 * s]),
                                     np.array([0.45, 0.5, 0.55]) * s, B), 0.12))
    return ops, det


# ------------------------------------------------------------------ axe
def greataxe(f, butt, top, blade_dir):
    """Double-bitted greataxe from its butt (on the floor) to the top of the haft."""
    butt, top = np.asarray(butt, float), np.asarray(top, float)
    ax = _n(top - butt)
    bd = _n(np.asarray(blade_dir, float) - ax * (np.asarray(blade_dir, float) @ ax))
    L = float(np.linalg.norm(top - butt))
    rs = config.r_haft(0.78)
    rf = config.r_feature
    tube(f, [butt + ax * t for t in np.linspace(0, L, 8)], rs, k=0.0)
    f.add(Cone(butt - ax * 0.05, butt + ax * 1.4, rs * 1.3, rs * 1.15), k=0.08)  # bronze butt cap
    f.add(Torus(butt + ax * 1.5, ax, rs * 1.15, rf(0.22)), k=0.05)
    grip_wrap(f, butt + ax * (L * 0.55), ax, 5.0, rs, turns=6)
    # head: socket with collars, two crescent bits bevelled to the edge, a top spike
    hc = top - ax * 3.2
    f.add(Cone(hc - ax * 2.6, hc + ax * 2.8, rs * 1.35, rs * 1.25), k=0.08)
    for z in (-2.6, 2.8):
        f.add(Torus(hc + ax * z, ax, rs * 1.35, rf(0.25)), k=0.04)
    t_body, t_edge = config.fdm_pick(1.2, 1.6), config.fdm_pick(0.5, 1.1)
    for sg in (-1, 1):
        v = bd * sg
        # the bit: narrow at the socket, flaring to a long crescent edge, points swept back
        poly = [(-1.3, 0.5), (-1.9, 2.4)] + [(5.6 * math.sin(t), 2.2 + 4.0 * math.cos(t) ** 0.6) for t in
                                              np.linspace(-1.25, 1.25, 11)] + [(1.9, 2.4), (1.3, 0.5)]
        mask = [False] + [True] * 12 + [False, False]
        f.add(Plate(hc, ax, v, poly, t_body, te=t_edge, bevel=1.6, edge_mask=mask[:len(poly)]), k=0.08)
        if not config.FDM:  # an engraved line following the edge
            pts = [hc + ax * (4.4 * math.sin(t)) + v * (2.2 + 3.0 * math.cos(t) ** 0.6) for t in np.linspace(-1.1, 1.1, 9)]
            nrm = np.cross(ax, v)
            for e in (-1, 1):
                for q0, q1 in zip(pts[:-1], pts[1:]):
                    f.sub(Cone(q0 + nrm * e * t_body * 0.5, q1 + nrm * e * t_body * 0.5, 0.11), k=0.03)
    f.add(Cone(top - ax * 0.4, top + ax * 2.4, rs * 1.15, _tip(0.2)), k=0.06)  # top spike
    return hc


# ------------------------------------------------------------------ build
def build(seed=331):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.16)
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    ops, det = [], []
    # ---- torso: V-shaped, slab pectorals, six-pack, flaring lats, trapezius hump into the bull neck
    ops += [("add", Ellipsoid((0, -0.4, Z(33.0)), (8.4, 5.6, 6.2)), 0.0),  # ribcage, broad
            ("add", Ellipsoid((0, 0.2, Z(25.5)), (5.6, 4.2, 4.6)), 2.0),  # waist, narrower
            ("add", Ellipsoid((0, 0.9, Z(20.5)), (6.2, 4.6, 3.8)), 2.0),  # pelvis
            ("add", Ellipsoid((0, 2.4, Z(39.0)), (6.8, 4.6, 4.0)), 2.2),  # trapezius hump
            ("add", Ellipsoid((0, -1.6, Z(41.5)), (4.8, 4.6, 3.8), rot_matrix(-25, 0, 0)), 1.6)]  # thick bull neck
    for sx in (-1, 1):
        ops += [("add", Ellipsoid((sx * 3.7, -4.3, Z(33.8)), (3.9, 2.0, 3.0), rot_matrix(0, sx * 8, 0)), 1.2),  # pectoral slab
                ("add", Sphere((sx * 9.4, 0.4, Z(37.4)), 3.8), 2.0),  # shoulder
                ("add", Cone((sx * 2.4, 1.0, Z(42.4)), (sx * 8.4, 0.9, Z(38.8)), 2.8, 2.4), 2.0),  # trapezius slope
                ("add", Ellipsoid((sx * 6.8, 1.9, Z(31.0)), (2.3, 3.2, 5.2)), 2.2),  # lats flaring
                ("add", Ellipsoid((sx * 5.2, -2.6, Z(25.4)), (1.6, 2.4, 3.2)), 1.4),  # obliques
                ("add", Ellipsoid((sx * 4.3, 4.9, Z(34.0)), (3.0, 1.4, 4.0), rot_matrix(0, 0, sx * 10)), 1.4),  # shoulder blades
                ("add", Ellipsoid((sx * 2.0, 4.0, Z(26.0)), (1.6, 1.5, 5.5)), 1.4),  # spinal erectors
                ("add", Ellipsoid((sx * 3.2, 3.6, Z(19.2)), (3.3, 2.8, 3.4)), 1.4)]  # glutes
        for k in range(3):  # rectus abdominis segments
            ops.append(("add", Ellipsoid((sx * 1.25, -3.75 + 0.15 * k, Z(29.4 - 2.45 * k)), (1.2, 0.7, 1.05)), 0.5))
        for k in range(3):  # serratus fingers on the flank
            ops.append(("add", Ellipsoid((sx * 6.4, -3.2 + 0.4 * k, Z(32.0 - 1.6 * k)), (0.9, 1.0, 0.6), rot_matrix(0, sx * 30, 0)), 0.5))
    # ---- head, lowered on the neck
    head_c = np.array([0.0, -4.8, Z(46.0)])
    head_R = rot_matrix(9, 0, 0) @ rot_matrix(0, 0, 8)
    hb, hd, hinfo = bull_head_ops(head_c, head_R, s=1.35)
    ops += hb
    det += hd
    # ---- legs: wide braced stance, left leg forward
    legs = {1: [(4.6, 0.0, Z(19.8)), (5.6, -3.6, Z(11.8)), (6.0, -3.0, Z(5.2))],
            -1: [(-4.6, 0.8, Z(19.8)), (-5.8, 1.6, Z(11.6)), (-6.6, 4.4, Z(5.2))]}
    for sx, J in legs.items():
        ops += leg_ops2(J, sx)
        ho, hd2 = hoof_ops(J[2], (0.12 * sx, -1.0, 0), H + 0.1, s=1.3)
        ops += ho
        det += hd2
    # ---- arms: right fist round the planted axe, left fist drawn back
    arms = {-1: [(-9.4, 0.4, Z(37.4)), (-12.4, 1.2, Z(28.2)), (-12.2, -2.4, Z(21.6))],
            1: [(9.4, 0.4, Z(37.4)), (15.2, 3.2, Z(30.4)), (14.8, -3.4, Z(35.0))]}
    elbows = []
    for sx, J in arms.items():
        ao, el = arm_ops(J, sx)
        ops += ao
        elbows.append(el)
    # left fist raised in a guard beside the head, elbow flung out and back, knuckles up and forward
    ops += fist_ops((14.5, -5.0, Z(36.2)), (-0.1, -0.7, 0.7), (0.95, 0.0, 0.3), s=1.15)
    butt = np.array([-13.6, -6.4, H + 0.2])
    top = np.array([-12.4, -2.0, Z(47.0)])
    ax = _n(top - butt)
    grip_c = butt + ax * ((Z(20.4) - butt[2]) / ax[2])
    grip = grip_ops(grip_c, ax, (-1.0, 0.1, 0.25), config.r_haft(0.78), wrist=arms[-1][2], thumb_end=1)
    # ---- tail: from the sacrum, hanging behind the legs, ending in a tuft
    tail0 = np.array([0, 5.2, Z(21.5)])
    ops += bezier_tube_ops(tail0, (0.6, 8.4, Z(17.0)), (1.6, 8.0, Z(7.5)), 0.95, 0.55, n=10, k=0.4)
    # ---- field
    los, his = zip(*[p.bbox() for op, p, _k in ops + det + grip if op == "add"])
    lo, hi = np.min(los, 0) - 2.0, np.max(his, 0) + 2.0
    lo = np.minimum(lo, butt - 2.5)
    hi = np.maximum(hi, top + 4.0)
    lo[0] = min(lo[0], -21.0)
    f = Field(lo, hi, h)
    f.apply_ops(ops)
    idx = np.nonzero(np.abs(f.d) < 0.8)  # hide: faint large-scale variation
    Pk = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    nA, nB = Noise3(5.0, seed), Noise3(1.2, seed + 1)
    f.d[idx] = (f.d[idx] + 0.18 * nA(Pk[:, 0], Pk[:, 1], Pk[:, 2]) + 0.025 * nB(Pk[:, 0], Pk[:, 1], Pk[:, 2])).astype(np.float32)
    for op, p, k in det + grip:
        f.apply(p, op, k)
    rf = config.r_feature
    # curly forelock between the horns
    for q0 in hinfo["curls"]:
        q = f.surface_point(q0 - head_R @ np.array([0, 0, 2.5]), head_R @ np.array([0, 0, 1.0]), t_max=6.0)
        if q is None:
            continue
        f.add(Torus(q + rng.normal(0, 0.12, 3), _n(rng.normal(0, 1, 3) + np.array([0, 0, 1.5])), 0.42, rf(0.22)), k=0.08)
    # horn rings near the roots: raised oval growth ridges, irregularly spaced, plus fine lengthwise grain
    hup = head_R @ np.array([0, 0, 1.0])
    for h0, h1, h2 in hinfo["horns"]:
        for t in (0.07, 0.13, 0.2, 0.26, 0.34):
            c = (1 - t) ** 2 * h0 + 2 * (1 - t) * t * h1 + t * t * h2
            tg = _n(2 * (1 - t) * (h1 - h0) + 2 * t * (h2 - h1))
            r = 1.45 * 1.35 * (1 - t) ** 1.15
            fl = 0.7 + 0.3 * t
            f.add(Ellipsoid(c, np.array([r + 0.12, r * fl + 0.12, 0.28]), _basis(tg, hup)), k=0.12)
        if not config.FDM:
            for a in np.linspace(0, 2 * math.pi, 10, endpoint=False):
                gp = []
                for t in np.linspace(0.38, 0.8, 6):
                    c = (1 - t) ** 2 * h0 + 2 * (1 - t) * t * h1 + t * t * h2
                    tg = _n(2 * (1 - t) * (h1 - h0) + 2 * t * (h2 - h1))
                    B = _basis(tg, hup)
                    r = 1.45 * 1.35 * (1 - t) ** 1.15
                    gp.append(c + B @ np.array([r * math.cos(a), r * (0.7 + 0.3 * t) * math.sin(a), 0]))
                for q0, q1 in zip(gp[:-1], gp[1:]):
                    f.sub(Cone(q0, q1, 0.07), k=0.02)
    # nose ring through the septum
    nz = hinfo["nose"]
    f.add(Torus(nz + head_R @ np.array([0, -0.25, -1.05]), head_R @ np.array([1.0, 0, 0]), 0.95, config.r_haft(0.3)), k=0.05)
    # tail tuft
    tt = np.array([1.6, 8.0, Z(7.5)])
    for i in range(9):
        a = 2 * math.pi * i / 9
        d = _n(np.array([math.cos(a) * 0.5, math.sin(a) * 0.5, -1.0]))
        f.add(Cone(tt + d * 0.3, tt + d * rng.uniform(2.4, 3.4), rf(0.55), _tip(0.12)), k=0.25)
    # shaggy fetlocks: long hair hanging over the hoof tops
    for sx, J in legs.items():
        A = np.asarray(J[2], float)
        for i in range(16):
            a = 2 * math.pi * i / 16 + rng.uniform(-0.1, 0.1)
            d = np.array([math.cos(a), math.sin(a), 0.0])
            q0 = A + d * 2.0 + np.array([0, 0, 0.4])
            f.add(Cone(q0, q0 + d * 0.6 + np.array([0, 0, -rng.uniform(1.8, 2.6)]), rf(0.5), _tip(0.14)), k=0.2)
    # coarse hair: chest, belly line, forearms
    hair_patch(f, (0, -1.0, Z(34.0)), _cone_dirs((0, -1, 0.05), 30, 80, rng), (0, 0, -1), rng, ln=1.0)
    hair_patch(f, (0, -1.5, Z(24.0)), _cone_dirs((0, -1, -0.1), 12, 22, rng), (0, 0, -1), rng, ln=0.8)
    for sx, J in arms.items():
        E_, W_ = np.asarray(J[1], float), np.asarray(J[2], float)
        for t in np.linspace(0.15, 0.85, 6):
            hair_patch(f, E_ + (W_ - E_) * t, _cone_dirs(_perp((sx, -0.3, 0.2), W_ - E_), 55, 7, rng), W_ - E_, rng, ln=0.8)
    # muscle separations: down the sternum and between the abdominal segments
    for z0, z1 in ((Z(37.0), Z(30.5)), (Z(30.0), Z(23.0))):
        p0 = f.surface_point((0, 0, z0), (0, -1, 0), t_max=12.0)
        p1 = f.surface_point((0, 0, z1), (0, -1, 0), t_max=12.0)
        if p0 is not None and p1 is not None:
            f.sub(Cone(p0 + np.array([0, 0.15, 0]), p1 + np.array([0, 0.15, 0]), 0.3), k=0.2)
    for k in range(2):
        z = Z(28.2 - 2.45 * k)
        pa = f.surface_point((-2.4, 0, z), (0, -1, 0), t_max=12.0)
        pb = f.surface_point((2.4, 0, z), (0, -1, 0), t_max=12.0)
        if pa is not None and pb is not None:
            f.sub(Cone(pa + np.array([0, 0.12, 0]), pb + np.array([0, 0.12, 0]), 0.22), k=0.15)
    # ---- thighs: separations between quadriceps, vastus medialis, IT band and hamstrings; calf split
    for sx, J in legs.items():
        Hp, K, A = (np.asarray(j, float) for j in J)
        th = K - Hp
        fr, out = _perp((0, -1, 0), th), _perp((sx, 0, 0), th)
        for ang, t0, t1, r in ((-0.35, 0.3, 0.92, 0.26),   # quadriceps / vastus medialis (teardrop line)
                               (0.55, 0.35, 0.95, 0.24),   # rectus femoris / vastus lateralis
                               (1.55, 0.3, 0.9, 0.3),      # IT band groove down the outer thigh
                               (2.6, 0.4, 0.95, 0.26)):    # biceps femoris / semitendinosus at the back
            gpts = []
            for t in np.linspace(t0, t1, 7):
                d = fr * math.cos(ang) + out * math.sin(ang)
                q = f.surface_point(Hp + th * t, d, t_max=9.0)
                if q is not None:
                    gpts.append(q + d * 0.12)
            for q0, q1 in zip(gpts[:-1], gpts[1:]):
                f.sub(Cone(q0, q1, r), k=0.25)
        sh = A - K
        frs = _perp((0, -1, 0), sh)
        cpts = [f.surface_point(K + sh * t, -frs, t_max=8.0) for t in np.linspace(0.12, 0.45, 5)]
        cpts = [q - frs * 0.1 for q in cpts if q is not None]
        for q0, q1 in zip(cpts[:-1], cpts[1:]):
            f.sub(Cone(q0, q1, 0.2), k=0.2)  # between the two heads of the calf
        for t in np.linspace(0.2, 0.9, 7):  # coarse hide hair over thigh and shin, lying downward
            o = Hp + th * t if t < 0.75 else K + sh * (t - 0.6)
            hair_patch(f, o, _cone_dirs(out, 160, 14, rng), (0, 0, -1), rng, ln=0.9)
    for sx in (-1, 1):  # hair over the hips and buttocks
        hair_patch(f, (sx * 3.2, 2.0, Z(19.5)), _cone_dirs((sx * 0.6, 1.0, -0.2), 50, 26, rng), (0, 0.2, -1), rng, ln=0.9)
    # ---- belt and hide kilt
    belt = []
    for a in np.radians(np.arange(0, 360, 6)):
        dirv = np.array([math.cos(a), math.sin(a), 0])
        p = f.surface_point((0, 0.8, Z(22.2)), dirv, t_max=9.0)
        if p is not None and math.hypot(p[0], p[1] - 0.8) < 7.5:
            belt.append(p + dirv * 0.35)
    if len(belt) > 4:
        tube(f, belt + belt[:1], config.r_haft(0.85), k=0.3)
    buckle = min(belt, key=lambda q: q[0] ** 2 - q[1]) if belt else None  # front of the belt
    if buckle is not None:
        buckle = buckle + np.array([0, 0.35, 0])
        f.add(Ellipsoid(buckle + np.array([0, -0.7, 0]), (1.6, 0.55, 1.6)), k=0.2)  # bronze disc
        f.add(Torus(buckle + np.array([0, -1.2, 0]), (0, 1, 0), 1.05, rf(0.22)), k=0.05)
    # hide wrap: overlapping strips hung all round the belt, flaring over the hips and thighs, ragged hems
    tw = config.fdm_pick(0.45, 0.6)
    for i, a in enumerate(np.radians(np.arange(0, 360, 22.5))):
        dirv = np.array([math.cos(a), math.sin(a), 0.0])
        pt = f.surface_point(np.array([0, 0.8, Z(21.4)]), dirv, t_max=12.0)
        zb = Z(14.6 + 0.9 * math.sin(2.3 * i + 0.7) + (0.8 if abs(math.cos(a)) > 0.7 else 0.0))
        pb = f.surface_point(np.array([0, 0.8, zb]), dirv, t_max=14.0)
        if pt is None or pb is None:
            continue
        lay = 0.25 * (i % 2)  # alternate strips lie over their neighbours
        q0 = pt + dirv * (0.25 + lay)
        q1 = pb + dirv * (0.6 + lay)
        q1[2] = zb
        ax_ = _n(q0 - q1)
        tg = _n(np.cross((0, 0, 1.0), dirv))
        nr = _n(np.cross(ax_, tg))
        Rf = np.stack([tg, nr, ax_], 1)
        L = float(np.linalg.norm(q0 - q1))
        f.add(Box(lerp(q0, q1, 0.5), (1.35, tw, L / 2), 0.25, Rf), k=0.3)
        if not config.FDM:
            f.sub(Cone(q1 + tg * 0.2 + ax_ * 0.4, q1 + tg * 0.45 - ax_ * 0.2, 0.32), k=0.08)  # notched hem
            for e in (-1, 1):  # stitched seam along each edge of the strip
                for t in np.linspace(0.2, 0.9, 5):
                    f.sub(Sphere(lerp(q1, q0, t) + tg * e * 1.05 + nr * (tw + 0.05), 0.13), k=0.02)
    # ---- the greataxe, blades out to the right, held clear of the arm
    greataxe(f, butt, top, (-1.0, 0.25, 0.0))
    # keep everything above the floor
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(hinfo["top"] + np.array([0, 0, -1.0]), (0, 0, 1))
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- labyrinth floor: a broken stretch of block wall behind, rubble and a skull
    gops = []
    wall = ((-12.0, 1.1, 4.2), (-3.4, 1.1, 4.0), (5.0, 1.1, 4.3), (13.4, 1.1, 3.6),
            (-7.8, 3.3, 4.0), (0.8, 3.3, 4.2), (9.2, 3.3, 3.0), (-3.6, 5.5, 3.8))
    blocks = []
    for i, (x, z, w) in enumerate(wall):
        y = 15.6 + 0.25 * math.sin(i)
        if math.hypot(abs(x) + w, y + 2.0) > R_top - 0.6:
            w = max(1.5, math.sqrt(max((R_top - 0.8) ** 2 - (y + 2.0) ** 2, 0)) - abs(x))
        Rb = rot_matrix(0, rng.uniform(-1.5, 1.5), rng.uniform(-2, 2))
        blocks.append(((x, y, H + z), (w - 0.22, 2.0, 1.02), Rb))
        gops.append(("add", Box((x, y, H + z), (w - 0.22, 2.0, 1.02), 0.3, Rb), 0.0))
    # mortar bedding: recessed between the courses and the blocks, crumbling where the wall is broken
    for z, x0, x1 in ((1.1, -16.0, 16.6), (3.3, -11.6, 12.0), (5.5, -7.2, -0.1)):
        gops.append(("add", Box(((x0 + x1) / 2, 15.65, H + z - 0.05), ((x1 - x0) / 2, 1.55, 1.1), 0.4), 0.15))
    # a block fallen from the top course, lying tilted on the floor in front of the wall
    fallen = ((6.4, 10.2, H + 1.45), (3.4, 1.9, 1.02), rot_matrix(18, -9, 24))
    gops.append(("add", Box(fallen[0], fallen[1], 0.3, fallen[2]), 0.0))
    blocks.append(fallen)
    for c, r in (((15.0, 10.0), 1.3), ((-15.5, 9.0), 1.0), ((9.0, -16.0), 0.9), ((-17.0, -4.0), 1.1)):
        gops.append(("add", Box((c[0], c[1], H + r * 0.6), (r * 1.2, r, r * 0.7), 0.25, rot_matrix(rng.uniform(-10, 10), 0, rng.uniform(0, 90))), 0.0))
    gops += skull_ops((14.0, -9.0, H + 1.7), yaw=-30, pitch=12, scale=0.85)
    ground = field_from_ops(gops, config.vox(0.12), pad=0.6)
    # chips knocked out of the block edges and corners, and a pitted stone face
    for c, e, Rb in blocks:
        c, e = np.asarray(c, float), np.asarray(e, float)
        for _ in range(4):
            sg = rng.choice([-1, 1], 3)
            sg[rng.integers(3)] = rng.uniform(-0.8, 0.8)
            q = c + Rb @ (sg * e)
            ground.sub(Ellipsoid(q, rng.uniform(0.45, 0.9, 3), rot_matrix(*rng.uniform(0, 90, 3))), k=0.15)
    gi = np.nonzero(np.abs(ground.d) < 0.6)
    Pg = ground.lo + ground.h * np.stack(gi, 1).astype(np.float64)
    nS = Noise3(1.1, seed + 7)
    ground.d[gi] = (ground.d[gi] + 0.07 * nS(Pg[:, 0], Pg[:, 1], Pg[:, 2])).astype(np.float32)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.4)).astype(np.float32)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the poll above the base top (horns excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/minotaur.py",
#  "items": [
#   {"id": "detail:minotaur", "name": "Minotaur", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 52.0, "preview": "dnd-minis/previews/detail/minotaur.jpg", "hp": 76, "armor_class": 14, "challenge": 3.0, "stat_block": "Minotaur (SRD 5.1)", "engraved": "HP 76",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["abyss", "caves", "plane-of-earth", "underdark"],
#     "features": ["bull head", "hooves", "horns", "muscular", "nose ring", "tail"],
#     "gear": ["belt", "hide kilt", "nose ring"],
#     "origin": ["greek", "roman"],
#     "pose": ["standing its ground, bellowing, axe planted"],
#     "race": ["minotaur"],
#     "role": ["brute"],
#     "weapons": ["greataxe"]}}
#  ]}
# ///
