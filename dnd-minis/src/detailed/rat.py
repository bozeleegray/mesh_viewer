"""Giant Rat (#66), Small, 25 mm base: a brown (sewer) rat scaled up, crouched low on all fours with the
head lowered and turned a little to its right, sniffing and snarling; the long tail lies on the sewer
cobbles around its left side.

Realism pass: long, low body with an arched back rising to a heavy rump, haunches over plantigrade hind
feet (long soles, five toes, the middle three longest, claws); slim forelimbs on small planted hands
(four splayed fingers and a thumb nub, claws). Long tapering head: a wedge from the cranium to a pointed
muzzle with puffy whisker pads (staggered rows of whisker-follicle dimples: free whiskers at the minimum
feature size read as tusks), a small rhinarium with nostril slits over a split upper lip, the lip lifted
off a pair of yellow chisel incisors with the longer lower pair behind (mouth a little open); small dark
almond eyes set in shallow sockets; smaller rounded ears set low on the back of the skull,
half-ellipsoid cupped shells with a rolled rim and an ear-canal hollow at the base of the concha. Coarse
directional lock fur flowing back from the nose over the body: short and close on the face and legs,
coarser along the back, longest (guard hairs) over the rump. The tail tapers strongly from a thick root
to a fine tip, with fine shallow scale rings (staggered tiles on resin; smooth where it leaves a furred
sheath at the root) and sparse short hairs lying along it (resin).

Conventions: millimetres, Z up, the rat faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Sphere, field_from_ops, rot_matrix
from detailed.bugbear import LockFur
from detailed.canine import _basis, _n, _tip, fur_pass, leg_ops, paw_frame

META = {"name": "Giant Rat", "diam": 25.0, "size": "S", "height": 9.0, "color": (150, 138, 128)}
TAGS = {"category": "monster", "race": "giant rat", "creature_type": "beast", "role": "animal",
        "weapons": [], "gear": [], "armor": "none", "features": ["snarl", "whiskers", "fur", "claws", "tail"], "pose": "crouching"}
HEAD_TOP = None


def lerp(a, b, t):
    a = np.asarray(a, float)
    return a + (np.asarray(b, float) - a) * t


# ------------------------------------------------------------------ hands and feet
def hand_ops(c, f, length=0.75, width=0.85):
    """Forefoot planted on the ground: small palm from the wrist c forward along f, four splayed
    fingers and a thumb nub on the inner side. Returns (body ops, detail ops)."""
    M = paw_frame(f, (0, 0, 1))  # columns: side, forward, up
    P = lambda q: np.asarray(c, float) + M @ np.asarray(q, float)
    rf = config.r_feature
    body, det = [], []
    body.append(("add", Ellipsoid(P((0, length * 0.45, 0.3)), (width / 2, length * 0.55, 0.3), M), 0.1))
    fingers = ((-0.3, -32, 0.55), (-0.1, -10, 0.72), (0.1, 10, 0.72), (0.3, 32, 0.55))
    for x, a, ln in fingers:
        b = P((x * width, length * 0.8, 0.26))
        d = M @ _n((math.sin(math.radians(a)), math.cos(math.radians(a)), -0.25))
        tip = b + d * ln
        body.append(("add", Cone(b, tip, rf(0.17), rf(0.15)), 0.08))
        det.append(("add", Cone(tip + d * 0.02, tip + d * 0.3 + np.array([0, 0, -0.18]), rf(0.12), _tip(0.05)), 0.03))
    return body, det


def foot_ops(heel, f, length=3.1, width=1.15):
    """Plantigrade hind foot: long sole from the heel forward along f, five toes (inner one short,
    middle three longest), claws. Returns (body ops, detail ops)."""
    M = paw_frame(f, (0, 0, 1))
    P = lambda q: np.asarray(heel, float) + M @ np.asarray(q, float)
    rf = config.r_feature
    body, det = [], []
    body.append(("add", Cone(P((0, 0.25, 0.42)), P((0, length * 0.72, 0.3)), 0.42, width * 0.42), 0.2))  # sole
    body.append(("add", Ellipsoid(P((0, length * 0.7, 0.28)), (width * 0.5, length * 0.22, 0.28), M), 0.15))  # ball
    toes = ((-0.44, -30, 0.55), (-0.22, -12, 0.95), (0.0, 0, 1.05), (0.22, 12, 0.95), (0.44, 30, 0.75))
    for x, a, ln in toes:
        b = P((x * width, length * 0.78 - 0.25 * abs(x), 0.25))
        d = M @ _n((math.sin(math.radians(a)), math.cos(math.radians(a)), -0.2))
        k1 = b + d * ln * 0.5 + np.array([0, 0, 0.05])
        tip = b + d * ln
        body.append(("add", Cone(b, k1, rf(0.2), rf(0.18)), 0.08))
        body.append(("add", Cone(k1, tip, rf(0.18), rf(0.16)), 0.05))
        det.append(("add", Cone(tip + d * 0.02, tip + d * 0.34 + np.array([0, 0, -0.2]), rf(0.13), _tip(0.05)), 0.03))
    return body, det


# ------------------------------------------------------------------ tail
def tail_curve():
    """Centre line of the tail: back and down out of the rump to the cobbles, then lying on the ground
    around the rat's left side toward the front. Catmull-Rom through control points."""
    R, H, R_top = base_dims(META["diam"])
    g = H + 0.15
    ctrl = np.array([(0.0, 6.3, g + 3.3), (0.2, 7.9, g + 2.3), (0.6, 9.3, H + 1.25), (2.3, 10.2, H + 0.95),
                     (5.0, 9.4, H + 0.85), (7.4, 7.0, H + 0.75), (8.8, 3.8, H + 0.68), (9.25, 0.4, H + 0.62),
                     (8.7, -3.0, H + 0.58), (7.3, -5.9, H + 0.56), (5.3, -7.9, H + 0.62), (3.5, -8.6, H + 0.85)])
    pts = []
    c = np.vstack([ctrl[0] * 2 - ctrl[1], ctrl, ctrl[-1] * 2 - ctrl[-2]])
    for i in range(1, len(c) - 2):
        p0, p1, p2, p3 = c[i - 1], c[i], c[i + 1], c[i + 2]
        for t in np.linspace(0, 1, 8, endpoint=False):
            t2, t3 = t * t, t * t * t
            pts.append(0.5 * ((2 * p1) + (-p0 + p2) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t2 + (-p0 + 3 * p1 - 3 * p2 + p3) * t3))
    pts.append(ctrl[-1])
    return np.asarray(pts)


def transport_frames(pts):
    """Parallel-transported normals along a polyline (one per segment)."""
    T = [_n(pts[i + 1] - pts[i]) for i in range(len(pts) - 1)]
    N = [_n(np.cross(T[0], (0, 0, 1)) if abs(T[0][2]) < 0.9 else np.cross(T[0], (1, 0, 0)))]
    for i in range(1, len(T)):
        n = N[-1] - T[i] * (N[-1] @ T[i])
        N.append(_n(n))
    return np.asarray(N)


class ScaledTail(Func):
    """Tapered tube along a polyline (points, radii) with shallow scale rings every `pitch` mm of
    arc length (s0 = arc length at the first point) and, if `tiles`, staggered seams splitting each
    ring into `tiles` scales around the tail. Groove depth `amp` (mm)."""

    def __init__(self, pts, radii, normals, s0, pitch, amp, tiles=0):
        self.p = np.asarray(pts, float)
        self.r = np.asarray(radii, float)
        self.N = np.asarray(normals, float)
        seg = np.linalg.norm(np.diff(self.p, axis=0), axis=1)
        self.s = s0 + np.concatenate([[0.0], np.cumsum(seg)])
        self.pitch, self.amp, self.tiles = float(pitch), float(amp), int(tiles)
        rm = self.r.max()
        super().__init__(self._d, self.p.min(0) - rm - 0.2, self.p.max(0) + rm + 0.2)

    def _d(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        best = np.full(X.shape, 1e3, np.float32)
        for i in range(len(self.p) - 1):
            a, b = self.p[i], self.p[i + 1]
            ba = b - a
            L2 = float(ba @ ba) + 1e-12
            px, py, pz = X - a[0], Y - a[1], Z - a[2]
            t = np.clip((px * ba[0] + py * ba[1] + pz * ba[2]) / L2, 0.0, 1.0)
            qx, qy, qz = px - ba[0] * t, py - ba[1] * t, pz - ba[2] * t
            r = self.r[i] + (self.r[i + 1] - self.r[i]) * t
            s = self.s[i] + (self.s[i + 1] - self.s[i]) * t
            fs = s / self.pitch
            fr = fs - np.floor(fs)
            # each ring of scales overlaps the next toward the tip: a step at the ring edge easing back up
            ring = np.clip(1.0 - fr / 0.35, 0.0, 1.0) ** 2
            if self.tiles:
                n = self.N[i]
                bvec = np.cross(_n(ba), n)
                th = np.arctan2(qx * bvec[0] + qy * bvec[1] + qz * bvec[2], qx * n[0] + qy * n[1] + qz * n[2])
                fa = th / (2 * np.pi) * self.tiles + 0.5 * (np.floor(fs) % 2)
                seam = np.clip(1.0 - np.abs(fa - np.round(fa)) / 0.1, 0.0, 1.0) ** 2
                ring = np.maximum(ring, 0.4 * seam)  # faint seams between the scales of a ring
            fade = np.clip((s - 1.2) / 1.5, 0.0, 1.0)  # smooth where the tail leaves the furred rump
            d = np.sqrt(qx * qx + qy * qy + qz * qz) - r + self.amp * ring * fade
            best = np.minimum(best, d)
        return best


def tail_ops(seed=0):
    pts = tail_curve()
    n = len(pts)
    seg = np.linalg.norm(np.diff(pts, axis=0), axis=1)
    s = np.concatenate([[0.0], np.cumsum(seg)])
    t = s / s[-1]
    pitch, amp = config.fdm_pick(0.28, 0.7), config.fdm_pick(0.05, 0.08)
    r_tip = config.r_haft(0.45) + amp  # groove floor stays at the haft minimum
    radii = r_tip + (1.2 - r_tip) * (1.0 - t) ** 1.7  # thick root, strong taper to a fine tip
    N = transport_frames(pts)
    tiles = 0 if config.FDM else 14
    ops = []
    for i0 in range(0, n - 1, 8):  # chunks keep each primitive's bounding box small
        i1 = min(n, i0 + 9)
        ops.append(("add", ScaledTail(pts[i0:i1], radii[i0:i1], N[i0:i1 - 1], s[i0], pitch, amp, tiles), 0.0))
    # sparse short hairs lying along the tail, out of the ring edges (resin only: far below FDM detail)
    hairs = []
    if not config.FDM:
        rng = np.random.default_rng(seed)
        for k in range(4, n - 8, 3):
            T = _n(pts[k + 1] - pts[k])
            a = rng.uniform(0, 2 * np.pi)
            Nk = N[min(k, len(N) - 1)]
            u = _n(Nk * math.cos(a) + np.cross(T, Nk) * math.sin(a))
            if u[2] < -0.3:  # not on the underside, against the cobbles
                continue
            p0 = pts[k] + u * (radii[k] - 0.05)
            hairs.append(("add", Cone(p0, p0 + T * 0.55 + u * 0.06, 0.1, 0.06), 0.03))
    return ops, hairs, pts, radii


# ------------------------------------------------------------------ ears
class CupEar(Func):
    """Rounded ear: half of a thin ellipsoidal shell (outline semi-axes a along `up`, b across, cup
    depth `depth`, wall t at the bottom of the cup, `lip` at the edge), open toward `opening`, with a
    rolled rim of tube radius rr round the edge."""

    def __init__(self, c, opening, up, a, b, depth, t, lip, rr):
        self.c = np.asarray(c, float)
        self.n = _n(opening)
        self.U = _n(np.asarray(up, float) - self.n * (np.asarray(up, float) @ self.n))
        self.V = np.cross(self.n, self.U)
        M = np.stack([self.V, self.U, self.n], 1)  # local x across, y up, z toward the opening
        self.outer = Ellipsoid(self.c, (b, a, depth + t), M)
        self.inner = Ellipsoid(self.c, (b - lip, a - lip, depth), M)
        ang = np.linspace(0, 2 * np.pi, 29)
        ring = [self.c + self.V * (b - lip / 2) * math.cos(q) + self.U * (a - lip / 2) * math.sin(q) for q in ang]
        self.rim = [Cone(ring[i], ring[i + 1], rr) for i in range(len(ring) - 1)] if rr > 0 else []
        e = max(a, b) + depth + t + rr + 0.1
        super().__init__(self._d, self.c - e, self.c + e)

    def _d(self, X, Y, Z):
        n = self.n
        w = n[0] * (X - self.c[0]) + n[1] * (Y - self.c[1]) + n[2] * (Z - self.c[2])
        d = np.maximum(np.maximum(self.outer(X, Y, Z), -self.inner(X, Y, Z)), w)
        for r in self.rim:
            d = np.minimum(d, r(X, Y, Z))
        return d


def ear_ops(info):
    """Smaller rounded ears on the back of the skull, carried up, out and a little back, cups facing
    forward-out; an ear-canal hollow at the base of the concha. Applied after the fur pass."""
    P, R = info["P"], info["R"]
    # thin, nearly naked shells with a plain edge: the rolled tube rim read as a ring doughnut
    t = config.fdm_pick(0.6, 1.0)
    lip = config.fdm_pick(0.62, 1.0)
    rr = 0.0
    ops = []
    for sx in (-1, 1):
        root = P((sx * 1.05, 0.8, 0.6))
        up = R @ _n((sx * 0.85, 0.75, 0.75))
        opening = R @ _n((sx * 0.9, -0.7, 0.25))
        c = root + up * 0.72 + opening * 0.2
        ops.append(("add", Ellipsoid(lerp(root, c, 0.2) - opening * 0.25, (0.45, 0.35, 0.45), _basis(up, opening)), 0.25))  # ear root, behind the cup
        ops.append(("add", CupEar(c, opening, up, 1.15, 0.98, 0.34, t, lip, rr), 0.15))
        ops.append(("sub", Sphere(c - up * 0.5 - opening * 0.12, 0.24), 0.1))  # ear canal at the base of the concha
    return ops


# ------------------------------------------------------------------ head
def head_ops(c, R, s=1.0):
    """Rat head. c: cranium centre, R: local-to-world rotation (local -Y forward).
    Returns (body ops, detail ops, info)."""
    C = np.asarray(c, float)
    def P(q):  # the muzzle (local y < -1.5) is drawn in a little: a long head, not a shrew's
        q = np.array(q, float)
        if q[1] < -1.5:
            q[1] = -1.5 + (q[1] + 1.5) * 0.88
        return C + s * (R @ q)

    E = lambda q, rad, rr=None: Ellipsoid(P(q), np.asarray(rad, float) * s, R if rr is None else R @ rr)
    body, det = [], []
    body.append(("add", E((0, 0.35, 0.05), (1.5, 1.85, 1.3)), 0.0))  # cranium
    for sx in (-1, 1):
        body.append(("add", E((sx * 0.85, -0.85, -0.35), (0.8, 1.2, 0.85)), 0.5))  # cheeks / zygomatic arch
    # muzzle: a long wedge tapering to the nose, flat-topped profile
    for q, rad in (((0, -1.9, -0.2), (1.05, 1.45, 0.95)), ((0, -3.0, -0.3), (0.78, 1.15, 0.72)),
                   ((0, -3.85, -0.36), (0.56, 0.7, 0.54))):
        body.append(("add", E(q, rad), 0.45))
    for sx in (-1, 1):
        body.append(("add", E((sx * 0.46, -3.55, -0.6), (0.52, 0.75, 0.5)), 0.25))  # puffy whisker pads
    # snarl: lower jaw dropped 9 degrees about the hinge, mouth gap under the lifted lip
    hinge = np.array((0, -0.8, -0.9))
    Rj = rot_matrix(9, 0, 0)
    J = lambda q: P(hinge + Rj @ (np.asarray(q, float) - hinge))
    body.append(("sub", Ellipsoid(P((0, -3.4, -1.12)), np.array((0.42, 0.95, 0.2)) * s, R @ rot_matrix(7, 0, 0)), 0.08))
    for q, rad in (((0, -2.2, -1.0), (0.62, 1.25, 0.4)), ((0, -3.1, -1.05), (0.4, 0.55, 0.28))):
        body.append(("add", Ellipsoid(J(q), np.asarray(rad) * s, R @ Rj), 0.3))
    # ---- crisp details
    det.append(("add", E((0, -4.47, -0.36), (0.3, 0.2, 0.25)), 0.14))  # rhinarium
    for sx in (-1, 1):
        det.append(("sub", Ellipsoid(P((sx * 0.15, -4.8, -0.36)), np.array((0.06, 0.07, 0.11)) * s, R @ rot_matrix(0, sx * 35, 0)), 0.03))  # nostrils
    det.append(("sub", Cone(P((0, -4.72, -0.55)), P((0, -4.28, -1.02)), 0.055), 0.04))  # split upper lip
    # incisors: upper pair a single chisel under the split lip (split by a groove on resin), lower pair
    # longer, from the dropped jaw tip, behind it
    wi = config.fdm_pick(0.3, 0.5)
    di = config.fdm_pick(0.26, 0.5)
    det.append(("add", Box(P((0, -4.12, -1.02)), np.array((wi, di, 0.34)) * s, 0.08, R @ rot_matrix(-12, 0, 0)), 0.05))
    det.append(("add", Box(J((0, -3.62, -1.22)), np.array((wi * 0.9, di * 0.9, 0.38)) * s, 0.08, R @ Rj @ rot_matrix(22, 0, 0)), 0.05))
    if not config.FDM:  # the cleft between the two teeth of each pair
        det.append(("sub", Cone(P((0, -4.45, -0.95)), P((0, -4.5, -1.45)), 0.035), 0.01))
        det.append(("sub", Cone(J((0, -3.95, -1.0)), J((0, -3.9, -1.5)), 0.035), 0.01))
    eyes = [(P((sx * 0.72, -1.25, 0.32)), R @ _n((sx * 0.9, -0.45, 0.45))) for sx in (-1, 1)]
    pads = [(P((sx * 0.3, -3.5, -0.6)), R @ _n((sx * 1.0, -0.3, 0.05)), sx) for sx in (-1, 1)]
    info = {"eyes": eyes, "pads": pads, "R": R, "P": P, "nose": P((0, -4.5, -0.4)),
            "muzzle0": P((0, -2.2, -0.3)), "muzzle1": P((0, -4.2, -0.6)), "skull": P((0, 0.4, 0.3)),
            "brow": P((0, -1.1, 0.3)), "jaw0": J((0, -2.3, -1.2)), "jaw1": J((0, -3.4, -1.25))}
    return body, det, info


def head_surface_details(f, info):
    """Eyes and whisker follicles, placed on the furred surface."""
    R = info["R"]
    for o, d in info["eyes"]:
        p = f.surface_point(o, d)
        if p is None:
            continue
        n = _n(d)
        Re = _basis(n, (0, 0, 1))
        f.sub(Ellipsoid(p + n * 0.05, np.array([0.44, 0.34, 0.28]), Re), k=0.1)  # shallow socket
        f.add(Ellipsoid(p - n * 0.2, np.array([0.33, 0.27, 0.3]), Re), k=0.03)  # small dark eye, set in it
    for o, d, sx in info["pads"]:
        # whisker roots: staggered rows of follicle dimples on each pad (5, 4, 3 from upper to lower)
        rows = (5, 4, 3) if not config.FDM else (3, 2)
        roots = []
        for row, cols in enumerate(rows):
            v = -0.3 + 0.55 * row / max(len(rows) - 1, 1)
            for col in range(cols):
                u = -0.6 + 1.05 * (col + 0.5 * (row % 2)) / max(rows[0] - 1, 1)
                dd = R @ _n((sx * 1.0, u, -v))
                p = f.surface_point(o, dd)
                if p is not None:
                    roots.append(p)
        for p in roots:
            f.sub(Sphere(p, config.fdm_pick(0.09, 0.18)), k=0.02)

# ------------------------------------------------------------------ model
def build(seed=31):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(0.075)
    g = H + 0.15
    ops, det = [], []
    # ---- torso: long and low, the back arching up to a heavy rump
    ops += [("add", Ellipsoid((0, 3.5, g + 3.85), (2.9, 3.2, 3.05)), 0.0),  # rump
            ("add", Ellipsoid((0, 0.6, g + 3.95), (2.45, 3.1, 2.75)), 1.1),  # loin, top of the arch
            ("add", Ellipsoid((0, -2.5, g + 3.2), (2.0, 2.6, 2.15)), 1.0),  # thorax
            ("add", Ellipsoid((0, 0.2, g + 2.5), (2.05, 3.4, 1.6)), 0.8),  # belly
            ("add", Ellipsoid((0, 6.1, g + 3.35), (1.45, 1.3, 1.5)), 0.7),  # tail root
            ("add", Cone((0, 6.4, g + 3.25), (0.12, 7.5, g + 2.6), 1.35, 1.2), 0.5)]  # furred sheath over the tail root
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid((sx * 2.0, 3.3, g + 2.8), (1.35, 2.45, 2.05), rot_matrix(-22, 0, 0)), 0.8))  # haunches
        ops.append(("add", Ellipsoid((sx * 1.55, -2.6, g + 2.9), (0.95, 1.35, 1.45), rot_matrix(-20, 0, 0)), 0.6))  # shoulders
    # ---- neck and head, lowered and turned a little to the rat's right: sniffing, snarling
    head_c = np.array([-0.35, -6.1, g + 4.5])
    head_R = rot_matrix(16.0, 0.0, -11.0)
    ops.append(("add", Cone((0, -2.9, g + 3.6), (-0.25, -5.3, g + 4.4), 2.0, 1.75), 0.9))  # neck
    hb, hd, info = head_ops(head_c, head_R, s=1.16)
    ops += hb
    det += hd
    # ---- legs (front: shoulder, elbow, wrist; hind: hip, knee, heel)
    legs = {"rf": ([(-1.6, -2.7, g + 2.7), (-1.75, -2.2, g + 1.35), (-1.75, -3.6, g + 0.45)], [0.95, 0.7, 0.45]),
            "lf": ([(1.6, -2.7, g + 2.7), (1.8, -2.45, g + 1.35), (1.85, -4.15, g + 0.45)], [0.95, 0.7, 0.45]),
            "rh": ([(-2.15, 3.8, g + 3.1), (-2.5, 1.7, g + 1.9), (-2.35, 5.0, g + 0.55)], [1.45, 0.85, 0.48]),
            "lh": ([(2.15, 3.8, g + 3.1), (2.5, 1.9, g + 1.9), (2.35, 5.2, g + 0.55)], [1.45, 0.85, 0.48])}
    for key, (J, r) in legs.items():
        ops += leg_ops(J, [config.r_haft(x) for x in r], k=0.25)
    hands = {"rf": ((-1.75, -3.6, g - 0.12), (-0.2, -1, 0)), "lf": ((1.85, -4.15, g - 0.12), (0.15, -1, 0))}
    feet = {"rh": ((-2.35, 5.25, g - 0.12), (-0.12, -1, 0)), "lh": ((2.35, 5.45, g - 0.12), (0.1, -1, 0))}
    for c, fdir in hands.values():
        b, d = hand_ops(c, fdir)
        ops += b
        det += d
    for c, fdir in feet.values():
        b, d = foot_ops(c, fdir)
        ops += b
        det += d
    # thumb nubs on the inner side of each hand
    for key, (c, fdir) in hands.items():
        sx = 1 if key[0] == "l" else -1
        M = paw_frame(fdir, (0, 0, 1))
        p = np.asarray(c, float) + M @ np.array((0, 0.35, 0.22)) + np.array([-sx * 0.42, 0, 0])
        ops.append(("add", Sphere(p, config.r_feature(0.2)), 0.08))
    # ---- field sized to the body
    los, his = zip(*[p.bbox() for op, p, _k in ops + det if op == "add"])
    lo, hi = np.min(los, 0) - 1.4, np.max(his, 0) + 1.6
    f = Field(lo, hi, h)
    f.apply_ops(ops)  # windows sized to the largest later blend radius (#99)
    # ---- coarse directional lock fur: from the nose back over the body; short on the head and legs,
    # longest over the rump
    hR = head_R
    LO = [(np.asarray(J[1], float), np.asarray(J[2], float), 0.75) for J, _ in legs.values()]
    UP = [(np.asarray(J[0], float), np.asarray(J[1], float), 1.1) for J, _ in legs.values()]
    regions = [
        LockFur([(info["muzzle0"], info["muzzle1"], 0.9)], hR @ np.array([0, 1.0, 0.15]), 0.16, 0.3, 0.035, seed),  # muzzle
        LockFur([(info["brow"], info["skull"], 1.6), (head_c + hR @ np.array([0, 0.3, -0.8]), head_c + hR @ np.array([0, -1.5, -0.6]), 1.0)],
                hR @ np.array([0, 1.0, 0.1]), 0.22, 0.5, 0.06, seed + 1),  # crown, cheeks
        LockFur([((0, -4.6, g + 3.9), (0, -2.0, g + 4.9), 1.9)], (0, 1.0, -0.15), 0.3, 0.8, 0.09, seed + 2),  # nape, shoulders
        LockFur([((0, -1.5, g + 6.0), (0, 3.0, g + 6.6), 1.9)], (0, 1.0, -0.1), 0.3, 1.4, 0.095, seed + 3),  # along the spine
        LockFur([((0, 3.2, g + 5.5), (0, 6.2, g + 4.4), 2.9)], (0, 0.75, -0.65), 0.36, 1.7, 0.11, seed + 4),  # rump: guard hairs
        LockFur(UP, (0, 0.25, -1.0), 0.28, 0.7, 0.08, seed + 5),  # upper legs: down
        LockFur(LO, (0, 0.1, -1.0), 0.2, 0.35, 0.035, seed + 6),  # lower legs: short and close
        LockFur([((0, -2.5, g + 1.2), (0, 2.5, g + 1.1), 1.6)], (0, 0.5, -0.85), 0.26, 0.6, 0.06, seed + 7),  # belly
    ]
    body_fur = LockFur([], (0, 0.85, -0.5), 0.3, 1.4, 0.09, seed + 8)  # flanks: back and down, sleek and long
    quiet = [(info["muzzle1"], info["nose"], 0.65), (info["jaw0"], info["jaw1"], 0.55)]
    quiet += [(np.asarray(c, float), np.asarray(c, float) + np.array([0, 0, 0.3]), 1.1) for c, _f in hands.values()]
    quiet += [(np.asarray(c, float), np.asarray(c, float) + np.array([0, -2.2, 0.1]) * np.array([1, 1, 1]), 1.0) for c, _f in feet.values()]
    fur_pass(f, regions, body_fur, quiet=quiet, band=0.7)
    for op, p, k in det:
        f.apply(p, op, k)
    for op, p, k in ear_ops(info):
        f.apply(p, op, k)
    head_surface_details(f, info)
    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    m_body = f.to_manifold()
    global HEAD_TOP
    probes = [head_c] + [np.array([0, y, g + 3.0]) for y in (0.0, 1.5, 3.0)]  # crown, top of the arched back
    tops_ = [f.surface_point(o, (0, 0, 1)) for o in probes]
    top = max((q for q in tops_ if q is not None), key=lambda q: q[2], default=None)
    HEAD_TOP = float(top[2] - H) if top is not None else None
    # ---- tail: own field (lock fur stops at the root), root buried in the rump
    tops, hairs, _pts, _r = tail_ops(seed)
    tail = field_from_ops(tops, config.vox(0.05), pad=0.4)
    for op, p, k in hairs:
        tail.apply(p, op, k)
    Zt = tail.grid()[2]
    tail.d = np.maximum(tail.d, (H - 0.6) - np.broadcast_to(Zt, tail.d.shape)).astype(np.float32)
    base, _ = textured_base(D, "cobblestone", seed=seed)
    return base + tail.to_manifold() + m_body


def measure_height(m):
    """Highest point of the head or the arched back above the base top (ears excluded)."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/rat.py",
#  "items": [
#   {"id": "detail:giant_rat", "name": "Giant Rat", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 9.0, "preview": "dnd-minis/previews/detail/giant_rat.jpg", "hp": 7, "armor_class": 12, "challenge": 0.125, "stat_block": "Giant Rat (SRD 5.1)", "engraved": "HP 7",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["beast"],
#     "damage": ["piercing"],
#     "environment": ["caves", "forest", "ruins", "sewer", "swamp", "underdark", "urban"],
#     "features": ["claws", "fur", "snarl", "tail", "whiskers"],
#     "pose": ["crouching"],
#     "race": ["giant rat"],
#     "role": ["animal"]}}
#  ]}
# ///
