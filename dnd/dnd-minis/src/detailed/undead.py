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
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Local, Sphere, rot_matrix, smax, smin
from detailed.canine import _basis, _n, _tip
from detailed.membrane import Slab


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

def tube_ops(pts, r0, r1=None, k=0.05, n_per=5):
    """Tapered round tube along a Catmull-Rom spline through pts: one seamless primitive (Tube) blended by k."""
    Q = spline(pts, n_per)
    r1 = r0 if r1 is None else r1
    m = len(Q) - 1
    return [("add", Tube(Q, [r0 + (r1 - r0) * i / m for i in range(m + 1)]), k)]


def strap_ops(pts, center, w, t, k=0.08, n_per=4):
    """Flat strap (width w, thickness t) along a spline through pts, its broad face turned away from center."""
    Q = spline(pts, n_per)
    ops = []
    for a, b in zip(Q[:-1], Q[1:]):
        d = _n(b - a)
        mid = (a + b) / 2
        nr = mid - np.asarray(center, float)
        nr = _n(nr - d * (nr @ d))
        wd = np.cross(d, nr)
        ops.append(("add", Box(mid, (w / 2, t / 2, np.linalg.norm(b - a) / 2 + 0.12), min(0.2, t * 0.4),
                               np.stack([wd, nr, d], 1)), k))
    return ops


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


def to_local(c, R, s=1.0):
    """Function (X, Y, Z) -> local coordinates (lx, ly, lz) of the frame world = c + s * R @ local."""
    c, R = np.asarray(c, float), np.asarray(R, float)

    def f(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        return tuple((R[0, i] * dx + R[1, i] * dy + R[2, i] * dz) / s for i in range(3))
    return f


# ------------------------------------------------------------------ skull
def skull_ops(c, R, s=1.0, jaw_open=10.0, teeth=True):
    """Anatomical skull facing local -Y; c is the cranium centre. Returns (ops, info)."""
    L = Local(c, R, s)
    ops = []

    def A(p, k):
        ops.append(("add", p, k))

    def S(p, k):
        ops.append(("sub", p, k))
    A(L.ell((0, 0.3, 0.1), (1.9, 2.3, 2.05)), 0.0)  # cranium
    A(L.ell((0, -1.15, 0.5), (1.7, 1.1, 1.45)), 0.5)  # frontal bone
    A(L.ell((0, 1.55, -0.75), (1.45, 0.9, 1.0)), 0.5)  # occiput
    A(L.ell((0, -1.95, 0.0), (1.55, 0.42, 0.4)), 0.3)  # brow ridge
    A(L.ell((0, -1.7, -1.45), (1.05, 0.85, 0.72)), 0.45)  # maxilla
    for sx in (-1, 1):
        A(L.ell((sx * 1.3, -1.6, -0.78), (0.55, 0.55, 0.42)), 0.25)  # cheekbones
        A(L.cone((sx * 1.45, -1.3, -0.85), (sx * 1.85, 0.05, -0.75), rf(0.3) / s, rf(0.26) / s), 0.15)  # zygomatic arches
        A(L.ell((sx * 1.7, 0.45, -1.25), (0.3, 0.42, 0.42)), 0.2)  # mastoid
    # mandible, hinged at the temporomandibular joints and opened by jaw_open degrees
    hinge = np.array([0.0, -0.05, -1.2])
    ca, sa = math.cos(math.radians(jaw_open)), math.sin(math.radians(jaw_open))
    Rj = np.array([[1, 0, 0], [0, ca, -sa], [0, sa, ca]])

    def J(q):
        return tuple(hinge + Rj @ (np.asarray(q, float) - hinge))
    A(L.ell(J((0, -1.8, -2.68)), (0.8, 0.55, 0.48), Rj), 0.25)  # chin
    for sx in (-1, 1):
        A(L.cone(J((sx * 0.55, -1.75, -2.68)), J((sx * 1.4, -0.5, -2.58)), rf(0.4) / s, rf(0.36) / s), 0.2)  # mandible body
        A(L.cone(J((sx * 1.4, -0.5, -2.58)), J((sx * 1.6, -0.12, -1.35)), rf(0.36) / s, rf(0.3) / s), 0.15)  # ramus
        A(L.cone(J((sx * 1.42, -0.6, -2.0)), J((sx * 1.4, -0.95, -1.5)), rf(0.22) / s, rf(0.18) / s), 0.1)  # coronoid process
    for sx in (-1, 1):
        # orbits, spaced so that the bridge of the nose between them stays thicker than the minimum feature
        S(L.sphere((sx * 0.85, -2.1, -0.35), config.fdm_pick(0.54, 0.44)), 0.12)
        S(L.sphere((sx * 0.8, -1.62, -0.42), config.fdm_pick(0.46, 0.38)), 0.15)
        S(L.ell((sx * 2.05, -0.55, -0.25), (0.35, 0.8, 0.7)), 0.3)  # temporal fossa
    for sx in (-1, 1):  # nasal aperture: an inverted heart (the two lobes overlap, so no paper-thin septum)
        S(L.cone((sx * 0.1, -2.42, -0.82), (sx * 0.2, -2.42, -1.3), 0.17, 0.24), 0.06)
    if teeth:
        for i in range(8):  # upper teeth
            a = math.radians(-60 + i * (120 / 7))
            A(L.ell((0.92 * math.sin(a), -1.62 - 0.88 * math.cos(a), -2.08), (rf(0.19) / s, rf(0.16) / s, rf(0.3) / s)), 0.03)
        for i in range(8):  # lower teeth
            a = math.radians(-58 + i * (116 / 7))
            A(L.ell(J((0.82 * math.sin(a), -1.55 - 0.8 * math.cos(a), -2.2)), (rf(0.18) / s, rf(0.15) / s, rf(0.27) / s), Rj), 0.03)
    info = {"base": L.p((0, 0.45, -1.55)), "top": L.p((0, 0.3, 2.15))}
    return ops, info


# ------------------------------------------------------------------ trunk
def spine_ops(pts, back, r_lo=0.72, r_hi=0.42, pitch=0.62, procs=True, anatomical=False):
    """Vertebral column along a spline through pts (sacrum to skull); back: unit vector toward the back.
    anatomical: regional vertebrae instead of uniform beads. Lumbar: broad, squat bodies, hatchet-shaped
    spinous processes standing straight back and long flat transverse processes. Thoracic: long spinous blades
    slanting down over the vertebra below like shingles, transverse processes angled back to meet the ribs.
    Cervical: small bodies, short forked spines. The bodies stand on a narrower disc core, so the column shows
    a waist between vertebrae."""
    if anatomical:
        return _spine_anatomical(pts, back, r_lo, r_hi, pitch)
    Q = np.array(spline(pts, 16))
    seg = np.linalg.norm(np.diff(Q, axis=0), axis=1)
    s = np.r_[0.0, np.cumsum(seg)]
    total = s[-1]
    n = max(3, int(total / pitch))
    ops = []
    back = _n(back)
    for i in range(n + 1):
        t = i / n
        si = t * total
        p = np.array([np.interp(si, s, Q[:, k]) for k in range(3)])
        j = int(np.clip(np.searchsorted(s, si), 1, len(Q) - 1))
        tg = _n(Q[j] - Q[j - 1])
        rb = max(r_lo + (r_hi - r_lo) * t, rf(0.45))
        M = _basis(tg, back)
        ops.append(("add", Ellipsoid(p, (rb, rb * 0.82, pitch * 0.36), M), 0.08))  # vertebral body
        if procs and 0 < i < n:
            b, a = M[:, 1], M[:, 0]
            ops.append(("add", Cone(p + b * rb * 0.5, p + b * (rb + 0.65) - tg * 0.3, rf(0.27), rf(0.2)), 0.08))  # spinous
            if t < 0.82:
                for sx in (-1, 1):  # transverse processes
                    ops.append(("add", Cone(p + a * sx * rb * 0.5, p + a * sx * (rb + 0.4) + b * 0.25, rf(0.22), rf(0.18)), 0.06))
    ops += tube_ops(list(Q[::8]) + [Q[-1]], rf(r_lo * 0.62), rf(r_hi * 0.66), k=0.1)  # disc core: keeps the column one body
    return ops


def _spine_anatomical(pts, back, r_lo, r_hi, pitch):
    from detailed.canine import FlatCone
    Q = np.array(spline(pts, 16))
    seg = np.linalg.norm(np.diff(Q, axis=0), axis=1)
    s = np.r_[0.0, np.cumsum(seg)]
    total = s[-1]
    n = max(3, int(total / pitch))
    back = _n(back)
    t_fl = config.fdm_pick(0.62, 1.04)  # thickness of the flat processes
    ops = []
    for i in range(n + 1):
        t = i / n
        si = t * total
        p = np.array([np.interp(si, s, Q[:, k]) for k in range(3)])
        j = int(np.clip(np.searchsorted(s, si), 1, len(Q) - 1))
        tg = _n(Q[j] - Q[j - 1])
        M = _basis(tg, back)
        a, b = M[:, 0], M[:, 1]  # across, toward the back
        lumbar, cervical = t < 0.3, t > 0.84
        rb = max(r_lo + (r_hi - r_lo) * t, rf(0.45)) * (1.08 if lumbar else 1.0)
        hz = pitch * (0.34 if lumbar else 0.3)  # half height of the body: the core shows between bodies
        ops.append(("add", Ellipsoid(p, (rb * 1.12, rb * 0.86, hz), M), 0.06))  # vertebral body, kidney-shaped
        if not (0 < i < n):
            continue
        arch = p + b * rb * 0.8  # vertebral arch behind the body
        ops.append(("add", Ellipsoid(arch, (rb * 0.62, rf(0.32), pitch * 0.3), M), 0.08))
        if lumbar:  # hatchet: a tall, flat plate standing straight back
            ops.append(("add", FlatCone(arch, arch + b * 0.75 - tg * 0.05, rf(0.32) + 0.08, rf(0.3) + 0.06, t_fl, side=tg,
                                        rr=0.2), 0.08))
            for sx in (-1, 1):  # long, flat transverse processes
                ops.append(("add", FlatCone(p + a * sx * rb * 0.6 + b * 0.25, p + a * sx * (rb + 0.75) + b * 0.4,
                                            rf(0.3), rf(0.3), t_fl, side=tg, rr=0.2), 0.06))
        elif not cervical:  # thoracic: a long blade slanting down over the next vertebra
            tip = arch + b * 0.7 - tg * 0.62
            ops.append(("add", FlatCone(arch, tip, rf(0.3) + 0.04, rf(0.3), t_fl, side=tg, rr=0.2), 0.08))
            ops.append(("add", Sphere(tip, rf(0.32)), 0.06))
            for sx in (-1, 1):  # transverse processes angled back toward the rib angles
                ops.append(("add", Cone(arch - b * 0.1 + a * sx * 0.25, p + a * sx * (rb + 0.45) + b * 0.75, rf(0.24), rf(0.28)), 0.06))
        else:  # cervical: short, forked spine
            for sx in (-1, 1):
                ops.append(("add", Cone(arch, arch + b * 0.45 + a * sx * 0.18 - tg * 0.1, rf(0.26), rf(0.24)), 0.06))
                ops.append(("add", Cone(p + a * sx * rb * 0.6, p + a * sx * (rb + 0.25), rf(0.24), rf(0.22)), 0.06))
    ops += tube_ops(list(Q[::8]) + [Q[-1]], rf(r_lo * 0.62), rf(r_hi * 0.66), k=0.08)  # disc core: keeps the column one body
    return ops


class ScapulaShell(Func):
    """Curved shoulder blade in the chest frame of ribcage_ops: a plate of thickness th lying on the elliptic
    cylinder x^2 / A^2 + (y - y0)^2 / B^2 = 1 that wraps the back of the thorax, cut to a rounded triangle in the
    (x, z) plane (superior angle, glenoid corner, inferior angle) whose medial border bows a little toward the
    spine. Distances in world units."""
    A, B, y0 = 3.18, 2.15, 0.0

    def __init__(self, c, R, s, sx, th, corners, rr=0.32):
        self.loc = to_local(c, R, s)
        self.s, self.sx, self.th, self.rr = float(s), float(sx), float(th), float(rr)
        self.P = np.array(corners, float)  # three (|x|, z) corners: superior, glenoid, inferior
        L = Local(c, R, s)
        pts = [L.p((sx * x, self.y0 + self.B * math.sqrt(max(0.0, 1 - (x / self.A) ** 2)), z)) for x, z in self.P]
        pts = np.array(pts)
        e = 1.2 * s
        super().__init__(self._d, pts.min(0) - e, pts.max(0) + e)

    def _tri(self, x, z):
        """Signed distance (approximate, local units) to the triangle in (x, z)."""
        P = self.P
        ce = P.mean(0)
        d = None
        for i in range(3):
            a, b = P[i], P[(i + 1) % 3]
            e = b - a
            nrm = np.array([e[1], -e[0]]) / np.linalg.norm(e)
            if nrm @ (ce - a) > 0:
                nrm = -nrm
            h = (x - a[0]) * nrm[0] + (z - a[1]) * nrm[1]
            if i == 2:  # medial border (inferior -> superior angle): bowed toward the spine
                u = np.clip(((x - a[0]) * e[0] + (z - a[1]) * e[1]) / (e @ e), 0, 1)
                h = h - 0.22 * np.sin(np.pi * u)
            d = h if d is None else smax(d, h, self.rr)  # rounded angles
        return d

    def _d(self, X, Y, Z):
        lx, ly, lz = self.loc(X, Y, Z)
        x = lx * self.sx
        qx, qy = x / self.A, (ly - self.y0) / self.B
        q = np.sqrt(qx * qx + qy * qy) + 1e-9
        g = np.sqrt((qx / self.A) ** 2 + (qy / self.B) ** 2) / q + 1e-9
        dc = (q - 1.0) / g  # distance to the cylinder, local units
        d = smax(np.abs(dc) * self.s - self.th / 2, self._tri(x, lz) * self.s, 0.12)
        return np.maximum(d, (0.2 - ly) * self.s)  # the back sheet of the cylinder only

RIB_W = [0.6, 0.8, 0.93, 1.0, 1.0, 0.93]
RIB_D = [0.78, 0.9, 0.97, 1.0, 0.98, 0.9]


def ribcage_ops(c, R, s=1.1, r=0.34, droop=0.0, curved_scapula=False):
    """Rib cage, sternum, clavicles and scapulae in the chest frame (local -Y forward, spine at local y = +1.45).
    droop > 0 slopes each bony rib down from the spine toward the front (more on the lower ribs) so the costal
    cartilage climbs back up to the sternum, as in a real thorax; 0 keeps the original level hoops.
    curved_scapula: shoulder blades curved round the back of the thorax (ScapulaShell) with a bowed medial border,
    a thickened lateral border, the spine standing proud to a flat acromion over the shoulder joint and a coracoid
    process hooking forward under the clavicle; False keeps the flat triangular slabs.
    Returns (ops, info) with the shoulder joints and the spine path through the thorax."""
    L = Local(c, R, s)
    P = L.p
    r = rf(r)
    ops = []
    for i in range(6):
        z0 = 2.5 - 0.98 * i
        w, d = RIB_W[i], RIB_D[i]
        dr = droop * (0.75 + 0.1 * i)  # how far the front of the bony rib sits below its plain position
        for sx in (-1, 1):
            pts = [(sx * 0.42, 1.45, z0), (sx * 1.35 * w, 1.78, z0 - 0.15 - dr * 0.15),
                   (sx * 2.45 * w, 0.45, z0 - 0.5 - dr * 0.55)]
            if i <= 3:  # true ribs: costal cartilage to the sternum
                zs = 1.7 - 0.62 * i
                pts += [(sx * 2.0 * w, -1.3 * d, (z0 - 0.5 + zs) / 2 - 0.45 - dr), (sx * 0.95, -1.88, zs - 0.05 - dr * 0.35),
                        (sx * 0.3, -2.0, zs)]
                ops += tube_ops([P(q) for q in pts], r, rf(r * 0.85), k=0.06)
            elif i == 4:  # false rib: its cartilage sweeps up to the foot of the sternum
                pts += [(sx * 2.0 * w, -1.25 * d, z0 - 1.05 - dr * 0.6), (sx * 1.1, -1.8, -1.85 - dr * 0.25), (sx * 0.3, -2.0, -1.05)]
                ops += tube_ops([P(q) for q in pts], r, rf(r * 0.8), k=0.06)
            else:  # floating rib
                pts += [(sx * 1.9 * w, -0.7, z0 - 0.85 - dr * 0.6)]
                ops += tube_ops([P(q) for q in pts], r, rf(r * 0.75), k=0.06)
    # sternum: manubrium, body, xiphoid
    ops.append(("add", L.ell((0, -2.0, 1.85), (0.62, 0.36, 0.45)), 0.15))
    ops.append(("add", L.ell((0, -2.05, 0.35), (0.42, 0.36, 1.45)), 0.2))
    ops.append(("add", L.cone((0, -2.05, -1.05), (0, -1.9, -1.6), 0.24 / s * 1.1, rf(0.2) / s), 0.1))
    th = config.fdm_pick(0.78, 1.1)
    for sx in (-1, 1):
        ops += tube_ops([P((sx * 0.55, -2.0, 2.15)), P((sx * 1.6, -1.75, 2.6)), P((sx * 2.9, -0.6, 2.72))], rf(0.33), k=0.1)  # clavicle
        if curved_scapula:
            ops.append(("add", ScapulaShell(c, R, s, sx, th, [(1.25, 2.4), (2.85, 2.3), (1.6, -0.45)]), 0.12))  # blade
            sy = lambda x, o=0.0: ScapulaShell.B * math.sqrt(max(0.0, 1 - (x / ScapulaShell.A) ** 2)) + o
            ops += tube_ops([P((sx * 1.62, sy(1.62), -0.3)), P((sx * 2.2, sy(2.2), 0.85)), P((sx * 2.65, sy(2.65), 1.85))],
                            rf(0.34), rf(0.3), k=0.1)  # thick lateral border
            ops += tube_ops([P((sx * 1.3, sy(1.3, 0.12), 1.65)), P((sx * 2.05, sy(2.05, 0.22), 2.05)),
                             P((sx * 2.75, sy(2.75, 0.2), 2.55))], rf(0.26), rf(0.34), k=0.1)  # spine, rising toward the acromion
            ops.append(("add", L.ell((sx * 2.95, 0.7, 2.78), (0.5, 0.55, rf(0.32) / s), rot_matrix(0, -sx * 15, 0)), 0.12))  # acromion
            ops += tube_ops([P((sx * 2.4, sy(2.4), 2.05)), P((sx * 2.6, 0.55, 2.55)), P((sx * 2.4, -0.25, 2.45))], rf(0.3), rf(0.27),
                            k=0.08)  # coracoid process
        else:
            tri = [P((sx * 0.85, 2.08, 2.4)), P((sx * 2.85, 0.95, 2.55)), P((sx * 1.3, 2.02, -0.75))]
            ops.append(("add", Slab(*tri, th), 0.12))  # scapula blade
            ops += tube_ops([P((sx * 0.95, 2.18, 1.75)), P((sx * 2.0, 1.75, 2.2)), P((sx * 2.9, 0.95, 2.55))], rf(0.3), k=0.1)  # spine of scapula
        ops.append(("add", Sphere(P((sx * 2.95, 0.15, 2.45)), 0.42), 0.15))  # acromion / glenoid
    info = {"shoulders": {sx: P((sx * 3.05, 0.0, 2.15)) for sx in (-1, 1)},
            "spine": [P((0, 1.55, z)) for z in (-3.1, -1.0, 1.0, 2.9)], "center": np.asarray(c, float), "s": s, "R": R}
    return ops, info


def pelvis_ops(c, R, s=1.05):
    """Pelvis in its frame (local -Y forward). Returns (ops, info) with the hip-joint centres and the sacrum top."""
    L = Local(c, R, s)
    P = L.p
    ops = []
    ops.append(("add", L.ell((0, 0.95, 0.25), (0.8, 0.45, 1.05)), 0.0))  # sacrum
    th = config.fdm_pick(0.45, 0.62)
    for sx in (-1, 1):
        Rw = np.array(_basis((sx * 0.35, 0.0, 1.0), (0.0, -1.0, 0.0)))
        Rw = Rw @ np.array([[math.cos(math.radians(sx * 30)), -math.sin(math.radians(sx * 30)), 0],
                            [math.sin(math.radians(sx * 30)), math.cos(math.radians(sx * 30)), 0], [0, 0, 1]])
        ops.append(("add", Ellipsoid(P((sx * 1.5, 0.35, 0.75)), np.array([th, 1.2, 1.0]) * s, R @ Rw), 0.3))  # iliac wing
        ops += tube_ops([P((sx * 0.75, 1.15, 1.2)), P((sx * 1.5, 0.65, 1.7)), P((sx * 2.0, -0.35, 1.35)), P((sx * 1.9, -0.9, 0.7))],
                        rf(0.3), k=0.12)  # iliac crest to the anterior superior spine
        ops.append(("add", L.ell((sx * 0.85, 1.0, 0.55), (0.4, 0.35, 0.6)), 0.2))  # sacroiliac joint
        ops.append(("add", L.sphere((sx * 1.65, -0.25, -0.55), 0.62), 0.25))  # acetabulum
        ops += tube_ops([P((sx * 1.55, -0.45, -0.7)), P((sx * 0.85, -1.15, -0.95)), P((sx * 0.22, -1.3, -1.15))], rf(0.32), k=0.1)  # pubis
        ops += tube_ops([P((sx * 1.6, -0.05, -0.95)), P((sx * 1.35, 0.4, -1.55)), P((sx * 0.7, -0.3, -1.78)), P((sx * 0.22, -1.15, -1.38))],
                        rf(0.32), k=0.1)  # ischium
    ops.append(("add", L.ell((0, -1.3, -1.25), (0.4, 0.3, 0.42)), 0.12))  # pubic symphysis
    for sx in (-1, 1):
        ops.append(("sub", L.sphere((sx * 2.1, -0.35, -0.65), 0.5), 0.05))  # socket cup
    info = {"hips": {sx: P((sx * 1.95, -0.3, -0.62)) for sx in (-1, 1)}, "sacrum_top": P((0, 0.95, 1.3)),
            "crest": {sx: P((sx * 1.5, 0.65, 1.7)) for sx in (-1, 1)}, "asis": {sx: P((sx * 1.9, -0.9, 0.7)) for sx in (-1, 1)}}
    return ops, info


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


def arm_ops(S, E, W, lateral, r=0.48):
    """Humerus, radius and ulna. lateral: unit vector away from the body."""
    S, E, W = (np.asarray(x, float) for x in (S, E, W))
    ops = long_bone_ops(S, E, r, lateral, top="head", bottom="condyle")
    out = bend_dir(S, E, W, -lateral)  # back of the elbow
    fd = _n(W - E)
    side = _n(np.cross(out, fd))
    for s_, rr in ((-1, 0.34), (1, 0.31)):  # ulna on the back, radius in front
        a = E + side * s_ * 0.28 - out * 0.05
        b = W + side * s_ * 0.3
        ops += long_bone_ops(a, b, rr, side, bottom="knob")
    ops.append(("add", Sphere(E + out * 0.42, 0.42), 0.2))  # olecranon
    return ops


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


def bone_foot_ops(A, fwd, ground, medial):
    """Skeletal foot: talus, calcaneus, tarsals, five metatarsals and toe phalanges resting on the ground."""
    A = np.asarray(A, float)
    f = _n(np.array([fwd[0], fwd[1], 0.0]))
    md = np.asarray(medial, float)
    md = _n(md - f * (md @ f) - np.array([0, 0, md[2]]))
    up = np.array([0, 0, 1.0])
    g = float(ground)

    def at(fw, sd, z):
        p = A + f * fw + md * sd
        p[2] = g + z
        return p
    ops = [("add", Sphere(A, 0.52), 0.15)]  # talus
    ops.append(("add", Ellipsoid(at(-0.7, 0.0, 0.5), (0.52, 0.95, 0.55), _basis(up, f)), 0.3))  # calcaneus
    ops.append(("add", Cone(A, at(-0.6, 0, 0.6), 0.45, 0.45), 0.2))
    ops.append(("add", Ellipsoid(at(0.95, 0.1, 0.75), (0.85, 0.8, 0.5), _basis(up, f)), 0.3))  # tarsals
    for k, sd in enumerate((0.75, 0.38, 0.0, -0.38, -0.72)):  # big toe on the medial side
        rr = rf(0.34 if k == 0 else 0.27)
        a = at(1.4, sd * 0.6, 0.7)
        m = at(3.0 - 0.12 * k, sd * 1.05, 0.32)
        t1 = at(3.85 - 0.18 * k, sd * 1.1, 0.25)
        t2 = at(4.45 - 0.25 * k, sd * 1.12, 0.22)
        ops.append(("add", Cone(a, m, rr, rr * 0.9), 0.08))
        ops.append(("add", Sphere(m, rr * 1.18), 0.08))
        ops.append(("add", Cone(m, t1, rr * 0.92, rr * 0.85), 0.06))
        if k < 4:
            ops.append(("add", Sphere(t1, rr * 1.02), 0.05))
            ops.append(("add", Cone(t1, t2, rr * 0.85, rf(rr * 0.75)), 0.05))
    return ops


def bone_grip_ops(c, axis, wrist, rh, n_fingers=4, spacing=0.68, thumb=True):
    """Skeletal hand gripping a haft of radius rh whose axis passes through c: carpals at the wrist, metacarpals to
    the knuckles beside the haft, and three phalanges per finger wrapped round it."""
    c, w = np.asarray(c, float), _n(axis)
    W = np.asarray(wrist, float)
    back = W - c
    back = _n(back - w * (back @ w))  # from the haft toward the wrist
    out = _n(np.cross(w, back))  # knuckle side
    front = -back
    ops = [("add", Ellipsoid(W, (0.62, 0.5, 0.75), _basis(w, out)), 0.2)]  # carpals
    rr = rf(0.3)
    R0 = rh + rr + 0.02

    def ring(z, phi):
        return c + w * z + R0 * (math.cos(phi) * out + math.sin(phi) * front)
    for k in range(n_fingers):
        z = (k - (n_fingers - 1) / 2) * spacing
        kn = ring(z, math.radians(-25)) + out * 0.15
        ops.append(("add", Cone(W + w * z * 0.45, kn, rf(0.27), rf(0.3)), 0.08))  # metacarpal
        ops.append(("add", Sphere(kn, rf(0.36)), 0.08))  # knuckle
        prev = kn
        for j, ph in enumerate((60, 150, 225)):
            p = ring(z, math.radians(ph))
            ops.append(("add", Cone(prev, p, rr, rr * (0.96 if j < 2 else 0.85)), 0.05))
            if j < 2:
                ops.append(("add", Sphere(p, rr * 1.12), 0.04))
            prev = p
    if thumb:
        zt = -((n_fingers - 1) / 2) * spacing - 0.45
        tb = W - out * 0.65 + w * zt * 0.6
        q1 = c + w * zt + (rh + rr) * (math.cos(math.radians(200)) * out + math.sin(math.radians(200)) * front)
        q2 = c + w * zt + (rh + rr) * (math.cos(math.radians(130)) * out + math.sin(math.radians(130)) * front)
        q3 = c + w * (zt + 0.25) + (rh + rr) * (math.cos(math.radians(75)) * out + math.sin(math.radians(75)) * front)
        ops.append(("add", Cone(tb, q1, rf(0.32), rf(0.3)), 0.08))
        ops.append(("add", Sphere(q1, rf(0.34)), 0.05))
        ops.append(("add", Cone(q1, q2, rf(0.3), rf(0.29)), 0.05))
        ops.append(("add", Sphere(q2, rf(0.32)), 0.04))
        ops.append(("add", Cone(q2, q3, rf(0.29), rf(0.26)), 0.04))
    return ops


# ------------------------------------------------------------------ whole skeleton
def skeleton_ops(pose):
    """All bones of a standing skeleton except the hands.
    pose: pelvis (c, R), chest (c, R), skull (c, R, s, jaw), arms {sx: (E, W)}, legs {sx: (K, A, fwd)}, ground z.
    Returns (ops, info)."""
    ops = []
    pv, pinfo = pelvis_ops(*pose["pelvis"])
    rc, cinfo = ribcage_ops(*pose["chest"])
    sk, sinfo = skull_ops(*pose["skull"])
    ops += pv + rc + sk
    back = _n(np.asarray(pose["chest"][1]) @ np.array([0, 1.0, 0]))
    sp = [pinfo["sacrum_top"]] + cinfo["spine"] + [sinfo["base"]]
    lumbar_mid = (pinfo["sacrum_top"] + cinfo["spine"][0]) / 2 + back * 0.15
    sp.insert(1, lumbar_mid)
    ops += spine_ops(sp, back)
    for sx, (E, W) in pose["arms"].items():
        S = cinfo["shoulders"][sx]
        lat = np.array([sx, 0, 0.0])
        ops += arm_ops(S, E, W, lat)
    for sx, (K, A, fwd) in pose["legs"].items():
        Hp = pinfo["hips"][sx]
        ops += leg_ops(Hp, K, A, np.array([sx, 0, 0.0]), fwd)
        ops += bone_foot_ops(A, fwd, pose["ground"], np.array([-sx, 0, 0.0]))
    info = {"pelvis": pinfo, "chest": cinfo, "skull": sinfo}
    return ops, info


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


def sword_fdm_ops(tip, direction, blade_len, spin=0.0):
    """FDM reinforcement for a blade made by parts.sword_ops: cross-guard and point at least 1.1 mm thick."""
    if not config.FDM:
        return []
    from detailkit.sdf import frame, rot_matrix
    u, v, w = frame(direction)
    L = Local(tip, np.stack([u, v, w], 1) @ rot_matrix(0, 0, spin))
    return [("add", L.box((0, 0, blade_len + 0.35), (2.5, 0.56, 0.56), 0.2), 0.1),
            ("add", L.cone((0, 0, 0.1), (0, 0, 1.6), 0.56, 0.75), 0.2)]
