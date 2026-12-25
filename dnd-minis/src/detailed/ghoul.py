"""Ghoul, Medium, 25 mm base: a starved grave-robber crouched in front of a toppled headstone, one clawed
hand planted in the earth and the other raised to rake, its jaw hanging open.

Pose: a low stalking crouch, asymmetric like a sprinter in the blocks: the left knee drawn up high in
front with the foot planted on its ball, heel raised; the right knee dropped low just above the ground with
that foot behind, heel up and toes bent flat. The back hunched in a curve from the pelvis to a jutting neck,
the head thrust forward and slightly up. The long left arm reaches down outside the knee to plant a hand
in the soil with the talons dug in; the right arm is cocked high, the upper arm out and back and the
forearm angled up and forward, elbow bent near a right angle, the hand cocked to rake with curled talons.

Anatomy (realism pass): emaciated and naturalistic. The limbs are swept elliptical sections with a radius
profile, not tubes: muscle bellies high on the thigh, calf and forearm tapering to tendon and bone at the
knee, ankle and wrist; the joints are the meeting of those sections plus bone landmarks (kneecap, tibial
tuberosity and crest, malleoli, Achilles tendon, epicondyles, olecranon, ulna ridge, flexor tendons at the
wrist), no ball joints. Ribs stand out in sloping arcs either side of a sternum ridge over a sunken waist;
collarbones, shoulder blades with deltoids over a bony shoulder point, a row of vertebra knobs down the
hunch, protruding iliac crests. Bony hands with metacarpal tendons, swollen knuckles and waisted
phalanges ending in tapering hooked talons; long bony feet with a heel bone, tendons over the instep and
four knuckled clawed toes gripping the soil. Wrinkled leathery skin noise over everything.

Head: a skull under tight skin: an elongated bald cranium, temple hollows, a heavy scowling brow ridge
over deep almond sockets with small eyes sunk far back, sharp cheekbones and zygomatic arches over hollow
cheeks, a rotted-away nose leaving a nasal cavity with slit nostrils, pointed ears laid back with hollowed
bowls, a hinged-open bony mandible with a pointed chin, rows of needle teeth top and bottom and a tongue
lying in the jaw; neck tendons, an Adam's apple.

Costume: a rotted loincloth: a twisted rope belt round the hips with a knot and tail; a front rag hanging
between the thighs and a longer rear rag over the buttocks, each a cloth sheet cupped round the body and
falling in pipe folds that deepen toward a ragged, tongued hem.

Base (earth): a weathered, round-topped headstone tilted back and to the side behind the ghoul (a sunken
panel with a carved circle-cross, a crack running down from a chipped shoulder), a mound of dug-up grave soil
with clods, a gnawed femur, a skull and pebbles.

Conventions: millimetres, Z up, the ghoul faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, OpList, Sphere, rot_matrix
from detailed.imp import _n, _perp, _rf, rot_axis
from detailed.kobold import catmull
from detailed.parts import bone_ops, skull_ops

META = {"name": "Ghoul", "diam": 25.0, "size": "M", "height": 22.0, "color": (150, 160, 138)}
TAGS = {"category": "monster", "race": "ghoul", "creature_type": "undead", "role": "monster", "weapons": [],
        "gear": ["rope", "headstone", "femur", "skull"], "armor": "none", "features": ["bald", "pointed ears",
        "open mouth", "loincloth", "claws", "rot", "hunched"], "pose": "crouching"}


def _chain(ops, pts, r0, r1, k=0.08, disp=None, amp=0.0):
    """Tapered tube along a dense point list."""
    n = len(pts)
    for i in range(n - 1):
        ra = r0 + (r1 - r0) * i / (n - 1)
        rb = r0 + (r1 - r0) * (i + 1) / (n - 1)
        p = Cone(pts[i], pts[i + 1], ra, rb)
        ops.add(Displace(p, disp, amp) if disp is not None else p, k)


def _frame(z, y_hint):
    """Columns (x, y, z) with z along z and y as close as possible to y_hint."""
    z = _n(z)
    y = _perp(y_hint, z)
    return np.stack([np.cross(y, z), y, z], 1)


# ------------------------------------------------------------------ swept limb section
class _Seg(Func):
    """Limb segment from a to b with an elliptical cross-section that follows a profile.

    prof rows are (t, half_width, half_depth, front_offset): t runs 0..1 from a to b, the depth axis points
    along `front` (made perpendicular to the segment), and front_offset shifts the section centre toward
    (+) or away from (-) the front, e.g. a calf belly behind the shin. The profile is smoothed with a
    Catmull-Rom spline. Beyond either end the section closes in an ellipsoidal cap, so consecutive
    segments meet in a smooth joint without a ball."""

    def __init__(self, a, b, front, prof, rmin=None):
        a, b = np.asarray(a, float), np.asarray(b, float)
        ax = b - a
        L = float(np.linalg.norm(ax))
        e = ax / L
        fr = _perp(front, e)
        sd = np.cross(e, fr)
        rows = catmull(np.asarray(prof, float), 6)
        rows = rows[np.argsort(rows[:, 0])]
        rmin = config.fdm_pick(0.29, 0.5) if rmin is None else rmin
        ts = rows[:, 0]
        W = np.maximum(rows[:, 1], rmin)
        D = np.maximum(rows[:, 2], rmin)
        O = rows[:, 3]
        m = float(max(W.max(), (D + np.abs(O)).max())) + 0.1

        def fn(X, Y, Z):
            px, py, pz = X - a[0], Y - a[1], Z - a[2]
            s = px * e[0] + py * e[1] + pz * e[2]
            t = np.clip(s / L, 0.0, 1.0)
            w = np.interp(t, ts, W)
            d = np.interp(t, ts, D)
            o = np.interp(t, ts, O)
            u = px * sd[0] + py * sd[1] + pz * sd[2]
            v = px * fr[0] + py * fr[1] + pz * fr[2] - o
            ao = np.where(s < 0, s, np.where(s > L, s - L, 0.0))
            r = np.minimum(w, d)
            ne = np.sqrt((u / w) ** 2 + (v / d) ** 2 + (ao / r) ** 2)
            return (ne - 1.0) * r

        super().__init__(fn, np.minimum(a, b) - m, np.maximum(a, b) + m)


def _bend_out(a, j, b):
    """Unit vector from the middle of a-b toward the joint j: the outside of the bend at j."""
    return _n(np.asarray(j, float) - 0.5 * (np.asarray(a, float) + np.asarray(b, float)))


# ------------------------------------------------------------------ hands and feet
def _digit(ops, base, d, curl_ax, lens, r, curl, talon, t_curl=40.0, dorsal=None):
    """Bony finger or toe: waisted phalanges with swollen knuckles, curling about curl_ax by `curl`
    degrees per joint, ending in a tapering hooked talon. dorsal: back-of-finger direction (knuckle side)."""
    p, dd = np.asarray(base, float), _n(d)
    ax = _n(curl_ax)
    rmin = config.fdm_pick(0.31, 0.5)
    for i, L in enumerate(lens):
        q = p + dd * L
        dv = dorsal if dorsal is not None else np.cross(ax, dd)
        dv = _perp(dv, dd)
        rr = r * (1.0 - 0.1 * i)
        prof = [(0.0, rr * 1.18, rr * 1.12, 0.03), (0.45, rr * 0.92, rr * 0.86, 0.0),
                (1.0, rr * 1.04, rr * 1.0, 0.02)]
        ops.add(_Seg(p, q, dv, prof, rmin=rmin), 0.07)
        p = q
        dd = _n(rot_axis(dd, ax, curl))
    # talon: keratin hook from the last joint, tapering to a point and curving on along the curl
    rt0 = max(r * 0.82, rmin)
    tip_r = config.fdm_pick(0.09, 0.5)
    pts = [p]
    dt = dd
    seg = talon / 4.0
    for i in range(4):
        dt = _n(rot_axis(dt, ax, t_curl / 4.0 * (1 + 0.3 * i)))
        pts.append(pts[-1] + dt * seg)
    for i in range(4):
        ra = rt0 + (tip_r - rt0) * (i / 4.0) ** 2.5
        rb = rt0 + (tip_r - rt0) * ((i + 1) / 4.0) ** 2.5
        ops.add(Cone(pts[i], pts[i + 1], ra, rb), 0.04 if i == 0 else 0.0)
    return pts[-1]


def _hand(ops, wrist, fwd, palm_n, s=1.0, spread=12.0, curl=22.0, talon=1.0, thumb_curl=18.0):
    """Long, bony hand: a flat palm with metacarpal tendons on the back, four three-jointed knuckled fingers
    ending in hooked talons, and a two-jointed thumb."""
    f = _n(fwd)
    pn = _perp(palm_n, f)       # palm side
    sd = _n(np.cross(pn, f))
    bk = -pn                    # back of the hand
    M = np.stack([sd, pn, f], 1)
    pc = wrist + f * 0.75 * s
    ops.add(Ellipsoid(pc - pn * 0.02, np.array([0.68, config.fdm_pick(0.3, 0.5), 0.85]) * s, M), 0.22)
    ops.add(Ellipsoid(pc + pn * 0.12 - sd * 0.32 * s - f * 0.25 * s, np.array([0.26, 0.2, 0.36]) * s, M), 0.18)  # thenar pad
    r = config.fdm_pick(0.3, 0.5) * s
    tr = config.fdm_pick(0.1, 0.42)
    for i, a in enumerate((-1.5, -0.5, 0.5, 1.5)):
        d = rot_axis(f, pn, a * spread)
        knk = pc + f * 0.7 * s + sd * a * 0.32 * s
        # metacarpal tendon on the back of the hand from the wrist to the knuckle
        ops.add(Cone(wrist + f * 0.15 * s + sd * a * 0.12 * s + bk * 0.18 * s, knk + bk * 0.2 * s, tr, tr), 0.1)
        ops.add(Ellipsoid(knk + bk * 0.12 * s, np.array([0.22, 0.2, 0.24]) * s, M), 0.08)  # knuckle head
        ln = (0.95 - 0.13 * abs(a) - (0.08 if a > 1 else 0.0)) * s
        _digit(ops, knk, d, -sd, [ln, ln * 0.72, ln * 0.55], r, curl, talon * 0.95 * s, dorsal=bk)
    tb = pc - sd * 0.6 * s - f * 0.25 * s + pn * 0.12 * s
    td = _n(f * 0.6 - sd * 0.6 + pn * 0.5)
    _digit(ops, tb, td, -sd, [0.6 * s, 0.48 * s], r * 1.05, thumb_curl,
           talon * 0.75 * s, dorsal=_perp(bk - sd * 0.5, td))


def _foot(ops, ankle, ball, fwd, T, s_side):
    """Long bony foot on its toes: heel bone behind the raised ankle, malleoli, a tendon-ridged instep from
    the ankle to the ball, and four knuckled clawed toes lying forward on the ground, tips dug in."""
    f = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.array([-f[1], f[0], 0.0])
    up = np.array([0, 0, 1.0])
    ax = _n(ball - ankle)
    top = _perp(-f + up * 0.6, ax) if ax[2] < -0.8 else _perp(up, ax)
    Lf = float(np.linalg.norm(ball - ankle))
    prof = [(0.0, 0.42, 0.4, -0.05), (0.3, 0.46, 0.34, 0.0), (0.75, 0.55, 0.3, 0.0), (1.0, 0.62, 0.3, 0.0)]
    ops.add(_Seg(ankle, ball, top, prof), 0.22)
    # heel bone (calcaneus) behind and below the ankle, Achilles tendon inserts on it
    heel = ankle - top * 0.2 - ax * 0.05 + (ankle - ball) / max(Lf, 1e-6) * 0.25
    ops.add(Ellipsoid(heel, (0.34, 0.3, 0.5), _frame(_n(ankle - ball + top * 0.5), sd)), 0.2)
    for sx in (-1, 1):  # malleoli: the inner one higher
        ops.add(Ellipsoid(ankle + sd * sx * 0.38 + ax * (0.05 if sx == s_side else -0.08),
                          (_rf(0.18), 0.22, 0.26), _frame(ax, sd)), 0.1)
    tr = config.fdm_pick(0.09, 0.42)
    rr = config.fdm_pick(0.3, 0.5)
    for a in (-1.5, -0.5, 0.5, 1.5):
        d = _n(rot_axis(f, up, a * 12.0) + np.array([0, 0, 0.05]))
        st = ball + sd * a * 0.36 + d * 0.15
        st[2] = max(st[2], T + rr * 0.95)
        # extensor tendon over the instep to each toe
        ops.add(Cone(ankle + top * 0.32 + sd * a * 0.08, st + up * rr * 0.75, tr, tr), 0.12)
        n0 = 0.62 - 0.08 * abs(a)
        _digit(ops, st, d, np.cross(up, d), [n0, n0 * 0.72], rr * 1.02, 26.0, 0.7, t_curl=45.0, dorsal=up)


# ------------------------------------------------------------------ head
def _head(hc, hf, hu, skin):
    """Ghoul head at hc looking along hf with up hu. Returns (adds, cuts, details)."""
    hs = _n(np.cross(hf, hu))
    hs = hs if hs[0] > 0 else -hs
    P = lambda q: hc + q[0] * hs + q[1] * hf + q[2] * hu  # noqa: E731
    M = np.stack([hs, hf, hu], 1)
    add, cut, det = OpList(), OpList(), OpList()
    add.add(Displace(Ellipsoid(P((0, -0.5, 0.48)), (1.32, 1.85, 1.42), M), skin, 0.06), 0.0)  # long cranium
    add.add(Ellipsoid(P((0, 0.72, -0.35)), (1.0, 0.85, 0.92), M), 0.45)                       # face
    for sx in (-1, 1):  # brow ridge in two arcs, inner ends lower: a scowl
        add.add(Ellipsoid(P((sx * 0.5, 1.22, 0.4)), (0.56, 0.3, 0.2), M @ rot_matrix(0, sx * 14, 0)), 0.22)
    add.add(Ellipsoid(P((0, 1.32, 0.28)), (0.26, 0.24, 0.2), M), 0.15)                        # glabella
    add.add(Ellipsoid(P((0, 1.0, -0.92)), (0.62, 0.44, 0.34), M), 0.3)                        # maxilla
    add.add(Ellipsoid(P((0, 0.1, -1.6)), (0.8, 0.8, 0.85), M), 0.4)                          # throat
    for sx in (-1, 1):
        add.add(Ellipsoid(P((sx * 0.86, 1.05, -0.3)), (0.36, 0.3, 0.22), M), 0.18)            # cheekbones
        add.add(Cone(P((sx * 0.98, 0.9, -0.33)), P((sx * 1.22, -0.05, -0.28)), _rf(0.2), _rf(0.17)), 0.15)  # zygomatic arch
        # mandible: ramus from the hinge down to the angle, body forward to the chin
        hinge, angle = P((sx * 0.98, -0.1, -0.62)), P((sx * 0.88, 0.2, -2.2))
        ra = _n(angle - hinge)
        add.add(Ellipsoid(0.5 * (hinge + angle) + hf * 0.12, (config.fdm_pick(0.3, 0.5), 0.45, 0.5 * np.linalg.norm(angle - hinge) + 0.2),
                          _frame(ra, hf)), 0.18)                                                 # ramus plate
        add.add(Cone(angle, P((sx * 0.3, 1.05, -2.75)), config.fdm_pick(0.3, 0.5), config.fdm_pick(0.28, 0.5)), 0.15)
    add.add(Ellipsoid(P((0, 0.5, -2.45)), (0.6, 0.62, 0.24), M), 0.2)                         # jaw floor
    add.add(Ellipsoid(P((0, 1.1, -2.8)), (0.3, 0.22, 0.22), M), 0.2)                        # pointed chin
    add.add(Ellipsoid(P((0, 0.6, -2.85)), (0.22, 0.24, 0.2), M), 0.15)                       # Adam's apple below the jaw
    # pointed ears laid back close to the skull
    for sx in (-1, 1):
        b0 = P((sx * 1.25, -0.25, 0.0))
        tip = P((sx * 2.25, -1.75, 0.85))
        e = _n(tip - b0)
        nrm = _perp(hf * 0.8 + hs * sx * 0.5, e)
        side = _n(np.cross(nrm, e))
        Me = np.stack([side, nrm, e], 1)
        L = float(np.linalg.norm(tip - b0))
        t = config.fdm_pick(0.34, 0.55)
        add.add(Ellipsoid(b0 + e * L * 0.3, (0.55, t, L * 0.36), Me), 0.22)
        for fr_, wd in ((0.55, 0.42), (0.72, 0.3), (0.86, 0.2), (0.96, 0.12)):  # leaf blade narrowing to a point
            add.add(Ellipsoid(b0 + e * L * fr_, (max(wd, config.fdm_pick(0, 0.5)), config.fdm_pick(t * (1.0 - 0.2 * fr_), t),
                                                  L * 0.16), Me), 0.12)
        add.add(Ellipsoid(b0 + e * L * 0.08 + nrm * 0.05, (0.2, 0.22, 0.3), Me), 0.1)       # earlobe root
        cut.add(Ellipsoid(b0 + e * L * 0.38 + nrm * (t * 0.5 + config.fdm_pick(0.22, 0.4)), (0.3, 0.24, L * 0.26), Me), 0.08)
    # cuts: temple hollows, sunken cheeks, deep almond eye sockets, open mouth, nasal cavity, brow furrows
    for sx in (-1, 1):
        cut.add(Ellipsoid(P((sx * 1.4, 0.5, 0.1)), (0.28, 0.55, 0.42), M), 0.3)
        cut.add(Ellipsoid(P((sx * config.fdm_pick(1.16, 1.3), 0.8, -1.05)), (0.34, 0.52, 0.42), M), 0.3)
        cut.add(Ellipsoid(P((sx * 0.47, config.fdm_pick(1.45, 1.55), 0.0)), (0.42, 0.52, 0.25), M @ rot_matrix(0, -sx * 14, 0)), 0.16)
    cut.add(Ellipsoid(P((0, 1.22, -1.82)), (0.54, 0.95, 0.52), M), 0.1)                         # mouth
    cut.add(Ellipsoid(P((0, 1.64, -0.55)), (0.24, 0.36, 0.26), M), 0.06)                       # nasal cavity
    if not config.FDM:
        for sx in (-1, 1):
            cut.add(Cone(P((sx * 0.11, 1.8, -0.62)), P((sx * 0.2, 1.68, -0.4)), 0.075), 0.02)  # slit nostrils
        for z in (0.98, 1.22):                                                                  # forehead furrows
            pts = [P((x, 0.92 + 0.18 * (1 - x * x), z)) for x in np.linspace(-0.7, 0.7, 7)]
            for a, b in zip(pts[:-1], pts[1:]):
                cut.add(Cone(a + hf * 0.32, b + hf * 0.32, 0.065), 0.03)
    # details after the cuts: small eyes sunk deep in the sockets, rotted nasal bridge, teeth, tongue
    for sx in (-1, 1):
        det.add(Ellipsoid(P((sx * 0.47, 1.0, -0.02)), (0.17, 0.14, 0.12), M), 0.05)
    det.add(Ellipsoid(P((0, 1.47, -0.1)), (0.15, 0.13, 0.3), M), 0.12)                        # nasal bridge stub
    tr = config.fdm_pick(0.08, 0.48)
    tb_ = config.fdm_pick(0.2, 0.5)
    for i, a in enumerate((-66, -36, -12, 12, 36, 66)):  # upper needle teeth, longest at the canines, pointing down
        a = math.radians(a)
        ln = 0.42 if abs(i - 2.5) == 1.5 else 0.32
        b = P((0.5 * math.sin(a), 0.86 + 0.56 * math.cos(a), -1.16))
        det.add(Cone(b, b - hu * ln + hf * 0.03, tb_, tr), 0.02)
    for a in (-55, -20, 20, 55):  # lower teeth on the mandible, pointing up
        a = math.radians(a)
        b = P((0.44 * math.sin(a), 0.88 + 0.54 * math.cos(a), -2.38))
        det.add(Cone(b, b + hu * 0.34 + hf * 0.02, tb_, tr), 0.02)
    det.add(Ellipsoid(P((0.03, 0.85, -2.25)), (0.36, 0.6, 0.15), M), 0.1)                    # tongue in the jaw
    return add, cut, det


# ------------------------------------------------------------------ loincloth
def _flap(top, s, n, L, w0, w1, t, amp, nf, seed, cup=0.0, lean=0.0, jag=0.3):
    """Hanging cloth sheet: its top centre at `top`, s the lateral axis, falling straight down (gravity)
    with n its outward normal. It cups round the body (cup * u^2 toward -n), leans outward with depth
    (lean * v), and falls in pipe folds whose depth grows toward a ragged hem of tongues."""
    top = np.asarray(top, float)
    dn = np.array([0, 0, -1.0])
    s = _perp(s, dn)
    n = _perp(n, dn)
    n = _perp(n, s)
    rng = np.random.default_rng(seed)
    fr = [(1.0, rng.uniform(0, 6.28)), (1.9, rng.uniform(0, 6.28)), (3.1, rng.uniform(0, 6.28))]
    wl = 2.0 * w1 / nf
    hj = [(rng.uniform(2.2, 3.4), rng.uniform(0, 6.28)), (rng.uniform(4.2, 5.6), rng.uniform(0, 6.28))]
    ext = max(w1, L) + amp + 1.0

    def fn(X, Y, Z):
        px, py, pz = X - top[0], Y - top[1], Z - top[2]
        u = px * s[0] + py * s[1] + pz * s[2]
        v = px * dn[0] + py * dn[1] + pz * dn[2]
        w = px * n[0] + py * n[1] + pz * n[2]
        vv = np.clip(v / L, 0.0, 1.0)
        ph = 2 * math.pi * u / wl
        fold = 0.7 * np.sin(ph + fr[0][1]) + 0.3 * np.sin(fr[1][0] * ph + fr[1][1])
        dfold = (0.7 * np.cos(ph + fr[0][1]) + 0.3 * fr[1][0] * np.cos(fr[1][0] * ph + fr[1][1])) * 2 * math.pi / wl
        hw = w0 + (w1 - w0) * vv
        a = amp * (0.2 + 0.8 * vv) * np.clip(1.0 - (np.abs(u) / hw) ** 4, 0.0, 1.0)  # folds flatten out at the cut sides
        surf = lean * np.clip(v, 0, None) - cup * u * u + a * fold
        slope = np.sqrt(1.0 + (a * dfold - 2 * cup * u) ** 2)
        dslab = np.abs(w - surf) / slope - t * 0.5
        du = np.abs(u) - hw
        hem = L + jag * (0.55 * np.sin(hj[0][0] * u + hj[0][1]) + 0.45 * np.abs(np.sin(hj[1][0] * u + hj[1][1])) - 0.5) \
            - 0.25 * jag * (u / w1) ** 2
        dv = np.maximum(-v, v - hem)
        # rounded rim: the cut sides and hem meet the cloth faces in a rolled edge, not a knife edge
        rr = t * 0.45
        q1, q2 = dslab + rr, np.maximum(du, dv) + rr
        return np.sqrt(np.maximum(q1, 0) ** 2 + np.maximum(q2, 0) ** 2) + np.minimum(np.maximum(q1, q2), 0) - rr

    return Func(fn, top - ext, top + ext)


# ------------------------------------------------------------------ headstone
def _headstone_sdf(c, R, w, t, hgt):
    """Round-topped slab: width 2w, thickness 2t, straight sides up to hgt then a semicircular top."""
    c = np.asarray(c, float)

    def f(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        lx = R[0, 0] * dx + R[1, 0] * dy + R[2, 0] * dz
        ly = R[0, 1] * dx + R[1, 1] * dy + R[2, 1] * dz
        lz = R[0, 2] * dx + R[1, 2] * dy + R[2, 2] * dz
        side = np.where(lz > hgt, np.sqrt(lx * lx + (lz - hgt) ** 2) - w, np.abs(lx) - w)
        prof = np.maximum(side, -lz - 1.5)
        return np.maximum(prof, np.abs(ly) - t) - 0.0
    ext = w + hgt + t + 2.0
    return Func(f, c - ext, c + ext)


# ------------------------------------------------------------------ build
def build(seed=1313):
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R, H, R_top = base_dims(D)
    T = H
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 24.0), config.vox(0.085))
    n1 = Noise3(0.32, seed + 1)
    n2 = Noise3(1.4, seed + 2)
    n3 = Noise3(0.16, seed + 3)
    n4 = Noise3(0.7, seed + 4)

    def skin(X, Y, Z):
        return 0.025 * n3(X, Y, Z) + 0.03 * n1(X, Y, Z)

    def soil(X, Y, Z):
        return 0.12 * n2(X, Y, Z) + 0.05 * n3(X, Y, Z)

    # --------------------------------------------------------------- base dressing behind: headstone and grave mound
    ops = OpList()
    hsR = rot_matrix(-14, 0, 18)  # tilted back, turned
    hs_c = np.array([4.6, 7.4, T - 0.6])
    ops.add(Displace(_headstone_sdf(hs_c, hsR, 2.7, 0.62, 5.2), lambda X, Y, Z: 0.05 * n4(X, Y, Z), 0.05), 0.0)
    ops.add(Displace(Ellipsoid((-5.2, 6.4, T - 0.3), (4.4, 3.4, 1.7), rot_matrix(0, 0, 25)), soil, 0.18), 0.6)
    for c, r in (((-8.6, 3.6), 0.75), ((-2.4, 8.9), 0.6), ((-7.6, 8.0), 0.55), ((-1.6, 5.4), 0.5)):
        ops.add(Displace(Sphere((c[0], c[1], T + 0.15), r), soil, 0.12), 0.2)
    f.apply_ops(ops.ops)
    Ph = lambda q: hs_c + hsR @ np.asarray(q, float)  # noqa: E731
    cut = OpList()
    cut.add(Sphere(Ph((2.6, -0.2, 7.2)), 1.1), 0.2)                              # chipped shoulder
    cut.add(Box(Ph((0, -0.62, 4.6)), (1.9, 0.18, 2.7), 0.3, hsR), 0.1)           # sunken face panel
    crack = [Ph((1.9, -0.7, 6.9)), Ph((1.2, -0.7, 5.9)), Ph((1.5, -0.7, 4.9)), Ph((0.6, -0.7, 3.8)),
             Ph((0.9, -0.7, 2.6)), Ph((0.2, -0.7, 1.4))]
    cw = config.fdm_pick(0.12, 0.25)
    for a, b in zip(crack[:-1], crack[1:]):
        cut.add(Cone(a, b, cw, cw * 0.8), 0.03)
    f.apply_ops([("sub", p, k) for _o, p, k in cut.ops])
    ops = OpList()  # carved circle-cross raised inside the panel
    rc = config.fdm_pick(0.17, 0.32)
    cc = Ph((0, -0.44, 5.3))
    ops.add(Cone(Ph((0, -0.44, 3.6)), Ph((0, -0.44, 6.6)), rc), 0.05)
    ops.add(Cone(Ph((-1.0, -0.44, 5.6)), Ph((1.0, -0.44, 5.6)), rc), 0.05)
    ring = [cc + hsR @ np.array([0.7 * math.cos(a), 0, 0.3 + 0.7 * math.sin(a)]) for a in np.linspace(0, 2 * math.pi, 17)]
    for a, b in zip(ring[:-1], ring[1:]):
        ops.add(Cone(a, b, rc), 0.03)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- skeleton of the pose
    spine = [np.array([0, 4.3, T + 6.7]), np.array([0, 3.7, T + 8.7]), np.array([0, 2.3, T + 10.7]),
             np.array([0, 0.7, T + 11.9]), np.array([0, -0.7, T + 12.5])]
    P0, P1, P2, P3, P4 = spine
    u = _n(P3 - P1)
    xa = np.array([1.0, 0, 0])
    b = _n(np.cross(xa, u))  # belly side (forward and down)
    M = np.stack([xa, b, u], 1)
    uP = _n(P1 - P0)
    MP = np.stack([xa, _n(np.cross(xa, uP)), uP], 1)
    bP = MP[:, 1]

    ops = OpList()
    rib_c = 0.5 * (P2 + P3) + b * 0.45
    ops.add(Displace(Ellipsoid(rib_c, (1.95, 1.45, 2.2), M), skin, 0.07), 0.0)                 # ribcage
    ops.add(Displace(Ellipsoid(P1 + b * 0.1, (1.2, 0.85, 1.5), M), skin, 0.07), 0.6)           # starved waist
    ops.add(Displace(Ellipsoid(P0 + bP * 0.2, (1.65, 1.2, 1.1), MP), skin, 0.07), 0.6)         # pelvis
    for sx in (-1, 1):
        ops.add(Ellipsoid(P0 + xa * sx * 1.42 + uP * 0.65 + bP * 0.45, (0.4, 0.55, 0.36), MP), 0.25)  # iliac crests
        ops.add(Ellipsoid(P0 + xa * sx * 0.8 - bP * 0.85 - uP * 0.3, (0.8, 0.65, 0.85), MP), 0.4)       # buttocks
    for sx in (-1, 1):  # shoulder blades
        ops.add(Ellipsoid(P3 - b * 0.75 + xa * sx * 1.15 - u * 0.5, (0.85, 0.35, 1.05),
                          M @ rot_matrix(0, sx * 12, 0)), 0.35)
    f.apply_ops(ops.ops)

    # ribs, sternum, collarbones, spine knobs
    ops = OpList()
    rr = config.fdm_pick(0.28, 0.45)
    for i, z in enumerate((1.25, 0.72, 0.18, -0.38, -0.95)):
        s = math.sqrt(max(1 - (z / 2.2) ** 2, 0.05))
        for sx in (-1, 1):
            pts = []
            for phi in np.linspace(-55, 62, 9):
                ph = math.radians(phi)
                q = np.array([sx * 1.95 * s * math.cos(ph), 1.45 * s * math.sin(ph), z - 0.45 * (phi + 55) / 117])
                q *= 1.02
                pts.append(rib_c + M @ q)
            _chain(ops, pts, rr, rr * 0.85, k=0.2)
    st0, st1 = rib_c + M @ np.array([0, 1.43, 1.3]), rib_c + M @ np.array([0, 1.35, -0.9])
    ops.add(Cone(st0, st1, config.fdm_pick(0.25, 0.4)), 0.2)
    sh = {}
    for sx in (-1, 1):
        sh[sx] = P3 + xa * sx * 1.95 + b * 0.1 + u * 0.2
        ops.add(Cone(st0 + u * 0.1, sh[sx] + b * 0.2 + u * 0.1, config.fdm_pick(0.26, 0.42), 0.3), 0.18)  # collarbone
        ops.add(Ellipsoid(sh[sx] + u * 0.2, (0.42, 0.45, 0.3), M), 0.25)                                  # acromion
    back = catmull([P0 - bP * 1.0, P1 - b * 0.92, P2 - b * 1.0 + u * 0.2, P3 - b * 0.88, P4 - b * 0.55], 5)
    _chain(ops, back, config.fdm_pick(0.24, 0.5), config.fdm_pick(0.24, 0.5), k=0.25)
    for i in range(1, len(back) - 1, 2):
        dv = _n(back[i + 1] - back[i - 1])
        ops.add(Ellipsoid(back[i] - b * 0.06, (config.fdm_pick(0.3, 0.46), config.fdm_pick(0.3, 0.46), 0.26),
                          _frame(dv, b)), 0.1)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- legs: stalking crouch
    ops = OpList()
    legs = {1: dict(knee=(2.5, -1.0, T + 7.4), ankle=(2.3, 1.9, T + 1.6), ball=(2.45, 0.0, T + 0.45), fwd=(0.08, -1.0)),
            -1: dict(knee=(-2.4, -0.6, T + 3.7), ankle=(-2.2, 5.6, T + 2.6), ball=(-2.3, 4.5, T + 0.5), fwd=(-0.12, -1.0))}
    rmin_leg = config.fdm_pick(0.3, 0.56)
    for sx, L in legs.items():
        hip = P0 + xa * sx * 1.2 + bP * 0.2 - uP * 0.15
        knee, ankle, ball = (np.array(L[k], float) for k in ("knee", "ankle", "ball"))
        out = _bend_out(hip, knee, ankle)          # outside of the knee bend: the front of thigh and shin
        th = _n(knee - hip)
        sh_d = _n(ankle - knee)
        # thigh: a stringy quadriceps belly high on the front, wasting to the knee
        ops.add(Displace(_Seg(hip, knee, out, [(0.0, 0.82, 0.85, -0.05), (0.28, 0.72, 0.76, 0.06),
                                                (0.62, 0.55, 0.56, 0.04), (0.9, 0.47, 0.44, 0.0),
                                                (1.0, 0.55, 0.45, -0.04)], rmin=rmin_leg), skin, 0.06), 0.35)
        ops.add(Ellipsoid(hip + (knee - hip) * 0.78 + _perp(out, th) * 0.32 + _perp(np.cross(th, out) * sx, th) * -0.12,
                          (0.3, 0.22, 0.5), _frame(th, out)), 0.18)                                  # vastus medialis teardrop
        # knee: kneecap on the outside of the bend, tibial tuberosity below it, femoral condyle sides
        ops.add(Ellipsoid(knee + out * 0.38, (0.34, 0.2, 0.4), _frame(_n(th - sh_d), out)), 0.12)
        ops.add(Ellipsoid(knee + sh_d * 0.55 + _perp(out, sh_d) * 0.42, (_rf(0.22), _rf(0.16), 0.3), _frame(sh_d, out)), 0.1)
        sdk = _n(np.cross(th, sh_d))
        for sgn in (-1, 1):
            ops.add(Ellipsoid(knee - th * 0.15 + sdk * sgn * 0.36, (0.2, 0.32, 0.36), _frame(th, sdk)), 0.15)
        # shin: calf belly behind, wasting to a thin ankle
        ops.add(Displace(_Seg(knee, ankle, out, [(0.0, 0.52, 0.5, 0.0), (0.15, 0.5, 0.52, -0.08),
                                                 (0.36, 0.46, 0.6, -0.2), (0.62, 0.36, 0.4, -0.08),
                                                 (0.88, 0.3, 0.3, 0.0), (1.0, 0.34, 0.31, 0.0)], rmin=rmin_leg), skin, 0.05), 0.25)
        fo = _perp(out, sh_d)
        ops.add(Cone(knee + sh_d * 0.8 + fo * 0.38, knee + sh_d * 5.0 + fo * 0.22,
                     config.fdm_pick(0.15, 0.42), config.fdm_pick(0.12, 0.4)), 0.1)               # tibial crest
        ops.add(Cone(knee + sh_d * 3.3 - fo * 0.42, ankle - fo * 0.42 - sh_d * 0.1,
                     config.fdm_pick(0.17, 0.42), config.fdm_pick(0.15, 0.42)), 0.12)             # Achilles tendon
        _foot(ops, ankle, ball, (L["fwd"][0], L["fwd"][1], 0), T, -sx)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- arms
    ops = OpList()
    # left: reaching down outside the knee, hand planted with the talons dug into the soil
    eL, wL = np.array([5.7, 1.4, T + 7.6]), np.array([4.9, -2.2, T + 2.3])
    # right: cocked high, upper arm out and back, forearm up and forward
    eR, wR = np.array([-5.2, 2.0, T + 15.0]), np.array([-3.9, -2.3, T + 18.4])
    for sx, e, w in ((1, eL, wL), (-1, eR, wR)):
        s0 = sh[sx]
        ad = _n(e - s0)
        fd = _n(w - e)
        out = _bend_out(s0, e, w)                 # point of the elbow
        # upper arm: deltoid high, wasted biceps in front, triceps behind, wide at the epicondyles
        ops.add(Displace(_Seg(s0, e, -out, [(0.0, 0.58, 0.58, 0.0), (0.2, 0.5, 0.5, 0.0), (0.48, 0.38, 0.42, 0.04),
                                            (0.82, 0.31, 0.33, 0.0), (1.0, 0.42, 0.32, -0.04)]), skin, 0.05), 0.25)
        lat = _perp(s0 - 0.5 * (P3 + P2) + u * 0.6, ad)
        ops.add(Ellipsoid(s0 + ad * 0.55 + lat * 0.22, (0.5, 0.42, 0.95), _frame(ad, lat)), 0.3)  # deltoid
        # forearm: brachioradialis / flexor belly near the elbow tapering to a flat wrist
        ops.add(Displace(_Seg(e, w, -out, [(0.0, 0.42, 0.38, 0.0), (0.2, 0.5, 0.42, 0.06), (0.5, 0.36, 0.32, 0.02),
                                           (0.85, 0.29, 0.26, 0.0), (1.0, 0.33, 0.27, 0.0)]), skin, 0.05), 0.2)
        oc = _perp(out, fd)
        ops.add(Ellipsoid(e + oc * 0.3 - fd * 0.05, (_rf(0.22), 0.2, 0.36), _frame(_n(fd - ad), oc)), 0.1)  # olecranon
        ops.add(Cone(e + oc * 0.3 + fd * 0.4, w + oc * 0.22 - fd * 0.25, config.fdm_pick(0.13, 0.42),
                     config.fdm_pick(0.12, 0.4)), 0.12)                                         # ulna ridge
        ops.add(Ellipsoid(w + oc * 0.2, (0.18, 0.15, 0.18), _frame(fd, oc)), 0.08)               # ulna head at the wrist
        if not config.FDM:
            sdf_ = _n(np.cross(fd, oc))
            for t_off in (-0.12, 0.12):                                                         # flexor tendons
                ops.add(Cone(e + fd * 3.0 * (np.linalg.norm(w - e) / 6.0) - oc * 0.26 + sdf_ * t_off,
                             w - oc * 0.24 + sdf_ * t_off * 0.8, 0.09, 0.09), 0.1)
    f.apply_ops(ops.ops)
    ops = OpList()
    _hand(ops, wL, np.array([0.1, -1.0, -0.38]), np.array([0, 0.25, -1.0]), s=1.05, spread=14.0, curl=24.0, talon=1.05)
    _hand(ops, wR, np.array([-0.1, -0.7, 0.72]), np.array([0.15, -1.0, -0.45]), s=1.05, spread=16.0, curl=30.0,
          talon=1.05, thumb_curl=22.0)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- neck and head
    hc = np.array([0.0, -3.0, T + 13.6])
    hf = _n(np.array([0, -1.0, 0.32]))
    hu = _perp(np.array([0.05, 0, 1.0]), hf)
    ops = OpList()
    nb = P4 - b * 0.2
    ntop = hc + hu * -0.9 - hf * 0.6
    ops.add(Displace(_Seg(nb, ntop, -b, [(0.0, 0.85, 0.75, 0.0), (0.5, 0.6, 0.58, 0.0), (1.0, 0.65, 0.62, 0.0)]),
                     skin, 0.05), 0.4)                                                           # neck
    for sx in (-1, 1):  # sternocleidomastoid cords from behind the ear to the collarbone head
        ops.add(Cone(ntop + xa * sx * 0.48 - hf * 0.05, st0 + xa * sx * 0.32 + u * 0.15,
                     config.fdm_pick(0.22, 0.5), config.fdm_pick(0.2, 0.48)), 0.3)
    ops.add(Cone(hc - hu * 1.9 + hf * 0.05, st0 - u * 0.1 - b * 0.1, 0.5, 0.42), 0.3)  # throat and windpipe
    f.apply_ops(ops.ops)
    hadd, hcut, hdet = _head(hc, hf, hu, skin)
    f.apply_ops(hadd.ops)
    f.apply_ops([("sub", p, k) for _o, p, k in hcut.ops])
    f.apply_ops(hdet.ops)

    # --------------------------------------------------------------- loincloth: rope belt, front and rear rags
    ops = OpList()
    belt = []
    for a in np.linspace(0, 2 * math.pi, 25):
        q = np.array([1.74 * math.cos(a), 1.28 * math.sin(a), 0.3 + 0.12 * math.sin(a)])
        belt.append(P0 + bP * 0.2 + MP @ q)
    br = config.fdm_pick(0.28, 0.42)
    _chain(ops, belt, br, br, k=0.08)
    for a, b2 in zip(belt[::2][:-1], belt[::2][1:]):  # twist bumps
        ops.add(Sphere(0.5 * (a + b2) + _n(0.5 * (a + b2) - P0) * 0.15, br * 0.9), 0.05)
    knot = belt[4] + _n(belt[4] - P0) * 0.25
    ops.add(Ellipsoid(knot, (0.42, 0.36, 0.34), _frame(_n(belt[5] - belt[3]), _n(knot - P0))), 0.1)
    tail = catmull([knot, knot + np.array([0.35, -0.3, -0.7]), knot + np.array([0.3, -0.25, -1.5])], 4)
    _chain(ops, tail, config.fdm_pick(br, 0.5), config.fdm_pick(br * 0.9, 0.5), k=0.06)
    ct = config.fdm_pick(0.8, 1.25)
    amp = config.fdm_pick(0.19, 0.16)
    jag = config.fdm_pick(0.4, 0.15)
    ftop = P0 + bP * 1.25 + uP * 0.15
    ops.add(Displace(_flap(ftop, xa, -np.array([0, 1.0, 0]), ftop[2] - (T + 3.3), 0.8, 0.95, ct, amp * 0.9, 1.6, seed + 7,
                           cup=0.12, lean=0.06, jag=jag), lambda X, Y, Z: 0.03 * n1(X, Y, Z), 0.03), 0.3)
    rtop = P0 - bP * 1.05 + uP * 0.1
    ops.add(Displace(_flap(rtop, xa, np.array([0, 1.0, 0]), rtop[2] - (T + 2.6), 1.15, 1.35, ct, amp, 2.4,
                           seed + 8, cup=0.12, lean=0.12, jag=jag), lambda X, Y, Z: 0.03 * n1(X, Y, Z), 0.03), 0.3)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- base dressing in front: femur, skull, pebbles
    ops = OpList()
    ops.ops += bone_ops((-5.2, -6.6, T + 0.35), (0.2, -8.6, T + 0.4), r=0.5, knob=0.85)
    cut = OpList()
    for t in (0.35, 0.55):  # gnaw marks
        q = np.array([-5.2, -6.6, T + 0.35]) + t * np.array([5.4, -2.0, 0.05])
        cut.add(Cone(q + np.array([0, 0, 0.6]), q + np.array([0.2, 0.5, 0.6]), 0.2), 0.05)
    ops.ops += skull_ops(np.array([6.9, -5.4, T + 1.05]), yaw=-40.0, pitch=12.0, roll=-10.0, scale=config.fdm_pick(0.66, 0.8))
    for c, r in (((-8.8, -2.6), 0.7), ((-7.6, -4.0), 0.45), ((8.9, 1.2), 0.6), ((2.4, -9.6), 0.5),
                 ((-2.8, -4.4), 0.42), ((9.0, -2.4), 0.4)):
        ops.add(Displace(Ellipsoid((c[0], c[1], T + 0.12), (r * 1.2, r, r * 0.7), rot_matrix(0, 0, rng.uniform(0, 180))),
                         lambda X, Y, Z: 0.05 * n2(X, Y, Z), 0.05), 0.15)
    ops.add(Displace(Ellipsoid((4.9, -4.4, T + 0.05), (1.6, 1.2, 0.35)), soil, 0.1), 0.4)  # soil scraped up by the claws
    f.apply_ops(ops.ops)
    f.apply_ops([("sub", p, k) for _o, p, k in cut.ops])

    Z = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Z, f.d.shape)).astype(np.float32)
    X, Y, _ = f.grid()
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    fig = f.to_manifold()

    global FIG_TOP
    base, _ = textured_base(D, "earth", seed=seed)
    out = base + fig
    FIG_TOP = out.bounding_box()[5] - H
    return out


FIG_TOP = None


def measure_height(m):
    return FIG_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ghoul.py",
#  "items": [
#   {"id": "detail:ghoul", "name": "Ghoul", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "preview": "dnd-minis/previews/detail/ghoul.jpg", "hp": 22, "armor_class": 12, "challenge": 1.0, "stat_block": "Ghoul (SRD 5.1)", "engraved": "HP 22",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["piercing", "slashing"],
#     "environment": ["abyss", "arctic", "caves", "desert", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "sewer", "shadowfell", "swamp", "temple", "tomb", "underdark", "urban"],
#     "features": ["bald", "claws", "hunched", "loincloth", "open mouth", "pointed ears", "rot"],
#     "gear": ["femur", "headstone", "rope", "skull"],
#     "immunity": ["poison"],
#     "pose": ["crouching"],
#     "race": ["ghoul"],
#     "role": ["monster"]}}
#  ]}
# ///
