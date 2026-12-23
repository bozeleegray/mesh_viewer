"""Horse kit (not a figure by itself): a riding-horse body for Large figures on a 50 mm base, standing on
the ground plane g, facing -Y, x > 0 its left side.

`horse_ops(g, ...)` returns (ops, info). The body is a deep barrel, a deep chest and rounded hindquarters
with shoulder and haunch masses. The neck is arched, carried up and forward, with a crest along the top.
The head is long, with a flat forehead, a tapering face, a soft muzzle, flared nostrils, round cheeks,
eyes and pricked ears. The legs are slim. The forelegs run forearm, knee, cannon, fetlock joint and
pastern to the hoof. The hind legs run thigh, stifle, gaskin, hock, cannon and fetlock to the hoof.
Either foreleg can be raised, pawing, with its knee lifted and its cannon folded back.

`info` holds the crest points (for a mane), the tail root, the hoof centres, the head frame and the
chest point, so a figure can dress it as a Nightmare, Unicorn, Pegasus or Centaur.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Sphere, rot_matrix
from detailed.canine import _n


def _cubic(c, t):
    c = [np.asarray(q, float) for q in c]
    return (1 - t) ** 3 * c[0] + 3 * (1 - t) ** 2 * t * c[1] + 3 * (1 - t) * t * t * c[2] + t ** 3 * c[3]


def _chain(ops, pts, rads, k=0.3):
    for i in range(len(pts) - 1):
        ops.append(("add", Cone(pts[i], pts[i + 1], rads[i], rads[i + 1]), k if i else k * 1.3))


def hoof_ops(c, fwd, r=1.0):
    """Hoof at c (its sole centre on the ground): a flared, slightly forward-raked cone with a coronet band."""
    f = _n(np.array([fwd[0], fwd[1], 0.0]))
    top = c + np.array([0, 0, 1.25 * r]) - f * 0.25 * r
    return [("add", Cone(c + np.array([0, 0, 0.35 * r]) + f * 0.12 * r, top, 1.12 * r, 0.82 * r), 0.12),
            ("add", Ellipsoid(c + np.array([0, 0, 0.3 * r]) + f * 0.1 * r, (1.15 * r, 1.2 * r, 0.32 * r)), 0.15),
            ("add", Ellipsoid(top + np.array([0, 0, -0.05]), (0.92 * r, 0.92 * r, 0.25 * r)), 0.12)]  # coronet


def head_ops(poll, muzzle, s=1.0):
    """Horse head from the poll to the muzzle tip. Returns (ops, frame R (x side, y back, z up), eye centres)."""
    poll, muzzle = np.asarray(poll, float), np.asarray(muzzle, float)
    fwd = _n(muzzle - poll)
    sd = _n(np.cross(fwd, (0, 0, 1.0)))
    if sd[0] < 0:
        sd = -sd
    up = _n(np.cross(fwd, sd))  # dorsal: perpendicular to the face, toward the forehead
    R = np.stack([sd, -fwd, up], 1)
    L = np.linalg.norm(muzzle - poll)
    P = lambda t, x=0.0, z=0.0: poll + fwd * L * t + sd * x * s + up * z * s  # noqa: E731
    rf = config.r_feature
    ops = [("add", Ellipsoid(P(0.12, 0, 0.0), np.array([1.55, 1.7, 1.5]) * s, R), 0.0),  # cranium / forehead
           ("add", Ellipsoid(P(0.3, 0, -0.9), np.array([1.6, 1.6, 1.7]) * s, R), 0.8),  # round cheeks / jowl
           ("add", Cone(P(0.2, 0, 0.6), P(0.82, 0, 0.1), 1.15 * s, 0.85 * s), 0.6),  # flat face / nasal bone
           ("add", Cone(P(0.35, 0, -1.2), P(0.85, 0, -0.75), 0.9 * s, 0.7 * s), 0.6),  # lower jaw
           ("add", Ellipsoid(P(0.9, 0, -0.25), np.array([1.05, 1.0, 1.0]) * s, R), 0.5)]  # soft muzzle
    eyes = []
    for sx in (-1, 1):
        ops.append(("sub", Ellipsoid(P(0.97, sx * 0.55, 0.1), np.array([0.28, 0.25, 0.36]) * s, R), 0.08))  # flared nostril
        ops.append(("add", Ellipsoid(P(0.97, sx * 0.62, 0.15), np.array([0.32, 0.32, 0.44]) * s, R), 0.05))
        e = P(0.22, sx * 1.35, 0.55)
        eyes.append(e)
        ops.append(("add", Ellipsoid(P(0.2, sx * 1.15, 0.9), np.array([0.6, 0.5, 0.25]) * s, R), 0.25))  # brow
        ops.append(("add", Sphere(e, 0.4 * s), 0.08))  # eye
        eb = P(-0.05, sx * 0.8, 1.2)  # ear base
        et = eb + up * 1.9 * s + sd * sx * 0.35 * s - fwd * 0.2 * s
        ops.append(("add", Cone(eb, et, 0.55 * s, rf(0.24)), 0.15))  # pricked ear
    ops.append(("sub", Cone(P(0.95, -0.55, -0.75), P(0.95, 0.55, -0.75), 0.1 * s), 0.04))  # mouth line
    return ops, R, eyes


def horse_ops(g, raise_fore=None, head_pitch=40.0, neck_up=1.0, s=1.0, y0=0.0, neck=True):
    """Horse body standing on ground z = g. raise_fore: None, -1 (right) or 1 (left) foreleg raised pawing.
    head_pitch: degrees the face is tilted below horizontal. y0 shifts the whole horse along Y. Returns (ops, info)."""
    S = lambda q: np.array([q[0] * s, y0 + q[1] * s, g + q[2] * s])  # noqa: E731
    ops = [("add", Ellipsoid(S((0, 0.5, 15.2)), np.array([4.1, 9.0, 4.4]) * s), 0.0),  # barrel
           ("add", Ellipsoid(S((0, -7.6, 15.0)), np.array([3.7, 3.6, 4.6]) * s), 1.6),  # deep chest
           ("add", Ellipsoid(S((0, -10.0, 15.6)), np.array([2.4, 1.6, 2.8]) * s), 1.2),  # point of the chest
           ("add", Ellipsoid(S((0, 7.6, 16.6)), np.array([4.3, 4.8, 4.4]) * s), 1.4),  # hindquarters
           ("add", Ellipsoid(S((0, 9.6, 18.5)), np.array([3.0, 2.8, 1.8]) * s), 1.0),  # croup
           ("add", Ellipsoid(S((0, -5.8, 19.0)), np.array([1.8, 3.4, 1.8]) * s), 1.2),  # withers
           ("add", Ellipsoid(S((0, 1.0, 11.2)), np.array([3.0, 6.0, 1.5]) * s), 1.2)]  # belly
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(S((sx * 2.4, -6.6, 15.6)), np.array([1.6, 2.6, 3.8]) * s, rot_matrix(-25, 0, 0)), 1.0))  # shoulder
        ops.append(("add", Ellipsoid(S((sx * 2.7, 8.2, 14.6)), np.array([1.7, 3.2, 3.8]) * s, rot_matrix(18, 0, 0)), 1.0))  # haunch
    # ---- neck: arched up and forward, a crest along the top (neck=False: no neck or head, e.g. a centaur)
    if not neck:
        return _legs_tail(ops, S, s, raise_fore, {})
    nb = S((0, -8.0, 17.4))
    nt = S((0, -12.6 - 0.6 * neck_up, 24.6 + 1.6 * (neck_up - 1)))  # throat-latch / poll region
    crest_c = [S((0, -5.2, 20.0)), S((0, -8.4, 23.6)), S((0, -10.8, 26.4)), nt + np.array([0, 0.6, 1.4]) * s]
    under_c = [S((0, -9.6, 14.2)), S((0, -12.0, 17.2)), S((0, -13.4, 20.4)), nt + np.array([0, -0.4, -1.0]) * s]
    for i in range(7):
        t = i / 6
        a, b = _cubic(crest_c, t), _cubic(under_c, t)
        c = (a + b) / 2
        r = np.linalg.norm(a - b) / 2
        ops.append(("add", Ellipsoid(c, np.array([1.55 + 0.35 * (1 - t), r * 0.9, r * 0.9 + 0.3]) * np.array([s, 1, 1]),
                                     rot_matrix(-35 - 25 * t, 0, 0)), 1.0))
    crest = [_cubic(crest_c, t) for t in np.linspace(0.0, 1.0, 9)]
    # ---- head
    poll = nt + np.array([0, -0.6, 1.0]) * s
    a = math.radians(head_pitch)
    muzzle = poll + np.array([0, -math.cos(a), -math.sin(a)]) * 8.8 * s
    hops, hR, eyes = head_ops(poll, muzzle, s=s)
    ops += hops
    ops.append(("add", Cone(nt, poll + (muzzle - poll) * 0.25, 1.6 * s, 1.5 * s), 0.8))  # throat-latch
    return _legs_tail(ops, S, s, raise_fore, {"crest": crest, "head_R": hR, "poll": poll, "muzzle": muzzle, "eyes": eyes})


def _legs_tail(ops, S, s, raise_fore, info):
    hooves = {}
    rf = config.r_feature
    for sx in (-1, 1):
        x = sx * 2.3
        el = S((x * 1.08, -7.4, 11.4))
        if raise_fore == sx:  # pawing: knee lifted forward, cannon folded back under
            kn = S((x, -11.0, 9.6))
            fl = S((x, -10.0, 5.2))
            hc = fl + np.array([0, -0.9, -1.4]) * s
            hf = _n(hc - fl)
        else:
            kn = S((x, -7.8, 6.3))
            fl = S((x, -8.0, 1.75))
            hc = S((x, -8.7, 0.0))
            hf = np.array([0, -1.0, 0])
        ops.append(("add", Ellipsoid(el + (kn - el) * 0.3, np.array([1.25, 1.35, 2.4]) * s, _frame(kn - el)), 0.6))  # forearm muscle
        _chain(ops, [el, kn], [1.25 * s, 0.82 * s], 0.5)
        ops.append(("add", Ellipsoid(kn, np.array([0.85, 0.9, 0.95]) * s), 0.25))  # knee
        _chain(ops, [kn, fl], [0.68 * s, 0.62 * s], 0.25)  # cannon
        ops.append(("add", Sphere(fl, 0.8 * s), 0.25))  # fetlock joint
        if raise_fore == sx:
            pt = hc - hf * 0.4 * s
            _chain(ops, [fl, pt], [0.66 * s, 0.6 * s], 0.2)
            hb = hc
            Rh = _frame(-hf)
            ops.append(("add", Cone(hb + Rh @ np.array([0, 0, 0.1]), hb + Rh @ np.array([0, 0, 1.2]) * s, 1.05 * s, 0.82 * s), 0.12))
        else:
            pt = S((x, -8.35, 1.25))
            _chain(ops, [fl, pt], [0.66 * s, 0.62 * s], 0.2)  # pastern
            ops += hoof_ops(hc, hf, r=s)
        hooves[("fore", sx)] = hc
        # hind leg
        xh = sx * 2.5
        st = S((xh * 1.12, 4.8, 12.4))  # stifle
        ho = S((xh, 10.4, 6.6))  # hock
        fh = S((xh, 9.6, 1.75))
        hh = S((xh, 9.0, 0.0))
        ops.append(("add", Ellipsoid(S((sx * 2.8, 7.4, 12.6)), np.array([1.7, 2.6, 3.0]) * s, rot_matrix(-20, 0, 0)), 0.9))  # thigh / gaskin mass
        _chain(ops, [st, ho], [1.45 * s, 0.85 * s], 0.6)
        ops.append(("add", Ellipsoid(ho + np.array([0, 0.25, 0.1]) * s, np.array([0.8, 1.05, 0.95]) * s), 0.25))  # hock point
        _chain(ops, [ho, fh], [0.72 * s, 0.62 * s], 0.25)
        ops.append(("add", Sphere(fh, 0.8 * s), 0.25))
        _chain(ops, [fh, S((xh, 9.2, 1.25))], [0.66 * s, 0.62 * s], 0.2)
        ops += hoof_ops(hh, (0, -1.0, 0), r=s)
        hooves[("hind", sx)] = hh
    tail_root = S((0, 11.6, 18.4))
    ops.append(("add", Cone(S((0, 10.4, 18.8)), tail_root + np.array([0, 0.8, -0.4]) * s, 1.0 * s, 0.75 * s), 0.4))  # dock
    info.update({"tail_root": tail_root + np.array([0, 0.8, -0.4]) * s, "hooves": hooves,
                 "chest": S((0, -10.0, 15.6)), "withers": S((0, -5.8, 20.6)), "back": S((0, 1.0, 19.6)), "rf": rf})
    return ops, info


def _frame(z):
    z = _n(z)
    x = np.cross((0, 0, 1.0), z)
    if np.linalg.norm(x) < 1e-6:
        x = np.array([1.0, 0, 0])
    x = _n(x)
    return np.stack([x, np.cross(z, x), z], 1)
