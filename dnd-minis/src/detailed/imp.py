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

from detailed.kobold import catmull
from detailed.membrane import Slab, polyline
from detailed.undead import Tube, spline
from detailkit import config
from detailkit import rustmodel
from detailkit.sdf import Cone, Displace, Ellipsoid, Func, OpList, Sphere

META = {"name": "Imp", "diam": 25.0, "size": "S", "height": 24.0, "color": (168, 92, 80)}
TAGS = {"category": "monster", "race": "imp", "creature_type": "fiend", "role": "monster",
        "weapons": [], "gear": ["books", "candle", "skull"], "armor": "none", "features": ["pointed ears", "horns",
        "fangs", "tail", "wings", "claws", "spade tail", "digitigrade", "flames"], "pose": "crouching"}
INFO = {}


def build():
    return rustmodel.build("imp", INFO)  # dnd-models/src/models/imp.rs


# used by other Python models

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


def _bump(u, c, w):
    return math.exp(-((u - c) / w) ** 2)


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


def measure_height(m):
    return INFO["fig_top"]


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
