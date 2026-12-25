"""Mummy Lord, Medium, 25 mm base: an ancient embalmed king risen from his open anthropoid coffin, the
left claw reaching out to curse, the right fist planting a tall scepter crowned with an upright sun disc
cradled between lyre horns, a striped royal headcloth and the double crown over the rotted, wrapped face.

Body, wraps, loose linen and the rotted mouth on the Mummy's frame (`mummy.wrap_ops`, `mummy.strip_ops`).
Face: a wide torn eye gap with a glaring eye and a tight lower lid, a heavy scowling brow slanting down
to the nose, furrows between the brows, sunken cheeks, a snarling rotted mouth, a plaited royal beard.
Regalia: a striped nemes headcloth with flaring side wings and lappets; the double crown (a jewelled
circlet, the red crown's flat-topped cap with its rear spire and coil, the tall white crown rising out
of it) with a rearing uraeus on the brow; a broad bead collar and a scarab pectoral; gold bands with a
bead line on the upper arms, thighs and shins; a belt with a cartouche clasp over a pleated shendyt
apron with bead tassels; banded wristlets. Long talons on the reaching hand. The scepter: a long staff
with bands, a socket, two lyre horns and a flat sun disc with a raised rim and boss, set upright.

Base (flagstone): the open anthropoid coffin behind (shoulders, head and feet in plan, carved bands on
its sides), its lid shoved off and lying at the right with a carved face, nemes lappets, a beard, a bead
collar and crossed arms, cracked across; a toppled canopic jar with its jackal-head lid; drifted sand.

Engraved HP 97 (SRD 5.1 Mummy Lord).

Conventions: millimetres, Z up, the mummy lord faces -Y, x > 0 is its left side.

FDM (#1246): wider loose strips, thicker nemes wings, lappets, uraeus hood and crown spire, fat collar
beads, a thicker-eared jackal lid and a sealed canopic jar; no headcloth or lappet stripes, apron pleats
or jar grooves.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Func, OpList, Prim, Sphere, field_from_ops, frame, rot_matrix
from detailed.canine import _n, _tip
from detailed.folk import Torus
from detailed.ghoul import _hand
from detailed.human import fist_ops
from detailed.mummy import Band, curve, lerp3, strip_ops, tilt, wrap_ops  # noqa: F401
from detailed.parts import bezier_tube_ops

META = {"name": "Mummy Lord", "diam": 25.0, "size": "M", "height": 30.0, "color": (176, 160, 120)}
TAGS = {"category": "monster", "race": "mummy lord", "creature_type": "undead", "role": "tomb ruler",
        "weapons": ["claws", "scepter", "curse"], "gear": ["scepter", "double crown", "nemes headcloth", "bead collar", "scarab pectoral", "shendyt apron", "gold bands", "sarcophagus", "canopic jar"],
        "armor": "none", "features": ["linen wraps", "glaring eye", "rotted mouth", "crown", "royal beard", "long claws"], "pose": "risen, claw reaching, scepter planted"}
HEAD_TOP = None


def _coffin_halfwidth(u, L):
    """Half-width of an anthropoid coffin's plan at u (0 = feet, L = crown of the head)."""
    t = np.clip(u / L, 0.0, 1.0)
    w = np.interp(t, [0.0, 0.08, 0.5, 0.7, 0.78, 0.86, 0.95, 1.0], [0.9, 1.15, 1.55, 1.9, 1.85, 1.45, 1.35, 0.9])
    return w


def _coffin(c, yaw, L, z0, z1, hollow=None):
    """Anthropoid coffin (or its lid) lying along local +u from its feet at c: plan from _coffin_halfwidth,
    from z0 to z1; hollow = (wall, floor) cuts the inside out from the floor up."""
    c = np.asarray(c, float)
    ca, sa = math.cos(math.radians(yaw)), math.sin(math.radians(yaw))

    def fn(X, Y, Z_):
        dx, dy = X - c[0], Y - c[1]
        u = dx * ca + dy * sa
        v = -dx * sa + dy * ca
        w = _coffin_halfwidth(u, L)
        d = np.maximum(np.maximum(np.abs(v) - w, np.maximum(-u, u - L)), np.maximum(z0 - Z_, Z_ - z1))
        if hollow is not None:
            wall, floor = hollow
            di = np.maximum(np.maximum(np.abs(v) - (w - wall), np.maximum(wall - u, u - (L - wall))), z0 + floor - Z_)
            d = np.maximum(d, -di)
        return d
    e = L + 2.5
    return Func(fn, np.array([c[0] - e, c[1] - e, z0 - 0.3]), np.array([c[0] + e, c[1] + e, z1 + 0.3]))


# ------------------------------------------------------------------ build
def build(seed=1931):
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.082, 0.088))
    Z = lambda z: H + z  # noqa: E731
    rng = np.random.default_rng(seed)
    rf = config.r_feature
    th = config.fdm_pick(0.8, 1.05)  # loose-strip thickness
    ops = []
    # ---- skeleton of the pose (lurching forward)
    pel = np.array([0, 0.4, Z(14.6)])
    waist = np.array([0, -0.1, Z(17.6)])
    chest = np.array([0, -0.9, Z(21.4)])
    neck = np.array([0, -1.9, Z(24.6)])
    head_c = np.array([0.1, -2.8, Z(26.9)])
    head_R = rot_matrix(14, 0, -10)
    sh = {-1: np.array([-3.4, -0.9, Z(23.4)]), 1: np.array([3.4, -0.7, Z(23.2)])}
    arm = {-1: [sh[-1], np.array([-4.3, -4.3, Z(22.3)]), np.array([-3.9, -7.9, Z(22.4)])],  # reaching
           1: [sh[1], np.array([4.6, 0.2, Z(19.4)]), np.array([5.0, -2.2, Z(20.2)])]}  # gripping the scepter
    leg = {1: [np.array([1.7, 0.2, Z(13.8)]), np.array([2.1, -2.7, Z(8.0)]), np.array([2.2, -2.9, Z(1.9)])],
           -1: [np.array([-1.7, 0.6, Z(13.8)]), np.array([-2.0, 1.4, Z(7.7)]), np.array([-2.2, 3.7, Z(2.2)])]}
    # ---- gaunt core
    trunk = [pel, waist, chest, neck]
    trunk_r = [(2.55, 1.75), (2.05, 1.45), (2.8, 1.85), (0.95, 0.95)]
    for (a, ra), (b, rb) in zip(zip(trunk[:-1], trunk_r[:-1]), zip(trunk[1:], trunk_r[1:])):
        ops.append(("add", Cone(a, b, min(ra) * 0.95, min(rb) * 0.95), 0.6))
    ops.append(("add", Ellipsoid(chest, (2.7, 1.7, 2.3), rot_matrix(12, 0, 0)), 0.6))
    ops.append(("add", Ellipsoid(pel, (2.5, 1.7, 1.6)), 0.6))
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(sh[sx] + np.array([-sx * 0.3, 0.2, 0.1]), (1.2, 1.0, 0.9)), 0.6))  # shoulder
        A = arm[sx]
        ops.append(("add", Cone(A[0], A[1], 0.72, 0.58), 0.25))
        ops.append(("add", Cone(A[1], A[2], 0.58, 0.42), 0.2))
        Lg = leg[sx]
        ops.append(("add", Cone(Lg[0], Lg[1], 1.15, 0.82), 0.3))
        ops.append(("add", Cone(Lg[1], Lg[2], 0.82, 0.52), 0.25))
    # head core: cranium, brow, cheekbones; the jaw shows through the rotted wraps
    P = lambda q: head_c + head_R @ np.asarray(q, float)  # noqa: E731
    ops.append(("add", Ellipsoid(head_c, (1.55, 1.75, 1.85), head_R), 0.0))
    ops.append(("add", Ellipsoid(P((0, -0.9, -1.2)), (1.15, 1.0, 1.0), head_R), 0.5))  # face, gaunt
    # ---- feet: wrapped, the left flat, the right on its toes
    feet = {1: (leg[1][2], np.array([0.1, -1.0, 0]), Z(0.55), 0.0),
            -1: (leg[-1][2], np.array([-0.1, -0.7, -0.7]), Z(0.6), 1.0)}
    for sx, (A, fd, gz, on_toes) in feet.items():
        fd = _n(fd)
        toe = A + fd * 2.6 if on_toes else np.array([A[0], A[1] - 2.5, gz + 0.1])
        heel = A + np.array([0, 0.35, -0.9]) if not on_toes else A + np.array([0, 0.4, -0.2])
        ops.append(("add", Cone(heel, toe, 0.85, 0.62), 0.4))
        ops.append(("add", Ellipsoid(lerp3(heel, toe, 0.65) + np.array([0, 0, -0.1]), (0.95, 1.2, 0.55),
                                     rot_matrix(0, 0, 0)), 0.3))
    # ---- linen wraps
    wr = []
    wr += wrap_ops(trunk, [(a + 0.05, b + 0.05) for a, b in trunk_r], rng, side=(1, 0, 0), w=0.95, step=0.72,
                   tilt_deg=11.0)
    for sx in (-1, 1):
        A = arm[sx]
        wr += wrap_ops(A[:2], [(0.72, 0.72), (0.58, 0.58)], rng, w=0.7, step=0.55, t0=0.05)
        wr += wrap_ops(A[1:], [(0.58, 0.58), (0.44, 0.44)], rng, w=0.65, step=0.5, t1=0.9 if sx < 0 else 0.95)
        Lg = leg[sx]
        wr += wrap_ops(Lg[:2], [(1.15, 1.15), (0.85, 0.85)], rng, w=0.85, step=0.66, t0=0.04)
        wr += wrap_ops(Lg[1:], [(0.85, 0.85), (0.54, 0.54)], rng, w=0.75, step=0.58)
        A_, fd, gz, on_toes = feet[sx]
        fd = _n(fd)
        toe = A_ + fd * 2.6 if on_toes else np.array([A_[0], A_[1] - 2.5, gz + 0.1])
        heel = A_ + np.array([0, 0.35, -0.9]) if not on_toes else A_ + np.array([0, 0.4, -0.2])
        wr += wrap_ops([heel, toe], [(0.9, 0.62), (0.68, 0.48)], rng, side=(1, 0, 0), w=0.7, step=0.55, t1=0.85)
    # head: turns crossing at different angles
    for i, (ax, n_b) in enumerate((((0, 0.25, 1.0), 7), ((0.9, 0.0, 0.45), 5), ((-0.9, 0.0, 0.45), 5))):
        axw = head_R @ _n(ax)
        for j in range(n_b):
            o = (j - (n_b - 1) / 2) * 0.62
            c = head_c + axw * o
            r_ = math.sqrt(max(1.9 ** 2 - o ** 2, 0.4)) + 0.15
            n = tilt(axw, (9 if j % 2 else -9) + rng.uniform(-3, 3), np.cross(axw, rng.normal(0, 1, 3)))
            wr.append(("add", Band(c, n, r_ * 0.92, r_, 0.33), 0.04))
    span = Func(lambda X, Y, Z_: np.full(np.broadcast(X, Y, Z_).shape, 50.0, np.float32),
                np.array([-R_top, -R_top, H - 0.7]), np.array([R_top, R_top, Z(35.5)]))  # sizes the field for the crown and scepter head
    f = field_from_ops([("add", span, 0.0)] + ops + wr, h, pad=0.0)
    # ---- the head: torn eye gap with a glaring eye, rotted mouth with a lipless jaw
    f.sub(Ellipsoid(P((0.62, -1.75, -0.08)), (0.72, 0.6, 0.42), head_R @ rot_matrix(0, -14, 0)), k=0.1)  # torn gap, wider
    f.add(Sphere(P((0.62, -1.4, -0.08)), rf(0.4)), k=0.06)  # the glaring eye, deep in the gap
    f.add(Ellipsoid(P((0.62, -1.62, -0.34)), (0.42, 0.2, 0.1), head_R), k=0.05)  # its lower lid, drawn tight
    for sx in (-1, 1):  # a heavy scowling brow, slanting down to the nose
        f.add(Cone(P((sx * 1.15, -1.62, 0.62)), P((sx * 0.18, -1.92, 0.3)), rf(0.3), rf(0.26)), k=0.18)
        f.sub(Ellipsoid(P((sx * 0.95, -1.5, -0.95)), (0.36, 0.4, 0.5), head_R), k=0.15)  # sunken cheeks
    f.add(Cone(P((0, -1.85, 0.25)), P((0, -2.15, -0.7)), rf(0.24), rf(0.32)), k=0.1)  # the ridge of the nose
    for sx in (-1, 1):
        f.sub(Cone(P((sx * 0.1, -1.95, 0.55)), P((sx * 0.06, -2.0, 0.15)), 0.06), k=0.02)  # furrows between the brows
    f.add(Ellipsoid(P((-0.65, -1.62, 0.25)), (0.5, 0.35, 0.22), head_R), k=0.15)  # bandaged-over eye, bulging
    f.sub(Ellipsoid(P((0, -1.9, -1.45)), (0.95, 0.7, 0.52), head_R), k=0.12)  # rotted mouth, drawn back in a snarl
    for k_ in range(6):  # teeth, upper and lower
        x = -0.5 + 0.2 * k_
        f.add(Cone(P((x, -1.2, -1.05)), P((x, -1.7, -1.38)), rf(0.15), rf(0.12)), k=0.03)  # rooted in the jaw
        f.add(Cone(P((x * 0.9, -1.15, -2.0)), P((x * 0.9, -1.6, -1.6)), rf(0.15), rf(0.12)), k=0.03)
    # ---- hands: clawed fingers bursting from the wraps
    hops = OpList()
    _hand(hops, arm[-1][2] + np.array([0, -0.2, 0]), np.array([0.05, -1.0, -0.1]), np.array([0.1, 0.0, -1.0]),
          s=1.05, spread=20.0, curl=26.0, talon=1.45)
    sc0, sc1 = np.array([5.3, -2.7, Z(0.3)]), np.array([4.8, -2.0, Z(30.0)])
    sax = _n(sc1 - sc0)
    fb, fd = fist_ops(arm[1][2] + np.array([0, -0.3, 0]), sax, _n(np.array([1.0, 0.4, 0])), s=1.0, rh=config.r_haft(0.4))
    for op, p, k_ in fb + fd:
        hops.ops.append((op, p, k_))
    hops.ops.append(("add", Cone(sc0, sc1, config.r_haft(0.4), config.r_haft(0.38)), 0.0))  # the scepter shaft
    for op, p, k_ in hops.ops:
        f.apply(p, op, k_)
    # ---- loose ends of linen
    loose = []
    wr_pt = arm[1][2] + np.array([0.2, 0.1, 0.1])
    drop = [wr_pt + np.array([0.15 * math.sin(2.2 * t), 0.35 * math.sin(3.1 * t), 0]) * 1.0
            + np.array([0.5 * t, 0.6 * t, -(wr_pt[2] - Z(0.9)) * t]) for t in np.linspace(0, 1, 11)]
    for i in range(len(drop) - 1):  # hanging straight down from the wrist, twisting as it falls
        tw = 1.4 * i / (len(drop) - 1)
        loose += strip_ops(drop[i:i + 2], 1.45 - 0.3 * i / len(drop), th, normal_hint=(math.cos(tw), math.sin(tw), 0))
    pool = [drop[-1], drop[-1] + np.array([0.5, 0.6, -0.55]), drop[-1] + np.array([1.6, 1.0, -0.6]),
            drop[-1] + np.array([2.6, 0.4, -0.6]), drop[-1] + np.array([3.1, -0.6, -0.6])]
    loose += strip_ops(pool, 1.2, th, normal_hint=(0, 0, 1))  # lying in a loose loop on the floor
    for p0, d in ((np.array([1.9, -1.45, Z(17.0)]), np.array([0.4, -0.5, -3.2])),
                  (np.array([-2.0, -0.9, Z(15.4)]), np.array([-0.3, -0.2, -2.6])),
                  (np.array([2.3, -3.4, Z(8.6)]), np.array([0.3, -0.3, -2.2]))):
        loose += strip_ops(curve(p0, p0 + d * 0.5 + np.array([0, -0.4, 0]), p0 + d, n=6), config.fdm_pick(0.7, 1.05), th,
                           normal_hint=(0, -1, 0))
    nape = P((0.0, 1.7, -0.3))
    loose += strip_ops(curve(nape, nape + np.array([0.3, 1.6, -1.2]), nape + np.array([0.7, 2.2, -4.0]), n=7),
                       0.75, th, normal_hint=(0, 1, 0))
    for op, p, k_ in loose:
        f.apply(p, op, k_)
    # ---- burial goods: broad bead collar and a scarab pectoral
    for row, dz in enumerate((-0.6, -0.95, -1.35)):
        for a in np.radians(np.arange(-95, 96, 11 - row * 2.5)):
            d = _n(np.array([math.sin(a) * 0.9, -math.cos(a), dz]))
            p = f.surface_point(np.array([0, -1.3, Z(24.4)]), d, t_max=6.0)
            if p is not None:
                f.add(Sphere(p, config.fdm_pick(rf(0.3), 0.6)), k=config.fdm_pick(0.05, 0.2))  # FDM: fat beads run together
    sp = f.surface_point(np.array([0, -0.8, Z(21.4)]), (0, -1, 0), t_max=6.0)
    if sp is not None:
        sR = rot_matrix(-75, 0, 0)
        f.add(Ellipsoid(sp + np.array([0, -0.2, 0]), (0.75, 0.38, 0.95), sR), k=0.12)  # scarab body
        f.add(Ellipsoid(sp + np.array([0, -0.35, 0.95]), (0.45, 0.3, 0.32)), k=0.08)  # head
        f.sub(Cone(sp + np.array([0, -0.62, -0.7]), sp + np.array([0, -0.62, 0.6]), 0.07), k=0.02)  # wing seam
        for sx in (-1, 1):  # outspread wings
            f.add(Ellipsoid(sp + np.array([sx * 1.3, -0.1, 0.2]), (1.0, 0.25, 0.5), rot_matrix(0, sx * 18, 0)), k=0.12)
    # ---- regalia: striped nemes headcloth with side wings and lappets, a tall crown with a cobra
    E = lambda q, r: Ellipsoid(P(q), r, head_R)  # noqa: E731
    f.add(E((0, 0.3, 0.6), (1.75, 1.85, 1.35)), k=0.3)
    for sx in (-1, 1):
        f.add(Box(P((sx * 1.7, -0.3, -0.4)), np.array([config.fdm_pick(0.3, 0.52), 0.85, 1.25]), 0.15, head_R @ rot_matrix(0, sx * 14, 0)), k=0.3)  # side wings
        f.add(Box(P((sx * 1.3, -0.9, -2.3)), np.array([config.fdm_pick(0.28, 0.5), 0.45, 1.2]), 0.12, head_R), k=0.2)  # lappets
        for j in range(config.fdm_pick(5, 0)):  # lappet stripes (resin only)
            f.sub(Box(P((sx * 1.3, -1.36, -1.5 - 0.42 * j)), np.array([0.34, 0.06, 0.06]), 0.0, head_R), k=0.02)
    for j in range(config.fdm_pick(6, 0)):
        f.sub(Box(P((0, -1.3 + 0.25 * j, 1.65 - 0.1 * j)), np.array([1.6, 0.05, 0.05]), 0.0, head_R), k=0.02)  # headcloth stripes (resin only)
    up = head_R @ np.array([0, 0, 1.0])
    cb = P((0, 0.2, 1.4))
    # the double crown: a jewelled circlet, the red crown's flat-topped cap with its rear spire and coil,
    # and the tall bulbous white crown rising out of it
    fw = head_R @ np.array([0, -1.0, 0])
    sd = head_R @ np.array([1.0, 0, 0])
    f.add(Band(cb, up, 1.62, 1.72, 0.3, side=sd), k=0.12)  # circlet
    for j in range(10):
        a = math.radians(-90 + 36 * j)
        f.add(Sphere(cb + (sd * math.cos(a) * 1.68 + fw * -math.sin(a) * 1.76) * 1.02, rf(0.27)), k=0.04)  # jewels
    f.add(Cone(cb + up * 0.2, cb + up * 1.6, 1.58, 1.52), k=0.15)  # red crown cap
    f.add(Box(cb - fw * 1.15 + up * 2.0, np.array([0.75, config.fdm_pick(0.35, 0.55), 1.35]), 0.2, head_R), k=0.2)  # its tall rear spire
    f.apply_ops(bezier_tube_ops(cb + fw * 0.6 + up * 1.3, cb + fw * 1.5 + up * 2.2, cb + fw * 1.1 + up * 2.9, rf(0.28), rf(0.3), n=8, k=0.06))  # the coil
    f.add(Sphere(cb + fw * 1.0 + up * 2.95, rf(0.34)), k=0.06)
    for j in range(9):  # the white crown: a tall bulb with a knob
        t = j / 8
        f.add(Sphere(cb + up * (1.6 + 2.4 * t), 1.2 * (1 - 0.5 * t ** 1.6)), k=0.4)
    f.add(Sphere(cb + up * 4.25, 0.72), k=0.3)
    # the uraeus: a rearing cobra on the brow, hood spread, with a jewel in the hood
    ub = cb + fw * 1.62 + up * 0.15
    f.apply_ops(bezier_tube_ops(ub - up * 0.2, ub + fw * 0.35 + up * 0.6, ub + fw * 0.2 + up * 1.35, rf(0.26), rf(0.26), n=6, k=0.05))
    f.add(Ellipsoid(ub + fw * 0.24 + up * 1.15, (0.62, config.fdm_pick(0.18, 0.5), 0.62), head_R), k=0.08)  # hood
    f.add(Ellipsoid(ub + fw * 0.4 + up * 1.85, (0.24, 0.34, 0.2), head_R), k=0.06)  # head
    f.add(Sphere(ub + fw * 0.42 + up * 1.15, rf(0.26)), k=0.03)
    # a plaited royal beard under the chin
    bt = P((0, -1.45, -2.25))
    bd = _n(head_R @ np.array([0, -0.35, -1.0]))
    f.add(Cone(bt, bt + bd * 2.1, rf(0.45), rf(0.38)), k=0.15)
    for j in range(5):
        f.add(Torus(bt + bd * (0.4 + 0.38 * j), bd, rf(0.42), rf(0.13)), k=0.03)
    f.add(Sphere(bt + bd * 2.15 + fw * 0.15, rf(0.36)), k=0.08)
    gold = []  # gold bands over the wrappings
    for sx in (-1, 1):
        A, Lg = arm[sx], leg[sx]
        gold.append((A[0] + (A[1] - A[0]) * 0.45, A[1] - A[0], 0.7 + 0.32))
        gold.append((Lg[0] + (Lg[1] - Lg[0]) * 0.32, Lg[1] - Lg[0], 1.06 + 0.32))
        gold.append((Lg[1] + (Lg[2] - Lg[1]) * 0.42, Lg[2] - Lg[1], 0.7 + 0.3))
    for c, ax, r in gold:
        f.add(Band(c, ax, r, r, 0.3), k=0.08)
        f.add(Torus(c, ax, r + 0.02, rf(0.16)), k=0.03)  # a bead line round its middle
    # belt and shendyt apron
    bax = _n(waist - pel)
    bc = pel + bax * 1.25
    f.add(Band(bc, bax, 2.75, 2.05, 0.45, side=(1, 0, 0)), k=0.12)
    f.add(Ellipsoid(bc + np.array([0, -2.1, 0]), (0.75, 0.3, 0.55)), k=0.1)  # clasp
    f.add(Ellipsoid(bc + np.array([0, -2.35, 0]), (0.42, 0.14, 0.3)), k=0.03)  # its cartouche
    ap0, ap1 = bc + np.array([0, -2.0, -0.4]), np.array([0.25, -3.4, Z(10.6)])
    ad = _n(ap1 - ap0)
    aR = np.stack([np.array([1.0, 0, 0]), _n(np.cross(ad, (1.0, 0, 0))), ad], 1)
    alen = np.linalg.norm(ap1 - ap0)
    f.add(Func(lambda X, Y, Z_, c0=ap0, R_=aR, L_=alen: (lambda q: np.maximum(np.maximum(np.abs(q[0]) - (1.1 + 0.45 * np.clip(q[2] / L_, 0, 1)), np.abs(q[1]) - config.fdm_pick(0.38, 0.55)), np.maximum(-q[2], q[2] - L_)))(
        ((X - c0[0]) * R_[0, 0] + (Y - c0[1]) * R_[1, 0] + (Z_ - c0[2]) * R_[2, 0],
         (X - c0[0]) * R_[0, 1] + (Y - c0[1]) * R_[1, 1] + (Z_ - c0[2]) * R_[2, 1],
         (X - c0[0]) * R_[0, 2] + (Y - c0[1]) * R_[1, 2] + (Z_ - c0[2]) * R_[2, 2])),
        np.minimum(ap0, ap1) - 2.5, np.maximum(ap0, ap1) + 2.5), k=0.15)
    an = -aR[:, 1]
    for j in range(config.fdm_pick(5, 0)):  # pleats (resin only: they cut most of the way through the apron)
        x = -0.8 + 0.4 * j
        f.sub(Cone(ap0 + np.array([x, 0, 0]) + an * 0.4 + ad * 0.5, ap1 + np.array([x * 1.35, 0, 0]) + an * 0.4 - ad * 0.3, 0.09), k=0.02)
    for j in range(3):  # bead tassels on its hem
        q = ap1 + np.array([-0.7 + 0.7 * j, 0, 0]) + an * 0.1
        f.add(Cone(q, q - ad * 0.9 + np.array([0, 0, -0.1]), rf(0.22)), k=0.04)
        f.add(Sphere(q - ad * 1.0, rf(0.3)), k=0.04)
    for sx in (-1, 1):  # banded wristlets
        w = arm[sx][2]
        e = arm[sx][1]
        f.add(Cone(w - (w - e) * 0.25, w - (w - e) * 0.08, 0.72, 0.68), k=0.1)
    # the scepter head: a sun disc held between two curving horns, bands down the shaft
    for j in range(3):
        f.add(Torus(sc1 - sax * (0.6 + 4.0 * j), sax, config.r_haft(0.4) + 0.08, rf(0.2)), k=0.03)
    disc = sc1 + sax * 2.1  # a flat sun disc set upright, facing forward, cradled between lyre horns
    dn = np.array([0, -1.0, 0])
    f.add(Cone(disc - dn * 0.3, disc + dn * 0.3, 1.3, 1.3), k=0.05)
    f.add(Torus(disc + dn * 0.3, dn, 1.12, rf(0.2)), k=0.03)  # raised rim
    f.add(Sphere(disc + dn * 0.32, rf(0.42)), k=0.08)  # central boss
    for sx in (-1, 1):
        f.apply_ops(bezier_tube_ops(sc1 + sax * 0.4, sc1 + np.array([sx * 2.2, 0, 0.6]), disc + np.array([sx * 1.55, 0, 0.9]), rf(0.36), rf(0.3), n=8, k=0.08))
        f.add(Cone(disc + np.array([sx * 1.55, 0, 0.9]), disc + np.array([sx * 1.3, 0, 1.6]), rf(0.3), _tip(0.12)), k=0.05)  # horn tips
    f.add(Cone(sc1 - sax * 0.1, sc1 + sax * 0.9, config.r_haft(0.4) + 0.05, 0.6), k=0.1)  # the socket under the horns
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    global HEAD_TOP
    tp = f.surface_point(head_c, (0, 0, 1))
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    m_fig = f.to_manifold()
    # ---- tomb floor
    gops = []
    jc = np.array([-6.4, -5.4, Z(1.15)])  # toppled canopic jar, mouth toward the front-left
    ja = _n(np.array([-0.8, -0.6, 0.05]))
    gops.append(("add", Cone(jc - ja * 1.6, jc + ja * 1.3, 0.95, 1.25), 0.6))
    gops.append(("add", Ellipsoid(jc, (1.3, 1.3, 1.3)), 0.6))
    if not config.FDM:  # open mouth (FDM: sealed, the lip would be too thin round it)
        gops.append(("sub", Cone(jc + ja * 1.0, jc + ja * 2.0, 0.6), 0.1))
    for z_ in config.fdm_pick((-0.9, 0.2), ()):  # grooves round the jar (resin only)
        gops.append(("sub", Torus(jc + ja * z_, ja, 1.28 + 0.1 * z_, 0.12), 0.02))
    lc = np.array([-8.4, -1.4, Z(0.9)])  # jackal-head lid, rolled aside
    gops.append(("add", Ellipsoid(lc, (0.9, 0.9, 0.75)), 0.0))
    gops.append(("add", Cone(lc + np.array([0, -0.3, 0.2]), lc + np.array([0.3, -1.7, 0.1]), 0.55, 0.22), 0.3))  # snout
    for sx in (-1, 1):
        gops.append(("add", Cone(lc + np.array([sx * 0.45, 0.1, 0.5]), lc + np.array([sx * 0.6, 0.2, 1.6]), config.fdm_pick(0.3, 0.55), _tip(config.fdm_pick(0.12, 0.45))), 0.1))
    # the open sarcophagus behind, its lid shoved aside and cracked
    cf, cyaw, cL = np.array([-5.0, 7.3, 0.0]), 10.0, 10.4  # the open anthropoid coffin behind him, feet to the left
    gops.append(("add", _coffin(cf, cyaw, cL, Z(-0.2), Z(2.6), hollow=(config.fdm_pick(0.6, 1.15), 0.7)), 0.0))
    cu = np.array([math.cos(math.radians(cyaw)), math.sin(math.radians(cyaw)), 0.0])
    cv = np.array([-cu[1], cu[0], 0.0])
    for k_ in range(4):  # carved bands round its sides
        u_ = 1.6 + 2.0 * k_
        w_ = float(_coffin_halfwidth(u_, cL))
        for sv in (-1, 1):
            q = cf + cu * u_ + cv * sv * (w_ + 0.02)
            gops.append(("sub", Box(np.array([q[0], q[1], Z(1.3)]), (0.12, 0.12, 1.0), 0.0, rot_matrix(0, 0, cyaw)), 0.02))
    # its lid, shoved off and lying on the floor at the right, head toward the front, the face carved on it
    lf, lyaw, lL = np.array([8.6, 6.0, 0.0]), -100.0, 9.0
    gops.append(("add", _coffin(lf, lyaw, lL, Z(-0.2), Z(0.85)), 0.0))
    lu = np.array([math.cos(math.radians(lyaw)), math.sin(math.radians(lyaw)), 0.0])
    lv = np.array([-lu[1], lu[0], 0.0])
    Lp = lambda u_, v_, z_: lf + lu * u_ + lv * v_ + np.array([0, 0, Z(0.85) + z_])  # noqa: E731
    lR = rot_matrix(0, 0, lyaw)
    gops += [("add", Ellipsoid(Lp(lL - 1.25, 0, 0.05), (0.95, 0.75, 0.38), lR), 0.15),  # the face
             ("sub", Sphere(Lp(lL - 1.05, -0.33, 0.38), 0.15), 0.03), ("sub", Sphere(Lp(lL - 1.05, 0.33, 0.38), 0.15), 0.03),  # eyes
             ("add", Ellipsoid(Lp(lL - 1.4, 0, 0.36), (0.32, 0.12, 0.12), lR), 0.05),  # nose
             ("add", Cone(Lp(lL - 2.0, 0, 0.15), Lp(lL - 2.8, 0, 0.1), 0.3, 0.24), 0.08)]  # beard
    for sv in (-1, 1):  # nemes lappets
        gops.append(("add", Box(Lp(lL - 2.0, sv * 1.05, 0.05), (1.1, 0.3, 0.2), 0.08, lR), 0.08))
    for j in range(3):  # bead collar arcs
        for a in np.linspace(-1.2, 1.2, 9):
            gops.append(("add", Sphere(Lp(lL - 3.1 - 0.42 * j - 0.5 * (1 - math.cos(a)), (1.0 + 0.2 * j) * math.sin(a), 0.05), 0.2), 0.04))
    for sv in (-1, 1):  # crossed arms holding crook and flail
        gops.append(("add", Cone(Lp(lL - 4.9, sv * 1.25, 0.05), Lp(lL - 4.1, -sv * 0.5, 0.15), 0.32, 0.3), 0.1))
        gops.append(("add", Cone(Lp(lL - 4.2, -sv * 0.5, 0.15), Lp(lL - 2.9, -sv * 0.9, 0.15), 0.18, 0.18), 0.05))
    gops.append(("sub", Cone(Lp(1.0, -1.6, 0.4), Lp(4.0, 1.4, 0.4), 0.14), 0.03))  # crack across the lid
    for c, r in (((-1.0, 10.0), 1.4), ((7.6, -4.6), 1.3), ((-8.0, 3.6), 1.1)):  # drifted sand
        gops.append(("add", Ellipsoid((c[0], c[1], Z(0.0)), (r * 1.4, r, 0.5)), 0.4))
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    base, _ = textured_base(D, "flagstone", seed=seed)
    return base + ground.to_manifold() + m_fig


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mummy_lord.py",
#  "items": [
#   {"id": "detail:mummy_lord", "name": "Mummy Lord", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 30.0, "preview": "dnd-minis/previews/detail/mummy_lord.jpg", "hp": 97, "armor_class": 17, "challenge": 15.0, "stat_block": "Mummy Lord (SRD 5.1)", "engraved": "HP 97",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "damage": ["bludgeoning", "necrotic"],
#     "environment": ["desert", "ruins", "shadowfell", "temple", "tomb"],
#     "features": ["crown", "glaring eye", "linen wraps", "long claws", "rotted mouth", "royal beard"],
#     "gear": ["bead collar", "canopic jar", "double crown", "gold bands", "nemes headcloth", "sarcophagus", "scarab pectoral", "scepter", "shendyt apron"],
#     "immunity": ["bludgeoning", "necrotic", "piercing", "poison", "slashing"],
#     "origin": ["egyptian"],
#     "pose": ["risen, claw reaching, scepter planted"],
#     "race": ["mummy lord"],
#     "role": ["tomb ruler"],
#     "vulnerability": ["fire"],
#     "weapons": ["claws", "curse", "scepter"]}}
#  ]}
# ///
