"""Reef Shark (new monster), Medium, 25 mm base: a reef shark breaching from the sea, its front half
arching up out of the water with jaws open, the rest of the body and tail still under a surface of
ripples, foam and splash.

Body: one seamless form swept along a Catmull-Rom spline with a changing section (long, overlapping
sections at every sample, so no rings show between them) (as the Crocodile
and Giant Lizard), rolled a little along its length so the breach twists: a pointed, flattened
snout, a broad head, a torpedo body. The mouth sits under the head, set back from the snout tip,
open, with two rows of small teeth in each jaw raked inward and shorter toward the corners; the eyes sit
forward near the snout, five separate gill slits behind the mouth, nostrils under the snout, and a stippled
skin texture on the back only, so the darker back reads apart from the smooth pale belly
(countershading). Fins (`Fin`): flat airfoil plates, thickest near the leading edge and thinning to
a sharp trailing edge: a tall dorsal with a curved leading edge and a falcate (concave) trailing
edge, two falcate pectorals swept back and angled down, a small second dorsal and an anal fin near the waterline, and the
tail fin's upper lobe cutting the surface behind.

Water: the base is the sea surface: a raised disc with wavering ripple rings, turbulent foam
round the exit point, sheets of water peeling away from the body and curling outward, spray
droplets on thin stems, a wake behind, a reef rock with brain coral and branching coral breaking
the surface, and a small fish leaping out of the splash.

Engraved HP 22 (SRD 5.1 Reef Shark).

Conventions: millimetres, Z up, the shark faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Func, Noise3, Sphere, field_from_ops, rot_matrix
from detailed.canine import _n
from detailed.imp import _Cyl

META = {"name": "Reef Shark", "diam": 25.0, "size": "M", "height": 18.0, "color": (128, 138, 148)}
TAGS = {"category": "monster", "race": "reef shark", "creature_type": "beast", "role": "predator",
        "weapons": ["bite"], "gear": [], "armor": "none",
        "features": ["fins", "teeth", "gill slits", "water", "splash", "coral", "fish"],
        "pose": "breaching"}
CTRL = [(-0.5, -8.5, 15.5), (-0.35, -6.3, 13.6), (-0.15, -3.8, 11.0), (0.0, -1.7, 7.8), (0.2, 0.5, 4.8),
        (0.5, 3.3, 2.5), (0.9, 6.6, 1.4)]
WATER = 2.4  # sea surface above the base top
ROLL = 16.0  # degrees of roll from snout to tail (the twist of the breach)


def catmull(ctrl, n=220):
    P = np.asarray(ctrl, float)
    C = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    pts = []
    for i in range(1, len(C) - 2):
        p0, p1, p2, p3 = C[i - 1], C[i], C[i + 1], C[i + 2]
        for t in np.linspace(0, 1, 30, endpoint=False):
            t2, t3 = t * t, t * t * t
            pts.append(0.5 * (2 * p1 + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2 + (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    pts.append(P[-1])
    pts = np.asarray(pts)
    s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(pts, axis=0), axis=1))])
    si = np.linspace(0, s[-1], n)
    return np.stack([np.interp(si, s, pts[:, k]) for k in range(3)], 1), si / s[-1]


def profile(u):
    """Half width and half height of the body section at u (0 snout tip, 1 tail end)."""
    k = np.array([(0.0, config.fdm_pick(0.45, 0.62), config.fdm_pick(0.35, 0.52)), (0.03, 0.95, 0.6), (0.07, 1.45, 0.95), (0.13, 1.9, 1.45),
                  (0.2, 2.2, 1.9), (0.35, 2.4, 2.3), (0.6, 2.2, 2.1), (0.85, 1.6, 1.6), (1.0, 1.0, 1.0)])
    return float(np.interp(u, k[:, 0], k[:, 1])), float(np.interp(u, k[:, 0], k[:, 2]))


def frame_at(t, roll=0.0):
    """Columns: x (the shark's left), y (along the body toward the tail), z (dorsal)."""
    t = _n(t)
    x = _n(np.cross(t, (0, 0, 1.0)))
    z = np.cross(x, t)
    a = math.radians(roll)
    x, z = math.cos(a) * x + math.sin(a) * z, -math.sin(a) * x + math.cos(a) * z
    return np.stack([x, t, z], 1)


def _poly_sd(c, s, P):
    """Signed 2D distance from (c, s) to the closed polygon P (negative inside)."""
    d2 = np.full(c.shape, np.inf, np.float64)
    inside = np.zeros(c.shape, bool)
    for i in range(len(P)):
        a, b = P[i], P[(i + 1) % len(P)]
        e = b - a
        wc, ws = c - a[0], s - a[1]
        t = np.clip((wc * e[0] + ws * e[1]) / float(e @ e), 0.0, 1.0)
        d2 = np.minimum(d2, (wc - e[0] * t) ** 2 + (ws - e[1] * t) ** 2)
        cross = ((a[1] > s) != (b[1] > s)) & (c < e[0] * (s - a[1]) / (e[1] + 1e-12) + a[0])
        inside ^= cross
    return np.sqrt(d2) * np.where(inside, -1.0, 1.0)


class Fin(Func):
    """A flat airfoil plate: outline `poly` [(c, s), ...] in the plane spanned by the chord axis ec
    (leading edge toward -c) and the span axis es, through origin o. The half thickness grows from
    t_min at the outline to t_max over `fall` mm inside it and thins toward the trailing edge; the
    plate bends along its normal by `bend` (mm) at the top of the span."""

    def __init__(self, o, ec, es, poly, t_max, t_min, fall=1.0, bend=0.0):
        self.o = np.asarray(o, float)
        self.ec = _n(ec)
        es = np.asarray(es, float)
        self.es = _n(es - self.ec * (es @ self.ec))
        self.nv = np.cross(self.ec, self.es)
        self.P = np.asarray(poly, float)
        self.t_max, self.t_min, self.fall, self.bend = float(t_max), float(t_min), float(fall), float(bend)
        self.smax = max(float(self.P[:, 1].max()), 1e-6)
        self.c0, self.c1 = float(self.P[:, 0].min()), float(self.P[:, 0].max())
        p3 = self.o + self.P[:, :1] * self.ec + self.P[:, 1:2] * self.es
        ext = self.t_max + abs(self.bend) + 0.3
        super().__init__(self._d, p3.min(0) - ext, p3.max(0) + ext)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        dx, dy, dz = X - self.o[0], Y - self.o[1], Z - self.o[2]
        c = dx * self.ec[0] + dy * self.ec[1] + dz * self.ec[2]
        s = dx * self.es[0] + dy * self.es[1] + dz * self.es[2]
        w = dx * self.nv[0] + dy * self.nv[1] + dz * self.nv[2]
        w = w - self.bend * np.clip(s / self.smax, 0.0, 1.0) ** 2
        d2 = _poly_sd(c, s, self.P)
        cn = np.clip((c - self.c0) / (self.c1 - self.c0 + 1e-9), 0.0, 1.0)
        q = np.clip(-d2 / self.fall, 0.0, 1.0)
        prof = (1.0 - (1.0 - q) ** 2) * (1.0 - 0.5 * cn)
        r = self.t_min  # fully rounded rim
        qx = d2 + r
        qy = np.abs(w) - (self.t_min + (self.t_max - self.t_min) * prof) + r
        out = np.minimum(np.maximum(qx, qy), 0.0) + np.sqrt(np.maximum(qx, 0) ** 2 + np.maximum(qy, 0) ** 2) - r
        return (out * 0.85).astype(np.float32)


def _smooth(e0, e1, x):
    t = np.clip((x - e0) / (e1 - e0), 0.0, 1.0)
    return t * t * (3 - 2 * t)


def build(seed=22):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.08, 0.09))
    rh, rf = config.r_haft, config.r_feature
    pts, u = catmull([(x, y, H + z) for x, y, z in CTRL])
    tang = np.gradient(pts, axis=0)
    FR = [frame_at(tang[i], ROLL * u[i]) for i in range(len(pts))]
    ops = []
    for i in range(len(pts)):
        w, hh = profile(u[i])
        hl = 0.4 + 1.1 * _smooth(0.02, 0.2, u[i])  # long, overlapping sections: no rings between them
        ops.append(("add", Ellipsoid(pts[i], (w, hl, hh), FR[i]), 0.15 if u[i] < 0.1 else 0.5))
    # ---- fins: airfoil plates
    t_min, t_max = config.fdm_pick(0.4, 0.7), config.fdm_pick(0.6, 0.9)

    def fin_at(uu, side, poly, lat=0.0, sink=0.85, tilt=(0.0, 0.0), scale=1.0, **kw):
        i = int(uu * (len(pts) - 1))
        R = FR[i]
        w, hh = profile(u[i])
        o = pts[i] + R[:, 2] * side * hh * sink + R[:, 0] * lat * w
        es = R[:, 2] * side + R[:, 0] * tilt[0] + R[:, 1] * tilt[1]
        P = np.asarray(poly, float) * scale
        return Fin(o, R[:, 1], es, P, t_max, t_min, **kw)

    DORSAL = [(-1.9, -0.4), (-1.3, 1.3), (-0.4, 2.7), (0.6, 3.6), (1.9, 3.95), (1.2, 3.0), (0.8, 1.9),
              (0.9, 0.9), (1.6, 0.3), (1.3, -0.4)]
    ops.append(("add", fin_at(0.38, 1, DORSAL, fall=1.2), 0.3))
    SMALL = [(-0.7, -0.3), (-0.45, 0.5), (0.0, 1.05), (0.75, 1.25), (0.45, 0.6), (0.85, 0.0), (0.75, -0.3)]
    ops.append(("add", fin_at(0.76, 1, SMALL, fall=0.5), 0.2))  # second dorsal
    ops.append(("add", fin_at(0.70, -1, SMALL, scale=1.1, fall=0.5), 0.2))  # anal fin
    PECT = [(-0.9, -0.3), (-0.65, 1.2), (0.1, 2.4), (1.1, 3.3), (2.3, 3.75), (1.75, 2.8), (1.45, 1.7),
            (1.5, 0.7), (1.8, -0.3)]
    i_p = int(0.24 * (len(pts) - 1))
    Rp = FR[i_p]
    wp, hp = profile(u[i_p])
    for sx in (-1, 1):
        o = pts[i_p] + Rp[:, 0] * sx * wp * 0.7 - Rp[:, 2] * hp * 0.45
        es = Rp[:, 0] * sx - Rp[:, 2] * 0.28 + Rp[:, 1] * 0.55  # swept back and angled down
        ops.append(("add", Fin(o, Rp[:, 1], es, PECT, t_max, t_min, fall=1.0, bend=-0.25), 0.3))
    # tail fin: upper lobe cutting the surface behind
    TAIL = [(-1.1, -0.6), (-0.7, 1.4), (0.1, 2.9), (0.9, 4.0), (0.75, 2.8), (0.95, 1.5), (1.4, 0.3), (1.2, -0.6)]
    tb = pts[-1]
    ops.append(("add", Fin(tb + np.array([0, -0.2, 0.3]), (0, 1.0, 0), (0, 0.45, 0.9), TAIL, t_max, t_min,
                           fall=0.8), 0.3))
    f = field_from_ops(ops, h, pad=1.6)
    # ---- head: mouth under the head with two rows of teeth per jaw, eyes, nostrils, gills
    im = int(0.1 * (len(pts) - 1))
    Rh = FR[im]
    hx, hy, hz = Rh[:, 0], Rh[:, 1], Rh[:, 2]
    w, hh = profile(u[im])
    mouth = pts[im] - hz * hh * 0.75
    mw, ml = w * 0.72, 0.95
    f.add(Ellipsoid(mouth - hz * 0.55 + hy * 0.35, (w * 0.8, 1.15, 0.5), Rh @ rot_matrix(-30, 0, 0)), k=0.35)  # lower jaw
    f.sub(Ellipsoid(mouth, (mw, ml, config.fdm_pick(0.55, 0.6)), Rh @ rot_matrix(-22, 0, 0)), k=0.15)
    rows = ((0.32, -1, 1.0, 0.5), (0.3, -1, 0.78, 0.38), (-0.3, 1, 1.0, 0.45), (-0.28, 1, 0.78, 0.34))
    for zo, sg, scale, ln in (rows if not config.FDM else rows[::2]):  # FDM: outer rows only
        n_t = 9 if scale == 1.0 else 7
        for k in range(n_t):
            a = math.radians(-78 + 156 * k / (n_t - 1))
            q = mouth + hx * mw * 0.92 * scale * math.sin(a) - hy * ml * 0.92 * scale * math.cos(a) + hz * zo
            inward = -(hx * math.sin(a) - hy * math.cos(a))  # toward the middle of the mouth
            ln2 = ln * (0.75 + 0.25 * math.cos(a))  # shorter toward the corners
            f.add(Cone(q, q + (hz * sg + inward * 0.35) * ln2 * config.fdm_pick(0.8, 1.0), config.fdm_pick(rf(0.17), 0.62), rf(0.07)), k=0.03)
    ie = int(0.05 * (len(pts) - 1))
    Re = FR[ie]
    we, he = profile(u[ie])
    for sx in (-1, 1):
        e = pts[ie] + Re[:, 0] * sx * (we - 0.22) + Re[:, 2] * he * 0.2
        f.add(Sphere(e, 0.27), k=0.12)
        f.sub(Sphere(pts[3] + hx * sx * 0.35 - hz * 0.25, 0.14), k=0.02)  # nostril
        for g in range(5):  # gill slits: wide, shallow grooves (a narrow groove measures as a thin wall)
            ig = int((0.135 + config.fdm_pick(0.022, 0.016) * g) * (len(pts) - 1))  # spaced so they read as separate slits  # in front of the pectoral fin root
            Rg = FR[ig]
            wg, hg = profile(u[ig])
            c = pts[ig] + Rg[:, 0] * sx * (wg + config.fdm_pick(0.1, 0.2)) + Rg[:, 2] * 0.25
            r = config.fdm_pick(0.3, 0.45)
            f.sub(Cone(c - Rg[:, 2] * 0.9 + Rg[:, 1] * 0.1, c + Rg[:, 2] * 0.55 - Rg[:, 1] * 0.1, r), k=0.03)
    # ---- countershading: stippled skin on the back, smooth belly
    idx = np.nonzero(np.abs(f.d) < 0.3)
    P = f.lo + f.h * np.stack(idx, 1)
    dist, j = cKDTree(pts).query(P)
    Zax = np.array([R[:, 2] for R in FR])
    prof = np.array([profile(x) for x in u])
    dz = np.einsum("ij,ij->i", P - pts[j], Zax[j])
    on_body = dist < prof[j].max(1) + 0.35
    wgt = _smooth(-0.3, 0.3, dz + prof[j, 1] * 0.12) * on_body * _smooth(0.04, 0.1, u[j])
    gr = np.zeros(len(P))
    for ax in range(3):  # local gradient of the (smooth-union-flattened) field, to set the true relief
        lo_i, hi_i = [np.array(i) for i in idx], [np.array(i) for i in idx]
        lo_i[ax] = np.clip(lo_i[ax] - 1, 0, f.d.shape[ax] - 1)
        hi_i[ax] = np.clip(hi_i[ax] + 1, 0, f.d.shape[ax] - 1)
        gr += ((f.d[tuple(hi_i)] - f.d[tuple(lo_i)]) / (2 * f.h)) ** 2
    gr = np.clip(np.sqrt(gr), 0.15, 1.0)
    nz = Noise3(config.fdm_pick(0.22, 0.4), seed + 5)(P[:, 0], P[:, 1], P[:, 2])
    f.d[idx] += (wgt * gr * config.fdm_pick(0.035, 0.07) * nz).astype(np.float32)
    # ---- clip the body under the water (the sea surface hides the rest)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H + WATER - 0.4) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    # ---- sea surface
    top = H + WATER
    gops = [("add", _Cyl(np.array([0, 0, H + WATER / 2 - 0.2]), np.array([0, 0, 1.0]), 11.4, WATER / 2 + 0.2, 0.6), 0.0)]
    exit_c = np.array([0.3, 2.2, top])
    rng = np.random.default_rng(seed)
    for r in (5.6, 7.6, 9.6):  # wavering ripple rings
        ph = rng.uniform(0, 2 * math.pi)
        ring = [exit_c + np.array([r * (1 + 0.05 * math.sin(3 * a + ph)) * math.cos(a),
                                   r * 0.9 * (1 + 0.05 * math.sin(3 * a + ph)) * math.sin(a), -0.1])
                for a in np.linspace(0, 2 * math.pi, 41)]
        for p0, p1 in zip(ring[:-1], ring[1:]):
            gops.append(("add", Cone(p0, p1, config.fdm_pick(0.25, 0.4)), 0.15))
    for k in range(90):  # turbulent foam round the exit point
        a = rng.uniform(0, 2 * math.pi)
        r = 2.4 + 3.2 * rng.random() ** 1.6
        rr = rng.uniform(0.25, 0.5) * (1.2 - 0.3 * (r - 2.4) / 3.2)
        gops.append(("add", Sphere(exit_c + np.array([r * math.cos(a), r * 0.9 * math.sin(a), -0.15]),
                                   max(rr, config.fdm_pick(0.25, 0.35))), 0.2))
    PETAL = [(-1.15, -0.4), (-1.05, 1.0), (-0.65, 2.0), (0.0, 2.6), (0.6, 2.1), (1.0, 1.1), (1.15, -0.4)]
    tips = []
    n_sh = 9
    for k in range(n_sh):  # sheets of water peeling off the body and curling outward
        a = 2 * math.pi * k / n_sh + rng.uniform(-0.12, 0.12)
        rad = np.array([math.cos(a), math.sin(a), 0.0])
        tan = np.array([-math.sin(a), math.cos(a), 0.0])
        es = rad * 0.6 + np.array([0, 0, 0.8])
        o = exit_c + np.array([2.4 * math.cos(a), 2.15 * math.sin(a), -0.3])
        sc = rng.uniform(0.8, 1.15) * (1.15 if math.sin(a) < 0 else 0.95)
        gops.append(("add", Fin(o, tan, es, np.asarray(PETAL) * (sc * 1.35, sc * 1.45), config.fdm_pick(0.5, 0.6),
                                config.fdm_pick(0.4, 0.5), fall=0.7, bend=0.9 * sc), 0.25))
        tips.append((o + _n(es) * 3.6 * sc + rad * 1.3 * sc, rad))
    for k, (tp, rad) in enumerate(tips):  # spray droplets on thin stems
        for j2 in range(1 if k % 2 == 0 else 0):
            d = _n(rad * 0.8 + np.array([0, 0, 1.0]) + rng.uniform(-0.3, 0.3, 3))
            q = tp + d * rng.uniform(0.8, 1.3)
            gops.append(("add", Cone(tp - d * 0.3, q, rh(0.3), rh(0.3)), 0.15))
            gops.append(("add", Cone(q, q + d * 0.5, rh(0.42), rh(0.3)), 0.15))  # teardrop droplet
    for t in np.linspace(0, 1, 6):  # wake behind the tail
        c = np.array([0.0, 6.0 + 3.0 * t, top])
        for sx in (-1, 1):
            gops.append(("add", Ellipsoid(c + np.array([sx * (0.8 + 1.6 * t), 0, 0]), (0.6, 0.9, 0.35)), 0.3))
    # reef rock with brain coral and branching coral, breaking the surface (back left)
    rc = np.array([-7.0, 4.6, top])
    for k in range(5):
        a = 2 * math.pi * k / 5
        gops.append(("add", Ellipsoid(rc + np.array([1.3 * math.cos(a), 1.1 * math.sin(a), 0.3]),
                                      (1.6, 1.4, 1.1), rot_matrix(0, 0, math.degrees(a))), 0.6))
    brain_c = rc + np.array([0.5, 0.2, 1.4])
    brain = Sphere(brain_c, 1.5)
    amp = config.fdm_pick(0.12, 0.18)
    gops.append(("add", Func(lambda X, Y, Z: brain(X, Y, Z) + amp * np.sin(4.0 * (X - brain_c[0]) + 2.5 * np.sin(3.0 * (Y - brain_c[1])))
                             * np.cos(3.2 * (Y - brain_c[1])), brain_c - 1.8, brain_c + 1.8), 0.3))
    for k, (ang, el, ln) in enumerate(((150, 60, 2.6), (210, 70, 3.1), (260, 55, 2.4))):
        b0 = rc + np.array([-0.6, -0.2, 1.0])
        d = np.array([math.cos(math.radians(ang)) * math.cos(math.radians(el)),
                      math.sin(math.radians(ang)) * math.cos(math.radians(el)), math.sin(math.radians(el))])
        b1 = b0 + d * ln
        gops.append(("add", Cone(b0, b1, rh(0.55), rh(0.45)), 0.2))
        d2 = _n(d + np.array([0.5 * math.cos(math.radians(ang + 90)), 0.5 * math.sin(math.radians(ang + 90)), 0.2]))
        gops.append(("add", Cone(b0 + d * ln * 0.55, b0 + d * ln * 0.55 + d2 * 1.3, rh(0.45)), 0.15))
    # a small fish leaping out of the splash (front right), its tail still in a column of water
    hd = _n(np.array([0.55, -0.6, 0.55]))
    fc = np.array([4.4, -1.6, top + 2.2])
    Rf = np.stack([_n(np.cross(hd, (0, 0, 1.0))), hd, np.cross(_n(np.cross(hd, (0, 0, 1.0))), hd)], 1)
    gops.append(("add", Ellipsoid(fc, (config.fdm_pick(0.42, 0.55), 1.3, 0.6), Rf), 0.0))
    te = fc - hd * 1.2
    for sg in (-1, 1):
        gops.append(("add", Cone(te, te - hd * 0.8 + Rf[:, 2] * sg * 0.55, rh(0.3), rh(0.3)), 0.15))
    gops.append(("add", Cone(np.array([te[0] + 0.2, te[1] + 0.3, top - 0.2]), te + hd * 0.1, 0.8, rh(0.35)), 0.3))
    for sx in (-1, 1):
        gops.append(("add", Sphere(fc + hd * 0.8 + Rf[:, 0] * sx * 0.32 + Rf[:, 2] * 0.12, 0.2), 0.05))
    gf = field_from_ops(gops, config.vox(0.08), pad=0.6)
    gf.d = np.maximum(gf.d, (H - 0.6) - np.broadcast_to(gf.grid()[2], gf.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    return base + gf.to_manifold() + m_body


def measure_height(m):
    """Top of the snout above the base top."""
    return float(m.bounding_box()[5] - base_dims(META["diam"])[1])


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/reef_shark.py",
#  "items": [
#   {"id": "detail:reef_shark", "name": "Reef Shark", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 18.0, "preview": "dnd-minis/previews/detail/reef_shark.jpg", "hp": 22, "armor_class": 12, "challenge": 0.5, "stat_block": "Reef Shark (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["water"],
#     "features": ["coral", "fins", "fish", "gill slits", "splash", "teeth", "water"],
#     "pose": ["breaching"],
#     "race": ["reef shark"],
#     "role": ["predator"],
#     "weapons": ["bite"]}}
#  ]}
# ///
