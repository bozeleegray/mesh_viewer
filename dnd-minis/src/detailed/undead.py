"""Undead kit (#62, #63, #64): anatomical skeleton parts, a cloth-layer primitive and skeletal hands and feet.

Skeleton: skull (cranium, brow ridge, zygomatic arches, maxilla, hinged mandible with rami and coronoid
processes, upper and lower tooth rows, orbits, inverted-heart nasal aperture), vertebral column (vertebral
bodies, spinous and transverse processes), rib cage (individual ribs from the vertebrae round to costal
cartilage and a sternum; false and floating ribs), clavicles and scapulae, pelvis (sacrum, iliac wings with
crests, ischium and pubis loops round the obturator foramen, acetabular sockets), long bones with real joint
ends (humeral and femoral heads, condyles, tibial plateau, olecranon, malleoli), paired radius / ulna and
tibia / fibula, skeletal hands gripping a haft and skeletal feet.

Garment: the smooth union of body primitives grown by a cloth thickness, kept inside a ragged region and
pierced by ragged holes, for shirts, trousers, sleeves and hoods.

Conventions: millimetres, Z up, figures face -Y, x > 0 is the figure's left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.sdf import Cone, Ellipsoid, Func, Local, Sphere, smax, smin
from detailed.canine import _basis, _n, _tip


def rf(r):
    """Radius of a thin feature: at least half the minimum feature size plus a 0.04 mm margin, so that marching
    cubes cannot erode it below the wall-thickness limit."""
    return max(r, config.min_feature() / 2 + 0.04)


# ------------------------------------------------------------------ curves
def spline(pts, n_per=6):
    """Catmull-Rom spline through pts: dense list of points."""
    P = [np.asarray(p, float) for p in pts]
    P = [2 * P[0] - P[1]] + P + [2 * P[-1] - P[-2]]
    out = []
    for i in range(1, len(P) - 2):
        p0, p1, p2, p3 = P[i - 1], P[i], P[i + 1], P[i + 2]
        for t in np.linspace(0, 1, n_per, endpoint=False):
            out.append(0.5 * (2 * p1 + (p2 - p0) * t + (2 * p0 - 5 * p1 + 4 * p2 - p3) * t * t
                              + (3 * p1 - p0 - 3 * p2 + p3) * t ** 3))
    out.append(P[-2])
    return out


class Tube(Func):
    """Round tube through the points Q with radii rs: the hard union of the round cones between consecutive points,
    so one tube is a single primitive. Blending each short cone into the field on its own (smooth union, blend k)
    leaves a bulge of k / 4 at every joint, a ring every few tenths of a millimetre that reads as a string of beads
    on ribs and long bones."""

    def __init__(self, Q, rs, exact=False):
        C = RoundCone if exact else Cone
        self.segs = [C(Q[i], Q[i + 1], rs[i], rs[i + 1]) for i in range(len(Q) - 1)]
        los, his = zip(*[c.bbox() for c in self.segs])
        super().__init__(self._d, np.min(los, 0), np.max(his, 0))

    def _d(self, X, Y, Z):
        d = None
        for c in self.segs:
            v = c(X, Y, Z)
            d = v if d is None else np.minimum(d, v)
        return d


class RoundCone(Cone):
    """Exact round cone (the hull of the end spheres). Cone interpolates the radius along the projection, so
    each end sphere bulges past the next, steeply tapered segment: a chain of short, steeply tapering cones
    then ripples in rings. With exact round cones the joint sphere is tangent to both segments."""

    def __call__(self, X, Y, Z):
        a, ba = self.a, self.b - self.a
        r1, r2 = self.ra, self.rb
        l2 = float(ba @ ba) + 1e-12
        rr = r1 - r2
        if rr * rr >= l2 * 0.999:  # one sphere swallows the other
            big = (a, r1) if r1 > r2 else (self.b, r2)
            c, r = big
            return np.sqrt((X - c[0]) ** 2 + (Y - c[1]) ** 2 + (Z - c[2]) ** 2) - r
        a2 = l2 - rr * rr
        il2 = 1.0 / l2
        px, py, pz = X - a[0], Y - a[1], Z - a[2]
        y = px * ba[0] + py * ba[1] + pz * ba[2]
        z = y - l2
        qx, qy, qz = px * l2 - ba[0] * y, py * l2 - ba[1] * y, pz * l2 - ba[2] * y
        x2 = qx * qx + qy * qy + qz * qz
        y2, z2 = y * y * l2, z * z * l2
        k = np.sign(rr) * rr * rr * x2
        d_mid = (np.sqrt(np.maximum(x2 * a2 * il2, 0.0)) + y * rr) * il2 - r1
        d_b = np.sqrt(x2 + z2) * il2 - r2
        d_a = np.sqrt(x2 + y2) * il2 - r1
        return np.where(np.sign(z) * a2 * z2 > k, d_b, np.where(np.sign(y) * a2 * y2 < k, d_a, d_mid))


def tube_chunks(Q, rs, n=24, exact=False):
    """A long seamless tube as several Tube primitives of at most n segments sharing their end points, so each
    is evaluated only over its own bounding box (one Tube over a whole coiled body evaluates every segment
    across the whole body's box). Blend the chunks with a small k: they meet end to end with equal radii."""
    Q = np.asarray(Q, float)
    out = []
    for i in range(0, len(Q) - 1, n):
        j = min(i + n, len(Q) - 1)
        out.append(Tube(Q[i:j + 1], list(rs[i:j + 1]), exact))
    return out


class HardUnion(Func):
    """Hard union of the primitives in prims as one primitive, for a chain of segments (bow limbs, straps) that
    must be blended into the field once rather than joint by joint (see Tube)."""

    def __init__(self, prims):
        self.prims = list(prims)
        los, his = zip(*[p.bbox() for p in self.prims])
        super().__init__(self._d, np.min(los, 0), np.max(his, 0))

    def _d(self, X, Y, Z):
        d = None
        for p in self.prims:
            v = np.broadcast_to(p(X, Y, Z), np.broadcast_shapes(np.shape(X), np.shape(Y), np.shape(Z)))
            d = v if d is None else np.minimum(d, v)
        return d


def ik(S, H, a, b, pole):
    """Two-bone chain from S to H with segment lengths a, b; the middle joint bends toward pole."""
    S, H, pole = (np.asarray(x, float) for x in (S, H, pole))
    D = H - S
    L = float(np.linalg.norm(D))
    d = D / L
    L = min(L, (a + b) * 0.999)
    x = (a * a - b * b + L * L) / (2 * L)
    h = math.sqrt(max(a * a - x * x, 0.0))
    p = pole - d * (pole @ d)
    return S + d * x + _n(p) * h


# ------------------------------------------------------------------ cloth
class Garment(Func):
    """Cloth layer: the smooth union (blend k) of `parts` grown by t, kept where keep(X, Y, Z) < 0, minus `holes`.
    Edges and hole rims are bevelled by edge_k: a square 0.35 mm step on a curved limb reads as a sliver to the
    wall-thickness check, because rays cast from the step wall run tangent to the skin."""

    def __init__(self, parts, t, k=0.6, keep=None, holes=(), edge_k=None):
        self.parts, self.t, self.k, self.keep, self.holes = list(parts), float(t), float(k), keep, list(holes)
        self.edge_k = config.fdm_pick(0.22, 0.35) if edge_k is None else float(edge_k)
        los, his = zip(*[p.bbox() for p in self.parts])
        super().__init__(self._d, np.min(los, 0) - t - 0.2, np.max(his, 0) + t + 0.2)

    def _d(self, X, Y, Z):
        d = None
        for p in self.parts:
            v = p(X, Y, Z)
            d = v if d is None else smin(d, v, self.k)
        d = d - self.t
        if self.keep is not None:
            d = smax(d, self.keep(X, Y, Z), self.edge_k)
        for h in self.holes:
            d = smax(d, -h(X, Y, Z), self.edge_k)
        return d


# ------------------------------------------------------------------ trunk
RIB_W = [0.6, 0.8, 0.93, 1.0, 1.0, 0.93]
RIB_D = [0.78, 0.9, 0.97, 1.0, 0.98, 0.9]


# ------------------------------------------------------------------ limbs
def _end(end, inward, side, r, kind):
    ops = []
    if kind == "condyle":  # two rounded knuckles side by side across the joint
        for s_ in (-1, 1):
            ops.append(("add", Sphere(end + side * s_ * r * 0.72 + inward * r * 0.3, r * 0.95), 0.25))
    elif kind == "plateau":  # broad, flat proximal tibia / ulna
        ops.append(("add", Ellipsoid(end + inward * r * 0.55, (r * 1.3, r * 1.55, r * 0.7), _basis(inward, side)), 0.3))
    elif kind == "head":  # rounded proximal humerus
        ops.append(("add", Sphere(end + inward * r * 0.4, r * 1.3), 0.3))
    elif kind == "knob":  # wrist / ankle end
        ops.append(("add", Ellipsoid(end + inward * r * 0.4, (r * 1.15, r * 1.35, r * 0.85), _basis(inward, side)), 0.25))
    return ops


def long_bone_ops(a, b, r, side, top="none", bottom="none"):
    """Long bone from a to b: a shaft waisted in the middle, with joint ends of the given kinds."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    d = _n(b - a)
    side = np.asarray(side, float)
    side = _n(side - d * (side @ d))
    m = (a + b) / 2
    r = config.r_haft(r)
    rw = rf(r * 0.82)  # waist of the shaft
    ops = [("add", Cone(a + d * r * 0.5, m, r, rw), 0.0), ("add", Cone(m, b - d * r * 0.5, rw, r), 0.0)]
    ops += _end(a, d, side, r, top)
    ops += _end(b, -d, side, r, bottom)
    return ops


def bend_dir(a, j, b, fallback):
    """Unit vector pointing out of the bend at joint j (the elbow or knee point)."""
    v = _n(j - a) + _n(j - b)
    return _n(v) if np.linalg.norm(v) > 1e-3 else _n(fallback)


def leg_ops(Hp, K, A, lateral, fwd, r=0.6):
    """Femur (head and neck, greater trochanter, condyles), patella, tibia and fibula."""
    Hp, K, A = (np.asarray(x, float) for x in (Hp, K, A))
    lateral = _n(lateral)
    ops = [("add", Sphere(Hp, 0.5), 0.1)]  # femoral head in the acetabulum
    neck = Hp + lateral * 0.9 - np.array([0, 0, 0.45])
    ops.append(("add", Cone(Hp, neck, 0.4, 0.45), 0.15))
    ops.append(("add", Sphere(neck + lateral * 0.25 + np.array([0, 0, 0.3]), 0.5), 0.2))  # greater trochanter
    ops += long_bone_ops(neck, K, r, lateral, bottom="condyle")
    knee_front = bend_dir(Hp, K, A, fwd)
    ops.append(("add", Ellipsoid(K + knee_front * 0.72, (0.42, 0.3, 0.5), _basis((0, 0, 1), knee_front)), 0.15))  # patella
    ops += long_bone_ops(K, A, r * 0.88, lateral, top="plateau", bottom="knob")
    ops += long_bone_ops(K + lateral * 0.62 - knee_front * 0.25, A + lateral * 0.5 - knee_front * 0.05, 0.3, lateral,
                         top="knob", bottom="knob")  # fibula
    return ops


# ------------------------------------------------------------------ whole skeleton
def notch_and_rust_ops(tip, direction, blade_len, seed, spin=0.0, n_notch=5, n_pit=8):
    """Edge notches and rust pits for a blade made by parts.sword_ops with the same tip, direction and spin."""
    from detailkit.sdf import frame, rot_matrix
    u, v, w = frame(direction)
    Rm = np.stack([u, v, w], 1) @ rot_matrix(0, 0, spin)
    L = Local(tip, Rm)
    T = max(0.5, config.min_feature() / 2 + 0.2)
    rng = np.random.default_rng(seed)
    ops = []
    for _ in range(n_notch):
        z = rng.uniform(1.8, blade_len - 1.0)
        sgn = rng.choice([-1, 1])
        ops.append(("sub", L.sphere((sgn * 1.05, 0, z), rng.uniform(0.3, 0.4)), 0.04))
    for _ in range(n_pit):
        z = rng.uniform(1.2, blade_len - 0.4)
        x = rng.uniform(-0.6, 0.6)
        sgn = rng.choice([-1, 1])
        ops.append(("sub", L.sphere((x, sgn * (T + 0.1), z), rng.uniform(0.17, 0.24)), 0.05))
    return ops
