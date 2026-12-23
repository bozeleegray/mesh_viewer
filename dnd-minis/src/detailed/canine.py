"""Shared canine anatomy for the Wolf (#67) and Dire Wolf (#68).

The body is a smooth union of SDF parts (ribcage, shoulders, loin, croup, thighs, neck, ruff,
digitigrade legs, bushy tail, head). A directional fur pass then displaces a thin band around the
surface: ridged value noise stretched along a per-region flow direction (body: back and down;
legs: down; ruff and mane: back; tail: along the tail; head: from the nose back). Crisp details
(eyes, nose leather, gums, teeth, claws, paw pads, scars) are applied after the fur pass.

Conventions: millimetres, Z up, the animal faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Func, Noise3, Sphere, frame, rot_matrix
from detailed.parts import bezier_tube_ops


# ------------------------------------------------------------------ helpers
def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _basis(c_axis, b_hint):
    """Right-handed columns (a, b, c): c along c_axis, b as close to b_hint as possible."""
    c = _n(c_axis)
    b = np.asarray(b_hint, float)
    b = _n(b - c * (b @ c))
    a = np.cross(b, c)
    return np.stack([a, b, c], 1)


def _tip(r):
    """Radius at a tooth or claw point: tapers freely on resin (a tip under the minimum feature size
    simply prints rounded), clamped to the minimum feature in FDM mode."""
    return config.r_feature(r) if config.FDM else r


def _smoothstep(e0, e1, x):
    t = np.clip((x - e0) / (e1 - e0), 0.0, 1.0)
    return t * t * (3 - 2 * t)


class FlatCone(Func):
    """Tapered, flat, rounded blade (ears): a 2-D round cone from `base` (half width r0) to `tip`
    (half width r1) in the plane spanned by the blade axis and `side`, extruded to thickness t."""

    def __init__(self, base, tip, r0, r1, t, side, rr=0.12):
        self.b0, self.b1 = np.asarray(base, float), np.asarray(tip, float)
        self.r0, self.r1, self.t, self.rr = float(r0), float(r1), float(t), float(rr)
        self.M = _basis(self.b1 - self.b0, side)  # columns: normal(a), width(b), length(c)
        self.L = float(np.linalg.norm(self.b1 - self.b0))
        r = max(self.r0, self.t)
        super().__init__(self._d, np.minimum(self.b0, self.b1) - r, np.maximum(self.b0, self.b1) + r)

    def _d(self, X, Y, Z):
        dx, dy, dz = X - self.b0[0], Y - self.b0[1], Z - self.b0[2]
        M = self.M
        qa = M[0, 0] * dx + M[1, 0] * dy + M[2, 0] * dz
        qb = M[0, 1] * dx + M[1, 1] * dy + M[2, 1] * dz
        qc = M[0, 2] * dx + M[1, 2] * dy + M[2, 2] * dz
        # 2-D round cone in (qb, qc)
        L, r0, r1 = self.L, self.r0, self.r1
        h = np.clip(qc / L, 0.0, 1.0)
        w = np.abs(qb)
        d2 = np.sqrt(w ** 2 + (qc - h * L) ** 2) - (r0 + (r1 - r0) * h)
        da = np.abs(qa) - self.t / 2
        rr = self.rr
        q0, q1 = d2 + rr, da + rr
        return np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - rr


def seg_dist(P, a, b):
    """Distance from points P (N, 3) to segment ab."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    ba = b - a
    t = np.clip(((P - a) @ ba) / (ba @ ba + 1e-12), 0.0, 1.0)
    return np.linalg.norm(P - (a + t[:, None] * ba), axis=1)


def capsule_weight(P, caps):
    """Max over capsules [(a, b, r)] of a soft membership 1 inside r, 0 beyond r + 0.8."""
    w = np.zeros(len(P))
    for a, b, r in caps:
        w = np.maximum(w, _smoothstep(r + 0.8, r - 0.2, seg_dist(P, a, b)))
    return w


# ------------------------------------------------------------------ fur
class FurRegion:
    """caps: capsules that define where this fur applies; flow: fur direction; cell: clump width (mm);
    stretch: clump length / width; amp: groove depth (mm)."""

    def __init__(self, caps, flow, cell, stretch, amp, seed):
        self.caps, self.cell, self.stretch, self.amp = caps, float(cell), float(stretch), float(amp)
        u, v, w = frame(flow)
        self.B = np.stack([u / self.cell, v / self.cell, w / (self.cell * self.stretch)])
        self.noise = Noise3(1.0, seed, n=96)
        self.noise2 = Noise3(1.0, seed + 101, n=96)

    def value(self, P):
        q = P @ self.B.T
        n1 = self.noise(q[:, 0], q[:, 1], q[:, 2])
        n2 = self.noise2(q[:, 0] * 2.1 + 5.0, q[:, 1] * 2.1, q[:, 2] * 2.1)
        # ridged noise: V-grooves along the zero set, i.e. elongated clumps between them
        return self.amp * ((0.42 - np.abs(n1)) + 0.18 * (0.42 - np.abs(n2)))


def fur_pass(field, regions, default, quiet=(), band=0.9):
    """Displace the band |d| < band of the field. regions: [FurRegion]; default: FurRegion used where
    no region applies; quiet: capsules where the fur fades out (nose, lips, pads)."""
    idx = np.nonzero(np.abs(field.d) < band)
    P = field.lo + field.h * np.stack(idx, 1).astype(np.float64)
    wsum = np.zeros(len(P))
    acc = np.zeros(len(P))
    for r in regions:
        w = capsule_weight(P, r.caps)
        sel = w > 1e-3
        if sel.any():
            acc[sel] += w[sel] * r.value(P[sel])
            wsum[sel] += w[sel]
    rest = np.clip(1.0 - wsum, 0.0, 1.0)
    sel = rest > 1e-3
    acc[sel] += rest[sel] * default.value(P[sel])
    wsum = np.maximum(wsum, 1.0)
    fur = acc / wsum
    if quiet:
        fur *= 1.0 - capsule_weight(P, quiet)
    field.d[idx] = (field.d[idx] + fur).astype(np.float32)


# ------------------------------------------------------------------ legs and paws
def leg_ops(joints, radii, k=0.25, muscles=()):
    """Tapered segments through joints with joint knuckles; muscles: [(center, radii, R)]."""
    ops = []
    for i in range(len(joints) - 1):
        ops.append(("add", Cone(joints[i], joints[i + 1], radii[i], radii[i + 1]), k))
        if 0 < i + 1 < len(joints) - 1:
            ops.append(("add", Sphere(joints[i + 1], radii[i + 1] * 1.05), k * 0.6))
    for c, rad, R in muscles:
        ops.append(("add", Ellipsoid(c, rad, R), 0.5))
    return ops


def paw_frame(f, u):
    """Columns (side, toe direction, dorsal) for a paw."""
    f, u = _n(f), _n(u)
    u = _n(u - f * (u @ f))
    return np.stack([np.cross(f, u), f, u], 1)


def paw_ops(c, f, u, s=1.0, front=True, side=1, pads=False, spread=1.0):
    """Paw whose sole centre is c; f: toe direction, u: dorsal direction, s: scale.
    Returns (body ops, detail ops). Detail ops (claws, pads, toe clefts) go after the fur pass.
    side: +1 left paw, -1 right paw (puts the dewclaw on the inner side)."""
    M = paw_frame(f, u)
    P = lambda q: np.asarray(c, float) + s * (M @ np.asarray(q, float))
    rf, rh = config.r_feature, config.r_haft
    body, det = [], []
    body.append(("add", Ellipsoid(P((0, -0.1, 0.6)), np.array([0.92, 1.15, 0.62]) * s, M), 0.0))
    xs = np.array([-0.58, -0.2, 0.2, 0.58]) * spread
    fy = (0.78, 1.02, 1.02, 0.78)
    for x, y in zip(xs, fy):  # four toes
        body.append(("add", Sphere(P((x, y, 0.42)), 0.4 * s), 0.18 * s))
        det.append(("add", Cone(P((x, y + 0.3, 0.5)), P((x * 1.05, y + 0.62, 0.12)), rf(0.2 * s), rf(0.12 * s)), 0.05))
    for x in (-0.39, 0.0, 0.39):  # clefts between the toes on the dorsal side
        det.append(("sub", Cone(P((x * spread, 0.65, 0.95)), P((x * spread, 1.35, 0.55)), 0.09 * s), 0.08 * s))
    if front:  # dewclaw on the inner side, above the paw
        dx = -side * 0.78
        body.append(("add", Sphere(P((dx, -0.35, 1.45)), 0.3 * s), 0.15 * s))
        det.append(("add", Cone(P((dx * 1.05, -0.2, 1.4)), P((dx * 1.12, 0.1, 1.05)), rf(0.16 * s), rf(0.1 * s)), 0.04))
    if pads:  # metacarpal pad and four digital pads on the sole (visible on a raised paw)
        det.append(("add", Ellipsoid(P((0, -0.05, 0.08)), np.array([0.52, 0.42, 0.22]) * s, M), 0.06 * s))
        for x, y in zip(xs, fy):
            det.append(("add", Ellipsoid(P((x * 0.95, y - 0.02, 0.1)), np.array([0.27, 0.27, 0.16]) * s, M), 0.04 * s))
    return body, det


# ------------------------------------------------------------------ head
def head_ops(c, R, s=1.0, wide=1.0, jaw_open=22.0, heavy=1.0, ear_back=0.6, scars=False, ears=True):
    """Snarling canine head. c: cranium centre; R: local-to-world rotation (local -Y is forward);
    s: scale; wide: skull width factor; heavy: jaw and muzzle mass factor; ears=False leaves the ears to
    the caller (the Gnoll's rounded hyena ears).
    Returns (body ops, detail ops, info) where info holds world points used by the fur regions."""
    C = np.asarray(c, float)
    P = lambda q: C + s * (R @ np.asarray(q, float))
    Rl = lambda rx=0.0, ry=0.0, rz=0.0: R @ rot_matrix(rx, ry, rz)
    E = lambda q, rad, rr=None: Ellipsoid(P(q), np.asarray(rad, float) * s, R if rr is None else rr)
    rf = config.r_feature
    w = wide
    body, det, eyes, grooves = [], [], [], []
    body.append(("add", E((0, 0.1, 0.0), (1.85 * w, 2.05, 1.7)), 0.0))  # cranium
    body.append(("add", E((0, 1.3, 0.75), (0.5 * w, 1.0, 0.45)), 0.4 * s))  # sagittal crest / occiput
    body.append(("add", E((0, -1.5, 0.35), (1.45 * w, 1.0, 0.95)), 0.5 * s))  # stop / brow
    for sx in (-1, 1):
        body.append(("add", E((sx * 1.28 * w, -0.9, -0.55), (1.0 * w, 1.25, 0.95)), 0.5 * s))  # cheeks
        body.append(("add", E((sx * 1.55 * w, 0.3, -0.9), (0.85 * w, 1.3, 1.0), Rl(0, 0, sx * 15)), 0.5 * s))  # cheek ruff
    # upper muzzle: three ellipsoids tapering to the nose
    mh = heavy
    for q, rad in (((0, -2.65, -0.25), (1.05 * mh, 1.05, 0.95 * mh)), ((0, -3.7, -0.4), (0.8 * mh, 0.95, 0.7 * mh)),
                   ((0, -4.6, -0.45), (0.6 * mh, 0.6, 0.55 * mh))):
        body.append(("add", E(q, rad), 0.45 * s))
    # snarl: lip curl rolls along both sides of the upper jaw
    for sx in (-1, 1):
        body += bezier_tube_ops(P((sx * 0.98 * mh, -2.2, -0.55)), P((sx * 0.9 * mh, -3.5, -0.48)),
                                P((sx * 0.5 * mh, -4.75, -0.62)), 0.22 * s, 0.17 * s, n=8, k=0.2 * s)
    # open mouth: carve the gap below the upper jaw (the lower jaw is added after)
    Rm = Rl(jaw_open * 0.5, 0, 0)
    body.append(("sub", Ellipsoid(P((0, -3.9, -1.25)), np.array([0.82 * mh, 2.2, 0.42]) * s, Rm), 0.12 * s))
    # lower jaw, hinged below the ear and rotated down by jaw_open
    J = lambda q: P(np.asarray((0, -1.0, -0.9)) + rot_matrix(jaw_open, 0, 0) @ (np.asarray(q, float) - (0, -1.0, -0.9)))
    Rj = Rl(jaw_open, 0, 0)
    for q, rad in (((0, -2.3, -1.45), (0.92 * mh, 1.2, 0.55 * mh)), ((0, -3.45, -1.55), (0.72 * mh, 1.0, 0.45 * mh)),
                   ((0, -4.35, -1.55), (0.55 * mh, 0.55, 0.38 * mh))):
        body.append(("add", Ellipsoid(J(q), np.asarray(rad) * s, Rj), 0.3 * s))
    body.append(("add", Ellipsoid(J((0, -3.3, -1.15)), np.array([0.45 * mh, 1.25, 0.22]) * s, Rj), 0.1 * s))  # tongue
    # ears (flat rounded blades, pinned back by ear_back), with a shallow cup facing forward-out
    for sx in ((-1, 1) if ears else ()):
        b0 = P((sx * 1.05 * w, 0.35, 1.2))
        tip = P((sx * 1.6 * w, 0.35 + 1.0 * ear_back + 0.2, 3.05))
        opening = R @ _n((sx * 0.45, -1.0, 0.15))
        t = config.fdm_pick(0.85, 1.2) * max(1.0, s * 0.8)
        body.append(("add", FlatCone(b0, tip, 0.88 * s, config.r_feature(0.18 * s), t, side=np.cross(opening, tip - b0)), 0.3 * s))
        cup0 = b0 + (tip - b0) * 0.18 + opening * (t * 0.5 + 0.12 * s)
        cup1 = b0 + (tip - b0) * 0.8 + opening * (t * 0.5 + 0.08 * s)
        body.append(("sub", FlatCone(cup0, cup1, 0.5 * s, 0.12 * s, 0.5 * s, side=np.cross(opening, tip - b0)), 0.25 * s))
    # ---- crisp details
    det.append(("add", E((0, -4.98, -0.16), (0.48 * mh, 0.36, 0.34)), 0.12 * s))  # nose leather
    for sx in (-1, 1):
        det.append(("sub", Sphere(P((sx * 0.2, -5.33, -0.2)), 0.13 * s), 0.05 * s))  # nostrils
    det.append(("sub", Cone(P((0, -5.36, -0.28)), P((0, -5.05, -0.62)), 0.06 * s), 0.05 * s))  # philtrum
    for sx in (-1, 1):
        # eye: projected onto the surface after the fur pass (see surface_details); furrowed brow
        eyes.append((P((sx * 0.3 * w, -0.9, 0.3)), R @ _n((sx * 0.62 * w, -1.0, 0.18))))
        body.append(("add", Ellipsoid(P((sx * 0.72 * w, -1.75, 0.95)), np.array([0.6, 0.32, 0.22]) * s, Rl(0, sx * 25, sx * 18)), 0.25 * s))
        # snarl wrinkles on the muzzle side, from the nose bridge back toward the cheek (grooves)
        for k in range(2):
            o = P((0, -3.1 - 0.5 * k, -0.35))
            grooves.append((o, R @ _n((sx * 0.75, -0.2, 1.0)), R @ _n((sx * 1.0, 0.3, 0.15))))
        # gums along the upper jaw edge, and along the lower jaw
        det += bezier_tube_ops(P((sx * 0.86 * mh, -2.4, -0.92)), P((sx * 0.8 * mh, -3.6, -0.92)),
                               P((sx * 0.38 * mh, -4.8, -0.92)), 0.24 * s, 0.2 * s, n=7, k=0.08 * s)
        det += bezier_tube_ops(J((sx * 0.7 * mh, -2.5, -1.0)), J((sx * 0.62 * mh, -3.6, -1.08)),
                               J((sx * 0.3 * mh, -4.55, -1.08)), 0.22 * s, 0.18 * s, n=7, k=0.08 * s)
        # canines (upper down, lower up), carnassial / premolar row
        det.append(("add", Cone(P((sx * 0.56 * mh, -4.15, -0.9)), P((sx * 0.5 * mh, -4.28, -1.75)), rf(0.31 * s), _tip(0.08 * s)), 0.05 * s))
        det.append(("add", Cone(J((sx * 0.44 * mh, -4.0, -1.05)), J((sx * 0.42 * mh, -3.85, -0.35)), rf(0.3 * s), _tip(0.08 * s)), 0.05 * s))
        for k in range(3):
            yk = -3.55 + 0.45 * k
            det.append(("add", Cone(P((sx * 0.72 * mh, yk, -0.92)), P((sx * 0.72 * mh, yk + 0.05, -1.3)), rf(0.24 * s), _tip(0.1 * s)), 0.04 * s))
            det.append(("add", Cone(J((sx * 0.58 * mh, yk + 0.1, -1.05)), J((sx * 0.58 * mh, yk + 0.1, -0.72)), rf(0.22 * s), _tip(0.1 * s)), 0.04 * s))
    for k in range(3):  # snarl wrinkles across the top of the muzzle (grooves)
        o = P((0, -2.8 - 0.45 * k, -0.3))
        grooves.append((o, R @ _n((-0.5, 0, 1.0)), R @ _n((0.5, 0, 1.0))))
    for k in range(6):  # incisors, upper and lower
        x = (-0.45 + 0.18 * k) * mh
        det.append(("add", Sphere(P((x, -4.82 + 0.06 * abs(k - 2.5), -0.98)), rf(0.17 * s)), 0.04 * s))
        det.append(("add", Sphere(J((x * 0.85, -4.55 + 0.05 * abs(k - 2.5), -0.98)), rf(0.15 * s)), 0.04 * s))
    scar = []
    if scars:  # a healed scar across the left eye (projected onto the surface) and a notch in the left ear
        o = P((0.55 * w, -1.7, 0.1))
        scar.append((o, R @ _n((0.15, -0.55, 1.0)), R @ _n((1.0, -0.2, -0.75))))
        tipL = P((1.6 * w, 0.35 + 1.0 * ear_back + 0.2, 3.05))
        baseL = P((1.05 * w, 0.35, 1.2))
        det.append(("sub", Sphere(baseL + (tipL - baseL) * 0.62 + R @ np.array([0.55, 0.3, 0]) * s, 0.32 * s), 0.05 * s))
    info = {"eyes": eyes, "grooves": grooves, "scar": scar, "s": s, "nose": P((0, -5.1, -0.2)), "muzzle0": P((0, -2.4, -0.4)), "muzzle1": P((0, -4.9, -0.6)),
            "jaw0": J((0, -2.3, -1.3)), "jaw1": J((0, -4.5, -1.3)), "brow": P((0, -1.6, 0.6)), "skull": P((0, 0.4, 0.3))}
    return body, det, info


def surface_details(field, info):
    """Eyes and snarl wrinkles placed on the actual (furred) surface: each is found by marching from
    a point inside the head along a direction to the zero crossing of the field."""
    s = info["s"]
    for o, d in info["eyes"]:
        p = field.surface_point(o, d)
        if p is None:
            continue
        n = _n(d)
        Re = _basis(n, (0, 0, 1))  # columns: across the eye, up, out of the head
        field.sub(Ellipsoid(p + n * 0.08 * s, np.array([0.5, 0.32, 0.4]) * s, Re), k=0.12 * s)  # almond socket
        field.add(Sphere(p - n * 0.3 * s, 0.3 * s), k=0.04 * s)  # eyeball, set in under the lids
    for o, d0, d1 in info["grooves"]:
        surface_groove(field, o, d0, d1, 0.12 * s, 0.1 * s)
    for o, d0, d1 in info.get("scar", ()):
        surface_groove(field, o, d0, d1, 0.15 * s, 0.08 * s)


def surface_groove(field, o, d0, d1, r, k, n=9, depth=0.0):
    """Groove that follows the surface: points projected from o along directions swept from d0 to d1,
    joined by cones of radius r centred `depth` below the surface."""
    d0, d1 = _n(d0), _n(d1)
    pts = []
    for t in np.linspace(0.0, 1.0, n):
        d = _n(d0 * (1 - t) + d1 * t)
        p = field.surface_point(o, d)
        if p is not None:
            pts.append(p - d * depth)
    for a, b in zip(pts[:-1], pts[1:]):
        field.sub(Cone(a, b, r), k=k)
