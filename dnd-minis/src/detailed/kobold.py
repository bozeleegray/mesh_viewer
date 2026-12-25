"""Shared kobold kit for the Kobold (spear) (#54) and Kobold (dagger) (#55), Small, 25 mm base.

A small, wiry, dragon-descended reptile leaning well forward over bent digitigrade legs with the tail
as counterbalance. Trunk: a pinched waist under a narrow, deep ribcage with a keeled sternum, ribs
showing on the flanks and a hunched upper back; a short, muscular neck rises from the shoulders and
bends forward into the head in an S. Limbs are swept elliptical sections with muscle profiles rather
than tubes: a deltoid cap, biceps and triceps, a point of elbow and a forearm thick with flexors
tapering to a slim wrist; a heavy thigh (quadriceps, a lateral vastus bulge, hamstrings) to a forward
knee with a kneecap, a calf belly high behind the shin thinning to a heel tendon at the hock, a slim
metatarsus and three knuckled, padded, clawed toes with a dewclaw. The tail is thick at the root and
tapers steadily to a point along the base. Head: a dragon-like skull with a domed braincase, a long
snout to a blunt rostrum with nostrils on raised bosses, an overhanging upper jaw along a lip line
that curls up at the hinge, small irregular teeth with gaps, heavy brow ridges over lidded
slit-pupilled eyes, a rimmed eardrum, cheek spines and jaw-frill spurs, a dewlap, and two horns that
sweep back, curve down and taper to a point, ridged with tilted growth rings crowded at the root and a
keel along the outer curve. Hands: three knuckled fingers and an opposed thumb with hooked claws,
either splayed or closed right round a haft (`wrap_grip`). Skin, graded by region: transverse belly
scutes in rows that follow the trunk and neck (BodyLine coordinates), shrinking up the throat into
granules under the jaw; keeled dorsal scales in staggered rows down the back and over the tail; flat
polygonal plates on the snout and brow; small imbricate scales on the limbs, fine granules on the
head, hands, feet and tail tip, medium imbricate scales on the flanks; and a row of small recurved
spines from the nape down the spine and most of the tail, shrinking aft. The finished figure is scaled
by pose["scale"] about the base centre.

Gear helpers: rope belt and a ragged loincloth flap, a bone necklace, a fang necklace, a forged spear
(leaf blade with a midrib, socket, rawhide lashing, a crooked hafted shaft with grain and knots, a
bone fetish), crude notched daggers.

`catmull`, `capsule_w`, `scale_pass` and `forged_spear` are used by other creatures; keep them as
they are.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import copy
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Sphere, frame, rot_matrix  # noqa: F401
from detailed.canine import FlatCone, _basis, _n, _smoothstep, _tip
from detailed.biped import grad, grip_ops, lerp, limb_ops, rays_points, rope_ops, strap, tube  # noqa: F401 (re-exported for the variants)
from detailed.human import Blade
from detailed.membrane import membrane_ops, polyline

CRANIUM = ((0, 0.45, 0.3), (1.2, 1.3, 1.1))  # braincase (local centre, radii): the crown for the figure height


def catmull(pts, n_per=6):
    P = np.asarray(pts, float)
    P = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    out = []
    for i in range(1, len(P) - 2):
        p0, p1, p2, p3 = P[i - 1], P[i], P[i + 1], P[i + 2]
        for t in np.linspace(0, 1, n_per, endpoint=False):
            out.append(0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t + (-p0 + 3 * p1 - 3 * p2 + p3) * t ** 3))
    out.append(P[-2])
    return np.array(out)


# ------------------------------------------------------------------ head
def skull_ops(c, R):
    """Kobold skull masses (local -Y forward). Returns (body ops, info)."""
    C = np.asarray(c, float)
    P = lambda q: C + R @ np.asarray(q, float)
    E = lambda q, rad, rr=None: Ellipsoid(P(q), rad, R if rr is None else R @ rr)
    body = [("add", E(*CRANIUM), 0.0),  # domed braincase
            ("add", E((0, -0.45, 0.72), (0.95, 1.3, 0.45)), 0.4),  # flat skull table between the brows
            ("add", E((0, -2.0, 0.02), (0.74, 1.75, 0.55), rot_matrix(-5, 0, 0)), 0.55),  # snout / upper jaw
            ("add", E((0, -3.35, -0.12), (0.5, 0.46, 0.42)), 0.3),  # blunt rostrum
            ("add", E((0, -1.7, -0.62), (0.6, 1.75, 0.3)), 0.15),  # narrower lower jaw under the lip
            ("add", E((0, -3.1, -0.56), (0.36, 0.36, 0.24)), 0.15),  # chin
            ("add", E((0, -0.15, -1.12), (config.fdm_pick(0.42, 0.55), 1.05, 0.55), rot_matrix(-18, 0, 0)), 0.35)]  # dewlap
    for sx in (-1, 1):
        body.append(("add", E((sx * 0.75, 0.25, -0.3), (0.5, 0.85, 0.66)), 0.35))  # jaw muscles
        body.append(("add", E((sx * 0.8, 0.8, -0.55), (0.34, 0.55, 0.44)), 0.25))  # angular bone at the hinge
    info = {"head": (P((0, 0.6, 0.2)), P((0, -3.3, -0.2)), 1.35),
            "snout": (P((0, 0.3, 0.75)), P((0, -3.35, 0.05)), 0.85),
            "crown": P((0, 0.2, 1.25)), "nape": P((0, 1.55, 0.6)), "throat": P((0, -0.2, -1.55))}
    return body, info


def skull_details(f, c, R):
    """Head features traced onto the finished skin: lip line curling up at the hinge, labial scales,
    teeth, nostrils on bosses, snout ridge, brow ridge and spurs, lidded slit-pupil eye, eardrum,
    jaw-frill spurs."""
    C = np.asarray(c, float)
    P = lambda q: C + R @ np.asarray(q, float)
    up, fw = R @ np.array([0, 0, 1.0]), R @ np.array([0, -1.0, 0])
    rf = config.r_feature
    for sx in (-1, 1):
        sd = R @ np.array([sx * 1.0, 0, 0])
        # ---- lip line: the upper jaw overhangs the lower; the gape curls up behind the eye
        lip = []
        for y in np.linspace(-3.55, 0.6, 15):
            z = -0.42 + 0.3 * max(0.0, (y + 0.5) / 1.1) ** 1.5
            q = f.surface_point(P((0, y, z)), sd, t_max=2.5)
            if q is not None:
                lip.append((y, q))
        for (_y0, a), (_y1, b) in zip(lip[:-1], lip[1:]):
            f.sub(Cone(a + sd * 0.04, b + sd * 0.04, config.fdm_pick(0.08, 0.12)), k=0.03)
        if len(lip) < 4:
            continue
        Ly = np.array([y for y, _q in lip])
        Lp = np.array([q for _y, q in lip])
        at = lambda y: np.array([np.interp(y, Ly, Lp[:, k]) for k in range(3)])
        if not config.FDM:
            for y in np.arange(-3.2, -0.3, 0.38):  # labial scales: short grooves above the lip
                q = at(y)
                f.sub(Cone(q + up * 0.1, q + up * 0.36 - sd * 0.04, 0.045), k=0.015)
            rng = np.random.default_rng(31 + sx)
            ys = np.linspace(-3.3, -0.85, 8) + rng.uniform(-0.09, 0.09, 8)
            for j, y in enumerate(ys):  # small, irregular upper teeth hanging over the lower jaw
                if j in (3, 6) and rng.uniform() < 0.6:
                    continue  # a gap where a tooth is lost
                q = at(y)
                ln = (0.36 if j == 1 else 0.2) + rng.uniform(-0.04, 0.08)
                lean_ = fw * rng.uniform(-0.06, 0.1)
                f.add(Cone(q + up * 0.08 - sd * 0.06, q - up * ln + sd * 0.1 - lean_, 0.1 + 0.02 * (j == 1), _tip(0.04)), k=0.025)
            for y in (-3.05, -2.45, -1.8, -1.25):  # lower teeth interlocking up outside the lip
                q = at(y + rng.uniform(-0.08, 0.08))
                f.add(Cone(q - up * 0.14 - sd * 0.02, q + up * (0.12 + rng.uniform(0, 0.08)) + sd * 0.1, 0.09, _tip(0.04)), k=0.02)
        else:  # FDM: one fang either side, at the printable minimum
            q = at(-2.9)
            f.add(Cone(q + up * 0.15 - sd * 0.2, q - up * 0.4 + sd * 0.05, rf(0.12), _tip(0.1)), k=0.05)
        # ---- nostrils on raised bosses at the top of the rostrum
        q = f.surface_point(P((sx * 0.26, -3.3, -0.1)), _n(up - fw * 0.3), t_max=2.0)
        if q is not None:
            f.add(Ellipsoid(q - up * 0.04, (0.22, 0.28, 0.15), R), k=0.1)
            f.sub(Sphere(q + up * 0.1 + fw * 0.05 + sd * 0.04, config.fdm_pick(0.1, 0.18)), k=0.04)
        # ---- eye under a heavy brow ridge
        ne = _n(R @ np.array([sx * 1.0, -0.4, 0.35]))
        q = f.surface_point(P((sx * 0.25, -0.75, 0.35)), ne, t_max=2.5)
        if q is not None:
            f.add(Ellipsoid(q + up * 0.32 - ne * 0.02 - fw * 0.05, (0.34, 0.24, 0.78), _basis(fw - up * 0.15, up)), k=0.12)  # heavy brow ridge
            if not config.FDM:  # cheek spines: a short row of small spikes along the jaw below the eye
                for j, (yy, zz) in enumerate(((-0.55, -0.32), (-0.05, -0.38), (0.4, -0.45))):
                    cq = f.surface_point(P((sx * 0.3, yy, zz)), R @ np.array([sx * 1.0, 0.25, -0.1]), t_max=2.5)
                    if cq is not None:
                        tipq = cq + R @ np.array([sx * 0.18, 0.32 + 0.05 * j, -0.05])
                        f.add(Cone(cq - sd * 0.1, tipq, 0.12 + 0.015 * j, _tip(0.04)), k=0.04)
            for j, (a, b) in enumerate((((0, 0.25, 0.3), (0.25, 0.85, 0.5)), ((0.05, -0.15, 0.36), (0.3, 0.3, 0.62)))[:0]):  # brow spurs: dropped, the heavy brow ridge carries the brow
                p0 = q + sd * a[0] + up * a[2] - fw * a[1]
                p1 = q + sd * b[0] + up * b[2] - fw * b[1]
                f.add(Cone(p0, p1, rf(0.26 - 0.02 * j), config.fdm_pick(0.2, 0.5)), k=0.08)
            f.sub(Sphere(q + ne * 0.08, 0.36), k=0.06)  # socket
            ec = q - ne * 0.14
            f.add(Sphere(ec, config.fdm_pick(0.31, 0.38)), k=0.02)  # eyeball
            if not config.FDM:
                M = _basis(fw, up)
                f.add(Ellipsoid(ec + up * 0.22 + ne * 0.1, (0.2, 0.15, 0.36), M), k=0.06)  # upper lid
                f.add(Ellipsoid(ec - up * 0.23 + ne * 0.08, (0.17, 0.13, 0.31), M), k=0.06)  # lower lid
                f.sub(Cone(ec + ne * 0.31 + up * 0.17, ec + ne * 0.31 - up * 0.17, 0.04), k=0.015)  # slit pupil
        # ---- eardrum: a rimmed hollow behind the eye above the hinge
        nt = _n(R @ np.array([sx * 1.0, 0.2, 0.1]))
        q = f.surface_point(P((sx * 0.3, 0.95, 0.05)), nt, t_max=2.5)
        if q is not None:
            Mt = _basis(nt, up)
            f.add(Ellipsoid(q - nt * 0.08, (0.42, 0.38, 0.16), Mt), k=0.08)
            f.sub(Ellipsoid(q + nt * 0.16, (0.28, 0.25, 0.2), Mt), k=0.04)
        # ---- jaw frill: spurs fanning back from the hinge and cheek
        for j, (q0, q1, r0) in enumerate((((0.78, 0.7, -0.75), (1.05, 1.45, -1.15), 0.3),
                                          ((0.85, 0.9, -0.35), (1.2, 1.7, -0.5), 0.32),
                                          ((0.8, 1.0, 0.05), (1.1, 1.6, 0.25), 0.26))):
            a_, b_ = P((sx * q0[0], q0[1], q0[2])), P((sx * q1[0], q1[1], q1[2]))
            f.add(FlatCone(a_, b_, r0, config.fdm_pick(0.26, 0.35), config.fdm_pick(0.85, 1.25), side=up, rr=0.15), k=0.12)
    # ---- a low median ridge down the snout
    a, b = f.surface_point(P((0, -0.9, 0.2)), up, t_max=2.0), f.surface_point(P((0, -3.0, 0.0)), up, t_max=2.0)
    if a is not None and b is not None:
        f.add(Cone(a - up * 0.1, b - up * 0.1, rf(0.22), rf(0.16)), k=0.18)


def horn_paths(c, R):
    """Centre lines and radii of the two horns, swept back from the skull table and hooking down."""
    C = np.asarray(c, float)
    P = lambda q: C + R @ np.asarray(q, float)
    out = []
    for sx in (-1, 1):
        pts = catmull([P((sx * 0.55, -0.1, 0.8)), P((sx * 0.82, 0.85, 1.45)), P((sx * 1.1, 2.05, 1.72)),
                       P((sx * 1.38, 3.1, 1.5)), P((sx * 1.6, 3.85, 0.95)), P((sx * 1.72, 4.15, 0.45))], 6)
        u = np.linspace(0, 1, len(pts))
        rs = np.maximum(0.47 * (1 - u) ** 0.85 + 0.05, config.fdm_pick(0.2, 0.5))  # tapering to a point
        out.append((pts, rs))
    return out


def horn_ops(c, R):
    """Horns tapering to a point, ridged with growth rings: sharp raised bands crowded and deep at the
    root, spreading and fading toward the smooth tip, each ring tilted a little off square; a low keel
    runs along the outside of the curve."""
    ops = []
    up = R @ np.array([0, 0, 1.0])
    for hi_, (pts, rs) in enumerate(horn_paths(c, R)):
        n = len(pts)
        for i in range(n - 1):
            ops.append(("add", Cone(pts[i], pts[i + 1], rs[i], rs[i + 1]), 0.05 if i else 0.25))
        rng = np.random.default_rng(7 + hi_)
        if config.FDM:
            rings = (0.1, 0.24, 0.4)
        else:
            rings = [0.04 + 0.62 * (k / 12.0) ** 1.35 for k in range(13)]
        for k, t in enumerate(rings):
            i = int(t * (n - 1))
            sg = _n(pts[i + 1] - pts[i])
            tg = _n(sg + _perp(rng.normal(0, 1, 3), sg) * 0.14)  # ring planes a little off square
            w = config.fdm_pick(0.045, 0.12)
            hgt = config.fdm_pick(0.075 * (1 - 0.55 * t), 0.08)
            ops.append(("add", Cone(pts[i] - tg * w, pts[i] + tg * w, rs[i] + hgt), 0.025 if not config.FDM else 0.04))
        if not config.FDM:  # keel on the outer (upper) face of the curve
            for i in range(1, int(n * 0.7)):
                o0 = _perp(up, _n(pts[i] - pts[i - 1]))
                o1 = _perp(up, _n(pts[i + 1] - pts[i]))
                ops.append(("add", Cone(pts[i] + o0 * rs[i] * 0.82, pts[i + 1] + o1 * rs[i + 1] * 0.82, 0.25 * rs[i]), 0.04))
    return ops


# ------------------------------------------------------------------ skin
def scale_pass(f, quiet_fine, belly, seed, band=0.35):
    """Overlapping scales: Voronoi cells with a raised lower (downstream) lip; fine where `quiet_fine(X)`
    is near 1 (head, hands, feet). `belly(X)` in [0, 1] selects transverse belly plates."""
    idx = np.nonzero(np.abs(f.d) < band)
    X = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    flow = _n((0, 0.35, -1.0))

    def voronoi(sp, amp, tilt, salt):
        lo, hi = X.min(0) - sp, X.max(0) + sp
        g = [np.arange(lo[k], hi[k], sp) for k in range(3)]
        G = np.stack(np.meshgrid(*g, indexing="ij"), -1).reshape(-1, 3)
        G += np.random.default_rng(salt).uniform(-0.38, 0.38, G.shape) * sp
        d, i = cKDTree(G).query(X, k=2)
        gap = d[:, 1] - d[:, 0]
        edge = 1.0 - _smoothstep(0.0, 0.24 * sp, gap)
        lip = ((X - G[i[:, 0]]) @ flow) / sp
        return -amp * (1 - edge) + amp * edge * 0.2 - tilt * lip

    sp_c, sp_f = config.fdm_pick((0.5, 0.36), (0.75, 0.6))
    coarse = voronoi(sp_c, 0.06, 0.05, seed + 1)
    fine = voronoi(sp_f, 0.045, 0.035, seed + 2)
    wf = quiet_fine(X)
    disp = coarse * (1 - wf) + fine * wf
    wb = belly(X)
    pitch = config.fdm_pick(0.5, 0.7)
    ph = (X[:, 2] / pitch) % 1.0
    plate = 0.07 * (1.0 - _smoothstep(0.0, 0.14, np.minimum(ph, 1.0 - ph))) - 0.05 * (0.5 - ph)
    disp = disp * (1 - wb) + plate * wb
    f.d[idx] = (f.d[idx] + disp).astype(np.float32)


def capsule_w(X, caps):
    w = np.zeros(len(X))
    for a, b, r in caps:
        a, b = np.asarray(a, float), np.asarray(b, float)
        ba = b - a
        t = np.clip(((X - a) @ ba) / (ba @ ba + 1e-12), 0, 1)
        d = np.linalg.norm(X - (a + t[:, None] * ba), axis=1)
        w = np.maximum(w, _smoothstep(r * 1.25, r * 0.8, d))
    return w


def _vor(X, sp, jit, salt):
    """Jittered-grid Voronoi: (gap to the second-nearest site, offset from the nearest site)."""
    lo, hi = X.min(0) - sp, X.max(0) + sp
    g = [np.arange(lo[k], hi[k], sp) for k in range(3)]
    G = np.stack(np.meshgrid(*g, indexing="ij"), -1).reshape(-1, 3)
    G += np.random.default_rng(salt).uniform(-jit, jit, G.shape) * sp
    d, i = cKDTree(G).query(X, k=2)
    return d[:, 1] - d[:, 0], X - G[i[:, 0]]


# ------------------------------------------------------------------ body-following scale rows
class BodyLine:
    """Dense centre line through the body with a moving frame, for scale rows that follow the body.

    pts rows are (x, y, z, *values); values (row pitch, half-angle of the patch, ...) are interpolated
    along the line with the geometry. Each sample carries a tangent T, a side S and an outward F
    (aligned with `hint` at the start and kept continuous); coords(X) gives the arc length s along
    the line, the angle round it from F, the distance from it, and the values at s."""

    def __init__(self, pts, hint, step=0.05):
        A = catmull(np.asarray(pts, float), 10)
        seg = np.linalg.norm(np.diff(A[:, :3], axis=0), axis=1)
        cum = np.concatenate([[0.0], np.cumsum(seg)])
        ss = np.arange(0.0, cum[-1], step)
        A = np.stack([np.interp(ss, cum, A[:, k]) for k in range(A.shape[1])], 1)
        P = A[:, :3]
        T = np.gradient(P, axis=0)
        T /= np.linalg.norm(T, axis=1)[:, None]
        S, F = np.zeros_like(P), np.zeros_like(P)
        prev = _n(hint)
        for i, t in enumerate(T):
            sv = np.cross(t, (0, 0, 1.0))
            if np.linalg.norm(sv) < 0.4:
                sv = np.array([1.0, 0, 0]) - t * t[0]
            sv = _n(sv)
            fv = np.cross(sv, t)
            if fv @ prev < 0:
                sv, fv = -sv, -fv
            S[i], F[i], prev = sv, fv, fv
        self.P, self.T, self.S, self.F, self.V, self.s = P, T, S, F, A[:, 3:], ss
        self.L = float(ss[-1])
        self.tree = cKDTree(P)

    def coords(self, X):
        _d, i = self.tree.query(X)
        rel = X - self.P[i]
        al = np.einsum("ij,ij->i", rel, self.T[i])
        rv = rel - al[:, None] * self.T[i]
        u = np.einsum("ij,ij->i", rv, self.S[i])
        w = np.einsum("ij,ij->i", rv, self.F[i])
        return self.s[i] + al, np.arctan2(u, w), np.hypot(u, w), self.V[i]

    def phase(self, s, pitch_col=0):
        """Row phase at s: the integral of ds / pitch, so rows shrink where the pitch does."""
        ph = np.concatenate([[0.0], np.cumsum(np.diff(self.s) / self.V[1:, pitch_col])])
        return np.interp(s, self.s, ph, left=None, right=None) + np.where(s < 0, s / self.V[0, pitch_col], 0.0)


def _rows(phi, arc, pitch, wcol, amp, free_lo=True, keel=0.0, narrow=0.16):
    """Overlapping scales in staggered rows: row phase phi (one row per unit), circumferential arc length
    arc (0 on the midline), row pitch, and column width wcol * pitch, the columns narrowing away from
    the midline. The scales are the cells of a staggered (hexagonal) lattice in these coordinates, so
    they sit in rows that follow the body yet have rounded, interlocking outlines. Each scale is
    raised toward its free (overlapping) edge, at the low-phase side when free_lo, domed across, cut off
    from its neighbours by a groove, and keel adds a ridge down its centre. Returns the displacement
    (negative raises the surface)."""
    wc = wcol * pitch
    can = (arc + narrow * arc ** 3) / wc
    r0 = np.floor(phi)
    d1 = np.full(len(phi), 9.0)
    d2 = np.full(len(phi), 9.0)
    by = np.zeros(len(phi))
    bx = np.zeros(len(phi))
    for dr in (-1, 0, 1):
        r = r0 + dr
        off = 0.5 * (r % 2)
        col = np.round(can - off)
        dy = (phi - (r + 0.5)) * pitch
        for dc in (-1, 0, 1):
            dx = (can - off - (col + dc)) * wc
            d = np.hypot(dy, dx * 0.8)
            closer = d < d1
            d2 = np.where(closer, d1, np.minimum(d2, d))
            by = np.where(closer, dy, by)
            bx = np.where(closer, dx, bx)
            d1 = np.where(closer, d, d1)
    edge = 1.0 - _smoothstep(0.0, config.fdm_pick(0.1, 0.22), d2 - d1)
    ry = np.clip(by / pitch, -0.6, 0.6) * (1 if free_lo else -1)  # -0.5 at the free edge
    dome = np.clip(1.0 - (bx / (0.62 * wc)) ** 2, 0.0, 1.0)
    h = amp * (0.3 + 0.7 * (0.5 - ry)) * (0.6 + 0.4 * dome)
    if keel:
        h = h + keel * np.exp(-(bx / config.fdm_pick(0.06, 0.12)) ** 2) * (0.6 - ry)
    return -(h * (1 - edge) - 0.5 * amp)


def kobold_skin(f, vent, dors, w_fine, w_plate, w_limb, Mt, origin, Mh, head_c, seed, band=0.36):
    """Region-graded scales: transverse ventral scutes in rows that follow the body (BodyLine `vent`,
    values pitch, half-angle, s fade-in, s fade-out) shrinking up the neck and grading into granules
    under the jaw; keeled dorsal scales in staggered rows down the back and the top of the tail
    (`dors`, values pitch, half-angle); flat polygonal plates on the snout and brow (w_plate); fine
    granules on the head, hands, feet and distal limbs (w_fine); small imbricate scales on the limbs
    (w_limb) and medium imbricate scales on the flanks."""
    idx = np.nonzero(np.abs(f.d) < band)
    X = f.lo + f.h * np.stack(idx, 1).astype(np.float64)
    L = (X - origin) @ Mt
    flow = _n((0, 0.4, -1.0))
    sp_g, sp_l, sp_m, sp_p = config.fdm_pick((0.28, 0.36, 0.44, 0.62), (0.62, 0.7, 0.78, 0.9))

    def imbricate(m, sp, amp, tilt, salt, jit=0.4):
        gap, rel = _vor(L[m], sp, jit, salt)
        edge = 1.0 - _smoothstep(0.0, 0.2 * sp, gap)
        r = np.linalg.norm(rel, axis=1) / (0.62 * sp)
        dome = np.clip(1 - r * r, 0, 1)
        return -amp * (0.4 + 0.6 * dome) * (1 - edge) + amp * 0.25 * edge - tilt * (rel @ flow) / sp

    wf, wp, wl = w_fine(X), w_plate(X), w_limb(X)
    # ventral and dorsal row patterns
    sv, thv, _rv, Vv = vent.coords(X)
    wv = _smoothstep(Vv[:, 1] + 0.22, Vv[:, 1] - 0.12, np.abs(thv)) * _smoothstep(Vv[:, 2] - 0.3, Vv[:, 2] + 0.2, sv) \
        * _smoothstep(Vv[:, 3] + 0.25, Vv[:, 3] - 0.35, sv) * _smoothstep(2.1, 1.7, _rv) * (1 - wl)
    sd, thd, rd, Vd = dors.coords(X)
    wd = _smoothstep(Vd[:, 1] + 0.25, Vd[:, 1] - 0.15, np.abs(thd)) * _smoothstep(2.0, 1.6, rd) * (1 - wl) * (1 - np.maximum(wv, wp)) \
        * _smoothstep(0.1, 0.5, sd)
    wv = wv * (1 - wp)
    disp = np.zeros(len(X))
    m = (wf < 0.99) & (wl < 0.99)
    med = np.zeros(len(X))
    med[m] = imbricate(m, sp_m, 0.05, 0.045, seed + 1)
    m = wl > 0.01
    lim = np.zeros(len(X))
    lim[m] = imbricate(m, sp_l, 0.035, 0.03, seed + 5, jit=0.45)
    m = wf > 0.01
    gra = np.zeros(len(X))
    gra[m] = imbricate(m, sp_g, 0.03, 0.012, seed + 2, jit=0.45)
    wl_ = np.minimum(wl, 1 - wf)
    disp = gra * wf + lim * wl_ + med * np.clip(1 - wf - wl_, 0, 1)
    m = wv > 0.01
    if m.any():
        ph = vent.phase(sv[m])
        arc = thv[m] * np.maximum(_rv[m], 0.3)
        sc = _rows(ph, arc, Vv[m, 0], 1.75, config.fdm_pick(0.08, 0.09), free_lo=True)
        disp[m] = disp[m] * (1 - wv[m]) + sc * wv[m]
    m = wd > 0.01
    if m.any():
        ph = dors.phase(sd[m])
        arc = thd[m] * np.maximum(rd[m], 0.3)
        sc = _rows(ph, arc, Vd[m, 0], 1.0, config.fdm_pick(0.06, 0.08), free_lo=False,
                   keel=config.fdm_pick(0.04, 0.0), narrow=0.05)
        disp[m] = disp[m] * (1 - wd[m]) + sc * wd[m]
    m = wp > 0.01  # head plates: flat polygons with deep seams
    if m.any():
        H = (X[m] - head_c) @ Mh
        gap, _rel = _vor(H, sp_p, 0.3, seed + 4)
        edge = 1.0 - _smoothstep(0.0, 0.16 * sp_p, gap)
        disp[m] = disp[m] * (1 - wp[m]) + (-0.05 * (1 - edge) + 0.06 * edge) * wp[m]
    f.d[idx] = (f.d[idx] + disp).astype(np.float32)


def dorsal_spines(f, dors, s0, s1, seed, rooted=False):
    """Small recurved spines along the dorsal midline from s0 to s1 on the BodyLine `dors`: tallest over
    the shoulders, shrinking down the back and along the tail, each laterally flattened, standing out
    along the surface normal and raked back. FDM: low rounded keels. rooted: find each spine's foot on the bare
    body. Without it a foot can land on the spine before it, and the row then climbs off the tail (#1310)."""
    body = f
    if rooted:
        body = copy.copy(f)
        body.d = f.d.copy()
    rng = np.random.default_rng(seed + 11)
    s = s0
    j = 0
    while s < s1:
        u = (s - s0) / (s1 - s0)
        hh = float(np.interp(u, [0, 0.12, 0.3, 0.5, 0.75, 1.0], [0.3, 0.5, 0.5, 0.38, 0.26, 0.18])) * (1 + 0.12 * math.sin(j * 2.3))
        i = int(np.clip(np.searchsorted(dors.s, s), 0, len(dors.s) - 1))
        p, tg, ow = dors.P[i], dors.T[i], dors.F[i]
        q = body.surface_point(p, ow, t_max=3.5)
        if q is not None:
            nq = grad(body, q)
            ow = _n(nq - tg * (nq @ tg))
            if config.FDM:
                f.add(Ellipsoid(q - ow * 0.08, (0.48, 0.34 + 0.4 * hh, 0.58), np.stack([np.cross(ow, tg), ow, tg], 1)), k=0.15)
            else:
                rake = 0.9 + 0.25 * rng.uniform(-1, 1)
                ln = hh + 0.22
                mid = q + ow * ln * 0.55 + tg * ln * 0.2
                tip = mid + _n(ow * 0.8 + tg * rake) * ln * 0.5
                base = 0.34 + 0.14 * hh
                Ms = np.stack([np.cross(ow, tg), ow, tg], 1)
                # a laterally flattened root keel (thin across the back, long along it), then a tapering spine
                f.add(Ellipsoid(q + ow * 0.05, (base * 1.05, ln * 0.3, base * 1.8), Ms), k=0.12)
                f.add(Cone(q - ow * 0.15, mid, base, base * 0.7), k=0.08)  # recurved: up off the back, then raked aft
                f.add(Cone(mid, tip, base * 0.7, _tip(0.17)), k=0.04)
        j += 1
        s += 0.5 + 0.6 * hh


# ------------------------------------------------------------------ limbs
def _perp(v, ax):
    v = np.asarray(v, float)
    p = v - ax * (v @ ax)
    return _n(p) if np.linalg.norm(p) > 1e-6 else _n(np.cross(ax, (1.0, 0, 0)))


def _bend_out(a, j, b, fallback=(0, -1.0, 0)):
    """Unit vector from the middle of a-b toward the joint j (the outside of the bend at j)."""
    v = np.asarray(j, float) - 0.5 * (np.asarray(a, float) + np.asarray(b, float))
    return _n(v) if np.linalg.norm(v) > 0.05 else _n(fallback)


class MuscleSeg(Func):
    """Limb segment a->b with an elliptical section following a profile of rows (t, half_width,
    half_depth, front_offset); the depth axis points along `front` (made perpendicular to the segment)
    and front_offset shifts the section toward it (a calf belly behind the shin is negative). Beyond
    either end the section closes in an ellipsoidal cap, so consecutive segments meet without a ball."""

    def __init__(self, a, b, front, prof, rmin=0.3):
        a, b = np.asarray(a, float), np.asarray(b, float)
        L = float(np.linalg.norm(b - a))
        e = (b - a) / L
        fr = _perp(front, e)
        sd = np.cross(e, fr)
        rows = catmull(np.asarray(prof, float), 6)
        rows = rows[np.argsort(rows[:, 0])]
        ts, W, D, O = rows[:, 0], np.maximum(rows[:, 1], rmin), np.maximum(rows[:, 2], rmin), rows[:, 3]
        m = float(max(W.max(), (D + np.abs(O)).max())) + 0.1

        def fn(X, Y, Z):
            px, py, pz = X - a[0], Y - a[1], Z - a[2]
            s = px * e[0] + py * e[1] + pz * e[2]
            t = np.clip(s / L, 0.0, 1.0)
            w, d, o = np.interp(t, ts, W), np.interp(t, ts, D), np.interp(t, ts, O)
            u = px * sd[0] + py * sd[1] + pz * sd[2]
            v = px * fr[0] + py * fr[1] + pz * fr[2] - o
            ao = np.where(s < 0, s, np.where(s > L, s - L, 0.0))
            r = np.minimum(w, d)
            return (np.sqrt((u / w) ** 2 + (v / d) ** 2 + (ao / r) ** 2) - 1.0) * r

        super().__init__(fn, np.minimum(a, b) - m, np.maximum(a, b) + m)


def leg_ops(hip, knee, hock, ball, fwd, ground):
    """Crouched digitigrade leg of swept muscle sections: a heavy thigh (quadriceps forward, a lateral
    vastus bulge, hamstrings behind) to a forward knee with a kneecap, a shin with the calf belly high
    behind it thinning to a tendon that runs down to the heel of the hock, a slim metatarsus, and a foot
    of three knuckled, padded, clawed toes and a dewclaw. Returns (body, claws)."""
    hip, knee, hock, ball = (np.asarray(p, float) for p in (hip, knee, hock, ball))
    fk = _bend_out(hip, knee, hock)  # front of the knee
    bh = _bend_out(knee, hock, ball, (0, 1.0, 0))  # back of the heel
    fw = _n(np.array([fwd[0], fwd[1], 0.0]))
    sx = 1.0 if hip[0] >= 0 else -1.0
    rm = config.fdm_pick(0.3, 0.42)
    th, sh = knee - hip, hock - knee
    ops = [("add", MuscleSeg(hip, knee, fk, [(0, 0.92, 0.95, 0), (0.28, 0.97, 1.08, 0.1), (0.6, 0.8, 0.88, 0.12),
                                             (0.88, 0.56, 0.58, 0.04), (1, 0.5, 0.5, 0)], rm), 0.3),
           ("add", MuscleSeg(knee, hock, fk, [(0, 0.5, 0.5, 0), (0.2, 0.52, 0.64, -0.17), (0.46, 0.4, 0.48, -0.13),
                                              (0.76, 0.27, 0.32, -0.03), (1, 0.3, 0.34, 0)], rm), 0.22),
           ("add", MuscleSeg(hock, ball, fw, [(0, 0.33, 0.36, 0), (0.35, 0.27, 0.3, 0), (0.8, 0.26, 0.28, 0),
                                              (1, 0.33, 0.3, 0)], rm), 0.18)]
    lat = _perp(np.array([sx, 0, 0]), _n(th))
    ops.append(("add", Ellipsoid(lerp(hip, knee, 0.55) + lat * 0.42 + fk * 0.15, (0.4, 0.5, 0.95), _basis(th, lat)), 0.25))  # vastus
    ops.append(("add", Ellipsoid(lerp(hip, knee, 0.38) - fk * 0.4, (0.62, 0.5, 1.0), _basis(th, -fk)), 0.3))  # hamstrings
    ops.append(("add", Ellipsoid(knee + _perp(fk, _n(th)) * 0.36, (0.36, 0.25, 0.32), _basis(th, fk)), 0.12))  # kneecap
    cb = _perp(-fk, _n(sh))  # behind the shin
    ops.append(("add", Cone(lerp(knee, hock, 0.42) + cb * 0.34, hock + bh * 0.3 + np.array([0, 0, 0.04]),
                            config.fdm_pick(0.2, 0.36), config.fdm_pick(0.16, 0.32)), 0.12))  # heel tendon
    ops.append(("add", Sphere(hock + bh * 0.14, 0.36), 0.12))  # heel of the hock
    sd = np.cross(fw, (0, 0, 1))
    claws = []
    b0 = np.array([ball[0], ball[1], ground + 0.4])
    ops.append(("add", Ellipsoid(b0 + fw * 0.1, (0.6, 0.6, 0.38), _basis((0, 0, 1), fw)), 0.2))  # ball of the foot
    for j, x in enumerate((-0.6, 0.0, 0.6)):
        dv = _n(fw + sd * x * 0.55)
        ln = 1.35 - 0.3 * abs(x) / 0.6
        k1 = b0 + sd * x * 0.35 + dv * ln * 0.5 + np.array([0, 0, 0.06])
        tip = b0 + sd * x * 0.35 + dv * ln + np.array([0, 0, -0.1])
        r = config.r_feature(0.29)
        ops.append(("add", Cone(b0 + sd * x * 0.25, k1, 0.34, r), 0.12))
        ops.append(("add", Sphere(k1, r * 1.12), 0.06))  # toe knuckle
        ops.append(("add", Cone(k1, tip, r, r * 0.9), 0.06))
        ops.append(("add", Ellipsoid(lerp(k1, tip, 0.5) + np.array([0, 0, -0.18]), (0.23, 0.3, 0.15), _basis((0, 0, 1), dv)), 0.05))  # toe pad
        claws.append(("add", Cone(tip + dv * 0.02 + np.array([0, 0, 0.12]), tip + dv * 0.5 + np.array([0, 0, -0.24]),
                                  config.r_feature(0.21), _tip(0.05)), 0.04))
    dw = hock + (ball - hock) * 0.72 - fw * 0.3  # dewclaw on the back of the metatarsus
    claws.append(("add", Cone(dw + fw * 0.1, dw - fw * 0.5 + np.array([0, 0, -0.25]), config.r_feature(0.24), _tip(0.06)), 0.1))
    return ops, claws


def arm_ops(sh, el, wr):
    """Wiry arm of swept muscle sections: a deltoid cap, biceps forward and triceps behind the upper arm,
    a point of elbow, and a forearm thick with flexors below the elbow tapering to a slim wrist."""
    sh, el, wr = (np.asarray(p, float) for p in (sh, el, wr))
    eo = _bend_out(sh, el, wr, (0, 1.0, 0))  # back of the elbow
    fr = -eo
    rm = config.fdm_pick(0.3, 0.42)
    ua, fa = el - sh, wr - el
    ops = [("add", MuscleSeg(sh, el, fr, [(0, 0.56, 0.58, 0), (0.2, 0.58, 0.58, 0), (0.5, 0.42, 0.5, 0.08),
                                          (0.82, 0.32, 0.36, 0), (1, 0.33, 0.33, -0.04)], rm), 0.25),
           ("add", MuscleSeg(el, wr, fr, [(0, 0.34, 0.34, -0.03), (0.2, 0.44, 0.38, 0.03), (0.55, 0.31, 0.28, 0),
                                          (0.88, 0.23, 0.22, 0), (1, 0.25, 0.23, 0)], rm), 0.2),
           ("add", Ellipsoid(sh + _n(ua) * 0.28, (0.64, 0.58, 0.72), _basis(ua, (0, -1, 0))), 0.25),  # deltoid
           ("add", Ellipsoid(lerp(sh, el, 0.5) + _perp(eo, _n(ua)) * 0.2, (0.34, 0.28, 0.66), _basis(ua, eo)), 0.2),  # triceps
           ("add", Sphere(el + eo * 0.1, 0.27), 0.12),  # point of the elbow
           ("add", Ellipsoid(lerp(el, wr, 0.25) + _perp(fr, _n(fa)) * 0.08, (0.3, 0.26, 0.6), _basis(fa, fr)), 0.18)]  # flexors
    return ops


def claw_grip(f, c, axis, out, rh, s=0.9):
    """Three-fingered hand gripping a haft: fingers wrapped round it with knuckles on the back and a
    hooked claw curling along the haft from each fingertip, the thumb over the fingers."""
    u, v, w = frame(axis, up=out)
    f.add(Ellipsoid(c + v * (rh + 0.38 * s) + u * 0.1 * s, np.array([0.7, 0.48, 0.95]) * s, np.stack([u, v, w], 1)), k=0.22 * s)  # back of the hand
    for op, p, k in grip_ops(c, axis, out, rh, s=s, n_fingers=3, spacing=0.62 * s)[1:]:  # fingers and thumb
        f.apply(p, op, k)
    rr = rh + 0.34 * s
    for kf in range(3):
        z = -0.62 * s + 0.62 * s * kf
        f.add(Sphere(c + w * z + v * (rh + 0.42 * s) - u * 0.15 * s, config.r_feature(0.27 * s)), k=0.08)  # knuckle
        a0 = math.radians(245)
        p0 = c + w * z + rr * (math.cos(a0) * v + math.sin(a0) * u)
        t0 = -math.sin(a0) * v + math.cos(a0) * u  # tangent round the haft, the way the fingers curl
        f.add(Cone(p0, p0 + t0 * 0.45 + _n(p0 - c - w * z) * 0.05, config.r_feature(0.17), _tip(0.06)), k=0.04)


def wrap_grip(f, c, axis, out, rh, s=0.9, hand=1):
    """Three-fingered clawed hand closed round a haft of radius rh at c, back of the hand toward `out`:
    each finger runs from a knuckle over three phalanges right round the haft and ends in a hooked claw
    pressed along the far side; the thumb wraps the other way over the index finger with its own claw.
    `hand` (+1 / -1) mirrors the wrap."""
    u, v, w = frame(axis, up=out)
    u = u * hand
    rf = lambda r: config.fdm_pick(max(r, 0.3), max(r, 0.5))
    rfin = rf(0.22 * s)
    rr = rh + rfin * 0.8

    def P(a, z, rad=rr):
        return c + w * z + rad * (math.cos(a) * u + math.sin(a) * v)

    f.add(Ellipsoid(c + v * (rh + 0.4 * s) - u * 0.1 * s, np.array([0.66, 0.42, 0.95]) * s, np.stack([u, v, w], 1)), k=0.2 * s)  # back of the hand
    for kf in range(3):
        z = (0.6 - 0.6 * kf) * s
        sc = 1.0 - 0.07 * kf
        kn = P(math.radians(72), z, rr + 0.14 * s)
        f.add(Sphere(kn, rf(0.25 * s)), k=0.08)  # knuckle
        angs = np.radians([72, 12, -52, -112]) * np.array([1, 1, sc, sc])
        rads = [rf(0.24 * s), rf(0.22 * s), rf(0.2 * s), rf(0.18 * s)]
        prev = kn
        for j, a in enumerate(angs[1:]):
            q = P(a, z - 0.05 * s * (j + 1))
            f.add(Cone(prev, q, rads[j], rads[j + 1]), k=0.05)
            f.add(Sphere(q, rads[j + 1] * 1.07), k=0.03)
            prev = q
        a = angs[-1]
        tg = math.sin(a) * u - math.cos(a) * v  # onward round the haft
        rad_ = math.cos(a) * u + math.sin(a) * v
        f.add(Cone(prev, prev + tg * 0.5 * s - rad_ * 0.1 * s, config.r_feature(0.17 * s), _tip(0.05)), k=0.03)  # claw
    th = [P(math.radians(a), z * s, rr + dz) for a, z, dz in ((160, 0.45, 0.12), (205, 0.8, 0.02), (250, 0.95, 0.0))]
    f.add(Cone(th[0], th[1], rf(0.26 * s), rf(0.22 * s)), k=0.08)  # thumb
    f.add(Sphere(th[1], rf(0.22 * s)), k=0.03)
    f.add(Cone(th[1], th[2], rf(0.22 * s), rf(0.19 * s)), k=0.04)
    a = math.radians(250)
    tg = -math.sin(a) * u + math.cos(a) * v
    f.add(Cone(th[2], th[2] + tg * 0.42 * s + w * 0.05, config.r_feature(0.16 * s), _tip(0.05)), k=0.03)


def alert_claw(f, wr, fwd, palm, s=1.0, curl=0.45, spread=1.0):
    """Raised, alert hand at the wrist wr: a palm, three splayed fingers of three knuckled phalanges
    curling toward the palm, an opposed thumb, and a hooked claw on each."""
    fw = _n(fwd)
    pn = _n(np.asarray(palm, float) - fw * (np.asarray(palm, float) @ fw))
    sd = np.cross(pn, fw)
    wr = np.asarray(wr, float)
    c = wr + fw * 0.45 * s
    f.add(Ellipsoid(c, np.array([0.62, 0.32, 0.55]) * s, np.stack([sd, pn, fw], 1)), k=0.18)  # palm
    rf = lambda r: config.fdm_pick(config.r_feature(r), max(r, 0.68))
    for j, x in enumerate((-0.42, 0.0, 0.42)):
        d = _n(fw + sd * x * 0.75 * spread)
        p = c + sd * x * s + fw * 0.4 * s
        f.add(Sphere(p - pn * 0.08 * s, rf(0.23 * s)), k=0.08)  # knuckle
        lens = np.array([0.55, 0.42, 0.32]) * s * (1.0 - 0.12 * abs(x))
        rads = [rf(0.21 * s), rf(0.19 * s), rf(0.17 * s), rf(0.15 * s)]
        for k_ in range(3):
            ang = curl * (0.55 + 0.35 * k_)
            d = _n(d * math.cos(ang) + pn * math.sin(ang))
            q = p + d * lens[k_]
            f.add(Cone(p, q, rads[k_], rads[k_ + 1]), k=0.05)
            if k_ < 2:
                f.add(Sphere(q, rads[k_ + 1] * 1.08), k=0.03)
            p = q
        cd = _n(d + pn * 0.6)
        f.add(Cone(p - d * 0.05, p + cd * 0.42 * s, rf(0.15), _tip(0.05)), k=0.03)  # claw
    t0 = c - sd * 0.5 * s - fw * 0.15 * s
    t1 = t0 - sd * 0.3 * s + fw * 0.45 * s + pn * 0.3 * s
    t2 = t1 + fw * 0.3 * s + pn * 0.25 * s + sd * 0.1 * s
    f.add(Cone(t0, t1, rf(0.24 * s), rf(0.2 * s)), k=0.08)  # thumb
    f.add(Cone(t1, t2, rf(0.2 * s), rf(0.17 * s)), k=0.04)
    f.add(Cone(t2, t2 + _n(t2 - t1 + pn * 0.5) * 0.35 * s, rf(0.14), _tip(0.05)), k=0.03)


# ------------------------------------------------------------------ gear
def loincloth(f, z_belt, seed, back=False, waist=(1.55, 1.3), cy=0.35, drop=1.0):
    """Rope belt and a ragged front flap (and a back flap, off by default: the tail fills that space).
    drop scales the length of the front flap."""
    belt = []
    for a in np.radians(np.arange(0, 361, 15)):
        p = f.surface_point(np.array([0, cy, z_belt]), (math.cos(a), math.sin(a), 0.0), t_max=4.0)
        if p is not None and np.linalg.norm(p[:2] - (0, cy)) < waist[0] + 0.45:  # not out along the tail
            belt.append(p - np.array([math.cos(a), math.sin(a), 0.0]) * 0.02)
    if config.FDM:  # a twisted rope's strands would fall under the FDM minimum: a plain cord instead
        tube(f, belt, 0.55, k=0.06)
    else:
        for op, p, k in rope_ops(belt, 0.36, twist=3.0):
            f.apply(p, op, k)
    th = config.fdm_pick(0.72, 1.05)
    flaps = []
    yf = cy - waist[1] - 0.35
    flaps.append(([(-0.95, yf, z_belt), (-0.9, yf - 0.25, z_belt - 1.6 * drop), (-0.8, yf - 0.2, z_belt - 3.0 * drop)],
                  [(0.95, yf, z_belt), (0.95, yf - 0.25, z_belt - 1.6 * drop), (0.85, yf - 0.2, z_belt - 2.7 * drop)], (0, -1, 0)))
    if back:
        yb = cy + waist[1] + 0.3
        flaps.append(([(-1.0, yb, z_belt), (-1.0, yb + 0.35, z_belt - 1.5), (-0.95, yb + 0.5, z_belt - 2.5)],
                      [(1.0, yb, z_belt), (1.05, yb + 0.35, z_belt - 1.5), (1.0, yb + 0.55, z_belt - 2.8)], (0, 1, 0)))
    for A_, B_, hint in flaps:
        for op, p, k in membrane_ops(polyline(A_), polyline(B_), th, nu=10, nv=6, scallop=0.12, sag=0.25, hint=hint):
            f.apply(p, op, k)
    rng = np.random.default_rng(seed)
    for A_, B_, hint in flaps:  # tears in the hem
        lo_ = lerp(A_[-1], B_[-1], 0.5)
        for x in rng.uniform(-0.6, 0.6, 2):
            q = np.array(lo_) + np.array([x, 0, -0.1])
            f.sub(Ellipsoid(q, (0.18, 0.8, 0.45)), k=0.05)


def bone_necklace(f, cz, cy, sag=0.7, n_bones=5):
    cord = []
    for a in np.radians(np.arange(-90, 271, 15)):
        d = np.array([math.cos(a), math.sin(a), 0.0])
        p = f.surface_point(np.array([0, cy, cz - sag * max(0.0, -math.sin(a))]), d, t_max=3.5)
        if p is not None:
            cord.append(p + d * 0.05)
    if len(cord) > 2:
        tube(f, cord + cord[:1], config.r_feature(0.15), k=0.04)
    for j, a in enumerate(np.radians(np.linspace(-140, -40, n_bones))):
        d = np.array([math.cos(a), math.sin(a), 0.0])
        p = f.surface_point(np.array([0, cy, cz - sag * max(0.0, -math.sin(a))]), d, t_max=3.5)
        if p is None:
            continue
        if j == n_bones // 2:  # small animal skull at the centre
            c0 = p + d * 0.35 + np.array([0, 0, -0.4])
            f.add(Cone(p + d * 0.05, c0 + np.array([0, 0, 0.3]), config.r_feature(0.17)), k=0.05)  # cord loop
            f.add(Ellipsoid(c0, (0.42, 0.35, 0.45)), k=0.1)
            f.add(Ellipsoid(c0 + d * 0.2 + np.array([0, 0, -0.35]), (0.25, 0.25, 0.3)), k=0.1)
            for sx in (-1, 1):
                f.sub(Sphere(c0 + d * 0.38 + np.cross(d, (0, 0, 1)) * sx * 0.18 + np.array([0, 0, 0.05]), 0.12), k=0.03)
            continue
        L = 0.8 + 0.15 * (j % 2)
        a0, a1 = p + d * 0.25, p + d * 0.4 + np.array([0, 0, -L])
        f.add(Cone(a0, a1, config.r_feature(0.17)), k=0.04)  # finger bones
        for q in (a0, a1):
            f.add(Sphere(q, config.r_feature(0.24)), k=0.04)


def tooth_necklace(f, c, axis, fwd, n_teeth=5, seed=0):
    """Thin cord round the base of a neck (centre c, neck axis `axis`, `fwd` the throat side), sagging
    over the throat, strung with hooked teeth or claws and a small bead at the front."""
    ax = _n(axis)
    fw = _n(np.asarray(fwd, float) - ax * (np.asarray(fwd, float) @ ax))
    sd = np.cross(ax, fw)
    c = np.asarray(c, float)
    rays = []
    for a in np.radians(np.arange(0, 360, 20)):
        dv = math.cos(a) * fw + math.sin(a) * sd
        rays.append((c - ax * 0.45 * max(0.0, math.cos(a)) ** 2, dv))
    pts = rays_points(f, rays, off=0.06, t_max=4.0)
    if len(pts) < 6:
        return
    loop = [p for p, _n_ in pts]
    tube(f, loop + loop[:1], config.r_feature(0.14), k=0.04)
    front = sorted(pts, key=lambda pn: -(pn[0] - c) @ fw)[:n_teeth]
    front.sort(key=lambda pn: (pn[0] - c) @ sd)
    rng = np.random.default_rng(seed + 3)
    for j, (p, nv) in enumerate(front):
        if j == n_teeth // 2:
            f.add(Ellipsoid(p + nv * 0.2, (0.3, 0.3, 0.26), _basis(nv, (0, 0, 1))), k=0.05)  # bead
            p = p + np.array([0, 0, -0.35])
        down = _n(np.array([0, 0, -1.0]) + nv * 0.35)
        ln = 0.62 + 0.18 * (j % 2) + 0.1 * rng.uniform()
        tip = p + down * ln + nv * 0.25
        # fang: a real taper from a thick root to a point, hooked a little outward at the tip (a near-constant
        # radius read as a fringe of sausages round the throat)
        r0, r1 = config.fdm_pick(0.38, 0.55), config.fdm_pick(0.28, 0.45)
        mid = p + nv * 0.12 + (tip - p - nv * 0.12) * 0.55
        f.add(Cone(p + nv * 0.12, mid, r0, (r0 + r1) * 0.55), k=0.05)
        f.add(Cone(mid, tip + nv * 0.12, (r0 + r1) * 0.55, r1), k=0.03)


def forged_spear(f, B, T, seed, blade=4.3):
    """Spear from the butt B to the mouth of the socket at T (the head continues along B->T): a crooked,
    hand-hafted shaft with wavy grain grooves, knots and a scuffed butt; a forged iron head with a
    leaf blade, a raised midrib, edge nicks and forge pits; a conical socket with a rolled mouth, a
    nail and a split seam; rawhide lashing below the socket and a bone fetish on a cord."""
    B, T = np.asarray(B, float), np.asarray(T, float)
    d = _n(T - B)
    Ls = float(np.linalg.norm(T - B))
    s1 = _n(np.cross(d, (0, 0, 1.0)) if abs(d[2]) < 0.95 else np.cross(d, (1.0, 0, 0)))
    s2 = np.cross(d, s1)
    rh = config.r_haft(0.42)
    rng = np.random.default_rng(seed)
    # crooked shaft: two gentle bends and a kink where a branch was trimmed, ends on the B-T line
    bend = lambda t: (s1 * (0.16 * math.sin(math.pi * t) + 0.07 * math.sin(3.1 * math.pi * t))
                      + s2 * 0.1 * math.sin(2 * math.pi * t))
    ctr = lambda t: B + d * Ls * t + bend(t)
    ts = np.linspace(0, 1, 15)
    tube(f, [ctr(t) for t in ts], [rh * (1.08 - 0.12 * t) for t in ts], k=0.05)
    f.add(Sphere(ctr(0.0) + d * 0.1, rh * 1.05), k=0.05)  # rounded, scuffed butt
    rad = lambda t: rh * (1.08 - 0.12 * t)
    knots = ((0.16, 0.6), (0.37, 2.7), (0.6, 4.4), (0.71, 1.3))
    for t, a in knots:  # knots where twigs were trimmed off
        o = math.cos(a) * s1 + math.sin(a) * s2
        f.add(Ellipsoid(ctr(t) + o * rad(t) * 0.7, (0.2, 0.2, 0.36), _basis(d, o)), k=0.08)
        if not config.FDM:
            f.sub(Sphere(ctr(t) + o * (rad(t) + 0.2), 0.12), k=0.03)
    if not config.FDM:  # wood grain: shallow wavy grooves along the shaft, swirling round the knots
        n_g = 7
        for g in range(n_g):
            a0 = 2 * math.pi * g / n_g + rng.uniform(-0.15, 0.15)
            pts = []
            for t in np.linspace(0.03, 0.83, 26):
                a = a0 + 0.18 * math.sin(t * 11.0 + g * 1.9)
                for kt, ka in knots:
                    da = (a - ka + math.pi) % (2 * math.pi) - math.pi
                    a += 0.5 * math.exp(-((t - kt) / 0.03) ** 2) * math.exp(-(da / 0.6) ** 2) * (1 if da >= 0 else -1)
                pts.append(ctr(t) + (math.cos(a) * s1 + math.sin(a) * s2) * (rad(t) + 0.025))
            for p0, p1 in zip(pts[:-1], pts[1:]):
                f.sub(Cone(p0, p1, 0.045), k=0.015)
    # ---- socket: a cone over the shaft end, a rolled mouth, a nail through it, a seam up one side
    Tc = ctr(1.0)
    so = Tc - d * 1.3
    f.add(Cone(so, Tc + d * 0.6, rh + 0.14, rh * 0.72), k=0.05)
    f.add(Cone(so - d * 0.06, so + d * 0.1, rh + 0.22), k=0.03)  # rolled mouth
    f.add(Sphere(so + d * 0.55 + s1 * (rh + 0.12), config.fdm_pick(0.17, 0.3)), k=0.03)  # nail head
    f.add(Sphere(so + d * 0.55 - s1 * (rh + 0.08), config.fdm_pick(0.13, 0.26)), k=0.03)  # clenched point
    if not config.FDM:
        f.sub(Cone(so + d * 0.15 + s2 * (rh + 0.12), Tc + d * 0.3 + s2 * (rh * 0.75 + 0.02), 0.04), k=0.01)  # seam
    # ---- leaf blade with a raised midrib
    nn = _n(s2 + s1 * 0.9)  # blade faces turned 45 degrees off the figure, so it reads from front and side
    sw = np.cross(nn, d)
    t_b = config.fdm_pick(0.72, 1.1)
    h0 = Tc + d * 0.35
    # leaf outline resampled finely: with 8 samples the round ends of the Blade segments scalloped the edge
    us = np.linspace(0, 1, 25)
    hw = list(np.interp(us, np.linspace(0, 1, 8), [0.36, 0.72, 0.95, 0.92, 0.76, 0.52, 0.26, 0.0]))
    hp = [h0 + d * blade * u for u in us]
    f.add(Blade(hp, [max(h_, config.fdm_pick(0.0, 0.55)) for h_ in hw], t_b, nn, rr=config.fdm_pick(0.2, 0.3)), k=0.05)
    f.add(Cone(h0, h0 + d * blade * 0.88, config.fdm_pick(0.3, 0.6), config.fdm_pick(0.12, 0.5)), k=0.05)  # midrib
    if not config.FDM:
        for i in range(2):  # hammer-scale: two shallow, broad flats beaten into each face (pits read as holes)
            for sg in (-1, 1):
                u = rng.uniform(0.2, 0.6)
                x = rng.uniform(-0.3, 0.3) * (1.0 - u * 0.6)
                f.sub(Ellipsoid(h0 + d * blade * u + sw * x + nn * sg * (t_b * 0.5 + 0.5), (0.45, 0.35, 0.53), np.stack([sw, d, nn], 1)), k=0.04)
        for u, sg in ((0.32, 1), (0.55, -1)):  # edge nicks: notches through the edge
            w_ = float(np.interp(u, us, hw))
            f.sub(Ellipsoid(h0 + d * blade * u + sw * sg * (w_ + 0.02), (0.14, 0.18, 1.0), np.stack([sw, d, nn], 1)), k=0.02)
    # ---- rawhide lashing: a tight helical wrap below the socket, its loose end hanging with a fetish
    l0, l1 = so - d * 1.5, so - d * 0.05
    rl = config.fdm_pick(0.17, 0.5)
    turns = config.fdm_pick(4.5, 2.5)
    hel = []
    for t in np.linspace(0, 1, int(turns * 12) + 1):
        a = 2 * math.pi * turns * t
        hel.append(lerp(l0, l1, t) + (math.cos(a) * s1 + math.sin(a) * s2) * (rad(0.9) + rl * 0.35))
    tube(f, hel, rl, k=0.04)
    a0 = hel[0] + s2 * 0.05
    a1 = a0 + np.array([0, 0, -0.8]) + s2 * 0.3
    tube(f, [a0, a1], config.r_feature(0.13), k=0.03)
    b1 = a1 + np.array([0, 0, -0.7]) + s2 * 0.08
    f.add(Cone(a1, b1, config.r_feature(0.2)), k=0.04)  # a small bone
    for q in (a1, b1):
        f.add(Sphere(q, config.r_feature(0.26)), k=0.04)
    return Tc


def crude_dagger(f, c, axis, flat, blade=3.0, seed=0):
    """Crude dagger with its grip centre at c and its blade along +axis: a rough leaf blade with notches
    in the edge, a bar guard and a cord-wrapped grip with a knob pommel."""
    ax = _n(axis)
    nn = _n(np.asarray(flat, float) - ax * (np.asarray(flat, float) @ ax))
    wd = np.cross(nn, ax)
    c = np.asarray(c, float)
    rh = config.r_haft(0.4)
    g0 = c + ax * 0.85
    f.add(Cone(c - ax * 0.85, g0, rh), k=0.0)
    for i in range(5):
        p = c - ax * 0.7 + ax * 0.3 * i
        f.add(Cone(p, p + ax * 0.15, rh + 0.09), k=0.03)
    f.add(Sphere(c - ax * 1.05, 0.42), k=0.06)
    f.add(Cone(g0 - wd * 0.75, g0 + wd * 0.75, config.r_feature(0.28)), k=0.05)  # bar guard
    t = config.fdm_pick(0.62, 1.15)
    ts = np.linspace(0, 1, 6)
    pts = [g0 + ax * (0.1 + blade * u) + wd * 0.12 * math.sin(math.pi * u) for u in ts]
    hw = [max(0.4 - 0.05 * u + 0.08 * math.sin(math.pi * u), config.fdm_pick(0.0, 0.55)) for u in ts[:-1]] + [0.0]
    f.add(Blade(pts, hw, t, nn), k=0.04)
    rng = np.random.default_rng(seed)
    for u in rng.uniform(0.25, 0.75, 2):  # notches in the edge
        sg = rng.choice([-1, 1])
        f.sub(Sphere(g0 + ax * (0.1 + blade * u) + wd * sg * 0.55, 0.2), k=0.03)
    f.add(Cone(g0 + ax * 0.2, g0 + ax * blade * 0.7, config.fdm_pick(0.0, 0.0) + 0.38 * t + 0.05, 0.3 * t), k=0.03)  # thick spine


# ------------------------------------------------------------------ figure
def build_figure(pose, gear, seed):
    """pose: dict of joint positions (z above the base top). gear(f, ctx) adds weapons and clothing.
    pose["scale"] (default 1.0) scales the finished figure about the centre of the base top. pose["ground"] (default 0)
    is the height the feet stand at, for a figure on a rock that gear() builds; pose["vox"] the voxel size."""
    D = 25.0
    R_b, H, R_top = base_dims(D)
    h = config.vox(pose.get("vox", 0.07))
    Z = lambda q: np.array([q[0], q[1], H + q[2]], float)
    g = H + 0.05 + pose.get("ground", 0.0)
    ops = []
    lean = rot_matrix(pose["lean"], 0, 0)
    pc = Z(pose["pelvis"])
    tl = float(pose.get("torso_len", 1.0))  # stretches the trunk along its own axis
    tor = lambda q: pc + lean @ (np.asarray(q, float) * (1.0, 1.0, tl))
    # ---- torso: pelvis, a pinched waist, a narrow, deep ribcage with a keeled sternum, a hunched upper back
    ops += [("add", Ellipsoid(tor((0, 0.3, 0.0)), (1.38, 1.2, 1.15), lean), 0.0),  # pelvis
            ("add", Ellipsoid(tor((0, 0.0, 1.5)), (1.05, 1.0, 1.15), lean), 0.6),  # waist
            ("add", Ellipsoid(tor((0, -0.2, 3.15)), (1.38, 1.42, 1.6), lean), 0.6),  # ribcage
            ("add", Ellipsoid(tor((0, -1.05, 3.05)), (0.75, 0.55, 1.25), lean), 0.45),  # sternum keel
            ("add", Ellipsoid(tor((0, 0.55, 3.85)), (1.35, 0.95, 1.05), lean), 0.5)]  # upper back
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(tor((sx * 0.75, -1.0, 3.8)), (0.78, 0.42, 0.62), lean @ rot_matrix(8, 0, sx * 12)), 0.3))  # pectorals
        ops.append(("add", Ellipsoid(tor((sx * 0.8, 1.05, 3.75)), (0.62, 0.32, 0.8), lean), 0.3))  # shoulder blades
        ops.append(("add", Ellipsoid(tor((sx * 1.05, 0.1, 0.95)), (0.36, 0.62, 0.75), lean), 0.4))  # oblique
        for j, (zz, yy) in enumerate(((2.25, -0.25), (2.85, -0.4), (3.45, -0.5))):  # ribs under the skin of the flank
            ops.append(("add", Ellipsoid(tor((sx * 1.18, yy, zz)), (0.22, 0.95, 0.2), lean @ rot_matrix(-28, 0, 0)), 0.22))
    # ---- neck: short, thick and S-curved: up and back off the shoulders, then forward into the skull
    head_c = Z(pose["head"])
    head_R = rot_matrix(*pose["head_rot"])
    neck0 = tor((0, -0.1, 4.35))
    neck1 = head_c + head_R @ np.array([0, 0.75, -0.6])
    nup, nbk = lean @ np.array([0, 0, 1.0]), lean @ np.array([0, 1.0, 0])
    span = float(np.linalg.norm(neck1 - neck0))
    neck_pts = catmull([neck0, neck0 + nup * span * 0.4 + nbk * span * 0.18,
                        neck1 - head_R @ np.array([0, -0.55, 0.45]) * span * 0.35, neck1], 4)
    nn_ = len(neck_pts)
    nr = [1.1 - 0.28 * (i / (nn_ - 1)) for i in range(nn_)]
    for i in range(nn_ - 1):
        ops.append(("add", Cone(neck_pts[i], neck_pts[i + 1], nr[i], nr[i + 1]), 0.45))
    for sx in (-1, 1):  # neck muscles from behind the jaw to the collarbone
        ops.append(("add", Cone(neck1 + head_R @ np.array([sx * 0.5, 0.1, -0.3]), tor((sx * 0.5, -0.95, 4.2)), 0.34, 0.4), 0.4))
    ops.append(("add", Ellipsoid(lerp(neck0, neck1, 0.45) + nbk * 0.5, (0.75, 0.65, 1.3), _basis(neck1 - neck0, nbk)), 0.45))  # nape muscle
    sh = {sx: tor((sx * 1.65, 0.0, 3.95)) for sx in (-1, 1)}
    for sx in (-1, 1):
        ops.append(("add", Sphere(sh[sx], 0.58), 0.4))
    hb, hinfo = skull_ops(head_c, head_R)
    ops += hb
    claws = []
    legs = pose["legs"]
    for sx in (-1, 1):
        J = [Z(q) for q in legs[sx]]
        lo, cl = leg_ops(*J, fwd=pose["feet_fwd"][sx], ground=g)
        ops += lo
        claws += cl
    arms = {sx: [sh[sx], Z(pose["arms"][sx][0]), Z(pose["arms"][sx][1])] for sx in (-1, 1)}
    for sx in (-1, 1):
        ops += arm_ops(*arms[sx])
    # ---- tail: thick and muscular at the root, tapering steadily to a point, lying along the base
    tail_pts = catmull([tor((0, 1.05, -0.25))] + [Z(q) for q in pose["tail"]], 6)
    n = len(tail_pts)
    r0, r_tip = pose.get("tail_root", 1.25), config.fdm_pick(0.34, 0.5)
    tr = [r_tip + (r0 - r_tip) * (1 - i / (n - 1)) ** 1.15 for i in range(n)]
    for i in range(n - 1):
        ops.append(("add", Cone(tail_pts[i], tail_pts[i + 1], tr[i], tr[i + 1]), 0.45 if i < 4 else 0.1))
    hops = horn_ops(head_c, head_R)
    los, his = zip(*[p.bbox() for op, p, _k in ops + hops if op == "add"])
    lo, hi = np.min(los, 0) - 1.5, np.max(his, 0) + 1.5
    lo[:2] = np.minimum(lo[:2], -R_top)
    hi[:2] = np.maximum(hi[:2], R_top)
    hi[2] = max(hi[2], H + pose.get("z_top", 24.0))
    if "ground" in pose:  # room for the rock below the feet
        lo[2] = min(lo[2], H - 1.0)
    f = Field(lo, hi, h)
    f.apply_ops(ops)
    # ---- graded scales
    fine_caps = [hinfo["head"]] \
        + [(Z(legs[sx][2]) + np.array([0, 0, 0.2]), Z(legs[sx][3]) + np.array([0, -1.2, -0.2]), 0.7) for sx in (-1, 1)] \
        + [(lerp(arms[sx][1], arms[sx][2], 0.7), arms[sx][2] + _n(arms[sx][2] - arms[sx][1]) * 1.4, 0.7) for sx in (-1, 1)] \
        + [(tail_pts[int(n * 0.8)], tail_pts[-1], 0.6)]
    limb_caps = [(Z(legs[sx][0]) + np.array([sx * 0.35, 0, 0]), Z(legs[sx][3]), 1.0) for sx in (-1, 1)] \
        + [(lerp(sh[sx], arms[sx][1], 0.25), arms[sx][2], 0.62) for sx in (-1, 1)]
    vh = head_R
    vt = config.fdm_pick(1.0, 1.0)
    pv = config.fdm_pick((0.66, 0.6, 0.44, 0.32, 0.26), (0.85, 0.8, 0.72, 0.66, 0.62))
    v_ctrl = [tor((0, 0.15, -0.5)), tor((0, -0.05, 1.5)), tor((0, -0.25, 3.2)), neck0, lerp(neck0, neck1, 0.55),
              neck1 + vh @ np.array([0, -0.6, -0.35]), head_c + vh @ np.array([0, -1.6, -0.55])]
    v_pitch = [pv[0], pv[0], pv[1], pv[2], pv[3], pv[4], pv[4]]
    v_ang = [vt, vt * 1.05, vt * 1.0, 0.95, 0.9, 0.95, 0.85]
    tmp = BodyLine([list(q) + [1.0] for q in v_ctrl], lean @ np.array([0, -1.0, 0]))
    s_in, s_out = 0.3, tmp.L - 0.5  # scutes begin above the crotch and grade into granules under the jaw
    vent = BodyLine([list(q) + [p_, a_, s_in, s_out] for q, p_, a_ in zip(v_ctrl, v_pitch, v_ang)], lean @ np.array([0, -1.0, 0]))
    pd = config.fdm_pick((0.4, 0.5, 0.56, 0.5, 0.38, 0.28), (0.72, 0.78, 0.82, 0.8, 0.72, 0.68))
    i_t = [int(n * t) for t in (0.0, 0.35, 0.7)] + [n - 1]
    d_ctrl = [head_c + head_R @ np.array([0, 0.75, 0.35]), neck1 + head_R @ np.array([0, 0.1, 0.1]), lerp(neck0, neck1, 0.5),
              tor((0, 0.35, 4.1)), tor((0, 0.45, 2.4)), tor((0, 0.45, 0.6))] + [tail_pts[i] for i in i_t]
    d_pitch = [pd[0], pd[0], pd[0], pd[1], pd[2], pd[2], pd[3], pd[3], pd[4], pd[5]]
    d_ang = [0.7, 0.75, 0.85, 0.9, 0.85, 0.85, 1.1, 1.3, 1.35, 1.4]
    dors = BodyLine([list(q) + [p_, a_] for q, p_, a_ in zip(d_ctrl, d_pitch, d_ang)], head_R @ np.array([0, 0.3, 1.0]))

    def w_plate(X):
        Hh = (X - head_c) @ head_R
        return capsule_w(X, [hinfo["snout"]]) * _smoothstep(-0.1, 0.3, Hh[:, 2] + 0.08 * Hh[:, 1]) * _smoothstep(1.0, 0.5, Hh[:, 1])

    def w_fine(X):
        return capsule_w(X, fine_caps)

    def w_limb(X):
        return capsule_w(X, limb_caps) * (1 - capsule_w(X, [(tor((0, 0, -0.3)), tor((0, -0.2, 4.0)), 1.25)]))

    kobold_skin(f, vent, dors, w_fine, w_plate, w_limb, lean, pc, head_R, head_c, seed)
    skull_details(f, head_c, head_R)
    f.apply_ops(hops)
    for op, p, k in claws:
        f.apply(p, op, k)
    # ---- crest: small recurved spines from the nape down the spine and most of the tail, shrinking aft
    s_nape = float(dors.s[dors.tree.query(neck1)[1]])
    dorsal_spines(f, dors, s_nape - 0.2, dors.L * 0.82, seed, rooted=pose.get("rooted_spines", False))
    ctx = {"Z": Z, "H": H, "tor": tor, "lean": lean, "pc": pc, "arms": arms, "sh": sh, "head_c": head_c, "head_R": head_R,
           "neck0": neck0, "neck1": neck1}
    gear(f, ctx)
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    sc = float(pose.get("scale", 1.0))
    if sc != 1.0:
        m_body = m_body.translate((0, 0, -H)).scale((sc, sc, sc)).translate((0, 0, H))
    cz = head_c + head_R @ np.array(CRANIUM[0], float)
    ext = math.sqrt(sum((head_R[2, i] * r) ** 2 for i, r in enumerate(CRANIUM[1])))
    top = float(cz[2] + ext - H) * sc
    base, _ = textured_base(D, pose.get("base", "earth"), seed=seed)
    return base + m_body, top
