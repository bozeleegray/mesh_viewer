"""Gargoyle, Medium, 25 mm base: a winged stone fiend crouched on a broken chunk of parapet, ready to pounce.

Pose: the gargoyle squats on the top of a fallen merlon on digitigrade legs, its hunched, barrel-chested
body leaning forward over the knees. The right arm is planted on the block like a knuckle-walking ape,
clawed fingers splayed and hooked over the edge; the left arm is raised beside the head, the four-clawed
hand open and cocked to strike. Two stone bat wings are half raised behind and swept back. A thick tail
drops over the back of the block onto the flagstones and curls round to the figure's left, ending in a
barbed spade.

Anatomy (realism pass): heavy, brutish anatomy carved in living granite. The limbs are swept elliptical
sections with a radius profile (muscle bellies wasting to tendon) instead of cones with ball joints: a
massive quadriceps, a kneecap and a tapering stone knee spur, a calf belly behind the shin; a bulging
biceps and forearm, a bony olecranon and a hooked elbow spur. Hands and feet: waisted, knuckled
phalanges ending in seamless tapering hooked claws. Torso: pectoral slabs with a sternal furrow, a
rectus abdominis carved as two continuous columns split by a linea alba and crossed by irregular
tendinous grooves (no bead "abs"), staggered serratus slips under the armpits, external obliques over
the flanks, latissimus flares, deltoids, a trapezius hump, shoulder blades, and a vertebral ridge
between paraspinal muscles, set with low, back-raked dorsal spines that shrink toward the hips.

Wings: each built as a hand. A muscled humerus, a bowed forearm, a knobbly wrist with a hooked thumb
claw on the leading edge, and four digits as seamless tapering bones with knuckle swellings, standing
proud of the membrane and ending in small hooked talons. Membranes: a propatagium, three hand panels
billowed back with deeply scalloped, hemmed trailing edges and tension ridges radiating from the wrist
(resin), and the arm panel to the flank and hip.

Tail: one seamless tube tapering smoothly from the root, with a low dorsal keel and a few spines near
the root, ending in a barbed spade (a flat arrowhead plate, back-swept barbs and a central rib).

Head: a broad, low cranium under a heavy, overhanging V brow with a frown furrow; small eyes sunk deep in
shadowed sockets, hollow cheeks under sharp cheekbones; a flat, flared nose with snarl wrinkles across
the bridge and nasolabial folds; a wide snarling mouth opened under a lifted upper lip, long upper
fangs, a row of smaller teeth, lower fangs and two tusks from an underslung jaw; pointed ears swept out
and back with hollowed bowls; and two horns that sweep back, curl down behind the ears and hook forward,
tapering to points with irregular growth ridges fading toward the tip.

Surface (realism pass): weathered granite rather than uniform bubbly noise: broad faceted planes with
terrace-like chipped steps, crease lines, and (resin only) patches of hairline crack networks, pitting,
raised lichen flecks, and jagged surface cracks across the chest, back, hip, a wing and the block.

FDM: drops the crack networks, pits, lichen, surface cracks, nostrils, snarl wrinkles, small teeth, membrane
tension ridges and the dorsal spines (the vertebral ridge and tail keel stay), and thickens membranes,
bones, claw roots, horn tips, spade and features to at least 1.0 mm.

Base (flagstone): the merlon (dressed stone with a chamfered top, a mortar joint, chipped and broken
corners, a crack and a pecked tooling texture), two fallen rubble blocks, a small skull and pebbles.

Engraved HP 52 (SRD 5.1 Gargoyle).

Conventions: millimetres, Z up, the gargoyle faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, OpList, Sphere, rot_matrix
from detailed.kobold import catmull
from detailed.membrane import Slab, polyline
from detailed.parts import skull_ops
from detailed.undead import Tube, spline

META = {"name": "Gargoyle", "diam": 25.0, "size": "M", "height": 28.0, "color": (128, 128, 124)}
TAGS = {"category": "monster", "race": "gargoyle", "creature_type": "elemental", "role": "monster", "weapons": [],
        "gear": ["merlon", "rubble", "skull"], "armor": "none", "features": ["pointed ears", "tusks", "horns",
        "snarl", "fangs", "tail", "spade tail", "wings", "claws", "digitigrade", "hunched"], "pose": "crouching"}

INFO = {}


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
    ax = _n(ax)
    return v * math.cos(t) + np.cross(ax, v) * math.sin(t) + ax * (ax @ v) * (1 - math.cos(t))


def _frame(z, y_hint=None):
    """Columns (x, y, z) of an orthonormal frame with z along z and y as close as possible to y_hint."""
    z = _n(z)
    if y_hint is None:
        y_hint = np.array([0, 0, 1.0]) if abs(z[2]) < 0.9 else np.array([1.0, 0, 0])
    y = _perp(y_hint, z)
    return np.stack([np.cross(y, z), y, z], 1)


def _bend_out(a, j, b):
    """Unit vector from the middle of a-b toward the joint j: the outside of the bend at j."""
    return _n(np.asarray(j, float) - 0.5 * (np.asarray(a, float) + np.asarray(b, float)))


def _tipr(resin):
    """Radius at a claw, horn or spine point: sharp on resin, the minimum feature in FDM mode."""
    return config.fdm_pick(resin, 0.5)


def _bump(u, c, w):
    return math.exp(-((u - c) / w) ** 2)


def _rtube(ctrl, rfun, n_per=6):
    """Seamless tapered tube (one Tube primitive) along a Catmull-Rom spline through ctrl; the radius is
    rfun(u) with u the normalised arc length. Returns (Tube, points, u)."""
    Q = spline(ctrl, n_per)
    L = np.r_[0.0, np.cumsum([np.linalg.norm(b - a) for a, b in zip(Q[:-1], Q[1:])])]
    u = L / L[-1]
    return Tube(Q, [float(rfun(x)) for x in u]), Q, u


def _onto(prims, p, off=0.0, it=8):
    """Point p moved along the field gradient onto the level set min(prims) = off."""
    p = np.asarray(p, float).copy()

    def d(q):
        return min(float(np.ravel(pr(np.array([[q[0]]]), np.array([[q[1]]]), np.array([[q[2]]])))[0]) for pr in prims)
    for _ in range(it):
        v = d(p) - off
        g = np.array([d(p + e * 1e-3) - d(p - e * 1e-3) for e in np.eye(3)]) / 2e-3
        p = p - v * g / max(g @ g, 1e-9)
    return p


def _grad(prims, p):
    def d(q):
        return min(float(np.ravel(pr(np.array([[q[0]]]), np.array([[q[1]]]), np.array([[q[2]]])))[0]) for pr in prims)
    return _n(np.array([d(p + e * 1e-3) - d(p - e * 1e-3) for e in np.eye(3)]))


# ------------------------------------------------------------------ swept limb section
class _Limb(Func):
    """Limb segment from a to b with an elliptical cross-section following a profile. prof rows are
    (t, half_width, half_depth, front_offset), t from a (0) to b (1); the depth axis points along `front`
    and front_offset shifts the section toward (+) or away from (-) it. Beyond the ends the section closes
    in an ellipsoidal cap, so consecutive segments meet in a smooth joint without a ball."""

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
    grid of rounded triangle slabs of thickness t. scallop: inward cut of the free edge (u = 1), cusped at
    the bones; sag: billow (mm) along the normal toward `hint`; closed: both edges also meet at u = 1.
    ops(hem) adds a thickened free border; ridge() lays a raised tension line on one face."""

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

    def ops(self, k=0.04, hem=0.0):
        Q = np.array([[self.point(i / self.nu, j / self.nv) for j in range(self.nv + 1)] for i in range(self.nu + 1)])
        ops = []
        for i in range(self.nu):
            for j in range(self.nv):
                for tri in ((Q[i, j], Q[i + 1, j], Q[i + 1, j + 1]), (Q[i, j], Q[i + 1, j + 1], Q[i, j + 1])):
                    if np.linalg.norm(np.cross(tri[1] - tri[0], tri[2] - tri[0])) > 1e-4:
                        ops.append(("add", Slab(*tri, self.t), k))
        if hem and not self.closed:
            pts = [self.point(1.0, v) for v in np.linspace(0, 1, 3 * self.nv + 1)]
            ops.append(("add", Tube(pts, [hem] * len(pts)), 0.05))
        return ops

    def ridge(self, path, side=1, prot=0.14, r=0.2, n=10):
        """Raised line on one face along path(x) -> (s, v), x in [0, 1], fading out at both ends."""
        pts = []
        for x in np.linspace(0, 1, n):
            s, v = path(x)
            off = self.t * 0.5 + prot * math.sin(math.pi * x) ** 0.6 - r
            pts.append(self.point(s, v) + side * self.normal(s, v) * off)
        return [("add", Tube(pts, [r] * n), 0.06)]


# ------------------------------------------------------------------ claws, hands, feet
def _claw(ops, p, dd, ax, r0, length, curl=50.0, tip=0.13):
    """Tapering hooked claw from p along dd, curving about ax by `curl` degrees over its length."""
    pts, d = [np.asarray(p, float)], _n(dd)
    for i in range(5):
        d = _n(rot_axis(d, ax, curl / 5.0 * (0.6 + 0.2 * i)))
        pts.append(pts[-1] + d * length / 5.0)
    tr = _tipr(tip)
    r0 = max(r0, config.fdm_pick(r0, 0.72))   # FDM: a broad enough root that the claw still tapers
    rs = [max(r0 + (tr - r0) * (i / 5.0) ** 2.6, tr) for i in range(6)]
    ops.add(Tube(pts, rs), 0.04)
    return pts[-1]


def _digit(ops, base, d, curl_ax, lens, r, curl, claw, claw_curl=50.0, dorsal=None):
    """Finger or toe: waisted phalanges with knuckle swellings, curling about curl_ax by `curl` degrees per
    joint, ending in a tapering hooked claw."""
    p, dd = np.asarray(base, float), _n(d)
    ax = _n(curl_ax)
    rmin = config.fdm_pick(0.29, 0.5)
    rr = r
    for i, L in enumerate(lens):
        q = p + dd * L
        dv = _perp(dorsal if dorsal is not None else np.cross(ax, dd), dd)
        rr = r * (1.0 - 0.1 * i)
        prof = [(0.0, rr * 1.16, rr * 1.12, 0.02), (0.5, rr * 0.86, rr * 0.82, 0.0), (1.0, rr * 1.05, rr, 0.01)]
        ops.add(_Limb(p, q, dv, prof, rmin=rmin), 0.07)
        p = q
        dd = _n(rot_axis(dd, ax, curl))
    return _claw(ops, p, dd, ax, max(rr * 0.9, rmin + 0.02), claw, curl=claw_curl)


def _hand(ops, wrist, fwd, palm_n, s=1.0, spread=16.0, curl=22.0, n=4):
    """Clawed stone hand: a heavy palm with knuckle heads, n knuckled fingers and a thumb; palm facing
    palm_n, fingers toward fwd."""
    f = _n(fwd)
    pn = _perp(palm_n, f)
    sd = _n(np.cross(pn, f))
    M = np.stack([sd, pn, f], 1)
    pc = wrist + f * 0.7 * s
    ops.add(Ellipsoid(pc, np.array([0.95, config.fdm_pick(0.5, 0.62), 0.85]) * s, M), 0.3)
    rr = config.fdm_pick(0.36, 0.52) * s
    offs = np.linspace(-1, 1, n)
    for i, a in enumerate(offs):
        d = rot_axis(f, pn, a * spread)
        knk = pc + f * 0.66 * s + sd * a * 0.6 * s
        ops.add(Ellipsoid(knk - pn * 0.1 * s, np.array([0.32, 0.3, 0.3]) * s, M), 0.1)   # knuckle head
        ln = (0.85 - 0.08 * abs(a) + 0.04 * ((i * 7) % 3 - 1)) * s
        _digit(ops, knk, d, -sd, [ln, ln * 0.72], rr, curl, 0.85 * s, claw_curl=55.0, dorsal=-pn)
    tb = pc - sd * 0.8 * s - f * 0.1 * s + pn * 0.15 * s
    td = _n(f * 0.55 - sd * 0.65 + pn * 0.45)
    _digit(ops, tb, td, -sd, [0.55 * s, 0.42 * s], rr * 1.05, 18.0, 0.7 * s, dorsal=_perp(-pn - sd * 0.5, td))


def _foot(ops, hock, ball, fwd, T, disp, amp, toe_curl=38.0):
    """Digitigrade foot: a swept metatarsus from the hock to the ball, a ball pad, three knuckled
    toes with hooked claws curling over the block edge and a dewclaw."""
    f = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.array([-f[1], f[0], 0.0])
    up = np.array([0, 0, 1.0])
    ax = _n(ball - hock)
    top = _perp(-f + up * 0.4, ax)
    ops.add(Displace(_Limb(hock, ball, top, [(0.0, 0.7, 0.68, -0.05), (0.4, 0.62, 0.56, 0.0), (0.85, 0.8, 0.6, 0.0),
                                             (1.0, 0.86, 0.62, 0.0)]), disp, amp), 0.2)
    ops.add(Ellipsoid(ball + np.array([0, 0, 0.08]), (1.05, 1.1, 0.62), np.stack([sd, f, up], 1)), 0.25)
    rr = config.fdm_pick(0.46, 0.58)
    for a in (-1, 0, 1):
        d = _n(rot_axis(f, up, a * 20.0) + np.array([0, 0, -0.05]))
        st = ball + d * 0.55 + sd * a * 0.1
        st[2] = max(st[2], T + rr * 0.95)
        n0 = 0.9 - 0.1 * abs(a)
        _digit(ops, st, d, np.cross(up, d), [n0, n0 * 0.75], rr, toe_curl, 0.85, claw_curl=60.0, dorsal=up)
    dc = ball + (hock - ball) * 0.3 - top * 0.3
    _digit(ops, dc, _n(-f * 0.6 + np.array([0, 0, -0.5])), sd, [0.42], _rf(0.36), 0.0, 0.55)


# ------------------------------------------------------------------ wings
def _wing(sx, sh, hip_anchor, disp, amp):
    """One stone bat wing (sx = +1 left, -1 right) from shoulder sh, half raised and swept back, built as
    a hand. Returns (bone ops, membrane ops, digit curves)."""
    z = lambda x, y, zz: sh + np.array([sx * x, y, zz])  # noqa: E731
    el, wr = z(2.4, 2.6, 3.0), z(4.0, 3.2, 6.6)
    tips = [z(3.2, 1.4, 11.6), z(6.0, 3.8, 10.2), z(6.6, 5.6, 5.8), z(5.2, 6.6, 0.8)]
    bends = [np.array([sx * 0.2, 0.55, 0.2]), np.array([sx * 0.3, 0.7, 0.1]),
             np.array([sx * 0.2, 0.7, -0.15]), np.array([sx * 0.0, 0.5, -0.4])]
    t_mem = config.fdm_pick(0.85, 1.15)
    hem = config.fdm_pick(0.5, 0.65)
    hint = (0, 1.0, 0.15)
    bones = []
    # humerus: a muscled upper arm wasting to the elbow
    hum_front = _n(np.cross(el - sh, np.array([0, 1.0, 0])) * sx + np.array([0, -0.3, 0.5]))
    bones.append(("add", Displace(_Limb(sh, el, hum_front, [(0.0, 1.05, 1.0, 0.0), (0.3, 0.92, 0.95, 0.08),
                                                          (0.75, 0.66, 0.68, 0.03), (1.0, 0.7, 0.66, -0.02)],
                                        rmin=config.fdm_pick(0.5, 0.6)), disp, amp), 0.4))
    # forearm: bowed toward the leading edge, swelling at the elbow, slimming to the wrist
    lead = _n(np.array([0, -1.0, 0.35]))
    fa, _, _ = _rtube([el, (el + wr) / 2 + lead * 0.3, wr],
                      lambda u: config.fdm_pick(0.68, 0.74) * (1 - 0.2 * u) + 0.14 * _bump(u, 0.0, 0.18), n_per=6)
    bones.append(("add", Displace(fa, disp, amp * 0.6), 0.15))
    bo = _bend_out(sh, el, wr)
    bones.append(("add", Ellipsoid(el + bo * 0.3, (0.5, 0.5, 0.58), _frame(_n(wr - sh), bo)), 0.12))   # olecranon
    bones.append(("add", Ellipsoid(wr, (0.78, 0.68, 0.7), _frame(_n(wr - el), np.array([0, -1.0, 0.3]))), 0.12))  # wrist knob
    # thumb on the leading edge: metacarpal and phalanx, ending in a big hooked claw
    th1 = wr + np.array([sx * 0.2, -0.75, 0.55])
    th2 = th1 + np.array([sx * 0.05, -0.5, 0.1])
    rt = config.fdm_pick(0.46, 0.55)
    bones.append(("add", Tube([wr, th1, th2], [rt * 1.2, rt * 1.08, rt]), 0.08))
    co = OpList()
    tcl = _n(np.array([0, -0.5, -0.85]))
    _claw(co, th2, _n(th2 - th1), _n(np.cross(_n(th2 - th1), tcl)), rt * 0.95, 1.0, curl=85.0)
    bones += co.ops
    # digits 2-5: seamless tapering bones with knuckle swellings, a hooked talon at each end
    digits = []
    r1 = config.fdm_pick(0.4, 0.56)
    for i, (tp, bd) in enumerate(zip(tips, bends)):
        k1 = wr + (tp - wr) * 0.42 + bd * 0.95
        k2 = wr + (tp - wr) * 0.74 + bd * 0.62
        rr0 = config.fdm_pick(0.66 - 0.04 * i, 0.78 - 0.03 * i)

        def rfun(u, rr0=rr0):
            base = rr0 + (r1 - rr0) * u
            return base * (1 + 0.17 * _bump(u, 0.42, 0.045) + 0.13 * _bump(u, 0.74, 0.04) - 0.05 * _bump(u, 0.6, 0.08)
                           - 0.05 * _bump(u, 0.88, 0.05))
        tb, Q, _ = _rtube([wr, k1, k2, tp], rfun, n_per=5)
        bones.append(("add", tb, 0.06))
        dend = _n(Q[-1] - Q[-3])
        hook = _perp(np.array([0, 1.0, -0.3]), dend)
        co = OpList()
        _claw(co, Q[-1], dend, _n(np.cross(dend, hook)), r1 * 0.95, 0.75, curl=60.0)
        bones += co.ops
        digits.append(polyline(Q))
    mem = []
    pro = Panel(polyline([sh, wr]), polyline([sh, el + (wr - el) * 0.2, wr]), t_mem, nu=6, nv=3, sag=0.3,
                hint=hint, closed=True)
    mem += pro.ops()
    hand = []
    for i, (a, b) in enumerate(zip(digits[:-1], digits[1:])):
        p = Panel(a, b, t_mem, nu=14, nv=7, scallop=0.3 + 0.05 * i, sag=0.95 + 0.1 * i, hint=hint)
        hand.append(p)
        mem += p.ops(hem=hem)
    flank = z(0.7, 1.4, -3.4)
    arm = [sh, el, wr] + [digits[-1](u) for u in np.linspace(0.1, 1.0, 6)]
    plag = Panel(polyline(arm), polyline([sh, flank, hip_anchor]), t_mem, nu=16, nv=7, scallop=0.24, sag=0.95, hint=hint)
    mem += plag.ops(hem=hem)
    if not config.FDM:  # tension ridges radiating from the wrist, on alternating faces
        for p in hand:
            for kk, v in enumerate((0.33, 0.66)):
                mem += p.ridge(lambda x, v=v: (0.08 + 0.62 * x, v + 0.04 * x), side=1 if kk == 0 else -1, prot=0.13, r=0.2)
        for kk, v in enumerate((0.3, 0.62)):
            mem += plag.ridge(lambda x, v=v: (0.25 + 0.5 * x, v), side=1, prot=0.13, r=0.2)
    return bones, mem, digits


# ------------------------------------------------------------------ head
def _head_ops(hc, hf, hu, s, cut, post, disp, amp):
    """Gargoyle head at hc looking along hf, scale s. Returns ops; mouth/eye/wrinkle cuts go to cut, eyes,
    lips, horns and teeth (added after the cuts) to post."""
    hs = _n(np.cross(hf, hu))
    hs = hs if hs[0] > 0 else -hs
    P = lambda q: hc + s * (q[0] * hs + q[1] * hf + q[2] * hu)  # noqa: E731
    M = np.stack([hs, hf, hu], 1)
    E = lambda q, r, rr=None: Ellipsoid(P(q), np.asarray(r) * s, M if rr is None else M @ rr)  # noqa: E731
    D = lambda p: Displace(p, disp, amp)  # noqa: E731
    ops = OpList()
    ops.add(D(E((0, -0.3, 0.25), (1.55, 1.5, 1.2))), 0.0)                       # broad low cranium
    ops.add(D(E((0, 0.85, -0.3), (1.15, 0.95, 0.9))), 0.5 * s)                   # muzzle
    ops.add(D(E((0, 0.72, -1.12), (1.08, 0.95, 0.5), rot_matrix(12, 0, 0))), 0.3 * s)  # underslung jaw, dropped
    ops.add(D(E((0, 1.22, -1.32), (0.72, 0.42, 0.36))), 0.22 * s)                # heavy chin
    for sx in (-1, 1):
        ops.add(E((sx * 1.0, 0.85, -0.02), (0.42, 0.45, 0.24), rot_matrix(0, sx * -22, 0)), 0.18 * s)  # sharp cheekbones
        ops.add(E((sx * 0.95, 0.2, -0.95), (0.36, 0.55, 0.45)), 0.4 * s)         # jaw muscles
        ops.add(E((sx * 1.2, -0.05, 0.45), (0.32, 0.55, 0.5)), 0.35 * s)         # temples
        # heavy overhanging brow: a shelf jutting over the eyes, rising outward from a deep V over the nose
        ops.add(D(E((sx * 0.62, 1.22, 0.58), (0.72, 0.5, 0.26), rot_matrix(0, sx * -24, sx * -14))), 0.32 * s)
    ops.add(E((0, 1.36, 0.36), (0.3, 0.32, 0.36)), 0.25 * s)                    # glabella
    # flat, broad, flared nose rising into the brow
    ops.add(Cone(P((0, 1.48, 0.2)), P((0, 1.84, -0.3)), 0.24 * s, 0.36 * s), 0.18 * s)
    for sx in (-1, 1):
        ops.add(E((sx * 0.34, 1.72, -0.34), (0.26, 0.24, 0.2)), 0.12 * s)        # nostril wings
        # nasolabial folds: from the nostril wing round the mouth corner
        ops.add(Tube([P((sx * 0.42, 1.74, -0.38)), P((sx * 0.75, 1.5, -0.55)), P((sx * 0.98, 1.22, -0.85))],
                     [0.16 * s, 0.17 * s, 0.12 * s]), 0.12 * s)
    # pointed ears swept out and back
    for sx in (-1, 1):
        b0 = P((sx * 1.35, -0.25, 0.25))
        tip = P((sx * 2.9, -1.35, 1.05))
        e = _n(tip - b0)
        nrm = _perp(hf * 0.8 + hu * 0.2, e)
        side = _n(np.cross(nrm, e))
        Me = np.stack([side, nrm, e], 1)
        L = float(np.linalg.norm(tip - b0))
        t = config.fdm_pick(0.55, 0.7)
        ops.add(Ellipsoid(b0 + e * L * 0.38, (0.75 * s, t, L * 0.45), Me), 0.25)
        ops.add(Cone(b0 + e * L * 0.6, tip, 0.5 * s, _tipr(0.15)), 0.2)
        cut.add(Ellipsoid(b0 + e * L * 0.42 + nrm * (t * 0.5 + 0.3), (0.42 * s, 0.3, L * 0.27), Me), 0.1)
    # horns: sweep back from the brow, curl down behind the ears and hook forward; growth ridges
    for sx in (-1, 1):
        ctrl = [P(q) for q in ((sx * 0.78, 0.25, 1.0), (sx * 1.08, -0.45, 1.95), (sx * 1.5, -1.45, 2.4),
                               (sx * 2.05, -2.35, 1.75), (sx * 2.25, -2.4, 0.75), (sx * 2.2, -1.75, 0.15))]
        rb = 0.62 * s
        tr = _tipr(0.12)
        nr = config.fdm_pick(11, 6)
        ra = config.fdm_pick(0.07, 0.06)
        ph = 0.3 * sx

        def hr(u, rb=rb, tr=tr, nr=nr, ra=ra, ph=ph):
            base = tr + (rb - tr) * (1 - u ** 1.6) ** 0.8
            w = nr * u + 0.12 * math.sin(9.0 * u + ph) + 0.06 * math.sin(23.0 * u)
            ring = ra * (0.5 + 0.5 * math.cos(2 * math.pi * w)) ** 2 * max(0.0, 1 - u / 0.82)
            return base * (1 + ring) if u < 0.97 else base
        tb, _, _ = _rtube(ctrl, hr, n_per=16)
        post.add(tb, 0.14)
    # mouth: a wide snarl opened under a lifted upper lip; deep eye sockets under the brow
    mouth = [P((x, 1.36 + 0.36 * (1 - (x / 1.0) ** 2), -0.66 + 0.12 * (x / 1.0) ** 2)) for x in np.linspace(-1.0, 1.0, 13)]
    cut.add(Tube(mouth, [(0.14 + 0.3 * (1 - abs(x)) ** 0.7) * s for x in np.linspace(-1.0, 1.0, 13)]), 0.06 * s)
    for sx in (-1, 1):
        cut.add(Ellipsoid(P((sx * 0.56, 1.34, 0.17)), np.array([0.34, 0.36, 0.22]) * s, M @ rot_matrix(0, sx * -18, 0)),
                0.08 * s)                                                         # deep-set sockets
        cut.add(Ellipsoid(P((sx * 1.02, 1.05, -0.45)), np.array([0.24, 0.38, 0.22]) * s, M), 0.2 * s)  # hollow cheeks
    if not config.FDM:
        for sx in (-1, 1):
            cut.add(Sphere(P((sx * 0.32, 1.98, -0.4)), 0.11 * s), 0.03)          # nostrils
            for j, (z0, w0) in enumerate(((0.02, 0.32), (-0.12, 0.38))):        # snarl wrinkles on the bridge
                q0 = P((sx * 0.06, 1.66 + 0.05 * j, z0))
                q1 = P((sx * w0, 1.55 - 0.05 * j, z0 + 0.1))
                cut.add(Cone(q0, q1, 0.06 * s, 0.045 * s), 0.02)
        cut.add(Cone(P((0, 1.42, 0.78)), P((0, 1.62, 0.36)), 0.06 * s, 0.05 * s), 0.02)  # frown furrow
    # upper lip lifted in a snarl over the fangs
    lip = [P((x, 1.44 + 0.34 * (1 - x * x), -0.43 + 0.1 * x * x + 0.05 * (1 - x * x))) for x in np.linspace(-0.95, 0.95, 11)]
    post.add(Tube(lip, [config.fdm_pick(0.13, 0.17) * s] * len(lip)), 0.08 * s)
    for sx in (-1, 1):
        ey = P((sx * 0.56, 1.2, 0.1))
        post.add(Ellipsoid(ey, np.array([0.21, 0.15, 0.11]) * s * config.fdm_pick(1.0, 1.25), M @ rot_matrix(0, sx * -18, 0)), 0.06)  # small sunken eyes
        # long upper fangs hanging from the lifted lip, smaller teeth between, lower fangs rising
        a = P((sx * 0.58, 1.62, -0.44))
        post.add(Cone(a, a - hu * 0.72 * s + hf * 0.08 * s, _rf(0.18 * s), _tipr(0.06)), 0.03)
        if not config.FDM:
            for x0, L in ((0.18, 0.22), (0.36, 0.26)):
                a = P((sx * x0, 1.78 - 0.22 * x0, -0.5))
                post.add(Cone(a, a - hu * L * s, 0.09 * s, 0.05), 0.02)
        a = P((sx * 0.34, 1.62, -0.98))
        post.add(Cone(a, a + hu * 0.38 * s + hf * 0.03 * s, _rf(0.15 * s), _tipr(0.06)), 0.02)
        # tusks jutting up out of the jaw at the mouth corners, curving out
        tk = [P((sx * 0.74, 1.4, -1.08)), P((sx * 0.86, 1.56, -0.62)), P((sx * 0.98, 1.58, -0.18))]
        post.add(Tube(tk, [0.25 * s, 0.18 * s, _tipr(0.08)]), 0.03)
    return ops.ops


# ------------------------------------------------------------------ spade
def _spade_ops(base, d, nrm, s=1.0):
    """Barbed spade at the end of the tail: a flat arrowhead plate with back-swept barbs lying in the plane
    normal to nrm, and a central rib."""
    a = _n(d)
    b = _n(np.cross(nrm, a))
    t = config.fdm_pick(0.7, 1.05)
    out = [(2.1, 0.0), (1.35, 0.45), (0.75, 0.88), (0.25, 1.12), (-0.5, 1.05), (0.12, 0.58), (0.02, 0.3)]
    pts = out + [(x, -y) for x, y in reversed(out[1:])]
    Pp = [base + a * x * s + b * y * s for x, y in pts]
    cen = base + a * 0.75 * s
    ops = []
    for p, q in zip(Pp, Pp[1:] + Pp[:1]):
        ops.append(("add", Slab(cen, p, q, t), 0.0))
    rib = [base - a * 0.4 * s, base + a * 0.9 * s, base + a * 1.95 * s]
    ops.append(("add", Tube(rib, [config.fdm_pick(0.5, 0.62), config.fdm_pick(0.42, 0.58), _tipr(0.2)]), 0.14))
    return ops


# ------------------------------------------------------------------ parapet block and rubble
def _block(ops, cut, c, half, yaw, chips=(), joint_x=None):
    """Dressed stone block centred at c, chamfered top edges, optional vertical mortar joint at local x,
    chipped corners (list of local corner points)."""
    R = rot_matrix(0, 0, yaw)
    c = np.asarray(c, float)
    P = lambda q: c + R @ np.asarray(q, float)  # noqa: E731
    ex, ey, ez = half
    ops.add(Box(c, (ex, ey, ez), 0.45, R), 0.0)
    if joint_x is not None:
        gw = config.fdm_pick(0.22, 0.4)
        cut.add(Box(P((joint_x, 0, 0.2)), (gw, ey + 0.2, ez + 0.2), 0.05, R), 0.08)
    for q, r in chips:
        cut.add(Sphere(P(q), r), 0.2)
    return P


def _rubble(ops, c, half, R, disp, amp):
    ops.add(Displace(Box(c, half, 0.35, R), disp, amp), 0.0)


def _surface_crack(f, start, direction, inward, n, step, rng, r):
    """Jagged crack: walk from start along direction with random kinks, projecting each point onto the
    surface by a ray along `inward`."""
    inward = _n(inward)
    direction = _n(direction - inward * (direction @ inward))
    side = _n(np.cross(inward, direction))
    p = np.asarray(start, float)
    path = []
    for i in range(n):
        o = p - inward * 4.0
        ts = np.arange(0.0, 8.0, f.h * 0.5)
        vals = f.sample(o + ts[:, None] * inward)
        idx = np.nonzero((vals[:-1] >= 0) & (vals[1:] < 0))[0]  # first entry from outside
        if len(idx):
            j = idx[0]
            t = ts[j] + (ts[j + 1] - ts[j]) * vals[j] / (vals[j] - vals[j + 1])
            path.append(o + t * inward)
        p = p + direction * step + side * rng.uniform(-0.45, 0.45) * step
    for a, b in zip(path[:-1], path[1:]):
        if np.linalg.norm(b - a) < step * 2.2:
            f.apply(Cone(a, b, r, r * 0.85), "sub", 0.02)


# ------------------------------------------------------------------ build
def build(seed=52):
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.104)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 31.0), h)
    n1 = Noise3(1.5, seed + 1)      # broad facets
    n2 = Noise3(1.8, seed + 2)      # tooling
    n3 = Noise3(0.2, seed + 3)      # pits, fine grain
    n4 = Noise3(1.3, seed + 4)      # crease lines
    n5 = Noise3(0.6, seed + 5)      # hairline crack network
    n6 = Noise3(2.6, seed + 6)      # where the crack networks lie
    n7 = Noise3(0.34, seed + 7)     # lichen flecks
    fine = not config.FDM

    def stone(X, Y, Z):
        """Weathered granite: terraced facets (crisp planes with chipped steps), crease lines and, on resin,
        patches of hairline cracks, pits and raised lichen flecks. Positive values cut into the surface."""
        a = n1(X, Y, Z) * 2.0
        fl = np.floor(a)
        fr = a - fl
        x = np.clip((fr - 0.4) / 0.2, 0.0, 1.0)
        v = 0.05 * (fl + x * x * x * (x * (x * 6 - 15) + 10))   # flat planes joined by short, steep risers
        v = v + 0.045 * np.maximum(0.0, 1.0 - np.abs(n4(X, Y, Z)) / 0.1) ** 2
        if fine:
            gate = np.clip(n6(X, Y, Z) * 2.5 - 0.4, 0.0, 1.0)
            v = v + 0.08 * gate * np.maximum(0.0, 1.0 - np.abs(n5(X, Y, Z)) / 0.06) ** 2
            g = n3(X, Y, Z)
            v = v + 0.06 * np.clip((g - 0.55) / 0.3, 0.0, 1.0) ** 1.5
            v = v - 0.03 * np.clip((n7(X, Y, Z) - 0.55) / 0.25, 0.0, 1.0)
        return v

    AMP = 0.2

    def tooled(X, Y, Z):
        return 0.06 * n2(X, Y, Z) + (0.03 * n3(X, Y, Z) if fine else 0.0)

    # --------------------------------------------------------------- merlon block
    ops, cut = OpList(), OpList()
    bc = np.array([0.0, 1.6, H + 2.3])
    bh = (6.7, 4.4, 2.3)
    chips = [((6.7, -4.4, 2.3), 1.5), ((-6.7, 4.4, 2.3), 1.2), ((6.7, 4.4, -1.4), 1.0), ((-2.0, -4.4, 2.3), 0.7)]
    Pb = _block(ops, cut, bc, bh, 7.0, chips=chips, joint_x=2.6)
    f.apply_ops([("add", Displace(p, tooled, 0.1), k) for _o, p, k in ops.ops])
    f.apply_ops([("sub", p, k) for _o, p, k in cut.ops])
    T = bc[2] + bh[2]  # top of the block

    # --------------------------------------------------------------- rubble on the floor
    ops = OpList()
    _rubble(ops, np.array([-7.2, -5.2, H + 1.0]), (2.0, 1.5, 1.1), rot_matrix(6, -9, 28), tooled, 0.1)
    _rubble(ops, np.array([-8.4, -1.6, H + 0.6]), (1.2, 1.0, 0.7), rot_matrix(-12, 14, -20), tooled, 0.1)
    _rubble(ops, np.array([7.6, -5.4, H + 0.7]), (1.5, 1.1, 0.8), rot_matrix(10, 6, 62), tooled, 0.1)
    for c, rr in (((-4.8, -8.2), 0.55), ((-9.6, 2.2), 0.6), ((3.6, -9.2), 0.5), ((9.6, -1.4), 0.65),
                  ((-2.8, 9.6), 0.5), ((8.2, 6.4), 0.45)):
        ops.add(Displace(Ellipsoid((c[0], c[1], H + 0.15), (rr * 1.25, rr, rr * 0.7), rot_matrix(0, 0, rng.uniform(0, 180))),
                         lambda X, Y, Z: 0.05 * n2(X, Y, Z), 0.05), 0.15)
    ops.ops += skull_ops(np.array([4.4, -8.0, H + 1.05]), yaw=-30.0, pitch=10.0, roll=-8.0, scale=0.7)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- torso (hunched, leaning forward)
    pelvis = np.array([0.0, 1.9, T + 5.0])
    belly = np.array([0.0, 0.5, T + 7.5])
    chest = np.array([0.0, -0.7, T + 10.3])
    neck = np.array([0.0, -2.0, T + 12.7])
    hc = np.array([0.0, -3.0, T + 14.3])
    lean = rot_matrix(-30, 0, 0)
    S = lambda p: Displace(p, stone, AMP)  # noqa: E731
    pel_e = Ellipsoid(pelvis, (2.3, 1.9, 1.7), rot_matrix(-20, 0, 0))
    bel_e = Ellipsoid(belly, (2.2, 1.9, 2.0), lean)
    che_e = Ellipsoid(chest, (2.9, 2.1, 2.3), lean)
    neck_c = Cone(chest + np.array([0, -0.1, 1.6]), neck, 1.45, 1.05)
    body = [pel_e, bel_e, che_e, neck_c]
    ops = OpList()
    ops.add(S(pel_e), 0.0)
    ops.add(S(bel_e), 1.0)
    ops.add(S(che_e), 1.0)                                                                       # barrel chest
    for sx in (-1, 1):
        ops.add(S(Ellipsoid(chest + np.array([sx * 2.5, 0.15, 1.15]), (1.2, 1.15, 1.1))), 0.5)    # deltoids
        ops.add(S(Ellipsoid(chest + np.array([sx * 1.15, 0.9, 1.9]), (1.25, 0.9, 0.85), rot_matrix(-35, 0, sx * 15))), 0.5)  # trapezius
        ops.add(S(Ellipsoid(chest + np.array([sx * 1.3, 1.45, 0.4]), (1.15, 0.55, 1.25), rot_matrix(-30, 0, -sx * 10))), 0.4)  # shoulder blades
        ops.add(S(Ellipsoid(chest + np.array([sx * 2.05, 0.75, -0.9]), (0.7, 1.0, 1.55), rot_matrix(-25, sx * 12, 0))), 0.6)   # latissimus flare
        ops.add(S(Ellipsoid(belly + np.array([sx * 1.75, -0.45, -0.35]), (0.75, 1.05, 1.45), rot_matrix(-25, sx * -10, 0))), 0.6)  # obliques
    ops.add(S(neck_c), 0.6)                                                                      # bull neck
    ops.add(S(Cone(neck, hc + np.array([0, 0.9, -1.0]), 1.05, 1.0)), 0.4)
    f.apply_ops(ops.ops)

    # sculpted muscle masses laid on the body surface: pectorals, rectus columns, serratus slips
    ops = OpList()
    for sx in (-1, 1):
        pc = _onto(body, chest + np.array([sx * 1.25, -2.4, 0.5]), -0.45)
        nn = _grad(body, pc)
        ua = _perp(np.array([0, 0.45, 0.9]), nn)
        Mp = np.stack([_n(np.cross(ua, nn)), nn, ua], 1) @ rot_matrix(0, sx * 14, 0)
        ops.add(S(Ellipsoid(pc, (1.4, 0.62, 1.05), Mp)), 0.3)                                     # pectoral slabs
    # rectus abdominis: two continuous columns from under the pectorals to the pubis
    rect = {}
    for sx in (-1, 1):
        pts = [_onto(body, q, -0.22) for q in (chest + np.array([sx * 0.62, -2.5, -1.15]),
                                               belly + np.array([sx * 0.66, -2.2, 0.2]),
                                               pelvis + np.array([sx * 0.55, -2.2, -0.35]))]
        rect[sx] = pts
        for a, b, w0, w1 in ((pts[0], pts[1], 0.62, 0.68), (pts[1], pts[2], 0.68, 0.5)):
            fr = _grad(body, 0.5 * (a + b))
            ops.add(S(_Limb(a, b, fr, [(0.0, w0, 0.5, 0.0), (0.5, (w0 + w1) * 0.55, 0.56, 0.06), (1.0, w1, 0.46, 0.0)])), 0.25)
        # serratus slips: staggered, angled fingers under the armpit
        for j, (dz, dy, ln) in enumerate(((-0.35, -0.6, 0.55), (-0.85, -0.45, 0.62), (-1.35, -0.25, 0.58), (-1.8, -0.05, 0.45))):
            q = _onto(body, chest + np.array([sx * 2.5, dy - 0.6, dz]), -0.12)
            nn = _grad(body, q)
            ax = _perp(np.array([-sx * 0.35, -0.6, -0.7]), nn)
            ops.add(Ellipsoid(q, (0.2 + 0.02 * (j % 2), ln, 0.24), np.stack([_n(np.cross(ax, nn)), ax, nn], 1)), 0.22)
    f.apply_ops(ops.ops)
    # grooves: linea alba, irregular tendinous inscriptions across the rectus, sternal furrow
    cutg = OpList()
    gr = config.fdm_pick(0.24, 0.26)
    mid = [0.5 * (rect[-1][i] + rect[1][i]) for i in range(3)]
    mid = [mid[0], mid[1], mid[1] + (mid[2] - mid[1]) * 0.45]
    mid = [_onto(body, m, -0.3) + _grad(body, m) * (gr + 0.2) for m in mid]
    cutg.add(Tube(mid, [gr * 0.8, gr, gr * 0.6]), 0.3)
    for sx in (-1, 1):
        a0, a1, a2 = rect[sx]
        for t, dz in ((0.3, 0.06 * sx), (0.7, -0.05 * sx), (1.12, 0.04 * sx)):
            p = a0 + (a1 - a0) * t if t <= 1 else a1 + (a2 - a1) * (t - 1)
            p = p + np.array([0, 0, dz])
            nn = _grad(body, p)
            q0 = p + nn * (0.36 + gr) - np.array([sx * 0.05, 0, 0])
            q1 = p + nn * (0.3 + gr) + np.array([sx * 0.62, 0, 0.08])
            cutg.add(Cone(q0, q1, gr * 0.85, gr * 0.65), 0.22)
    st0 = _onto(body, chest + np.array([0, -2.6, 0.9]), 0.0)
    st1 = _onto(body, chest + np.array([0, -2.6, -0.6]), 0.0)
    cutg.add(Tube([st0 + _grad(body, st0) * (gr + 0.25), st1 + _grad(body, st1) * (gr + 0.25)], [gr, gr * 0.8]), 0.3)
    f.apply_ops([("sub", p, k) for _o, p, k in cutg.ops])

    # spine: a vertebral ridge between paraspinal muscles, set with low back-raked dorsal spines
    ops = OpList()
    sp_ctrl = [neck + np.array([0, 0.95, 0.3]), chest + np.array([0, 2.0, 1.2]), belly + np.array([0, 2.05, 0.4]),
               pelvis + np.array([0, 1.75, 0.0])]
    sp = [_onto(body + [Ellipsoid(chest + np.array([sx * 1.15, 0.9, 1.9]), (1.25, 0.9, 0.85), rot_matrix(-35, 0, sx * 15))
                        for sx in (-1, 1)], p, -0.2) for p in spline(sp_ctrl, 4)]
    rs = config.fdm_pick(0.36, 0.5)
    ops.add(S(Tube(sp, [rs] * len(sp))), 0.3)
    for sx in (-1, 1):
        pm = [p + np.array([sx * 0.62, 0, 0]) - _grad(body, p) * 0.15 for p in sp[2:-2]]
        ops.add(S(Tube(pm, [0.5] * len(pm))), 0.45)                                              # paraspinals
    n_sp = len(sp)
    for j, i in enumerate(range(2, n_sp - 1, 2) if fine else ()):   # FDM: the ridge alone
        p = sp[i]
        dv = _n(sp[min(i + 1, n_sp - 1)] - sp[i - 1])
        nn = _perp(_grad(body, p), dv)
        u = i / (n_sp - 1)
        hgt = (0.85 - 0.45 * u) * (0.8 + 0.4 * rng.random())
        tipd = _n(nn + dv * 0.9)
        r0 = config.fdm_pick(0.38, 0.52)
        ops.add(Tube([p + nn * rs * 0.4, p + tipd * (rs + hgt)], [r0, _tipr(0.1)]), 0.12)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- legs (crouched, digitigrade)
    ops = OpList()
    for sx in (-1, 1):
        hip = pelvis + np.array([sx * 1.7, -0.4, -0.3])
        knee = np.array([sx * 4.1, -2.5, T + 7.0])
        hock = np.array([sx * 3.6, 2.3, T + 2.2])
        ball = np.array([sx * 3.8, -2.0, T + 0.72])
        ok = _bend_out(hip, knee, hock)
        th, sh_d = _n(knee - hip), _n(hock - knee)
        ops.add(S(_Limb(hip, knee, ok, [(0.0, 1.55, 1.5, -0.05), (0.32, 1.55, 1.75, 0.22), (0.7, 1.2, 1.28, 0.12),
                                        (0.92, 0.92, 0.9, 0.0), (1.0, 0.95, 0.9, -0.05)])), 0.5)           # thigh
        ops.add(S(Ellipsoid(knee + ok * 0.6 - th * 0.1, (0.55, 0.42, 0.6), _frame(_n(th - sh_d), ok))), 0.18)  # kneecap
        spur = [knee + ok * 0.5 + np.array([0, 0, 0.2]), knee + ok * 0.75 + np.array([sx * 0.1, -0.35, 0.75]),
                knee + ok * 0.7 + np.array([sx * 0.25, -0.55, 1.45])]
        ops.add(Tube(spur, [config.fdm_pick(0.5, 0.6), config.fdm_pick(0.34, 0.5), _tipr(0.12)]), 0.12)     # knee spur
        fs = _perp(ok, sh_d)
        ops.add(S(_Limb(knee, hock, fs, [(0.0, 0.92, 0.92, 0.0), (0.22, 0.88, 1.15, -0.3), (0.5, 0.74, 0.86, -0.14),
                                         (0.85, 0.6, 0.6, 0.0), (1.0, 0.66, 0.62, 0.0)])), 0.3)             # shin, calf
        heel = hock + _bend_out(knee, hock, ball) * 0.4
        ops.add(Ellipsoid(heel, (0.42, 0.42, 0.5), _frame(_bend_out(knee, hock, ball), sh_d)), 0.15)       # heel point
        _foot(ops, hock, ball, (sx * 0.12, -1.0, 0), T, stone, AMP, toe_curl=42.0)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- arms
    ops = OpList()
    sR = chest + np.array([-2.65, 0.1, 1.15])
    sL = chest + np.array([2.65, 0.1, 1.15])
    arms = ((-1, sR, np.array([-5.6, 0.2, T + 6.6]), np.array([-5.9, -1.9, T + 1.6])),
            (1, sL, np.array([5.9, 0.6, T + 11.4]), np.array([6.3, -2.6, T + 14.6])))
    up = np.array([0, 0, 1.0])
    for sx, s0, e, w in arms:
        out = _bend_out(s0, e, w)
        fd = _n(w - e)
        ops.add(S(_Limb(s0, e, -out, [(0.0, 1.1, 1.1, 0.0), (0.3, 1.0, 1.15, 0.12), (0.6, 0.92, 1.08, 0.12),
                                      (0.9, 0.76, 0.72, 0.0), (1.0, 0.8, 0.74, -0.03)])), 0.4)
        ops.add(S(_Limb(e, w, -out, [(0.0, 0.8, 0.76, 0.0), (0.25, 0.95, 0.9, 0.1), (0.6, 0.74, 0.68, 0.03),
                                     (0.9, 0.56, 0.5, 0.0), (1.0, 0.6, 0.52, 0.0)])), 0.3)
        oc = _perp(out, fd)
        ops.add(Ellipsoid(e + oc * 0.45, (0.42, 0.4, 0.5), _frame(_n(fd + _n(s0 - e)), oc)), 0.12)          # olecranon
        spur = [e + oc * 0.5, e + oc * 0.95 - fd * 0.3 + up * 0.1, e + oc * 1.15 - fd * 0.85 + up * 0.25]
        ops.add(Tube(spur, [config.fdm_pick(0.48, 0.58), config.fdm_pick(0.34, 0.5), _tipr(0.12)]), 0.08)  # elbow spur
    _hand(ops, arms[0][3], np.array([0.0, -0.75, -0.65]), np.array([0, 0.1, -1.0]), s=1.0, spread=15.0, curl=30.0)
    _hand(ops, arms[1][3], np.array([0.05, -0.55, 0.85]), np.array([-0.2, -1.0, -0.1]), s=1.0, spread=24.0, curl=32.0)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- head
    hf = _n(np.array([0.08, -1.0, 0.05]))
    hu = _n(np.array([0.0, 0.2, 1.0]) - hf * (np.array([0.0, 0.2, 1.0]) @ hf))
    hcut, hpost = OpList(), OpList()
    f.apply_ops(_head_ops(hc, hf, hu, 1.45, hcut, hpost, stone, AMP))
    f.apply_ops([("sub", p, k) for _op, p, k in hcut.ops])
    f.apply_ops(hpost.ops)

    # --------------------------------------------------------------- wings
    wing_digits = {}
    for sx in (-1, 1):
        sh = chest + np.array([sx * 1.5, 1.6, 1.7])
        bones, mem, digits = _wing(sx, sh, pelvis + np.array([sx * 1.9, 1.2, 0.3]), stone, AMP)
        f.apply_ops(mem + bones)
        wing_digits[sx] = (sh, digits)

    # --------------------------------------------------------------- tail: over the back of the block, curling left
    root = pelvis + np.array([0, 1.7, -0.6])
    yb = bc[1] + bh[1] + 0.2
    tail_pts = [root, np.array([0.3, 4.6, T + 1.2]), np.array([0.9, yb + 0.4, T - 0.3]),
                np.array([1.6, yb + 1.2, H + 2.0]), np.array([3.4, yb + 1.0, H + 0.85]),
                np.array([6.4, 6.3, H + 0.85]), np.array([8.4, 3.6, H + 0.95]), np.array([8.9, 0.8, H + 1.2])]
    r_end = config.r_haft(0.5)
    r_root = 1.2

    def trad(u):
        return r_end + (r_root - r_end) * (1 - u) ** 1.25 + 0.12 * _bump(u, 0.0, 0.07)
    tl, Q, U = _rtube(tail_pts, trad, n_per=8)
    ops = [("add", Displace(tl, stone, AMP), 0.15)]
    # low dorsal keel along the top, fading out toward the tip, with a few spines near the root
    keel, kr = [], []
    for q, u, qn in zip(Q[:-1], U[:-1], Q[1:]):
        if u > 0.78:
            break
        dv = _n(qn - q)
        upv = _perp(np.array([0, 0, 1.0]) if u > 0.3 else np.array([0, 1.0, 0.6]), dv)
        keel.append(q + upv * trad(u) * 0.62)
        kr.append(max(config.fdm_pick(0.34, 0.5), trad(u) * 0.42 * (1 - u / 0.9)))
    ops.append(("add", Displace(Tube(keel, kr), stone, AMP), 0.25))
    for u0, hgt in ((0.04, 0.7), (0.11, 0.6), (0.19, 0.5), (0.28, 0.38)) if fine else ():
        i = int(np.searchsorted(U, u0))
        dv = _n(Q[i + 1] - Q[i - 1])
        upv = _perp(np.array([0, 1.0, 0.6]) if u0 < 0.3 else np.array([0, 0, 1.0]), dv)
        p = Q[i] + upv * trad(u0) * 0.9
        ops.append(("add", Tube([p, p + _n(upv + dv * 0.9) * hgt], [config.fdm_pick(0.36, 0.5), _tipr(0.1)]), 0.1))
    dend = _n(Q[-1] - Q[-4])
    ops += _spade_ops(Q[-1] - dend * 0.2, dend, _perp(np.array([0, 0, 1.0]), dend), s=1.0)
    f.apply_ops(ops)

    # --------------------------------------------------------------- surface cracks (resin only)
    if fine:
        rc = 0.14
        _surface_crack(f, chest + np.array([-1.6, -2.6, 1.2]), np.array([0.5, 0, -1.0]), np.array([0, 1.0, 0.25]), 9, 0.45, rng, rc)
        _surface_crack(f, chest + np.array([0.6, 2.8, 1.5]), np.array([-0.3, 0.2, -1.0]), np.array([0, -1.0, 0.1]), 10, 0.5, rng, rc)
        _surface_crack(f, pelvis + np.array([-2.4, -1.0, 1.5]), np.array([0, -0.5, -1.0]), np.array([1.0, 0.2, 0]), 6, 0.45, rng, rc)
        _surface_crack(f, np.array([-4.6, -2.0, T + 9.0]), np.array([0.2, 0.1, -1.0]), np.array([0.6, 0.4, 0]), 7, 0.45, rng, rc)
        sh, dg = wing_digits[1]
        a, b = dg[1](0.45), dg[2](0.45)
        _surface_crack(f, a + (b - a) * 0.15, b - a, np.array([0, -1.0, 0.1]), 7, 0.45, rng, rc)
        _surface_crack(f, Pb((-3.6, -4.4, 2.0)), np.array([0.3, 0, -1.0]), np.array([0, 1.0, 0]), 9, 0.5, rng, 0.17)
        _surface_crack(f, Pb((5.2, 4.4, 2.1)), np.array([0.2, 0, -1.0]), np.array([0, -1.0, 0]), 8, 0.5, rng, 0.17)

    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    fig = f.to_manifold()

    base, _ = textured_base(D, "flagstone", seed=seed)
    out = base + fig
    INFO["top"] = float(out.bounding_box()[5] - H)
    INFO["crown"] = float(hc[2] + 1.45 * 1.5 - H)
    return out


def measure_height(m):
    """Top of the head above the base top (the raised wing tips are higher)."""
    return INFO.get("crown")


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/gargoyle.py",
#  "items": [
#   {"id": "detail:gargoyle", "name": "Gargoyle", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 28.0, "preview": "dnd-minis/previews/detail/gargoyle.jpg", "hp": 52, "armor_class": 15, "challenge": 2.0, "stat_block": "Gargoyle (SRD 5.1)", "engraved": "HP 52",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["hills", "laboratory", "mountain", "plane-of-earth", "ruins", "temple", "tomb", "underdark", "urban"],
#     "features": ["claws", "digitigrade", "fangs", "horns", "hunched", "pointed ears", "snarl", "spade tail", "tail", "tusks", "wings"],
#     "gear": ["merlon", "rubble", "skull"],
#     "immunity": ["poison"],
#     "pose": ["crouching"],
#     "race": ["gargoyle"],
#     "resistance": ["bludgeoning", "piercing", "slashing"],
#     "role": ["monster"]}}
#  ]}
# ///
