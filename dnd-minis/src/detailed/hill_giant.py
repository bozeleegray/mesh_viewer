"""Hill Giant, Huge, on the 50 mm Large base (#1138): a fat, dull-witted glutton lumbering through a farm he has just
flattened, an uprooted tree over his right shoulder and a stolen haunch, already bitten into, in his left fist.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`): short bowed legs, long arms, a round
back and a small head set low between the shoulders, with the fat laid over it.
- Belly, chest, flanks and back in sagging rolls, with creases, a navel, warts, old scars and stretch marks (resin).
- Head: low brow, small eyes, bulb of a nose, jowls and a double chin, an open, slack mouth with a few stub teeth in a
  heavy underjaw, big ears and lank strands of hair.
- Club: a young tree torn out by the roots, bark, lopped branches, a root plate with clods of earth; it lies on a
  folded pelt on his shoulder, and the hands are the Ogre's (`ogre.grip_ops`).
- Dress: a kilt of hide lappets with crude stitches, a rope belt under the belly with a looted cooking pot.

Base (trampled earth): a fence he walked through, one rail under his front foot, pumpkins (one squashed), a cask on its
side, gnawed ribs and a dropped pitchfork, all at human size for scale.

FDM: thicker hems, strands, staves and tines; the finest skin marks left out.

Name, size and hit points from SRD 5.2 (CC-BY-4.0); original sculpt.

Conventions: millimeters, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise2, Noise3, OpList, Sphere, frame, rot_matrix
from detailed.canine import _n
from detailed.folk import Torus, bare_foot_ops
from detailed.ghoul import _flap
from detailed.human import arm_ops, leg_ops, solve_pose, torso_ops
from detailed.ogre import grip_ops
from detailed.undead import Tube, spline

META = {"name": "Hill Giant", "diam": 50.0, "size": "L", "height": 40.0, "color": (186, 160, 132)}
TAGS = {"category": "monster", "race": "hill giant", "creature_type": "giant", "role": "brute",
        "weapons": ["tree club"], "gear": ["hide kilt", "rope belt", "cooking pot", "stolen haunch"], "armor": "none",
        "features": ["huge belly", "uprooted tree", "lank hair", "broken fence", "pumpkins", "cask", "pitchfork"],
        "pose": "lumbering forward, tree over his right shoulder, haunch of meat in his left fist"}
HEAD_TOP = None
UP = np.array([0, 0, 1.0])


def build(seed=1138):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp, fdm = config.fdm_pick, config.FDM
    h = config.vox(0.165)
    Z = lambda z: H + z  # noqa: E731
    G = H + 0.15
    rng = np.random.default_rng(seed)
    nz = Noise3(1.0, seed)
    f = Field((-R - 0.5, -R - 0.5, H - 0.7), (R + 0.5, R + 0.5, Z(60.0)), h)
    lump = lambda X, Y, Zz: 0.16 * nz(X * 0.7, Y * 0.7, Zz * 0.7) + 0.06 * nz(X * 2.2, Y * 2.2, Zz * 2.2)  # noqa: E731

    # ---- pose: a heavy step onto his left foot
    club_c = np.array([-9.6, -10.2, Z(27.2)])      # right grip
    ham_c = np.array([10.6, -10.6, Z(23.2)])       # left grip
    pose = dict(scale=1.5, pelvis=(0.4, 1.8, Z(19.2)), pelvis_rot=(4, 0, 6), chest_rot=(17, 3, -8),
                head_rot=(-12, -3, 12), head_scale=1.02, span_mul=1.24, arm_mul=1.17, leg_mul=0.86, torso_mul=1.08,
                ankle={-1: (-7.6, 6.2, Z(2.9)), 1: (7.0, -4.6, Z(3.5))},
                knee_pole={-1: (-0.7, -1.0, 0.0), 1: (0.6, -1.0, 0.1)}, toe={-1: (-0.6, -1, 0), 1: (0.35, -1, 0)},
                hand={-1: club_c + _n((-0.5, 0.55, -0.7)) * 2.6, 1: ham_c + _n((0.5, 0.75, -0.3)) * 1.9},
                elbow_pole={-1: (-1.0, 0.25, -0.75), 1: (1.0, 0.4, -0.7)})
    J = solve_pose(pose)
    s, hs, Rc, Rp, Rh = J["s"], J["hs"], J["Rc"], J["Rp"], J["Rh"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    P = lambda q: J["head"] + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    E = lambda q, r, M=None: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh if M is None else Rh @ M)  # noqa: E731
    Ec = lambda q, r, M=None: Ellipsoid(Pc(q), np.asarray(r, float) * s, Rc if M is None else Rc @ M)  # noqa: E731
    Ep = lambda q, r, M=None: Ellipsoid(Pp(q), np.asarray(r, float) * s, Rp if M is None else Rp @ M)  # noqa: E731

    # ---- body, in its own field, so that creases and marks are placed on bare skin
    b = Field(f.lo, f.lo + f.h * (np.array(f.d.shape) - 1), h)
    b.d = np.full(f.d.shape, 1.0e3, np.float32)
    o = OpList()
    o.ops += torso_ops(J, belly=1.0, chest_mul=1.2)
    for sx in (-1, 1):
        o.ops += leg_ops(J, sx, trouser=1.34)
    o.add(Ep((0, -2.35, 2.2), (5.1, 4.6, 3.6)), 1.4)  # belly
    o.add(Ep((0, -3.2, 0.75), (4.5, 3.6, 2.2)), 1.0)  # its apron, hanging over the belt
    o.add(Ep((0, 0.5, 0.3), (4.1, 3.0, 2.2)), 1.2)  # broad hips
    o.add(Ec((0, -0.9, -1.6), (4.6, 3.5, 1.6)), 0.7)  # roll under the chest
    o.add(Ec((0, 1.5, 1.7), (3.9, 2.0, 2.4)), 1.4)  # round back and hump
    for sx in (-1, 1):
        o.add(Ec((sx * 1.85, -2.2, 0.3), (2.1, 1.45, 1.5), rot_matrix(0, sx * 10, 0)), 0.4)  # sagging chest
        o.add(Ep((sx * 3.0, 0.4, 2.0), (2.3, 2.7, 1.3)), 0.9)  # love handles
        o.add(Ec((sx * 2.9, 0.5, -1.0), (2.1, 2.5, 1.2)), 0.9)  # upper flank roll
        o.add(Ec((sx * 1.9, 2.0, -0.9), (2.2, 1.0, 0.95), rot_matrix(0, sx * 12, 0)), 0.8)  # back rolls
        o.add(Ec((sx * 1.9, 1.9, -2.6), (2.3, 1.0, 1.0), rot_matrix(0, sx * 10, 0)), 0.8)
        o.add(Ep((sx * 1.55, 1.75, -0.4), (1.75, 1.45, 1.7)), 0.5)  # rump
        o.add(Ec((sx * 2.5, 0.6, 2.9), (2.6, 1.7, 1.25), rot_matrix(0, sx * 24, 0)), 1.0)  # trapezius
        sh, el, wr = J[("sh", sx)], J[("elbow", sx)], J[("wrist", sx)]
        o.ops += arm_ops(J, sx, sleeve=1.5)
        ax, fa = _n(el - sh), _n(wr - el)
        fr = _n(np.cross(np.cross(ax, fa), ax))
        M = np.stack([np.cross(fr, ax), fr, ax], 1)
        o.add(Ellipsoid(sh + ax * 0.6 + UP * 0.3, (2.8, 2.8, 3.8), M), 1.0)  # deltoid
        o.add(Ellipsoid(sh + ax * 5.0 - fr * 0.9, (1.9, 2.1, 3.0), M), 0.5)  # slack of the upper arm
        o.add(Ellipsoid(sh + ax * 5.0 + fr * 0.9, (1.6, 1.5, 2.6), M), 0.4)  # biceps
        Mf = np.stack([_n(np.cross(fr, fa)), _n(fr - fa * (fr @ fa)), fa], 1)
        o.add(Ellipsoid(el + fa * 2.6, (2.2, 2.2, 3.4), Mf), 0.5)
        o.add(Sphere(el - fr * 0.7, 1.25), 0.4)
        hp, kn, an = J[("hip", sx)], J[("knee", sx)], J[("ankle", sx)]
        t_, c_ = _n(kn - hp), _n(an - kn)
        kf = _n(np.array([J[("toe", sx)][0], J[("toe", sx)][1], 0.0]))
        k1 = _n(kf - t_ * (kf @ t_))
        Mt = np.stack([np.cross(k1, t_), k1, t_], 1)
        o.add(Ellipsoid(hp + t_ * 4.2, (3.1, 3.2, 4.4), Mt), 0.6)  # thigh
        o.add(Ellipsoid(kn - t_ * 0.9 + k1 * 1.0, (2.1, 1.3, 1.0), Mt), 0.3)  # fat over the knee
        o.add(Ellipsoid(kn + k1 * 1.35 + c_ * 0.5, (1.2, 0.8, 1.2), Mt), 0.25)  # kneecap
        k2 = _n(kf - c_ * (kf @ c_))
        Ms = np.stack([np.cross(k2, c_), k2, c_], 1)
        for w in (-0.7, 0.7):
            o.add(Ellipsoid(kn + c_ * 3.3 - k2 * 0.9 + Ms[:, 0] * w, (1.75, 1.95, 3.0), Ms), 0.4)  # calf
        o.add(Ellipsoid(an - c_ * 1.6, (2.05, 2.0, 1.5), Ms), 0.5)  # roll over the ankle
    b.apply_ops(o.ops)
    feet = OpList()
    for sx, g_ in ((-1, G - 0.1), (1, Z(0.75))):
        bf, bd = bare_foot_ops(J[("ankle", sx)], J[("toe", sx)], g_, s=1.72 * s)
        feet.ops += bf + bd
    b.apply_ops(feet.ops)

    # skin: creases between the rolls, navel, warts, scars
    def crease(o_, dirs, r_, k=0.12):
        pts = [b.surface_point(o_, d, t_max=14.0) for d in dirs]
        pts = [p for p in pts if p is not None]
        if len(pts) > 2:
            n_ = len(pts)
            b.sub(Tube(pts, (r_ * (0.35 + 0.65 * np.sin(np.linspace(0.12, math.pi - 0.12, n_)))).tolist()), k=k)

    fan = lambda M, a0, a1, el, n, dip=0.0: [M @ np.array([math.sin(a) * math.cos(el), -math.cos(a) * math.cos(el), math.sin(el) - dip * math.cos(a)])  # noqa: E731
                                             for a in np.linspace(a0, a1, n)]
    crease(Pc((0, 0, -0.6)), fan(Rc, -0.9, 0.9, -0.05, 25, 0.1), 0.42, k=0.4)  # under the chest
    for sx in (-1, 1):  # folds running in from the flanks, not a line across the whole belly
        crease(Pp((0, 0.3, 3.3)), fan(Rp, sx * 0.45, sx * 1.35, 0.1, 17, -0.05), 0.4, k=0.4)
        crease(Pp((0, 0.3, 1.5)), fan(Rp, sx * 0.62, sx * 1.4, -0.06, 17, 0.0), 0.36, k=0.4)
    for q in (-1.35, -2.6):
        crease(Pc((0, 0.4, q)), fan(Rc, math.pi - 0.9, math.pi + 0.9, 0.0, 21), 0.36, k=0.4)
    p = b.surface_point(Pp((0, 0, 2.5)), Rp @ np.array([0.02, -1.0, -0.03]), t_max=14)
    b.sub(Ellipsoid(p, (0.62, 0.9, 0.42)), k=0.35)  # navel
    for sx in (-1, 1):
        p = b.surface_point(Pc((sx * 1.9, -1.2, 0.1)), Rc @ np.array([sx * 0.16, -1.0, -0.12]), t_max=10)
        b.add(Sphere(p - Rc @ np.array([0, -0.1, 0]), 0.42), k=0.2)
    for c_, M, dd, r_ in ((Pp((0, 0, 2.6)), Rp, (-0.55, -1, 0.4), 0.42), (Pp((0, 0, 2.6)), Rp, (0.7, -1, -0.1), 0.36), (Pc((0, 0, 1.2)), Rc, (0.5, 1, 0.5), 0.45),
                          (Pc((0, 0, 1.2)), Rc, (-0.6, 1, 0.1), 0.36), (Pc((0, 0, 0.6)), Rc, (-0.35, 1, -0.5), 0.4), (J[("sh", 1)], Rc, (1, -0.3, 0.5), 0.4)):
        p = b.surface_point(c_, M @ _n(np.array(dd, float)), t_max=14)
        if p is not None:
            b.add(Sphere(p, r_), k=0.15)
    for c_, M, d0, d1 in ((Pp((0, 0, 2.7)), Rp, (0.3, -1, 0.42), (0.85, -1, 0.12)), (Pc((0, 0, 1.0)), Rc, (0.05, 1, 0.45), (0.6, 1, -0.2)), (J[("sh", -1)], Rc, (-1, -0.75, -0.1), (-1, 0.1, -0.35))):
        pts = [b.surface_point(c_, M @ _n(np.array(d0) * (1 - t) + np.array(d1) * t), t_max=14) for t in np.linspace(0, 1, 9)]
        pts = [q for q in pts if q is not None]
        b.sub(Tube(pts, [0.2] * len(pts)), k=0.08)  # scar, with its stitch marks
        if not fdm:
            for i in range(1, len(pts) - 1, 2):
                t_ = _n(pts[i + 1] - pts[i - 1])
                q = _n(np.cross(t_, pts[i] - c_))
                b.sub(Cone(pts[i] - q * 0.55, pts[i] + q * 0.55, 0.11), k=0.04)
    if not fdm:  # stretch marks down the sides of the belly
        for sx in (-1, 1):
            for i in range(4):
                a = sx * (0.72 + 0.16 * i)
                crease(Pp((0, 0, 2.2)), [Rp @ np.array([math.sin(a + 0.05 * math.sin(6 * e)), -math.cos(a), e]) for e in np.linspace(-0.25, 0.3 - 0.05 * i, 9)], 0.13, k=0.06)
    idx = np.nonzero(np.abs(b.d) < 0.8)
    W = b.lo + b.h * np.stack(idx, 1)
    b.d[idx] = (b.d[idx] + 0.045 * nz(W[:, 0] * 1.2, W[:, 1] * 1.2, W[:, 2] * 1.2) + fp(0.025, 0.0) * nz(W[:, 0] * 3.4, W[:, 1] * 3.4, W[:, 2] * 3.4)).astype(np.float32)
    f.d = np.minimum(f.d, b.d)

    # ---- the tree on his shoulder: thin end in the fist, root plate behind his head
    rest = J[("sh", -1)] + np.array([-0.4, 0.4, 5.1])
    ca = _n(rest - club_c)
    cu, cv, _ = frame(ca)
    T = lambda t, a=0.0, r=0.0: club_c + ca * t + (cu * math.cos(a) + cv * math.sin(a)) * r  # noqa: E731
    Lc = 27.0

    def bark(X, Y, Zz):
        dx, dy, dz = X - club_c[0], Y - club_c[1], Zz - club_c[2]
        t = dx * ca[0] + dy * ca[1] + dz * ca[2]
        a = np.arctan2(dx * cv[0] + dy * cv[1] + dz * cv[2], dx * cu[0] + dy * cu[1] + dz * cu[2])
        ridge = np.abs(np.sin(4.5 * a + 0.9 * nz(t * 0.16, a * 0.9, 0 * t) * 3.0 + 0.12 * t))
        return (0.24 * (1 - ridge) ** 2 + 0.05 * nz(X * 1.8, Y * 1.8, Zz * 1.8) - 0.02) * np.clip((np.abs(t) - 2.2) / 1.2, 0.15, 1) * np.clip((Lc - 1.0 - t) / 2.0, 0, 1)

    trunk = [(-6.6, 1.35), (-3.5, 1.42), (0, 1.5), (5, 1.85), (10, 2.15), (16, 2.5), (21, 3.0), (24.0, 3.9)]
    f.add(Displace(Tube([T(t, 0.4, 0.3 * math.sin(t * 0.28)) for t, _r in trunk], [r_ for _t, r_ in trunk]), bark, 0.3), k=0.05)
    f.sub(Tube([T(-7.9, 0, 0), T(-7.9, 0, 0.01)], [1.25, 1.25]), k=0.1)  # splintered thin end
    for i in range(5):
        a = i * 1.26 + 0.3
        f.add(Cone(T(-6.2, a, 0.75), T(-7.6 - 0.9 * (i % 2), a, 0.95), fp(0.42, 0.55), fp(0.32, 0.52)), k=0.1)
    for t, a, ln, r_ in ((6.0, 2.2, 2.2, 0.75), (13.5, 0.15, 2.4, 0.9), (20.0, 1.5, 2.6, 0.95), (17.5, 4.3, 1.8, 0.8)):  # lopped branches
        q0, q1 = T(t, a, 1.2), T(t - 0.9, a, 2.3 + ln)
        f.add(Cone(q0, q1, r_ * 1.25, r_), k=0.4)
        f.sub(Torus(q1 + _n(q1 - q0) * r_ * 0.95, _n(q1 - q0), r_ * 0.5, 0.11), k=0.04)
    f.add(Displace(Ellipsoid(T(Lc + 0.2), (5.0, 4.9, 2.5), np.stack([cu, cv, ca], 1)), lambda X, Y, Zz: 2.6 * lump(X, Y, Zz), 0.7), k=0.7)  # root plate
    for i in range(8):  # clods of earth held between the roots
        a, r_ = 0.79 * i + rng.uniform(-0.3, 0.3), rng.uniform(1.0, 3.9)
        f.add(Displace(Ellipsoid(T(Lc + 1.7, a, r_), rng.uniform(1.1, 1.9, 3), rot_matrix(*rng.uniform(0, 90, 3))), lambda X, Y, Zz: 1.8 * lump(X, Y, Zz), 0.5), k=0.4)
    for i in range(13):  # roots, bent back and broken off short
        a = 2 * math.pi * i / 13 + rng.uniform(-0.14, 0.14)
        ln = rng.uniform(2.4, 4.0)
        up = rng.uniform(-0.6, 1.0)
        pts = [T(Lc - 1.4 + 0.5 * (i % 3), a, 2.6), T(Lc + 0.1 + up * 0.5, a, 4.7), T(Lc + 0.6 + up, a + 0.12, 4.9 + 0.55 * ln),
               T(Lc + 0.6 + up * 1.9 + rng.uniform(-0.8, 0.8), a + rng.uniform(-0.25, 0.3), 5.0 + ln)]
        f.add(Tube(spline(pts, 4), np.linspace(1.05, fp(0.42, 0.6), 13).tolist(), exact=True), k=0.35)
    for i in range(9):  # roots and stones out of the underside of the plate
        a, r_ = rng.uniform(0, 6.28), 3.6 * math.sqrt(rng.uniform(0.05, 1))
        if i % 3 == 0:
            f.add(Ellipsoid(T(Lc + 2.1, a, r_), (0.9, 0.75, 0.7), rot_matrix(*rng.uniform(0, 90, 3))), k=0.15)
        else:
            f.add(Tube(spline([T(Lc + 1.2, a, r_), T(Lc + 2.8, a + 0.1, r_ * 1.1), T(Lc + 4.0, a - 0.2, r_ * 1.3)], 4), np.linspace(0.75, fp(0.42, 0.58), 9).tolist(), exact=True), k=0.3)
    # folded pelt between tree and shoulder
    pc = rest - UP * 2.0
    for i, (w_, l_, z_) in enumerate(((2.9, 3.4, -0.35), (2.5, 3.0, 0.45))):
        f.add(Displace(Ellipsoid(pc + UP * z_, (w_, l_, 1.15), np.stack([_n(np.cross(ca, UP)), _n(np.array([ca[0], ca[1], 0.25])), _n(np.cross(_n(np.cross(ca, UP)), _n(np.array([ca[0], ca[1], 0.25]))))], 1)),
                       lambda X, Y, Zz: 0.13 * nz(X * 2.4, Y * 0.8, Zz * 2.4), 0.2), k=0.25)

    # ---- haunch of meat
    ha = _n(np.array([0.28, -0.3, 1.0]))
    hu, hv, _ = frame(ha)
    Q = lambda t, x=0.0, y=0.0: ham_c + ha * t + hu * x + hv * y  # noqa: E731
    f.add(Tube([Q(-3.4), Q(0), Q(4.5)], [0.9, 0.85, 1.0]), k=0.05)  # shank bone and its knuckle
    for x in (-0.6, 0.6):
        f.add(Sphere(Q(-3.8, x), 0.95), k=0.2)
    f.add(Displace(Tube(spline([Q(2.9), Q(5.0, 0.2), Q(7.6, 0.5), Q(9.6, 0.3)], 5), np.interp(np.linspace(0, 1, 16), [0, 0.3, 0.65, 1], [1.25, 2.3, 3.35, 2.5]).tolist(), exact=True), lambda X, Y, Zz: 0.7 * lump(X, Y, Zz), 0.2), k=0.35)
    f.add(Torus(Q(3.1), ha, 1.25, 0.38), k=0.2)  # skin rolled back at the shank
    bite = Q(8.6, -2.9, -0.9)
    f.sub(Sphere(bite, 1.9), k=0.12)  # the bite, in three scallops with teeth marks
    for a in (-0.7, 0.0, 0.7):
        f.sub(Sphere(bite + ha * 1.6 * math.sin(a) + hu * 0.9 * math.cos(a), 1.0), k=0.08)
    f.add(Cone(Q(7.6, 0.2), Q(9.0, -2.1, -0.6), 0.75, 0.7), k=0.1)  # bone showing in it
    for t, w_, a in ((5.0, 2.35, 0.2), (6.6, 3.05, -0.15)):  # strings tied round the joint, biting into it
        f.sub(Torus(Q(t, 0.35), _n(ha + a * hu), w_, 0.3), k=0.25)
        f.add(Torus(Q(t, 0.35), _n(ha + a * hu), w_, fp(0.32, 0.42)), k=0.05)

    # ---- hands
    ho = OpList()
    for c, ax, rh, sx in ((club_c, ca, 1.45, -1), (ham_c, ha, 0.9, 1)):
        ho.ops += grip_ops(c, ax, J[("wrist", sx)] - c, rh, wrist=J[("wrist", sx)], thumb_end=1)
    f.apply_ops(ho.ops)

    # ---- head
    f.apply_ops([("add", E((0, 0.35, 0.15), (2.0, 2.3, 2.0)), 0.5), ("add", E((0, -0.75, -1.35), (2.05, 1.75, 1.5)), 0.6),
                 ("add", E((0, -1.8, 0.55), (1.65, 0.62, 0.45)), 0.35),  # brow
                 ("add", E((0, -1.35, -2.35), (1.75, 1.35, 1.0)), 0.5),  # underjaw
                 ("add", E((0, -0.7, -3.05), (2.0, 1.5, 0.95)), 0.35)])  # double chin
    for sx in (-1, 1):
        f.add(E((sx * 1.35, -1.55, -0.75), (0.8, 0.75, 0.6)), k=0.35)  # cheeks
        f.add(E((sx * 1.75, -1.0, -1.95), (0.75, 1.0, 0.95)), k=0.4)  # jowls
        f.sub(E((sx * 0.8, -2.32, -0.02), (0.5, 0.5, 0.32)), k=0.12)  # eye sockets
        f.add(Sphere(P((sx * 0.78, -1.86, -0.04)), 0.32 * hs), k=0.03)
        f.add(E((sx * 0.8, -2.03, 0.2), (0.5, 0.26, 0.16), rot_matrix(0, sx * 10, 0)), k=0.07)  # drooping lids
        f.add(E((sx * 0.8, -2.0, -0.32), (0.46, 0.24, 0.14)), k=0.08)
        f.add(Tube(spline([P((sx * 0.2, -2.32, 0.42)), P((sx * 0.85, -2.34, 0.7)), P((sx * 1.6, -1.8, 0.55))], 4), np.linspace(0.5, 0.36, 9).tolist()), k=0.25)  # eyebrows
        f.add(E((sx * 2.2, 0.25, -0.35), (0.36, 0.85, 1.15), rot_matrix(-10, 0, -sx * 32)), k=0.15)  # ears
        f.sub(E((sx * 2.55, 0.0, -0.3), (0.3, 0.42, 0.62), rot_matrix(-10, 0, -sx * 32)), k=0.1)
        f.add(Sphere(P((sx * 2.3, 0.0, -1.35)), 0.36 * hs), k=0.15)
        f.add(Tube(spline([P((sx * 0.62, -2.5, -0.85)), P((sx * 1.2, -2.2, -1.25)), P((sx * 1.4, -1.95, -1.9))], 3), [0.26] * 7), k=0.3)  # folds from the nose
    f.add(Cone(P((0, -2.15, 0.25)), P((0.05, -2.75, -0.55)), 0.4 * hs, 0.62 * hs), k=0.18)  # nose
    for sx in (-1, 1):
        f.add(Sphere(P((sx * 0.55, -2.5, -0.72)), 0.4 * hs), k=0.12)
        f.sub(Sphere(P((sx * 0.34, -2.85, -1.02)), 0.17 * hs), k=0.05)
    f.sub(E((0, -2.5, -1.75), (1.05, 0.75, 0.42)), k=0.1)  # slack open mouth
    f.add(E((0, -2.05, -2.0), (0.62, 0.6, 0.2)), k=0.08)  # tongue
    f.add(Tube([P((-1.15, -2.05, -1.75)), P((-0.6, -2.4, -1.3)), P((0, -2.52, -1.22)), P((0.6, -2.4, -1.3)), P((1.15, -2.05, -1.75))], [0.34, 0.4, 0.42, 0.4, 0.34]), k=0.1)
    f.add(Tube([P((-1.15, -2.05, -1.8)), P((-0.65, -2.55, -2.2)), P((0, -2.72, -2.3)), P((0.65, -2.55, -2.2)), P((1.15, -2.05, -1.8))], [0.36, 0.46, 0.5, 0.46, 0.36]), k=0.12)
    for x, ln in ((-0.72, 0.62), (-0.2, 0.32), (0.5, 0.42), (0.85, 0.55)):  # stub teeth in the underjaw
        f.add(Cone(P((x, -2.34 + 0.22 * abs(x), -2.05)), P((x * 1.02, -2.42 + 0.22 * abs(x), -2.05 + ln)), fp(0.3, 0.4), fp(0.24, 0.36)), k=0.03)
    f.add(Sphere(P((0.95, -2.3, -2.75)), 0.24 * hs), k=0.1)  # warts
    f.add(Sphere(P((-0.42, -2.98, -0.35)), 0.19 * hs), k=0.08)
    for z in (0.95, 1.3):  # furrows
        f.sub(Tube([P((x, -math.sqrt(max(0.1, 1 - (x / 2.0) ** 2 - ((z - 0.15) / 2.0) ** 2)) * 2.3 + 0.33, z + 0.12 * abs(x))) for x in np.linspace(-0.95, 0.95, 7)], [0.14] * 7), k=0.08)
    HEAD_TOP = float(P((0, 0.35, 2.15))[2] - H)
    for i in range(26):  # lank strands from the crown, bald in front, behind the ears
        a = math.pi + (i - 12.5) * 0.15 + rng.uniform(-0.05, 0.05)
        pts = []
        for e in np.linspace(1.35, -0.35 - 0.25 * (i % 3), 6):
            d = Rh @ np.array([math.sin(a) * math.cos(e), -math.cos(a) * math.cos(e), math.sin(e)])
            q = f.surface_point(P((0, 0.35, 0.0)), d, t_max=4.3)
            pts.append((P((0, 0.35, 0.0)) + d * 2.15 * hs if q is None else q) + d * 0.12)
        q = pts[-1]
        out = _n(q - P((0, 0.35, 0.0)))
        for j in (1, 2):
            pts.append(q + out * 0.35 * j - UP * 0.95 * j)
        f.add(Tube(spline(pts, 3), np.interp(np.linspace(0, 1, 22), [0, 0.6, 1], [0.42, 0.5, fp(0.36, 0.52)]).tolist()), k=0.08)

    # ---- kilt of hide lappets, hung under the belly
    zb = Pp((0, 0.2, -0.3))
    for k in range(13):
        a = 2 * math.pi * (k + 0.5) / 13
        d = np.array([math.sin(a), -math.cos(a), 0.0])
        p = f.surface_point(zb, d, t_max=11.0)
        if p is None:
            continue
        side = np.cross(d, UP)
        lean = 0.12
        for sx in (-1, 1):  # follow the slope of the thigh under it
            t_ = J[("knee", sx)] - J[("hip", sx)]
            kd = np.array([t_[0], t_[1], 0.0])
            lean = max(lean, 0.12 + 0.5 * float(np.linalg.norm(kd)) / abs(t_[2]) * max(0.0, float(d @ _n(kd))) ** 1.5)
        L_ = 6.6 + rng.uniform(-0.7, 0.9)
        f.add(_flap(p - d * 0.45, side, d, L_, 2.4, 3.1, fp(1.15, 1.45) * math.hypot(1, lean), 0.25, 1.5, seed + k, lean=lean, jag=fp(0.55, 0.25)), k=0.2)
        if not fdm and k % 2 == 0:  # crude stitches down the middle
            for j in range(4):
                q = f.surface_point(p - d * 1.5 - UP * (2.0 + 1.25 * j), d + np.array([0, 0, -0.05]), t_max=6.0)
                if q is not None:
                    f.add(Cone(q - side * 0.55 + UP * 0.12, q + side * 0.55 - UP * 0.12, 0.2), k=0.05)
    bc = Pp((0, 0.2, 0.0))
    ring = []
    for a in np.linspace(0, 2 * math.pi, 80, endpoint=False):
        d = Rp @ np.array([math.sin(a), -math.cos(a), -0.16 * math.cos(a)])
        q = b.surface_point(bc, d, t_max=11.0)
        ring.append(bc + d * 6.0 if q is None else q)
    ring = np.array(ring)
    ring = sum(np.roll(ring, k_, 0) for k_ in range(-2, 3)) / 5
    n_ = len(ring)
    for ph in range(2):  # two-strand rope belt
        pts = []
        for i in range(n_ + 1):
            q = ring[i % n_]
            out = _n(q - bc)
            w_ = 2 * math.pi * (13 * i / n_ + ph / 2)
            pts.append(q + out * (0.35 + 0.42 * math.cos(w_)) + UP * 0.42 * math.sin(w_))
        f.add(Tube(pts, [0.62] * len(pts)), k=0.05)
    # cooking pot at his left hip, on a loop of the rope
    pq = ring[19] + _n(ring[19] - bc) * 2.5 - UP * 3.4
    f.add(Cone(ring[19] + UP * 0.2, pq + UP * 2.1, 0.55), k=0.1)
    f.add(Ellipsoid(pq, (2.35, 2.35, 2.05)), k=0.1)
    f.add(Torus(pq + UP * 1.55, UP, 1.75, 0.46), k=0.08)
    f.add(Torus(pq + UP * 1.5, _n(np.cross(_n(ring[19] - bc), UP)), 1.75, fp(0.36, 0.55)), k=0.08)
    f.sub(Ellipsoid(pq + UP * 2.4, (1.25, 1.25, 1.5)), k=0.1)

    # ---- the fence he walked through: a standing post, a snapped one, rails (one under his front foot)
    def beam(a, c, w_, t_, seed_, taper=1.0):
        a, c = np.asarray(a, float), np.asarray(c, float)
        ax = _n(c - a)
        u, v, _ = frame(ax)
        M = np.stack([u, v, ax], 1)
        L_ = float(np.linalg.norm(c - a))
        n1 = Noise2(1.0, seed_)

        def grain(X, Y, Zz):
            dx, dy, dz = X - a[0], Y - a[1], Zz - a[2]
            t = dx * ax[0] + dy * ax[1] + dz * ax[2]
            q = dx * u[0] + dy * u[1] + dz * u[2] + 0.7 * (dx * v[0] + dy * v[1] + dz * v[2])
            return 0.09 * n1(q * 2.6, t * 0.25)
        f.add(Displace(Box((a + c) / 2, (w_, t_, L_ / 2), 0.22, M), grain, 0.12), k=0.08)
        return ax

    fx = np.array([-1.0, 0.18, 0.0])
    beam((16.6, -13.6, G - 1.2), (17.2, -14.0, G + 9.4), 1.05, 1.05, 11)
    f.add(Cone((17.2, -14.0, G + 9.2), (17.25, -14.05, G + 10.6), 1.05, fp(0.3, 0.5)), k=0.1)
    beam((18.6, -13.8, G + 6.6), (10.6, -16.9, G + 5.3), 0.85, fp(0.55, 0.65), 12)  # upper rail, broken off
    for q in ((0.0, 0.35), (0.25, -0.35)):
        f.add(Cone((10.9, -16.8, G + 5.35 + q[1]), (9.2 + q[0], -17.4, G + 5.0 + q[1] * 1.6), fp(0.42, 0.55), fp(0.28, 0.5)), k=0.1)
    beam((19.4, -9.5, G + 0.45), (0.2, -11.6, G + 0.35), 0.6, 1.0, 13)  # rail trodden into the ground
    beam((-3.6, -17.6, G - 1.0), (-3.9, -17.2, G + 3.4), 1.05, 1.05, 14)  # snapped post
    for i in range(4):
        a = i * 1.57 + 0.5
        f.add(Cone((-3.9 + 0.6 * math.cos(a), -17.2 + 0.6 * math.sin(a), G + 3.0), (-3.9 + 0.75 * math.cos(a), -17.2 + 0.75 * math.sin(a), G + 4.2 + 0.9 * (i % 2)), fp(0.45, 0.55), fp(0.26, 0.5)), k=0.1)
    beam((-5.2, -19.6, G + 0.4), (-15.6, -13.6, G + 0.5), 0.6, 0.95, 15)

    # ---- pumpkins, one squashed
    def pumpkin(c, r_, flat=0.78, tilt=(0, 0, 0)):
        c = np.asarray(c, float)
        M = rot_matrix(*tilt)

        def ribs(X, Y, Zz):
            dx, dy, dz = X - c[0], Y - c[1], Zz - c[2]
            a = np.arctan2(dx * M[0, 1] + dy * M[1, 1] + dz * M[2, 1], dx * M[0, 0] + dy * M[1, 0] + dz * M[2, 0])
            return 0.3 * (1 - np.abs(np.sin(4.5 * a))) ** 2 - 0.03
        f.add(Displace(Ellipsoid(c, (r_, r_, r_ * flat), M), ribs, 0.3), k=0.1)
        f.sub(Ellipsoid(c + M @ np.array([0, 0, r_ * flat]), (0.8, 0.8, 0.35), M), k=0.25)
        f.add(Tube([c + M @ np.array([0, 0, r_ * flat - 0.6]), c + M @ np.array([0.15, 0, r_ * flat + 0.5]), c + M @ np.array([0.7, 0.1, r_ * flat + 1.1])], [0.5, 0.45, fp(0.42, 0.55)]), k=0.12)

    pumpkin((-16.4, -5.6, G + 1.7), 2.7, tilt=(8, -10, 0))
    pumpkin((-18.6, -0.4, G + 1.2), 2.0, tilt=(0, 18, 40))
    pumpkin((-12.6, -8.6, G + 1.0), 1.7, tilt=(-20, 0, 10))
    sq = np.array([1.6, -20.2, G + 0.3])  # burst: shards of rind round a pulp
    f.add(Displace(Ellipsoid(sq, (2.1, 1.5, 0.8)), lump, 0.25), k=0.3)
    for i in range(5):
        a = i * 1.26 + 0.4
        d = np.array([math.cos(a), math.sin(a) * 0.75, 0])
        f.add(Ellipsoid(sq + d * 2.2 + UP * 0.5, (1.15, fp(0.5, 0.62), 1.0), rot_matrix(28, 0, math.degrees(a) + 90)), k=0.15)

    # ---- cask on its side, staves and hoops, stove in at the top
    cc, cd = np.array([15.2, 8.6, G + 3.0]), _n(np.array([0.75, 1.0, 0.03]))
    cx, cy, _ = frame(cd)
    r_at = lambda t: 3.35 - 0.62 * (t / 5.0) ** 2  # noqa: E731

    def cask(X, Y, Zz):
        dx, dy, dz = X - cc[0], Y - cc[1], Zz - cc[2]
        t = dx * cd[0] + dy * cd[1] + dz * cd[2]
        p_, q_ = dx * cx[0] + dy * cx[1] + dz * cx[2], dx * cy[0] + dy * cy[1] + dz * cy[2]
        rad = np.sqrt(p_ * p_ + q_ * q_)
        a = np.arctan2(q_, p_)
        stave = 0.2 * np.clip(1 - np.abs(np.sin(7 * a)) / 0.22, 0, 1)
        hoop = np.clip((0.62 - np.minimum(np.abs(np.abs(t) - 1.7), np.abs(np.abs(t) - 4.1))) / 0.24, 0, 1)
        side = rad - r_at(t) + (1 - hoop) * stave - 0.28 * hoop
        plank = 0.18 * np.clip(1 - np.abs(np.sin(p_ * 2.0)) / 0.25, 0, 1)
        recess = np.maximum(rad - r_at(4.4) + 0.7, 4.35 - plank - np.abs(t))  # the heads, sunk inside the chime
        return np.maximum(np.maximum(side, np.abs(t) - 4.9), -recess) * 0.9

    f.add(Func(cask, cc - 6.5, cc + 6.5), k=0.05)
    hole = cc + UP * 3.2 - cd * 0.2
    f.sub(Displace(Ellipsoid(hole, (1.7, 2.0, 1.9)), lambda X, Y, Zz: 3.0 * lump(X, Y, Zz), 0.7), k=0.05)
    f.add(Displace(Ellipsoid(cc + np.array([4.2, 1.6, -3.0]), (3.0, 2.8, 0.45)), lump, 0.25), k=0.3)  # what ran out of it

    # ---- gnawed ribs and a pitchfork
    sp = [np.array([-15.8, 9.0, G + 0.5]), np.array([-13.6, 12.6, G + 0.75]), np.array([-10.6, 15.6, G + 0.55])]
    f.add(Tube(spline(sp, 6), [0.75] * 13), k=0.15)
    for q in spline(sp, 6)[1::2]:
        f.add(Sphere(q + UP * 0.45, 0.62), k=0.12)
        for sg in (-1, 1):
            d = _n(np.array([-0.75, 0.66, 0])) * sg
            f.add(Tube(spline([q, q + d * 1.7 + UP * 1.5, q + d * 3.2 + UP * 0.9, q + d * 3.7 - UP * 0.6], 4), np.linspace(fp(0.46, 0.58), fp(0.4, 0.55), 13).tolist()), k=0.12)
    p0, p1 = np.array([5.0, 19.9, G + 0.45]), np.array([-7.0, 19.4, G + 0.75])
    f.add(Tube([p0, p1], [0.55, 0.55]), k=0.1)
    pd = _n(p1 - p0)
    ps = _n(np.cross(pd, UP))
    f.add(Cone(p1 - ps * 1.5, p1 + ps * 1.5, 0.52), k=0.12)
    for w_ in (-1.5, 0.0, 1.5):
        f.add(Tube([p1 + ps * w_, p1 + ps * w_ * 1.05 + pd * 2.2 + UP * 0.1, p1 + ps * w_ + pd * 4.0 - UP * 0.35], [fp(0.45, 0.55)] * 2 + [fp(0.32, 0.5)]), k=0.08)

    # ---- trampled ground: ruts and churned earth, deepest round the feet
    n2, n3 = Noise2(5.0, seed + 5), Noise2(1.5, seed + 6)

    def ground(X, Y, Zz):
        v = 0.3 * n2(X, Y) + 0.13 * n3(X, Y)
        for sx in (-1, 1):
            an = J[("ankle", sx)]
            d = np.sqrt((X - an[0]) ** 2 + (Y - an[1] + 2.0) ** 2)
            v = v + 0.55 * np.exp(-((d - 5.4) / 1.1) ** 2)
        r_ = np.sqrt(X * X + Y * Y)
        return (Zz - (G + 0.18 + v - 1.6 * np.clip((r_ - R_top + 2.6) / 2.2, 0, 1) ** 2)) * 0.75

    f.add(Func(ground, (-R, -R, H - 0.6), (R, R, H + 2.2)), k=0.22)
    for _ in range(26):  # clods
        a, r_ = rng.uniform(0, 6.28), 22.5 * math.sqrt(rng.uniform(0.03, 1))
        q = rng.uniform(0.45, 0.95)
        f.add(Displace(Ellipsoid((r_ * math.cos(a), r_ * math.sin(a), G + 0.35), (q * 1.3, q, q * 0.8), rot_matrix(0, 0, rng.uniform(0, 180))), lump, 0.25), k=0.15)

    # ---- clip to the base
    X, Y, Zg = f.grid()
    low = np.clip((Zg - Z(6.0)) / 6.0, 0, 1)
    rr = np.sqrt(X ** 2 + Y ** 2)
    f.d = np.maximum(f.d, (H - 0.6) - Zg).astype(np.float32)
    f.d = np.maximum(f.d, rr - (R_top - 0.3) - 0.6 * low).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        keep = [p_ for p_ in parts if p_.volume() > 0.5 and p_.bounding_box()[2] < H]
        print("dropped", [(round(p_.volume(), 2), [round(v, 1) for v in p_.bounding_box()]) for p_ in parts if p_ not in keep])
        m = keep[0]
        for p_ in keep[1:]:
            m = m + p_
    base, _ = textured_base(D, "earth", seed=seed)
    return base + m


def measure_height(m):
    """Top of the head above the base top (the roots of the tree rise higher)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/hill_giant.py",
#  "items": [
#   {"id": "detail:hill_giant", "name": "Hill Giant", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 40.0, "preview": "dnd-minis/previews/detail/hill_giant.jpg", "hp": 105, "armor_class": 13, "challenge": 5.0, "stat_block": "Hill Giant (SRD 5.1)", "engraved": "HP 105",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "damage": ["bludgeoning"],
#     "environment": ["feywild", "forest", "hills", "mountain", "plane-of-earth", "ruins"],
#     "features": ["broken fence", "cask", "huge belly", "lank hair", "pitchfork", "pumpkins", "uprooted tree"],
#     "gear": ["cooking pot", "hide kilt", "rope belt", "stolen haunch"],
#     "pose": ["lumbering forward, tree over his right shoulder, haunch of meat in his left fist"],
#     "race": ["hill giant"],
#     "role": ["brute"],
#     "weapons": ["tree club"]}}
#  ]}
# ///
