"""Giant Poisonous Snake: a pit viper coiled on a rocky floor, neck drawn back in an S, jaws open to strike.

The body lies in a flat coil of just over one turn that spirals inward; the neck rises from the
inner end through the middle of the coil in a cocked S curve, and the wedge-shaped head leans forward over the
front of the base with the jaws gaping about 70 degrees. Scales follow the body: keeled dorsal scales on an
offset (diamond) lattice that overlap toward the tail, and broad transverse ventral scutes on the belly where
it shows on the raised neck. The head has swollen venom-gland cheeks, raised supraocular plates over the eyes
(vertical slit pupils), heat pits and nostrils, supralabial plates along the lips, two hinged fangs erected for the
strike, a tongue sheath and glottis on the floor of the mouth. The trunk is one swept elliptical section with a flat
belly (_Sweep) and the head one lofted spade. The tail rises
from the outer end of the coil with a five-segment rattle. Pebbles and a bleached rodent skull on the base."""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Noise3, OpList, Sphere, rot_matrix
from detailed.imp import _Limb
from detailed.kobold import catmull

META = {"name": "Giant Poisonous Snake", "diam": 25.0, "size": "M", "height": 16.1, "color": (128, 118, 70)}
TAGS = {"category": "monster", "race": "giant poisonous snake", "creature_type": "beast", "role": "animal",
        "weapons": [], "gear": ["skull", "pebbles"], "armor": "none", "features": ["open mouth", "fangs", "tail",
        "scales"], "pose": "coiled"}


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _ss(a, b, x):
    t = np.clip((x - a) / (b - a), 0.0, 1.0)
    return t * t * (3 - 2 * t)


def _resample(path, step):
    d = np.linalg.norm(np.diff(path, axis=0), axis=1)
    s = np.concatenate([[0], np.cumsum(d)])
    t = np.arange(0, s[-1], step)
    t = np.append(t, s[-1])
    return np.stack([np.interp(t, s, path[:, i]) for i in range(3)], 1), t


def _frames(pts):
    """Parallel-transport frames (tangent, up, side) along a polyline starting with up = +Z."""
    T = np.array([_n(pts[min(i + 1, len(pts) - 1)] - pts[max(i - 1, 0)]) for i in range(len(pts))])
    U = [_n(np.array([0, 0, 1.0]) - T[0][2] * T[0])]
    for i in range(1, len(pts)):
        U.append(_n(U[-1] - np.dot(U[-1], T[i]) * T[i]))
    U = np.array(U)
    S = np.cross(U, T)
    return T, U, S


class _Sweep(Func):
    """Body section swept along the polyline P[i0:i1+1] with frames (T, U, S): an ellipse of half-width
    radius * wf (along S) and half-height radius * hf (along U), its belly cut flat at -belly * half-height
    with a rounded edge. The hard union of the segment pieces, so the trunk is one smooth surface with no
    bead at every sample (a chain of separately blended round cones leaves a ring each 0.25 mm)."""

    def __init__(self, P, T, U, S, rs, i0, i1, wf=1.14, hf=0.9, belly=0.74):
        self.P, self.T, self.U, self.S = P[i0:i1 + 1], T[i0:i1 + 1], U[i0:i1 + 1], S[i0:i1 + 1]
        self.r = np.asarray(rs[i0:i1 + 1], float)
        self.wf, self.hf, self.belly = wf, hf, belly
        m = float(self.r.max()) * max(wf, hf) + 0.15
        super().__init__(self._d, self.P.min(0) - m, self.P.max(0) + m)

    def _d(self, X, Y, Z):
        d = None
        for i in range(len(self.P) - 1):
            a, b = self.P[i], self.P[i + 1]
            ba = b - a
            L2 = float(ba @ ba) + 1e-12
            px, py, pz = X - a[0], Y - a[1], Z - a[2]
            t0 = (px * ba[0] + py * ba[1] + pz * ba[2]) / L2
            t = np.clip(t0, 0.0, 1.0)
            ao = (t0 - t) * math.sqrt(L2)         # overshoot past the segment ends: closes the piece in a cap
            qx, qy, qz = px - ba[0] * t, py - ba[1] * t, pz - ba[2] * t
            u_ = self.U[i] + (self.U[i + 1] - self.U[i]) * 0.5
            s_ = self.S[i] + (self.S[i + 1] - self.S[i]) * 0.5
            r = self.r[i] + (self.r[i + 1] - self.r[i]) * t
            w, hh = r * self.wf, r * self.hf
            uu = qx * s_[0] + qy * s_[1] + qz * s_[2]
            vv = qx * u_[0] + qy * u_[1] + qz * u_[2]
            # the ellipse pinched slightly toward the spine: a low vertebral ridge, as in a heavy viper
            ridge = 1.0 + 0.06 * np.exp(-(uu / (0.35 * w)) ** 2) * (vv > 0)
            de = (np.sqrt((uu / w) ** 2 + (vv / (hh * ridge)) ** 2 + (ao / r) ** 2) - 1.0) * np.minimum(w, hh)
            bk = 0.25 * r
            bp = -(vv + self.belly * hh)
            hb = np.clip(0.5 - 0.5 * (bp - de) / bk, 0.0, 1.0)     # smooth max (rounded belly edge)
            de = de * hb + bp * (1 - hb) + bk * hb * (1 - hb)
            d = de if d is None else np.minimum(d, de)
        return d


# ------------------------------------------------------------------ body path
def body_path(H):
    """Dense centre line from the rattle (s = 0) to the back of the head, plus the radius profile."""
    ctrl = []
    # tail: rising from the outer end of the coil, rattle held up behind the body
    ctrl += [(2.5, 9.5, H + 3.1), (4.4, 9.0, H + 2.5), (6.4, 7.7, H + 1.7)]
    # flat coil, outer ring -> inner ring (counter-clockwise seen from above), lying on the floor
    a0 = math.radians(52)
    n = 18
    for j in range(n + 1):
        t = j / n
        a = a0 - t * math.radians(380)     # clockwise from above: right flank, front, left flank, back, in
        r = 9.4 - 4.0 * t
        z = H + 1.2 + 0.25 * t
        ctrl.append((r * math.cos(a), r * math.sin(a), z))
    # neck: rising from the inner end of the coil through the middle, cocked back in an S
    end = np.array(ctrl[-1])
    ctrl += [(end[0] * 0.55, end[1] * 0.55 + 0.4, H + 3.6), (0.2, 2.2, H + 7.0), (0.4, 2.8, H + 10.4),
             (0.3, 1.6, H + 13.2), (0.1, -0.4, H + 14.6), (0.0, -2.0, H + 14.7)]
    dense = catmull(ctrl, 10)
    P, s = _resample(dense, 0.25)
    L = s[-1]

    def radius(sv):
        sv = np.asarray(sv, float)
        tail = 0.56 + 0.84 * _ss(0.0, 20.0, sv)                         # slim tail tapering over a long run
        body = 0.24 * _ss(16.0, 30.0, sv) * (1 - _ss(36.0, L - 12.0, sv))  # heavy mid-body
        neck = -0.5 * _ss(L - 26.0, L - 6.0, sv)                      # slimmer neck, still carrying the head
        head = 0.12 * _ss(L - 2.0, L, sv)                             # flaring into the jaw
        return tail + body + neck + head
    return P, s, radius


# ------------------------------------------------------------------ head
def head_frame(P, gape_deg):
    fwd = _n(np.array([0.0, -1.0, -0.28]))
    up = _n(np.array([0, 0, 1.0]) - fwd[2] * fwd)
    side = np.cross(up, fwd)                 # snake's left
    return fwd, up, side


def head_ops(c, fwd, up, side, gape):
    """Viper head at hinge point c. Returns (body ops, detail ops, info)."""
    rf = config.r_feature
    body, det = [], []
    ga = math.radians(gape * 0.42)           # upper jaw rotation (the skull tilts up a little)
    gb = math.radians(gape * 0.58)           # lower jaw rotation

    def rot(axis, ang, v):
        axis = _n(axis)
        return (v * math.cos(ang) + np.cross(axis, v) * math.sin(ang) + axis * np.dot(axis, v) * (1 - math.cos(ang)))
    uf, uu = rot(side, -ga, fwd), rot(side, -ga, up)     # upper jaw frame (pitched up)
    lf, lu = rot(side, gb, fwd), rot(side, gb, up)       # lower jaw frame (pitched down)
    Ru = np.stack([side, uu, uf], 1)
    Rl = np.stack([side, lu, lf], 1)
    U = lambda q: c + Ru @ np.asarray(q, float)          # (side, up, fwd) in the upper-jaw frame
    Lw = lambda q: c + Rl @ np.asarray(q, float)

    # upper head: one lofted section from the occiput to the snout tip, so the venom-gland cheeks, the
    # temples and the tapering snout are a single smooth spade (wide, flat-topped, broadest behind the eyes)
    # rather than a cranium with two ball cheeks stuck on
    a_h, b_h = U((0, 0.2, -1.0)), U((0, 0.18, 3.55))
    body.append(("add", _Limb(a_h, b_h, uu, [(0.0, 1.05, 0.62, -0.08), (0.16, 1.62, 0.74, -0.12),
                                               (0.32, 1.52, 0.68, -0.06), (0.55, 1.12, 0.56, 0.0),
                                               (0.8, 0.78, 0.46, 0.02), (1.0, 0.5, 0.36, 0.0)]), 0.0))
    body.append(("sub", Ellipsoid(U((0, 1.05, 1.0)), (0.75, 0.32, 1.9), Ru), 0.35))       # flat crown between the brows
    # palate: flatten the underside of the upper jaw
    body.append(("sub", Ellipsoid(U((0, -1.1, 2.0)), (0.85, 0.75, 2.2), Ru), 0.2))
    # lower jaw: two slender rami meeting at a narrow chin, with a thin skin floor
    for sx in (-1, 1):
        body.append(("add", _Limb(Lw((sx * 1.22, -0.25, -0.35)), Lw((sx * 0.16, -0.34, 3.0)), lu,
                                  [(0.0, 0.42, 0.36, 0.0), (0.5, 0.33, 0.3, 0.0), (1.0, 0.27, 0.27, 0.0)]), 0.15))
    body.append(("add", Ellipsoid(Lw((0, -0.34, 3.0)), (0.36, 0.27, 0.3), Rl), 0.15))    # chin
    body.append(("add", Ellipsoid(Lw((0, -0.5, 1.2)), (0.82, 0.2, 1.45), Rl), 0.25))     # floor of the mouth
    body.append(("add", Ellipsoid(Lw((0, -0.2, -0.6)), (1.25, 0.66, 1.0), Rl), 0.5))     # throat behind the hinge
    # jaw hinge (quadrate) bulge joining both jaws at the back of the head
    for sx in (-1, 1):
        body.append(("add", Ellipsoid(c + side * sx * 1.3 - fwd * 0.3, (0.42, 0.5, 0.55), np.stack([side, up, fwd], 1)), 0.4))
    # mouth cavity: keep the inside of the jaws open at the corners
    body.append(("sub", Ellipsoid(c + fwd * 0.9 + up * (-0.15), (0.7, 0.45, 0.9), np.stack([side, up, fwd], 1)), 0.25))

    # fangs: hinged forward from the front of the upper jaw, curving back into the mouth
    fangs = []
    for sx in (-1, 1):
        root = U((sx * 0.42, -0.36, 2.85))
        # erected for the strike: swung forward to stand nearly square to the palate, curving gently back
        # (about a quarter of the head length; a long fang reads as a tusk at this scale)
        pts = catmull([root, root - uu * 0.45 + uf * 0.14, root - uu * 0.85 + uf * 0.06, root - uu * 1.1 - uf * 0.1], 4)
        r0f = config.fdm_pick(0.36, 0.52)
        rs = r0f + (config.fdm_pick(0.13, 0.5) - r0f) * np.linspace(0, 1, len(pts)) ** 1.6   # needle tip on resin
        for i in range(len(pts) - 1):
            det.append(("add", Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), 0.12 if i == 0 else 0.03))
        det.append(("add", Ellipsoid(root + uu * 0.1, (0.36, 0.24, 0.4), Ru), 0.12))    # fang sheath
        fangs.append(pts)
    # forked tongue sheath and glottis on the floor of the mouth
    det.append(("add", Ellipsoid(Lw((0, -0.15, 1.9)), (0.32, 0.22, 0.95), Rl), 0.15))
    det.append(("add", Ellipsoid(Lw((0, -0.12, 0.6)), (0.28, 0.25, 0.35), Rl), 0.12))

    # supraocular plates, eyes, slit pupils, heat pits, nostrils
    for sx in (-1, 1):
        det.append(("add", Ellipsoid(U((sx * 0.8, 0.7, 1.25)), (0.46, 0.2, 0.72), Ru @ rot_matrix(0, 0, -sx * 12)), 0.15))
        eye = U((sx * 1.02, 0.42, 1.28))
        if not config.FDM:
            det.append(("sub", Sphere(eye, 0.44), 0.08))
        det.append(("add", Sphere(eye, config.fdm_pick(0.44, 0.46)), 0.05))
        if not config.FDM:
            n_out = _n(eye - U((0, 0.3, 1.28)))
            p = eye + n_out * 0.38
            det.append(("sub", Cone(p + uu * 0.24, p - uu * 0.24, 0.055), 0.02))       # vertical slit pupil
            det.append(("sub", Sphere(U((sx * 0.86, 0.18, 2.35)), 0.2), 0.05))          # heat pit (loreal)
            det.append(("sub", Sphere(U((sx * 0.5, 0.42, 3.45)), 0.13), 0.04))          # nostril
        # canthal ridge from the brow to the snout tip
        det.append(("add", Cone(U((sx * 0.7, 0.58, 1.9)), U((sx * 0.4, 0.42, 3.4)), config.fdm_pick(0.14, 0.45), config.fdm_pick(0.12, 0.42)), 0.12))
    info = {"fangs": fangs, "Ru": Ru, "Rl": Rl, "U": U, "L": Lw, "uu": uu, "uf": uf, "lu": lu, "lf": lf}
    return body, det, info


# ------------------------------------------------------------------ scales
def scale_pass(f, P, s, T, U, S, radius, s_max, band=0.3):
    """Keeled dorsal scales on an offset lattice (overlapping toward the tail) and ventral scutes."""
    idx = np.nonzero(np.abs(f.d) < band)
    X = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    tree = cKDTree(P)
    _, j = tree.query(X)
    v = X - P[j]
    # arc length at the foot of the perpendicular
    sv = s[j] + np.einsum("ij,ij->i", v, T[j])
    keep = (sv > 1.5) & (sv < s_max)
    vu = np.einsum("ij,ij->i", v, U[j])
    vs = np.einsum("ij,ij->i", v, S[j])
    phi = np.arctan2(vs, vu)                 # 0 = dorsal, +-pi = ventral
    r = radius(sv)
    arc = phi * r

    ps = config.fdm_pick(0.62, 0.9)          # scale row pitch along the body
    pw = config.fdm_pick(0.58, 0.85)         # scale width around the body
    u = sv / ps
    best = np.full(len(X), 1e9)
    second = np.full(len(X), 1e9)
    lip = np.zeros(len(X))
    keel = np.zeros(len(X))
    row0 = np.floor(u)
    for dr in (-1, 0, 1, 2):
        row = row0 + dr
        off = 0.5 * (row % 2)
        col = np.round(arc / pw - off)
        for dc in (-1, 0, 1):
            cc = (col + dc + off) * pw
            du = (u - row - 0.5)            # in rows
            dv = (arc - cc) / pw
            d = np.abs(du) * 1.15 + np.abs(dv) * 0.95       # L1 metric -> diamond-shaped scales
            better = d < best
            second = np.where(better, best, np.minimum(second, d))
            lip = np.where(better, -du, lip)                # > 0 toward the tail edge (free edge)
            keel = np.where(better, np.abs(dv), keel)
            best = np.where(better, d, best)
    gap = second - best
    edge = 1.0 - _ss(0.0, 0.14, gap)
    amp = config.fdm_pick(0.055, 0.07)
    dorsal = -amp * (1 - edge) + amp * 0.35 * edge - 0.045 * lip
    if not config.FDM:
        dorsal += -0.03 * (1 - _ss(0.0, 0.16, keel)) * (1 - edge)   # keel ridge down each scale
    # ventral scutes: broad transverse plates, overlapping toward the tail
    pv = config.fdm_pick(0.6, 0.85)
    ph = (sv / pv) % 1.0
    scute = 0.06 * (1.0 - _ss(0.0, 0.13, np.minimum(ph, 1 - ph))) - 0.06 * (ph - 0.5)
    wb = _ss(2.25, 2.55, np.abs(phi))
    disp = dorsal * (1 - wb) + scute * wb
    # fade out at the ends of the scaled region
    fade = _ss(1.5, 3.0, sv) * (1 - _ss(s_max - 1.2, s_max, sv))
    disp = disp * fade
    ii = tuple(a[keep] for a in idx)
    f.d[ii] = (f.d[ii] + disp[keep]).astype(np.float32)


def _rattle(ops, tip, axis, up):
    """Five interlocking rattle segments, largest at the tail."""
    side = _n(np.cross(up, axis))
    R = np.stack([side, up, axis], 1)
    p = tip
    sizes = (0.92, 0.9, 0.87, 0.83, 0.78, 0.72)
    for i, w in enumerate(sizes):
        c = p + axis * 0.42
        ops.add(Ellipsoid(c, (w * 0.6, w * 0.95, 0.5), R), 0.12 if i else 0.25)
        # central lobe groove: each segment pinched in the middle of its broad face
        if not config.FDM:
            for sg in (-1, 1):
                ops.sub(Ellipsoid(c + side * sg * w * 0.6, (0.08, w * 0.12, 0.42), R), 0.04)
        p = p + axis * 0.56
    ops.add(Ellipsoid(p + axis * 0.15, (0.32, 0.55, 0.34), R), 0.12)         # button


# ------------------------------------------------------------------ build
def build(seed=47):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.08)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 18.5), h)
    fine = Noise3(0.5, seed + 2)
    broad = Noise3(1.8, seed + 3)

    P, s, radius = body_path(H)
    T, U, S = _frames(P)
    L = s[-1]
    gape = 72.0

    # --------------------------------------------------------- body tube
    ops = OpList()
    rs = radius(s)
    # swept elliptical trunk in overlapping pieces of about 3 mm (one smooth surface, flat belly); the
    # section rounds out toward the tail and toward the neck, where a snake is nearly circular
    step = 12
    for i0 in range(0, len(P) - 1, step):
        i1 = min(i0 + step + 1, len(P) - 1)
        sm = 0.5 * (s[i0] + s[i1])
        mid = _ss(8.0, 22.0, sm) * (1 - _ss(L - 22.0, L - 8.0, sm))
        ops.add(_Sweep(P, T, U, S, rs, i0, i1, wf=1.0 + 0.16 * mid, hf=1.0 - 0.12 * mid,
                       belly=0.95 - 0.22 * mid), 0.06)
    # belly flattened where the coil lies on the floor: fill to the ground for good contact
    for i in range(0, len(P) - 1, 2):
        if P[i][2] < H + 1.8 and abs(T[i][2]) < 0.25:
            ops.add(Ellipsoid(P[i] - np.array([0, 0, rs[i] * 0.55]), (rs[i] * 1.02, rs[i] * 1.02, rs[i] * 0.5),
                              np.stack([_n(np.cross([0, 0, 1.0], T[i])), _n(T[i] * [1, 1, 0]), np.array([0, 0, 1.0])], 1)), 0.3)
    f.apply_ops(ops.ops)
    f.clip(Field_plane(H - 0.6))

    # --------------------------------------------------------- scales on the body
    scale_pass(f, P, s, T, U, S, radius, L - 1.6)

    # --------------------------------------------------------- head
    fwd, up, side = head_frame(P, gape)
    hinge = P[-1] + fwd * 0.6 + up * 0.15
    hb, hd, info = head_ops(hinge, fwd, up, side, gape)
    tex = lambda X, Y, Z: 0.04 * fine(X, Y, Z) + 0.03 * broad(X, Y, Z)
    f.apply_ops([(op, Displace(p, tex, 0.07) if op == "add" else p, k) for op, p, k in hb])
    f.apply_ops(hd)

    # head scales: plates on the crown, small scales on the cheeks, a lip line (resin)
    ops = OpList()
    Uq = info["U"]
    Ru = info["Ru"]
    uu, uf = info["uu"], info["uf"]
    if not config.FDM:
        # supralabial scales: a row of low, flat plates along the upper lip (a 0.07 mm groove here meshed as
        # a ragged row of pits)
        for sx in (-1, 1):
            for zz in np.linspace(0.3, 3.1, 7):
                q = f.surface_point(Uq((0, -0.2, zz)), side * sx, 2.5)
                if q is not None:
                    ops.add(Ellipsoid(q - side * sx * 0.1, (0.12, 0.16, 0.2), Ru), 0.05)
        # crown: small, flat, slightly keeled scales in offset rows between the supraoculars (sunk most of
        # the way in, so they read as a scaled skin rather than a row of beads)
        for j, b in enumerate(np.linspace(-0.4, 2.4, 7)):
            for a in np.linspace(-0.42, 0.42, 4) + (0.14 if j % 2 else 0.0):
                q = f.surface_point(Uq((a, 0.0, b)), uu, 2.5)
                if q is not None:
                    ops.add(Ellipsoid(q - uu * 0.1, (0.17, 0.13, 0.2), Ru), 0.04)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------- rattle
    ops = OpList()
    ax = _n(P[0] - P[3])
    rup = _n(np.array([0, 0, 1.0]) - ax[2] * ax) if abs(ax[2]) < 0.95 else _n(np.cross(ax, [1.0, 0, 0]))
    _rattle(ops, P[0] + ax * 0.1, ax, rup)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------- props: pebbles and a rodent skull
    ops = OpList()
    for (x, y, r) in ((-1.2, -1.6, 0.8), (1.5, -0.4, 0.55), (-9.6, -4.4, 0.7), (8.8, -6.0, 0.6), (-3.0, 10.4, 0.55)):
        if x * x + y * y < (R_top - 0.9) ** 2:
            ops.add(Displace(Ellipsoid((x, y, H + 0.15), (r * 1.25, r, r * 0.65), rot_matrix(0, 0, x * 25)),
                             lambda X, Y, Z: 0.08 * fine(X, Y, Z), 0.1), 0.2)
    # rodent skull lying in the middle of the coil (prey): cranium, snout, incisors, orbit
    sc = np.array([-0.5, 0.9, H + 0.6])
    Rs = rot_matrix(0, 0, 140)
    ops.add(Ellipsoid(sc, (0.85, 1.05, 0.6), Rs), 0.0)
    ops.add(Ellipsoid(sc + Rs @ np.array([0, -1.25, -0.12]), (0.45, 0.95, 0.38), Rs), 0.3)
    ops.add(Cone(sc + Rs @ np.array([0, -2.0, -0.15]), sc + Rs @ np.array([0, -2.25, -0.55]),
                 config.r_feature(0.22), config.r_feature(0.16)), 0.06)
    if not config.FDM:
        for sx in (-1, 1):
            ops.sub(Sphere(sc + Rs @ np.array([sx * 0.62, -0.55, 0.1]), 0.32), 0.06)
    f.apply_ops(ops.ops)

    fig = f.to_manifold()
    global FIG_TOP
    base, _ = textured_base(D, "rocky", seed=seed)
    out = base + fig
    FIG_TOP = out.bounding_box()[5] - H
    return out


class Field_plane:
    """Half-space z >= z0 as an SDF (for Field.clip)."""

    def __init__(self, z0):
        self.z0 = z0

    def __call__(self, X, Y, Z):
        return self.z0 - Z


FIG_TOP = None


def measure_height(m):
    return FIG_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)
