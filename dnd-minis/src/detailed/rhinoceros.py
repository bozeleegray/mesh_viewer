"""Rhinoceros, Large, 50 mm base: the great armoured grazer of the savanna, short-sighted and
short-tempered, that answers a threat by charging it. It is in mid-charge at a heavy trot, its head
dropped low so the long front horn points forward at whatever it is running down, its tail up.

Built in the 25 mm frame and scaled x1.8 onto the 50 mm base (as the Allosaurus and Giant Owl are):
- Body: a deep, heavy barrel slung low between short legs, the forequarters massive under a low shoulder
  hump, the back line dipping behind the withers and rising again to a round rump.
- Hide: the rhino's plated look. Deep skin folds cut across the body behind the shoulder, in front of
  the hip and round the neck, each with a raised lip on its front edge, so the hide reads as overlapping
  plates. Over that, thick, smooth hide with a fine grain and a network of shallow creases, sagging creases low
  on the flanks, and broken, sagging wrinkles round the legs and the neck.
- Head: long and low, pitched down for the charge. A long, curved front horn rises from the nose and
  sweeps forward and up; a short second horn stands behind it. The horns are grooved lengthwise like
  matted fibre. A pointed, hooked upper lip, nostrils, a mouth line, small deep-set eyes under heavy
  brows, and two leaf-shaped, cupped ears with pointed tips, turned forward.
- Legs: short, columnar legs at a trot (left fore and right hind forward, the others pushing off), with
  heavy shoulders and thighs, thick wrinkled knees and hocks, and round three-toed feet with broad nails.
- Tail: short, carried out behind in the charge, ending in a flat, grooved tassel.
- An oxpecker rides on its shoulders.

Base (earth): a dry plain with tufts of dry grass, clods of earth thrown up behind the pushing hind
foot, a broken hunting spear trampled in its path, and stones.

SRD 5.1 stat block: Rhinoceros, HP 45.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Noise3, Sphere, frame, rot_matrix
from detailed.canine import _n
from detailed.undead import Tube, spline

SCALE = 1.8
META = {"name": "Rhinoceros", "diam": 50.0, "size": "L", "height": 22.0, "color": (128, 120, 110)}
TAGS = {"category": "monster", "race": "rhinoceros", "creature_type": "beast", "role": "beast",
        "weapons": ["gore", "horn"], "gear": [], "armor": "none",
        "features": ["horns", "skin folds", "wrinkled hide", "tail", "hooves", "oxpecker", "dry grass",
                     "broken spear", "earth clods", "stones"],
        "pose": "charging trot, head dropped low with the front horn forward, tail raised"}
HEAD_TOP = None
H_G = 0.0


def _R(w, up=(0, 0, 1)):
    """Local-to-world rotation with columns (side, up, along w)."""
    u, v, ww = frame(w, up=up)
    return np.stack([u, v, ww], 1)


# ------------------------------------------------------------------ head
def _head(f, q, fwd, rf):
    """Long, low rhino head from the occiput q along fwd (pitched down). Returns the horn tip and the
    detail points used later (eyes, horns) as a dict."""
    M = _R(fwd)                                                   # columns: side, up, forward
    side, up = M[:, 0], M[:, 1]
    P = lambda x, y, z: q + side * x + up * y + fwd * z  # noqa: E731  (x side, y up, z forward)
    f.add(Ellipsoid(P(0, 0.25, 0.7), (1.55, 1.55, 1.45), M), k=0.6)              # cranium
    f.add(Ellipsoid(P(0, 0.05, 2.5), (1.3, 1.35, 1.9), M), k=0.6)                # face
    f.add(Ellipsoid(P(0, -0.25, 4.1), (1.1, 1.1, 1.2), M), k=0.5)                # muzzle
    f.add(Ellipsoid(P(0, -1.05, 2.6), (1.12, 0.75, 2.0), M), k=0.5)              # lower jaw
    f.add(Ellipsoid(P(0, -0.85, 4.55), (0.78, 0.6, 0.7), M), k=0.35)             # lower lip
    # hooked, pointed upper lip over the lower one
    f.add(Cone(P(0, -0.35, 4.6), P(0, -0.95, 5.35), 0.62, rf(0.22)), k=0.25)
    for sx in (-1, 1):
        f.add(Ellipsoid(P(sx * 1.05, -0.55, 1.7), (0.55, 0.85, 1.1), M), k=0.6)  # cheek / jaw muscle
        f.add(Ellipsoid(P(sx * 0.95, 0.75, 1.7), (0.42, 0.32, 0.6), M), k=0.3)   # heavy brow
        f.sub(Ellipsoid(P(sx * 1.25, 0.35, 1.85), (0.28, 0.3, 0.38), M), k=0.08)  # socket
        f.add(Sphere(P(sx * 1.05, 0.33, 1.85), 0.24), k=0.03)                     # small eye, deep set
        f.sub(Ellipsoid(P(sx * 0.62, -0.05, 4.95), (0.2, 0.3, 0.26), M @ rot_matrix(0, sx * 25, 0)), k=0.05)  # nostril
        f.sub(Cone(P(sx * 0.78, -0.85, 4.6), P(sx * 1.08, -0.95, 2.6), 0.09), k=0.05)  # mouth line
        # ear: a long oval, leaf-shaped shell on a short stalk, rolled into a cup that opens forward and out;
        # thin-walled, with its pointed tip turned up
        e0 = P(sx * 0.95, 1.25, -0.1)
        e1 = P(sx * 1.45, 2.05, -0.35)
        ax = _n(e1 - e0)
        op = _n(fwd * 0.8 + side * sx * 0.5)
        op = _n(op - ax * (op @ ax))
        Re = _R(ax, up=op)                                                            # columns: x, op, ax
        f.add(Ellipsoid(e0, (0.45, 0.42, 0.45), M), k=0.3)
        f.add(Cone(e0, e1, 0.36, 0.42), k=0.2)                                        # stalk
        ec = e1 + ax * 0.55
        f.add(Ellipsoid(ec, (0.6, 0.42, 0.95), Re), k=0.15)                           # the shell
        f.add(Cone(ec + ax * 0.6, ec + ax * 1.15 - op * 0.1, 0.34, rf(0.12)), k=0.2)   # pointed tip
        f.sub(Ellipsoid(ec + op * 0.3 + ax * 0.15, (0.42, 0.3, 0.85), Re), k=0.08)     # the cup, open to the front
    # horns: the long front horn sweeps up and forward off the nose, the short rear horn behind it
    tr = config.fdm_pick(0.16, 0.26)
    fh = spline([P(0, 0.7, 4.0), P(0, 1.9, 4.25), P(0, 3.1, 4.0), P(0, 4.05, 3.4)], 5)
    nf = len(fh)
    f.add(Ellipsoid(P(0, 0.75, 3.95), (0.82, 0.45, 0.95), M), k=0.3)           # horn boss on the nose
    f.add(Tube(fh, [0.8 * (1 - i / (nf - 1)) ** 0.85 + tr * (i / (nf - 1)) for i in range(nf)]), k=0.2)
    rh = spline([P(0, 0.85, 2.25), P(0, 1.65, 2.25), P(0, 2.2, 1.95)], 4)
    nr = len(rh)
    f.add(Ellipsoid(P(0, 0.9, 2.2), (0.65, 0.35, 0.7), M), k=0.3)
    f.add(Tube(rh, [0.62 * (1 - i / (nr - 1)) ** 0.8 + tr * (i / (nr - 1)) for i in range(nr)]), k=0.15)
    return {"P": P, "M": M, "horn": fh, "rear": rh, "tip": fh[-1]}


# ------------------------------------------------------------------ legs
def _leg(f, J, r, toe_dir, rf, mus):
    """Columnar leg through joints J (top, elbow/stifle, carpus/hock, foot centre) with radii r, a muscle
    belly at the top, a round foot pad with three broad nails at the front."""
    J = [np.asarray(p, float) for p in J]
    c, rad, R = mus
    f.add(Ellipsoid(c, rad, R), k=0.9)
    f.add(Tube(J, r), k=0.45)
    f.add(Sphere(J[1], r[1] * 1.08), k=0.4)                       # elbow / stifle
    f.add(Sphere(J[2], r[2] * 1.12), k=0.35)                      # knee / hock: thick, wrinkled
    foot = J[3]
    toe_dir = _n(np.asarray(toe_dir, float))
    sd = np.array([-toe_dir[1], toe_dir[0], 0.0])
    f.add(Ellipsoid(foot + np.array([0, 0, -0.1]), (r[3] * 1.15, r[3] * 1.15, 0.6), _R(toe_dir, up=(0, 0, 1))), k=0.35)
    for a in (-0.75, 0.0, 0.75):                                   # three broad nails round the front of the foot
        d = _n(toe_dir + sd * a)
        p = foot + d * r[3] * 1.05 + np.array([0, 0, -0.32])
        f.add(Ellipsoid(p, (0.42, 0.3, 0.34), _R(d, up=(0, 0, 1)) @ np.diag([1, 1, 1])), k=0.12)


# ------------------------------------------------------------------ oxpecker
def _bird(f, c, yaw, s=1.0):
    """A small oxpecker perched on the back: plump body, round head, stout beak, tail laid down the back."""
    d = np.array([math.sin(math.radians(yaw)), -math.cos(math.radians(yaw)), 0.0]) * s
    sd = np.array([-d[1], d[0], 0.0])
    up = np.array([0, 0, s])
    R = _R(d)
    f.add(Ellipsoid(c + up * 0.25, np.array((0.38, 0.4, 0.62)) * s, R @ rot_matrix(-15, 0, 0)), k=0.12)   # body
    hc = c + d * 0.55 + up * 0.7
    f.add(Sphere(hc, 0.27 * s), k=0.2)                                                         # head
    f.add(Cone(hc + d * 0.2, hc + d * 0.62 - up * 0.06, config.fdm_pick(0.13, 0.2) * s, config.r_feature(0.06)), k=0.04)  # beak
    f.add(Ellipsoid(c - d * 0.75 + up * 0.05, (config.fdm_pick(0.22, 0.3) * s, config.fdm_pick(0.14, 0.25), 0.5 * s), R), k=0.08)  # tail
    for sx in (-1, 1):
        f.add(Ellipsoid(c + sd * sx * 0.27 + up * 0.28 - d * 0.25, np.array((0.1, 0.26, 0.62)) * s, R @ rot_matrix(-10, 0, 0)), k=0.12)  # folded wings
        f.sub(Sphere(hc + sd * sx * 0.27 + d * 0.06 + up * 0.06, 0.07 * s), k=0.02)              # eye


# ------------------------------------------------------------------ model
def build(seed=2203):
    global HEAD_TOP, H_G
    _, H, R_top = base_dims(25.0)
    R50, H50, R_top50 = base_dims(50.0)
    H_G = H
    h = config.vox(0.064)
    rf = config.r_feature
    Z = lambda z: H + z  # noqa: E731
    lim = R_top50 / SCALE
    f = Field((-lim, -lim, H - 0.5), (lim, lim, Z(12.8)), h)
    # ---------------------------------------------------------------- body: barrel, forequarters, hump, rump, neck
    f.add(Ellipsoid((0, 1.2, Z(7.2)), (3.55, 6.4, 3.35)), k=0.0)                 # barrel
    f.add(Ellipsoid((0, -3.4, Z(7.5)), (3.4, 3.2, 3.55)), k=1.2)                 # forequarters
    f.add(Ellipsoid((0, -4.2, Z(9.7)), (1.9, 2.4, 1.5), rot_matrix(-10, 0, 0)), k=1.0)  # low shoulder hump
    f.add(Ellipsoid((0, 6.0, Z(7.7)), (3.15, 3.0, 3.25)), k=1.1)                 # rump
    f.add(Ellipsoid((0, 6.8, Z(9.0)), (2.4, 2.2, 1.9)), k=1.0)                   # rise of the croup
    f.add(Ellipsoid((0, -1.0, Z(4.6)), (2.6, 3.4, 1.4)), k=1.2)                  # belly, slung low
    f.add(Ellipsoid((0, -6.6, Z(6.9)), (2.55, 2.4, 2.6), rot_matrix(30, 0, 0)), k=1.0)  # neck, dropping to the head
    f.add(Ellipsoid((0, -6.0, Z(4.9)), (1.7, 1.8, 1.4)), k=1.0)                  # dewlap under the neck
    # ---------------------------------------------------------------- head: low for the charge
    fwd = _n(np.array([0.03, -1.0, -0.62]))
    hd = _head(f, np.array([0.0, -7.9, Z(7.3)]), fwd, rf)
    # ---------------------------------------------------------------- legs at a trot
    legs = {
        "lf": ([(2.35, -3.6, Z(6.4)), (2.55, -4.5, Z(4.0)), (2.45, -5.7, Z(1.8)), (2.4, -6.0, Z(0.55))],
               [1.55, 1.2, 1.0, 1.0], (0.05, -1, 0), ((2.5, -3.6, Z(5.8)), (1.35, 1.9, 2.3), rot_matrix(-12, 0, 0))),
        "rf": ([(-2.35, -3.3, Z(6.4)), (-2.55, -2.9, Z(4.0)), (-2.45, -1.9, Z(1.85)), (-2.4, -1.5, Z(0.55))],
               [1.55, 1.2, 1.0, 1.0], (-0.05, -1, 0), ((-2.5, -3.3, Z(5.8)), (1.35, 1.9, 2.3), rot_matrix(10, 0, 0))),
        "rh": ([(-2.3, 6.0, Z(7.0)), (-2.6, 4.4, Z(4.4)), (-2.45, 6.1, Z(2.3)), (-2.4, 5.1, Z(0.55))],
               [1.7, 1.25, 1.0, 1.0], (-0.05, -1, 0), ((-2.4, 5.6, Z(6.0)), (1.45, 2.2, 2.4), rot_matrix(-20, 0, 0))),
        "lh": ([(2.3, 6.0, Z(7.0)), (2.6, 5.0, Z(4.3)), (2.45, 7.7, Z(2.4)), (2.4, 8.1, Z(0.55))],
               [1.7, 1.25, 1.0, 1.0], (0.05, -1, 0), ((2.4, 6.0, Z(6.0)), (1.45, 2.2, 2.4), rot_matrix(15, 0, 0))),
    }
    for J, r, toe, mus in legs.values():
        _leg(f, J, r, toe, rf, mus)
    # ---------------------------------------------------------------- tail: raised, curling down, flat tassel
    tq = spline([(0, 8.7, Z(9.0)), (0.1, 9.7, Z(9.6)), (0.25, 10.6, Z(9.7)), (0.4, 11.3, Z(9.2))], 5)
    nt = len(tq)
    tr0, tr1 = 0.55, config.fdm_pick(0.3, 0.42)
    f.add(Tube(tq, [tr0 + (tr1 - tr0) * i / (nt - 1) for i in range(nt)]), k=0.35)
    tt = np.asarray(tq[-1])
    td = _n(np.asarray(tq[-1]) - np.asarray(tq[-3]))
    f.add(Ellipsoid(tt + td * 0.45, (config.fdm_pick(0.22, 0.34), 0.36, 0.6), _R(td) @ rot_matrix(0, 0, 0)), k=0.12)  # tassel, in line with the tail
    if not config.FDM:
        for o in (-0.15, 0.15):
            f.sub(Cone(tt + np.array([0.3, o, -0.3]), tt + np.array([0.3, o, -1.1]), 0.06), k=0.02)
            f.sub(Cone(tt + np.array([-0.3, o, -0.3]), tt + np.array([-0.3, o, -1.1]), 0.06), k=0.02)
    # ---------------------------------------------------------------- hide: plate folds, pebbled and cracked skin, wrinkles
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.3
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    zr = Zb - H
    on_body = zr > 2.6
    tex = np.zeros_like(Xb)
    # folds: (y at the back, shift of the fold per mm of height, depth); the fold curves forward low down
    for y0, lean, dep in ((-1.6, 0.32, 0.17), (3.6, -0.3, 0.15), (-5.4, 0.15, 0.12), (-6.9, 0.2, 0.1)):
        yf = y0 + lean * (zr - 8.0) + 0.04 * (zr - 8.0) ** 2
        u = Yb - yf
        fold = dep * np.exp(-(u / 0.2) ** 2) - dep * 0.55 * np.exp(-((u + 0.38) / 0.28) ** 2)  # groove, lip in front of it
        if y0 > -5:
            fold = fold * (zr > 3.4)
        else:  # neck folds stay on the neck
            fold = fold * (Yb < -4.5) * (Yb > -8.2)
        tex += fold
    sn = Noise3(0.32, seed)
    fn = Noise3(0.16, seed + 5)
    cn = Noise3(0.5, seed + 3)
    cn2 = Noise3(0.28, seed + 7)
    # thick hide is smooth at a distance: a faint fine grain, a network of shallow creases (the zero sets of
    # two noises, the finer one fainter), and no large lumps
    pebble = 0.012 * fn(Xb, Yb, Zb) + 0.008 * sn(Xb, Yb, Zb)
    crack = (0.03 * np.exp(-(cn(Xb, Yb, Zb) / 0.07) ** 2)
             + 0.018 * np.exp(-(cn2(Xb, Yb, Zb) / 0.06) ** 2))
    # sagging skin: long, shallow, roughly horizontal creases low on the flanks and belly, where the hide hangs
    sag = 0.03 * np.clip(np.sin(zr * 5.0 + 1.5 * sn(Xb * 0.5, Yb * 0.5, Zb)), 0, 1) ** 3 * ((zr > 3.4) & (zr < 6.0))
    tex += np.where(on_body, pebble + crack + sag, pebble)
    # ring wrinkles round the legs (below the body) and the neck
    legs_band = zr < 4.0
    wr = np.clip(np.sin(Zb * 7.0 + 2.0 * sn(Xb, Yb, Zb) + 0.35 * Xb), 0, 1) ** 3
    tex += np.where(legs_band, 0.035 * wr * np.clip(0.6 + cn(Xb * 1.7, Yb * 1.7, Zb), 0, 1) + crack * 0.6, 0.0)
    neck_band = (Yb < -5.0) & (Yb > -8.0) & (zr > 4.0)
    tex += np.where(neck_band, 0.04 * np.clip(np.sin(Yb * 8.0 + Zb * 2.0), 0, 1) ** 2, 0.0)
    # lengthwise fibrous grooves on the horns
    for Q in (hd["horn"], hd["rear"]):
        Q = np.asarray(Q)
        dmin = np.full(Xb.shape, 9.0)
        for i in range(len(Q) - 1):
            a, b = Q[i], Q[i + 1]
            ab = b - a
            t = np.clip(((Xb - a[0]) * ab[0] + (Yb - a[1]) * ab[1] + (Zb - a[2]) * ab[2]) / (ab @ ab), 0, 1)
            dmin = np.minimum(dmin, np.sqrt((Xb - a[0] - t * ab[0]) ** 2 + (Yb - a[1] - t * ab[1]) ** 2 + (Zb - a[2] - t * ab[2]) ** 2))
        on_horn = dmin < 0.9
        tex = np.where(on_horn, 0.25 * pebble + (0.0 if config.FDM else 0.03) * np.cos(Xb * 16.0), tex)
    f.d[band] = (f.d[band] + tex).astype(np.float32)
    # ---------------------------------------------------------------- oxpecker on the shoulders (after the hide)
    _bird(f, np.array([0.6, -3.3, Z(10.75)]), -25, s=1.45)
    # ---------------------------------------------------------------- clip, mesh, scale onto the 50 mm base
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.5) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (lim - 0.2)).astype(np.float32)
    f.d = np.nan_to_num(f.d, nan=1.0).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    top = f.surface_point(np.array([0.0, -4.2, Z(9.0)]), (0, 0, 1))
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    m = m.translate((0, 0, -H)).scale((SCALE, SCALE, SCALE)).translate((0, 0, H50))
    tip_z = float(hd["tip"][2])
    HEAD_TOP = float((max(tip_z, top[2] if top is not None else Z(11.0)) - H) * SCALE)
    # ---------------------------------------------------------------- ground: dry grass, clods, broken spear, stones
    rng = np.random.default_rng(seed)
    gops = []
    bl = config.fdm_pick(0.19, 0.32)
    tipr = max(config.min_feature() / 2.0 / SCALE, 0.08)                           # true-scale minimum at the tip
    for (cx, cy, n) in ((-8.6, -6.4, 11), (9.2, 1.0, 10), (-9.6, 4.6, 9), (6.6, -9.4, 9), (-3.6, 11.4, 8)):
        c = np.array([cx, cy, H + 0.1])
        gops.append(("add", Ellipsoid(c, (0.65, 0.65, 0.25)), 0.15))            # tuft root
        for j in range(int(n * 1.5)):
            a = 2 * math.pi * j / int(n * 1.5) + rng.uniform(-0.3, 0.3)
            ln = rng.uniform(2.0, 3.4)
            lean = rng.uniform(0.35, 0.75)
            d = np.array([math.cos(a) * lean, math.sin(a) * lean, 1.0])
            p0 = c + np.array([math.cos(a) * 0.3, math.sin(a) * 0.3, 0.1])
            p1 = p0 + _n(d) * ln * 0.55
            p2 = p1 + _n(d + np.array([math.cos(a), math.sin(a), -0.4]) * 0.6) * ln * 0.45
            gops.append(("add", Tube([p0, p1, p2], [bl + 0.04, max(bl * 0.85, tipr), tipr]), 0.03))  # dry grass blade, drooping to a fine tip
    for _ in range(10):                                                          # clods behind the pushing hind foot
        a, r = rng.uniform(-0.8, 0.8), rng.uniform(1.4, 3.6)
        cx, cy = 2.4 + r * math.sin(a), 8.3 + r * math.cos(a) * 0.8
        if math.hypot(cx, cy) > lim - 1.0:
            continue
        rad = (rng.uniform(0.35, 0.65), rng.uniform(0.35, 0.65), rng.uniform(0.25, 0.4))
        gops.append(("add", Ellipsoid((cx, cy, H + 0.12), rad, rot_matrix(0, 0, rng.uniform(0, 180))), 0.12))
    # broken hunting spear trampled in its path: a snapped shaft with a leaf blade, and the splintered butt
    s0, s1 = np.array([-5.6, -10.6, H + 0.3]), np.array([-0.6, -9.2, H + 0.3])
    sr = config.fdm_pick(0.24, 0.32)
    gops.append(("add", Cone(s0, s1, sr, sr), 0.06))
    sd = _n(s0 - s1)
    nrm = np.array([-sd[1], sd[0], 0.0])
    bt = s0 + sd * 1.7
    gops.append(("add", Ellipsoid(s0 + sd * 0.8 + np.array([0, 0, 0.05]), (config.fdm_pick(0.16, 0.26), 1.05, 0.5),
                                  np.stack([np.array([0, 0, 1.0]), sd, nrm], 1)), 0.04))  # leaf blade, lying flat
    gops.append(("add", Cone(s0 + sd * 0.1, s0 - sd * 0.2, sr + 0.08, sr + 0.08), 0.04))  # binding at the socket
    for j in range(3):                                                           # splinters at the break
        dj = _n(-sd + nrm * (j - 1) * 0.35)
        gops.append(("add", Cone(s1, s1 + dj * 0.55 + np.array([0, 0, 0.05]), sr * 0.7, rf(0.07)), 0.03))
    b0, b1 = np.array([3.4, -11.4, H + 0.3]), np.array([5.6, -10.4, H + 0.3])
    gops.append(("add", Cone(b0, b1, sr, sr), 0.06))
    for (x, y, r) in ((10.6, -4.2, 0.7), (-11.2, -1.4, 0.6), (5.2, 10.6, 0.55), (-6.8, 9.6, 0.5), (11.0, 5.6, 0.45)):
        gops.append(("add", Ellipsoid((x, y, H + 0.2), (r, r * 0.8, r * 0.6), rot_matrix(0, 0, x * 17)), 0.2))
    gf = Field((-lim, -lim, H - 0.5), (lim, lim, H + 3.2), h)
    gf.apply_ops(gops)
    gX, gY, gZ = gf.grid()
    gf.d = np.maximum(gf.d, (H - 0.45) - np.broadcast_to(gZ, gf.d.shape)).astype(np.float32)
    gf.d = np.maximum(gf.d, np.sqrt(np.broadcast_to(gX, gf.d.shape) ** 2 + np.broadcast_to(gY, gf.d.shape) ** 2) - (lim - 0.3)).astype(np.float32)
    gf.d[gf.d == 0] = 1e-4
    ground = gf.to_manifold().translate((0, 0, -H)).scale((SCALE, SCALE, SCALE)).translate((0, 0, H50))
    base, _ = textured_base(50.0, "earth", seed=seed)
    return base + m + ground


def measure_height(m):
    """Top of the shoulder hump or the horn tip above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/rhinoceros.py",
#  "items": [
#   {"id": "detail:rhinoceros", "name": "Rhinoceros", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/rhinoceros.jpg", "hp": 45, "armor_class": 11, "challenge": 2.0, "stat_block": "Rhinoceros (SRD 5.1)", "engraved": "HP 45",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["bludgeoning"],
#     "environment": ["grassland"],
#     "features": ["broken spear", "dry grass", "earth clods", "hooves", "horns", "oxpecker", "skin folds", "stones", "tail", "wrinkled hide"],
#     "pose": ["charging trot, head dropped low with the front horn forward, tail raised"],
#     "race": ["rhinoceros"],
#     "role": ["beast"],
#     "weapons": ["gore", "horn"]}}
#  ]}
# ///
