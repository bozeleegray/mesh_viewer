"""Imp, Tiny, 25 mm base: a sly little devil crouched on a stack of two old tomes, conjuring a flame.

Pose: the imp squats gargoyle-fashion on the upper book on digitigrade legs, its wiry, pot-bellied body
leaning forward. The right forearm rests across the right knee, its clawed fingers draping over it; the
left hand is raised palm-up, cupping a lick of flame (a lumpy core and three curling tongues). Two
leathery bat wings are half raised behind; a long whip tail drops onto the book, then arches up behind
the back and over the head, ending in a barbed spade.

Anatomy (realism pass): wiry devil anatomy. The limbs are swept elliptical sections with a radius
profile (muscle bellies wasting to tendon), not tubes with ball joints: a quadriceps belly high on the
thigh, a kneecap, a calf belly behind the shin, an Achilles tendon to a bony heel point at the hock, a
tendon-ridged metatarsus; deltoids, biceps, a flexor belly on the forearm wasting to a thin wrist, a
bony olecranon with a hooked elbow spur. Hands and feet: knuckled, waisted phalanges ending in tapering
hooked claws (three fingers and a thumb; three toes and a dewclaw). Torso: a narrow rib cage with rib
arcs showing under the skin, collarbones, small pectorals, a pot belly with a midline groove, iliac
crests, shoulder blades, a ridge of vertebrae down the back and neck tendons. Fine leathery skin noise.

Wings: each built as a hand. A muscled humerus, a long bowed forearm, a knobbly wrist, a clawed thumb
on the leading edge, and four digits (metacarpal and two phalanges) as seamless tapering bones with
knuckle swellings, standing proud of the membrane and ending in small hooked talons. Membranes:
propatagium, three hand panels with deeply scalloped, hemmed trailing edges and faint tension ridges
radiating from the wrist (resin), and the arm panel to the flank and hip.

Tail: one seamless tube tapering smoothly from the root, with a barbed spade tip (a flat arrowhead plate
with back-swept barbs and a central rib).

Head: a big cranium on a thin neck, a pointed chin, heavy scowling V-shaped brow ridges with a furrow
between them, bulging eyes with slit pupils in sockets under the brow, high cheekbones, a hooked nose
with flared nostril wings, a wide sly grin with upper and lower fangs, large pointed leaf ears swept out
and back with a rim, a hollowed bowl and an inner ridge, and two horns curving back from the brow that
taper to points with growth rings fading toward the tip.

Base (rocky): two stacked books (cover boards overhanging a recessed page block with page lines, a
rounded spine with raised bands, a sunken cover panel; the upper book with metal corner pieces and a
strap and clasp), a candle stub in a dish holder with a finger ring (a melted, dished top with a lip,
running drips, a wax pool, a bent wick and a flame), a skull and pebbles.

Conventions: millimetres, Z up, the imp faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, OpList, Sphere, rot_matrix
from detailed.canine import FlatCone
from detailed.kobold import catmull
from detailed.membrane import Slab, polyline
from detailed.parts import bezier_tube_ops
from detailed.undead import Tube, spline
from detailed.undead import skull_ops as anat_skull_ops

META = {"name": "Imp", "diam": 25.0, "size": "S", "height": 24.0, "color": (168, 92, 80)}
TAGS = {"category": "monster", "race": "imp", "creature_type": "fiend", "role": "monster",
        "weapons": [], "gear": ["books", "candle", "skull"], "armor": "none", "features": ["pointed ears", "horns",
        "fangs", "tail", "wings", "claws", "spade tail", "digitigrade", "flames"], "pose": "crouching"}


def _n(v):
    v = np.asarray(v, float)
    return v / np.linalg.norm(v)


def _rf(r):
    return config.r_feature(r)


def _perp(v, e):
    v = np.asarray(v, float) - e * (np.asarray(v, float) @ e)
    return _n(v)


def rot_axis(v, ax, deg):
    """Rodrigues rotation of v about unit axis ax by deg."""
    t = math.radians(deg)
    v = np.asarray(v, float)
    return v * math.cos(t) + np.cross(ax, v) * math.sin(t) + ax * (ax @ v) * (1 - math.cos(t))


def _frame(z, y_hint):
    """Columns (x, y, z) with z along z and y as close as possible to y_hint."""
    z = _n(z)
    y = _perp(y_hint, z)
    return np.stack([np.cross(y, z), y, z], 1)


def _bend_out(a, j, b):
    """Unit vector from the middle of a-b toward the joint j: the outside of the bend at j."""
    return _n(np.asarray(j, float) - 0.5 * (np.asarray(a, float) + np.asarray(b, float)))


def _tipr(resin):
    """Radius at a claw, horn or talon point: sharp on resin, the minimum feature in FDM mode."""
    return config.fdm_pick(resin, 0.5)


def _rtube(ctrl, rfun, n_per=6):
    """Seamless tapered tube (one Tube primitive) along a Catmull-Rom spline through ctrl; the radius is
    rfun(u) with u the normalised arc length. Returns (Tube, points, u)."""
    Q = spline(ctrl, n_per)
    L = np.r_[0.0, np.cumsum([np.linalg.norm(b - a) for a, b in zip(Q[:-1], Q[1:])])]
    u = L / L[-1]
    return Tube(Q, [float(rfun(x)) for x in u]), Q, u


def _onto(prims, p, off=0.0, it=8):
    """Point p moved along the field gradient onto the level set min(prims) = off (so a landmark tube
    can lie just under the skin of the body primitives)."""
    p = np.asarray(p, float).copy()

    def d(q):
        return min(float(np.ravel(pr(np.array([[q[0]]]), np.array([[q[1]]]), np.array([[q[2]]])))[0]) for pr in prims)
    for _ in range(it):
        v = d(p) - off
        g = np.array([d(p + e * 1e-3) - d(p - e * 1e-3) for e in np.eye(3)]) / 2e-3
        p = p - v * g / max(g @ g, 1e-9)
    return p


def _bump(u, c, w):
    return math.exp(-((u - c) / w) ** 2)


# ------------------------------------------------------------------ swept limb section
class _Limb(Func):
    """Limb segment from a to b with an elliptical cross-section following a profile. prof rows are
    (t, half_width, half_depth, front_offset), t from a (0) to b (1); the depth axis points along `front`
    and front_offset shifts the section toward (+) or away from (-) it (a calf belly behind the shin).
    Beyond the ends the section closes in an ellipsoidal cap, so consecutive segments meet in a smooth
    joint without a ball."""

    def __init__(self, a, b, front, prof, rmin=None):
        a, b = np.asarray(a, float), np.asarray(b, float)
        L = float(np.linalg.norm(b - a))
        e = (b - a) / L
        fr = _perp(front, e)
        sd = np.cross(e, fr)
        rows = catmull(np.asarray(prof, float), 6)
        rows = rows[np.argsort(rows[:, 0])]
        rmin = config.fdm_pick(0.28, 0.5) if rmin is None else rmin
        ts, W, D, O = rows[:, 0], np.maximum(rows[:, 1], rmin), np.maximum(rows[:, 2], rmin), rows[:, 3]
        m = float(max(W.max(), (D + np.abs(O)).max())) + 0.1

        def fn(X, Y, Z):
            px, py, pz = X - a[0], Y - a[1], Z - a[2]
            s = px * e[0] + py * e[1] + pz * e[2]
            t = np.clip(s / L, 0.0, 1.0)
            w, d, o = np.interp(t, ts, W), np.interp(t, ts, D), np.interp(t, ts, O)
            uu = px * sd[0] + py * sd[1] + pz * sd[2]
            vv = px * fr[0] + py * fr[1] + pz * fr[2] - o
            ao = np.where(s < 0, s, np.where(s > L, s - L, 0.0))
            r = np.minimum(w, d)
            return (np.sqrt((uu / w) ** 2 + (vv / d) ** 2 + (ao / r) ** 2) - 1.0) * r

        super().__init__(fn, np.minimum(a, b) - m, np.maximum(a, b) + m)


# ------------------------------------------------------------------ membrane panel
class Panel:
    """Membrane between edge curves A and B (u -> point, starting together at u = 0), sampled on a (u, v)
    grid of rounded triangle slabs of thickness t. scallop: inward cut of the free edge (u = 1) at its
    middle, cusped at the bones, as a fraction of u; sag: billow (mm) along the normal toward `hint`;
    closed: both edges also meet at u = 1. ops(hem) adds a thickened free border; ridge() lays a raised
    tension line on one face."""

    def __init__(self, A, B, t, nu=8, nv=4, scallop=0.0, sag=0.0, hint=(0, 0, 1), closed=False):
        self.A, self.B, self.t, self.nu, self.nv = A, B, float(t), nu, nv
        self.scallop, self.sag, self.closed = scallop, sag, closed
        n = np.cross(A(0.6) - A(0.0), B(0.6) - A(0.0))
        n = _n(n) if np.linalg.norm(n) > 1e-9 else np.array([0, 0, 1.0])
        self.nrm = -n if n @ np.asarray(hint, float) < 0 else n

    def point(self, s, v):
        u = (1.0 - self.scallop * math.sin(math.pi * v) ** 0.75) * s
        prof = math.sin(math.pi * u) if self.closed else math.sin(0.5 * math.pi * min(1.0, u * 1.3))
        return (1 - v) * self.A(u) + v * self.B(u) + self.nrm * self.sag * math.sin(math.pi * v) * prof

    def normal(self, s, v, e=0.02):
        du = self.point(min(s + e, 1), v) - self.point(max(s - e, 0), v)
        dv = self.point(s, min(v + e, 1)) - self.point(s, max(v - e, 0))
        n = np.cross(du, dv)
        if np.linalg.norm(n) < 1e-9:
            return self.nrm
        n = _n(n)
        return n if n @ self.nrm >= 0 else -n

    def ops(self, k=0.04, hem=True):
        Q = np.array([[self.point(i / self.nu, j / self.nv) for j in range(self.nv + 1)] for i in range(self.nu + 1)])
        ops = []
        for i in range(self.nu):
            for j in range(self.nv):
                for tri in ((Q[i, j], Q[i + 1, j], Q[i + 1, j + 1]), (Q[i, j], Q[i + 1, j + 1], Q[i, j + 1])):
                    if np.linalg.norm(np.cross(tri[1] - tri[0], tri[2] - tri[0])) > 1e-4:
                        ops.append(("add", Slab(*tri, self.t), k))
        if hem and not self.closed:
            pts = [self.point(1.0, v) for v in np.linspace(0, 1, 3 * self.nv + 1)]
            ops.append(("add", Tube(pts, [self.t * 0.5 + config.fdm_pick(0.08, 0.05)] * len(pts)), 0.05))
        return ops

    def ridge(self, path, side=1, prot=0.14, r=0.2, n=10):
        """Raised line on one face along path(x) -> (s, v), x in [0, 1], fading out at both ends."""
        r = _rf(r) if config.FDM else r
        pts = []
        for x in np.linspace(0, 1, n):
            s, v = path(x)
            off = self.t * 0.5 + prot * math.sin(math.pi * x) ** 0.6 - r
            pts.append(self.point(s, v) + side * self.normal(s, v) * off)
        return [("add", Tube(pts, [r] * n), 0.06)]


# ------------------------------------------------------------------ books
class _Cyl(Func):
    """Cylinder of radius r centred at c along unit axis a, half length hl, edges rounded by rr."""

    def __init__(self, c, a, r, hl, rr=0.05):
        c, a = np.asarray(c, float), _n(a)

        def fn(X, Y, Z):
            px, py, pz = X - c[0], Y - c[1], Z - c[2]
            t = px * a[0] + py * a[1] + pz * a[2]
            rad = np.sqrt(np.maximum(px * px + py * py + pz * pz - t * t, 0.0))
            q0, q1 = rad - r + rr, np.abs(t) - hl + rr
            return np.sqrt(np.maximum(q0, 0) ** 2 + np.maximum(q1, 0) ** 2) + np.minimum(np.maximum(q0, q1), 0) - rr
        m = np.full(3, r + hl)
        super().__init__(fn, c - m, c + m)


def _book(ops, c, half, yaw, spine_side=1, clasp=False, cut_ops=None, late=None):
    """Closed book centred at c with half extents (x, y, z), turned by yaw (deg): two cover boards that
    overhang a recessed page block on the three open edges, a rounded spine with raised bands along the
    local +x (spine_side=1) or -x edge, a sunken panel on the top board. Page lines go into cut_ops."""
    R = rot_matrix(0, 0, yaw)
    ex, ey, ez = half
    P = lambda q: np.asarray(c, float) + R @ np.asarray(q, float)  # noqa: E731
    s = spine_side
    cov = config.fdm_pick(0.62, 0.5)       # board thickness
    sq = config.fdm_pick(0.18, 0.0)        # squares: how far the boards stand out past the page block
    for sz in (-1, 1):                     # cover boards
        ops.add(Box(P((0, 0, sz * (ez - cov / 2))), (ex, ey, cov / 2), min(0.14, cov * 0.4), R), 0.0)
    # page block between the boards, set back by the squares, its fore-edge gently hollowed
    ops.add(Box(P((s * sq / 2, 0, 0)), (ex - sq / 2 - 0.05, ey - sq, ez - cov + 0.05), 0.06, R), 0.0)
    if sq > 0:
        cut_ops.add(Ellipsoid(P((-s * (ex + 2.4 - sq), 0, 0)), (2.5, ey * 1.6, ez - cov - 0.02), R), 0.0)
    # rounded spine wrapping the back edges of the boards
    xs = s * (ex - ez * 0.72)
    ops.add(_Cyl(P((xs, 0, 0)), R[:, 1], ez * 0.97, ey, 0.12), 0.06)
    nb = 4 if ey > 3.6 else 3
    for i in range(nb):                    # raised bands (cords) across the spine
        yy = -ey * 0.68 + i * (1.36 * ey) / (nb - 1)
        ops.add(_Cyl(P((xs, yy, 0)), R[:, 1], ez * 0.97 + config.fdm_pick(0.09, 0.14), 0.11, 0.06), 0.04)
    if not config.FDM:                     # hinge grooves where the boards meet the spine
        for sz in (-1, 1):
            cut_ops.add(Cone(P((s * (ex - ez * 1.55), -ey - 0.2, sz * ez)), P((s * (ex - ez * 1.55), ey + 0.2, sz * ez)), 0.09), 0.03)
    # page lines on the fore-edge, head and tail of the page block (resin only)
    if not config.FDM:
        hz = ez - cov
        n = max(2, int(hz * 2 / 0.2))
        for i in range(1, n):
            z = -hz + i * 2 * hz / n
            fe = -s * (ex - sq)
            cut_ops.add(Cone(P((fe - s * 0.02, -ey + sq + 0.08, z)), P((fe - s * 0.02, ey - sq - 0.08, z)), 0.045), 0.0)
            for sy in (-1, 1):
                cut_ops.add(Cone(P((-s * (ex - sq - 0.05), sy * (ey - sq + 0.02), z)),
                                 P((s * (ex - ez * 1.7), sy * (ey - sq + 0.02), z)), 0.045), 0.0)
    # sunken panel with a raised border on the top board
    cut_ops.add(Box(P((s * 0.25, 0, ez + 0.02)), (ex - 1.3, ey - 0.85, config.fdm_pick(0.1, 0.14)), 0.08, R), 0.03)
    if clasp:   # (in `late`: applied after the cuts)
        ops = late
        st = config.fdm_pick(0.26, 0.5)
        # metal corner pieces on the fore-edge corners of the top board
        for sy in (-1, 1):
            q = P((-s * (ex - 0.45), sy * (ey - 0.45), ez + st * 0.3))
            ops.add(Box(q, (0.55, 0.55, st * 0.5), 0.1, R @ rot_matrix(0, 0, 45)), 0.04)
        # strap round the fore-edge with a clasp plate and a stud on top
        ops.add(Box(P((-s * (ex - 1.2), 0, ez + st * 0.4)), (1.3, 0.5, st * 0.5), 0.08, R), 0.04)
        ops.add(Box(P((-s * (ex + 0.02), 0, 0)), (config.fdm_pick(0.3, 0.5), 0.5, ez + st * 0.4), 0.08, R), 0.04)
        ops.add(Box(P((-s * (ex - 0.55), 0, ez + st * 0.6)), (0.5, 0.72, config.fdm_pick(0.17, 0.3)), 0.12, R), 0.04)
        ops.add(Sphere(P((-s * (ex - 0.55), 0, ez + st * 0.6 + 0.08)), 0.28), 0.05)
    return P


# ------------------------------------------------------------------ claws, hands, feet
def _claw(ops, p, dd, ax, r0, length, curl=50.0, tip=0.13):
    """Tapering hooked claw from p along dd, curving about ax by `curl` degrees over its length."""
    pts, d = [np.asarray(p, float)], _n(dd)
    for i in range(5):
        d = _n(rot_axis(d, ax, curl / 5.0 * (0.6 + 0.2 * i)))
        pts.append(pts[-1] + d * length / 5.0)
    tr = _tipr(tip)
    rs = [r0 + (tr - r0) * (i / 5.0) ** 2.8 for i in range(6)]
    ops.add(Tube(pts, rs), 0.04)
    return pts[-1]


def _digit(ops, base, d, curl_ax, lens, r, curl, claw, claw_curl=50.0, dorsal=None):
    """Finger or toe: waisted phalanges with knuckle swellings, curling about curl_ax by `curl` degrees
    per joint, ending in a tapering hooked claw."""
    p, dd = np.asarray(base, float), _n(d)
    ax = _n(curl_ax)
    rmin = config.fdm_pick(0.29, 0.5)
    rr = r
    for i, L in enumerate(lens):
        q = p + dd * L
        dv = _perp(dorsal if dorsal is not None else np.cross(ax, dd), dd)
        rr = r * (1.0 - 0.1 * i)
        prof = [(0.0, rr * 1.16, rr * 1.12, 0.02), (0.5, rr * 0.88, rr * 0.84, 0.0), (1.0, rr * 1.04, rr, 0.01)]
        ops.add(_Limb(p, q, dv, prof, rmin=rmin), 0.06)
        p = q
        dd = _n(rot_axis(dd, ax, curl))
    return _claw(ops, p, dd, ax, max(rr * 0.85, rmin + 0.02), claw, curl=claw_curl)


def _hand(ops, wrist, fwd, palm_n, s=1.0, spread=14.0, curl=22.0):
    """Wiry hand: a narrow palm with knuckle heads, three knuckled fingers with hooked claws and a thumb;
    palm facing palm_n, fingers toward fwd."""
    f = _n(fwd)
    pn = _perp(palm_n, f)
    sd = _n(np.cross(pn, f))
    M = np.stack([sd, pn, f], 1)
    pc = wrist + f * 0.5 * s
    ops.add(Ellipsoid(pc, np.array([0.6, config.fdm_pick(0.3, 0.5), 0.62]) * s, M), 0.18)
    r = config.fdm_pick(0.32, 0.5) * s
    for a in (-1, 0, 1):
        d = rot_axis(f, pn, a * spread)
        knk = pc + f * 0.42 * s + sd * a * 0.4 * s
        ops.add(Ellipsoid(knk - pn * 0.08 * s, np.array([0.24, 0.24, 0.24]) * s, M), 0.08)  # knuckle head
        ln = (0.6 - 0.08 * abs(a)) * s
        _digit(ops, knk, d, -sd, [ln, ln * 0.75, ln * 0.55], r, curl, 0.58 * s, dorsal=-pn)
    tb = pc - sd * 0.5 * s - f * 0.1 * s + pn * 0.1 * s
    td = _n(f * 0.6 - sd * 0.6 + pn * 0.45)
    _digit(ops, tb, td, -sd, [0.42 * s, 0.34 * s], r * 1.02, 18.0, 0.5 * s, dorsal=_perp(-pn - sd * 0.5, td))


def _foot(ops, hock, ball, fwd, T, toe_r=None):
    """Digitigrade foot: a tendon-ridged metatarsus from the hock to the ball, a ball pad, three knuckled
    toes lying forward with their claws hooked over the book, and a dewclaw. toe_r overrides the toe
    radius (default 0.3 mm resin, 0.5 mm FDM)."""
    f = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.array([-f[1], f[0], 0.0])
    up = np.array([0, 0, 1.0])
    ax = _n(ball - hock)
    top = _perp(-f + up * 0.4, ax)   # front of the metatarsus
    ops.add(_Limb(hock, ball, top, [(0.0, 0.4, 0.38, -0.03), (0.4, 0.34, 0.3, 0.0), (0.85, 0.44, 0.3, 0.0),
                                    (1.0, 0.5, 0.32, 0.0)]), 0.18)
    ops.add(Ellipsoid(ball + np.array([0, 0, -0.02]) - f * 0.05, (0.6, 0.62, 0.36), np.stack([sd, f, up], 1)), 0.18)
    rr = config.fdm_pick(0.3, 0.5) if toe_r is None else toe_r
    tr = config.fdm_pick(0.1, 0.42)
    for a in (-1, 0, 1):
        d = _n(rot_axis(f, up, a * 24.0) + np.array([0, 0, 0.02]))
        st = ball + d * 0.3 + sd * a * 0.12
        st[2] = max(st[2], T + rr * 0.95)
        ops.add(Cone(hock + top * 0.28 + sd * a * 0.06, st + up * rr * 0.7, tr, tr), 0.1)   # extensor tendon
        n0 = 0.55 - 0.08 * abs(a)
        _digit(ops, st, d, np.cross(up, d), [n0, n0 * 0.72], rr, 12.0, 0.55, claw_curl=70.0, dorsal=up)
    dc = ball + (hock - ball) * 0.38 - top * 0.25
    _digit(ops, dc, _n(-f * 0.3 + sd * 0.0 + np.array([0, 0, -1.0]) + -top * 0.4), sd, [0.28], _rf(0.27), 0.0, 0.38)


# ------------------------------------------------------------------ wings
def _wing(sx, sh, hip_anchor, skin):
    """One bat wing (sx = +1 left, -1 right) from shoulder sh, built as a hand. Returns (bone ops,
    membrane ops)."""
    z = lambda x, y, zz: sh + np.array([sx * x, y, zz])  # noqa: E731
    el, wr = z(2.2, 1.9, 2.3), z(4.0, 1.5, 4.7)
    tips = [z(5.7, -0.7, 8.2), z(7.8, 1.2, 7.2), z(8.5, 3.5, 4.6), z(6.9, 5.0, 1.1)]
    bends = [np.array([sx * 0.1, 0.35, 0.25]), np.array([sx * 0.2, 0.45, 0.1]),
             np.array([sx * 0.1, 0.45, -0.1]), np.array([sx * 0.0, 0.35, -0.25])]
    t_mem = config.fdm_pick(0.72, 1.1)
    hint = (0, 1.0, 0.2)
    bones = []
    # humerus: a muscled upper arm from the shoulder, wasting to the elbow
    hum_front = _n(np.cross(el - sh, np.array([0, 1.0, 0])) * sx + np.array([0, -0.3, 0.5]))
    bones.append(("add", Displace(_Limb(sh, el, hum_front, [(0.0, 0.72, 0.7, 0.0), (0.3, 0.6, 0.62, 0.06),
                                                          (0.75, 0.42, 0.44, 0.02), (1.0, 0.46, 0.42, -0.02)],
                                        rmin=config.fdm_pick(0.4, 0.6)), skin, 0.05), 0.3))
    # forearm (radius): long, bowed toward the leading edge, swelling at the elbow, slim to the wrist
    lead = _n(np.array([0, -1.0, 0.35]))
    fa, _, _ = _rtube([el, (el + wr) / 2 + lead * 0.25, wr],
                      lambda u: config.fdm_pick(0.48, 0.62) * (1 - 0.25 * u) + 0.1 * _bump(u, 0.0, 0.18), n_per=6)
    bones.append(("add", fa, 0.12))
    bones.append(("add", Ellipsoid(el + _bend_out(sh, el, wr) * 0.22, (0.36, 0.36, 0.4), _frame(_n(wr - sh), _bend_out(sh, el, wr))), 0.12))  # olecranon
    bones.append(("add", Ellipsoid(wr, (0.55, 0.5, 0.5), _frame(_n(wr - el), np.array([0, 0, 1.0]))), 0.1))   # wrist knob
    # thumb: metacarpal and phalanx on the leading edge, ending in a big hooked claw
    th1 = wr + np.array([sx * 0.15, -0.55, 0.42])
    th2 = th1 + np.array([sx * 0.05, -0.38, 0.12])
    rt = config.fdm_pick(0.34, 0.52)
    bones.append(("add", Tube([wr, th1, th2], [rt * 1.15, rt * 1.05, rt]), 0.06))
    bones.append(("add", Sphere(th1, rt * 1.18), 0.04))
    tcl = _n(np.array([0, -0.6, -0.8]))
    _claw_ops = OpList()
    _claw(_claw_ops, th2, _n(th2 - th1), _n(np.cross(_n(th2 - th1), tcl)), rt * 0.95, 0.75, curl=80.0)
    bones += _claw_ops.ops
    # digits 2-5: metacarpal and two phalanges, tapering, with knuckle swellings, a hooked talon at the end
    digits = []
    r0 = config.fdm_pick(0.47, 0.64)
    r1 = config.fdm_pick(0.36, 0.56)
    for i, (tp, bd) in enumerate(zip(tips, bends)):
        k1 = wr + (tp - wr) * 0.42 + bd * 0.95
        k2 = wr + (tp - wr) * 0.74 + bd * 0.62
        ctrl = [wr, k1, k2, tp]
        rr0 = r0 - 0.025 * i

        def rfun(u, rr0=rr0):
            base = rr0 + (r1 - rr0) * u
            return base * (1 + 0.16 * _bump(u, 0.43, 0.045) + 0.13 * _bump(u, 0.75, 0.04) - 0.05 * _bump(u, 0.6, 0.08)
                           - 0.05 * _bump(u, 0.88, 0.05))
        tb, Q, _ = _rtube(ctrl, rfun, n_per=5)
        bones.append(("add", tb, 0.05))
        dend = _n(Q[-1] - Q[-3])
        hook = _perp(np.array([0, 1.0, -0.3]), dend)
        tcl_ops = OpList()
        _claw(tcl_ops, Q[-1], dend, _n(np.cross(dend, hook)), r1 * 0.95, 0.6, curl=55.0)
        bones += tcl_ops.ops
        digits.append(polyline(Q))
    mem = []
    pro = Panel(polyline([sh, wr]), polyline([sh, el + (wr - el) * 0.2, wr]), t_mem, nu=6, nv=2, sag=0.2,
                hint=hint, closed=True)
    mem += pro.ops(hem=False)
    hand = []
    for i, (a, b) in enumerate(zip(digits[:-1], digits[1:])):
        p = Panel(a, b, t_mem, nu=11, nv=5, scallop=0.2 + 0.06 * i, sag=0.42, hint=hint)
        hand.append(p)
        mem += p.ops(hem=True)
    flank = z(0.5, 0.9, -2.2)
    arm = [sh, el, wr] + [digits[-1](u) for u in np.linspace(0.1, 1.0, 6)]
    plag = Panel(polyline(arm), polyline([sh, flank, hip_anchor]), t_mem, nu=14, nv=6, scallop=0.18, sag=0.55, hint=hint)
    mem += plag.ops(hem=True)
    if not config.FDM:  # tension ridges radiating from the wrist, on alternating faces
        for p in hand:
            for kk, v in enumerate((0.35, 0.68)):
                mem += p.ridge(lambda x, v=v: (0.1 + 0.62 * x, v + 0.05 * x), side=1 if kk == 0 else -1, prot=0.12, r=0.19)
        for kk, v in enumerate((0.3, 0.6)):
            mem += plag.ridge(lambda x, v=v: (0.25 + 0.5 * x, v), side=1, prot=0.12, r=0.19)
    return bones, mem


# ------------------------------------------------------------------ flame
def _flame_ops(c, s, rng, nz):
    """Lick of fire at c: a lumpy core and three curling tongues rising to points."""
    ops = []
    core = Displace(Ellipsoid(c, np.array([0.75, 0.75, 0.95]) * s), lambda X, Y, Z: 0.12 * nz(X, Y, Z), 0.12)
    ops.append(("add", core, 0.0))
    for i, (ang, hgt, lean) in enumerate(((0.0, 2.3, 0.25), (130.0, 1.7, 0.55), (250.0, 1.5, 0.6))):
        a = math.radians(ang)
        d = np.array([math.cos(a), math.sin(a), 0.0])
        p0 = c + d * 0.3 * s + np.array([0, 0, 0.3 * s])
        p1 = c + d * (0.25 + lean * 0.4) * s + np.array([0, 0, hgt * 0.55 * s])
        p2 = c + d * lean * 0.5 * s - np.array([-d[1], d[0], 0]) * 0.35 * s + np.array([0, 0, hgt * s])
        ops += bezier_tube_ops(p0, p1, p2, 0.6 * s, _rf(0.16), n=9, k=0.15)
    return ops


# ------------------------------------------------------------------ head
def _head_ops(hc, hf, hu, cut):
    """Imp head at hc looking along hf; returns ops. Fine cuts (eyes, mouth, nostrils) go to cut."""
    hs = _n(np.cross(hf, hu))  # toward the imp's left (+x when facing -Y)
    hs = hs if hs[0] > 0 else -hs
    P = lambda q: hc + q[0] * hs + q[1] * hf + q[2] * hu  # noqa: E731
    M = np.stack([hs, hf, hu], 1)
    E = lambda q, r, rr=None: Ellipsoid(P(q), r, M if rr is None else M @ rr)  # noqa: E731
    ops = OpList()
    ops.add(E((0, -0.25, 0.35), (1.45, 1.55, 1.42)), 0.0)                             # cranium
    ops.add(E((0, 0.85, -0.3), (0.95, 0.85, 0.85)), 0.5)                              # face
    ops.add(Cone(P((0, 0.75, -0.75)), P((0, 1.2, -1.65)), 0.68, config.fdm_pick(0.28, 0.48)), 0.45)  # pointed chin
    for sx in (-1, 1):
        ops.add(E((sx * 0.85, 0.85, -0.12), (0.46, 0.42, 0.34), rot_matrix(0, sx * -15, 0)), 0.3)   # cheekbones
        ops.add(E((sx * 1.15, 0.15, 0.3), (0.3, 0.5, 0.45)), 0.4)                       # temples
        ops.add(E((sx * 0.48, 1.12, -1.05), (0.42, 0.4, 0.28)), 0.3)                    # jaw corners
        # heavy brow ridge sloping down to the nose in a scowling V
        ops.add(Cone(P((sx * 0.14, 1.4, 0.18)), P((sx * 1.0, 1.0, 0.68)), config.fdm_pick(0.27, 0.42), 0.2), 0.2)
        ops.add(E((sx * 0.6, 1.15, 0.5), (0.5, 0.3, 0.28), rot_matrix(0, sx * -25, 0)), 0.2)
    # hooked nose with flared nostril wings
    ops.add(Cone(P((0, 1.45, 0.15)), P((0, 1.95, -0.3)), config.fdm_pick(0.25, 0.42), config.fdm_pick(0.22, 0.4)), 0.12)
    ops.add(Sphere(P((0, 1.9, -0.36)), 0.24), 0.08)
    for sx in (-1, 1):
        ops.add(Sphere(P((sx * 0.22, 1.72, -0.42)), config.fdm_pick(0.2, 0.3)), 0.08)
    # eyes: sockets under the brow, bulging eyeballs
    for sx in (-1, 1):
        cut.add(Ellipsoid(P((sx * 0.5, 1.32, -0.02)), (0.36, 0.26, 0.24), M), 0.1)
    eye_ops = [("add", Sphere(P((sx * 0.5, 1.14, -0.02)), 0.3), 0.05) for sx in (-1, 1)]
    # big pointed leaf ears swept out and back: a rim, a hollowed bowl and an inner ridge
    ear_ops, ear_cut = [], []
    for sx in (-1, 1):
        b0 = P((sx * 1.25, -0.15, 0.25))
        tip = P((sx * 3.35, -1.05, 1.1))
        e = _n(tip - b0)
        opening = _perp(hf * 0.85 + hu * 0.15 + hs * sx * 0.2, e)
        side = _n(np.cross(opening, e))
        L = float(np.linalg.norm(tip - b0))
        t = config.fdm_pick(0.72, 1.15)
        mid = b0 + e * L * 0.42
        ear_ops.append(("add", FlatCone(b0, mid, 0.62, 0.72, t, side=side, rr=0.3 * t), 0.25))
        ear_ops.append(("add", FlatCone(mid, tip, 0.72, _tipr(0.1), t, side=side, rr=0.3 * t), 0.15))
        ear_ops.append(("add", Ellipsoid(b0 + e * 0.15, (0.5, 0.45, 0.55), _frame(e, opening)), 0.25))  # root
        o = opening * (t * 0.5 - 0.04)
        rim = config.fdm_pick(0.17, 0.3)
        for sg in (-1, 1):   # thickened rim along both edges of the inner face, framing the bowl
            ear_cut.append(("add", Tube([b0 + e * 0.25 + side * sg * 0.5 + o, mid + side * sg * 0.6 + o,
                                         b0 + e * L * 0.8 + side * sg * 0.18 + o, tip - e * 0.12 + o * 0.5],
                                        [rim, rim, rim * 0.9, _rf(0.1)]), 0.06))
        if not config.FDM:   # inner ridge (antihelix) curving up the bowl, and a shallow bowl beside it
            ear_cut.append(("sub", FlatCone(b0 + e * L * 0.15 + o * 1.5, b0 + e * L * 0.7 + o * 1.5, 0.3, 0.2, 0.22,
                                            side=side, rr=0.08), 0.1))
            inner = [b0 + e * L * 0.18 - side * 0.05 + o, mid + side * 0.12 + o, b0 + e * L * 0.62 - side * 0.05 + o]
            ear_cut.append(("add", Tube(inner, [0.14, 0.15, 0.12]), 0.06))
    # horns: curving back from the brow, tapering to points, growth rings fading toward the tip
    horn_ops = []
    for sx in (-1, 1):
        p0 = P((sx * 0.62, 0.5, 1.1))
        p1 = P((sx * 1.05, -0.4, 2.35))
        p2 = P((sx * 1.6, -1.9, 2.7))
        ctrl = [(1 - u) ** 2 * p0 + 2 * (1 - u) * u * p1 + u * u * p2 for u in np.linspace(0, 1, 5)]
        rb = config.fdm_pick(0.5, 0.56)
        tr = _tipr(0.13)
        nr = config.fdm_pick(9, 5)
        amp = config.fdm_pick(0.075, 0.06)

        def hr(u, rb=rb, tr=tr, nr=nr, amp=amp):
            base = tr + (rb - tr) * (1 - u ** 2.0) ** 0.7
            ring = amp * (0.5 + 0.5 * math.cos(2 * math.pi * nr * u)) * max(0.0, 1 - u / 0.8)
            return base * (1 + ring) if u < 0.97 else base
        tb, _, _ = _rtube(ctrl, hr, n_per=24)
        horn_ops.append(("add", tb, 0.12))
    # mouth: a wide sly grin, opened a little, with upper and lower fangs
    grin = [P((x, 1.26 + 0.42 * (1 - (x / 0.9) ** 2), -0.6 + 0.3 * (x / 0.9) ** 2)) for x in np.linspace(-0.9, 0.9, 13)]
    gr = [config.fdm_pick(0.13 + 0.05 * (1 - abs(x / 0.9)), 0.2) for x in np.linspace(-0.9, 0.9, 13)]
    cut.add(Tube(grin, gr), 0.03)
    teeth = []
    for sx in (-1, 1):
        teeth.append(("add", Cone(P((sx * 0.52, 1.5, -0.42)), P((sx * 0.5, 1.56, -0.92)), _rf(0.17), _tipr(0.06)), 0.02))
        teeth.append(("add", Cone(P((sx * 0.3, 1.56, -0.88)), P((sx * 0.3, 1.6, -0.52)), _rf(0.15), _tipr(0.1)), 0.02))
    if not config.FDM:
        for sx in (-1, 1):
            cut.add(Sphere(P((sx * 0.2, 1.98, -0.48)), 0.09), 0.03)                       # nostrils
        cut.add(Cone(P((0, 1.5, 0.45)), P((0, 1.58, 0.15)), 0.07), 0.03)                  # scowl furrow
    return ops.ops, eye_ops + ear_ops, ear_cut, horn_ops, teeth, [(sx, P((sx * 0.5, 1.14, -0.02)) + hf * 0.29) for sx in (-1, 1)], hu


# ------------------------------------------------------------------ spade
def _spade_ops(base, d, nrm, s=1.0):
    """Barbed spade at the end of the tail: a flat arrowhead plate (rounded triangle slabs, so it has a
    uniform thickness) with back-swept barbs, lying in the plane normal to nrm, and a central rib."""
    a = _n(d)
    b = _n(np.cross(nrm, a))
    t = config.fdm_pick(0.62, 1.05)
    out = [(2.1, 0.0), (1.35, 0.42), (0.75, 0.82), (0.25, 1.05), (-0.45, 1.0), (0.12, 0.55), (0.02, 0.28)]
    pts = out + [(x, -y) for x, y in reversed(out[1:])]
    P = [base + a * x * s + b * y * s for x, y in pts]
    cen = base + a * 0.75 * s
    ops = []
    for p, q in zip(P, P[1:] + P[:1]):
        ops.append(("add", Slab(cen, p, q, t), 0.0))
    rib = [base - a * 0.25 * s, base + a * 0.9 * s, base + a * 1.9 * s]
    ops.append(("add", Tube(rib, [config.fdm_pick(0.42, 0.62), config.fdm_pick(0.4, 0.6), _tipr(0.2)]), 0.12))
    return ops


# ------------------------------------------------------------------ build
def build(seed=666):
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.08)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 25.0), h)
    n1 = Noise3(0.22, seed + 1)
    n2 = Noise3(1.6, seed + 2)
    n3 = Noise3(0.55, seed + 3)
    nfl = Noise3(0.4, seed + 4)

    def skin(X, Y, Z):  # fine leathery skin
        return 0.022 * n1(X, Y, Z) + 0.018 * n3(X, Y, Z)

    # --------------------------------------------------------------- books
    ops, cut, late = OpList(), OpList(), OpList()
    _book(ops, (0.3, 1.2, H + 0.95), (5.6, 4.1, 0.95), 9.0, spine_side=1, cut_ops=cut)
    _book(ops, (-0.2, 0.8, H + 2.65), (4.5, 3.3, 0.75), -13.0, spine_side=-1, clasp=True, cut_ops=cut, late=late)
    f.apply_ops(ops.ops)
    f.apply_ops([("sub" if op == "add" else op, p, k) for op, p, k in cut.ops])
    f.apply_ops(late.ops)
    T = H + 3.4  # top of the upper book

    # --------------------------------------------------------------- torso
    pelvis = np.array([0.0, 1.0, T + 3.0])
    belly = np.array([0.0, 0.0, T + 4.5])
    chest = np.array([0.0, -0.6, T + 6.4])
    neck = np.array([0.0, -1.4, T + 8.0])
    hc = np.array([0.0, -2.0, T + 9.6])
    Mc = rot_matrix(-28, 0, 0)
    ops = OpList()
    body_prims = [Ellipsoid(chest, (1.62, 1.22, 1.6), Mc), Cone(chest + np.array([0, -0.2, 1.0]), neck, 0.72, 0.5)]
    body_prims += [Ellipsoid(chest + np.array([sx * 1.45, 0.05, 0.8]), (0.6, 0.62, 0.56)) for sx in (-1, 1)]
    ops.add(Displace(Ellipsoid(pelvis, (1.38, 1.2, 1.1), rot_matrix(-25, 0, 0)), skin, 0.05), 0.0)
    ops.add(Displace(Ellipsoid(belly + np.array([0, -0.15, -0.1]), (1.35, 1.35, 1.3)), skin, 0.05), 0.65)   # pot belly
    ops.add(Displace(Ellipsoid(chest, (1.62, 1.22, 1.6), Mc), skin, 0.05), 0.6)                          # rib cage
    for sx in (-1, 1):
        ops.add(Ellipsoid(chest + np.array([sx * 0.72, -0.85, 0.45]), (0.68, 0.36, 0.52), Mc @ rot_matrix(0, sx * 10, 0)), 0.3)  # pectorals
        ops.add(Ellipsoid(chest + np.array([sx * 1.45, 0.05, 0.8]), (0.6, 0.62, 0.56)), 0.35)             # deltoids
        ops.add(Ellipsoid(chest + np.array([sx * 0.78, 0.82, 0.55]), (0.78, 0.38, 0.92), Mc @ rot_matrix(0, sx * 12, 0)), 0.35)  # shoulder blades
        ops.add(Ellipsoid(pelvis + np.array([sx * 1.12, -0.45, 0.55]), (0.34, 0.5, 0.3), rot_matrix(-25, 0, sx * 20)), 0.25)  # iliac crests
    ops.add(Cone(chest + np.array([0, -0.2, 1.0]), neck, 0.72, 0.5), 0.4)
    ops.add(Cone(neck, hc + np.array([0, 0.5, -0.9]), 0.5, 0.58), 0.3)
    f.apply_ops(ops.ops)
    # skeletal landmarks under the skin: ribs, collarbones, neck tendons, vertebrae, abdominal groove
    ops = OpList()
    rr = config.fdm_pick(0.16, 0.28)
    for i, zz in enumerate((0.25, -0.2, -0.65) if not config.FDM else ()):
        s = math.sqrt(max(1 - (zz / 1.6) ** 2, 0.05)) * 0.985
        for sx in (-1, 1):
            q = [np.array([sx * 1.62 * s * math.cos(math.radians(ph)), -1.22 * s * math.sin(math.radians(ph)),
                           zz - 0.55 * (ph + 30) / 80]) for ph in np.linspace(-30, 50, 6)]
            q = [p * 0.965 / math.sqrt((p[0] / 1.62) ** 2 + (p[1] / 1.22) ** 2 + (p[2] / 1.6) ** 2) for p in q]
            ops.add(Tube([chest + Mc @ p for p in q], [rr * 0.7, rr, rr, rr, rr * 0.9, rr * 0.6]), 0.12)
    rc = config.fdm_pick(0.19, 0.45)
    st0 = _onto(body_prims, chest + np.array([0, -0.9, 1.05]), rc - 0.12)
    for sx in (-1, 1):
        cl = [st0 + np.array([sx * 0.12, 0, 0])] + [_onto(body_prims, chest + np.array(q), rc - 0.12)
                                                   for q in ((sx * 0.75, -0.8, 1.15), (sx * 1.35, -0.3, 1.15))]
        ops.add(Tube(cl, [rc] * 3), 0.12)                                                             # collarbones
        rt = config.fdm_pick(0.2, 0.45)
        nt = [_onto(body_prims, p, rt - 0.14) for p in (neck + np.array([sx * 0.4, 0.0, 0.5]),
                                                       neck + np.array([sx * 0.3, -0.3, 0.0]))]
        ops.add(Tube([hc + np.array([sx * 0.7, 0.55, -0.75])] + nt + [st0 + np.array([sx * 0.12, 0, 0.05])],
                     [rt, rt, rt * 0.95, rt * 0.9]), 0.15)                                            # neck tendons
    back = catmull([neck + np.array([0, 0.36, 0.1]), chest + np.array([0, 0.98, 0.55]), belly + np.array([0, 1.1, 0.2]),
                    pelvis + np.array([0, 0.95, 0.25]), pelvis + np.array([0, 1.0, -0.3])], 5)
    ops.add(Tube(list(back), [config.fdm_pick(0.22, 0.34)] * len(back)), 0.25)
    for i in range(1, len(back) - 1, 2):
        dv = _n(back[i + 1] - back[i - 1])
        ops.add(Ellipsoid(back[i], (config.fdm_pick(0.22, 0.34), config.fdm_pick(0.26, 0.36), 0.2), _frame(dv, (0, 1, 0))), 0.1)
    f.apply_ops(ops.ops)
    if not config.FDM:
        g = [belly + np.array([0, -1.42, 0.6]), belly + np.array([0, -1.5, 0.0]), belly + np.array([0, -1.25, -0.75])]
        f.apply_ops([("sub", Tube(g, [0.06, 0.09, 0.05]), 0.08)])

    # --------------------------------------------------------------- legs (crouched, digitigrade)
    ops = OpList()
    up = np.array([0, 0, 1.0])
    for sx in (-1, 1):
        hip = pelvis + np.array([sx * 1.05, -0.2, -0.2])
        knee = np.array([sx * 2.3, -1.5, T + 4.3])
        hock = np.array([sx * 2.0, 1.2, T + 1.25])
        ball = np.array([sx * 2.25, -0.6, T + 0.4])
        ok = _bend_out(hip, knee, hock)               # front of the knee
        oh = _bend_out(knee, hock, ball)              # point of the hock (heel)
        th, sh_d = _n(knee - hip), _n(hock - knee)
        # thigh: a lean quadriceps belly high on the front, wasting toward the knee
        ops.add(Displace(_Limb(hip, knee, ok, [(0.0, 0.95, 0.92, -0.05), (0.3, 0.84, 0.9, 0.1), (0.68, 0.6, 0.62, 0.06),
                                               (0.92, 0.46, 0.44, 0.0), (1.0, 0.5, 0.46, -0.03)]), skin, 0.05), 0.4)
        ops.add(Ellipsoid(knee + ok * 0.32 - th * 0.08, (0.3, 0.2, 0.34), _frame(_n(th - sh_d), ok)), 0.12)  # kneecap
        # shin: a calf belly behind, wasting to a thin hock
        fs = _perp(ok, sh_d)
        ops.add(Displace(_Limb(knee, hock, fs, [(0.0, 0.5, 0.48, 0.0), (0.2, 0.47, 0.6, -0.16), (0.5, 0.38, 0.44, -0.08),
                                                (0.85, 0.3, 0.3, 0.0), (1.0, 0.34, 0.32, 0.0)]), skin, 0.04), 0.25)
        ops.add(Cone(knee + sh_d * 0.6 + fs * 0.4, hock + fs * 0.2 - sh_d * 0.6,
                     config.fdm_pick(0.15, 0.4), config.fdm_pick(0.13, 0.4)), 0.12)                       # shin crest
        heel = hock + oh * 0.3
        ops.add(Ellipsoid(heel, (0.26, 0.26, 0.34), _frame(oh, sh_d)), 0.12)                              # heel point
        ops.add(Cone(knee + sh_d * 1.4 - fs * 0.42, heel - sh_d * 0.05, config.fdm_pick(0.15, 0.4),
                     config.fdm_pick(0.14, 0.4)), 0.12)                                                    # Achilles tendon
        _foot(ops, hock, ball, (sx * 0.15, -1.0, 0), T)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- arms
    ops = OpList()
    sR = chest + np.array([-1.5, 0.0, 0.75])
    sL = chest + np.array([1.5, 0.0, 0.75])
    kneeR = np.array([-2.3, -1.5, T + 4.3])
    arms = ((-1, sR, np.array([-3.1, 0.4, T + 5.2]), kneeR + np.array([0.3, -0.35, 0.75])),
            (1, sL, np.array([3.6, -0.4, T + 5.4]), np.array([4.5, -2.9, T + 7.3])))
    for sx, s0, e, w in arms:
        out = _bend_out(s0, e, w)                     # point of the elbow
        fd = _n(w - e)
        ops.add(Displace(_Limb(s0, e, -out, [(0.0, 0.56, 0.56, 0.0), (0.25, 0.48, 0.5, 0.03), (0.55, 0.4, 0.46, 0.07),
                                             (0.88, 0.32, 0.31, 0.0), (1.0, 0.38, 0.32, -0.03)]), skin, 0.04), 0.25)
        ops.add(Displace(_Limb(e, w, -out, [(0.0, 0.38, 0.34, 0.0), (0.22, 0.44, 0.4, 0.06), (0.55, 0.33, 0.3, 0.02),
                                            (0.88, 0.26, 0.24, 0.0), (1.0, 0.3, 0.25, 0.0)]), skin, 0.04), 0.2)
        oc = _perp(out, fd)
        ops.add(Ellipsoid(e + oc * 0.25, (0.24, 0.22, 0.3), _frame(_n(fd + _n(s0 - e)), oc)), 0.1)       # olecranon
        spur = [e + oc * 0.3, e + oc * 0.62 - fd * 0.2 + up * 0.08, e + oc * 0.78 - fd * 0.55 + up * 0.2]
        ops.add(Tube(spur, [config.fdm_pick(0.32, 0.5), config.fdm_pick(0.27, 0.5), _tipr(0.16)]), 0.06)  # elbow spur
    _hand(ops, arms[0][3], np.array([0.35, -0.6, -0.75]), np.array([0, 0.3, -1.0]), s=0.95, curl=28.0)
    _hand(ops, arms[1][3], np.array([0.1, -0.9, 0.25]), np.array([0, 0.2, 1.0]), s=0.95, spread=20.0, curl=34.0)
    f.apply_ops(ops.ops)
    f.apply_ops(_flame_ops(arms[1][3] + np.array([-0.1, -0.75, 1.15]), 1.0, rng, nfl))

    # --------------------------------------------------------------- head
    hf = _n(np.array([0, -1.0, 0.12]))
    hu = _n(np.array([0.08, 0.15, 1.0]) - hf * (np.array([0.08, 0.15, 1.0]) @ hf))
    hcut = OpList()
    head, feat, ear_cut, horns, teeth, pupils, hu = _head_ops(hc, hf, hu, hcut)
    f.apply_ops([(op, Displace(p, skin, 0.04) if i < 3 else p, k) for i, (op, p, k) in enumerate(head)])
    f.apply_ops([("sub", p, k) for _op, p, k in hcut.ops])
    f.apply_ops(feat)
    f.apply_ops(ear_cut)
    f.apply_ops(horns)
    f.apply_ops(teeth)
    if not config.FDM:
        f.apply_ops([("sub", Cone(e - hu * 0.16, e + hu * 0.16, 0.06), 0.02) for _sx, e in pupils])

    # --------------------------------------------------------------- wings
    for sx in (-1, 1):
        sh = chest + np.array([sx * 0.9, 1.05, 1.0])
        bones, mem = _wing(sx, sh, pelvis + np.array([sx * 1.1, 0.8, 0.3]), skin)
        f.apply_ops(mem + bones)

    # --------------------------------------------------------------- tail: down onto the book, arching up to a spade
    root = pelvis + np.array([0, 1.1, -0.35])
    tail_pts = [root, np.array([0.3, 3.0, T + 0.95]), np.array([1.0, 4.6, T + 1.6]), np.array([1.4, 6.6, T + 4.2]),
                np.array([1.2, 7.4, T + 8.2]), np.array([0.8, 6.0, T + 12.2]), np.array([0.6, 3.6, T + 14.4]),
                np.array([1.2, 1.9, T + 14.1]), np.array([2.3, 1.3, T + 13.1])]
    r_end = config.fdm_pick(0.42, 0.5)
    tl, Q, _ = _rtube(tail_pts, lambda u: r_end + (0.64 - r_end) * (1 - u) ** 1.4 + 0.08 * _bump(u, 0.0, 0.08), n_per=8)
    ops = [("add", Displace(tl, lambda X, Y, Z: 0.6 * skin(X, Y, Z), 0.03), 0.1)]
    dend = _n(Q[-1] - Q[-4])
    ops += _spade_ops(Q[-1] - dend * 0.15, dend, _perp(np.array([0.2, 1.0, 0.1]), dend), s=0.95)
    f.apply_ops(ops)

    # --------------------------------------------------------------- base dressing: candle in a dish, skull, pebbles
    ops = OpList()
    cc = np.array([-7.2, -4.6, H])
    ops.add(_Cyl(cc + (0, 0, 0.12), (0, 0, 1), 1.6, 0.3, 0.12), 0.03)                               # dish
    rim = [cc + np.array([1.5 * math.cos(a), 1.5 * math.sin(a), 0.42]) for a in np.linspace(0, 2 * math.pi, 25)]
    ops.add(Tube(rim, [config.fdm_pick(0.2, 0.4)] * len(rim)), 0.04)                                  # dish lip
    ring_c = cc + np.array([1.85, 1.0, 0.2]) * 1.0
    rd = _n(np.array([1.85, 1.0, 0]))
    ring = [cc + rd * (1.55 + 0.45 + 0.45 * math.cos(a)) + np.array([0, 0, 0.62 + 0.45 * math.sin(a)])
            for a in np.linspace(-math.pi * 0.95, math.pi * 0.55, 10)]
    ops.add(Tube(ring, [config.fdm_pick(0.24, 0.5)] * len(ring)), 0.04)                               # finger ring
    ops.add(Displace(Ellipsoid(cc + (0.1, 0.05, 0.45), (1.1, 1.0, 0.14)), lambda X, Y, Z: 0.03 * n2(X, Y, Z), 0.03), 0.08)  # wax pool
    ops.add(_Cyl(cc + (0, 0, 1.9), (0, 0, 1), 0.82, 1.45, 0.08), 0.06)                               # candle
    ops.add(Ellipsoid(cc + (0.1, -0.05, 3.32), (0.86, 0.84, 0.16)), 0.08)                            # melted lip
    for a, L in ((30, 2.1), (150, 1.1), (260, 2.5), (330, 0.8)):                                      # running drips
        d = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0])
        z0 = cc + np.array([0, 0, 3.32])
        pts = [z0 + d * 0.72, z0 + d * 0.92 - (0, 0, 0.25), z0 + d * 0.9 - (0, 0, L * 0.6), z0 + d * 0.92 - (0, 0, L)]
        rd = config.fdm_pick(0.3, 0.5)
        ops.add(Tube(pts, [rd * 0.95, rd, rd * 0.95, rd * 1.05]), 0.06)
        ops.add(Ellipsoid(pts[-1] + d * 0.03 - (0, 0, 0.05), (rd * 1.1, rd * 1.1, rd * 1.25)), 0.05)
    f.apply_ops(ops.ops)
    f.apply_ops([("sub", Ellipsoid(cc + (0.05, 0, 3.58), (0.4, 0.38, 0.24)), 0.12)])                  # dished top
    ops = OpList()
    wk = [cc + (0, 0, 3.25), cc + (0.05, 0, 3.6), cc + (0.18, -0.05, 3.9)]
    ops.add(Tube(wk, [_rf(0.13)] * 3), 0.04)                                                          # bent wick
    ops.ops += _flame_ops(cc + np.array([0.15, -0.05, 4.4]), 0.52, rng, nfl)
    sk, _ = anat_skull_ops(np.array([6.4, -6.0, H + 1.62]), rot_matrix(14, 0, -35), s=0.7, jaw_open=6.0,
                           teeth=False)
    ops.ops += sk
    for c, r in (((-6.6, 4.6), 0.75), ((-5.4, 5.9), 0.5), ((7.4, 3.8), 0.7), ((3.8, -8.6), 0.55), ((-3.0, -8.4), 0.45)):
        ops.add(Displace(Ellipsoid((c[0], c[1], H + 0.15), (r * 1.2, r, r * 0.7), rot_matrix(0, 0, rng.uniform(0, 180))),
                         lambda X, Y, Z: 0.05 * n2(X, Y, Z), 0.05), 0.15)
    f.apply_ops(ops.ops)

    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    fig = f.to_manifold()

    global FIG_TOP
    base, _ = textured_base(D, "rocky", seed=seed)
    out = base + fig
    FIG_TOP = out.bounding_box()[5] - H
    return out


def frame3(w):
    """Columns (u, v, w) of an orthonormal frame with w along the given direction."""
    w = _n(w)
    up = np.array([0, 0, 1.0]) if abs(w[2]) < 0.9 else np.array([1.0, 0, 0])
    u = _n(np.cross(up, w))
    return u, np.cross(w, u), w


FIG_TOP = None


def measure_height(m):
    return FIG_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/imp.py",
#  "items": [
#   {"id": "detail:imp", "name": "Imp", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 24.0, "preview": "dnd-minis/previews/detail/imp.jpg", "hp": 10, "armor_class": 13, "challenge": 1.0, "stat_block": "Imp (SRD 5.1)", "engraved": "HP 10",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["piercing"],
#     "environment": ["nine-hells"],
#     "features": ["claws", "digitigrade", "fangs", "flames", "horns", "pointed ears", "spade tail", "tail", "wings"],
#     "gear": ["books", "candle", "skull"],
#     "immunity": ["fire", "poison"],
#     "origin": ["germanic"],
#     "pose": ["crouching"],
#     "race": ["imp"],
#     "resistance": ["bludgeoning", "cold", "piercing", "slashing"],
#     "role": ["monster"]}}
#  ]}
# ///
