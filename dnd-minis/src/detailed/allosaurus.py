"""Allosaurus, Large, 50 mm base: the great hunting theropod of the lost-world plains, a fast,
heavy-skulled predator that pounces on its prey. It strides forward in mid-charge, its body level and
balanced over the hips, its head low and thrust forward with the jaws gaping in a roar. Its tail is held
high behind it and swings to its left so the whole animal fits the base.

Built in the 25 mm frame and scaled x1.85 onto the 50 mm base (as the Giant Owl and Axe Beak are):
- Body: a laterally compressed theropod swept along an S-curved spine from the snout to the tail tip,
  each section a long ellipsoid, deeper than wide, so the chest is a deep keel and the tail a tall blade
  that tapers to a point. A row of low dorsal scutes runs from the neck down the tail.
- Head: a long, narrow box skull with a nasal ridge running back to a triangular lacrimal horn over each
  eye, a shallow antorbital recess, a deep-set eye under a brow, and a lower jaw dropped open about 32
  degrees. Recurved teeth line both jaws; a tongue lies in the floor of the mouth; a throat fold and
  jowl muscle tie the jaw into the neck.
- Arms: short, strong arms held forward under the chest, each with three fingers ending in long hooked
  claws, the thumb claw biggest.
- Legs: a long stride. The left leg reaches forward and plants; the right leg pushes off behind with the
  heel raised. Each leg has a heavy thigh (tied into the tail by the caudofemoral muscle), a muscled
  shin, a long metatarsus, three forward toes with scutes and claws, and a dewclaw.
- Skin: pebbly scales over the whole animal, larger beaded scales on the flanks, and soft cross-banding
  on the back and tail.

Base (earth): a dry plain with a broken rib cage and a long bone from an old kill, two low cycad-fern
fronds, and stones.

SRD 5.1 stat block: Allosaurus, HP 51.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Noise3, Sphere, frame, rot_matrix
from detailed.canine import _n
from detailed.undead import Tube, spline

SCALE = 1.85
META = {"name": "Allosaurus", "diam": 50.0, "size": "L", "height": 20.4, "color": (122, 112, 86)}
TAGS = {"category": "monster", "race": "allosaurus", "creature_type": "beast", "role": "beast",
        "weapons": ["bite", "claws"], "gear": [], "armor": "none",
        "features": ["dinosaur", "theropod", "open jaws", "teeth", "lacrimal horns", "scales", "dorsal scutes",
                     "clawed arms", "bones", "rib cage", "cycad ferns", "stones"],
        "pose": "striding charge, head low with jaws gaping, tail raised and swung to one side"}
HEAD_TOP = None


def _R(w, up=(0, 0, 1)):
    """Local-to-world rotation with columns (side, up, along w)."""
    u, v, ww = frame(w, up=up)
    return np.stack([u, v, ww], 1)


def _sweep(f, pts, rw, rh, k=0.35, over=1.35):
    """Body sweep: one long ellipsoid per sample (half length `over` x the spacing, so neighbours overlap
    deeply and the surface shows no rings), width rw and depth rh per sample."""
    for i in range(len(pts)):
        a = pts[max(i - 1, 0)]
        b = pts[min(i + 1, len(pts) - 1)]
        t = b - a
        step = float(np.linalg.norm(t)) / (2 if 0 < i < len(pts) - 1 else 1)
        L = max(step * over, min(rw[i], rh[i]) * 0.9)
        f.add(Ellipsoid(pts[i], (rw[i], rh[i], L), _R(t)), k=k)


def _leg(f, sx, hip, knee, ank, ball, toe_dir, rf):
    """Theropod leg: heavy thigh, muscled shin, long metatarsus, three toes with claws and a dewclaw."""
    hip, knee, ank, ball = (np.asarray(p, float) for p in (hip, knee, ank, ball))
    th = knee - hip
    f.add(Ellipsoid(hip + th * 0.45 + np.array([sx * 0.15, 0.25, 0]), (1.5, 1.95, float(np.linalg.norm(th)) * 0.62),
                    _R(th, up=(0, -1, 0))), k=0.6)                                    # thigh
    f.add(Ellipsoid(hip + th * 0.3 + np.array([0, 1.4, 0.2]), (0.95, 1.2, 1.9), _R(np.array([0, 1.0, 0.25]))), k=0.7)  # caudofemoralis
    f.add(Sphere(knee, 0.88), k=0.35)
    sh = ank - knee
    f.add(Ellipsoid(knee + sh * 0.35 + np.array([0, 0.25, 0]), (0.88, 1.05, float(np.linalg.norm(sh)) * 0.45),
                    _R(sh, up=(0, 1, 0))), k=0.4)                                     # calf muscle
    f.add(Tube([knee, knee + sh * 0.5, ank], [0.8, 0.6, 0.5]), k=0.3)
    f.add(Sphere(ank, 0.55), k=0.25)
    f.add(Tube([ank, 0.5 * (ank + ball), ball], [0.5, 0.42, 0.44]), k=0.2)            # metatarsus
    toe_dir = _n(np.asarray(toe_dir, float))
    side = _n(np.cross(toe_dir, np.array([0, 0, 1.0])))
    for j, (spread, ln) in enumerate(((-0.42, 1.55), (0.0, 1.95), (0.42, 1.5))):
        d = _n(toe_dir + side * spread)
        p0 = ball + d * 0.1
        p1 = ball + d * ln * 0.5 + np.array([0, 0, -0.05])
        p2 = ball + d * ln
        p2[2] = max(p2[2], H_G + 0.22)
        p1[2] = max(p1[2], H_G + 0.28)
        f.add(Tube([p0, p1, p2], [0.36, 0.31, 0.26]), k=0.12)
        for t in (0.35, 0.65):                                                        # toe scutes: pads under the joints
            f.add(Sphere(p0 + (p2 - p0) * t + np.array([0, 0, -0.05]), 0.25), k=0.08)
        c1 = p2 + d * 0.35 + np.array([0, 0, 0.02])
        c2 = c1 + d * 0.18 + np.array([0, 0, -0.22])
        f.add(Tube([p2, c1, c2], [0.2, rf(0.15), rf(0.1)]), k=0.04)                 # claw
    dw = ball + np.array([0, 0, 0.55]) - toe_dir * 0.1 - side * 0.3                   # dewclaw on the inner side
    f.add(Cone(dw, dw - side * 0.35 + toe_dir * 0.2 + np.array([0, 0, -0.25]), 0.18, rf(0.1)), k=0.06)


def _arm(f, sx, sh, rf):
    """Short, strong arm held forward under the chest, three hooked claws."""
    el = sh + np.array([sx * 0.45, -0.35, -1.25])
    wr = el + np.array([sx * 0.05, -1.25, 0.15])
    f.add(Tube([sh, el], [0.5, 0.36]), k=0.35)
    f.add(Tube([el, wr], [0.34, 0.27]), k=0.15)
    for j, (dx, ln, r) in enumerate(((-0.22, 0.9, 0.17), (0.0, 1.05, 0.16), (0.22, 0.75, 0.14))):
        d = _n(np.array([sx * dx - sx * 0.1, -1.0, -0.15]))
        k1 = wr + d * ln * 0.5 + np.array([0, 0, -0.05])
        k2 = wr + d * ln
        f.add(Tube([wr, k1, k2], [rf(0.2), rf(r), rf(r * 0.9)]), k=0.08)
        tip = k2 + d * 0.2 + np.array([0, 0, -0.45 - 0.1 * (j == 0)])
        f.add(Tube([k2, k2 + d * 0.25 + np.array([0, 0, -0.12]), tip], [rf(r), rf(r * 0.8), rf(0.08)]), k=0.04)


def _head(f, neck_end, rf):
    """Long box skull pitched slightly down, lacrimal horns, dropped lower jaw with teeth."""
    fwd = _n(np.array([0.04, -1.0, -0.12]))
    M = _R(fwd)                                                   # columns: side, up, forward
    side, up = M[:, 0], M[:, 1]
    q = neck_end + fwd * 0.6                                      # occiput
    P = lambda x, y, z: q + side * x + up * y + fwd * z  # noqa: E731  (x side, y up, z forward)
    # cranium and snout: a deep, narrow box tapering forward
    f.add(Ellipsoid(P(0, 0.15, 1.2), (0.95, 1.05, 1.5), M), k=0.4)
    f.add(Ellipsoid(P(0, 0.05, 3.0), (0.68, 0.82, 1.9), M), k=0.45)
    f.add(Ellipsoid(P(0, -0.05, 4.4), (0.5, 0.62, 0.9), M), k=0.35)
    f.add(Tube([P(0, 0.85, 1.6), P(0, 0.8, 3.2), P(0, 0.62, 4.6)], [0.24, 0.2, 0.16]), k=0.25)  # nasal ridge
    for sx in (-1, 1):
        f.add(Cone(P(sx * 0.48, 0.85, 1.35), P(sx * 0.5, 1.45, 1.2), 0.38, rf(0.12)), k=0.2)  # lacrimal horn
        f.add(Ellipsoid(P(sx * 0.62, 0.55, 0.7), (0.3, 0.24, 0.55), M), k=0.2)               # brow
        f.sub(Ellipsoid(P(sx * 0.82, 0.2, 0.55), (0.24, 0.3, 0.32), M), k=0.06)              # orbit
        f.add(Sphere(P(sx * 0.6, 0.2, 0.55), 0.24), k=0.03)                                  # eye, deep set
        f.sub(Ellipsoid(P(sx * 0.82, -0.05, 2.25), (0.2, 0.36, 0.85), M), k=0.2)             # antorbital recess
        f.sub(Sphere(P(sx * 0.36, 0.0, 5.15), 0.12), k=0.04)                                 # nostril
        f.add(Ellipsoid(P(sx * 0.7, -0.5, 0.2), (0.42, 0.62, 0.75), M), k=0.5)               # jaw muscle
    # mouth: cut the gape from under the upper jaw, then hang the lower jaw open
    gape = math.radians(32)
    Mj = M @ rot_matrix(math.degrees(gape), 0, 0)                 # rotate the jaw down about the side axis
    jside, jup, jfwd = Mj[:, 0], Mj[:, 1], Mj[:, 2]
    hinge = P(0, -0.45, 0.4)
    J = lambda x, y, z: hinge + jside * x + jup * y + jfwd * z  # noqa: E731
    f.sub(Ellipsoid(P(0, -0.95, 3.0), (0.45, 0.5, 2.3), M), k=0.15)          # palate and gape
    f.add(Ellipsoid(J(0, -0.15, 2.0), (0.58, 0.38, 2.2), Mj), k=0.25)        # lower jaw
    f.add(Ellipsoid(J(0, -0.3, 1.0), (0.55, 0.42, 1.0), Mj), k=0.4)
    f.sub(Ellipsoid(J(0, 0.32, 2.2), (0.36, 0.3, 1.85), Mj), k=0.12)         # jaw trough
    f.add(Ellipsoid(J(0, 0.08, 1.7), (0.26, 0.1 + config.fdm_pick(0.0, 0.1), 1.3), Mj), k=0.1)  # tongue
    f.add(Ellipsoid(neck_end + np.array([0, 0.2, -0.9]), (0.75, 1.3, 0.75), _R(fwd + np.array([0, 0, -0.6]))), k=0.6)  # throat
    # teeth: recurved blades along both jaw margins
    tr = config.fdm_pick(0.14, 0.28)
    for sx in (-1, 1):
        for i in range(8):
            z = 1.4 + 0.44 * i
            w = 0.46 - 0.025 * i
            ln = 0.42 if 1 < i < 6 else 0.32
            a = P(sx * w, -0.72, z)
            f.add(Cone(a, a - up * ln + fwd * -0.08, tr + 0.04, rf(0.06)), k=0.04)        # upper teeth point down
        for i in range(7):
            z = 1.3 + 0.44 * i
            w = 0.42 - 0.025 * i
            ln = 0.36 if 0 < i < 6 else 0.28
            a = J(sx * w, 0.15, z)
            f.add(Cone(a, a + jup * ln - jfwd * 0.06, tr + 0.03, rf(0.06)), k=0.04)       # lower teeth point up
    return float(P(0, 1.45, 1.2)[2])


def build(seed=1877):
    global HEAD_TOP, H_G
    _, H, R_top = base_dims(25.0)
    R50, H50, R_top50 = base_dims(50.0)
    H_G = H
    h = config.vox(0.06)
    rf = config.r_feature
    rng = np.random.default_rng(seed)
    Z = lambda z: H + z  # noqa: E731
    lim = R_top50 / SCALE
    f = Field((-lim, -lim, H - 0.5), (lim, lim, Z(12.5)), h)
    sn = Noise3(0.35, seed)
    bn = Noise3(1.2, seed + 1)
    # ---------------------------------------------------------------- spine: neck, trunk, tail
    key = [np.array(p, float) for p in (
        (0.0, -6.6, 6.9), (0.0, -5.6, 7.8), (0.0, -4.0, 8.3), (0.0, -1.8, 8.4), (0.1, 0.8, 8.8),
        (0.5, 3.2, 8.9), (1.8, 5.6, 8.9), (3.9, 7.4, 8.7), (6.3, 8.3, 8.3), (8.6, 8.0, 7.9), (10.4, 6.8, 7.6))]
    key = [k + np.array([0, 0, H]) for k in key]
    pts = spline(key, 6)
    n = len(pts)
    s = np.linspace(0, 1, n)
    # width and depth profiles along the spine (neck -> chest -> hips -> tail tip)
    prof_w = np.interp(s, [0, 0.08, 0.2, 0.33, 0.42, 0.55, 0.75, 0.9, 1.0], [0.85, 1.0, 1.75, 1.85, 1.65, 1.15, 0.7, 0.4, 0.22])
    prof_h = np.interp(s, [0, 0.08, 0.2, 0.33, 0.42, 0.55, 0.75, 0.9, 1.0], [0.95, 1.2, 2.35, 2.2, 1.95, 1.45, 0.9, 0.5, 0.24])
    prof_w = np.maximum(prof_w, config.fdm_pick(0.22, 0.4))
    prof_h = np.maximum(prof_h, config.fdm_pick(0.24, 0.45))
    _sweep(f, pts, prof_w, prof_h)
    f.add(Ellipsoid(np.array([0, -2.6, Z(7.2)]), (1.55, 2.2, 1.7), rot_matrix(8, 0, 0)), k=0.8)   # deep chest keel
    f.add(Ellipsoid(np.array([0, 0.9, Z(8.4)]), (1.85, 2.3, 1.55)), k=0.8)                        # hips
    f.add(Ellipsoid(np.array([0, -4.3, Z(8.2)]), (1.35, 1.25, 1.25)), k=0.7)                      # shoulders
    # dorsal scutes from the neck to two thirds down the tail
    for i in range(4, int(n * 0.78), 2):
        p = pts[i]
        t = _n(pts[min(i + 1, n - 1)] - pts[i - 1])
        u, v, w = frame(t)
        top = p + v * prof_h[i] * 0.96
        r = 0.2 + 0.1 * math.sin(math.pi * s[i] / 0.78)
        f.add(Ellipsoid(top, (rf(0.16) + 0.02, r + 0.05, r * 1.3), np.stack([u, v, w], 1)), k=0.15)
    # ---------------------------------------------------------------- head
    head_top = _head(f, pts[0], rf)
    # ---------------------------------------------------------------- arms
    for sx in (-1, 1):
        _arm(f, sx, np.array([sx * 1.05, -4.3, Z(7.2)]), rf)
    # ---------------------------------------------------------------- legs: left forward and planted, right pushing off
    _leg(f, 1, (1.45, 0.8, Z(7.9)), (1.95, -1.9, Z(4.9)), (2.15, -0.9, Z(1.7)), (2.25, -2.0, Z(0.45)),
         (0.05, -1.0, 0.0), rf)
    _leg(f, -1, (-1.45, 1.0, Z(7.9)), (-1.95, -0.4, Z(4.8)), (-2.2, 3.1, Z(2.6)), (-2.35, 4.0, Z(0.5)),
         (-0.08, -1.0, 0.0), rf)
    # ---------------------------------------------------------------- skin: pebbly scales, beaded flank scales, banding
    X, Y, Zg = f.grid()
    band = np.abs(f.d) < 0.2
    Xb, Yb, Zb = (np.broadcast_to(A, f.d.shape)[band] for A in (X, Y, Zg))
    body = Zb > Z(1.0)
    pebble = 0.035 * sn(Xb, Yb, Zb)
    v = Zb * 3.6
    row = np.floor(v)
    uu = Yb * 3.6 + 0.5 * (row % 2) + 0.4 * Xb
    bead = np.clip(np.sqrt((uu - np.floor(uu) - 0.5) ** 2 + (v - row - 0.5) ** 2), 0, 0.6)
    flank = (np.abs(Xb) > 0.9) & (Zb > Z(6.0)) & (Yb > -5.0) & (Yb < 3.5)
    stripes = 0.03 * np.clip(np.sin(Yb * 1.7 + Xb * 0.8 + 0.8 * bn(Xb, Yb, Zb)), 0, 1) * (Zb > Z(8.4))
    tex = pebble + np.where(flank, 0.1 * bead ** 2, 0.0) + stripes
    f.d[band] = (f.d[band] + np.where(body, tex, 0.0)).astype(np.float32)
    HEAD_TOP = float((max(head_top, Z(10.4)) - H) * SCALE)
    # ---------------------------------------------------------------- clip, mesh, scale onto the 50 mm base
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.5) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2) - (lim - 0.2)).astype(np.float32)
    f.d = np.nan_to_num(f.d, nan=1.0).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(p.volume(), 2) for p in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    m = m.translate((0, 0, -H)).scale((SCALE, SCALE, SCALE)).translate((0, 0, H50))
    # ---------------------------------------------------------------- ground: old kill, cycad fronds, stones
    gops = []
    rc = np.array([-6.2, -6.4, H])                                                  # broken rib cage
    spine_d = _n(np.array([1.0, -0.55, 0.0]))
    sp0, sp1 = rc - spine_d * 2.3 + np.array([0, 0, 0.35]), rc + spine_d * 2.3 + np.array([0, 0, 0.3])
    gops.append(("add", Tube([sp0, 0.5 * (sp0 + sp1) + np.array([0, 0, 0.1]), sp1], [0.38, 0.4, 0.34]), 0.1))
    for j in range(6):
        t = (j + 0.5) / 6
        root = sp0 + (sp1 - sp0) * t + np.array([0, 0, 0.15])
        out = _n(np.cross(spine_d, np.array([0, 0, 1.0]))) * (1 if j % 2 else -1)
        L = 2.1 - 0.5 * abs(t - 0.45) * 2 - (0.9 if j in (1, 4) else 0.0)       # two ribs snapped short
        mid = root + out * L * 0.55 + np.array([0, 0, 1.7 * L / 2.1])
        end = root + out * L * 0.9 + np.array([0, 0, 1.1 * L / 2.1])
        r = config.fdm_pick(0.2, 0.34)
        gops.append(("add", Tube([root, mid, end], [r + 0.04, r, r * 0.9]), 0.06))
    b0, b1 = np.array([7.0, -6.6, H + 0.32]), np.array([10.0, -3.9, H + 0.28])      # long bone with knuckled ends
    gops.append(("add", Cone(b0, b1, 0.28, 0.26), 0.1))
    for e, d in ((b0, _n(b0 - b1)), (b1, _n(b1 - b0))):
        sd = _n(np.cross(d, np.array([0, 0, 1.0])))
        for o in (-1, 1):
            gops.append(("add", Sphere(e + d * 0.1 + sd * o * 0.25 + np.array([0, 0, 0.05]), 0.32), 0.12))
    for (cx, cy, yaw, ln) in ((-8.3, 3.5, 70, 3.6), (5.2, -9.6, -150, 3.2)):         # low cycad-fern fronds
        c = np.array([cx, cy, H + 0.3])
        d = np.array([math.cos(math.radians(yaw)), math.sin(math.radians(yaw)), 0.0])
        sd = np.array([-d[1], d[0], 0.0])
        rach = spline([c, c + d * ln * 0.5 + np.array([0, 0, 0.55]), c + d * ln + np.array([0, 0, 0.2])], 6)
        gops.append(("add", Tube(rach, [config.fdm_pick(0.17, 0.3)] * len(rach)), 0.05))
        for i in range(2, len(rach) - 1):
            for o in (-1, 1):
                ll = 0.9 * (1 - 0.6 * i / len(rach))
                pc = rach[i] + sd * o * ll * 0.55 + d * 0.15 + np.array([0, 0, -0.08])
                gops.append(("add", Ellipsoid(pc, (0.18, ll * 0.55, config.fdm_pick(0.12, 0.26)),
                                              rot_matrix(0, 0, yaw + o * 60 - 90)), 0.04))
        gops.append(("add", Sphere(c + np.array([0, 0, -0.05]), 0.45), 0.2))       # frond crown
    for (x, y, r) in ((8.6, 3.8, 0.75), (-3.2, 9.8, 0.6), (-10.4, -1.2, 0.55), (3.4, 10.6, 0.5), (11.0, -0.4, 0.45)):
        gops.append(("add", Ellipsoid((x, y, H + 0.2), (r, r * 0.8, r * 0.6), rot_matrix(0, 0, x * 17)), 0.2))
    gf = Field((-lim, -lim, H - 0.5), (lim, lim, H + 2.6), h)
    gf.apply_ops(gops)
    gX, gY, gZ = gf.grid()
    gf.d = np.maximum(gf.d, (H - 0.45) - np.broadcast_to(gZ, gf.d.shape)).astype(np.float32)
    gf.d = np.maximum(gf.d, np.sqrt(np.broadcast_to(gX, gf.d.shape) ** 2 + np.broadcast_to(gY, gf.d.shape) ** 2) - (lim - 0.3)).astype(np.float32)
    gf.d[gf.d == 0] = 1e-4
    ground = gf.to_manifold().translate((0, 0, -H)).scale((SCALE, SCALE, SCALE)).translate((0, 0, H50))
    del rng
    base, _ = textured_base(50.0, "earth", seed=seed)
    return base + m + ground


H_G = 0.0


def measure_height(m):
    """Top of the hips / lacrimal horns above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/allosaurus.py",
#  "items": [
#   {"id": "detail:allosaurus", "name": "Allosaurus", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 20.4, "preview": "dnd-minis/previews/detail/allosaurus.jpg", "hp": 51, "armor_class": 13, "challenge": 2.0, "stat_block": "Allosaurus (SRD 5.2)", "engraved": "HP 51",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["grassland", "jungle"],
#     "features": ["bones", "clawed arms", "cycad ferns", "dinosaur", "dorsal scutes", "lacrimal horns", "open jaws", "rib cage", "scales", "stones", "teeth", "theropod"],
#     "pose": ["striding charge, head low with jaws gaping, tail raised and swung to one side"],
#     "race": ["allosaurus"],
#     "role": ["beast"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
