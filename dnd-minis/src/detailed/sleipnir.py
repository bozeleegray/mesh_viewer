"""Sleipnir, Large, 50 mm base: the eight-legged grey horse of Odin in Norse mythology, as the Gotlandic picture
stones show him: striding out at a fast walk on eight legs, four under the chest and four under the
hindquarters, saddled and bridled for his rider, his mane and tail flying. The Sigrdrífumál tells of runes cut on
Sleipnir's teeth.

Built here:
- Body, neck and head on the Horse kit (`horse.horse_ops`); its four legs are replaced by eight built from the
  same leg ops (`horse.hoof_ops`), two side by side at each corner: four hooves planted, two forelegs lifted
  with the hoof cocked back, two hind legs stepping forward.
- Tack: a saddle cloth with a rolled edge, a saddle with pommel and cantle, girth, stirrup leathers and
  D-ring stirrups (strap laying from `biped.strap`), and a bridle with browband, noseband, bit and reins.
- Parted lips showing the incisors, cut with runes, and a long mane and tail streaming back.

Base (rocky): grass tufts and a few stones.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.ndimage import gaussian_filter

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, Sphere, field_from_ops, frame, rot_matrix
from detailed import horse
from detailed.biped import strap
from detailed.bugbear import first_hit
from detailed.canine import _n
from detailed.folk import Torus

META = {"name": "Sleipnir", "diam": 50.0, "size": "L", "height": 30.0, "color": (150, 150, 148)}
TAGS = {"category": "monster", "race": "sleipnir", "creature_type": "celestial", "role": "steed of odin",
        "weapons": ["hooves"], "gear": ["saddle", "bridle", "saddle cloth"], "armor": "none",
        "features": ["eight legs", "grey horse", "flying mane", "runes on teeth"],
        "pose": "striding at a fast walk on eight legs"}
HEAD_TOP = None
S_ = 1.05  # horse kit scale
Y0 = 1.4


def _bez(c, t):
    return (1 - t) ** 3 * c[0] + 3 * (1 - t) ** 2 * t * c[1] + 3 * (1 - t) * t * t * c[2] + t ** 3 * c[3]


# ------------------------------------------------------------------ legs (the kit's, posed one by one)
def fore_leg(ops, S, s, sx, dx, dy, lift):
    """A kit foreleg, moved dx outward and dy back (mm). lift: None planted, else the height factor of
    the raised leg, its knee forward, cannon folded back and hoof cocked."""
    off = np.array([sx * dx, dy, 0.0])
    P = lambda y, z, x=sx * 2.3: S((x, y, z)) + off  # noqa: E731
    el = P(-7.4, 11.4, sx * 2.48)
    if lift is None:
        kn, fl, hc = P(-7.8, 6.3), P(-8.0, 1.75), P(-8.7, 0.0)
    else:
        kn = P(-10.7, 7.0 + 1.0 * lift)
        fl = P(-9.6, 3.2 + 1.2 * lift)
        hc = P(-8.6, 1.3 + 1.2 * lift)
    ops.append(("add", Ellipsoid(el + (kn - el) * 0.3, np.array([1.2, 1.3, 2.4]) * s, horse._frame(kn - el)), 0.5))
    horse._chain(ops, [el, kn], [1.2 * s, 0.8 * s], 0.4)
    ops.append(("add", Ellipsoid(kn, np.array([0.85, 0.9, 0.95]) * s), 0.2))
    horse._chain(ops, [kn, fl], [0.66 * s, 0.6 * s], 0.2)
    ops.append(("add", Sphere(fl, 0.76 * s), 0.2))
    if lift is None:
        horse._chain(ops, [fl, P(-8.35, 1.25)], [0.66 * s, 0.62 * s], 0.2)
        ops += horse.hoof_ops(hc, (0, -1.0, 0), r=s)
    else:
        hf = _n(hc - fl)
        horse._chain(ops, [fl, hc - hf * 0.4 * s], [0.66 * s, 0.6 * s], 0.2)
        Rh = horse._frame(-hf)
        ops.append(("add", Cone(hc + Rh @ np.array([0, 0, 0.1]), hc + Rh @ np.array([0, 0, 1.2]) * s, 1.05 * s, 0.82 * s), 0.12))


def hind_leg(ops, S, s, sx, dx, dy, step):
    off = np.array([sx * dx, dy, 0.0])
    xh = sx * 2.5
    P = lambda y, z, x=xh: S((x, y, z)) + off  # noqa: E731
    st = P(4.8, 12.4, xh * 1.12)
    if step:  # swung forward, the hoof just clear of the ground
        ho, fh, hh = P(8.0, 6.9), P(5.8, 2.9), P(4.8, 1.0)
        pt = P(5.2, 2.3)
    else:
        ho, fh, hh = P(10.6, 6.6), P(9.8, 1.75), P(9.2, 0.0)
        pt = P(9.4, 1.25)
    ops.append(("add", Ellipsoid(P(7.2, 12.6, sx * 2.8), np.array([1.6, 2.4, 3.0]) * s, rot_matrix(-20, 0, 0)), 0.8))
    horse._chain(ops, [st, ho], [1.4 * s, 0.82 * s], 0.5)
    ops.append(("add", Ellipsoid(ho + np.array([0, 0.25, 0.1]) * s, np.array([0.8, 1.05, 0.95]) * s), 0.2))
    horse._chain(ops, [ho, fh], [0.7 * s, 0.6 * s], 0.2)
    ops.append(("add", Sphere(fh, 0.76 * s), 0.2))
    horse._chain(ops, [fh, pt], [0.66 * s, 0.62 * s], 0.2)
    if step:
        hf = _n(hh - fh)
        Rh = horse._frame(-hf)
        ops.append(("add", Cone(hh + Rh @ np.array([0, 0, 0.1]), hh + Rh @ np.array([0, 0, 1.2]) * s, 1.05 * s, 0.82 * s), 0.12))
    else:
        ops += horse.hoof_ops(hh, (0, -1.0, 0), r=s)


def on_surface(f, o, d, off=0.0, t_max=12.0):
    p = first_hit(f, o, d, t_max=t_max)
    return None if p is None else (p + _n(d) * off, _n(d))


def build(seed=2079):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    s, y0 = S_, Y0
    S = lambda q: np.array([q[0] * s, y0 + q[1] * s, H + q[2] * s])  # noqa: E731
    ops, info = horse.horse_ops(H, head_pitch=55.0, neck_up=1.1, s=s, y0=y0)
    n_legs = len(horse._legs_tail([], S, s, None, {})[0])  # the kit appends its legs and dock last
    ops = ops[:-n_legs]
    tail_root = info["tail_root"]
    ops.append(("add", Cone(S((0, 10.4, 18.8)), tail_root, 1.0 * s, 0.75 * s), 0.4))  # dock
    # ---- eight legs: on each side the inner fore is lifted and the inner hind steps; the outer ones stand
    for sx in (-1, 1):
        fore_leg(ops, S, s, sx, -0.1, -0.5, 1.0 if sx < 0 else 0.45)
        fore_leg(ops, S, s, sx, 1.8, 2.5, None)
        hind_leg(ops, S, s, sx, -0.2, -0.3, True)
        hind_leg(ops, S, s, sx, 1.7, 2.6, False)
        ops.append(("add", Ellipsoid(S((sx * 3.1, -4.6, 14.2)), np.array([1.6, 2.4, 3.2]) * s, rot_matrix(-20, 0, 0)), 1.0))
        ops.append(("add", Ellipsoid(S((sx * 3.2, 9.6, 14.6)), np.array([1.6, 2.8, 3.4]) * s, rot_matrix(18, 0, 0)), 1.0))
    lo = np.min([o[1].bbox()[0] for o in ops], 0) - 4.0
    hi = np.max([o[1].bbox()[1] for o in ops], 0) + 4.0
    f = Field(lo, hi + np.array([0.0, 6.0, 0.0]), config.vox(0.12))  # room behind for the flying tail
    f.apply_ops(ops)

    # ---- head frame
    poll, muzzle = info["poll"], info["muzzle"]
    hR = info["head_R"]
    fwd = _n(muzzle - poll)
    sd = hR[:, 0]
    up = hR[:, 2]
    L = float(np.linalg.norm(muzzle - poll))
    P = lambda t, x=0.0, z=0.0: poll + fwd * L * t + sd * x * s + up * z * s  # noqa: E731
    # parted lips: a gape cut into the front of the muzzle, the incisors set in it facing forward
    tn = _n(fwd + up * 0.85)  # outward normal of the tooth row
    tv = _n(np.cross(tn, sd))
    if tv[2] < 0:
        tv = -tv
    Mm = np.stack([sd, tn, tv], 1)
    hitm = first_hit(f, P(0.88, 0, -0.55), tn, t_max=5.0)
    mc = hitm - tn * 0.05
    f.sub(Box(mc + tn * 0.35, (1.0, 0.7, 0.7), 0.25, Mm), k=0.12)

    # ---- saddle cloth: an offset of the smoothed body inside a rectangle, with a rolled edge
    ya, yb, zc = y0 - 4.4 * s, y0 + 3.4 * s, H + 13.4 * s
    X, Y, Z = f.grid()
    xx, yy, zz = (np.broadcast_to(A, f.d.shape) for A in (X, Y, Z))
    sm = gaussian_filter(f.d, 2.5 if config.QUALITY == "print" else 1.0)
    region = np.maximum(np.maximum(ya - yy, yy - yb), zc - zz)
    f.d = np.minimum(f.d, np.maximum(sm - config.fdm_pick(0.45, 0.6), region)).astype(np.float32)
    hz = H + 15.5 * s
    hit = lambda y, th: first_hit(f, np.array([0.0, y, hz]), (math.sin(th), 0.0, math.cos(th)), t_max=10.0)  # noqa: E731
    th_end = math.radians(108)
    edge = [hit(ya + 0.2, t) for t in np.linspace(-th_end, th_end, 25)]
    edge += [hit(y, th_end) for y in np.linspace(ya + 0.2, yb - 0.2, 10)[1:]]
    edge += [hit(yb - 0.2, t) for t in np.linspace(th_end, -th_end, 25)[1:]]
    edge += [hit(y, -th_end) for y in np.linspace(yb - 0.2, ya + 0.2, 10)[1:]]
    edge = [p for p in edge if p is not None]
    for p, q in zip(edge[:-1], edge[1:]):
        if np.linalg.norm(q - p) < 3.0:
            f.add(Cone(p, q, config.fdm_pick(0.4, 0.55)), k=0.08)

    # ---- girth round the barrel, over the cloth
    gy = y0 - 1.6 * s
    girth = [on_surface(f, np.array([0.0, gy, hz]), (math.sin(a), 0.0, math.cos(a)), 0.0)
             for a in np.linspace(0, 2 * math.pi, 44, endpoint=False)]
    strap(f, [g_ for g_ in girth if g_ is not None], 1.3, 0.55, closed=True)

    # ---- saddle: seat, raised pommel and cantle, side flaps
    top = lambda y: first_hit(f, np.array([0.0, y, hz]), (0, 0, 1.0), t_max=12.0)  # noqa: E731
    sy = y0 - 0.8 * s
    seat_z = top(sy)[2]
    f.add(Ellipsoid((0, sy, seat_z + 0.15), (2.5, 3.2, 0.95)), k=0.4)
    pom = np.array([0.0, sy - 2.8, seat_z + 1.25])
    f.add(Ellipsoid(pom, (1.35, 0.7, 1.35), rot_matrix(12, 0, 0)), k=0.4)
    f.add(Sphere(pom + np.array([0, -0.15, 1.2]), 0.65), k=0.25)  # pommel knob
    f.add(Ellipsoid((0, sy + 2.9, seat_z + 1.15), (2.2, 0.75, 1.5), rot_matrix(-18, 0, 0)), k=0.4)  # cantle
    for sx in (-1, 1):
        flap = [on_surface(f, np.array([0.0, sy, hz]), (sx * math.sin(a), 0.0, math.cos(a)), 0.1)
                for a in np.radians(np.linspace(8, 78, 9))]
        strap(f, [p for p in flap if p is not None], 3.0, 0.55)
    # stirrup leathers and D-ring stirrups
    for sx in (-1, 1):
        lea = [on_surface(f, np.array([0.0, sy + 0.5, hz]), (sx * math.sin(a), 0.0, math.cos(a)), 0.35)
               for a in np.radians(np.linspace(40, 112, 10))]
        lea = [p for p in lea if p is not None]
        low = lea[-1][0]
        end = low + np.array([sx * 0.15, 0.0, -2.2])
        lea.append((end, np.array([sx * 1.0, 0, 0])))
        strap(f, lea, 1.0, 0.55)
        c = end + np.array([sx * 0.2, 0.0, -1.0])
        f.add(Torus(c, (1.0, 0, 0), 1.05, config.fdm_pick(0.38, 0.52)), k=0.06)
        f.add(Box(c + np.array([0, 0, -1.05]), (config.fdm_pick(0.45, 0.55), 1.0, 0.3), 0.15), k=0.08)  # tread

    # ---- bridle
    def band(t, a0, a1, n=24, z=0.0):
        c = P(t, 0, z)
        pts = [on_surface(f, c, sd * math.sin(a) + up * math.cos(a), 0.05, t_max=5.0)
               for a in np.radians(np.linspace(a0, a1, n))]
        return [p for p in pts if p is not None]

    strap(f, band(0.72, 0, 360), 0.85, 0.55)  # noseband
    strap(f, band(0.2, -80, 80), 0.8, 0.5)  # browband
    bits = {}
    for sx in (-1, 1):
        cheek = []
        for t in np.linspace(0.0, 1.0, 12):  # headstall: from behind the ears down the cheek to the bit
            tt = 0.04 + 0.82 * t
            a = math.radians(sx * (18 + 92 * min(1.0, t * 1.6)))
            p = on_surface(f, P(tt, 0, -0.35 * t), sd * math.sin(a) + up * math.cos(a), 0.05, t_max=5.0)
            if p is not None:
                cheek.append(p)
        strap(f, cheek, 0.8, 0.5)
        crown = band(0.04, 0, sx * 20, 4)
        strap(f, crown, 0.8, 0.5)
        bp = cheek[-1][0] + sd * sx * 0.15
        bits[sx] = bp
        f.add(Torus(bp, sd, 0.6, config.fdm_pick(0.3, 0.5)), k=0.05)  # bit ring
    # reins from the bit back along the neck to the pommel
    for sx in (-1, 1):
        a, b = bits[sx], pom + np.array([sx * 0.8, -0.2, 0.3])
        ctrl = [a, a + np.array([sx * 0.7, 4.0, -3.6]), b + np.array([sx * 3.0, -4.0, -3.0]), b]
        pts = []
        for i, t in enumerate(np.linspace(0, 1, 26)):
            p = _bez(ctrl, t)
            o = np.array([0.0, p[1], p[2]])
            if 0 < i < 25 and f.sample(o[None])[0] < 0:  # lie on the neck
                q = first_hit(f, o, (sx, 0, 0), t_max=8.0)
                if q is not None and abs(q[0]) + 0.2 > abs(p[0]) * 0.5:
                    p = q + np.array([sx * 0.2, 0, 0])
            pts.append(p)
        for p, q in zip(pts[:-1], pts[1:]):
            f.add(Cone(p, q, config.fdm_pick(0.36, 0.52)), k=0.06)

    # ---- mane streaming back, forelock
    crest = info["crest"]
    for i, c in enumerate(crest[1:]):
        t = i / (len(crest) - 2)
        for sx, lift in ((-0.55, 0.0), (0.55, 0.0), (0.0, 0.8)):
            a = c + np.array([sx, 0.1, 0.1])
            ctrl = [a, a + np.array([sx * 1.0, 1.6, 1.0 + lift * 0.5]), a + np.array([sx * 1.7, 2.8, -0.1 + lift]),
                    a + np.array([sx * 2.0 + rng.uniform(-0.3, 0.3), 4.2 + rng.uniform(-0.4, 0.5), 0.2 + lift * 0.6 - 1.0 * t])]
            lp = [_bez(ctrl, u) for u in np.linspace(0, 1, 8)]
            for j in range(7):
                r0 = 0.72 - 0.065 * j
                f.add(Cone(lp[j], lp[j + 1], max(r0, rf(0.34)), max(r0 - 0.065, rf(0.3))), k=0.2)
    fl = poll + up * 1.1 * s
    f.add(Cone(fl, fl + fwd * 1.8 + up * 0.1 + sd * 0.4, 0.65, rf(0.34)), k=0.2)
    # ---- tail flying
    tr = tail_root
    for j, (a, rise, ey, ez) in enumerate(((-2.4, 0.8, 7.0, -4.6), (-1.6, 2.4, 8.2, -1.6), (-0.8, 1.4, 7.8, -5.4),
                                            (0.0, 3.0, 8.6, 0.4), (0.8, 1.6, 7.4, -6.4), (1.6, 2.6, 8.2, -2.8),
                                            (2.4, 1.0, 6.8, -3.8))):
        ctrl = [tr, tr + np.array([a * 0.2, 2.8, 1.8]), tr + np.array([a * 0.6, 5.6, rise]), tr + np.array([a, ey, ez])]
        lp = [_bez(ctrl, u) for u in np.linspace(0, 1, 13)]
        for i in range(12):
            r0 = 1.0 - 0.06 * i
            f.add(Cone(lp[i], lp[i + 1], max(r0, rf(0.34)), max(r0 - 0.06, rf(0.3))), k=0.4)
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (R_top - 0.3)).astype(np.float32)
    m_fig = f.to_manifold()
    parts = m_fig.decompose()
    if len(parts) > 1:
        m_fig = max(parts, key=lambda q: q.volume())
    HEAD_TOP = float(m_fig.bounding_box()[5] - H)

    # ---- the teeth, on a fine grid of their own so the runes resolve
    half = np.array([0.88, 0.6, 0.62])
    tc = mc - tn * half[1]
    tf = Field(tc - 1.8, tc + 1.8, config.vox(0.05))
    tf.add(Box(tc, half, 0.18, Mm))
    face = tc + tn * half[1]
    tf.sub(Box(face, (half[0] + 0.1, 0.18, 0.055), 0.0, Mm), k=0.02)  # the bite between the rows
    w = config.fdm_pick(0.08, 0.1)
    for x0, z0, x1, z1 in ((-0.58, 0.48, -0.58, 0.14), (-0.58, 0.4, -0.36, 0.25), (-0.1, 0.48, -0.1, 0.14),
                           (0.32, 0.48, 0.32, 0.14), (0.32, 0.48, 0.56, 0.32), (-0.34, -0.15, -0.34, -0.48),
                           (0.1, -0.15, 0.1, -0.48), (-0.04, -0.23, 0.25, -0.39), (0.55, -0.15, 0.55, -0.48)):
        tf.sub(Cone(face + sd * x0 + tv * z0, face + sd * x1 + tv * z1, w), k=0.0)
    teeth = tf.to_manifold()

    # ---- ground: grass tufts and stones
    gops = []
    for x, y, rx, ry, rz in ((-15.0, -8.0, 2.4, 2.0, 1.6), (15.5, 3.0, 1.8, 1.5, 1.2), (-12.0, 14.0, 1.6, 1.4, 1.1)):
        nn = Noise3(1.5, abs(int(x * 7 + y)) + 3)
        gops.append(("add", Displace(Ellipsoid((x, y, H - 0.3), (rx, ry, rz)),
                                     lambda X, Y, Z, nn=nn: 0.45 * nn(X, Y, Z), 0.6), 0.2))
    for x, y in ((-12.5, -14.0), (13.0, -13.0), (17.0, -4.0), (-17.5, 2.0), (14.0, 14.0), (-8.0, 18.0), (6.0, -19.0), (-3.0, -19.5),
                 (-14.0, -4.5)):
        for k in range(9):  # a tuft of fine curving blades, all bent by the same wind
            a = 2 * math.pi * k / 9 + rng.uniform(-0.3, 0.3)
            d = np.array([math.cos(a), math.sin(a), 0.0])
            p = np.array([x, y, H - 0.2]) + d * (0.7 if k % 3 else 0.2)
            hh = rng.uniform(1.4, 2.6) * (1.25 if k % 3 == 0 else 1.0)
            mid = p + d * 0.2 + np.array([0, 0.15, hh * 0.65])
            tip = p + d * 0.55 + np.array([0, 0.9, hh])
            gops += [("add", Cone(p, mid, 0.4, config.fdm_pick(0.31, 0.5)), 0.12),
                     ("add", Cone(mid, tip, config.fdm_pick(0.31, 0.5), rf(0.12)), 0.03)]
    gr = field_from_ops(gops, config.vox(0.11), pad=0.8)
    gr.d = np.maximum(gr.d, (H - 0.7) - np.broadcast_to(gr.grid()[2], gr.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + gr.to_manifold() + m_fig + teeth


def measure_height(m):
    """Ear tips above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/sleipnir.py",
#  "items": [
#   {"id": "detail:sleipnir", "name": "Sleipnir", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/sleipnir.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["celestial"],
#     "environment": ["grassland", "mountain"],
#     "features": ["eight legs", "flying mane", "grey horse", "runes on teeth"],
#     "gear": ["bridle", "saddle", "saddle cloth"],
#     "origin": ["norse"],
#     "pose": ["striding at a fast walk on eight legs"],
#     "race": ["sleipnir"],
#     "role": ["steed of odin"],
#     "weapons": ["hooves"]}}
#  ]}
# ///
