"""Pteranodon, Medium, 25 mm base: the great toothless, crested flying reptile of the sea cliffs, which
skims the waves for fish. It has just landed on a wave-worn rock above the tide line with a fish in its
beak. It stands on all fours as pterosaurs walk: its wings are folded and it leans on the knuckles of its
hands, with the long wing fingers folded back up along its arms and the wing membranes draped like a
cloak over its flanks. Its neck is raised and its head is turned toward the viewer, the long crest swept
back behind the skull.

- Body: a short, deep, fuzzy trunk (pycnofibre texture) pitched nose-up from the hips to the shoulders,
  with a keeled breastbone, a stub of a tail and a long, raised S-neck.
- Head: a laterally flattened skull with a long, straight, toothless beak (upper and lower jaw parted a
  little around the fish), a sunken eye under a brow, a skin-covered nasal opening and a tall,
  blade-like crest swept back and up from the back of the skull.
- Wings, folded: a short humerus, a long forearm and a long wing metacarpal to the knuckle on the
  ground; three small clawed fingers point forward from each hand. The wing finger (four phalanges in
  one sweep) folds back up the outside of the arm past the elbow; the membrane between the finger, the
  arm, the flank and the ankle hangs as a scalloped cloak. A small propatagium runs from the shoulder to
  the wrist in front of each arm.
- Legs: short, sprawling hind legs with plantigrade feet and four clawed toes.
- Fish: a mackerel-like fish held across the beak, its body bent and its tail fin hanging.

Base (rocky): a low, wave-worn rock behind its right side, two ribbed scallop shells, a
strand of kelp and some pebbles.

SRD 5.1 stat block: Pteranodon, HP 13.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Noise3, Sphere, frame, rot_matrix
from detailed.canine import _n
from detailed.membrane import bezier, membrane_ops, polyline
from detailed.undead import Tube, spline

META = {"name": "Pteranodon", "diam": 25.0, "size": "M", "height": 15.6, "color": (150, 132, 112)}
TAGS = {"category": "monster", "race": "pteranodon", "creature_type": "beast", "role": "beast",
        "weapons": ["bite"], "gear": [], "armor": "none",
        "features": ["pterosaur", "dinosaur", "crest", "toothless beak", "folded wings", "wing membranes",
                     "fish", "rock", "scallop shells", "kelp", "pebbles"],
        "pose": "landed on all fours with wings folded, neck raised, head turned, a fish in its beak"}
HEAD_TOP = None


def _R(w, up=(0, 0, 1)):
    """Local-to-world rotation with columns (side, up, along w)."""
    u, v, ww = frame(w, up=up)
    return np.stack([u, v, ww], 1)


def _sweep(f, pts, rw, rh, k=0.3, over=1.35, up=(0, 0, 1)):
    """One long ellipsoid per sample along pts (neighbours overlap), width rw and depth rh per sample."""
    for i in range(len(pts)):
        a = pts[max(i - 1, 0)]
        b = pts[min(i + 1, len(pts) - 1)]
        t = b - a
        step = float(np.linalg.norm(t)) / (2 if 0 < i < len(pts) - 1 else 1)
        L = max(step * over, min(rw[i], rh[i]) * 0.9)
        f.add(Ellipsoid(pts[i], (rw[i], rh[i], L), _R(t, up=up)), k=k)


def _leg(f, sx, Z, rf):
    """Short sprawling hind leg: thigh, shin, plantigrade foot with four clawed toes."""
    hip = np.array([sx * 1.0, 3.1, Z(5.0)])
    knee = np.array([sx * 2.15, 2.3, Z(3.0)])
    ank = np.array([sx * 1.95, 3.7, Z(0.95)])
    ball = np.array([sx * 2.05, 2.35, Z(0.35)])
    th = knee - hip
    f.add(Ellipsoid(hip + th * 0.45, (0.95, 1.05, float(np.linalg.norm(th)) * 0.62), _R(th)), k=0.45)
    f.add(Sphere(knee, 0.58), k=0.25)
    sh = ank - knee
    f.add(Ellipsoid(knee + sh * 0.35, (0.62, 0.66, float(np.linalg.norm(sh)) * 0.45), _R(sh)), k=0.3)
    f.add(Tube([knee, ank], [0.52, 0.38]), k=0.2)
    f.add(Sphere(ank, 0.42), k=0.15)
    f.add(Tube([ank, 0.5 * (ank + ball) + np.array([0, 0, -0.1]), ball], [0.38, 0.34, 0.36]), k=0.15)  # sole
    for o in (-0.45, -0.15, 0.15, 0.45):
        d = _n(np.array([sx * o * 0.8, -1.0, 0.0]))
        p1 = ball + d * 0.55 + np.array([0, 0, -0.05])
        p2 = ball + d * 1.0 + np.array([0, 0, -0.1])
        f.add(Tube([ball, p1, p2], [0.3, max(0.26, rf(0.26) + 0.02), max(0.22, rf(0.22))]), k=0.08)
        c = p2 + d * 0.28 + np.array([0, 0, -0.12])
        f.add(Cone(p2, c, 0.13, rf(0.07)), k=0.03)                                          # toe claw
    return ank


def _wing(f, sx, Z, rf, ank, t_mem):
    """Folded wing: humerus, forearm, metacarpal to the knuckle on the ground, three small fingers, the
    folded wing finger up the outside of the arm, the brachiopatagium as a cloak and a propatagium."""
    S = np.array([sx * 1.2, -0.9, Z(7.15)])
    E = np.array([sx * 3.05, 0.45, Z(5.85)])
    W = np.array([sx * 3.35, -2.05, Z(2.85)])
    K = np.array([sx * 3.55, -3.35, Z(0.75)])
    f.add(Tube([S, 0.5 * (S + E) + np.array([0, 0, 0.15]), E], [0.78, 0.62, 0.56]), k=0.35)      # humerus
    f.add(Ellipsoid(0.5 * (S + E) + np.array([0, -0.15, 0.2]), (0.62, 0.55, 1.1), _R(E - S)), k=0.3)  # deltopectoral crest
    f.add(Sphere(E, 0.56), k=0.2)
    f.add(Tube([E, 0.5 * (E + W), W], [0.54, 0.44, 0.42]), k=0.15)                            # forearm
    f.add(Sphere(W, 0.48), k=0.15)
    f.add(Tube([W, K], [0.44, 0.36]), k=0.12)                                                  # wing metacarpal
    f.add(Sphere(K + np.array([sx * 0.08, 0, 0.1]), 0.52), k=0.15)                            # knuckle
    for j, o in enumerate((-0.35, 0.0, 0.35)):                                                # three small fingers
        d = _n(np.array([sx * (0.35 + o), -1.0, -0.55]))
        b = W + (K - W) * 0.82 + np.array([-sx * 0.1, -0.2, 0])
        p1 = b + d * 0.55
        p2 = p1 + _n(d + np.array([0, 0, -0.6])) * 0.45
        p2[2] = max(p2[2], Z(0.22))
        fr_ = config.fdm_pick(0.33, 0.52)
        f.add(Tube([b, p1, p2], [fr_ + 0.03, fr_, fr_]), k=0.05)
        f.add(Cone(p2, p2 + _n(d + np.array([0, 0, -1.2])) * 0.32, fr_ * 0.9, rf(0.07)), k=0.03)  # hooked claw
    # wing finger folded back up the outside of the arm, from the knuckle to the tip behind the hip
    fk = [K + np.array([sx * 0.25, 0.05, 0.25]), np.array([sx * 4.1, -1.7, Z(3.0)]),
          np.array([sx * 4.05, 0.9, Z(5.1)]), np.array([sx * 3.55, 3.8, Z(5.9)]),
          np.array([sx * 2.7, 6.6, Z(5.3)])]
    fp = spline(fk, 5)
    n = len(fp)
    rs = [max(0.44 - 0.24 * i / (n - 1), config.fdm_pick(0.15, 0.5)) for i in range(n)]
    f.add(Tube(fp, rs), k=0.1)
    for q in fk[1:4]:                                                                         # phalanx joints
        f.add(Sphere(q, rs[0] * 0.9), k=0.12)
    # brachiopatagium: from the folded finger to the arm, flank and ankle, free edge scalloped
    flank = np.array([sx * 1.55, 2.2, Z(5.3)])
    A = polyline([K, W, E, flank, ank + np.array([0, 0, 0.35])])
    B = polyline(fp)
    for op in membrane_ops(A, B, t_mem, nu=12, nv=4, scallop=0.12, sag=0.45, hint=(sx, 0, 0), k=0.06):
        f.apply(op[1], op[0], op[2])
    # propatagium: a small lens of membrane in front of the arm, from the shoulder to the wrist
    A2 = bezier(S, 0.5 * (S + W) + np.array([sx * 0.25, 0.1, 0]), W)
    B2 = bezier(S, 0.5 * (S + W) + np.array([sx * 0.4, -1.3, 0.4]), W)
    for op in membrane_ops(A2, B2, t_mem, nu=8, nv=2, closed=True, hint=(0, -1, 0), k=0.06):
        f.apply(op[1], op[0], op[2])
    return S


def _head(f, q, fwd, rf):
    """Skull, beak, crest and the fish; returns (head top z, ops for the fish)."""
    M = _R(fwd)
    side, up = M[:, 0], M[:, 1]
    P = lambda x, y, z: q + side * x + up * y + fwd * z  # noqa: E731  (x side, y up, z forward)
    # cranium and brow
    f.add(Ellipsoid(P(0, 0.1, 0.55), (0.82, 0.95, 1.3), M), k=0.35)
    f.add(Ellipsoid(P(0, 0.45, 1.6), (0.6, 0.55, 1.0), M), k=0.35)
    # upper jaw: a long, laterally flattened beak drooping slightly to a sharp tip
    zz = np.linspace(1.0, 7.8, 17)
    ym = -0.45 - 0.04 * zz                                                  # mouth line
    rh_u = np.interp(zz, [1.0, 3.0, 6.4, 7.8], [0.7, 0.56, 0.28, config.fdm_pick(0.1, 0.5)])
    rw_u = np.interp(zz, [1.0, 3.0, 6.4, 7.8], [0.68, 0.5, 0.26, config.fdm_pick(0.1, 0.5)])
    rh_u, rw_u = np.maximum(rh_u, config.fdm_pick(0.0, 0.55)), np.maximum(rw_u, config.fdm_pick(0.0, 0.55))
    pts = [P(0, ym[i] + rh_u[i] * 0.95, zz[i]) for i in range(len(zz))]
    _sweep(f, pts, rw_u, rh_u, k=0.25, up=tuple(up))
    # lower jaw, parted ~7 degrees about the hinge
    Mj = M @ rot_matrix(5.0, 0, 0)
    jside, jup, jfwd = Mj[:, 0], Mj[:, 1], Mj[:, 2]
    hinge = P(0, -0.55, 0.35)
    J = lambda x, y, z: hinge + jside * x + jup * y + jfwd * z  # noqa: E731
    zl = np.linspace(0.4, 7.2, 15)
    rh_l = np.interp(zl, [0.4, 2.5, 5.9, 7.2], [0.5, 0.38, 0.22, config.fdm_pick(0.1, 0.5)])
    rw_l = np.interp(zl, [0.4, 2.5, 5.9, 7.2], [0.62, 0.46, 0.22, config.fdm_pick(0.1, 0.5)])
    rh_l, rw_l = np.maximum(rh_l, config.fdm_pick(0.0, 0.55)), np.maximum(rw_l, config.fdm_pick(0.0, 0.55))
    _sweep(f, [J(0, -0.04 * zl[i] - rh_l[i] * 0.9, zl[i]) for i in range(len(zl))], rw_l, rh_l, k=0.25,
           up=tuple(jup))
    f.add(Ellipsoid(J(0, -0.75, 0.6), (0.55, 0.5, 0.9), Mj), k=0.35)                    # throat pouch
    # mouth corner and gape line
    for sx in (-1, 1):
        f.sub(Tube([P(sx * 0.62, -0.5, 0.9), P(sx * 0.5, -0.58, 3.5), P(sx * 0.3, -0.75, 6.5)],
                   [0.07, 0.06, 0.05]), k=0.03)
    # eye, brow and the skin-covered nasoantorbital opening
    for sx in (-1, 1):
        f.add(Ellipsoid(P(sx * 0.55, 0.65, 1.0), (0.3, 0.2, 0.5), M), k=0.15)            # brow
        f.sub(Sphere(P(sx * 0.86, 0.32, 0.95), 0.3), k=0.06)                              # orbit
        f.add(Sphere(P(sx * 0.62, 0.32, 0.95), 0.28), k=0.02)                             # eye
        if not config.FDM:
            f.sub(Ellipsoid(P(sx * 0.7, 0.0, 2.6), (0.16, 0.26, 0.85), M), k=0.15)        # nasoantorbital
    # crest: a tall blade swept back and up from the back of the skull
    ck = [P(0, 0.75, 0.6), P(0, 1.05, -0.8), P(0, 1.35, -2.4), P(0, 1.65, -3.9), P(0, 1.85, -4.9)]
    cp = spline(ck, 4)
    s = np.linspace(0, 1, len(cp))
    crh = np.interp(s, [0, 0.25, 0.7, 1.0], [0.8, 0.95, 0.62, config.fdm_pick(0.22, 0.5)])
    crw = np.full(len(cp), config.fdm_pick(0.32, 0.56))
    crw[:3] = [0.6, 0.48, 0.38]
    _sweep(f, cp, crw, crh, k=0.2, up=tuple(up))
    for t in (0.35, 0.55, 0.75):                                                          # crest growth lines
        c = cp[int(t * (len(cp) - 1))]
        for sx in (-1, 1):
            f.sub(Ellipsoid(c + side * sx * crw[0] * 0.9, (0.08, 0.55, 0.05), _R(fwd + up * 0.6)), k=0.02)
    # fish held across the beak, body bent, ends drooping
    fc = P(0, -0.65, 5.2)
    fpts = [fc + side * x + up * (-0.12 * x * x) + fwd * (0.06 * x) for x in np.linspace(-3.1, 2.7, 11)]
    fr = np.interp(np.linspace(0, 1, 11), [0, 0.15, 0.45, 0.8, 1.0], [0.16, 0.5, 0.8, 0.66, 0.38])
    fw = np.maximum(fr * 0.55, config.fdm_pick(0.34, 0.55))
    _sweep(f, fpts, fw, np.maximum(fr, config.fdm_pick(0.34, 0.55)), k=0.15, up=tuple(fwd))
    tail0 = fpts[0]
    tdir = _n(fpts[0] - fpts[1])
    tm = config.fdm_pick(0.66, 1.15)
    for o in (-1, 1):                                                                     # forked tail fin
        tip = tail0 + tdir * 1.1 + fwd * (o * 0.9) - up * 0.35
        f.add(Tube([tail0, 0.5 * (tail0 + tip), tip], [tm / 2 + 0.05, tm / 2, tm / 2]), k=0.05)
    hd = fpts[-1]
    f.add(Sphere(hd + side * 0.05, 0.42), k=0.15)                                         # fish head
    f.add(Sphere(hd + side * 0.02 + fwd * 0.25 + up * 0.08, 0.1), k=0.01)                 # fish eye
    f.add(Tube([fpts[5] + fwd * 0.5, fpts[4] + fwd * 0.85, fpts[3] + fwd * 0.55],
               [tm / 2, tm / 2, tm / 2]), k=0.06)                                          # dorsal fin
    return float(max(P(0, 1.2, 1.4)[2], cp[-1][2] + crh[-1]))


def build(seed=2203):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.06, 0.063))
    rf = config.r_feature
    Z = lambda z: H + z  # noqa: E731
    lim = R_top
    f = Field((-lim, -lim, H - 0.6), (lim, lim, Z(17.5)), h)
    # ---------------------------------------------------------------- trunk and tail stub
    tk = [np.array(p, float) for p in ((0, -1.1, 7.6), (0, 0.4, 6.95), (0, 2.0, 6.0), (0, 3.2, 5.2),
                                       (0, 4.3, 4.7), (0, 5.2, 4.35))]
    tk = [p + np.array([0, 0, H]) for p in tk]
    tp = spline(tk, 4)
    s = np.linspace(0, 1, len(tp))
    tw = np.interp(s, [0, 0.2, 0.5, 0.68, 0.85, 1.0], [1.4, 1.75, 1.6, 1.2, 0.6, config.fdm_pick(0.28, 0.5)])
    th = np.interp(s, [0, 0.2, 0.5, 0.68, 0.85, 1.0], [1.45, 1.85, 1.6, 1.2, 0.55, config.fdm_pick(0.25, 0.5)])
    _sweep(f, tp, tw, th, k=0.35)
    f.add(Ellipsoid(np.array([0, -0.6, Z(6.2)]), (1.1, 1.3, 1.5), rot_matrix(-30, 0, 0)), k=0.5)   # keeled sternum
    # ---------------------------------------------------------------- neck: long S-curve raised to the head
    yaw, pitch = 20.0, -8.0
    fwd = rot_matrix(0, 0, yaw) @ _n(np.array([0, -math.cos(math.radians(-pitch)), math.sin(math.radians(pitch))]))
    q = np.array([0.35, -3.1, Z(12.9)])                                       # back of the skull
    nk = [np.array([0, -1.0, Z(7.6)]), np.array([0, -1.7, Z(9.2)]), np.array([0.05, -1.95, Z(10.9)]),
          np.array([0.2, -2.5, Z(12.2)]), q + fwd * 0.4]
    npts = spline(nk, 5)
    sn = np.linspace(0, 1, len(npts))
    _sweep(f, npts, np.interp(sn, [0, 0.4, 1], [1.2, 0.85, 0.72]), np.interp(sn, [0, 0.4, 1], [1.25, 0.92, 0.8]),
           k=0.35)
    # ---------------------------------------------------------------- legs (fuzzy, before the texture pass)
    ankles = {sx: _leg(f, sx, Z, rf) for sx in (-1, 1)}
    # ---------------------------------------------------------------- pycnofibre fuzz on trunk, neck and thighs
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.25
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    n1 = Noise3(0.16, seed)
    n2 = Noise3(0.55, seed + 1)
    fuzz = 0.045 * n1(Xb * 1.0, Yb * 0.45, Zb * 0.45) + 0.03 * n2(Xb, Yb, Zb)
    keep = (Zb > Z(2.2)).astype(np.float32)                                  # leave the feet smooth
    f.d[band] = (f.d[band] + fuzz * keep).astype(np.float32)
    # ---------------------------------------------------------------- wings, head, fish
    t_mem = config.fdm_pick(0.62, 1.1)
    for sx in (-1, 1):
        _wing(f, sx, Z, rf, ankles[sx], t_mem)
    head_top = _head(f, q, fwd, rf)
    HEAD_TOP = float(head_top - H)
    # ---------------------------------------------------------------- clip and mesh the animal
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.5) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2)
                     - (lim - 0.2)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda p: p.volume())
    # ---------------------------------------------------------------- ground: rock, shells, kelp, pebbles
    gops = []
    rn = Noise3(0.9, seed + 3)
    rock = Displace(Ellipsoid(np.array([-6.6, 4.6, H - 0.2]), (3.4, 2.7, 2.2), rot_matrix(0, 0, 25)),
                    lambda X, Y, Z: 0.25 * rn(X, Y, Z), 0.25)
    gops.append(("add", rock, 0.3))
    gops.append(("add", Displace(Ellipsoid(np.array([-4.2, 7.3, H - 0.1]), (1.6, 1.3, 1.2)),
                                 lambda X, Y, Z: 0.2 * rn(X + 3, Y, Z), 0.2), 0.3))
    for (cx, cy, yaw_s, r0) in ((5.6, -6.8, 30.0, 1.45), (-6.2, -5.2, -70.0, 1.2)):       # scallop shells
        c = np.array([cx, cy, H + 0.15])
        Rz = rot_matrix(0, 0, yaw_s)
        gops.append(("add", Ellipsoid(c + Rz @ np.array([0, 0, 0.05]), (r0, r0 * 0.92, config.fdm_pick(0.42, 0.6)), Rz), 0.15))
        for j in range(9):                                                                   # radial ribs
            a = math.radians(-70 + 140 * j / 8)
            d = Rz @ np.array([math.sin(a), -math.cos(a), 0.0])
            hinge = c + Rz @ np.array([0, r0 * 0.75, 0.25])
            gops.append(("add", Tube([hinge, hinge + d * r0 * 0.95 + np.array([0, 0, 0.12]),
                                      hinge + d * r0 * 1.62 + np.array([0, 0, -0.08])],
                                     [config.fdm_pick(0.17, 0.42)] * 3), 0.05))
        for o in (-1, 1):                                                                    # hinge ears
            gops.append(("add", Ellipsoid(c + Rz @ np.array([o * 0.45, r0 * 0.85, 0.15]), (0.4, 0.25, 0.14), Rz),
                         0.08))
    kelp = spline([np.array(p, float) for p in ((3.8, 7.9, H + 0.2), (5.6, 6.2, H + 0.3), (7.8, 6.4, H + 0.22),
                                                 (9.3, 4.4, H + 0.25))], 6)
    kr = config.fdm_pick(0.22, 0.5)
    gops.append(("add", Tube(kelp, [kr] * len(kelp)), 0.05))
    for i in range(2, len(kelp) - 1, 3):                                                     # kelp blades
        d = _n(kelp[i + 1] - kelp[i - 1])
        sd = np.array([-d[1], d[0], 0.0])
        for o in (-1, 1):
            c = kelp[i] + sd * o * 0.65
            gops.append(("add", Ellipsoid(c, (0.6, 0.36, config.fdm_pick(0.32, 0.55)),
                                          _R(np.array([0, 0, 1.0]), up=tuple(sd))), 0.05))
        gops.append(("add", Sphere(kelp[i] + sd * 0.2 + np.array([0, 0, 0.08]), 0.28), 0.05))  # float bladder
    for (x, y, r) in ((8.2, -2.2, 0.55), (-9.2, 0.4, 0.5), (1.8, -9.6, 0.45), (8.9, 1.2, 0.4), (-2.2, 9.8, 0.42)):
        gops.append(("add", Ellipsoid((x, y, H + 0.15), (r, r * 0.8, r * 0.55), rot_matrix(0, 0, x * 23)), 0.15))
    gf = Field((-lim, -lim, H - 0.5), (lim, lim, H + 2.3), config.vox(0.06))
    gf.apply_ops(gops)
    gX, gY, gZ = gf.grid()
    gf.d = np.maximum(gf.d, (H - 0.45) - np.broadcast_to(gZ, gf.d.shape)).astype(np.float32)
    gf.d = np.maximum(gf.d, np.sqrt(np.broadcast_to(gX, gf.d.shape) ** 2 + np.broadcast_to(gY, gf.d.shape) ** 2)
                      - (lim - 0.3)).astype(np.float32)
    gf.d[gf.d == 0] = 1e-4
    ground = gf.to_manifold()
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + m + ground


def measure_height(m):
    """Top of the crest above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/pteranodon.py",
#  "items": [
#   {"id": "detail:pteranodon", "name": "Pteranodon", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 15.6, "preview": "dnd-minis/previews/detail/pteranodon.jpg", "hp": 13, "armor_class": 13, "challenge": 0.25, "stat_block": "Pteranodon (SRD 5.2)", "engraved": "HP 13",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["coast"],
#     "features": ["crest", "dinosaur", "fish", "folded wings", "kelp", "pebbles", "pterosaur", "rock", "scallop shells", "toothless beak", "wing membranes"],
#     "pose": ["landed on all fours with wings folded, neck raised, head turned, a fish in its beak"],
#     "race": ["pteranodon"],
#     "role": ["beast"],
#     "weapons": ["bite"]}}
#  ]}
# ///
