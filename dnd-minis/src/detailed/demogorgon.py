"""Demogorgon, a demon prince of the Abyss (Huge, on the repository's 50 mm Large base, as the hydra and
iron golem are): a hulking, two-headed demon rearing among the ruins of a temple, one tentacle arm raised
and lashing forward, the other coiled tight round a broken column, its two baboon heads on long serpentine
necks each with its own temper: the right head roars up and out with its jaws gaping, the left glares
down at the viewer, head cocked, lips drawn back off its fangs.

Body (custom SDF anatomy, not the human kit): a squat, sprawling reptilian stance on short, heavy legs bowed
out at the knees; a thick pelvis, a heavy, scute-plated belly and a massive barrel chest leaning forward,
a hump of muscle over the back and great shoulders. The arms are muscled from shoulder to elbow (deltoid,
biceps, triceps masses); at the elbow, behind a fleshy collar ringed with hooked spurs, each turns into a
long, tapering tentacle ringed with folds of uneven spacing, a double row of cupped suckers along its
underside (resin; domed studs for FDM). The right tentacle sweeps out, up and forward, its tip curled
into a hook; the left winds down one and a half turns round a fluted column, its suckers gripping the
stone. Two serpentine necks rise from the shoulders in S-curves, each with ring folds, a dorsal row of
spines, and a twisted torc with knobbed terminals. A forked tail sweeps back along the ground and splits
in two, each fork ending in a barbed spade, one lifted.

Heads (`_head`, local frame -Y forward): a mandrill-like baboon head: a rounded cranium with an occipital
crest, a heavy overhanging brow ridge, deep-set eyes in sockets with heavy upper lids and pupils (resin),
high cheekbones, a long muzzle with a raised nasal bridge and three ridges along each side (grooves
cut between them on the finished surface), a flat nose pad with flared nostrils and a philtrum, snarling
upper-lip rolls, gums, long sabre upper canines set outside the lower jaw, lower canines, premolars and
incisors, a hinged lower jaw with a tongue and a chin; small rounded ears pinned back; a mane of strand
clumps over the back of the head and down the neck, flaring cheek tufts and a beard.

Hide: lumpy (two-octave noise near the surface); overlapping scale rows over the legs and the tail; ventral
scutes across the belly; pectorals, a sternum groove and rib ridges on the flanks; a dorsal ridge of spines
from the pelvis to the neck roots flanked by bony plates; spurs on the shoulders; a rolled girdle with
studs, a demon-face boss and a ragged hide loincloth with folds. Feet: four splayed, knuckled toes with
hooked claws dug into the ground, scalloped webbing between them, a heel and a back spur.

Base (rocky): Abyssal temple ruins: a fluted column on a plinth, snapped off in a jagged break (the left
tentacle coils round it), a fallen fluted column drum, rubble, two skulls and scattered bones, and
clusters of jagged Abyssal crystal shards.

Engraved "Demon prince" (no SRD 5.1 entry; no stat line is engraved).

Conventions: millimetres, Z up, the demogorgon faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Noise3, Sphere, field_from_ops, frame, rot_matrix
from detailed.canine import FlatCone, _n, _tip
from detailed.folk import Torus
from detailed.mummy import Band
from detailed.parts import bezier_tube_ops, bone_ops, skull_ops

META = {"name": "Demogorgon", "diam": 50.0, "size": "L", "height": 54.0, "color": (110, 120, 96)}
TAGS = {"category": "monster", "race": "demogorgon", "creature_type": "fiend", "role": "demon prince",
        "weapons": ["tentacles", "bites", "tail"], "gear": ["neck torcs", "girdle", "loincloth"], "armor": "none",
        "features": ["two baboon heads", "serpentine necks", "tentacle arms", "suckers", "forked tail", "webbed claws",
                     "scales", "spines", "mane", "fangs"],
        "pose": "rearing, one tentacle raised to lash, the other coiled round a column"}
HEAD_TOP = None


def _bez(ctrl, t):
    """De Casteljau point on the Bezier curve with control points ctrl at t."""
    P = [np.asarray(p, float) for p in ctrl]
    while len(P) > 1:
        P = [a + (b - a) * t for a, b in zip(P[:-1], P[1:])]
    return P[0]


def _curve(ctrl, n):
    return [_bez(ctrl, t) for t in np.linspace(0.0, 1.0, n)]


def _tube(pts, rads, k=0.15, k0=None):
    """Cone chain along pts with radii rads; the first segment blends with k0."""
    return [("add", Cone(pts[i], pts[i + 1], rads[i], rads[i + 1]), (k0 if (i == 0 and k0 is not None) else k))
            for i in range(len(pts) - 1)]


def _head_frame(fwd, up_hint=(0.0, 0.0, 1.0), roll=0.0):
    """Rotation whose local -Y is fwd and local +Z is as close to up_hint as possible, rolled about fwd."""
    fw = _n(np.asarray(fwd, float))
    side = _n(np.cross(np.asarray(up_hint, float), fw))
    up = np.cross(side, -fw)
    R = np.stack([side, -fw, up], 1)
    return R @ rot_matrix(0, roll, 0) if roll else R


def _head(C, R, s, jaw_open, snarl, rng):
    """Mandrill-like baboon head at cranium centre C, rotation R (local -Y forward), scale s.
    Returns (body ops, detail ops, info)."""
    C = np.asarray(C, float)
    rf = config.r_feature
    P = lambda q: C + s * (R @ np.asarray(q, float))  # noqa: E731
    E = lambda q, rad, rr=None: Ellipsoid(P(q), np.asarray(rad, float) * s, R if rr is None else rr)  # noqa: E731
    piv = np.array([0.0, -0.4, -1.35])
    Rjl = rot_matrix(jaw_open, 0, 0)
    J = lambda q: P(piv + Rjl @ (np.asarray(q, float) - piv))  # noqa: E731
    Rj = R @ Rjl
    lift = 0.25 * snarl
    body = [("add", E((0, 0.4, 0.3), (2.3, 2.5, 2.1)), 0.0),  # cranium
            ("add", E((0, 1.4, 1.35), (0.75, 1.3, 0.8)), 0.5 * s),  # occipital crest
            ("add", E((0, -1.6, 1.15), (2.35, 0.95, 0.85)), 0.5 * s),  # heavy overhanging brow ridge
            ("add", E((0, -1.2, -2.0), (1.6, 1.4, 1.0)), 0.6 * s)]  # throat and jowls into the neck
    for sx in (-1, 1):
        body.append(("add", E((sx * 1.65, -1.2, -0.2), (1.0, 1.4, 0.95)), 0.5 * s))  # cheekbones
    for q, rad in (((0, -2.9, -0.15), (1.75, 1.5, 1.35)), ((0, -4.4, -0.3), (1.55, 1.3, 1.15)), ((0, -5.6, -0.35), (1.35, 0.9, 1.0))):
        body.append(("add", E(q, rad), 0.5 * s))  # the long muzzle
    body.append(("add", E((0, -3.8, 0.75), (0.55, 2.2, 0.38)), 0.4 * s))  # raised nasal bridge
    body.append(("add", E((0, -6.3, -0.1), (1.3, 0.42, 0.92)), 0.25 * s))  # broad, flat nose pad
    for sx in (-1, 1):
        body.append(("add", E((sx * 1.35, -3.9, 0.15), (0.75, 2.0, 0.85)), 0.35 * s))  # swollen, ridged cheek pads along the muzzle
    for sx in (-1, 1):  # snarling upper-lip rolls
        body += bezier_tube_ops(P((sx * 1.4, -2.6, -1.05 + lift)), P((sx * 1.3, -4.3, -1.15 + lift)), P((sx * 0.85, -6.0, -1.05 + lift * 0.5)),
                                0.34 * s, 0.26 * s, n=8, k=0.2 * s)
    body.append(("sub", Ellipsoid(P((0, -4.2, -1.55)), np.array([1.15, 2.7, 0.5]) * s, R @ rot_matrix(jaw_open * 0.5, 0, 0)), 0.12 * s))  # the mouth
    for q, rad in (((0, -2.4, -1.75), (1.25, 1.4, 0.7)), ((0, -3.8, -1.85), (1.0, 1.25, 0.55)), ((0, -5.0, -1.85), (0.8, 0.7, 0.5)),
                   ((0, -5.25, -2.2), (0.7, 0.5, 0.45))):
        body.append(("add", Ellipsoid(J(q), np.asarray(rad) * s, Rj), 0.35 * s))  # hinged lower jaw and chin
    body.append(("add", Ellipsoid(J((0, -3.7, -1.38)), np.array([0.62, 1.5, 0.25]) * s, Rj), 0.1 * s))  # tongue
    for sx in (-1, 1):  # small rounded ears pinned back
        b0, tip = P((sx * 2.05, 0.7, 0.7)), P((sx * 2.55, 1.9, 1.7))
        op = R @ _n((sx * 0.6, -1.0, 0.1))
        body.append(("add", FlatCone(b0, tip, 0.85 * s, 0.45 * s, config.fdm_pick(0.85, 1.1), side=np.cross(op, tip - b0)), 0.25 * s))
        body.append(("sub", FlatCone(b0 + (tip - b0) * 0.2 + op * 0.62, b0 + (tip - b0) * 0.8 + op * 0.58, 0.45 * s, 0.2 * s, 0.45 * s,
                                     side=np.cross(op, tip - b0)), 0.2 * s))  # the ear's cup
    det = []
    for sx in (-1, 1):
        det += bezier_tube_ops(P((sx * 1.15, -2.7, -1.3 + lift)), P((sx * 1.05, -4.2, -1.4 + lift)), P((sx * 0.7, -5.8, -1.3 + lift * 0.5)),
                               0.28 * s, 0.24 * s, n=7, k=0.08 * s)  # upper gums
        det += bezier_tube_ops(J((sx * 0.95, -2.7, -1.45)), J((sx * 0.85, -4.0, -1.5)), J((sx * 0.55, -5.2, -1.45)),
                               0.26 * s, 0.22 * s, n=7, k=0.08 * s)  # lower gums
        ln = 1.5 + 1.2 * min(1.0, jaw_open / 40.0)
        det.append(("add", Cone(P((sx * 1.02, -4.55, -1.35 + lift)), P((sx * 1.12, -4.8, -1.35 - ln)), rf(0.42 * s), _tip(0.1)), 0.06 * s))  # sabre canines
        det.append(("add", Cone(J((sx * 0.72, -4.55, -1.5)), J((sx * 0.75, -4.7, -0.45)), rf(0.34 * s), _tip(0.1)), 0.05 * s))  # lower canines
        for k in range(3):  # premolars, upper and lower
            yk = -2.9 - 0.45 * k
            det.append(("add", Cone(P((sx * 1.08, yk, -1.35 + lift)), P((sx * 1.06, yk - 0.05, -1.85 + lift)), rf(0.27 * s), _tip(0.12)), 0.04 * s))
            det.append(("add", Cone(J((sx * 0.9, yk, -1.5)), J((sx * 0.9, yk - 0.05, -1.08)), rf(0.25 * s), _tip(0.12)), 0.04 * s))
    for k in range(4):  # incisors
        x = (-0.45 + 0.3 * k)
        det.append(("add", Cone(P((x, -5.85 + 0.05 * abs(k - 1.5), -1.25 + lift * 0.5)), P((x, -5.9, -1.7 + lift * 0.5)), rf(0.2 * s), rf(0.16 * s)), 0.04 * s))
        det.append(("add", Cone(J((x * 0.85, -5.15, -1.55)), J((x * 0.85, -5.2, -1.15)), rf(0.19 * s), rf(0.15 * s)), 0.04 * s))
    eyes = []
    for sx in (-1, 1):  # deep-set eyes under the brow
        det.append(("sub", Sphere(P((sx * 0.98, -1.85, 0.32)), 0.62 * s), 0.15 * s))
        det.append(("add", Sphere(P((sx * 0.98, -1.8, 0.3)), 0.5 * s), 0.05 * s))
        det.append(("add", Ellipsoid(P((sx * 0.98, -1.95, 0.66)), np.array([0.62, 0.32, 0.26]) * s, R @ rot_matrix(-15, 0, -sx * 12)), 0.1 * s))  # heavy lid
        if not config.FDM:
            det.append(("sub", Sphere(P((sx * 0.98, -2.28, 0.28)), 0.15), 0.02))  # pupil
        eyes.append(P((sx * 0.98, -1.72, 0.3)))
        det.append(("sub", Sphere(P((sx * 0.45, -6.7, -0.05)), 0.24 * s), 0.05 * s))  # flared nostrils
        det.append(("add", Ellipsoid(P((sx * 0.7, -6.45, 0.0)), np.array([0.36, 0.28, 0.34]) * s, R), 0.08 * s))
    det.append(("sub", Cone(P((0, -6.72, -0.45)), P((0, -6.45, -0.95)), 0.08 * s), 0.05 * s))  # philtrum
    # ---- mane: strand clumps over the back of the head and down the neck, cheek tufts, beard
    for row in range(2):
        nrow = 9 if row == 0 else 8
        for j in range(nrow):
            a = math.radians(-100 + 200 * (j + 0.5 * row) / (nrow - 1 + 0.5 * row))
            q0 = P((2.0 * math.sin(a), 0.5 + 1.9 * math.cos(a), 1.4 - 1.1 * row))
            back = R @ np.array([math.sin(a) * 0.55, 1.5 + 0.3 * math.cos(a), -0.7])
            jit = rng.normal(size=3) * 0.15
            q1 = q0 + back * s + np.array([0, 0, -0.9]) + jit
            q2 = q1 + (R @ np.array([math.sin(a) * 0.35, 0.8, -0.8])) * s + np.array([0, 0, -1.8]) + jit
            det += bezier_tube_ops(q0, q1, q2, rf(0.55 * s), rf(0.36), n=8, k=0.03)  # a ruff lying down over the nape
    for sx in (-1, 1):
        for j in range(5):
            q0 = P((sx * 1.9, -0.9 + 0.35 * j, -0.6 - 0.25 * j))
            q2 = q0 + (R @ np.array([sx * (1.5 - 0.1 * j), 0.9 + 0.2 * j, -0.5 - 0.2 * j])) * s + rng.normal(size=3) * 0.15
            det += bezier_tube_ops(q0, (q0 + q2) / 2 + (R @ np.array([sx * 0.3, 0, 0.25])) * s, q2, rf(0.42 * s), rf(0.34), n=6, k=0.03)
    for j in range(4):
        x = -0.45 + 0.3 * j
        q0 = J((x, -4.7, -2.2))
        q2 = q0 + (Rj @ np.array([x * 0.4, 1.0, -1.4])) * s + rng.normal(size=3) * 0.12
        det += bezier_tube_ops(q0, (q0 + q2) / 2 + (Rj @ np.array([0, -0.2, -0.1])) * s, q2, rf(0.38 * s), rf(0.34), n=6, k=0.03)
    info = {"P": P, "R": R, "s": s, "eyes": eyes, "neck": P((0, 1.7, -1.4)), "top": P((0, 0.4, 2.4))}
    return body, det, info


def _ring_folds(f, pts, rads, rng, start=4, end=None):
    """Ring folds of uneven spacing and depth cut round a tube."""
    end = len(pts) - 2 if end is None else end
    i = start
    while i < end:
        tg = _n(pts[i + 1] - pts[i - 1])
        f.sub(Torus(pts[i], tg, rads[i] + 0.05, rng.uniform(0.11, 0.18)), k=0.06)
        i += int(rng.integers(2, 5))


def _suckers(f, pts, rads, under, start=4, step=2):
    """A double row of cupped suckers (resin) or domed studs (FDM) along the side of a tentacle facing under(i)."""
    rf = config.r_feature
    for i in range(start, len(pts) - 3, step):
        tg = _n(pts[i + 1] - pts[i - 1])
        u = np.asarray(under(i, pts[i]), float)
        dn = u - tg * (tg @ u)
        if np.linalg.norm(dn) < 1e-3:
            continue
        dn = _n(dn)
        sd = np.cross(tg, dn)
        for e in (-1, 1):
            q = f.surface_point(pts[i] + sd * e * rads[i] * 0.4, dn, t_max=rads[i] + 1.0)
            if q is None:
                continue
            if config.FDM:
                f.add(Sphere(q - dn * 0.1, rf(0.55)), k=0.05)
            else:
                rs = max(0.42, rads[i] * 0.3)
                f.add(Sphere(q - dn * rs * 0.45, rs), k=0.06)  # a domed sucker
                f.sub(Sphere(q + dn * rs * 0.42, rs * 0.42), k=0.03)  # with its cup


def _scales(f, a, b, ra, rb, rows, around, size, only=None):
    """Overlapping scale rows round the limb segment a-b (radii ra, rb), each scale an ellipsoid on the surface."""
    ax = _n(np.asarray(b, float) - np.asarray(a, float))
    u, v, _w = frame(ax)
    for i in range(rows):
        t = (i + 0.5) / rows
        c = a + (b - a) * t
        r = ra + (rb - ra) * t
        for j in range(around):
            ang = 2 * math.pi * (j + 0.5 * (i % 2)) / around
            d = u * math.cos(ang) + v * math.sin(ang)
            if only is not None and not only(d):
                continue
            q = f.surface_point(c, d, t_max=r + 3.0)
            if q is None:
                continue
            tn = np.cross(d, ax)
            f.add(Ellipsoid(q - d * 0.1 - ax * 0.15, (size * 0.9, size * 1.15, size * 0.32), np.stack([tn, ax, d], 1)), k=0.06)


def build(seed=6660):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.165, 0.17))  # coarser for FDM, which grows the surface, to keep under the Large triangle limit
    Z = lambda z: H + z  # noqa: E731
    V = lambda x, y, z: np.array([x, y, Z(z)], float)  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    ops = []
    # ---- trunk: pelvis, belly, barrel chest leaning forward, back hump, shoulders
    ops += [("add", Ellipsoid(V(0, 4.5, 16.0), (6.5, 5.0, 4.5)), 0.0),
            ("add", Ellipsoid(V(0, 2.6, 21.0), (7.0, 5.5, 5.5)), 2.0),
            ("add", Ellipsoid(V(0, 1.0, 27.0), (9.0, 6.0, 5.6), rot_matrix(-12, 0, 0)), 2.0),
            ("add", Ellipsoid(V(0, 4.6, 29.5), (7.5, 4.5, 4.6)), 1.6)]
    for sx in (-1, 1):
        ops += [("add", Sphere(V(sx * 9.5, 1.5, 29.5), 4.0), 1.6),
                ("add", Ellipsoid(V(sx * 4.6, 2.6, 32.0), (3.6, 3.2, 2.4), rot_matrix(0, sx * 20, 0)), 1.4),  # trapezius into the neck roots
                ("add", Ellipsoid(V(sx * 4.3, -3.9, 28.2), (4.4, 1.5, 2.5), rot_matrix(-20, sx * 12, sx * 14)), 1.0),  # pectorals, flat slabs
                ("add", Ellipsoid(V(sx * 7.0, -0.8, 23.5), (1.6, 3.0, 3.6), rot_matrix(0, 0, sx * 25)), 1.0)]  # lats / serratus mass
    # ---- legs: short and heavy, bowed out at the knees, sprawling
    legs = {}
    for sx in (-1, 1):
        hip, knee, ank = V(sx * 5.5, 4.5, 15.5), V(sx * 11.0, -1.5, 10.5), V(sx * 8.2, 2.2, 3.8)
        legs[sx] = (hip, knee, ank)
        ops += [("add", Cone(hip, knee, 3.7, 2.8), 1.5), ("add", Sphere(knee, 2.7), 0.6), ("add", Cone(knee, ank, 2.5, 1.7), 0.6),
                ("add", Ellipsoid(hip + (knee - hip) * 0.45 + np.array([sx * 0.6, 0.6, 0.6]), (3.4, 3.0, 4.0),
                                  np.stack(list(frame(_n(knee - hip))[:2]) + [_n(knee - hip)], 1)), 1.0),  # thigh muscle
                ("add", Ellipsoid(knee + (ank - knee) * 0.35 + np.array([0, 1.0, 0]), (2.3, 2.3, 2.8),
                                  np.stack(list(frame(_n(ank - knee))[:2]) + [_n(ank - knee)], 1)), 0.6),  # calf
                ("add", Ellipsoid(ank + np.array([0, 1.6, -1.6]), (1.6, 1.7, 1.5)), 0.6)]  # heel
    # ---- arms: muscled to the elbow
    arms = {-1: (V(-10.5, 1.5, 30.0), V(-15.5, -1.0, 23.0)), 1: (V(10.5, 1.5, 30.0), V(15.5, -1.0, 22.0))}
    for sx, (sh, el) in arms.items():
        ax = _n(el - sh)
        M = np.stack(list(frame(ax)[:2]) + [ax], 1)
        ops += [("add", Cone(sh, el, 3.0, 2.3), 1.0),
                ("add", Ellipsoid(sh + ax * 1.2 + np.array([sx * 0.8, 0, 0.6]), (3.2, 3.0, 3.4), M), 1.0),  # deltoid
                ("add", Ellipsoid(sh + (el - sh) * 0.55 + np.array([0, -1.1, 0]), (2.2, 2.0, 3.0), M), 0.6),  # biceps
                ("add", Ellipsoid(sh + (el - sh) * 0.5 + np.array([sx * 0.3, 1.2, 0.2]), (2.1, 2.0, 3.0), M), 0.6),  # triceps
                ("add", Sphere(el, 2.35), 0.5)]
    # ---- tentacles from the elbows
    tR = _curve([arms[-1][1], V(-21.0, 0.0, 26.0), V(-20.5, -5.0, 33.0), V(-17.0, -13.0, 36.0), V(-14.0, -17.0, 34.0)], 30)
    tR += _curve([V(-14.0, -17.0, 34.0), V(-11.0, -17.5, 32.0), V(-10.5, -15.0, 30.0), V(-12.5, -14.5, 29.0)], 12)[1:]
    rR = [2.2 - 1.65 * (i / (len(tR) - 1)) ** 0.85 for i in range(len(tR))]
    cc = np.array([13.5, -11.5])  # the column the left tentacle coils round
    hel = []
    for i in range(46):
        u = i / 45
        th = math.radians(29 - 540 * u)
        hel.append(np.array([cc[0] + 3.55 * math.cos(th), cc[1] + 3.55 * math.sin(th), Z(14.0 - 12.0 * u)]))
    tL = _curve([arms[1][1], V(19.0, -3.0, 20.5), V(15.6, -8.0, 15.0), hel[0]], 18)
    tL += hel[1:]
    tL += _curve([hel[-1], hel[-1] + (hel[-1] - hel[-2]) * 3.0, V(8.5, -14.5, 0.8)], 6)[1:]
    rL = [2.2 - 1.5 * (i / (len(tL) - 1)) ** 0.8 for i in range(len(tL))]
    rL = [max(r, config.r_haft(0.5)) for r in rL]
    rR = [max(r, config.r_haft(0.5)) for r in rR]
    ops += _tube(tR, rR, k=0.12, k0=0.6) + _tube(tL, rL, k=0.12, k0=0.6)
    # ---- the forked tail, along the ground behind
    tail = _curve([V(0, 7.5, 14.0), V(0, 12.5, 9.0), V(2.0, 15.5, 2.5), V(7.0, 17.0, 1.8)], 20)
    rT = [3.0 - 1.4 * i / 19 for i in range(20)]
    fork1 = _curve([tail[-1], V(12.0, 17.0, 1.6), V(15.5, 12.0, 2.0), V(16.0, 8.0, 4.5)], 16)
    fork2 = _curve([tail[-1], V(9.0, 19.8, 1.3), V(6.0, 21.0, 1.0), V(2.5, 20.8, 0.45)], 16)
    rF = [max(1.6 - 0.95 * i / 15, config.r_haft(0.5)) for i in range(16)]
    ops.append(("add", Ellipsoid(V(0, 8.0, 14.5), (4.0, 3.6, 3.6)), 1.0))  # tail root
    ops += _tube(tail, rT, k=0.3, k0=1.0) + _tube(fork1, rF, k=0.12, k0=0.4) + _tube(fork2, rF, k=0.12, k0=0.4)
    # ---- two serpentine necks and the heads
    RA = _head_frame((-0.55, -0.8, 0.32), roll=-8)
    RB = _head_frame((0.2, -1.0, -0.12), roll=14)
    CA, CB = V(-10.2, -5.0, 45.5), V(6.8, -4.6, 49.0)
    hA_body, hA_det, infoA = _head(CA, RA, 1.3, 40.0, 1.0, rng)
    hB_body, hB_det, infoB = _head(CB, RB, 1.3, 14.0, 1.6, rng)
    necks = {}
    for key, root, c1, c2, info in (("A", V(-3.6, 1.2, 31.5), V(-7.2, 3.8, 38.0), V(-6.0, -1.0, 42.0), infoA),
                                    ("B", V(3.6, 1.2, 31.5), V(6.6, 4.2, 40.0), V(9.2, -0.5, 45.0), infoB)):
        pts = _curve([root, c1, c2, info["neck"]], 22)
        rads = [2.9 - 0.6 * i / 21 for i in range(22)]
        necks[key] = (pts, rads)
        ops += _tube(pts, rads, k=0.25, k0=1.4)
    ops += hA_body + hB_body
    ops.append(("add", Sphere(necks["A"][0][-1], 2.4), 0.8))
    ops.append(("add", Sphere(necks["B"][0][-1], 2.4), 0.8))
    # ---- feet: four splayed toes with hooked claws, webbing, a back spur
    feet = []
    for sx in (-1, 1):
        ank = legs[sx][2]
        tf = _n(np.array([sx * 0.3, -1.0, 0.0]))
        sd = np.cross(tf, (0, 0, 1.0))
        ball = np.array([ank[0], ank[1], Z(0.9)]) + tf * 2.8
        ops.append(("add", Cone(ank, ball, 1.6, 1.2), 0.6))
        ops.append(("add", Ellipsoid(ball, (1.9, 1.4, 0.9), np.stack([sd, tf, np.array([0, 0, 1.0])], 1)), 0.5))
        tips = []
        for j, (a, ln) in enumerate(((-40, 3.0), (-13, 3.6), (13, 3.6), (40, 3.0))):
            d = _n(tf * math.cos(math.radians(a)) + sd * math.sin(math.radians(a)) * sx)
            k1 = ball + d * ln * 0.5 + np.array([0, 0, 0.05])
            t = ball + d * ln + np.array([0, 0, -0.35])
            ops += [("add", Cone(ball, k1, 0.78, 0.66), 0.2), ("add", Sphere(k1, 0.72), 0.1), ("add", Cone(k1, t, 0.66, 0.55), 0.1)]
            feet.append((t, d))
            tips.append(t)
        for j in range(3):  # scalloped webbing between the toes
            mid = (tips[j] + tips[j + 1]) / 2
            q = ball + (mid - ball) * 0.62
            dd = _n(mid - ball)
            ops.append(("add", Ellipsoid(q + np.array([0, 0, -0.05]), (1.05, np.linalg.norm(mid - ball) * 0.55, config.fdm_pick(0.32, 0.55)),
                                         np.stack([np.cross(dd, (0, 0, 1.0)), dd, np.array([0, 0, 1.0])], 1)), 0.25))
        sp = ank + np.array([0, 1.9, -1.5])
        ops.append(("add", Cone(sp, sp + np.array([sx * 0.4, 1.4, -1.0]), 0.6, _tip(0.2)), 0.2))  # back spur
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, Z(60.0)), h)
    f.apply_ops(ops)
    # ---- a lumpy hide
    idx = np.nonzero(np.abs(f.d) < 0.6)
    Pq = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    n1, n2 = Noise3(2.0, seed + 1), Noise3(0.6, seed + 2)
    f.d[idx] = (f.d[idx] - 0.12 * np.maximum(n1(Pq[:, 0], Pq[:, 1], Pq[:, 2]), 0.0) + 0.035 * n2(Pq[:, 0], Pq[:, 1], Pq[:, 2])).astype(np.float32)
    f.apply_ops(hA_det + hB_det)
    # ---- the muzzle ridges: grooves cut along each side of each muzzle
    for info in (infoA, infoB):
        P, Rh = info["P"], info["R"]
        for sx in (-1, 1):
            for zj in (0.6, 0.1, -0.4):
                qs = []
                for y in np.linspace(-2.5, -5.5, 6):
                    q = f.surface_point(P((0, y, -0.3)), Rh @ _n((sx, 0.0, zj)), t_max=3.5)
                    if q is not None:
                        qs.append(q)
                for q0, q1 in zip(qs[:-1], qs[1:]):
                    f.sub(Cone(q0, q1, rf(0.17)), k=0.06)
    # ---- claws on the toes
    for t, d in feet:
        f.add(Cone(t - d * 0.2, t + d * 1.1 + np.array([0, 0, -0.6]), 0.5, _tip(0.15)), k=0.05)
    # ---- elbow collars with hooked spurs where the arms become tentacles
    for sx, (sh, el) in arms.items():
        tp = tR if sx < 0 else tL
        tg = _n(tp[2] - tp[0])
        f.add(Torus(el + tg * 0.9, tg, 2.0, 0.55), k=0.3)
        u, v, _w = frame(tg)
        for j in range(6):
            a = 2 * math.pi * j / 6 + 0.3
            d = u * math.cos(a) + v * math.sin(a)
            q = el + tg * 0.9 + d * 2.1
            f.add(Cone(q, q + d * 0.9 - tg * 1.0, rf(0.45), _tip(0.15)), k=0.08)
    # ---- tentacle ring folds and suckers: the raised one's underside down and in, the coiled one's toward the column
    _ring_folds(f, tR, rR, rng, start=5)
    _ring_folds(f, tL, rL, rng, start=5)
    _suckers(f, tR, rR, lambda i, p: np.array([0.3, 0.2, -1.0]), start=6)
    _suckers(f, tL, rL, lambda i, p: (np.array([cc[0], cc[1], p[2]]) - p) if i >= 18 else np.array([0, 0, -1.0]), start=6)
    # ---- necks: ring folds, dorsal spines, twisted torcs
    for key, (pts, rads) in necks.items():
        _ring_folds(f, pts, rads, rng, start=6, end=17)
        for i in range(3, 19, 2):
            tg = _n(pts[i + 1] - pts[i - 1])
            dors = np.array([0, 1.0, 0.45]) - tg * (tg @ np.array([0, 1.0, 0.45]))
            dors = _n(dors)
            q = f.surface_point(pts[i], dors, t_max=rads[i] + 2.0)
            if q is not None:
                f.add(Cone(q - dors * 0.3, q + _n(dors - tg * 0.4) * (1.5 - 0.04 * i), rf(0.6), rf(0.3)), k=0.12)
        i = 6
        tg = _n(pts[i + 1] - pts[i - 1])
        Rt = rads[i] + 0.25
        f.add(Torus(pts[i], tg, Rt, 0.5), k=0.1)
        u, v, _w = frame(tg)
        for j in range(18):  # the twist of the torc
            a = 2 * math.pi * j / 18
            d = u * math.cos(a) + v * math.sin(a)
            f.add(Sphere(pts[i] + d * Rt + tg * (0.28 if j % 2 else -0.28), rf(0.33)), k=0.05)
        fw = np.array([0, -1.0, 0.0]) - tg * (tg @ np.array([0, -1.0, 0.0]))
        fw = _n(fw)
        sdn = np.cross(tg, fw)
        for e in (-1, 1):  # knobbed terminals at the front
            f.add(Sphere(pts[i] + (fw * math.cos(0.3) + sdn * e * math.sin(0.3)) * (Rt + 0.2), 0.75), k=0.08)
    # ---- dorsal ridge of spines from the pelvis to the neck roots, flanked by bony plates
    for j in range(10):
        z = 15.5 + 1.6 * j
        o = V(0, 3.0, z)
        dn = _n(np.array([0, 1.0, 0.25 - 0.03 * j]))
        q = f.surface_point(o, dn, t_max=12.0)
        if q is None:
            continue
        ln = 2.4 + 1.8 * math.sin(math.pi * j / 9) + rng.uniform(-0.3, 0.3)
        sp = _n(dn + np.array([0, 0.2, 0.9]))
        f.add(Cone(q - dn * 0.5, q + sp * ln * 0.55, rf(1.05), rf(0.6)), k=0.2)
        f.add(Cone(q + sp * ln * 0.5, q + sp * ln + np.array([0, 0.5, 0]), rf(0.66), rf(0.32)), k=0.08)  # hooked back at the tip
        for sx in (-1, 1):
            o2 = V(sx * 1.9, 3.0, z + 0.8)
            d2 = _n(np.array([sx * 0.45, 1.0, 0.2]))
            q2 = f.surface_point(o2, d2, t_max=12.0)
            if q2 is not None:
                f.add(Band(q2 - d2 * 0.15, d2, 1.15, 0.8, 0.42, side=np.array([0, 0, 1.0])), k=0.3)
                f.add(Cone(q2 - d2 * 0.1, q2 + _n(d2 + np.array([0, 0, 0.8])) * 1.0, rf(0.55), rf(0.3)), k=0.12)  # a thorn on each plate
    # ---- shoulder spurs
    for sx, (sh, el) in arms.items():
        for j, d in enumerate(((sx * 0.4, 0.2, 1.0), (sx * 0.9, 0.5, 0.7), (sx * 0.5, 0.9, 0.6))):
            d = _n(np.array(d))
            q = f.surface_point(sh, d, t_max=10.0)
            if q is not None:
                f.add(Cone(q - d * 0.5, q + _n(d + np.array([sx * 0.2, 0.3, 0.3])) * (2.6 - 0.4 * j), rf(0.8), rf(0.3)), k=0.15)
    # ---- chest: sternum groove, rib ridges on the flanks; belly scutes
    sq = f.surface_point(V(0, 1.0, 27.0), (0, -1.0, 0.05), 12.0)
    if sq is not None:  # a shallow furrow between the pectorals
        f.sub(Ellipsoid(sq + np.array([0, 0.15, 0.4]), (0.55, 0.35, 2.4), rot_matrix(-20, 0, 0)), k=0.35)
    for sx in (-1, 1):
        for j in range(4):
            z = 27.5 - 1.5 * j
            qs = []
            for phi in np.linspace(25, 85, 7):
                p = math.radians(phi)
                q = f.surface_point(V(0, 1.5, z), _n(np.array([sx * math.sin(p), -math.cos(p) * 0.5, -0.12])), t_max=14.0)
                if q is not None:
                    qs.append(q)
            for q0, q1 in zip(qs[:-1], qs[1:]):
                f.add(Cone(q0, q1, rf(0.38)), k=0.2)
    for j in range(7):
        z = 16.6 + 1.25 * j
        dn = _n(np.array([0, -1.0, 0.12]))
        q = f.surface_point(V(0, 3.0, z), dn, t_max=12.0)
        if q is not None:
            wdt = 3.2 - 0.12 * abs(j - 3)
            f.add(Band(q - dn * 0.1, dn, wdt, 0.7, 0.38, side=np.array([1.0, 0, 0])), k=0.2)
    # ---- girdle: a rolled belt with studs and a demon-face boss; a ragged loincloth
    ring = []
    cz = 16.8
    for j in range(36):
        a = 2 * math.pi * j / 36
        d = np.array([math.sin(a), -math.cos(a), 0.0])
        q = f.surface_point(V(0, 3.8, cz + 0.6 * math.cos(a)), d, t_max=12.0)
        if q is not None:
            ring.append(q + d * 0.02)
    for q0, q1 in zip(ring, ring[1:] + ring[:1]):
        if np.linalg.norm(q1 - q0) < 2.5:
            f.add(Cone(q0, q1, 0.8), k=0.3)
    for q in ring[::3]:
        dd = _n(np.array([q[0], q[1] - 3.8, 0.0]))
        f.add(Sphere(q + dd * 0.4, rf(0.42)), k=0.06)
    bq = f.surface_point(V(0, 3.0, cz + 0.6), (0, -1.0, 0), t_max=12.0)
    if bq is not None:  # the boss: a little demon face with horns
        f.add(Sphere(bq + np.array([0, 0.4, 0]), 1.45), k=0.1)
        for sx in (-1, 1):
            f.sub(Sphere(bq + np.array([sx * 0.5, -0.95, 0.35]), 0.3), k=0.04)
            f.add(Cone(bq + np.array([sx * 0.8, -0.6, 0.9]), bq + np.array([sx * 1.6, -0.7, 2.0]), rf(0.4), rf(0.3)), k=0.05)
        f.sub(Ellipsoid(bq + np.array([0, -1.0, -0.5]), (0.6, 0.3, 0.18)), k=0.04)
    lc = f.surface_point(V(0, 3.0, cz - 0.8), (0, -1.0, 0), t_max=12.0)
    if lc is not None:
        th = config.fdm_pick(0.95, 1.1)
        top, bot = lc + np.array([0, -0.5, 0.2]), lc + np.array([0, -1.0, -5.4])
        ax = _n(bot - top)
        side = np.array([1.0, 0, 0])
        nrm = _n(np.cross(side, ax))
        f.add(FlatCone(top, bot, 1.7, 2.3, th, side=side, rr=0.15), k=0.25)  # the hide flap, flaring toward the hem
        for x, z0 in ((-1.1, 0.0), (0.05, 0.5), (1.15, 0.1)):  # hanging folds
            f.add(Cone(top + side * x * 0.7 + nrm * th * 0.2, bot + side * x * 1.15 + nrm * th * 0.25 + ax * (-0.4 - z0), rf(0.42), rf(0.36)), k=0.25)
        for x, ln in ((-1.6, 1.6), (-0.5, 2.4), (0.6, 1.3), (1.6, 2.0)):  # a ragged, torn hem: tongues of hide of uneven length
            q0 = bot + side * x * 0.8
            f.add(FlatCone(q0, q0 + ax * ln + side * x * 0.15, 0.75, rf(0.45), th, side=side, rr=0.15), k=0.15)
        for x, z in ((-0.8, 2.2), (0.9, 4.4)):  # stitched patches
            q = top + ax * z + side * x - nrm * th * 0.5
            for j in range(4):
                f.add(Sphere(q + side * (j - 1.5) * 0.45, rf(0.3)), k=0.03)
    # ---- scales on the legs and over the top of the tail and its forks
    for sx in (-1, 1):
        hip, knee, ank = legs[sx]
        _scales(f, hip + (knee - hip) * 0.1, knee, 3.7, 2.8, 7, 11, 0.75)
        _scales(f, knee, ank + (knee - ank) * 0.12, 2.5, 1.7, 7, 10, 0.62)
    for pts, rads in ((tail, rT), (fork1, rF), (fork2, rF)):
        for i in range(2, len(pts) - 2, 1):
            tg = _n(pts[i + 1] - pts[i - 1])
            sd = np.cross(tg, (0, 0, 1.0))
            if np.linalg.norm(sd) < 1e-3:
                continue
            sd = _n(sd)
            dors = _n(np.cross(sd, tg))
            for kk in range(-2, 3):
                a = math.radians(32 * kk + (16 if i % 2 else 0))
                nn = dors * math.cos(a) + sd * math.sin(a)
                q = f.surface_point(pts[i], nn, t_max=rads[i] + 2.0)
                if q is not None:
                    sz = max(0.45, rads[i] * 0.32)
                    f.add(Ellipsoid(q - nn * 0.1 - tg * 0.2, (sz * 0.9, sz * 1.1, 0.28), np.stack([np.cross(nn, tg), tg, nn], 1)), k=0.06)
        for i in range(3, len(pts) - 3, 3):  # dorsal spines down the tail
            tg = _n(pts[i + 1] - pts[i - 1])
            sd = np.cross(tg, (0, 0, 1.0))
            dors = _n(np.cross(sd, tg)) if np.linalg.norm(sd) > 1e-3 else np.array([0, 0, 1.0])
            q = f.surface_point(pts[i], dors, t_max=rads[i] + 2.0)
            if q is not None:
                f.add(Cone(q - dors * 0.3, q + _n(dors + tg * 0.6) * max(0.9, rads[i] * 0.8), rf(0.7), _tip(0.2)), k=0.12)
    # ---- barbed spades on the tail forks
    for pts in (fork1, fork2):
        e, d = pts[-1], _n(pts[-1] - pts[-3])
        flat = np.array([0, 0, 1.0]) - d * d[2]
        flat = _n(flat)
        wd = _n(np.cross(d, flat))
        t = config.fdm_pick(0.85, 1.1)
        f.add(FlatCone(e - d * 0.3, e + d * 2.6, 1.7, rf(0.35), t, side=wd), k=0.2)
        for sg in (-1, 1):  # barbs swept back
            q = e + wd * sg * 1.3 + d * 0.1
            f.add(FlatCone(q, q - d * 1.4 + wd * sg * 0.7, 0.6, rf(0.32), t, side=d), k=0.15)
    Zg = f.grid()[2]
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    global HEAD_TOP
    tops = [f.surface_point(info["top"] - np.array([0, 0, 1.5]), (0, 0, 1.0), t_max=8.0) for info in (infoA, infoB)]
    HEAD_TOP = max(float(q[2] - H) for q in tops if q is not None) if any(q is not None for q in tops) else None
    m_fig = f.to_manifold()
    # ---- Abyssal temple ruins: a broken fluted column, a fallen drum, rubble, skulls, bones, crystal shards
    col = np.array([cc[0], cc[1], Z(0.0)])
    gops = [("add", Cone(col + np.array([0, 0, -0.6]), col + np.array([0, 0, 1.0]), 4.0, 4.0), 0.0),  # plinth
            ("add", Cone(col + np.array([0, 0, 1.0]), col + np.array([0, 0, 1.6]), 3.6, 3.4), 0.15),
            ("add", Cone(col + np.array([0, 0, 1.4]), col + np.array([0, 0, 13.0]), 3.05, 2.9), 0.2)]
    for j in range(10):  # flutes
        a = 2 * math.pi * j / 10
        d = np.array([math.cos(a), math.sin(a), 0.0])
        gops.append(("sub", Cone(col + d * 3.2 + np.array([0, 0, 3.0]), col + d * 3.05 + np.array([0, 0, 13.5]), 0.45), 0.15))
    gops += [("sub", Box(col + np.array([0, 0, 15.2]), (5.0, 5.0, 2.0), 0.0, rot_matrix(14, -10, 30)), 0.3),  # the snapped top
             ("sub", Sphere(col + np.array([2.3, -2.0, 12.9]), 1.3), 0.3), ("sub", Sphere(col + np.array([-3.0, 0.8, 12.2]), 1.1), 0.3),
             ("sub", Sphere(col + np.array([0.5, 3.1, 13.4]), 1.2), 0.3)]
    dc, dd = V(-14.5, 9.5, 1.6), _n(np.array([1.0, 0.45, 0.0]))
    gops.append(("add", Cone(dc - dd * 3.0, dc + dd * 3.0, 2.5, 2.5), 0.0))  # a fallen drum, half sunk
    u, v, _w = frame(dd)
    for j in range(10):
        a = 2 * math.pi * j / 10
        dv = u * math.cos(a) + v * math.sin(a)
        if dv[2] < 0.2:
            continue  # no flutes near the ground line, where they would leave slivers
        gops.append(("sub", Cone(dc - dd * 2.4 + dv * 2.65, dc + dd * 2.4 + dv * 2.65, 0.4), 0.12))
    gops += [("sub", Sphere(dc + dd * 3.2 + np.array([0, 0, 1.6]), 1.2), 0.2), ("sub", Sphere(dc - dd * 3.0 + np.array([0.5, -1.0, 1.4]), 0.9), 0.2)]
    for c in ((-19.0, 3.0), (-9.5, -17.0), (9.0, -19.5), (19.0, -4.0), (-5.0, 18.5), (18.0, -11.0), (-17.5, -6.5)):
        g = V(c[0], c[1], 0.3)
        gops.append(("add", Box(g, rng.uniform(0.7, 1.4, 3), 0.25, rot_matrix(*rng.uniform(-30, 30, 2), rng.uniform(0, 180))), 0.1))  # rubble
    gops += skull_ops(V(-14.5, -13.0, 1.3), yaw=-30, pitch=-15, scale=0.9)
    gops += skull_ops(V(3.0, -18.5, 1.1), yaw=20, pitch=-10, roll=15, scale=0.75)
    gops += bone_ops(V(-7.0, -16.5, 0.6), V(-2.5, -19.5, 0.6), r=0.6, knob=1.0)
    gops += bone_ops(V(-20.0, -2.0, 0.6), V(-18.0, 2.5, 0.6), r=0.55, knob=0.95)
    gops += bone_ops(V(11.0, 19.0, 0.6), V(14.5, 16.0, 0.6), r=0.55, knob=0.95)
    for c, n_ in (((-19.0, -9.0), 5), ((19.5, 1.0), 4), ((-3.0, 21.0), 4)):  # clusters of jagged Abyssal crystal shards
        g = V(c[0], c[1], -0.3)
        for j in range(n_):
            a = 2 * math.pi * j / n_ + rng.uniform(-0.3, 0.3)
            lean = _n(np.array([math.cos(a) * 0.45, math.sin(a) * 0.45, 1.0]) * (0.5 if j == 0 else 1.0) + np.array([0, 0, 0.5 if j == 0 else 0]))
            ln = rng.uniform(4.5, 6.5) if j == 0 else rng.uniform(2.2, 4.0)
            b0 = g + np.array([math.cos(a), math.sin(a), 0]) * (0.0 if j == 0 else 0.8)
            gops.append(("add", Cone(b0, b0 + lean * ln, rng.uniform(0.95, 1.25) if j == 0 else rng.uniform(0.7, 0.9), rf(0.36)), 0.1))
    ground = field_from_ops(gops, config.vox(0.14), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.3)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the higher head above the base top (spines and mane excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/demogorgon.py",
#  "items": [
#   {"id": "detail:demogorgon", "name": "Demogorgon", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 54.0, "preview": "dnd-minis/previews/detail/demogorgon.jpg", "hp_note": "Demon prince", "engraved": "Demon prince",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "environment": ["abyss"],
#     "features": ["fangs", "forked tail", "mane", "scales", "serpentine necks", "spines", "suckers", "tentacle arms", "two baboon heads", "webbed claws"],
#     "gear": ["girdle", "loincloth", "neck torcs"],
#     "pose": ["rearing, one tentacle raised to lash, the other coiled round a column"],
#     "race": ["demogorgon"],
#     "role": ["demon prince"],
#     "weapons": ["bites", "tail", "tentacles"]}}
#  ]}
# ///
