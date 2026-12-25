"""Giant Poisonous Snake, Medium, 25 mm base: a rattlesnake piled up in two coils on desert sand, its neck drawn back
in an S and its jaws wide open to strike, the rattle raised beside it.

Detail pass:
- Pose: two stacked coils instead of one flat loop round an empty middle, with a taller, cocked neck.
- Skin: larger, overlapping keeled scales with raised diamond blotches down the back, and broad belly plates
  (`_snake_body` measures every voxel in the frame of the spine, so the rows never drift).
- Head: brow horns, heavy cheeks, scaled crown and lips, fangs out and a forked tongue.
- Rattle: seven interlocking rings.
- Base: rippled sand pushed up round the coils, a prickly pear in fruit, layered rocks and a traveller's boot.

`build_coil`, with `body_path`, `scale_pass`, `_Sweep` and `_rattle`, is the earlier flat-coiled snake; the Apep is made
from it. `head_ops` is also used by the Amphisbaena.

Engraved with the name and hit points. Conventions: millimetres, Z up, faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, OpList, Sphere, rot_matrix
from detailed.folk import Torus
from detailed.imp import _Limb
from detailed.kobold import catmull
from detailed.undead import Tube, spline

META = {"name": "Giant Poisonous Snake", "diam": 25.0, "size": "M", "height": 17.7, "color": (128, 118, 70)}
TAGS = {"category": "monster", "race": "giant poisonous snake", "creature_type": "beast", "role": "ambusher",
        "weapons": ["bite"], "gear": ["prickly pear", "boot", "rocks"], "armor": "none",
        "features": ["open mouth", "fangs", "forked tongue", "rattle", "scales"], "pose": "coiled"}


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
def build_coil(seed=47):
    """The earlier figure: a flat coil of just over one turn (used by `apep.py`)."""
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


# ------------------------------------------------------------------ the Giant Poisonous Snake itself
FIG_TOP = None
CX, CY = 1.0, 1.3  # centre of the coils


def _limb(pts, rs, n=5):
    Q = np.array(spline([np.asarray(p, float) for p in pts], n))
    return Tube(Q, np.interp(np.linspace(0, 1, len(Q)), np.linspace(0, 1, len(rs)), rs), exact=True)


class _Coils:
    """Centre line, frames and radius of the whole snake: tail up on the left, one turn on the ground, a second
    piled on it, then the neck drawn back in an S."""

    def __init__(self, H):
        pts = [((8.9, -4.8, 7.4), (1, 0, 0)), ((9.3, -4.2, 5.6), (1, 0, 0)), ((9.0, -3.0, 3.6), (0.9, 0, 0.4)), ((8.2, -0.9, 2.1), (0.4, 0, 1))]
        for a in np.arange(18, 800, 24.0):
            q = _ss(300, 400, a)  # climbs onto the first turn
            r = 6.7 - 2.7 * q - 0.5 * _ss(620, 790, a)
            z = 1.6 + 2.55 * q + 0.9 * _ss(690, 800, a)
            t = math.radians(a)
            pts.append(((CX + r * math.cos(t), CY + r * math.sin(t), z), (0.35 * math.cos(t), 0.35 * math.sin(t), 1)))
        pts += [((CX - 1.6, CY + 2.9, 7.4), (0, 0.9, 0.4)), ((CX - 1.5, CY + 2.5, 9.6), (0, 1, 0)), ((CX + 0.2, CY + 2.9, 12.0), (0, 1, 0.1)),
                ((CX + 0.3, CY + 1.9, 14.3), (0, 0.8, 0.7)), ((CX - 0.5, CY - 0.4, 15.4), (0, 0.2, 1)), ((CX - 1.0, CY - 2.4, 15.4), (0, 0, 1))]
        P = np.array(spline([np.array(p) + (0, 0, H) for p, _u in pts], 16))
        k = np.linspace(0, len(pts) - 1, len(P))
        s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
        self.L = L = s[-1]
        self.s = np.arange(0, L, 0.1)
        self.P = np.stack([np.interp(self.s, s, P[:, i]) for i in range(3)], 1)
        T = np.gradient(self.P, axis=0)
        self.T = T / np.linalg.norm(T, axis=1, keepdims=True)
        U = np.stack([np.interp(self.s, s, np.interp(k, np.arange(len(pts)), [u[i] for _p, u in pts])) for i in range(3)], 1)
        U -= self.T * np.einsum("ij,ij->i", U, self.T)[:, None]
        self.U = U / np.linalg.norm(U, axis=1, keepdims=True)
        self.S = np.cross(self.T, self.U)

    def r(self, s):
        """Radius: slim tail, heavy body, slender neck that widens into the head."""
        L = self.L
        return 0.62 + 1.06 * _ss(0, 24, s) - 0.62 * _ss(L - 24, L - 5, s) + 0.12 * _ss(L - 3, L, s)


def _snake_body(f, sp, seed):
    """Trunk and scales in one step: each voxel near the spine is measured in the spine's own frame."""
    tree = cKDTree(sp.P)
    q = 8
    cs = [f.lo[i] + f.h * (np.arange(0, f.n[i], q) + q / 2) for i in range(3)]
    G = np.stack(np.meshgrid(*cs, indexing="ij"), -1)
    near = tree.query(G.reshape(-1, 3), distance_upper_bound=2.6 + f.h * q)[0].reshape(G.shape[:3]) < 1e6
    idx = np.nonzero(np.repeat(np.repeat(np.repeat(near, q, 0), q, 1), q, 2)[:f.n[0], :f.n[1], :f.n[2]])
    X = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    _, j = tree.query(X)
    v = X - sp.P[j]
    along = np.einsum("ij,ij->i", v, sp.T[j])
    s = sp.s[j] + along
    a, b = np.einsum("ij,ij->i", v, sp.S[j]), np.einsum("ij,ij->i", v, sp.U[j])
    phi = np.arctan2(a, b)
    r = sp.r(s)
    # section: a little wider than tall, with a low ridge along the back
    d = np.sqrt((a / 1.05) ** 2 + (b / 0.97) ** 2) - r - 0.07 * np.exp(-(phi / 0.3) ** 2)
    band = np.abs(d) < 0.6
    s_, ph_, r_ = s[band], phi[band], r[band]
    # dorsal scales: keeled diamonds on an offset lattice, their free edges towards the tail
    ps = config.fdm_pick(1.02, 1.3)
    na = config.fdm_pick(13, 10)
    u, w = s_ / ps, ph_ / (2 * np.pi) * na
    best, second = np.full(len(u), 9.0), np.full(len(u), 9.0)
    lip, keel, cr, cc = (np.zeros(len(u)) for _ in range(4))
    r0 = np.floor(u)
    for dr in (-1, 0, 1, 2):
        row = r0 + dr
        off = 0.5 * (row % 2)
        col = np.round(w - off)
        for dc in (-1, 0, 1):
            du, dv = u - row - 0.5, w - (col + dc + off)
            e = np.abs(du) * 0.96 + np.abs(dv)
            m = e < best
            second = np.where(m, best, np.minimum(second, e))
            lip, keel = np.where(m, -du, lip), np.where(m, np.abs(dv), keel)
            cr, cc = np.where(m, row, cr), np.where(m, col + dc + off, cc)
            best = np.where(m, e, best)
    gap = np.clip((second - best) / 0.4, 0, 1)
    amp = 0.115 * np.clip(r_ / 1.3, 0.55, 1.0)
    dorsal = amp * (0.5 - gap ** 0.6) - 0.08 * np.clip(r_ / 1.5, 0.4, 1.0) * lip - 0.055 * np.clip(1 - keel / 0.17, 0, 1) * gap
    # raised diamond blotches down the back, scale by scale (so they follow the scale edges)
    sc, pc = (cr + 0.5) * ps, cc / na * 2 * np.pi
    blotch = np.abs(((sc / (ps * 6)) % 1.0) - 0.5) * 2 + np.abs((pc + np.pi) % (2 * np.pi) - np.pi) / 1.25
    dorsal -= 0.10 * (blotch < 0.95) * gap ** 0.5
    ph2 = (s_ / config.fdm_pick(0.85, 1.1)) % 1.0  # belly scutes
    scute = 0.13 * (0.5 - ph2) * -1 + 0.04
    scute = np.where(ph2 < 0.12, scute + 0.13 * (0.12 - ph2) / 0.12, scute)
    wb = _ss(2.05, 2.25, np.abs(ph_))
    fade = _ss(0.6, 2.0, s_) * (1 - _ss(sp.L - 1.4, sp.L - 0.3, s_))
    d[band] += (dorsal * (1 - wb) + scute * wb) * fade
    cap = np.where(j == 0, -along, np.where(j == len(sp.P) - 1, along - 0.0, -9.0))
    d = np.maximum(d, cap)
    f.d[idx] = np.minimum(f.d[idx], d * 0.92).astype(np.float32)


class _Scaled(Func):
    """A primitive enlarged by g about the point c."""

    def __init__(self, prim, c, g):
        lo, hi = prim.bbox()
        super().__init__(lambda X, Y, Z: prim(c[0] + (X - c[0]) / g, c[1] + (Y - c[1]) / g, c[2] + (Z - c[2]) / g) * g,
                         c + (lo - c) * g, c + (hi - c) * g)


HEAD = 1.27  # the head, enlarged from `head_ops`


def _snake_head(f, sp, gape, seed):
    end = sp.P[-1]
    fwd = _n(np.array([-0.16, -1.0, -0.16]))
    up = _n(np.array([0, 0, 1.0]) - fwd[2] * fwd)
    side = np.cross(up, fwd)
    c = end + fwd * 1.15
    fine = Noise3(0.5, seed + 2)
    hb, hd, info = head_ops(c, fwd, up, side, gape)
    f.apply_ops([("add", Sphere(end + fwd * 0.2, 1.15), 0.35)]
                + [(o, Displace(_Scaled(p, c, HEAD), lambda X, Y, Z: 0.04 * fine(X, Y, Z), 0.05) if o == "add" else _Scaled(p, c, HEAD),
                    max(k, 0.45) if i == 0 else k * HEAD) for i, (o, p, k) in enumerate(hb)])
    f.apply_ops([(o, _Scaled(p, c, HEAD), k * HEAD) for o, p, k in hd])
    uu, Ru = info["uu"], info["Ru"]
    Uq = lambda q: c + (info["U"](q) - c) * HEAD  # noqa: E731
    Lw = lambda q: c + (info["L"](q) - c) * HEAD  # noqa: E731
    ops = OpList()
    for sx in (-1, 1):  # brow horns, heavy cheeks
        ops.add(_limb([Uq((sx * 0.75, 0.62, 0.7)), Uq((sx * 0.98, 0.82, 1.3)), Uq((sx * 0.92, 0.72, 1.95))], [0.2, 0.3, 0.2]), 0.08)
        ops.add(Ellipsoid(Uq((sx * 1.18, -0.02, 0.0)), (0.62, 0.62, 1.05), Ru), 0.35)
    for j, b in enumerate(np.linspace(-1.2, 2.4, 9)):  # crown and temple scales
        n = 7 if j < 5 else 3
        for a in np.linspace(-1, 1, n) * (1.25 if j < 5 else 0.42) + (0.12 if j % 2 else 0):
            q = f.surface_point(Uq((a * 0.6, 0.0, b)), _n(uu + side * a * 0.55), 2.5)
            if q is not None:
                ops.add(Ellipsoid(q - uu * 0.05, config.fdm_pick(1.0, 1.4) * np.array([0.21, 0.15, 0.27]), Ru), 0.05)
    for sx in (-1, 1):  # lip scales
        for zz in np.linspace(0.2, 3.0, 7):
            q = f.surface_point(Uq((0, -0.12, zz)), side * sx, 2.5)
            if q is not None:
                ops.add(Ellipsoid(q - side * sx * 0.06, (0.13, 0.2, 0.23), Ru), 0.05)
    rt = config.fdm_pick(0.3, 0.54)  # tongue
    lf, lu = info["lf"], info["lu"]
    a, m = Lw((0, -0.05, 1.6)), Lw((0, 0.3, 4.0))
    ops.add(_limb([a, (a + m) / 2 + lu * 0.18, m], [rt * 1.25, rt * 1.1, rt]), 0.08)
    for sx in (-1, 1):
        ops.add(_limb([m, m + lf * 0.7 + side * sx * 0.2 + lu * 0.2, m + lf * 1.35 + side * sx * 0.62 + lu * 0.65], [rt, rt, rt * 0.9], 3), 0.05)
    f.apply_ops(ops.ops)


def _rattle_up(f, sp):
    """Rattle: seven interlocking rings, each with a waist and a flattened, lobed section, shrinking to a button."""
    ax, up = -sp.T[0], sp.U[0]
    side = np.cross(up, ax)
    R = np.stack([side, up, ax], 1)
    ops = OpList()
    p = sp.P[0] - ax * 0.35
    for i in range(7):
        w = 1.12 * (1 - 0.075 * i)
        ops.add(Ellipsoid(p + ax * 0.42, (w * 0.98, w * 0.66, 0.44), R), 0.1 if i else 0.25)
        ops.add(Cone(p, p + ax * 0.9, w * 0.56), 0.05)
        if not config.FDM:
            for sg in (-1, 1):
                ops.sub(Ellipsoid(p + ax * 0.42 + up * sg * w * 0.7, (0.1, 0.13, 0.5), R), 0.06)
        p = p + ax * 0.74
    ops.add(Ellipsoid(p + ax * 0.2, (0.5, 0.42, 0.42), R), 0.12)
    f.apply_ops(ops.ops)


def _desert(H, R_top, seed):
    nz, fine = Noise3(3.0, seed + 5), Noise3(0.5, seed + 6)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        n = nz(X, Y, Z * 0)
        ph = 3.0 * (0.8 * X + 0.6 * Y + 1.5 * n)
        h = 0.5 + 0.2 * n + 0.09 * np.sin(ph + 0.4 * np.sin(ph)) + 0.02 * fine(X, Y, Z * 0)
        # the sand is pushed up round the coils
        rr = np.sqrt((X - CX) ** 2 + (Y - CY) ** 2)
        h = h + 0.35 * np.exp(-((rr - 8.5) / 0.7) ** 2)
        return (Z - H - h * np.clip((R_top - 0.25 - np.sqrt(X * X + Y * Y)) / 1.1, 0, 1) ** 0.6) * 0.75
    return Func(fn, (-R_top, -R_top, H - 0.5), (R_top, R_top, H + 1.6))


def _cactus(ops, det, c, rng):
    """Prickly pear: flat pads budding off one another, spine tufts in rows, fruit along the top edge."""
    pads = [((0, 0, 1.5), 0, 0, 1.55, 1.9), ((-1.15, 0.15, 3.9), 34, 10, 1.15, 1.45), ((1.0, -0.15, 4.2), -24, -8, 1.25, 1.55), ((1.35, -0.4, 6.5), 10, -12, 0.85, 1.1)]
    th = config.fdm_pick(0.5, 0.66)
    for i, (q, roll, pit, w, h) in enumerate(pads):
        M = rot_matrix(0, 0, 38) @ rot_matrix(pit, roll * -1, 0)
        o = c + rot_matrix(0, 0, 38) @ np.array(q)
        ops.add(Ellipsoid(o, (w, th, h), M), 0.18)
        for x in np.arange(-0.8, 0.9, config.fdm_pick(0.4, 0.8)):
            for k, z in enumerate(np.arange(-0.75, 0.9, config.fdm_pick(0.35, 0.75))):
                xx = x + (0.2 if k % 2 else 0)
                g = 1 - xx * xx - z * z
                if g < 0.12:
                    continue
                for sg in (-1, 1):
                    det.add(Sphere(o + M @ np.array([xx * w, sg * (th * math.sqrt(g) + 0.02), z * h]), config.fdm_pick(0.14, 0.42)), 0.04)
        if i:
            for x in (-0.5, 0.05, 0.55):
                z = math.sqrt(1 - x * x)
                b = o + M @ np.array([x * w, 0, z * h])
                det.add(Ellipsoid(b + M @ np.array([x * 0.3, 0, 0.18]), config.fdm_pick(1.0, 1.35) * np.array([0.32, 0.32, 0.44]), M), 0.06)


def _boot(ops, c, yaw):
    """A traveller's boot, lying on its side, with a turned-down cuff, a strap and a heel."""
    M = rot_matrix(0, 0, yaw) @ rot_matrix(0, 72, 0)
    W = lambda x, y, z: c + M @ np.array([x, y, z], float)  # noqa: E731
    ops.add(_limb([W(0, 0, 3.6), W(0, 0.05, 1.9), W(0, 0.0, 0.5)], [1.0, 0.86, 0.84]), 0.0)
    ops.add(Ellipsoid(W(0, -1.0, 0.05), (0.8, 1.35, 0.62), M), 0.35)
    ops.add(Ellipsoid(W(0, -1.85, -0.05), (0.78, 0.8, 0.5), M), 0.2)
    ops.add(Box(W(0, -1.0, -0.6), np.array([0.8, 1.75, 0.2]), 0.18, M), 0.04)  # sole
    ops.add(Box(W(0, 0.45, -0.85), np.array([0.68, 0.45, 0.36]), 0.12, M), 0.04)  # heel
    ops.add(Torus(W(0, 0, 3.5), M[:, 2], 0.92, 0.32), 0.08)  # cuff
    ops.sub(Cone(W(0, 0, 3.0), W(0, 0, 5.0), 0.55, 0.62), 0.05)
    ops.add(Torus(W(0, 0.0, 1.2), M @ _n((0, 0.35, 1.0)), 0.84, config.fdm_pick(0.18, 0.4)), 0.04)  # strap
    ops.add(Box(W(0.85, -0.1, 1.2), np.array([0.2, 0.32, 0.32]), 0.08, M), 0.03)  # buckle
    for z in (2.0, 2.5):  # creases
        ops.sub(Torus(W(0, 0, z), M @ _n((0.15, 0.3, 1.0)), 1.0, 0.13), 0.1)


def build(seed=47):
    global FIG_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 19.5), config.vox(0.094))
    sp = _Coils(H)
    _snake_body(f, sp, seed)
    _rattle_up(f, sp)
    _snake_head(f, sp, 78.0, seed)
    rng = np.random.default_rng(seed)
    ops, det = OpList(), OpList()
    ops.add(_desert(H, R_top, seed), 0.06)
    rough, fine = Noise3(1.5, seed + 1), Noise3(0.45, seed + 2)
    strata = lambda X, Y, Z: 0.22 * rough(X, Y, Z) + 0.1 * np.sin(5.5 * Z + 1.5 * rough(X, Y, Z)) + 0.04 * fine(X, Y, Z)  # noqa: E731
    for x, y, e, a in ((-7.8, 4.2, (1.6, 1.3, 1.5), (12, -8, 60)), (-6.0, 7.2, (1.4, 1.0, 0.9), (-8, 10, 45)), (7.0, 7.3, (1.2, 0.8, 0.9), (6, 14, -45))):
        ops.add(Displace(Box((x, y, H + 0.7), np.array(e), 0.3, rot_matrix(*a)), strata, 0.4), 0.08)
    _cactus(ops, det, np.array([-7.9, -3.4, H + 0.1]), rng)
    _boot(ops, np.array([1.8, -8.9, H + 1.25]), 78)
    for x, y, q in ((-4.6, -8.3, 0.7), (-3.4, -9.3, 0.45), (7.0, -7.0, 0.6), (-9.8, 0.6, 0.5)):
        ops.add(Ellipsoid((x, y, H + 0.55), (q * 1.25, q, q * 0.8), rot_matrix(0, 0, x * 25)), 0.06)
    f.apply_ops(ops.ops + det.ops)
    f.d -= config.fdm_pick(0.04, 0.07)  # grow thin edges over the minimum feature
    X, Y, Z = f.grid()
    f.d = np.maximum(f.d, (H - 0.5) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    f.d = np.where(Z < H + 1.0, np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2)), f.d).astype(np.float32)
    base, _ = textured_base(D, "rocky", seed=seed)
    out = base + f.to_manifold()
    FIG_TOP = out.bounding_box()[5] - H
    return out


def measure_height(m):
    return FIG_TOP
