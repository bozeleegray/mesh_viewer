"""Quasit, Tiny, 25 mm base: a wingless, warty little demon crouched low beside a human skull, one
clawed hand resting on the cranium as if it had claimed it, the other braced on the ground; head
cocked and raised, tongue lolling out of a wide toad grin.

Built to survive printing and handling: every part is braced or lies on the base. Both feet are
planted flat, both hands rest on something (skull, ground), the tail lies on the ground for its whole
length, and horns, ears, tongue and the dorsal ridge are short and thick and hug the body. Structural
limb sections are at least 1.1 mm across (thigh 2.2 mm, shin 1.3 mm, forearm 1.0-1.2 mm at the wrist).

Body (on the Imp's realism kit, `imp.py`: swept elliptical limb sections `_Limb`, knuckled hooked-claw
hands `_hand` and digitigrade feet `_foot`): a frog squat with the knees splayed wide,
thick sturdy legs on broad flat feet; a hunched, round-backed trunk over a small pot belly, a narrow rib
cage, collarbones and shoulder blades; thick arms, the left hand planted on the ground over the dropped
dagger, claws splayed. A ridge of blunt knobs runs from the crown of the head down the neck and spine. The skin is
lumpy (coarse noise) and covered in warts of mixed sizes, thickest on the back, shoulders and the backs
of the limbs.

Head: wide and flat-topped like a toad's, set low on the shoulders: two bulging eyes on raised orbits
at the top corners with slit pupils, a heavy lid ridge over each, a short pug snout with two nostril
pits, an ear-to-ear grin with a row of needle teeth in each jaw (inside the mouth), a thick tongue
lolling out of the left corner of the mouth and lying against the chin, two short, thick ridged horns
swept back over the cranium, stubby pointed ears swept back against the head, wart clusters on the
cheeks.

Tail: a thick tail dropping straight to the ground and lying on it round the figure's left side and
forward, ending in a flat barb with two backswept spurs, all resting on the base.

Base (rocky): a large human skull lying at the front right (from the Skeleton kit, `undead.skull_ops`),
a dropped dagger, a scatter of coins and pebbles.

Engraved HP 7 (SRD 5.1 Quasit).

Conventions: millimetres, Z up, the quasit faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Noise3, OpList, Sphere, rot_matrix
from detailed.bugbear import first_hit
from detailed.imp import _Cyl, _Limb, _bend_out, _frame, _hand, _n, _perp, _rtube, _tipr, rot_axis
from detailed.kobold import catmull
from detailed.undead import Tube
from detailed.undead import skull_ops as anat_skull_ops

META = {"name": "Quasit", "diam": 25.0, "size": "S", "height": 15.0, "color": (104, 138, 86)}
TAGS = {"category": "monster", "race": "quasit", "creature_type": "fiend", "role": "monster",
        "weapons": [], "gear": ["skull", "dagger", "coins"], "armor": "none",
        "features": ["warts", "horns", "pointed ears", "claws", "tongue", "fangs", "tail", "barbed tail",
                     "dorsal ridge"],
        "pose": "crouching, hands braced"}
FIG_TOP = None


# ------------------------------------------------------------------ head
def _head_ops(hc, hf, hu):
    """Toad-like demon head at hc looking along hf. Returns (body, cut, late) op lists: `body` is the
    skull mass, `cut` the mouth, nostrils and sockets, `late` eyes, horns, ears, teeth and tongue."""
    hs = _n(np.cross(hf, hu))
    hs = hs if hs[0] > 0 else -hs
    P = lambda q: hc + q[0] * hs + q[1] * hf + q[2] * hu  # noqa: E731
    M = np.stack([hs, hf, hu], 1)
    E = lambda q, r, rr=None: Ellipsoid(P(q), r, M if rr is None else M @ rr)  # noqa: E731
    body, cut, late = OpList(), OpList(), OpList()
    body.add(E((0, -0.1, 0.1), (1.85, 1.6, 1.25)), 0.0)                          # broad flat cranium
    body.add(E((0, 0.85, -0.35), (1.55, 0.95, 0.85)), 0.5)                       # wide muzzle and jowls
    body.add(E((0, 0.55, -0.95), (1.35, 0.95, 0.55)), 0.45)                      # lower jaw
    body.add(E((0, 1.45, 0.0), (0.55, 0.42, 0.38)), 0.3)                         # pug snout
    for sx in (-1, 1):
        body.add(E((sx * 0.85, 0.55, 0.85), (0.62, 0.62, 0.55)), 0.35)           # raised orbits
        body.add(Cone(P((sx * 0.3, 1.05, 1.1)), P((sx * 1.3, 0.75, 1.05)),
                      config.fdm_pick(0.26, 0.4), 0.22), 0.2)                     # lid ridge
        body.add(E((sx * 1.45, 0.6, -0.5), (0.45, 0.5, 0.45)), 0.3)              # jowl pouches
    # eye sockets and bulging eyes
    eyes = []
    for sx in (-1, 1):
        cut.add(Ellipsoid(P((sx * 0.85, 0.95, 0.78)), (0.45, 0.32, 0.34), M), 0.08)
        late.add(Sphere(P((sx * 0.85, 0.82, 0.78)), 0.42), 0.05)
        eyes.append(P((sx * 0.85, 0.82, 0.78)) + _n(hf * 0.9 + hs * sx * 0.25) * 0.41)
    # nostril pits on the snout
    for sx in (-1, 1):
        cut.add(Sphere(P((sx * 0.2, 1.85, 0.08)), config.fdm_pick(0.11, 0.16)), 0.03)
    # ear-to-ear grin, a little open, curving up at the corners
    xs = np.linspace(-1.45, 1.45, 15)
    grin = [P((x, 1.25 - 0.55 * (x / 1.45) ** 2, -0.55 + 0.32 * (x / 1.45) ** 2)) for x in xs]
    gr = [config.fdm_pick(0.12 + 0.07 * (1 - abs(x / 1.45)), 0.22) for x in xs]
    cut.add(Tube(grin, gr), 0.03)
    # needle teeth, upper row pointing down, lower row up (resin); four fangs in FDM
    if not config.FDM:
        for i, x in enumerate(np.linspace(-0.8, 0.8, 5)):
            y = 1.25 - 0.55 * (x / 1.45) ** 2 - 0.02
            z = -0.55 + 0.32 * (x / 1.45) ** 2
            if i % 2 == 0:
                late.add(Cone(P((x, y, z + 0.2)), P((x, y + 0.02, z - 0.08)), 0.15, _tipr(0.08)), 0.03)
            else:
                late.add(Cone(P((x, y - 0.02, z - 0.2)), P((x, y, z + 0.06)), 0.15, _tipr(0.08)), 0.03)
    else:
        for sx in (-1, 1):
            late.add(Cone(P((sx * 0.55, 1.15, -0.3)), P((sx * 0.55, 1.2, -0.72)), 0.38, 0.32), 0.04)
    # forked tongue lolling out of the left corner of the mouth and curling down
    rt = config.fdm_pick(0.42, 0.5)
    tq = [P((0.5, 1.0, -0.6)), P((0.75, 1.42, -0.78)), P((0.85, 1.42, -1.1)), P((0.8, 1.2, -1.35))]
    late.add(Tube(catmull(tq, 4), [rt * 1.1] * 4 + [rt] * 5 + [rt * 0.95] * 4), 0.15)
    if not config.FDM:  # forked tip: a shallow notch
        cut.add(Cone(P((0.8, 1.6, -1.35)), P((0.8, 1.25, -1.45)), 0.08), 0.02)
    # short ridged horns curving up and back above the eyes
    for sx in (-1, 1):
        p0, p1, p2 = P((sx * 0.9, 0.2, 1.0)), P((sx * 1.1, -0.45, 1.75)), P((sx * 1.15, -1.25, 1.9))
        ctrl = [(1 - u) ** 2 * p0 + 2 * (1 - u) * u * p1 + u * u * p2 for u in np.linspace(0, 1, 5)]
        rb, tr = config.fdm_pick(0.6, 0.7), config.fdm_pick(0.22, 0.4)
        nr, amp = config.fdm_pick(7, 4), config.fdm_pick(0.08, 0.06)

        def hr(u, rb=rb, tr=tr, nr=nr, amp=amp):
            base = tr + (rb - tr) * (1 - u ** 2.0) ** 0.7
            return base * (1 + amp * (0.5 + 0.5 * math.cos(2 * math.pi * nr * u)) * max(0.0, 1 - u / 0.8))
        tb, _, _ = _rtube(ctrl, hr, n_per=18)
        late.add(tb, 0.12)
    # small pointed ears swept out sideways, hollowed on the front
    ear_cut = []
    for sx in (-1, 1):
        b0 = P((sx * 1.6, -0.25, 0.25))
        tip = P((sx * 2.25, -1.25, 0.55))
        e = _n(tip - b0)
        opening = _perp(hf, e)
        t = config.fdm_pick(0.85, 1.1)
        side = _n(np.cross(opening, e))
        mid = b0 + e * 0.55
        late.add(Box((b0 + mid) * 0.5, (0.55, t * 0.5, 0.5), 0.2 * t, np.stack([e, opening, side], 1)), 0.2)
        late.add(Tube([mid - e * 0.1, mid + e * 0.4, tip], [0.6, 0.48, config.fdm_pick(0.26, 0.4)]), 0.2)
        if not config.FDM:
            ear_cut.append(("sub", Ellipsoid(b0 + e * 0.55 + opening * 0.38, (0.5, 0.16, 0.22), np.stack([e, opening, side], 1)), 0.05))
    return body, cut, late, ear_cut, eyes, hs


# ------------------------------------------------------------------ barbed tail tip
def _barb_ops(p, d, up, T):
    """Flat barb lying on the ground (z = T): a tapering spike with two backswept side spurs, every part
    resting on the base so nothing sticks up to snap off."""
    d = _n(np.array([d[0], d[1], 0.0]))
    sd = _n(np.cross(d, (0, 0, 1.0)))
    z = np.array([0, 0, 1.0])
    p = np.array([p[0], p[1], T + 0.45])
    ops = OpList()
    r0 = 0.62
    tipr = config.fdm_pick(0.28, 0.42)
    pts = [p, p + d * 0.7, p + d * 1.3 - z * 0.08, p + d * 1.7 - z * 0.15]
    ops.add(Tube(pts, [r0, r0 * 0.85, r0 * 0.62, tipr]), 0.1)
    ops.add(Ellipsoid(p + d * 0.15, (0.62, 0.7, 0.5), _frame(d, up)), 0.12)
    for sg in (-1, 1):
        a = p + d * 0.35 + sd * sg * 0.3
        ops.add(Cone(a, a - d * 0.5 + sd * sg * 0.5 - z * 0.12, 0.42, tipr), 0.1)
    return ops.ops


def _sturdy_foot(ops, hock, ball, fwd, T):
    """Broad, flat clawed foot planted on the ground: a short thick metatarsus from a low hock, a sole pad
    lying on the base and three stubby toes ending in short claws that also lie on the base."""
    f = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.array([-f[1], f[0], 0.0])
    z = np.array([0, 0, 1.0])
    top = _perp(-f + z * 0.4, _n(ball - hock))
    ops.add(_Limb(hock, ball, top, [(0.0, 0.62, 0.6, 0.0), (0.5, 0.56, 0.52, 0.0), (1.0, 0.62, 0.48, 0.0)]), 0.25)
    ops.add(Ellipsoid(np.array([ball[0], ball[1], T + 0.32]) + f * 0.1, (0.85, 1.05, 0.42), np.stack([sd, f, z], 1)), 0.25)
    for a in (-1, 0, 1):
        d = _n(rot_axis(f, z, a * 26.0))
        st = np.array([ball[0], ball[1], T + 0.38]) + d * 0.6 + sd * a * 0.1
        L = 0.95 - 0.12 * abs(a)
        en = st + d * L - z * 0.05
        ops.add(Cone(st, en, 0.42, 0.36), 0.12)                                    # toe
        ops.add(Sphere(st + d * L * 0.5 + z * 0.05, 0.4), 0.1)                       # knuckle
        ops.add(Cone(en, en + d * 0.55 - z * 0.12, 0.34, config.fdm_pick(0.2, 0.4)), 0.06)   # claw


# ------------------------------------------------------------------ build
def build(seed=1717):
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.08)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 18.0), h)
    n1 = Noise3(0.22, seed + 1)
    n2 = Noise3(1.6, seed + 2)
    n4 = Noise3(0.7, seed + 4)
    T = H  # ground

    def skin(X, Y, Z):  # lumpy, leathery skin
        return 0.03 * n1(X, Y, Z) + 0.045 * n4(X, Y, Z)

    up = np.array([0, 0, 1.0])
    # --------------------------------------------------------------- torso: hunched, round-backed
    pelvis = np.array([0.0, 1.4, T + 4.0])
    belly = np.array([0.0, 0.3, T + 4.9])
    chest = np.array([0.0, -0.9, T + 6.5])
    neck = np.array([0.0, -2.0, T + 7.6])
    hc = np.array([0.15, -2.9, T + 8.7])
    Mc = rot_matrix(-42, 0, 0)
    ops = OpList()
    ops.add(Displace(Ellipsoid(pelvis, (1.3, 1.15, 1.05), rot_matrix(-30, 0, 0)), skin, 0.06), 0.0)
    ops.add(Displace(Ellipsoid(belly + np.array([0, -0.25, -0.2]), (1.3, 1.25, 1.2)), skin, 0.06), 0.65)
    ops.add(Displace(Ellipsoid(chest, (1.5, 1.15, 1.55), Mc), skin, 0.06), 0.6)
    for sx in (-1, 1):
        ops.add(Ellipsoid(chest + np.array([sx * 0.65, -0.85, 0.2]), (0.6, 0.32, 0.48), Mc @ rot_matrix(0, sx * 10, 0)), 0.3)
        ops.add(Ellipsoid(chest + np.array([sx * 1.35, -0.1, 0.75]), (0.55, 0.58, 0.52)), 0.35)       # deltoids
        ops.add(Ellipsoid(chest + np.array([sx * 0.75, 0.75, 0.75]), (0.72, 0.38, 0.88), Mc @ rot_matrix(0, sx * 12, 0)), 0.35)
    ops.add(Cone(chest + np.array([0, -0.35, 0.9]), neck, 0.85, 0.7), 0.45)
    ops.add(Cone(neck, hc + np.array([0, 0.6, -0.7]), 0.75, 0.8), 0.35)
    f.apply_ops(ops.ops)
    if not config.FDM:  # rib arcs and a belly groove
        ops = OpList()
        for zz in (0.15, -0.35):
            for sx in (-1, 1):
                q = [np.array([sx * 1.5 * math.cos(math.radians(ph)), -1.15 * math.sin(math.radians(ph)), zz - 0.4 * (ph + 20) / 70])
                     for ph in np.linspace(-20, 50, 5)]
                q = [p * 0.97 / math.sqrt((p[0] / 1.5) ** 2 + (p[1] / 1.15) ** 2 + (p[2] / 1.55) ** 2) for p in q]
                ops.add(Tube([chest + Mc @ p for p in q], [0.1, 0.15, 0.15, 0.13, 0.09]), 0.12)
        f.apply_ops(ops.ops)
        g = [belly + np.array([0, -1.45, 0.5]), belly + np.array([0, -1.52, -0.1]), belly + np.array([0, -1.3, -0.7])]
        f.apply_ops([("sub", Tube(g, [0.06, 0.08, 0.05]), 0.08)])

    # --------------------------------------------------------------- legs: frog squat, knees splayed wide
    ops = OpList()
    for sx in (-1, 1):
        hip = pelvis + np.array([sx * 0.95, -0.25, -0.2])
        knee = np.array([sx * 3.0, -1.1, T + 4.3])
        hock = np.array([sx * 2.55, 0.9, T + 1.0])
        ball = np.array([sx * 2.8, -0.5, T + 0.5])
        ok = _bend_out(hip, knee, hock)
        oh = _bend_out(knee, hock, ball)
        th, sh_d = _n(knee - hip), _n(hock - knee)
        ops.add(Displace(_Limb(hip, knee, ok, [(0.0, 1.05, 1.0, -0.05), (0.3, 1.0, 1.0, 0.1), (0.7, 0.85, 0.85, 0.05),
                                               (0.92, 0.72, 0.7, 0.0), (1.0, 0.74, 0.72, -0.03)]), skin, 0.05), 0.4)
        ops.add(Ellipsoid(knee + ok * 0.3 - th * 0.08, (0.3, 0.2, 0.34), _frame(_n(th - sh_d), ok)), 0.12)
        fs = _perp(ok, sh_d)
        ops.add(Displace(_Limb(knee, hock, fs, [(0.0, 0.72, 0.7, 0.0), (0.2, 0.7, 0.85, -0.15), (0.5, 0.62, 0.7, -0.08),
                                                (0.85, 0.62, 0.62, 0.0), (1.0, 0.64, 0.62, 0.0)]), skin, 0.04), 0.25)
        heel = hock + oh * 0.3
        ops.add(Ellipsoid(heel, (0.5, 0.5, 0.55), _frame(oh, sh_d)), 0.2)
        _sturdy_foot(ops, hock, ball, (sx * 0.3, -1.0, 0), T)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- skull at the front right (base dressing)
    sk_c = np.array([-3.9, -4.9, T + 2.15])
    sk, _ = anat_skull_ops(sk_c, rot_matrix(4, 0, 28), s=0.98, jaw_open=0.0, teeth=False)
    sk_ops = [(op, p, k) for op, p, k in sk]
    f.apply_ops(sk_ops)
    sk_top = f.surface_point(sk_c + np.array([0, 0, 0.5]), (0.05, 0.25, 1.0))
    if sk_top is None:
        sk_top = sk_c + np.array([0, 0.5, 2.5])

    # --------------------------------------------------------------- arms
    ops = OpList()
    sR = chest + np.array([-1.4, -0.1, 0.7])
    sL = chest + np.array([1.4, -0.1, 0.7])
    wR = sk_top + np.array([0.35, 0.35, 0.55])
    wL = np.array([4.3, -4.0, T + 0.85])
    arms = ((-1, sR, np.array([-3.2, -0.4, T + 5.0]), wR),
            (1, sL, np.array([4.1, -0.9, T + 4.6]), wL))
    for sx, s0, e, w in arms:
        out = _bend_out(s0, e, w)
        fd = _n(w - e)
        ops.add(Displace(_Limb(s0, e, -out, [(0.0, 0.75, 0.75, 0.0), (0.25, 0.7, 0.72, 0.03), (0.55, 0.62, 0.66, 0.06),
                                             (0.88, 0.58, 0.56, 0.0), (1.0, 0.62, 0.58, -0.03)]), skin, 0.04), 0.25)
        ops.add(Displace(_Limb(e, w, -out, [(0.0, 0.62, 0.58, 0.0), (0.22, 0.66, 0.62, 0.06), (0.55, 0.58, 0.54, 0.02),
                                            (0.88, 0.52, 0.5, 0.0), (1.0, 0.54, 0.5, 0.0)]), skin, 0.04), 0.2)
        oc = _perp(out, fd)
        ops.add(Ellipsoid(e + oc * 0.24, (0.45, 0.42, 0.5), _frame(_n(fd + _n(s0 - e)), oc)), 0.15)   # olecranon
    # right hand draped over the skull's crown, claws hooked down its side
    _hand(ops, wR, np.array([0.35, -0.75, -0.55]), np.array([0.1, 0.2, -1.0]), s=1.05, spread=18.0, curl=30.0)
    # left hand planted flat on the ground, fingers splayed forward, claws on the base
    _hand(ops, wL, np.array([0.25, -1.0, -0.12]), np.array([0, 0, -1.0]), s=1.3, spread=22.0, curl=8.0)
    ops.add(Ellipsoid(wL + np.array([0.15, -0.6, -0.3]), (0.85, 0.95, 0.38)), 0.25)        # palm pad on the ground
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- head: cocked to its left, grinning
    hf = _n(np.array([0.12, -1.0, 0.18]))
    hu0 = np.array([0.28, 0.2, 1.0])
    hu = _n(hu0 - hf * (hu0 @ hf))
    hbody, hcut, hlate, ear_cut, eyes, hs = _head_ops(hc, hf, hu)
    f.apply_ops([(op, Displace(p, skin, 0.05), k) for op, p, k in hbody.ops])
    f.apply_ops([("sub", p, k) for _op, p, k in hcut.ops])
    f.apply_ops(hlate.ops)
    f.apply_ops(ear_cut)
    if not config.FDM:
        f.apply_ops([("sub", Cone(e - hu * 0.2, e + hu * 0.2, 0.06), 0.02) for e in eyes])        # slit pupils

    # --------------------------------------------------------------- whip tail curling round the left side
    root = pelvis + np.array([0, 1.0, -0.45])
    tail_pts = [root, np.array([0.3, 3.2, T + 1.3]), np.array([1.6, 5.0, T + 0.62]), np.array([4.2, 5.5, T + 0.58]),
                np.array([6.6, 3.8, T + 0.55]), np.array([7.4, 0.8, T + 0.52]), np.array([7.0, -2.0, T + 0.5]),
                np.array([6.2, -3.6, T + 0.48])]
    r_tip = config.fdm_pick(0.4, 0.52)  # thick muscular root, tapering steadily to a slim whip before the barb
    tl, Q, _ = _rtube(tail_pts, lambda u: r_tip + (1.12 - r_tip) * (1 - u) ** 1.7, n_per=8)
    f.apply_ops([("add", Displace(tl, lambda X, Y, Z: 0.6 * skin(X, Y, Z), 0.03), 0.1)])
    dend = _n(Q[-1] - Q[-3])
    f.apply_ops(_barb_ops(Q[-1] - dend * 0.1, dend, up, T))

    # --------------------------------------------------------------- dorsal ridge of blunt knobs: crown, neck, spine
    back = catmull([hc + hu * 1.1 - hf * 0.3, hc + hu * 0.6 - hf * 1.5, neck + np.array([0, 0.75, 0.55]),
                    chest + np.array([0, 1.05, 0.65]), belly + np.array([0, 1.25, 0.35]), pelvis + np.array([0, 1.05, 0.25])], 4)
    ops = OpList()
    for i, p in enumerate(back[1:-1]):
        u = i / max(len(back) - 3, 1)
        q = first_hit(f, p - np.array([0, 0.6, 0.4]) + hf * 0.0, _n(np.array([0, 0.55, 0.85])), t_max=3.0)
        if q is None:
            continue
        nrm = _n(np.array([0, 0.55, 0.85]))
        r = 0.48 - 0.12 * u
        tipd = _n(nrm + np.array([0, 0.9, 0.1]))
        ops.add(Ellipsoid(q + tipd * r * 0.3, (r * 0.75, r * 1.3, r), _frame(tipd, (1.0, 0, 0))), 0.15)
    f.apply_ops(ops.ops)

    # --------------------------------------------------------------- warts: random rays from the body cores
    cores = [(pelvis, 1.0), (belly, 1.0), (chest, 1.2), (neck, 0.5), (hc, 1.2)]
    for sx in (-1, 1):
        cores += [(np.array([sx * 2.0, -0.6, T + 4.4]), 0.5), (np.array([sx * 2.6, 0.1, T + 3.0]), 0.3)]
    cores += [(np.array([-2.3, -0.5, T + 5.3]), 0.3), (np.array([3.9, -0.6, T + 4.8]), 0.25)]
    # Toad-like skin: many small, low, flattened warts and a few larger ones (sizes skewed small, a
    # log-normal draw), each a dome flattened against the skin, some in tight clusters of two or three.
    wart = []
    r_lo, r_hi = (0.07, 0.24) if not config.FDM else (0.3, 0.42)
    for c, _r in cores:
        for _ in range(26 if config.FDM else 40):
            d = rng.normal(0, 1, 3)
            d[2] = abs(d[2]) * 0.8 + 0.1
            d[1] = d[1] + 0.35          # favour the back
            d = _n(d)
            p = first_hit(f, c, d, t_max=4.0)
            if p is None:
                continue
            if np.linalg.norm(p - (hc + hf * 1.3)) < 1.2:   # keep the face clear
                continue
            if np.linalg.norm(p - hc) < 2.2 and rng.random() < 0.5:   # sparser on the head: horns and brow read clearly
                continue
            r = float(np.clip(rng.lognormal(math.log(0.1), 0.35), r_lo, r_hi)) if not config.FDM else rng.uniform(r_lo, r_hi)
            Mw = _frame(d, np.array([0.0, 0.0, 1.0]) if abs(d[2]) < 0.9 else np.array([1.0, 0.0, 0.0]))
            if config.FDM:  # FDM keeps round domes: flattened ones measure as thin relief at 1.0 mm
                wart.append(("add", Sphere(p - d * r * 0.35, r), 0.04))
                continue
            wart.append(("add", Ellipsoid(p - d * r * 0.25, (r, r * 1.15, r * 0.55), Mw), 0.04))
            if not config.FDM and rng.random() < 0.3:   # a smaller satellite wart beside it
                o = _perp(rng.normal(0, 1, 3), d)
                q = first_hit(f, c, _n(d + o * 0.12), t_max=4.0)
                if q is not None:
                    r2 = max(r_lo, r * 0.6)
                    wart.append(("add", Ellipsoid(q - d * r2 * 0.25, (r2, r2, r2 * 0.55), Mw), 0.03))
    f.apply_ops(wart)

    # --------------------------------------------------------------- base dressing: dagger, coins, pebbles
    ops = OpList()
    dg0 = np.array([3.4, -8.4, T + 0.32])
    dgd = _n(np.array([1.0, 0.45, 0.0]))
    dgs = np.array([-dgd[1], dgd[0], 0.0])
    Mdg = np.stack([dgd, dgs, up], 1)
    bt = config.fdm_pick(0.36, 0.5)
    ops.add(Box(dg0 + dgd * 2.3, (2.0, config.fdm_pick(0.42, 0.6), bt), 0.1, Mdg), 0.04)                           # blade
    ops.add(Cone(dg0 + dgd * 4.2, dg0 + dgd * 4.9, config.fdm_pick(0.42, 0.6), _tipr(0.16)), 0.05)                   # point
    ops.add(Box(dg0 + dgd * 0.12, (0.3, 1.05, 0.34), 0.1, Mdg), 0.04)                         # crossguard
    ops.add(_Cyl(dg0 - dgd * 0.9 + up * 0.05, dgd, 0.32, 0.8, 0.08), 0.04)                    # grip
    ops.add(Sphere(dg0 - dgd * 1.85 + up * 0.08, 0.42), 0.05)                                 # pommel
    if not config.FDM:
        ops.add(Cone(dg0 + dgd * 0.6 + up * bt, dg0 + dgd * 3.6 + up * bt, 0.07), 0.02)       # fuller ridge
    ct = config.fdm_pick(0.3, 0.36)
    for c, a in (((-1.2, -8.8), 0), ((-0.2, -9.6), 1), ((0.9, -8.9), 0), ((-6.8, -0.8), 0), ((-7.6, 0.6), 1),
                 ((7.8, 3.6), 0), ((2.8, 8.4), 0)):
        cc = np.array([c[0], c[1], T + ct + (0.25 if a else 0.0)])
        ax = _n(np.array([0.3, 0.1, 1.0])) if a else up
        ops.add(_Cyl(cc, ax, 0.62, ct, 0.06), 0.03)
    for c, r in (((-7.6, 5.4), 0.7), ((-6.0, 6.8), 0.45), ((8.6, -3.2), 0.55), ((4.6, 7.4), 0.6), ((-2.6, 8.6), 0.5)):
        ops.add(Displace(Ellipsoid((c[0], c[1], T + 0.15), (r * 1.2, r, r * 0.7), rot_matrix(0, 0, rng.uniform(0, 180))),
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


def measure_height(m):
    return FIG_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), FIG_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/quasit.py",
#  "items": [
#   {"id": "detail:quasit", "name": "Quasit", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 15.0, "preview": "dnd-minis/previews/detail/quasit.jpg", "hp": 7, "armor_class": 13, "challenge": 1.0, "stat_block": "Quasit (SRD 5.1)", "engraved": "HP 7",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["piercing"],
#     "environment": ["abyss"],
#     "features": ["barbed tail", "claws", "dorsal ridge", "fangs", "horns", "pointed ears", "tail", "tongue", "warts"],
#     "gear": ["coins", "dagger", "skull"],
#     "immunity": ["poison"],
#     "pose": ["crouching, hands braced"],
#     "race": ["quasit"],
#     "resistance": ["bludgeoning", "cold", "fire", "lightning", "piercing", "slashing"],
#     "role": ["monster"]}}
#  ]}
# ///
