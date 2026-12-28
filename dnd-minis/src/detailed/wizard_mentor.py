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

from detailed.biped import lerp, tube
from detailed.canine import _basis, _n
from detailed.human import Union, surface_ring
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Local, Prim, Sphere

META = {"name": "Old Wizard", "diam": 25.0, "size": "M", "height": 31.0, "color": (128, 124, 140)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "wizard",
        "weapons": ["staff"], "gear": ["book", "crystal", "scroll case", "pouch", "potion", "scroll", "candle"],
        "armor": "none", "features": ["wizard hat", "long hair", "moustache", "beard", "robe", "mantle", "hood"],
        "pose": "leaning"}
INFO = {}


def build():
    return rustmodel.build("wizard_mentor", INFO)  # dnd-models/src/models/wizard_mentor.rs


# used by other Python models
UP = np.array([0, 0, 1.0])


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


def measure_height(m):
    """Crown of the skull above the base top (the hat rises well above it)."""
    return INFO.get("crown")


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
