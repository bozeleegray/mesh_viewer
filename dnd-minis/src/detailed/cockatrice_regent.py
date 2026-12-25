"""Cockatrice Regent, Large, 50 mm base: the crowned elder of its kind, one foot on the warrior it has turned to stone.

The bird strides up onto its victim: the left leg is planted on the ground, the right foot is clamped over the
stone breastplate, and the head bends down on an S-curved neck with the beak agape. A triple comb stands up like
a crown over a heavy brow, with long wattles under the beak and a mantle of lanceolate hackles over the neck and
shoulders. Broad contour feathers are shingled over the body and thighs. Two leathery wings are raised high, each
with a muscled arm, a hooked thumb claw, four finger bones and two rows of covert feathers. Sickle feathers arch
over the root of a long scaled serpent tail, which sweeps round the left side of the base and ends in a raised
leaf-shaped barb. The tarsi have scutes, a long spur and jointed, clawed toes.

Base (earth): the petrified warrior has fallen backward and snapped at the thighs. The boots still stand where the
gaze met them, the torso lies in breastplate and open helmet with a crack across it, one hand thrown up to ward
off the beast, the shield fallen beside the other arm; broken stones lie about.

The Cockatrice Regent has no SRD stat block, so the base carries the name only. The sculpt is original; the feather,
scale and tube helpers come from `cockatrice`.

Conventions: millimetres, Z up, the figure faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Local, Noise3, OpList, Sphere, frame, rot_matrix
from detailed import cockatrice as ck
from detailed.canine import FlatCone, _tip
from detailed.cockatrice import _blade, _bump, _grad, _n, _plate, _rf, _seam
from detailed.kobold import catmull
from detailed.membrane import bezier, membrane_ops, polyline
from detailed.undead import Tube

META = {"name": "Cockatrice Regent", "diam": 50.0, "size": "L", "height": 44.0, "color": (150, 118, 84)}
TAGS = {"category": "monster", "race": "cockatrice", "creature_type": "monstrosity", "role": "monster",
        "weapons": ["beak", "talons"], "gear": ["petrified warrior", "shield"], "armor": "none",
        "features": ["beak", "crown comb", "wattles", "wings", "feathers", "serpent tail", "scales", "claws", "spurs"],
        "pose": "one foot on a petrified warrior, wings raised, beak agape"}
FIG_TOP = None


def _victim(f, H, rng):
    """The petrified warrior: a torso on its back, broken at the thighs, and the two boots still standing."""
    fp = config.fdm_pick
    a = _n(np.array([-0.97, 0.22, 0.05]))                      # waist to crown
    y = _n(np.array([0, 0, -1.0]) - a * -a[2])                 # the victim's back, facing the ground
    R = np.stack([np.cross(y, a), y, a], 1)                    # +x: its left side, toward the rear of the base
    L = Local(np.array([-3.4, -11.4, H + 2.7]), R)
    o = OpList()
    o.add(L.ell((0, 0, 1.4), (3.9, 2.7, 3.9)))                                           # breastplate
    o.add(L.ell((0, -0.7, 1.9), (3.1, 2.4, 2.9)), 0.4)
    o.add(L.ell((0, 0.1, -2.6), (3.0, 2.3, 2.6)), 0.5)                                   # waist
    o.add(L.cone((-1.5, 0.1, -4.4), (-1.9, 0.0, -7.2), 1.9, 1.7), 0.4)                  # thighs, snapped off
    o.add(L.cone((1.5, 0.1, -4.4), (1.8, 0.1, -6.4), 1.9, 1.75), 0.4)
    for z in (-3.0, -3.9):                                                                # belt
        o.add(Ellipsoid(L.p((0, 0, z)), (3.25, 2.55, 0.5), R), 0.05)
    o.add(L.box((0, -2.5, -3.45), (0.8, 0.4, 0.8), 0.15), 0.05)
    for x in (-2.0, -0.7, 0.7, 2.0):                                                     # tassets
        o.add(L.box((x, -1.95 + 0.12 * abs(x), -5.0), (0.55, 0.45, 1.1), 0.2), 0.05)
    o.add(L.cone((0, 0, 4.6), (0, 0, 6.0), 1.75, 1.6), 0.3)                              # gorget
    for sx in (-1, 1):                                                                     # lapped pauldrons
        for i, (d, r) in enumerate(((0.0, 1.95), (0.75, 1.75), (1.4, 1.5))):
            o.add(L.ell((sx * (3.9 + d), 0, 3.5 - 0.75 * d), (r, r * 1.05, r)), 0.04)
    # right arm thrown up, palm toward the beast
    sh, el, wr = L.p((-4.6, 0, 3.0)), np.array([-8.0, -18.0, H + 6.3]), np.array([-7.6, -16.6, H + 11.0])
    o.add(Cone(sh, el, 1.4, 1.2), 0.2)
    o.add(Cone(el, wr, 1.3, 0.95), 0.15)
    o.add(Cone(el + (wr - el) * 0.55, wr, 1.35, 1.45), 0.04)                              # gauntlet cuff
    up = _n(np.array([0.05, 0.25, 1.0]))
    palm = _n(np.array([0.5, 1.0, 0.0]) - up * 0.25)
    sd = np.cross(up, palm)
    c = wr + up * 1.3
    o.add(Ellipsoid(c, (1.15, 0.65, 1.3), np.stack([sd, palm, up], 1)), 0.2)
    for i, ang in enumerate((-32, -11, 10, 30)):
        d = _n(up * math.cos(math.radians(ang)) + sd * math.sin(math.radians(ang)))
        q0 = c + up * 0.65 + sd * (-0.8 + 0.53 * i)
        q1 = q0 + d * 1.35
        q2 = q1 + _n(d + palm * 0.7) * 1.1
        o.add(Cone(q0, q1, fp(0.42, 0.52), fp(0.4, 0.52)), 0.06)
        o.add(Cone(q1, q2, fp(0.4, 0.52), fp(0.34, 0.5)), 0.04)
    th = _n(sd * 1.0 + up * 0.35 + palm * 0.3)
    o.add(Cone(c - up * 0.4 + sd * 0.6, c - up * 0.3 + sd * 0.6 + th * 1.8, 0.5, fp(0.4, 0.52)), 0.08)
    # left arm slack along the ground, the round shield fallen beyond it
    sh2, el2, wr2 = L.p((4.6, 0, 3.0)), np.array([-10.6, -4.4, H + 1.4]), np.array([-13.6, -2.4, H + 1.3])
    o.add(Cone(sh2, el2, 1.4, 1.2), 0.2)
    o.add(Cone(el2, wr2, 1.25, 0.95), 0.15)
    o.add(Ellipsoid(wr2 + _n(wr2 - el2) * 1.0, (1.0, 1.1, 0.8)), 0.2)
    sc, Rs = np.array([-16.2, 2.4, H + 1.35]), rot_matrix(-12, 14, 0)
    S = Local(sc, Rs)
    o.add(S.ell((0, 0, -0.35), (4.6, 4.6, 1.15)), 0.0)
    for i in range(28):
        t0, t1 = 2 * math.pi * i / 28, 2 * math.pi * (i + 1) / 28
        o.add(S.cone((4.4 * math.cos(t0), 4.4 * math.sin(t0), 0), (4.4 * math.cos(t1), 4.4 * math.sin(t1), 0), 0.55), 0.03)
    o.add(S.ell((0, 0, 0.7), (1.35, 1.35, 0.95)), 0.08)
    for i in range(8):
        t = 2 * math.pi * (i + 0.5) / 8
        o.add(S.sphere((3.1 * math.cos(t), 3.1 * math.sin(t), 0.5), fp(0.36, 0.5)), 0.03)
    # head: open helmet, face turned up and to the front, mouth wide
    hz = _n(a + np.array([0, 0, 0.12]))
    hy = -_n(np.array([-0.1, -0.62, 0.8]) - hz * np.dot(np.array([-0.1, -0.62, 0.8]), hz))
    P = Local(L.p((0, -0.2, 7.9)) + np.array([0, 0, 0.35]), np.stack([np.cross(hy, hz), hy, hz], 1), 1.05)
    o.add(P.ell((0, 0.2, 0.3), (2.1, 2.2, 2.3)), 0.2)                                    # skull and helmet
    o.add(P.ell((0, -0.5, -0.5), (1.55, 1.75, 1.9)), 0.15)                               # face
    for i in range(12):                                                                    # helmet rim over the brow
        t0, t1 = math.radians(-105 + 210 * i / 12), math.radians(-105 + 210 * (i + 1) / 12)
        q = lambda t: (2.15 * math.sin(t), 0.1 - 2.25 * math.cos(t), 0.95 - 0.25 * (1 - math.cos(t)))  # noqa: E731
        o.add(P.cone(q(t0), q(t1), fp(0.36, 0.5)), 0.04)
    o.add(P.cone((0, -1.6, 2.0), (0, 1.8, 2.3), 0.4, 0.45), 0.08)                        # comb of the helmet
    o.add(P.cone((0, -2.1, 0.45), (0, -2.55, -0.35), 0.28, 0.42), 0.12)                 # nose
    o.add(P.ell((0, -1.75, -1.95), (0.75, 0.6, 0.5)), 0.2)                               # chin
    for sx in (-1, 1):
        o.add(P.ell((sx * 0.95, -1.6, -0.55), (0.55, 0.45, 0.45)), 0.2)                  # cheekbones
        o.sub(P.ell((sx * 0.72, -2.05, 0.2), (0.46, 0.35, 0.36)), 0.06)
        o.add(P.sphere((sx * 0.72, -1.72, 0.2), fp(0.3, 0.32)), 0.02)
    o.sub(P.ell((0, -2.2, -1.2), (0.55, 0.75, 0.6)), 0.05)
    # the boots, still standing where the gaze met them
    stumps = []
    for bx, by, top, yaw in ((7.6, -15.2, 6.6, -8.0), (8.4, -10.4, 5.2, 12.0)):
        B = Local(np.array([bx, by, H]), rot_matrix(0, 0, yaw))
        o.add(B.cone((0, 0, 1.0), (-0.25, 0, top), 1.3, 1.75), 0.1)
        o.add(B.ell((1.5, 0, 0.75), (2.4, 1.25, 1.05)), 0.4)
        o.add(B.box((1.0, 0, 0.2), (2.6, 1.35, 0.35), 0.2), 0.05)
        o.add(B.ell((-0.2, 0, top - 1.6), (1.95, 1.95, 0.5)), 0.05)                      # turned-down cuff
        stumps.append(B.p((-0.25, 0, top + 1.0)))
    f.apply_ops(o.ops)
    # broken faces: jagged cuts at the boots and thighs, a crack over the breastplate
    o = OpList()
    for c in stumps:
        o.sub(Box(c + (0, 0, 1.0), (3.4, 3.4, 1.5), 0.0, rot_matrix(rng.uniform(-16, 16), rng.uniform(8, 20), 0)), 0.0)
        for _ in range(5):
            o.sub(Box(c + np.array([rng.uniform(-1.3, 1.3), rng.uniform(-1.3, 1.3), -0.3]), (0.75, 0.75, 0.8), 0.0,
                      rot_matrix(*rng.uniform(-50, 50, 3))), 0.0)
    for x, z in ((-1.9, -8.1), (1.8, -7.3)):
        o.sub(L.box((x, 0, z - 0.9), (2.4, 3.0, 1.3), 0.0, rot_matrix(rng.uniform(-18, 18), rng.uniform(-18, 18), 0)), 0.0)
        for _ in range(4):
            o.sub(L.box((x + rng.uniform(-1.2, 1.2), rng.uniform(-1.3, 1.0), z + 0.7), (0.7, 0.7, 0.7), 0.0,
                        rot_matrix(*rng.uniform(-50, 50, 3))), 0.0)
    f.apply_ops(o.ops)
    o = OpList()
    for path in (((-3.4, 0.2), (-2.3, -0.5), (-1.6, -1.5), (-0.4, -1.8), (0.7, -2.6), (1.9, -2.4)),
                 ((-1.6, -1.5), (-1.9, -2.6), (-1.2, -3.3)), ((0.7, 4.0), (1.4, 2.9), (1.2, 1.7), (2.3, 0.6))):
        pts = [f.surface_point(L.p((x, 0, z)), -R[:, 1], 6.0) for x, z in path]
        for p0, p1 in zip(pts[:-1], pts[1:]):
            if p0 is not None and p1 is not None:
                o.sub(Cone(p0, p1, fp(0.2, 0.28)), 0.03)
    f.apply_ops(o.ops)


def _wing(sx, H):
    """One wing raised high (sx = +1 left, -1 right). Returns (ops, arm points, membrane normal, finger tips)."""
    rh = config.r_haft
    z = lambda x, y, zz: np.array([sx * x, y, H + zz])  # noqa: E731
    sh, el, wr = z(3.4, 0.5, 23.6), z(8.2, 4.6, 29.2), z(12.2, 1.6, 36.4)
    tips = [z(16.4, -4.2, 43.4), z(20.4, -0.4, 39.6), z(21.0, 4.8, 32.6), z(17.2, 9.4, 25.2)]
    digits = [bezier(wr, (wr + tp) / 2 + np.array([0, 1.0, 0.9 - 0.25 * i]), tp) for i, tp in enumerate(tips)]
    t = config.fdm_pick(1.0, 1.25)
    hint = (0, 1.0, -0.3)
    bo = OpList()
    arm = catmull([sh, 0.5 * (sh + el) + np.array([0, 0.1, 0.4]), el, 0.5 * (el + wr) + np.array([0, 0.2, 0.2]), wr], 7)

    def arm_r(u):
        base = 2.1 - 1.95 * u if u < 0.5 else 1.125 - 0.45 * (u - 0.5)
        return base + 0.3 * _bump(u, 0.5, 0.06) + 0.25 * _bump(u, 1.0, 0.05) + 0.3 * _bump(u, 0.66, 0.09)
    _seam(bo, arm, arm_r, 0.8)
    _seam(bo, catmull([wr, wr + np.array([sx * 0.2, -2.0, 1.3]), wr + np.array([sx * 0.4, -3.1, 1.3]),
                       wr + np.array([sx * 0.5, -3.7, 0.4])], 6),
          lambda u: 0.8 + (_tip(0.16) - 0.8) * u ** 1.3, 0.15)                             # thumb claw
    for i, dg in enumerate(digits):
        _seam(bo, [dg(u) for u in np.linspace(0, 1.03, 25)],
              lambda u, r0=0.85 - 0.05 * i: max(rh(0.45), r0 * (1 - 0.5 * u)) + 0.14 * _bump(u, 0.42, 0.045)
              + 0.1 * _bump(u, 0.74, 0.035), 0.08)
    ops = list(bo.ops)
    ops += membrane_ops(polyline([sh, wr]), polyline([sh, el, wr]), t, nu=8, nv=4, sag=0.4, hint=hint, closed=True)
    for a in range(3):
        ops += membrane_ops(digits[a], digits[a + 1], t, nu=14, nv=7, scallop=0.24, sag=1.3, hint=hint, k=0.06)
    ops += membrane_ops(polyline([sh, el, wr, tips[3]]), polyline([sh, z(3.6, 4.6, 20.4), z(3.2, 8.6, 18.2)]), t,
                        nu=15, nv=8, scallop=0.2, sag=1.4, hint=hint, k=0.06)
    nrm = _n(np.cross(el - sh, tips[3] - sh))
    if nrm @ np.array(hint) < 0:
        nrm = -nrm
    return ops, (sh, el, wr), nrm, tips


def _leg(f, sx, H, hip, knee, hock, ankle, yaw):
    """Thigh, tarsus and spur, then a foot whose toes settle on whatever lies under them. Returns the joints."""
    rh = config.r_haft
    ops = OpList()
    mid = 0.5 * (hip + knee)
    ax = _n(knee - hip)
    ops.add(Ellipsoid(mid, (2.7, 3.0, np.linalg.norm(knee - hip) / 2 + 2.3), np.stack(frame(ax), 1)), 1.0)
    ops.add(Cone(knee, knee + (hock - knee) * 0.75, 2.6, 1.35), 1.0)                      # drumstick
    tp = catmull([knee + (hock - knee) * 0.6, hock, hock + (ankle - hock) * 0.5, ankle], 6)
    _seam(ops, tp, lambda u: 1.3 - 0.3 * u + 0.25 * _bump(u, 0.3, 0.08) + 0.15 * _bump(u, 1.0, 0.07), 0.3)
    dn = _n(ankle - hock)
    back = _n(np.array([0, 1.0, 0]) - dn * dn[1])
    s0 = hock + (ankle - hock) * 0.62 + back * 0.5
    _seam(ops, catmull([s0, s0 + back * 1.3 - dn * 0.1, s0 + back * 2.3 - dn * 0.8, s0 + back * 2.7 - dn * 1.9], 5),
          lambda u: 0.72 + (_tip(0.14) - 0.72) * u, 0.12)                                    # spur
    f0 = f.d.copy()                                                                         # what the foot stands on
    probe = Field.__new__(Field)
    probe.h, probe.lo, probe.n, probe.d = f.h, f.lo, f.n, f0

    def top(p):
        q = probe.surface_point(np.array([p[0], p[1], H + 0.3]), (0, 0, 1), ankle[2] - H + 0.6)
        return q[2] if q is not None else H + 0.15
    for a, lens in ((-34, (2.0, 1.8)), (0, (2.0, 1.8, 1.5)), (34, (2.0, 1.8)), (178, (1.7, 0.9))):
        ang = math.radians(-90 + a + yaw)
        d = np.array([math.cos(ang), math.sin(ang), 0.0])
        pts, p = [ankle], ankle
        for L in lens:
            p = p + d * L
            p = np.array([p[0], p[1], max(top(p) + 0.45, pts[-1][2] - 1.5)])
            pts.append(p)
        c1 = p + d * 1.0 + np.array([0, 0, 0.35])
        c2 = c1 + d * 0.9
        c2[2] = max(top(c2) + 0.05, c1[2] - 1.4)
        line = catmull(pts + [c1, c2], 6)
        s = np.r_[0.0, np.cumsum(np.linalg.norm(np.diff(line, axis=0), axis=1))]
        uj = [float(s[6 * i] / s[-1]) for i in range(1, len(pts))]
        uc = uj[-1]

        def toe_r(u):
            if u <= uc:
                return 0.98 - 0.2 * u / uc + sum(0.14 * _bump(u, j, 0.04) for j in uj)
            return rh(0.72) + (_tip(0.14) - rh(0.72)) * ((u - uc) / (1 - uc)) ** 0.9
        _seam(ops, line, toe_r, 0.1)
        for q in pts[1:]:
            ops.add(Ellipsoid(q - np.array([0, 0, 0.4]), (0.8, 0.85, 0.5)), 0.15)           # digital pad
    f.apply_ops(ops.ops)
    return hip, knee, hock, ankle


def build(seed=1115):
    global FIG_TOP
    rng = np.random.default_rng(seed)
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.16, 0.162))
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 46.0), h)
    T = ck.T_PLATE = config.fdm_pick(0.85, 1.15)
    fp = config.fdm_pick
    V = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    down, back = np.array([0, 0, -1.0]), np.array([0, 1.0, 0])

    _victim(f, H, rng)

    # ---- body, breast, neck, head
    ops = OpList()
    rump, breast = V(0, 9.2, 16.6), V(0, -3.6, 22.0)
    ops.add(Ellipsoid(V(0, 2.6, 19.4), (5.2, 8.2, 5.6), rot_matrix(-24, 0, 0)))
    ops.add(Ellipsoid(breast, (4.7, 4.3, 5.2), rot_matrix(-12, 0, 0)), 1.4)
    ops.add(Ellipsoid(rump, (3.6, 3.4, 3.4)), 1.4)
    neck = catmull([V(0, -3.0, 23.6), V(-0.1, -6.8, 27.6), V(-0.3, -6.9, 31.8), V(-0.6, -9.4, 35.2)], 6)
    _seam(ops, neck, lambda u: 4.0 - 2.0 * u ** 0.8, 1.2)
    hc = V(-0.8, -11.4, 36.0)
    hd = _n(np.array([-0.12, -1.0, -0.42]))
    hs = _n(np.cross((0, 0, 1.0), -hd))                                                      # the head's left
    hs = hs if hs[0] > 0 else -hs
    hu = np.cross(hs, -hd)
    hu = hu if hu[2] > 0 else -hu
    Rh = np.stack([hs, hd, hu], 1)
    if np.linalg.det(Rh) < 0:
        Rh = Rh * np.array([-1.0, 1.0, 1.0])
    W = lambda x, y, z: hc + hs * x + hd * y + hu * z  # noqa: E731  (left, forward, up)
    ops.add(Ellipsoid(hc, (2.45, 3.1, 2.35), Rh), 0.8)
    ops.add(Ellipsoid(W(0, 1.7, -0.2), (1.9, 1.9, 1.75), Rh), 0.5)
    f.apply_ops(ops.ops)

    legs = [_leg(f, 1, H, V(3.4, 2.6, 17.0), V(4.4, 0.2, 13.4), V(4.7, 5.6, 7.6), V(4.9, 1.6, 1.4), 8.0),
            _leg(f, -1, H, V(-3.4, 1.2, 18.0), V(-4.6, -3.8, 16.2), V(-4.8, -2.2, 10.4), V(-4.6, -8.6, 6.9), -6.0)]

    # ---- serpent tail round the left side of the base
    tail = catmull([V(0, 9.4, 15.6), V(0.8, 14.4, 10.4), V(3.4, 18.2, 4.8), V(8.2, 18.6, 2.3), V(14.0, 14.6, 2.0),
                    V(17.9, 8.6, 1.9), V(18.9, 1.6, 1.8), V(18.0, -4.6, 1.9), V(16.2, -8.8, 3.6), V(16.4, -11.0, 7.4)], 8)
    n = len(tail)
    rad = [3.3 - 2.55 * (i / (n - 1)) ** 0.85 for i in range(n)]
    ops = OpList()
    ops.add(Tube(np.asarray(tail, float), rad), 0.6)
    tdir = _n(tail[-1] - tail[-3])
    _blade(ops, [tail[-1] + tdir * q for q in (-0.5, 1.0, 2.6, 4.4)], [rad[-1], 1.9, 1.15, _tip(0.18)], fp(0.95, 1.2),
           _n(np.array([0.5, -1.0, 0.0])), k=0.15)
    f.apply_ops(ops.ops)
    ops, ridge = OpList(), []
    acc = 0.0
    last, row = 0, 0
    for i in range(3, n - 2):
        acc += float(np.linalg.norm(tail[i] - tail[i - 1]))
        w = max(0.36 * rad[i], fp(0.52, 0.62))
        ax = _n(tail[i + 1] - tail[i - 1])
        up = _n(np.array([0, 0, 1.0]) - ax * ax[2])
        p = f.surface_point(tail[i], up, rad[i] + 1.5)
        if p is not None:
            ridge.append((p, up, rad[i]))
        if acc - last < 1.15 * w:
            continue
        last, row = acc, row + 1
        u, v, _ = frame(ax)
        m = max(7, int(round(2 * math.pi * rad[i] / (1.55 * w))))
        for j in range(m):
            an = 2 * math.pi * (j + 0.5 * (row % 2)) / m
            d = _n(u * math.cos(an) + v * math.sin(an))
            p = f.surface_point(tail[i], d, rad[i] + 1.0)
            if p is None or p[2] < H + 0.5:
                continue
            _plate(ops, p, d, ax, 2.1 * w + 0.4, 0.55 * w, 0.95 * w, lift=0.08)
    f.apply_ops(ops.ops)
    ops = OpList()
    for i in range(0, len(ridge) - 3, 3):                                                   # low spines on the ridge
        p, up, r = ridge[i]
        ax = _n(ridge[i + 2][0] - p)
        ops.add(FlatCone(p - up * 0.4, p + up * (0.35 + 0.42 * r) + ax * (0.5 + 0.3 * r), 0.5 + 0.22 * r, fp(0.3, 0.55),
                         fp(0.8, 1.1), side=ax, rr=0.25), 0.12)
    f.apply_ops(ops.ops)

    # ---- scutes on the tarsi
    if not config.FDM:
        ops = OpList()
        for _hip, _knee, hock, ankle in legs:
            ax = _n(ankle - hock)
            fwd = _n(np.cross(ax, (1.0, 0, 0)))                                              # front of the shank, also when it slants
            sd = np.cross(ax, fwd)
            for t in np.linspace(0.06, 0.88, 9):
                o = hock + (ankle - hock) * t
                ring = [p for p in (f.surface_point(o, _n(fwd * math.cos(a) + sd * math.sin(a)), 1.9)
                                    for a in np.linspace(-1.4, 1.4, 9)) if p is not None]
                for p0, p1 in zip(ring[:-1], ring[1:]):
                    if np.linalg.norm(p1 - p0) < 1.0:
                        ops.sub(Cone(p0, p1, 0.17), 0.04)
        f.apply_ops(ops.ops)

    # ---- contour feathers: rings about the body axis, lapping back toward the tail
    ops = OpList()
    a0, a1 = rump + (0, 1.0, 0.0), breast + (0, -0.8, 0.6)
    axb = _n(a0 - a1)
    u, v, _ = frame(axb)
    nr = 13 if not config.FDM else 11
    for i in range(nr):
        o = a1 + (a0 - a1) * i / (nr - 1)
        prev = f.surface_point(o, u, 9.0)
        rr = np.linalg.norm(prev - o) if prev is not None else 4.5
        m = int(round(2 * math.pi * rr / fp(2.05, 2.4)))
        for j in range(m):
            an = 2 * math.pi * (j + 0.5 * (i % 2)) / m + rng.uniform(-0.03, 0.03)
            d = u * math.cos(an) + v * math.sin(an)
            p = f.surface_point(o, d, 8.0)
            if p is None:
                continue
            sc = rng.uniform(0.92, 1.08) * fp(1.0, 1.12)
            _plate(ops, p, _grad(f, p), _n(axb + down * 0.35 + rng.normal(0, 0.05, 3)), 2.7 * sc, 0.6 * sc, 1.3 * sc,
                   lift=0.12, rr=0.25, sink=0.4)
    # breast front: rows running down from the throat
    for zi, z in enumerate(np.arange(17.4, 24.4, 1.25)):
        for j in range(9):
            an = (j - 4 + 0.5 * (zi % 2)) * 0.32
            p = f.surface_point(V(0, -2.2, z), np.array([math.sin(an), -math.cos(an), 0.0]), 8.0)
            if p is not None:
                sc = rng.uniform(0.92, 1.08) * fp(1.0, 1.12)
                _plate(ops, p, _grad(f, p), down + back * 0.25, 2.5 * sc, 0.6 * sc, 1.2 * sc, lift=0.12, rr=0.25, sink=0.4)
    # thigh feathers, down to the hock
    for hip, knee, hock, _a in legs:
        path = [hip - (knee - hip) * 0.1, hip + (knee - hip) * 0.45, hip + (knee - hip) * 0.95] + [knee + (hock - knee) * q for q in (0.2, 0.4, 0.58, 0.74)]
        for zi, o in enumerate(path):
            ax = _n(hock - knee) if zi > 2 else _n(_n(hock - knee) + _n(knee - hip) * 0.4)
            uu, vv, _ = frame(ax)
            m = 11 if zi < 4 else 9 if zi < 6 else 7
            for j in range(m):
                an = 2 * math.pi * (j + 0.5 * (zi % 2)) / m
                d = uu * math.cos(an) + vv * math.sin(an)
                p = f.surface_point(o, d, 5.4)
                if p is not None and p[0] * hip[0] > 0:
                    sc = fp(1.0, 1.1) * (1.0 if zi < 5 else 0.8)
                    _plate(ops, p, _grad(f, p), ax, 2.4 * sc, 0.55 * sc, 1.1 * sc, lift=0.1, rr=0.25, sink=0.4)
    f.apply_ops(ops.ops)

    # ---- hackles: a mantle of long pointed feathers down the neck
    ops = OpList()
    for i in range(1, len(neck) - 1, 2):
        q = i / (len(neck) - 1)
        ax = _n(neck[i + 1] - neck[i - 1])
        u, v, _ = frame(ax)
        m = int(round(19 - 5 * q))
        for j in range(m):
            an = 2 * math.pi * (j + 0.5 * ((i // 2) % 2)) / m
            d = u * math.cos(an) + v * math.sin(an)
            p = f.surface_point(neck[i], d, 5.5)
            if p is None:
                continue
            nrm = _grad(f, p)
            fl = -ax + down * 0.25 + rng.normal(0, 0.05, 3)
            fl = _n(fl - nrm * (fl @ nrm))
            L = rng.uniform(4.2, 5.2) * (1.0 - 0.25 * q)
            side = np.cross(nrm, fl)
            wd = fp(0.72, 0.85) * (1.0 - 0.15 * q)
            c0, c1, c2 = p - fl * 0.8 - nrm * 0.45, p + fl * L * 0.5 + nrm * 0.05, p + fl * L * 0.88 + nrm * 0.28
            ops.add(FlatCone(c0, c1, 0.6 * wd, wd, T, side=side, rr=0.25 * T), 0.04)
            ops.add(FlatCone(c1, c2, wd, _rf(0.26), T, side=side, rr=0.25 * T), 0.03)
    f.apply_ops(ops.ops)

    # ---- sickle feathers over the root of the tail
    ops = OpList()
    root = rump + np.array([0, 0.8, 1.6])
    for ax_, ay, az, w in ((-2.6, 8.4, 9.2, 1.2), (-0.9, 10.4, 11.4, 1.35), (0.9, 9.8, 10.2, 1.3), (2.6, 8.0, 8.0, 1.2),
                           (-3.2, 6.6, 5.2, 1.1), (3.2, 6.4, 4.6, 1.1), (-1.6, 7.4, 6.6, 1.15), (1.6, 7.2, 5.8, 1.15), (0, 6.6, 3.6, 1.1)):
        path = catmull([root + np.array([ax_ * 0.35, -1.6, -0.6]), root + np.array([ax_ * 0.8, ay * 0.5, az]),
                        root + np.array([ax_ * 1.35, ay, az * 0.42])], 10)
        k = len(path)
        ws = [_rf(w * math.sin(math.pi * min(1.0, 0.22 + 0.76 * i / (k - 1)))) for i in range(k)]
        _blade(ops, path, ws, fp(0.9, 1.15), _n(np.array([1.0, 0.0, -0.12 * ax_])), k=0.05)
    f.apply_ops(ops.ops)

    # ---- wings with covert feathers over the arm
    for sx in (-1, 1):
        wops, (sh, el, wr), nrm, tips = _wing(sx, H)
        f.apply_ops(wops)
        ops = OpList()
        trail = _n(tips[3] - wr)
        for off, L, w, m, sh_ in ((1.7, 3.3, 0.95, 13, 0.5), (0.5, 2.5, 0.8, 14, 0.0)):
            for j in range(m):
                t = 0.1 + 0.86 * (j + sh_) / m
                p = sh + (el - sh) * t * 2 if t < 0.5 else el + (wr - el) * (t - 0.5) * 2
                fl = _n(trail + down * 0.25)
                for face in (1, -1):
                    q = p + fl * off + nrm * face * 1.6
                    s = f.surface_point(p + fl * off, nrm * face, 3.0)
                    q = s if s is not None else p + fl * off + nrm * face * 0.4
                    _plate(ops, q, nrm * face, fl, L * (1.05 - 0.2 * t), 0.7 * w, w, lift=0.05, rr=0.25, sink=0.35)
        f.apply_ops(ops.ops)

    # ---- head: hooked beak agape, tongue, brow, eyes, triple comb, wattles
    ops = OpList()
    upper = bezier(W(0, 2.6, 0.45), W(0, 5.6, 0.95), W(0, 6.3, -1.75))
    ax_r = [np.interp(u, (0, 0.5, 0.85, 1), (1.45, 1.0, 0.55, _tip(0.2))) for u in np.linspace(0, 1, 15)]
    for q0, q1, r0, r1 in zip([upper(u) for u in np.linspace(0, 1, 15)][:-1], [upper(u) for u in np.linspace(0, 1, 15)][1:], ax_r, ax_r[1:]):
        ops.add(Cone(q0, q1, r0, r1), 0.1)
    ld = _n(hd - hu * 0.72)
    lb = W(0, 1.9, -1.1)
    lower = bezier(lb, lb + ld * 2.4 - hu * 0.15, lb + ld * 3.9 + hu * 0.55)
    _seam(ops, [lower(u) for u in np.linspace(0, 1, 9)], lambda u: 1.15 + (_tip(0.3) - 1.15) * u ** 1.2, 0.3)
    tg = catmull([W(0, 2.2, -0.75), W(0, 3.6, -1.35), W(0.15, 4.7, -1.45), W(0.3, 5.3, -1.0)], 5)
    _seam(ops, tg, lambda u: fp(0.5, 0.58) - 0.12 * u, 0.1)
    # comb: a tall serrated middle blade and a splayed, lower one on each side: a crown
    tc = fp(0.95, 1.2)
    for x, tilt, hm in ((0.0, 0.0, 1.0), (1.35, 0.42, 0.62), (-1.35, -0.42, 0.62)):
        cu = _n(hu + hs * tilt)
        cn = _n(np.cross(cu, hd))
        crown = bezier(W(x * 0.7, 2.5, 1.35), W(x, 0.4, 2.7 - 0.35 * abs(x)), W(x * 0.9, -2.5, 1.35))
        _blade(ops, [crown(u) for u in np.linspace(0, 1, 8)], [0.7, 0.95, 1.05, 1.1, 1.05, 1.0, 0.9, 0.7], tc, cn, k=0.12)
        for i, t in enumerate(np.linspace(0.08, 0.95, 5)):
            b = crown(t) + cu * 0.2
            g = hm * (2.4 + 2.2 * math.sin(math.pi * (0.2 + 0.66 * t)))
            m1 = b + cu * g * 0.6 - hd * (0.15 + 0.5 * t)
            _blade(ops, [b, m1, b + cu * g - hd * (0.3 + 1.3 * t)], [0.68, 0.62, _tip(0.2)], tc, cn, k=0.08)
    eyes = []
    for sx in (-1, 1):
        Rw = Rh @ rot_matrix(-10, sx * 8, 0)
        ops.add(Ellipsoid(W(sx * 0.75, 1.9, -2.7), (fp(0.6, 0.7), 0.85, 1.3), Rw), 0.35)      # wattles
        ops.add(Ellipsoid(W(sx * 0.9, 1.8, -4.1), (fp(0.7, 0.75), 1.05, 1.15), Rw), 0.5)
        ops.add(Ellipsoid(W(sx * 2.15, -0.1, -1.0), (0.45, 0.8, 0.8), Rh), 0.2)               # earlobe
        e = W(sx * 1.75, 1.35, 0.55)
        eyes.append((sx, e))
        ops.sub(Sphere(e + hs * sx * 0.45 + hd * 0.2, 0.95), 0.15)                              # socket
        ops.add(Sphere(e, 0.78), 0.03)
        ops.add(Cone(W(sx * 2.25, -0.4, 1.75), W(sx * 1.35, 2.9, 1.1), 0.5, 0.42), 0.15)        # scowling brow
        ops.add(Cone(W(sx * 2.15, 0.2, -0.2), W(sx * 1.5, 2.3, -0.3), 0.34, 0.32), 0.15)        # lower lid
        ops.sub(Ellipsoid(W(sx * 0.95, 3.7, 0.95), (0.35, 0.5, 0.24), Rh), 0.06)                # nostril
    f.apply_ops(ops.ops)
    ops = OpList()
    for sx, e in eyes:
        d = _n(hs * sx * 0.85 + hd * 0.5)
        ops.sub(Ellipsoid(e + d * 0.82, (0.3, 0.26, 0.42), Rh), 0.03)                           # pupil
    f.apply_ops(ops.ops)

    # ---- loose stone about the base
    n3 = Noise3(1.4, seed + 2)
    ops = OpList()
    for x, y, r in ((3.6, -12.6, 1.0), (3.0, -15.6, 0.7), (4.6, -9.6, 0.8), (12.4, -16.0, 0.7), (-17.6, -9.6, 1.0), (-14.0, 9.0, 1.7),
                    (-11.6, 11.4, 1.0), (-7.6, 16.6, 1.3), (10.8, 5.0, 1.2), (12.2, 2.6, 0.7), (-3.0, 20.0, 0.8), (-2.0, -19.6, 0.9),
                    (2.6, -20.4, 0.6), (-9.4, 3.4, 0.7), (10.0, -4.6, 0.8)):
        b = Box((x, y, H + 0.3 * r), (1.15 * r, 0.9 * r, 0.75 * r), 0.25 * r, rot_matrix(*(rng.uniform(-25, 25, 2)), rng.uniform(0, 180)))
        ops.add(Displace(b, lambda X, Y, Z: 0.12 * n3(X, Y, Z), 0.12), 0.1)
    f.apply_ops(ops.ops)

    f.fill_voids()
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    base, _ = textured_base(D, "earth", seed=seed)
    out = base + f.to_manifold()
    tp = f.surface_point(hc, hu, 12.0)
    FIG_TOP = float(tp[2] - H) if tp is not None else out.bounding_box()[5] - H
    return out


def measure_height(m):
    """Top of the comb above the base (the raised wings are higher)."""
    return FIG_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/cockatrice_regent.py",
#  "items": [
#   {"id": "detail:cockatrice_regent", "name": "Cockatrice Regent", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 44.0, "preview": "dnd-minis/previews/detail/cockatrice_regent.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["desert", "forest", "grassland", "hills", "jungle", "mountain", "ruins", "swamp"],
#     "features": ["beak", "claws", "crown comb", "feathers", "scales", "serpent tail", "spurs", "wattles", "wings"],
#     "gear": ["petrified warrior", "shield"],
#     "pose": ["one foot on a petrified warrior, wings raised, beak agape"],
#     "race": ["cockatrice"],
#     "role": ["monster"],
#     "weapons": ["beak", "talons"]}}
#  ]}
# ///
