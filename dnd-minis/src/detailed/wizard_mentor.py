"""Old Wizard (#45), Medium, 25 mm base: an elderly wizard mentor, a little stooped, leaning on a tall staff
in his right hand with a heavy book tucked under his left arm.

Head (naturalistic head from the bandit kit, aged): open eyes under a heavy brow, bags under the eyes,
deep crow's feet, three forehead wrinkles, a big bulbous nose with a hooked bridge, large ears; bushy
eyebrows of long tufts sweeping out, up and forward over the eyes; a drooping moustache of grooved
locks running into a long, flowing beard (a full mass from the cheeks and jaw down over the chest to
below the belt, combed with wavy strand grooves that converge downward, ending in three twisting
locks); long grooved hair falling behind the ears onto the mantle. The head is tipped up so the face
shows under the brim.

Hat: a wide, soft brim drooping more at the back and sides than at the front, with a wavy, worn rolled
edge; a tall crown that is dented, crumpled with creases at each bend, bends back and to the side and
flops over to a soft, tapering hanging tip; a hat band with a small square buckle.

Clothes: a hooded shoulder mantle (open at the throat, longer at the back) with drape grooves and a
stitched, rolled hem, its hood lying down behind the neck (the folded rim of its opening arcing
over the top, folds running into its point). Wide bell sleeves: a sleeve
cap under the mantle, the cloth widening from the elbow into a bell whose underside hangs well below
the forearm, with diagonal drape folds on both faces, a rolled, stitched hem round the hollow mouth,
and the thin wrist coming out of it. A long robe with irregular natural folds (ridges and valleys of
different widths, starting at different heights, the back fuller), gathered under the belt, its
hem pooling on the floor at the sides and back and lifted over the pointed shoes at the front, and an
embroidered hem band (two raised borders with engraved stars and crescent moons between them).
Twisted cord belt knotted at the front left with two tasselled ends; on it a leather scroll case with
capped ends and bands (back left), a flap pouch with a toggle (back right) and a small corked potion
flask on a cord (front right).

Staff: a gnarled, wobbling shaft with knots, twig stubs and bark grooves, a leather grip binding below
a knuckled hand; at the top it splits into four root-like prongs that swell at a knuckle and curl
over a tall, pointed hexagonal crystal, with two small crystals budding at its foot. Book: boards, banded
spine, page block lines, corner fittings, a strap clasp, a cover boss with an engraved border, and
three bookmark ribbons. Cobblestone base with a dropped, half-unrolled scroll, a candle stub with drips
in a dish, and a cluster of mushrooms. FDM: a plain cord instead of the twisted one, fewer beard and
gather grooves, no stitches. (The round spectacles of the earlier version are gone: they hid the eyes.)

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Prim, Sphere
from detailed.bandit_kit import grip_ops
from detailed.bandit_kit import head_ops as natural_head_ops
from detailed.biped import grad, lerp, rope_ops, tube
from detailed.canine import _basis, _n
from detailed.folk import Torus, cloth_noise, hair_clumps, mushroom_ops
from detailed.human import Diff, Inter, Plane, Union, arm_ops, solve_pose, surface_ring, torso_ops

META = {"name": "Old Wizard", "diam": 25.0, "size": "M", "height": 31.0, "color": (128, 124, 140)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "wizard",
        "weapons": ["staff"], "gear": ["book", "crystal", "scroll case", "pouch", "potion", "scroll", "candle"],
        "armor": "none", "features": ["wizard hat", "long hair", "moustache", "beard", "robe", "mantle", "hood"],
        "pose": "leaning"}
INFO = {}
CROWN = 29.6
UP = np.array([0, 0, 1.0])


# ------------------------------------------------------------------ primitives
class Star(Prim):
    """Five-pointed star: outer radius r, inner radius ratio rf, centre c on a surface with normal n, one
    point toward `up`; extruded from `below` under the surface to `t` above it (subtract it to engrave)."""

    def __init__(self, c, n, up, r, rf=0.45, t=0.2, below=0.35):
        self.c = np.asarray(c, float)
        self.M = _basis(n, up)  # columns: side, up, normal
        self.r, self.rf, self.t, self.below = float(r), float(rf), float(t), float(below)

    def bbox(self):
        e = self.r + self.t + self.below + 0.1
        return self.c - e, self.c + e

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        M = self.M
        px = np.abs(M[0, 0] * dx + M[1, 0] * dy + M[2, 0] * dz)
        py = M[0, 1] * dx + M[1, 1] * dy + M[2, 1] * dz
        pz = M[0, 2] * dx + M[1, 2] * dy + M[2, 2] * dz
        k1x, k1y = 0.809016994375, -0.587785252292
        for kx, ky in ((k1x, k1y), (-k1x, k1y)):
            dd = 2.0 * np.maximum(kx * px + ky * py, 0.0)
            px, py = px - dd * kx, py - dd * ky
        px = np.abs(px)
        py = py - self.r
        bax, bay = self.rf * 0.587785252292, self.rf * 0.809016994375 - 1.0
        hh = np.clip((px * bax + py * bay) / (bax * bax + bay * bay), 0.0, self.r)
        d2 = np.sqrt((px - bax * hh) ** 2 + (py - bay * hh) ** 2) * np.sign(py * bax - px * bay)
        rr = 0.06
        dz_ = np.abs(pz - (self.t - self.below) / 2) - (self.t + self.below) / 2 + rr
        d2 = d2 + rr
        return np.sqrt(np.maximum(d2, 0) ** 2 + np.maximum(dz_, 0) ** 2) + np.minimum(np.maximum(d2, dz_), 0) - rr


class Crystal(Prim):
    """Hexagonal prism of apothem a from z = -h0 to z = h1 along axis w through c, closed by six-sided
    pyramids (facet angle alpha) at both ends."""

    def __init__(self, c, w, a, h0, h1, alpha=55.0, spin=0.0):
        self.c, self.a, self.h0, self.h1 = np.asarray(c, float), float(a), float(h0), float(h1)
        u, v, ww = (_basis(w, (0.3, 0.2, 0.9))[:, i] for i in range(3))
        self.u, self.v, self.w = u, v, ww
        self.ca, self.sa = math.cos(math.radians(alpha)), math.sin(math.radians(alpha))
        self.spin = math.radians(spin)

    def bbox(self):
        e = max(self.h0, self.h1) + self.a * 2 + 0.2
        return self.c - e, self.c + e

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        dx, dy, dz = X - self.c[0], Y - self.c[1], Z - self.c[2]
        qu = self.u[0] * dx + self.u[1] * dy + self.u[2] * dz
        qv = self.v[0] * dx + self.v[1] * dy + self.v[2] * dz
        qw = self.w[0] * dx + self.w[1] * dy + self.w[2] * dz
        d = np.full(X.shape, -1e3)
        for i in range(6):
            t = self.spin + i * math.pi / 3
            pr = qu * math.cos(t) + qv * math.sin(t)
            d = np.maximum(d, pr - self.a)
            d = np.maximum(d, pr * self.ca + (qw - self.h1) * self.sa - self.a * self.ca)
            d = np.maximum(d, pr * self.ca - (qw + self.h0) * self.sa - self.a * self.ca)
        return d


class Robe(Prim):
    """Long robe round the vertical axis through c: elliptical radius rx/ry at z_top growing by `flare`
    per mm downward, a fuller back, irregular folds [(angle, width, amplitude, start depth)] that widen
    toward the floor, soft gathers under the belt, a hem that pools outward on the floor (`pool`) and
    is lifted by `lift` over the feet at the front, and a rolled hem bead."""

    def __init__(self, c, rx, ry, z_top, ground, flare, folds, pool=0.6, lift=0.9, back=0.6, gather=0.1):
        self.c = np.asarray(c, float)
        self.rx, self.ry, self.zt, self.g, self.flare = float(rx), float(ry), float(z_top), float(ground), float(flare)
        self.folds, self.pool, self.lift, self.back, self.gather = folds, pool, lift, back, gather

    def bbox(self):
        r = max(self.rx, self.ry) + self.flare * (self.zt - self.g) + self.pool + self.back + 1.5
        return (np.array([self.c[0] - r, self.c[1] - r, self.g - 0.2]), np.array([self.c[0] + r, self.c[1] + r, self.zt + 0.2]))

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X - self.c[0], Y - self.c[1]
        th = np.arctan2(x, -y)  # 0 at the front, + toward +X
        depth = np.clip(self.zt - Z, 0.0, None)
        frac = np.clip(depth / (self.zt - self.g), 0.0, 1.0)
        rc = 1.0 / np.sqrt((np.sin(th) / self.rx) ** 2 + (np.cos(th) / self.ry) ** 2) + self.flare * depth
        rc = rc + self.back * np.clip(-np.cos(th), 0, 1) ** 2 * frac
        for t0, w, a, d0 in self.folds:
            dth = (th - t0 + np.pi) % (2 * np.pi) - np.pi
            ww = w * (0.55 + 0.7 * frac)
            rc = rc + a * np.clip((depth - d0) / 4.0, 0.0, 1.0) * np.exp(-(dth / ww) ** 2)
        rc = rc + self.gather * np.sin(17 * th + 0.4) * np.exp(-depth / 1.6)  # gathered under the belt
        front = np.exp(-(th / 0.62) ** 2)
        zz = Z - self.g
        pool = self.pool * (1 + 0.35 * np.sin(3 * th + 0.7) + 0.2 * np.sin(5 * th + 2.0)) * (1 - 0.85 * front)
        rc = rc + pool * np.clip(1 - zz / 1.7, 0, 1) ** 2
        hem = self.g + self.lift * front
        r = np.sqrt(x * x + y * y)
        d = np.maximum(np.maximum((r - rc) * 0.78, hem - Z), Z - self.zt)
        bead = np.sqrt((r - rc + 0.08) ** 2 + (Z - hem - 0.34) ** 2) - 0.36
        return np.minimum(d, np.maximum(bead, Z - self.zt))


def sleeve_prim(a, b, ra, rb, da, db, ext0=0.0, ext1=0.0, pw=1.3):
    """Sleeve segment from a to b: a round tube (radius ra -> rb) whose underside hangs down by da -> db
    (a 2D capsule in each cross-section stretched along the downward direction), flat-capped
    ext0 / ext1 beyond the ends. Returns (prim, gravity dir, side dir)."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = float(np.linalg.norm(b - a))
    ax = (b - a) / L
    g = -UP - ax * (-UP @ ax)
    g = _n(g) if np.linalg.norm(g) > 1e-3 else _n(np.cross(ax, (1.0, 0, 0)))
    vd = np.cross(ax, g)

    def fn(X, Y, Z):
        dx, dy, dz = X - a[0], Y - a[1], Z - a[2]
        sp = dx * ax[0] + dy * ax[1] + dz * ax[2]
        t = np.clip(sp / L, 0.0, 1.0)
        qu = dx * g[0] + dy * g[1] + dz * g[2]
        qv = dx * vd[0] + dy * vd[1] + dz * vd[2]
        r = ra + (rb - ra) * t
        dr = da + (db - da) * t ** pw
        uu = qu - np.clip(qu, 0.0, dr)
        d2 = np.sqrt(uu * uu + qv * qv) - r
        al = np.maximum(-sp - ext0, sp - L - ext1)
        return np.sqrt(np.maximum(d2, 0) ** 2 + np.maximum(al, 0) ** 2) + np.minimum(np.maximum(d2, al), 0)

    e = max(ra, rb) + max(ext0, ext1) + 0.3
    pts = np.array([a, b, a + g * da, b + g * db])
    return Func(fn, pts.min(0) - e, pts.max(0) + e), g, vd


# ------------------------------------------------------------------ pose
def pose(H):
    s = 1.1
    g = H - 0.15
    za = g + 1.35 * s
    p = {"scale": s, "pelvis": (0.0, 0.5, 0.0), "pelvis_rot": (4, 0, 4), "chest_rot": (12, 0, -6),
         "head_rot": (-9, 0, 10),
         "ankle": {1: (1.7, -0.4, za), -1: (-1.8, 0.9, za)},
         "toe": {1: (0.35, -1.0, 0), -1: (-0.35, -1.0, 0)},
         "hand": {1: (3.2, -4.6, H + 16.4), -1: (-4.7, -4.1, H + 19.2)},
         "elbow_pole": {1: (0.3, 1.0, -0.5), -1: (-0.35, 1.0, -0.6)}}
    J0 = solve_pose(p)
    p["pelvis"] = (0.0, 0.5, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    J0 = solve_pose(p)
    bc = book_centre(J0)
    p["hand"][1] = tuple(bc + J0["Rc"] @ np.array([0.35, -0.6, -2.55]))
    return p, g


def book_centre(J):
    return J["chest"] + J["Rc"] @ (np.array([4.15, -2.0, -2.4]) * J["s"])


# ------------------------------------------------------------------ head parts
def old_face(J, P):
    """Aged features over the naturalistic head: big hooked nose, bags, crow's feet, forehead
    wrinkles, bushy eyebrows, sideburns and a drooping moustache. Returns ops."""
    s, R = J["hs"], J["Rh"]
    rf = config.r_feature
    E = lambda q, r: Ellipsoid(P(q), np.asarray(r, float) * s, R)
    ops = [("add", Cone(P((0, -2.2, 0.18)), P((0, -2.78, -0.78)), 0.24 * s, 0.3 * s), 0.14),  # long nose
           ("add", Sphere(P((0, -2.47, -0.22)), 0.23 * s), 0.1),  # hooked bridge
           ("add", Sphere(P((0, -2.78, -0.86)), 0.33 * s), 0.12)]  # bulbous tip
    for sx in (-1, 1):
        ops.append(("add", E((sx * 0.3, -2.5, -0.95), (0.22, 0.22, 0.18)), 0.08))  # nostril wings
        ops.append(("add", E((sx * 0.62, -2.02, -0.4), (0.36, 0.14, 0.12)), 0.06))  # bags under the eyes
        for a in (-30, 25):  # crow's feet (the kit adds two more)
            d = np.array([sx * math.cos(math.radians(a)), 0.35, math.sin(math.radians(a))])
            p0 = np.array([sx * 1.02, -1.88, -0.02])
            ops.append(("sub", Cone(P(p0), P(p0 + d * 0.5), 0.065 * s), 0.04))
        # bushy eyebrows: long tufts sweeping out, up and forward from the brow ridge
        for j in range(7):
            x0 = 0.12 + 0.17 * j
            b0 = P((sx * x0, -2.1, 0.4 + 0.03 * j))
            b1 = P((sx * (x0 + 0.55 + 0.07 * j), -2.5 + 0.06 * j, 0.58 + 0.05 * j + 0.05 * (j % 2)))
            ops.append(("add", Cone(b0, b1, rf(0.24 * s), rf(0.1 * s)), 0.06))
        # sideburns from the hair to the beard, in front of the ears
        ops.append(("add", E((sx * 1.48, -0.75, -1.05), (0.42, 0.75, 1.05)), 0.3))
    for z in (0.78, 1.0, 1.22):  # forehead wrinkles (just under the hat band)
        pts = [P((x, -2.0 + 0.2 * x * x, z + 0.05 * math.cos(x * 3.2 + z * 4))) for x in np.linspace(-0.8, 0.8, 7)]
        for a, b in zip(pts[:-1], pts[1:]):
            ops.append(("sub", Cone(a, b, 0.065 * s), 0.04))
    return ops


def moustache_ops(J, P):
    s = J["hs"]
    rf = config.r_feature
    ops, det = [], []
    for sx in (-1, 1):
        pts = [P((sx * 0.08, -2.74, -1.1)), P((sx * 0.58, -2.7, -1.32)), P((sx * 0.98, -2.48, -1.75)),
               P((sx * 1.1, -2.28, -2.4))]
        rr = [0.3 * s, 0.31 * s, 0.25 * s, rf(0.14 * s)]
        for i in range(3):
            ops.append(("add", Cone(pts[i], pts[i + 1], rr[i], rr[i + 1]), 0.1))
        for o in (-0.1, 0.1)[:config.fdm_pick(2, 0)]:  # strand grooves along each lock
            g = [p + np.array([0, -0.05, 0]) + J["Rh"] @ np.array([0, -0.2, o * 2.2]) * s for p in pts[:3]]
            for a, b in zip(g[:-1], g[1:]):
                det.append(("sub", Cone(a, b, 0.06 * s), 0.03))
    return ops, det


def hat_ops(J, P):
    """Soft drooping brim with a worn rolled edge, a dented, crumpled crown flopping to a hanging tip,
    a band with a buckle. Returns (ops, tip)."""
    s, R = J["hs"], J["Rh"]
    up = R @ np.array([0, 0, 1.0])
    base = P((0, 0.3, 1.42))
    ops = []
    Rb, tb = 3.55 * s, config.fdm_pick(0.82, 1.25)
    u, v = R @ np.array([1.0, 0, 0]), R @ np.array([0, 1.0, 0])
    rb = config.fdm_pick(0.42, 0.68)

    def brim(X, Y, Z):
        dx, dy, dz = X - base[0], Y - base[1], Z - base[2]
        lu = dx * u[0] + dy * u[1] + dz * u[2]
        lv = dx * v[0] + dy * v[1] + dz * v[2]
        lz = dx * up[0] + dy * up[1] + dz * up[2]
        r = np.sqrt(lu * lu + lv * lv)
        th = np.arctan2(lu, -lv)
        rr = np.maximum(r - 1.7 * s, 0)
        droop = (0.17 - 0.1 * np.cos(th) + 0.05 * np.cos(2 * th) + 0.04 * np.sin(3 * th + 0.4)) * rr ** 1.45
        hz = -droop + 0.09 * np.sin(5 * th + 0.8) * rr
        rim = Rb * (1 + 0.03 * np.sin(5 * th + 1.0) + 0.018 * np.sin(11 * th + 0.3))
        d_sheet = np.abs(lz - hz) / 1.3 - tb / 2
        d_r = r - rim
        q = 0.3 * tb
        q0, q1 = d_sheet + q, d_r + q
        d = np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - q
        bead = np.sqrt((r - rim + rb * 0.9) ** 2 + ((lz - hz) / 1.2) ** 2) - rb
        return np.minimum(d, bead)
    e = Rb + 2.5
    ops.append(("add", Func(brim, base - e, base + e), 0.15))
    # crown: a chain of cones, upright, then bending back and to the left and flopping over
    pts, rs = [], []
    L = 11.0
    r_tip = config.fdm_pick(0.48, 0.62)
    for t in np.r_[0.0, 0.2, 0.4, np.linspace(0.52, 1, 9)]:
        kink = max(t - 0.4, 0.0) / 0.6
        bend = R @ np.array([2.0 * kink ** 1.5, 3.6 * kink ** 1.3 + 0.7 * t, 0.0])
        sag = -up * 4.6 * kink ** 2.6
        pts.append(base + up * (L * t * (1 - 0.25 * kink ** 2)) + bend + sag)
        rs.append(r_tip + (2.15 * s - r_tip) * (1 - t) ** 1.25)
    for i in range(len(pts) - 1):
        ops.append(("add", Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), 0.08))
    # creases round the bends (grooves on the inside, a rumple ridge on the outside)
    for i, j in ((3, 0.0), (5, 1.0), (7, 0.4), (9, 0.8)):
        ax = _n(pts[i + 1] - pts[i - 1])
        M = _basis(ax, up)
        ring = []
        for a in np.linspace(-1.2, 1.2, 7):
            dirv = math.cos(a) * -M[:, 1] + math.sin(a) * M[:, 0]
            ring.append(pts[i] + ax * 0.14 * math.cos(2 * a + j) + dirv * rs[i] * 0.97)
        for a_, b_ in zip(ring[:-1], ring[1:]):
            ops.append(("sub", Cone(a_, b_, 0.11 + 0.03 * j), 0.12))
    ops.append(("sub", Ellipsoid(P((-0.55, -1.5, 3.9)), np.array([0.9, 0.5, 1.1]) * s, R), 0.4))  # dent in the crown
    ops.append(("sub", Cone(P((-1.0, -1.45, 4.8)), P((0.2, -1.2, 2.9)), 0.1), 0.1))  # crease at the dent
    # hat band and a buckle on the left
    ops.append(("add", Cone(base + up * 0.4, base + up * 1.05, rs[0] * 0.97 + 0.22, rs[0] * 0.9 + 0.22), 0.08))
    bq = base + up * 0.7 + R @ np.array([0.72, -0.69, 0]) * (rs[0] * 0.95 + 0.4)
    Mq = _basis(_n(R @ np.array([0.72, -0.69, 0])), up)
    ops.append(("add", Box(bq, np.array([0.45, 0.38, config.fdm_min(0.16, 0.4)]), 0.08, Mq), 0.04))
    if not config.FDM:
        ops.append(("sub", Box(bq + Mq[:, 2] * 0.15, np.array([0.22, 0.17, 0.2]), 0.05, Mq), 0.02))
    return ops, pts[-1]


# ------------------------------------------------------------------ props
def book(f, c, R):
    """Book centred at c: local x toward the fore-edge, local y across the boards, z up the spine."""
    L = Local(c, R)
    ov = config.fdm_pick(0.18, 0.05)
    bt = config.fdm_pick(0.2, 0.32)
    f.add(L.box((0.1 - ov / 2, 0, 0), (2.0 - ov / 2, 0.55, 1.6 - ov), 0.1), k=0.0)  # page block
    for sg in (-1, 1):
        f.add(L.box((0.1, sg * (0.55 + bt), 0), (2.05, bt, 1.62), 0.13), k=0.05)  # boards
    f.add(L.cone((-1.9, 0, -1.6), (-1.9, 0, 1.6), 0.88), k=0.15)  # rounded spine
    for z in (-0.9, 0.0, 0.9):
        f.add(L.cone((-1.9, 0, z - 0.13), (-1.9, 0, z + 0.13), 1.0), k=0.05)  # raised bands
    for y in (-0.36, -0.12, 0.12, 0.36):  # page lines
        f.sub(L.cone((1.95, y, -1.35), (1.95, y, 1.35), 0.05), k=0.02)
        f.sub(L.cone((-1.4, y, 1.6), (1.8, y, 1.6), 0.05), k=0.02)
    for sz in (-1, 1):
        for sy in (-1, 1):
            f.add(L.box((1.72, sy * (0.55 + bt * 2), 1.3 * sz), (0.36, 0.14, 0.36), 0.1), k=0.06)  # corner caps
    # cover boss and an engraved border on the outer board
    yo = 0.55 + 2 * bt
    f.add(L.ell((0.15, yo, 0.0), (0.55, 0.2, 0.55)), k=0.06)
    f.sub(L.ell((0.15, yo + 0.2, 0.0), (0.22, 0.1, 0.22)), k=0.03)
    cr = [(-1.35, -1.25), (1.65, -1.25), (1.65, 1.25), (-1.35, 1.25)]
    for (x0, z0), (x1, z1) in zip(cr, cr[1:] + cr[:1]):
        f.sub(L.cone((x0, yo, z0), (x1, yo, z1), config.fdm_pick(0.06, 0.1)), k=0.02)
    f.add(L.box((2.05, 0, 0.0), (0.32, 1.0, 0.34), 0.1), k=0.08)  # clasp across the fore-edge
    f.add(L.sphere((2.3, 0, 0.0), config.r_feature(0.22)), k=0.03)
    # bookmark ribbons hanging from the bottom edge
    w, t = config.fdm_min(0.62, 1.05), config.fdm_pick(0.62, 0.75)
    for i, (x, sway, ln) in enumerate(((-0.6, 0.25, 3.0), (0.2, -0.2, 2.5), (0.9, 0.35, 3.4))):
        pts = [L.p((x, 0.0, -1.4)), L.p((x + 0.15 * sway, 0.12, -2.5)), L.p((x + 0.5 * sway, 0.2, -1.6 - ln * 0.65)),
               L.p((x + 0.75 * sway, 0.1, -1.6 - ln))]
        for a, b in zip(pts[:-1], pts[1:]):
            M = _basis(b - a, R @ np.array([0, 1.0, 0]))
            f.add(Box(lerp(a, b, 0.5), (w / 2, t / 2, float(np.linalg.norm(b - a)) / 2 + 0.12), 0.1, M), k=0.08)
        e, d = pts[-1], _n(pts[-1] - pts[-2])
        M = _basis(d, R @ np.array([0, 1.0, 0]))
        for sg in (-1, 1):  # swallow-tail end
            f.add(Box(e + d * 0.3 + M[:, 0] * sg * w * 0.25, (w * 0.22, t / 2, 0.35), 0.08, M), k=0.04)


def crescent(f, q, n, up, r):
    """Engrave a crescent moon of radius r at surface point q (normal n), horns toward +side."""
    M = _basis(n, up)
    side = M[:, 0]
    outer = Ellipsoid(q, np.array([r, r, 0.14]), M)
    inner = Ellipsoid(q + side * r * 0.45, np.array([r * 0.85, r * 0.85, 0.4]), M)
    f.sub(Diff(outer, inner, 0.02), k=0.02)


# ------------------------------------------------------------------ build steps
def make_sleeves(f, J, seed):
    """Bell sleeves with hanging drapes, hollow mouths, rolled stitched hems and drape folds."""
    s = J["s"]
    rf = config.r_feature
    wall = config.fdm_pick(0.85, 1.25)
    cuffs = {}
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(wr - el)
        cuff = wr + ax * 0.45
        drop = (2.6 if sx < 0 else 2.0) * s
        r0, r1 = 1.22 * s, 2.0 * s
        upper, _g, _v = sleeve_prim(sh + UP * 0.1, el, 1.12 * s, 1.32 * s, 0.0, 0.45 * s, ext1=0.3)
        fore, g, vd = sleeve_prim(el - ax * 0.3, cuff, r0, r1, 0.45 * s, drop, ext0=0.0)
        f.add(Union([upper, Sphere(el, 1.3 * s), fore], k=0.5), k=0.45)
        # drape folds running diagonally down both faces of the hanging part
        Lf = float(np.linalg.norm(cuff - (el - ax * 0.3)))
        a0 = el - ax * 0.3
        for sg in (-1, 1):
            for j, (t0, t1, u1) in enumerate(((0.15, 0.7, 0.9), (0.35, 0.88, 0.95), (0.55, 0.97, 0.7))):
                pts = []
                for t in np.linspace(t0, t1, 6):
                    r = r0 + (r1 - r0) * t
                    dr = 0.45 * s + (drop - 0.45 * s) * t ** 1.3
                    uf = u1 * (t - t0) / (t1 - t0)
                    pts.append(a0 + ax * Lf * t + g * dr * uf + vd * sg * r * 1.0)
                rr = [0.08 + 0.07 * (i / 5) for i in range(6)]
                tube(f, pts, config.fdm_pick(rr, [0.14] * 6), k=0.1, op="sub")
        # hollow mouth
        hollow, _, _ = sleeve_prim(lerp(el, cuff, 0.5), cuff, (r0 + (r1 - r0) * 0.5) - wall, r1 - wall,
                                   0.45 * s + (drop - 0.45 * s) * 0.5 ** 1.3 - wall * 0.8, drop - wall * 1.0, ext1=2.0)
        f.sub(hollow, k=0.15)
        # rolled hem round the mouth (stadium outline), stitches behind it
        loop = []
        n_ = 26
        for i in range(n_):
            a = 2 * math.pi * i / n_
            ca, sa = math.cos(a), math.sin(a)
            loop.append((ca * (r1 - 0.1) + (drop if ca > 0 else 0.0), sa * (r1 - 0.1)))
        # insert straight sides
        ring = []
        for i in range(n_):
            u0, v0 = loop[i]
            u1_, v1_ = loop[(i + 1) % n_]
            ring.append(cuff - ax * 0.15 + g * u0 + vd * v0)
            if abs(u1_ - u0) > 0.6 * drop:
                for t in (0.25, 0.5, 0.75):
                    ring.append(cuff - ax * 0.15 + g * (u0 + (u1_ - u0) * t) + vd * (v0 + (v1_ - v0) * t))
        for a_, b_ in zip(ring, ring[1:] + ring[:1]):
            f.add(Cone(a_, b_, rf(config.fdm_pick(0.3, 0.5))), k=0.12)
        if not config.FDM:
            for a_, b_ in zip(ring, ring[1:] + ring[:1]):
                for t in (0.0, 0.5):
                    q = lerp(a_, b_, t) - ax * 0.55
                    o = q - cuff
                    o = o - ax * (o @ ax)
                    f.sub(Sphere(q + _n(o) * 0.12, 0.085), k=0.02)
        cuffs[sx] = (cuff, ax, g)
    return cuffs


def mantle(J):
    """Shoulder mantle, open at the throat, longer at the back; and its hood lying down."""
    s, Rc = J["s"], J["Rc"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)
    E = lambda q, r: Ellipsoid(Pc(q), np.asarray(r, float) * s, Rc)
    up = Rc @ np.array([0, 0, 1.0])
    fwd = Rc @ np.array([0, -1.0, 0])
    outer = Union([E((0, 0.2, 1.55), (5.35, 3.2, 2.45)), E((0, 1.3, 0.1), (4.3, 2.55, 2.9))], k=0.8 * s)
    m = Inter(outer, Plane(Pc((0, 0, 0.1)), -_n(up - fwd * 0.42)), 0.12)
    v = Cone(Pc((0, -3.6, -1.6)), Pc((0, -2.7, 2.3)), 0.35 * s, 1.15 * s)
    hood = Union([E((0, 2.95, 1.75), (2.5, 1.2, 1.5)), Cone(Pc((0, 3.15, 0.9)), Pc((0, 2.85, -0.75)), 1.05 * s, 0.45 * s)], k=0.7 * s)
    return Diff(m, v, 0.25 * s), hood, Pc, up, fwd


def mantle_details(f, J, Pc, up, fwd):
    s = J["s"]
    hc = Pc((0, 2.95, 1.75))
    rf = config.r_feature
    nrm = _n(up - fwd * 0.42)
    c0 = Pc((0, 0.2, 0.1)) + nrm * 0.35
    hem = surface_ring(f, c0, nrm, -fwd, 0.0, n=60, t_max=8.0)
    hem = [q for q in hem if (q - c0) @ fwd < 2.2 * s or abs((q - c0) @ np.cross(up, fwd)) > 1.2 * s]
    for a_, b_ in zip(hem, hem[1:] + hem[:1]):
        if np.linalg.norm(b_ - a_) < 1.0:
            f.add(Cone(a_, b_, rf(config.fdm_pick(0.3, 0.5))), k=0.12)
    # drape grooves radiating down from the neck
    for a in np.radians(np.r_[-150:-30:16, 30:151:16]):
        pts = []
        for el in np.radians(np.linspace(55, 5, 6)):
            d = math.cos(el) * (math.sin(a) * np.cross(fwd, up) * -1 + math.cos(a) * fwd) + math.sin(el) * up
            q = f.surface_point(Pc((0, 0.4, 0.4)), d, t_max=9.0)
            if q is not None and (q - c0) @ nrm > 0.25 and np.linalg.norm(q - hc) > 2.9 * s:
                pts.append(q)
        if len(pts) > 2:
            for i, (p0, p1) in enumerate(zip(pts[:-1], pts[1:])):
                if np.linalg.norm(p1 - p0) < 1.6:
                    f.sub(Cone(p0, p1, (0.06 + 0.04 * i) * config.fdm_pick(1.0, 1.6)), k=0.1)
    if not config.FDM:  # stitch line above the hem
        for i in range(0, len(hem) - 1):
            q = hem[i] + nrm * 0.62
            q2 = f.surface_point(c0 + nrm * 0.62, _n(q - c0 - nrm * 0.62), t_max=8.0)
            if q2 is not None and np.linalg.norm(q2 - q) < 0.8:
                f.sub(Sphere(q2, 0.08), k=0.02)
    # hood: the folded rim of its opening as arcs over the top, and folds running into the point
    sd = np.cross(up, fwd)
    for beta, (a0, a1), r in ((38, (15, 165), 0.13), (62, (-10, 190), 0.16)):
        pts = []
        for a in np.radians(np.linspace(a0, a1, 11)):
            b = math.radians(beta)
            d = _n(-fwd * math.cos(b) + (sd * math.cos(a) * 1.5 + up * math.sin(a)) * math.sin(b))
            q = f.surface_point(hc, d, t_max=5.0)
            if q is not None:
                pts.append(q)
        for a_, b_ in zip(pts[:-1], pts[1:]):
            if np.linalg.norm(b_ - a_) < 1.2:
                f.sub(Cone(a_, b_, r * config.fdm_pick(1.0, 1.3)), k=0.1)
    for sg in (-1, 1):
        p0 = f.surface_point(hc, _n(-fwd + sd * sg * 0.6 - up * 0.45), t_max=5.0)
        p1 = f.surface_point(Pc((0, 1.6, -1.2)), _n(-fwd + sd * sg * 0.12), t_max=5.0)
        if p0 is not None and p1 is not None:
            f.sub(Cone(p0, p1, config.fdm_pick(0.12, 0.17)), k=0.12)


def robe_band(f, J, g):
    """Embroidered hem band: two raised borders, engraved stars and crescents between them."""
    pel = J["pelvis"]
    rf = config.r_feature
    z0, z1 = g + 2.3, g + 3.75
    o = (pel[0], pel[1] - 0.05)
    rings = []
    for z in (z0, z1):
        ring = []
        for th in np.linspace(0, 2 * math.pi, 96, endpoint=False):
            q = f.surface_point((o[0], o[1], z), (math.sin(th), -math.cos(th), 0.0), t_max=9.0)
            ring.append(q)
        rings.append(ring)
        for a_, b_ in zip(ring, ring[1:] + ring[:1]):
            if a_ is not None and b_ is not None and np.linalg.norm(b_ - a_) < 0.9:
                f.add(Cone(a_, b_, rf(config.fdm_pick(0.2, 0.42))), k=0.08)
    zm = (z0 + z1) / 2
    k = 0
    for i, th in enumerate(np.linspace(0, 2 * math.pi, 22, endpoint=False)):
        d = np.array([math.sin(th), -math.cos(th), 0.0])
        q = f.surface_point((o[0], o[1], zm), d, t_max=9.0)
        if q is None:
            continue
        n = grad(f, q)
        if abs(n[2]) > 0.6:
            continue
        if i % 2 == 0:
            f.sub(Star(q, n, UP, config.fdm_pick(0.48, 0.55), rf=0.45, t=0.3, below=config.fdm_pick(0.12, 0.2)), k=0.02)
        else:
            crescent(f, q, n, UP, config.fdm_pick(0.42, 0.5))
        k += 1
    return k


def belt_and_gear(f, J, s, waist):
    Rp = J["Rp"]
    rf = config.r_feature
    ax_up = Rp @ np.array([0, 0, 1.0])
    rr = config.fdm_pick(0.4, 0.62)
    ring = surface_ring(f, waist, ax_up, Rp @ np.array([0, -1.0, 0]), 0.3, n=56, out=rr * 0.5)
    if len(ring) > 10:
        if config.FDM:  # a plain cord: the twisted strands leave grooves under the FDM minimum
            for a_, b_ in zip(ring, ring[1:] + ring[:1]):
                f.add(Cone(a_, b_, rr), k=0.1)
        else:
            for op, q, k in rope_ops(ring + ring[:1], rr):
                f.apply(q, op, k)

    def at(ang, dz=0.0):
        a = math.radians(ang)
        d = Rp @ np.array([math.sin(a), -math.cos(a), 0.0])
        q = f.surface_point(waist - UP * dz, d, t_max=9.0)
        return q, d
    # knot at the front left, two tasselled cord ends
    q, d = at(34)
    if q is not None:
        kc = q + d * 0.25
        f.add(Ellipsoid(kc, np.array([0.62, 0.5, 0.55]), _basis(d, UP)), k=0.1)
        for j, (ox, ln) in enumerate(((-0.45, 4.6), (0.35, 3.5))):
            pts = [kc]
            for dz in np.linspace(0.7, ln, 5):
                a = math.radians(34 + ox * 12 + 4 * math.sin(dz))
                dd = Rp @ np.array([math.sin(a), -math.cos(a), 0.0])
                q2 = f.surface_point(waist - UP * dz, dd, t_max=9.0)
                if q2 is not None:
                    pts.append(q2 + dd * rr * 0.9)
            if len(pts) > 2:
                if config.FDM:
                    tube(f, pts, rr * 0.9, k=0.1)
                else:
                    for op, prim, k in rope_ops(pts, rr * 0.85, twist=2.6):
                        f.apply(prim, op, k)
                e = pts[-1]
                f.add(Cone(e, e - UP * 0.25, rr * 0.9, rr * 1.0), k=0.05)  # whipping
                f.add(Cone(e - UP * 0.3, e - UP * 1.15, rr * 0.85, rr * 1.15), k=0.1)  # tassel
                if not config.FDM:
                    for sgn in (-1, 0, 1):
                        side = np.cross(UP, d) * sgn * 0.3
                        f.sub(Cone(e - UP * 0.45 + side + d * rr, e - UP * 1.2 + side * 1.2 + d * rr * 1.1, 0.05), k=0.02)
    # scroll case at the back left
    q, d = at(150)
    if q is not None:
        rc_ = config.fdm_pick(0.62, 0.72)
        sd = np.cross(UP, d)
        axc = _n(-UP + d * 0.28 + sd * 0.38)
        top = q + d * (rc_ + 0.35) - UP * 0.7
        bot = top + axc * 4.6
        f.add(Cone(q + d * 0.1, top - axc * 0.2, rf(0.25)), k=0.06)  # cord loop to the belt
        f.add(Cone(top, bot, rc_), k=0.05)
        for e_, sg in ((top, -1), (bot, 1)):
            f.add(Cone(e_ - axc * sg * 0.75, e_ + axc * sg * 0.05, rc_ + 0.12), k=0.03)  # caps
        for t in (0.35, 0.65):
            f.add(Torus(lerp(top, bot, t), axc, rc_ - 0.05, rf(0.12)), k=0.03)
    # flap pouch at the back right
    q, d = at(-145, 0.2)
    if q is not None:
        M = _basis(UP, d)  # columns: side, out, up
        c = q + d * 0.55 - UP * 1.4
        f.add(Ellipsoid(c, np.array([1.0, 0.62, 1.05]), M[:, [0, 1, 2]]), k=0.12)
        f.add(Box(c + d * 0.38 + UP * 0.45, np.array([1.02, config.fdm_min(0.18, 0.5), 0.7]), 0.15, M), k=0.06)  # flap
        f.add(Sphere(c + d * 0.62 + UP * 0.0, rf(0.25)), k=0.04)  # toggle
        f.add(Box(q + d * 0.2 - UP * 0.2, np.array([0.38, config.fdm_min(0.2, 0.5), 0.6]), 0.1, M), k=0.06)  # loop strap
    # small potion flask on a cord at the front right
    q, d = at(-30)
    if q is not None:
        bc = q + d * 0.72 - UP * 2.1
        f.add(Sphere(bc, 0.78), k=0.1)
        f.add(Cone(bc + UP * 0.5, bc + UP * 1.35, rf(0.32), rf(0.3)), k=0.08)  # neck
        f.add(Torus(bc + UP * 1.3, UP, 0.32, rf(0.12)), k=0.03)  # lip
        f.add(Cone(bc + UP * 1.35, bc + UP * 1.75, rf(0.34), rf(0.36)), k=0.04)  # cork
        f.add(Cone(q + d * 0.15, bc + UP * 1.2 + d * 0.05, rf(0.16)), k=0.05)  # cord to the belt


def staff(f, J, B, T, rs, seed):
    rng = np.random.default_rng(seed + 3)
    sd = _n(T - B)
    u_ = _n(np.cross(sd, (0.3, 0.6, 0.1)))
    v_ = np.cross(sd, u_)
    Ls = float(np.linalg.norm(T - B))
    ts = np.linspace(0, Ls, 22)
    pts = [B + sd * t + u_ * 0.16 * math.sin(t * 0.55 + 0.4) + v_ * 0.13 * math.sin(t * 0.37 + 1.7) for t in ts]
    rad = [rs * (1.15 if i == 0 else 1.0 + 0.08 * math.sin(i * 1.7)) for i in range(len(pts))]
    tube(f, pts, rad, k=0.06)
    for t_ in (0.1, 0.27, 0.46, 0.7, 0.86):  # knots
        i = int(t_ * (len(pts) - 1))
        a = rng.uniform(0, 2 * math.pi)
        dr = u_ * math.cos(a) + v_ * math.sin(a)
        f.add(Ellipsoid(pts[i] + dr * rs * 0.3, (rs * 1.12, rs * 1.12, rs * 2.4), _basis(sd, dr)), k=0.25)
        if not config.FDM:
            f.sub(Sphere(pts[i] + dr * rs * 1.25, 0.16), k=0.06)  # knot hole
    for t_, a in ((0.38, 1.0), (0.6, 4.0)):  # twig stubs
        i = int(t_ * (len(pts) - 1))
        dr = u_ * math.cos(a) + v_ * math.sin(a)
        f.add(Cone(pts[i], pts[i] + dr * 0.9 + sd * 0.7, rs * 0.65, config.r_haft(0.34)), k=0.12)
    if not config.FDM:  # bark grooves twisting up the shaft
        for j in range(3):
            gp = []
            for i, p in enumerate(pts[1:-3]):
                a = j * 2.1 + i * 0.35
                gp.append(p + (u_ * math.cos(a) + v_ * math.sin(a)) * rad[i + 1] * 1.0)
            for a_, b_ in zip(gp[:-1], gp[1:]):
                f.sub(Cone(a_, b_, 0.06), k=0.03)
    # head: roots clutching a tall crystal
    cr_c = T + sd * 2.1
    f.add(Crystal(cr_c, sd, config.fdm_pick(0.68, 0.75), 1.0, 1.9, alpha=27, spin=10), k=0.02)
    for a, ln in ((0.9, 1.0), (3.6, 0.75)):  # smaller crystals budding from its foot
        dr = u_ * math.cos(a) + v_ * math.sin(a)
        f.add(Crystal(cr_c - sd * 0.6 + dr * 0.55, _n(sd + dr * 0.75), config.fdm_pick(0.3, 0.5), 0.3, ln * 0.5, alpha=30), k=0.02)
    f.add(Ellipsoid(T, (rs * 1.55, rs * 1.55, rs * 1.4), _basis(sd, (1, 0, 0))), k=0.2)
    for k_ in range(4):
        a = k_ * math.pi / 2 + 0.4 + 0.15 * math.sin(k_ * 2.3)
        dr = u_ * math.cos(a) + v_ * math.sin(a)
        claw = [T - sd * 0.6, T + dr * 1.0 + sd * 0.4, cr_c + dr * 1.4 - sd * 0.7, cr_c + dr * 1.15 + sd * 0.4,
                cr_c + dr * 0.72 + sd * (0.95 + 0.2 * k_)]
        rr = [rs * 0.8, rs * 0.7, config.r_haft(0.4), config.r_haft(0.36), config.r_feature(0.3)]
        tube(f, claw, config.fdm_pick(rr, [max(x, 0.5) for x in rr]), k=0.12)
        f.add(Sphere(claw[2], rr[2] * 1.25), k=0.08)  # knuckle
    # leather grip binding under the hand
    return sd


def base_vignette(f, H, seed):
    rf = config.r_feature
    # dropped scroll, half unrolled
    a = _n(np.array([1.0, 0.35, 0.0]))
    c = np.array([4.8, -6.6, H + 0.45])
    rr = config.fdm_pick(0.55, 0.65)
    f.add(Cone(c - a * 1.5, c + a * 1.5, rr), k=0.05)
    for sg in (-1, 1):
        f.add(Cone(c + a * sg * 1.5, c + a * sg * 1.75, rr * 0.55), k=0.05)  # rod ends
        f.add(Sphere(c + a * sg * 1.85, rf(0.28)), k=0.04)
    n_ = np.cross(UP, a)  # toward the base edge
    sh_t = config.fdm_min(0.42, 1.0)
    sheet_c = c - n_ * 1.45 + UP * (sh_t / 2 - rr - 0.05)
    f.add(Box(sheet_c, np.array([1.4, 1.2, sh_t / 2]), 0.12, np.stack([a, -n_, UP], 1)), k=0.15)
    f.add(Cone(sheet_c - n_ * 1.1 - a * 1.35, sheet_c - n_ * 1.1 + a * 1.35, rf(0.32)), k=0.08)  # curled far edge
    if not config.FDM:
        for i in range(4):  # lines of writing
            p0 = sheet_c - n_ * (0.75 - 0.38 * i) - a * 1.0 + UP * sh_t / 2
            f.sub(Cone(p0, p0 + a * (2.0 - 0.3 * (i % 2)), 0.05), k=0.02)
    # candle stub with drips in a dish
    cc = np.array([-7.6, 5.0, H - 0.1])
    f.add(Cone(cc, cc + UP * 0.45, 1.35, 1.45), k=0.1)
    f.add(Torus(cc + UP * 0.45, UP, 1.35, rf(0.25)), k=0.05)
    rc = 0.62
    f.add(Cone(cc + UP * 0.4, cc + UP * 2.6, rc, rc * 0.95), k=0.06)
    f.sub(Sphere(cc + UP * 3.15, 0.65), k=0.08)  # melted hollow top
    f.add(Cone(cc + UP * 2.45, cc + UP * 2.95, rf(0.14)), k=0.04)  # wick
    for i, ang in enumerate((0.4, 2.3, 4.4)):
        dd = np.array([math.cos(ang), math.sin(ang), 0.0])
        f.add(Cone(cc + UP * 2.55 + dd * rc * 0.9, cc + UP * (1.6 - 0.35 * i) + dd * rc * 0.95, rf(0.2), rf(0.24)), k=0.08)
    f.add(Ellipsoid(cc + UP * 0.5 + np.array([0.6, -0.3, 0]), (0.6, 0.45, 0.16)), k=0.1)  # wax puddle
    # mushrooms
    for i, (x, y, sz, tilt) in enumerate(((6.6, 6.2, 1.0, (0.2, 0.1)), (7.7, 4.9, 0.75, (0.3, -0.25)), (5.5, 7.4, 0.6, (-0.2, 0.3)))):
        b = np.array([x, y, H - 0.1])
        for op, prim, k in mushroom_ops(b, _n((tilt[0], tilt[1], 1.0)), s=sz * 1.3, cap=0.95, stem=1.25):
            f.apply(prim, op, k)


# ------------------------------------------------------------------ model
def build(seed=45):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.112, 0.117))
    p, g = pose(H)
    J = solve_pose(p)
    s = J["s"]
    hs, Rh, Rc, Rp = J["hs"], J["Rh"], J["Rc"], J["Rp"]
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    # torso without the ball deltoids (the mantle and sleeve caps shape the shoulders)
    ops = [o for o in torso_ops(J, belly=0.3, chest_mul=0.9)
           if not (isinstance(o[1], Sphere) and any(np.allclose(o[1].c, J[("sh", sx)]) for sx in (-1, 1)))]
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=0.8)
    hb, hd, P = natural_head_ops(J, hair=None, jaw=0.95, age=1.0, ears=True)
    face = old_face(J, P)
    must, must_det = moustache_ops(J, P)
    hair = hair_clumps(P, hs, rng, n=40, whorl=(0.0, 0.6, 2.3), fringe=False, length=(2.0, 3.2), r0=0.4, lift=0.12)
    hair.append(("add", Ellipsoid(P((0, 0.95, -1.25)), np.array([1.95, 1.35, 2.0]) * hs, Rh), 0.5))  # hair down the nape
    for sx in (-1, 1):
        hair.append(("add", Ellipsoid(P((sx * 1.5, 0.5, -1.75)), np.array([0.7, 0.95, 1.75]) * hs, Rh), 0.5))  # locks behind the ears
    hat, hat_tip = hat_ops(J, P)
    pel = J["pelvis"]
    waist = pel + Rp @ (np.array([0, 0, 1.3]) * s)
    folds = []
    for i in range(15):
        th = -math.pi + 2 * math.pi * (i + rng.uniform(-0.3, 0.3)) / 15
        if i % 2:
            folds.append((th, rng.uniform(0.1, 0.17), -rng.uniform(0.5, 0.8), rng.uniform(0.0, 4.0)))
        else:
            folds.append((th, rng.uniform(0.18, 0.3), rng.uniform(0.5, 0.85), rng.uniform(0.0, 5.0)))
    folds += [(math.radians(a), 0.14, -0.8, 1.0) for a in (-150, 165, 95, -95)]  # deep valleys at the back and sides
    robe = Robe((pel[0], pel[1] - 0.05, 0), 3.2 * s, 2.6 * s, waist[2] + 0.6, g, flare=0.2, folds=folds,
                pool=0.65, lift=config.fdm_pick(0.95, 1.1), back=0.6)
    man, hood, Pc, up_c, fwd_c = mantle(J)
    # ---- staff and hand
    rh = J[("hand", -1)]
    B = np.array([-6.0, -5.0, H - 0.2])
    sd = _n(rh - B)
    rs = config.r_haft(0.6)
    T = B + sd * ((J["crown"][2] + 3.3 - B[2]) / sd[2])
    bc = book_centre(J)
    bR = np.stack([_n(Rc @ np.array([0.05, -1.0, -0.12])), _n(Rc @ np.array([1.0, 0.05, 0.0])), np.zeros(3)], 1)
    bR[:, 2] = np.cross(bR[:, 0], bR[:, 1])
    lo = np.array([-R_top - 0.4, -R_top - 0.4, H - 1.0])
    hi = np.array([R_top + 0.4, R_top + 0.4, max(T[2] + 6.5, hat_tip[2] + 1.5)])
    f = Field(lo, hi, h)
    for op, q, k in ops:
        q.pad = max(q.pad, 2.5)
        f.apply(q, op, k)
    f.apply(robe, "add", 0.8)
    cloth_noise(f, J, seed, amp=0.06, cell=1.5, keep_clear=[(J["head"], 3.0 * hs)])
    # robe: gathers under the belt
    for x in np.linspace(-2.6, 2.6, config.fdm_pick(13, 7)):
        for side in (-1, 1):
            q = f.surface_point(waist - UP * 0.9 + Rp @ np.array([x, 0, 0]), Rp @ np.array([0, side * 1.0, 0]), t_max=6.0)
            if q is not None:
                f.sub(Cone(q + UP * 0.45, q - UP * (0.9 + 0.3 * abs(math.sin(x * 3))), 0.08, 0.04), k=0.04)
    INFO["band_motifs"] = robe_band(f, J, g)
    belt_and_gear(f, J, s, waist)  # before the sleeves, so the belt and its gear sit on the robe
    cuffs = make_sleeves(f, J, seed)
    f.apply(man, "add", 0.3)
    f.apply(hood, "add", 0.35)
    mantle_details(f, J, Pc, up_c, fwd_c)
    # ---- head, face, hair
    for op, q, k in hb + hd:
        q.pad = max(q.pad, 0.5)
        f.apply(q, op, k)
    for op, q, k in face + hair:
        f.apply(q, op, k)
    # strand grooves through the long hair at the back and sides
    for i, a in enumerate(np.linspace(-2.3, 2.3, 15)):
        pts = []
        for z in np.linspace(-0.3, -2.9, 6):
            d = Rh @ _n(np.array([math.sin(a), math.cos(a), 0.0]))
            q = f.surface_point(P((0, 0.4, z)), d, t_max=5.0)
            if q is not None:
                pts.append(q)
        for a_, b_ in zip(pts[:-1], pts[1:]):
            if np.linalg.norm(b_ - a_) < 1.2:
                f.sub(Cone(a_, b_, config.fdm_pick(0.07, 0.13)), k=0.04)
    # ---- beard: a mass from the jaw over the chest to below the belt, combed into strands
    chin = P((0, -2.0, -2.0))
    fy = _n(Rc @ np.array([0, -1.0, 0]) * np.array([1, 1, 0]))
    sideb = np.cross(UP, fy)
    zb = waist[2] - 0.6
    beard_ax = []
    n_b = 10
    for i in range(n_b):
        t = i / (n_b - 1)
        z = chin[2] + 0.3 - (chin[2] + 0.3 - zb) * t
        o = np.array([pel[0] + 0.2 * math.sin(t * 2.5), pel[1] - 0.6, z])
        q = chin if i == 0 else f.surface_point(o, fy, t_max=10.0)
        if q is None:
            continue
        w = (2.15 - 1.45 * t ** 1.2) * s
        dep = (1.05 - 0.4 * t) * s
        beard_ax.append((q, w, dep))
    Mb = np.stack([sideb, fy, UP], 1)
    for sx in (-1, 1):  # cheeks and jaw covered
        f.add(Ellipsoid(P((sx * 1.1, -1.45, -1.6)), np.array([0.6, 0.65, 0.95]) * hs, Rh), k=0.4)
    f.add(Ellipsoid(P((0, -1.9, -2.0)), np.array([1.0, 0.5, 0.7]) * hs, Rh), k=0.4)
    for i, (q, w, dep) in enumerate(beard_ax):
        if i == 0:
            continue
        f.add(Ellipsoid(q + fy * (dep * 0.4), (w, dep * (0.75 if i == 1 else 1.0), 1.2), Mb), k=0.7)
    for x0 in np.linspace(-1.15, 1.15, config.fdm_pick(11, 6)):  # strands over the cheeks and chin
        pts = []
        for t in np.linspace(0, 1, 5):
            loc = np.array([x0 * (1.15 - 0.3 * t), -1.45 - 0.5 * t - 0.25 * (1 - abs(x0)), -1.0 - 1.5 * t])
            q = f.surface_point(J["head"], _n(P(loc) - J["head"]), t_max=6.0)
            if q is not None:
                pts.append(q)
        for a_, b_ in zip(pts[:-1], pts[1:]):
            if np.linalg.norm(b_ - a_) < 1.2:
                f.sub(Cone(a_, b_, config.fdm_pick(0.07, 0.13)), k=0.03)
    for op, q, k in must:
        f.apply(q, op, k)
    m = len(beard_ax)
    lock_roots = []
    if m > 2:
        # three twisting locks at the end
        q, w, dep = beard_ax[-1]
        c_end = q + fy * dep * 0.45
        for j, (dx, ln, cu) in enumerate(((-0.55, 2.0, 0.3), (0.05, 2.7, -0.25), (0.6, 1.8, 0.35))):
            p0 = c_end + sideb * dx * w * 0.6 + UP * 0.4
            p1 = c_end + sideb * dx * w * 0.9 + fy * 0.15 - UP * ln * 0.55
            p2 = c_end + sideb * (dx * w * 0.8 + cu) + fy * 0.35 - UP * ln
            tube(f, [p0, p1, p2], [0.55 * s, 0.4 * s, rf(0.2 * s)], k=0.2)
            lock_roots.append((p0, p1, p2))
        # strand grooves converging downward, gently waving
        ng = config.fdm_pick(15, 7)
        for j, a0 in enumerate(np.linspace(-1.25, 1.25, ng)):
            pts = []
            for i, (q, w, dep) in enumerate(beard_ax):
                if i == 0:
                    continue
                t = i / (m - 1)
                a = a0 * (1 - 0.55 * t) + 0.12 * math.sin(4.5 * t + j * 1.3)
                d = _n(fy * math.cos(a) + sideb * math.sin(a) * 1.5)
                sp = f.surface_point(q + fy * dep * 0.45, d, t_max=4.0)
                if sp is not None:
                    pts.append(sp)
            for i, (a_, b_) in enumerate(zip(pts[:-1], pts[1:])):
                if np.linalg.norm(b_ - a_) < 1.8:
                    f.sub(Cone(a_, b_, config.fdm_pick(0.085, 0.15)), k=0.05)
        for p0, p1, p2 in lock_roots:  # one groove down each lock
            o = fy * config.fdm_pick(0.42, 0.45)
            f.sub(Cone(p0 + o * 1.1, p1 + o * 0.85, config.fdm_pick(0.07, 0.12)), k=0.04)
    for op, q, k in must_det:
        f.apply(q, op, k)
    for op, q, k in hat:
        f.apply(q, op, k)
    # ---- book under the left arm, fingers curled round its bottom
    book(f, bc, bR)
    Lb = Local(bc, bR)
    f.add(Cone(J[("wrist", 1)] - cuffs[1][1] * 0.8, Lb.p((0.6, 0.0, -1.8)), 0.58 * s, 0.66 * s), k=0.3)  # wrist to palm
    f.add(Lb.ell((0.6, 0.0, -2.05), (1.2, 0.95, 0.42)), k=0.25)  # palm under the book
    for i, x in enumerate((-0.05, 0.5, 1.05, 1.6)[:config.fdm_pick(4, 3)]):
        tube(f, [Lb.p((x, -0.75, -1.95)), Lb.p((x, -1.45, -1.55)), Lb.p((x + 0.05, -1.4, -0.85))], config.fdm_pick(0.27, 0.5), k=0.1)
        if not config.FDM:
            f.add(Sphere(Lb.p((x, -1.47, -1.55)), 0.3), k=0.04)  # finger joints
    f.add(Cone(Lb.p((0.0, 0.85, -1.9)), Lb.p((0.3, 1.25, -1.0)), 0.3, 0.27), k=0.12)  # thumb
    # ---- staff and the right hand round it
    staff(f, J, B, T, rs, seed)
    out = _n(np.array([-1.0, -0.3, 0.15]))
    for k_ in range(4):  # leather binding below the hand
        f.add(Torus(rh - sd * (1.35 + 0.42 * k_), sd + out * 0.12 * (-1) ** k_, rs - 0.05, rf(0.17)), k=0.04)
    f.add(Cone(rh - sd * 2.9 + out * rs, rh - sd * 4.2 + out * (rs + 0.25), rf(0.2), rf(0.18)), k=0.05)  # thong end
    cr_ = cuffs[-1]
    f.add(Cone(J[("wrist", -1)] - cr_[1] * 1.0, rh + out * 0.75 + cr_[1] * 0.1, 0.56 * s, 0.5 * s), k=0.2)  # wrist
    for op, q, k in grip_ops(rh, sd, out, rs, s=s * 0.92, thumb_end=1):
        f.apply(q, op, k)
    # ---- pointed shoes peeking out under the lifted hem
    for sx, (x, y, yaw) in ((1, (1.7, -4.9, 15)), (-1, (-1.75, -4.3, -20))):
        fw = np.array([math.sin(math.radians(yaw)), -math.cos(math.radians(yaw)), 0.0])
        c0 = np.array([x, y, H + 0.5])
        f.add(Ellipsoid(c0, (0.85, 1.3, 0.6), _basis((0, 0, 1), fw)), k=0.3)
        tube(f, [c0 + fw * 0.8, c0 + fw * 1.7 + np.array([0, 0, 0.1]), c0 + fw * 2.2 + np.array([0, 0, 0.55])],
             [0.6, 0.42, rf(0.3)], k=0.2)
    base_vignette(f, H, seed)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    INFO["crown"] = float(J["crown"][2] - H)
    base, _ = textured_base(D, "cobblestone", seed=seed)
    return base + m_body


def measure_height(m):
    """Crown of the skull above the base top (the hat rises well above it)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), INFO, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/wizard_mentor.py",
#  "items": [
#   {"id": "detail:wizard_mentor", "name": "Old Wizard", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/wizard_mentor.jpg", "hp": 40, "armor_class": 12, "challenge": 6.0, "stat_block": "Mage (SRD 5.1)", "engraved": "HP 40 (Mage)",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["urban"],
#     "features": ["beard", "hood", "long hair", "mantle", "moustache", "robe", "wizard hat"],
#     "gear": ["book", "candle", "crystal", "potion", "pouch", "scroll", "scroll case"],
#     "pose": ["leaning"],
#     "race": ["human"],
#     "role": ["wizard"],
#     "weapons": ["staff"]}}
#  ]}
# ///
