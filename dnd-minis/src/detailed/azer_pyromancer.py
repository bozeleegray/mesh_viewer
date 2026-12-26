"""Azer Pyromancer (#1045), Medium, 25 mm base: a squat fire-dwarf of living bronze calling a serpent of flame out of a
lava vent. The serpent climbs behind its back, arches over its head and rears above the raised open hand.

- Pose: weight on the straight left leg, right boot up on a basalt column, chest out, face turned up to the serpent.
- Head: the dwarven face (`dwarf.dwarf_face_ops`), a brass brow band, hair of flames streaming back and a long beard of
  flame tongues in two layers whose tips curl off the chest, with flame moustaches.
- Dress: a mantle of overlapping bronze plates, a split robe, a wide buckled belt, a front panel
  with a flame sigil, bracers, metal boots. Bronze bands on the bare upper arms.
- Left hand: a staff with an iron fire basket on top, coals and flames inside.
- Right hand: open, palm up under the serpent's jaws.
- Serpent: a tapering body with belly bands, a crest of flames along the back, a horned head with open jaws.
- Base: six-sided basalt columns of different heights round cooling lava, with the vent the serpent comes from.

FDM: thicker crest, basket bars, trim and flame tips; the finest grooves left out.

No SRD stat block, so the base carries the name only. The sculpt is an original design.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is the left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Sphere
from detailed import bandit_kit as bk
from detailed.canine import _basis, _n
from detailed.dwarf import DWARF, dwarf_face_ops, wide_belt
from detailed.folk import Torus
from detailed.human import Skirt, fist_ops, solve_pose, surface_ring, torso_ops
from detailed.noble_prodigy import hand_ops
from detailed.undead import Tube, spline

META = {"name": "Azer Pyromancer", "diam": 25.0, "size": "M", "height": 23.0, "color": (186, 104, 52)}
TAGS = {"category": "monster", "race": "azer", "creature_type": "elemental", "role": "spellcaster",
        "weapons": ["staff"],
        "gear": ["brazier staff", "plate mantle", "robe", "belt", "bracers", "brow band"],
        "armor": "none",
        "features": ["fire serpent", "flaming beard", "flaming hair", "bronze body", "lava vent", "basalt columns"],
        "pose": "one boot on a basalt column, calling a fire serpent over the raised hand"}
INFO = {}
CROWN = 23.0
STEP = 2.1  # height of the column under the right boot
UP = np.array([0, 0, 1.0])
V = lambda *a: np.array(a, float)  # noqa: E731
VENT = V(-4.9, 6.2)


def pose(H):
    za = H + 1.3
    p = dict(DWARF, pelvis=(0.3, 0.6, 0.0), pelvis_rot=(-3, 2, -8), chest_rot=(-6, -3, -4), head_rot=(-7, 2, -12),
             ankle={1: (3.2, 1.3, za), -1: (-3.0, -3.0, za + STEP)},
             toe={1: (0.55, -0.85, 0), -1: (-0.3, -1.0, 0)},
             knee_pole={1: (0.45, -1.0, 0), -1: (-0.5, -1.0, 0.1)},
             hand={1: (7.6, -4.0, H + 13.6), -1: (-8.0, -4.4, H + 20.6)},
             elbow_pole={1: (0.8, 0.5, -0.7), -1: (-0.8, 0.5, -0.7)})
    J0 = solve_pose(p)
    p["pelvis"] = (0.3, 0.6, H + CROWN - (J0["crown"][2] - J0["pelvis"][2]))
    return p, {1: H, -1: H + STEP}


def tongue(f, pts, r, k=0.12, tip=None):
    """A flame: a spline tube, swelling a third of the way up and drawn out to a point."""
    q = spline(pts, 5)
    tip = config.fdm_pick(0.34, 0.6) if tip is None else tip
    t = np.linspace(0, 1, len(q))
    f.add(Tube(q, list(np.maximum(np.interp(t, [0, 0.3, 0.7, 1], [r * 0.85, r, r * 0.58, tip]), tip))), k=k)


def flame_hair(f, P, Rh, hs, rng):
    """Rows of flames rooted all over the scalp, swept up and back."""
    fp = config.fdm_pick
    f.add(Ellipsoid(P((0, 0.45, 0.75)), V(1.95, 2.0, 1.85) * hs, Rh), k=0.3)
    rows = fp(((-0.75, 5, 3.6), (0.35, 7, 4.2), (1.4, 7, 3.6), (2.0, 6, 2.6)), ((-0.6, 4, 3.4), (0.8, 5, 4.0), (1.9, 5, 2.8)))
    for y, n, ln in rows:
        for i in range(n):
            a = math.radians(-78 + 156 * (i + 0.5 * rng.uniform(-0.3, 0.3)) / (n - 1))
            low = max(0.0, y - 1.2)
            u = V(1.75 * math.sin(a), y, 0.75 - 0.9 * low + 1.65 * math.cos(a))
            o = _n(V(math.sin(a), 0.5 + 0.45 * y, 1.15 * math.cos(a) + 0.35 - 0.3 * low))
            L = ln * (1 - 0.22 * abs(math.sin(a))) * rng.uniform(0.85, 1.15)
            w = rng.choice([-1, 1]) * rng.uniform(0.3, 0.55)
            sd = V(math.cos(a), 0, -math.sin(a))
            sweep = V(0, 0.55, 0.6)
            tongue(f, [P(u - o * 0.35), P(u + o * L * 0.3 + sd * w), P(u + o * L * 0.5 + sweep * L * 0.22 - sd * w * 0.5),
                       P(u + o * L * 0.55 + sweep * L * 0.55 + sd * w * 0.4)], fp(0.66, 0.8) * hs, k=0.1)


def flame_beard(f, P, Rh, hs, rng):
    """Two layers of flame tongues hanging from the jaw, their tips curling away from the chest, and moustaches."""
    fp = config.fdm_pick
    f.add(Ellipsoid(P((0, -1.45, -2.05)), V(1.75, 1.0, 0.95) * hs, Rh), k=0.3)
    f.add(Ellipsoid(P((0, -1.7, -3.3)), V(1.45, 0.85, 1.4) * hs, Rh), k=0.4)
    for lay, n, ln, r in ((0, fp(7, 5), 5.0, 0.62), (1, fp(6, 4), 3.4, 0.56)):
        for i in range(n):
            t = -1 + 2 * i / (n - 1)
            u = V(1.65 * t, -1.35 - 0.75 * math.sqrt(1 - 0.85 * t * t) - 0.28 * lay, -1.55 - 0.6 * (1 - abs(t)) + 0.15 * lay)
            L = ln * (1 - 0.42 * abs(t) ** 1.5) * rng.uniform(0.92, 1.08)
            w = 0.35 * (-1) ** i
            c = 1.0 + 0.4 * lay
            tongue(f, [P(u), P(u + V(0.3 * t + w, -0.35, -0.36 * L)), P(u + V(0.15 * t - 0.6 * w, -0.45 * c, -0.75 * L)),
                       P(u + V(0.7 * t + 0.4 * w, -1.25 * c, -0.98 * L))], fp(r, r + 0.16) * hs, k=fp(0.08, 0.14))
    for sx in (-1, 1):  # moustaches, tips up
        tongue(f, [P((sx * 0.15, -2.55, -1.32)), P((sx * 0.95, -2.6, -1.6)), P((sx * 1.9, -2.3, -1.5)), P((sx * 2.55, -2.1, -0.75))],
               fp(0.4, 0.5) * hs, k=0.06)


def serpent(f, H, target, rng):
    """The serpent of flame, from the vent, up behind the back, over the head and down to face forward at target."""
    fp = config.fdm_pick
    pts = [V(VENT[0], VENT[1], H - 0.3), V(-6.0, 6.2, H + 3.4), V(-4.7, 7.1, H + 8.0), V(-0.2, 7.7, H + 12.5), V(3.9, 6.8, H + 18.5),
           V(4.2, 4.2, H + 25.0), V(0.4, 1.4, H + 29.6), V(-4.6, -0.9, H + 30.2), target]
    q = np.array(spline(pts, 14))
    n = len(q)
    t = np.linspace(0, 1, n)
    r = np.interp(t, [0, 0.12, 0.45, 0.8, 0.95, 1], [2.1, 1.55, 1.45, 1.2, 1.0, 1.05])
    f.add(Tube(q, list(r)), k=0.35)
    tan = np.gradient(q, axis=0)
    tan /= np.linalg.norm(tan, axis=1)[:, None]
    # the back of the serpent is the outside of the arch
    ctr = V(-1.0, 0.0, H + 15.0)
    back = q - ctr
    back -= (back * tan).sum(1)[:, None] * tan
    back /= np.linalg.norm(back, axis=1)[:, None]
    seg = np.r_[0, np.cumsum(np.linalg.norm(np.diff(q, axis=0), axis=1))]
    at = lambda s_, A: np.array([np.interp(s_, seg, A[:, k]) for k in range(3)])  # noqa: E731
    s_ = 2.6
    while s_ < seg[-1] - 1.0:  # belly bands
        c, a, b, rr = at(s_, q), _n(at(s_, tan)), _n(at(s_, back)), np.interp(s_, seg, r)
        sd = np.cross(a, b)
        arc = [c + (-b * math.cos(x) + sd * math.sin(x)) * rr * 0.99 for x in np.linspace(-1.15, 1.15, 11)]
        f.add(Tube(arc, [fp(0.24, 0.36)] * 11), k=0.06)
        s_ += fp(0.95, 1.5)
    s_, i = 2.0, 0
    while s_ < seg[-1] - 0.6:  # crest: a tall row down the middle, short ones each side
        c, a, b, rr = at(s_, q), _n(at(s_, tan)), _n(at(s_, back)), np.interp(s_, seg, r)
        sd = np.cross(a, b)
        for o, h in ((0.0, 2.7), (0.85, 1.7), (-0.85, 1.7)):
            if o and i % 2:
                continue
            d = _n(b + sd * o)
            h_ = h * rng.uniform(0.85, 1.15)
            p = c + d * rr * 0.8
            while h_ > 0.6 and np.hypot(*(p + d * h_ * 0.85 - a * h_ * 0.95)[:2]) > 10.3:  # stay inside the rim, not clipped by it
                h_ *= 0.85
            w = sd * 0.35 * (-1) ** i
            tongue(f, [p, p + d * h_ * 0.4 - a * h_ * 0.12 + w, p + d * h_ * 0.7 - a * h_ * 0.5 - w * 0.4, p + d * h_ * 0.85 - a * h_ * 0.95],
                   fp(0.58, 0.72), k=0.15)
        s_ += fp(1.35, 1.7)
        i += 1
    # head, looking along the figure's front and a little down
    fw = _n(V(-0.28, -1.0, -0.38))
    sd = _n(np.cross(fw, UP))
    u = np.cross(sd, fw)
    M = np.stack([sd, fw, u], 1)
    c = q[-1]
    L = lambda x, y, z: c + M @ V(x, y, z)  # noqa: E731
    f.add(Ellipsoid(L(0, 0.6, 0.15), V(1.6, 1.75, 1.25), M), k=0.3)
    f.add(Ellipsoid(L(0, 2.3, 0.35), V(1.05, 1.75, 0.62), M), k=0.3)  # upper jaw
    f.add(Ellipsoid(L(0, 3.55, 0.45), V(0.75, 0.6, 0.55), M), k=0.2)
    jd = _n(V(0, 1.0, -0.62))
    Mj = M @ np.stack([V(1, 0, 0), jd, np.cross(V(1, 0, 0), jd)], 1)
    f.add(Ellipsoid(L(0, 0.9, -0.7) + Mj @ V(0, 0.95, 0), V(0.92, 1.75, fp(0.45, 0.55)), Mj), k=0.2)
    tongue(f, [L(0, 1.0, -0.45), L(0, 2.1, -0.65), L(0.1, 3.1, -0.6), L(0.0, 3.9, -0.1)], fp(0.36, 0.5), k=0.05)
    for sx in (-1, 1):
        f.add(Ellipsoid(L(sx * 0.95, 1.35, 0.95), V(0.45, 0.85, 0.32), M), k=0.12)  # brow
        f.sub(Sphere(L(sx * 1.25, 1.65, 0.6), 0.3), k=0.05)
        f.add(Sphere(L(sx * 1.05, 1.6, 0.6), 0.3), k=0.02)
        f.sub(Sphere(L(sx * 0.36, 4.05, 0.7), 0.16), k=0.05)
        f.add(Cone(L(sx * 0.5, 3.35, 0.15), L(sx * 0.5, 3.45, -0.75), fp(0.27, 0.42), fp(0.13, 0.36)), k=0.05)  # fangs
        f.add(Cone(L(sx * 0.5, 2.35, -1.45), L(sx * 0.52, 2.65, -0.85), fp(0.24, 0.4), fp(0.13, 0.36)), k=0.05)
        for a, b, ln, r_ in ((0.75, 0.95, 3.3, 0.55), (1.25, 0.2, 2.5, 0.5), (1.2, -0.45, 1.9, 0.46)):  # horns and frills of flame
            p = L(sx * a, 0.1, b)
            tongue(f, [p, p + M @ V(sx * 0.5, -0.35 * ln, 0.18 * ln + 0.2 * b), p + M @ V(sx * 0.8, -0.7 * ln, 0.2 * ln + 0.3 * b),
                       p + M @ V(sx * 0.75, -0.95 * ln, 0.45 * ln)], fp(r_, r_ + 0.1), k=0.12)
    INFO["serpent head"] = [round(float(x), 1) for x in L(0, 3.5, 0)]


def staff(f, hand, ax, g, rng):
    """Staff through the hand with a fire basket on top."""
    fp = config.fdm_pick
    rh = fp(0.5, 0.62)
    foot = hand + ax * ((g - hand[2]) / ax[2])
    top = hand + ax * 7.2
    f.add(Cone(foot, top, rh), k=0.0)
    f.add(Cone(foot, foot + ax * 1.0, rh + 0.28, rh + 0.12), k=0.06)
    for d in (2.4, 3.0, -2.2, -2.8, 6.4):
        f.add(Torus(hand + ax * d, ax, rh + 0.02, fp(0.26, 0.34)), k=0.05)
    if not config.FDM:  # spiral groove below the hand
        M = _basis(ax, V(0, -1, 0))
        n = 70
        L0, L1 = 3.4, float(np.linalg.norm(hand - foot)) - 1.4
        q = [hand - ax * (L0 + (L1 - L0) * i / n) + (M[:, 0] * math.cos(i * 0.42) + M[:, 1] * math.sin(i * 0.42)) * rh for i in range(n + 1)]
        f.sub(Tube(q, [0.11] * len(q)), k=0.04)
    M = _basis(ax, V(0, -1, 0))
    f.add(Ellipsoid(top + ax * 0.45, V(1.15, 1.15, 0.6), M), k=0.15)  # pan
    c = top + ax * 1.9
    f.add(Ellipsoid(c, V(1.1, 1.1, 1.2), M), k=0.1)  # coals
    for _ in range(fp(20, 9)):
        d = _n(rng.normal(size=3) + V(0, 0, 0.4))
        f.add(Sphere(c + d * 1.0, rng.uniform(0.32, 0.5)), k=0.05)
    n = 6
    for i in range(n):  # bars of the basket, tips turned out
        a = 2 * math.pi * i / n
        o = M[:, 0] * math.cos(a) + M[:, 1] * math.sin(a)
        q = spline([top + ax * 0.3 + o * 0.9, c - ax * 0.6 + o * 1.6, c + ax * 0.7 + o * 1.75, c + ax * 1.7 + o * 1.75, c + ax * 2.15 + o * 2.3], 4)
        f.add(Tube(q, [fp(0.35, 0.57)] * len(q)), k=0.04)
    for h, r in ((-0.55, 1.62), (0.95, 1.8)):
        f.add(Torus(c + ax * h, ax, r, fp(0.35, 0.56)), k=0.04)
    for i in range(6):  # fire
        a = 2 * math.pi * i / 5 + 0.3
        o = (M[:, 0] * math.cos(a) + M[:, 1] * math.sin(a)) * (0.85 if i < 5 else 0.0)
        h = (3.6, 2.8, 3.9, 3.0, 3.3, 4.9)[i]
        w = V(-o[1], o[0], 0) * 0.5
        p = c + o + ax * 0.6
        tongue(f, [p, p + UP * h * 0.35 + o * 0.25 + w, p + UP * h * 0.7 - o * 0.35 - w * 0.5, p + UP * h + V(0.1, 0.55, 0) + o * 0.1],
               fp(0.68, 0.78), k=0.15)


def basalt(H, Rw, seed):
    """Six-sided columns of different heights; the low ones are flooded with lava whose skin has wrinkled."""
    fp = config.fdm_pick
    a = 3.0  # spacing of the columns
    rng = np.random.default_rng(seed)
    hv = rng.uniform(0.35, 1.25, (24, 24))
    lava = rng.uniform(size=(24, 24)) < 0.16

    def cell(x, y):
        """Nearest hexagon: indices, centre and distance to its edge."""
        r = y / (a * math.sqrt(3) / 2)
        best = None
        r0 = np.floor(r)
        for k in (0, 1):
            rr = r0 + k
            off = 0.5 * (rr % 2)
            cc = np.round(x / a - off)
            cx, cy = (cc + off) * a, rr * a * math.sqrt(3) / 2
            d2 = (x - cx) ** 2 + (y - cy) ** 2
            if best is None:
                best = [d2, rr, cc, cx, cy]
            else:
                w = d2 < best[0]
                best = [np.where(w, n_, o_) for n_, o_ in zip((d2, rr, cc, cx, cy), best)]
        _, rr, cc, cx, cy = best
        dx, dy = np.abs(x - cx), np.abs(y - cy)
        return rr, cc, cx, cy, 0.5 * a - np.maximum(dx, 0.5 * dx + dy * math.sqrt(3) / 2)

    def fn(X, Y, Z):
        X, Y = np.broadcast_arrays(X, Y)
        rr, cc, cx, cy, e = cell(X, Y)
        i, j = (rr + 12).astype(int) % 24, (cc + 12).astype(int) % 24
        top = hv[i, j]
        near = lambda x, y, d: (cx - x) ** 2 + (cy - y) ** 2 < d * d  # noqa: E731
        lv = lava[i, j] | near(VENT[0], VENT[1], 3.3)
        left = near(3.7, 0.4, 2.6)
        right = near(-3.4, -4.3, 2.5)
        lv = lv & ~left & ~right
        top = np.where(left, 0.0, top)
        top = np.where(right, STEP, top)
        r = np.sqrt((X - VENT[0]) ** 2 + (Y - VENT[1]) ** 2)
        skin = -0.1 + fp(0.13, 0.17) * np.sin(3.2 * r + 1.1 * np.sin(1.3 * X) + 0.9 * np.sin(1.7 * Y))
        col = top - 0.42 * np.clip(1 - e / fp(0.24, 0.32), 0, 1)
        h = H + np.where(lv, skin, col)
        return np.maximum((Z - h) * 0.7, np.sqrt(X * X + Y * Y) - Rw)

    return Func(fn, V(-Rw, -Rw, H - 0.7), V(Rw, Rw, H + STEP + 0.5))


def mantle(f, J):
    """Collar of overlapping bronze plates, two rows, each plate with a raised rim and a rivet."""
    fp, s, Rc = config.fdm_pick, J["s"], J["Rc"]
    c = J["chest"] + Rc @ V(0, 0.3, 1.4)
    up = Rc @ UP
    for row, (n, z, el) in enumerate(((fp(13, 11), -0.55, 4), (fp(11, 9), 0.75, 30))):
        for i in range(n):
            a = 2 * math.pi * (i + 0.5 * (row % 2)) / n
            d = Rc @ V(math.sin(a) * 1.25, -math.cos(a), 0)
            o = _n(_n(d) * math.cos(math.radians(el)) + up * math.sin(math.radians(el)))
            p = f.surface_point(c + up * z, o, t_max=9)
            if p is None or np.linalg.norm(p - c) > 5.6:  # a ray that ran out along an arm
                continue
            nr = _n(o + up * 0.45)
            dn = _n(-up + nr * (up @ nr))
            M = np.stack([np.cross(dn, nr), dn, nr], 1)
            w = 1.3 if row == 0 else 1.1
            f.add(Ellipsoid(p + nr * 0.15 + dn * 0.2, V(w, 1.55, fp(0.58, 0.9)), M), k=0.05)
            rim = [p + nr * 0.2 + dn * 0.2 + M @ V(w * math.sin(x), 1.5 * math.cos(x), 0) for x in np.linspace(-1.7, 1.7, 13)]
            f.add(Tube(rim, [fp(0.24, 0.36)] * 13), k=0.04)
            if not config.FDM:
                f.add(Sphere(p + nr * 0.68 + dn * 0.75, 0.26), k=0.03)


def build(seed=1045):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp = config.fdm_pick
    rng = np.random.default_rng(seed)
    p, ground = pose(H)
    J = solve_pose(p)
    s, hs, Rc, Rp, Rh = J["s"], J["hs"], J["Rc"], J["Rp"], J["Rh"]
    INFO["crown"] = float(J["crown"][2] - H)
    INFO["miss"] = [round(float(np.linalg.norm(J[(k, sx)] - V(*p[k][sx]))), 2) for k in ("ankle", "hand") for sx in (-1, 1)]
    fwd_p = Rp @ V(0, -1, 0)
    f = Field((-R - 0.3, -R - 0.3, H - 0.7), (R + 0.3, R + 0.3, H + 35.5), config.vox(fp(0.13, 0.134)))

    # ---- body, boots, head
    ops, det = torso_ops(J, belly=0.6, chest_mul=1.16), []
    for sx in (-1, 1):
        ops += bk.leg_ops(J, sx, trouser=1.12) + bk.arm_ops(J, sx, sleeve=1.3, bare_forearm=True)
        b, d = bk.boot_ops(J, sx, ground=ground[sx], top=0.6, sole_fdm=0.3)
        ops += b
        det += d
    hb, hd, P = bk.head_ops(J, hair=None, jaw=1.12, age=0.3)
    f.apply_ops(ops + hb)

    # ---- robe split at the front over the raised knee
    pel = J["pelvis"]
    zt, zb = pel[2] + 1.0, H + 2.5
    f.add(Skirt((pel[0], pel[1] + 0.1, 0), 3.05, 2.3, zt, zb, fp(0.9, 1.3), flare=0.3, open0=0.3, open1=0.95, folds=(0.4, 10),
                hem_amp=0.25, vent=0.0, yaw=-8), k=0.25)
    f.add(Ellipsoid(V(pel[0], pel[1] + 0.1, zt - 0.35), V(3.5, 2.8, 0.95), Rp), k=0.3)  # waistband: closes the robe to the body
    f.apply_ops(det + hd + dwarf_face_ops(J, P))
    zz = np.linspace(pel[2] + 0.7, pel[2] - 4.6, 26)  # front panel hanging from the belt, with the sigil
    Mp = np.stack([Rp @ V(1, 0, 0), fwd_p, UP], 1)
    fr = pel + fwd_p * 3.15
    lean = lambda z: 0.2 * (pel[2] - z)  # noqa: E731
    L0 = zz[0] - zz[-1]
    pc = V(fr[0], fr[1], 0.5 * (zz[0] + zz[-1])) + fwd_p * lean(0.5 * (zz[0] + zz[-1]))
    tilt = _n(-UP + fwd_p * 0.2)
    nr = _n(fwd_p - tilt * (fwd_p @ tilt))
    Mp = np.stack([np.cross(tilt, nr), tilt, nr], 1)
    hw = 1.35
    f.add(Box(pc, (hw, 0.5 * L0, fp(0.55, 0.9)), 0.15, Mp), k=0.08)
    at = lambda x, y, z=0.0: pc + Mp @ V(x, y, z)  # noqa: E731
    zf = fp(0.58, 0.93)
    rim = [at(-hw, -0.5 * L0, zf - 0.1), at(-hw, 0.5 * L0, zf - 0.1), at(hw, 0.5 * L0, zf - 0.1), at(hw, -0.5 * L0, zf - 0.1)]
    for a, b in zip(rim[:-1], rim[1:]):
        f.add(Cone(a, b, fp(0.27, 0.4)), k=0.05)
    for x, w in ((-0.55, 0.9), (0.0, 1.7), (0.55, 1.1)):  # flame sigil
        f.add(Cone(at(x * 0.5, 1.4, zf), at(x * 1.35, 1.4 - w * 1.4, zf), fp(0.34, 0.42), fp(0.15, 0.32)), k=0.06)
    wide_belt(f, J)

    # ---- mantle, arm bands, bracers, boot cuffs
    mantle(f, J)
    for sx in (-1, 1):
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        ax = _n(el - sh)
        m = sh + (el - sh) * 0.62
        ring = surface_ring(f, m, ax, V(0, -1, 0) if abs(ax[1]) < 0.8 else UP, 0.0, n=24, out=0.02, t_max=3)
        f.add(Tube(ring + ring[:1], [fp(0.33, 0.45)] * (len(ring) + 1)), k=0.05)
        ax = _n(wr - el)
        a, b = el + (wr - el) * 0.38, wr - ax * 0.05
        f.add(Cone(a, b, 1.12, 0.85), k=0.06)  # bracer
        for q, r_ in ((a, 1.12), (b, 0.88), (0.5 * (a + b), 1.0)):
            f.add(Torus(q, ax, r_, fp(0.26, 0.38)), k=0.05)
        an, kn = J[("ankle", sx)], J[("knee", sx)]
        ax = _n(kn - an)
        tp = an + (kn - an) * 0.62
        f.add(Cone(tp - ax * 0.7, tp + ax * 0.2, 1.2, 1.42), k=0.05)
        f.add(Torus(tp + ax * 0.2, ax, 1.4, fp(0.28, 0.42)), k=0.05)
        f.add(Ellipsoid(kn + _n(J[("toe", sx)]) * 0.75, V(1.05, 0.6, 1.2), _basis(ax, J[("toe", sx)])), k=0.08)  # knee plate

    # ---- head: brow band, hair and beard of flames
    c, ax = P((0, 0.2, 1.15)), Rh @ _n(V(0, 0.18, 1.0))
    ring = surface_ring(f, c, ax, Rh @ V(0, -1, 0), 0.0, n=40, out=0.05, t_max=4.5)
    f.add(Tube(ring + ring[:1], [fp(0.36, 0.5)] * (len(ring) + 1)), k=0.05)
    f.add(Ellipsoid(ring[0] + Rh @ V(0, -0.15, 0.2), V(0.5, 0.4, 0.72), Rh), k=0.04)
    flame_hair(f, P, Rh, hs, rng)
    flame_beard(f, P, Rh, hs, rng)

    # ---- hands, staff, serpent
    hl, hr = J[("hand", 1)], J[("hand", -1)]
    sa = _n(V(0.05, -0.06, 1.0))
    staff(f, hl, sa, H - 0.3, rng)
    b, d = fist_ops(hl, sa, _n(hl - J[("elbow", 1)]) * 0.5 + V(0.8, 0, 0), s=1.12, rh=fp(0.5, 0.62))
    f.apply_ops(b + d)
    fw = _n(_n(hr - J[("wrist", -1)]) * V(1, 1, 0.3))
    f.add(Cone(J[("wrist", -1)], hr, 0.62), k=0.12)
    f.apply_ops(hand_ops(hr, fw, _n(UP - fw * (UP @ fw)), s=1.2, curl=0.5, spread=0.35))
    serpent(f, H, V(-7.2, -3.4, H + 27.4), rng)

    # ---- ground
    f.add(basalt(H, R_top - 0.05, seed), k=0.0)
    for i in range(7):  # splashes and flames round the vent
        a = 2 * math.pi * i / 7 + 0.4
        o = V(math.cos(a), math.sin(a), 0)
        q = V(VENT[0], VENT[1], H - 0.2) + o * 2.0
        if np.hypot(*(q + o)[:2]) > R_top - 1.3:
            continue
        h = (2.4, 1.8, 2.8, 2.0, 2.6, 1.7, 2.2)[i]
        tongue(f, [q, q + o * 0.5 + UP * h * 0.4, q + o * 0.25 + UP * h * 0.75, q + o * 0.7 + UP * h], fp(0.6, 0.72), k=0.2)

    # ---- clip and join
    X, Y, Zg = f.grid()
    r_ = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, (H - 0.6) - Zg).astype(np.float32)
    f.d = np.maximum(f.d, r_ - (R_top - 0.05) - 0.8 * np.clip((Zg - H - 1.0) / 3.0, 0, 1)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    INFO["voids filled"] = f.fill_voids()
    parts = sorted(f.to_manifold().decompose(), key=lambda q_: -q_.volume())
    INFO["dropped"] = [(round(q_.volume(), 3), [round(x, 1) for x in q_.bounding_box()]) for q_ in parts[1:]]
    print(INFO)
    return bevel_base(D) + parts[0]


def measure_height(m):
    """Crown of the skull above the base top (flames and the serpent rise above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/azer_pyromancer.py",
#  "items": [
#   {"id": "detail:azer_pyromancer", "name": "Azer Pyromancer", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 23.0, "preview": "dnd-minis/previews/detail/azer_pyromancer.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["elemental"],
#     "environment": ["caves", "plane-of-fire"],
#     "features": ["basalt columns", "bronze body", "fire serpent", "flaming beard", "flaming hair", "lava vent"],
#     "gear": ["belt", "bracers", "brazier staff", "brow band", "plate mantle", "robe"],
#     "pose": ["one boot on a basalt column, calling a fire serpent over the raised hand"],
#     "race": ["azer"],
#     "role": ["spellcaster"],
#     "weapons": ["staff"]}}
#  ]}
# ///
