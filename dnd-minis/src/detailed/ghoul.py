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

from detailed.imp import _n, _perp, _rf, rot_axis
from detailed.kobold import catmull
from detailkit import config, rustmodel
from detailkit.sdf import Cone, Displace, Ellipsoid, Func, OpList, rot_matrix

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


INFO = {}


def build():
    return rustmodel.build("ghoul", INFO)  # dnd-models/src/models/ghoul.rs


def measure_height(m):
    return INFO["head_top"]


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/ghoul.py",
#  "items": [
#   {"id": "detail:ghoul", "name": "Ghoul", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 22.0, "hp": 22, "armor_class": 12, "challenge": 1.0, "stat_block": "Ghoul (SRD 5.1)", "engraved": "HP 22",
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
