"""Kapre, Large, 50 mm base: the cigar-smoking tree giant of Philippine folklore, a huge, dark, hairy man who
lives in balete (strangler fig), acacia and mango trees. He sits up there in the evening with an enormous cigar,
and people passing below see its glow and smell the smoke; he plays tricks on travellers and makes them lose
their way in the woods, but may also befriend someone or follow a woman he loves for all her life. Here he sits
at his ease on a root of his balete with his back against the trunk, one foot drawn up, one hand on his knee,
drawing on the cigar, while the traveller he has just scared off has left a hat and a knife at his feet.

Body on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`), long-armed, broad and pot-bellied.
- Coat: overlapping fur locks lying down the body and limbs (`bugbear.LockFur`), with longer free locks on the
  shoulders, upper arms, forearms and shins; bare face, hands and feet.
- Head: heavy brow, small deep eyes, broad flat nose, thick lips closed on the cigar, big ears; a wild mane to
  the shoulders and a full beard.
- Cigar: a fat roll of tobacco leaf with a spiral seam and a ragged, glowing end, held in the right fist.
- Dress: a bahag (loincloth) with a hanging front flap, and the belt that in some tales makes him invisible.

Base (earth): the balete, a hollow lattice of fused roots round the trunk, with buttresses, a limb that has let
down aerial roots to the ground, and a splintered top; a salakot (the wide conical hat), a bolo knife stuck in
the ground, two stubbed-out cigars and stones.

FDM: thicker lock tips, hat brim and knife; the finest grooves left out.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, OpList, Sphere, rot_matrix
from detailed.bodyfur import LockFur
from detailed.canine import _n, fur_pass
from detailed.folk import Torus
from detailed.ghoul import _flap, _hand
from detailed.human import arm_ops, fist_ops, leg_ops, solve_pose, torso_ops
from detailed.undead import Tube, spline

META = {"name": "Kapre", "diam": 50.0, "size": "L", "height": 36.0, "color": (98, 78, 62)}
TAGS = {"category": "monster", "race": "kapre", "creature_type": "giant", "role": "tree-dwelling trickster",
        "weapons": ["fists"], "gear": ["cigar", "loincloth", "belt"], "armor": "none",
        "features": ["shaggy hair", "wild mane", "beard", "giant cigar", "balete tree", "aerial roots",
                     "salakot hat", "bolo knife"],
        "pose": "seated on a root against a balete tree, smoking, one foot drawn up"}
HEAD_TOP = None

TRUNK = np.array([-1.0, 14.0])


def _bare_foot(ops, ankle, fwd, ground, s):
    """Broad bare foot: heel, arched instep, ball and five toes. ground: Z of the sole."""
    fw = _n(np.array([fwd[0], fwd[1], 0.0]))
    sd = np.array([-fw[1], fw[0], 0.0])
    M = np.stack([sd, fw, np.array([0, 0, 1.0])], 1)
    c = np.array([ankle[0], ankle[1], ground])
    up = np.array([0, 0, 1.0])
    ops.add(Ellipsoid(c - fw * 0.5 * s + up * 0.65 * s, np.array([0.9, 1.0, 0.85]) * s, M), 0.5)
    ops.add(Cone(ankle, c + fw * 2.2 * s + up * 0.6 * s, 0.85 * s, 0.6 * s), 0.5)
    ops.add(Ellipsoid(c + fw * 2.2 * s + up * 0.5 * s, np.array([1.25, 1.1, 0.55]) * s, M), 0.4)
    inner = -math.copysign(1.0, ankle[0]) * math.copysign(1.0, sd[0])  # big toe on the inner side
    for i, (w, l) in enumerate(((0.42, 1.0), (0.33, 1.02), (0.31, 0.92), (0.29, 0.78), (0.27, 0.6))):
        x = inner * (0.92 - 0.47 * i) * s
        a = c + fw * 2.8 * s + sd * x + up * 0.45 * s
        b = a + fw * l * s + sd * x * 0.12 - up * (0.45 - w) * s
        ops.add(Cone(a, b, w * s, w * s * 1.05), 0.12)


def build(seed=1731):
    global HEAD_TOP
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp, rf = config.fdm_pick, config.r_feature
    h = config.vox(0.172)
    Z = lambda z: H + z  # noqa: E731
    G = H + 0.15
    rng = np.random.default_rng(seed)
    nz = Noise3(1.0, seed)
    up = np.array([0, 0, 1.0])
    pose = dict(scale=1.72, pelvis=(0.0, 3.6, Z(10.6)), pelvis_rot=(-12, 0, 0), chest_rot=(14, 0, -3),
                head_rot=(8, 0, -8), head_scale=1.12, span_mul=1.1, arm_mul=1.12, leg_mul=0.92,
                ankle={-1: (-7.4, -6.2, Z(4.9)), 1: (6.0, -9.4, Z(2.0))},
                knee_pole={-1: (-0.42, -0.6, 1.0), 1: (0.35, -0.8, 1.0)}, toe={-1: (-0.35, -1, 0), 1: (0.25, -1, 0)},
                hand={-1: (-4.6, -6.4, Z(27.4)), 1: (8.6, -6.0, Z(17.5))},
                elbow_pole={-1: (-1.0, -0.2, -0.8), 1: (1.0, 0.5, -0.3)})
    J = solve_pose(pose)
    kn = J[("knee", 1)]  # the left hand lies on the left knee
    pose["hand"][1] = kn + np.array([0.5, 0.6, 2.7])
    J = solve_pose(pose)
    s, hs, Rc, Rp, Rh = J["s"], J["hs"], J["Rc"], J["Rp"], J["Rh"]
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    P = lambda q: J["head"] + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    E = lambda q, r, M=None: Ellipsoid(P(q), np.asarray(r, float) * hs, Rh if M is None else Rh @ M)  # noqa: E731

    f = Field((-R - 0.5, -R - 0.5, H - 0.7), (R + 0.5, R + 0.5, Z(45.0)), h)
    ops = torso_ops(J, belly=1.3, chest_mul=1.2)
    for sx in (-1, 1):
        ops += arm_ops(J, sx, sleeve=1.3, bare_forearm=False)
        ops += leg_ops(J, sx, trouser=1.24)
    ops += [("add", E((0, 0.2, 0.1), (1.95, 2.2, 2.2)), 0.6), ("add", E((0, -0.75, -1.15), (1.7, 1.5, 1.6)), 0.8),
            ("add", Ellipsoid(Pc((0, 1.0, 2.7)), np.array([2.6, 1.6, 1.6]) * s, Rc), 1.0)]  # skull, jaw, bull neck
    f.apply_ops(ops)

    # ---- the coat: locks lying down the trunk and along each limb
    regs = [LockFur([(Pp((0, 0, 0)), Pc((0, 0, 1.5)), 5.6 * s)], (0, 0, -1.0), 1.35, 3.2, 0.5, seed)]
    for i, sx in enumerate((-1, 1)):
        for j, (a, b, r) in enumerate((("sh", "elbow", 1.9), ("elbow", "wrist", 1.6), ("hip", "knee", 2.4), ("knee", "ankle", 1.9))):
            A, B = J[(a, sx)], J[(b, sx)]
            regs.append(LockFur([(A, B, r * s)], _n(_n(B - A) - 0.35 * up), 1.2, 2.9, 0.48, seed + 7 + 4 * i + j))
    quiet = [(P((0, -1.6, 0.6)), P((0, -1.8, -1.6)), 2.0 * hs)]
    quiet += [(J[("wrist", sx)], J[("hand", sx)], 0.9 * s) for sx in (-1, 1)]
    fur_pass(f, regs, regs[0], quiet=quiet, band=1.0)

    strand = lambda X, Y, Z: 0.1 * nz(X * 2.0, Y * 2.0, Z * 0.45)  # noqa: E731

    def lock(p, out, fall, ln, r, k=0.18):
        """A free lock: rooted under the surface at p, leaving along `out`, then falling along `fall`."""
        q = p + out * 0.2 + fall * ln * 0.45
        Q = spline([p - out * 0.5, p + out * 0.3, q, p - out * 0.05 + fall * ln], 3)
        f.add(Displace(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.4, 1], [r * 0.8, r, fp(0.26, 0.5)]).tolist()), strand, 0.12), k=k)

    def limb_locks(A, B, n, ln, r, lo=0.05, hi=0.95):
        """Tapering locks lying along the limb A-B, their tips lifting off it on the under and outer sides."""
        ax = _n(B - A)
        roots = []  # all found before any lock is added, so that no lock grows on another
        for i in range(n):
            d = rng.normal(size=3)
            d[2] = -abs(d[2]) * 0.6
            d = _n(d - ax * (d @ ax))
            p = f.surface_point(A + (B - A) * (lo + (hi - lo) * (i + rng.uniform(0, 0.8)) / n), d, t_max=6.0)
            if p is not None:
                roots.append((p, d))
        locks = OpList()  # applied together: every blend gets its full window
        for p, d in roots:
            under = max(0.0, -d[2])
            fall = _n(ax - up * 0.75 * under * (1 - abs(ax[2])) + d * 0.12)
            L_ = ln * rng.uniform(0.8, 1.25)
            Q = spline([p - d * r * 0.9 - fall * 0.4, p - d * r * 0.45 + fall * L_ * 0.35, p - d * r * 0.1 + fall * L_ * 0.7, p + fall * L_], 3)
            w = np.interp(np.linspace(0, 1, len(Q)), [0, 0.45, 1], [r * 0.9, r, fp(0.2, 0.5)])
            locks.add(Displace(Tube(Q, w.tolist(), exact=True), strand, 0.12), k=0.3)
        f.apply_ops(locks.ops)

    for sx in (-1, 1):
        limb_locks(J[("sh", sx)], J[("elbow", sx)], 16, 3.0, 0.7)
        limb_locks(J[("elbow", sx)], J[("wrist", sx)], 16, 2.6, 0.62, hi=0.68)
        limb_locks(0.6 * J[("hip", sx)] + 0.4 * J[("knee", sx)], J[("knee", sx)], 8, 2.8, 0.7, hi=0.8)
        limb_locks(J[("knee", sx)], J[("ankle", sx)], 18, 2.8, 0.65, lo=0.1, hi=0.7)
    for i in range(16):  # chest hair
        p = f.surface_point(Pc((rng.uniform(-2.0, 2.0), 0, rng.uniform(-1.6, 1.8))), Rc @ np.array([0, -1.0, 0]), t_max=9.0)
        if p is not None:
            lock(p, np.array([0, -1.0, 0]), _n(np.array([rng.uniform(-0.3, 0.3), -0.12, -1.0])), rng.uniform(1.8, 2.8), 0.5)

    # ---- face
    f.add(E((0, -1.75, 0.62), (1.5, 0.55, 0.42)), k=0.35)  # heavy brow
    for sx in (-1, 1):
        f.add(E((sx * 1.0, -1.75, -0.55), (0.62, 0.55, 0.42)), k=0.3)  # cheekbones
        f.sub(E((sx * 0.72, -2.3, 0.08), (0.46, 0.5, 0.33)), k=0.15)  # sockets
        f.add(Sphere(P((sx * 0.7, -1.85, 0.06)), 0.33 * hs), k=0.03)  # eyes
        for dz, tilt in ((0.27, 14), (-0.25, -6)):  # lids, the upper one slanting to the nose
            f.add(E((sx * 0.7, -2.08, 0.06 + dz), (0.48, 0.2, 0.13), rot_matrix(0, -sx * tilt, 0)), k=0.07)
        f.add(E((sx * 0.68, -2.22, 0.66), (0.72, 0.26, 0.22), rot_matrix(0, -sx * 16, 0)), k=0.12)  # bushy eyebrows
        f.add(Ellipsoid(P((sx * 2.05, 0.15, -0.2)), np.array([fp(0.34, 0.42), 0.62, 0.95]) * hs, Rh @ rot_matrix(0, sx * 12, -sx * 25)), k=0.15)  # ears
        f.sub(E((sx * 2.4, -0.05, -0.15), (0.26, 0.32, 0.55)), k=0.08)
    f.add(Cone(P((0, -2.05, 0.25)), P((0, -2.6, -0.6)), 0.3 * hs, 0.46 * hs), k=0.2)  # broad flat nose
    for sx in (-1, 1):
        f.add(Sphere(P((sx * 0.5, -2.35, -0.72)), 0.36 * hs), k=0.14)
        f.sub(Sphere(P((sx * 0.3, -2.72, -0.95)), 0.17 * hs), k=0.06)
    f.add(E((0, -2.1, -1.35), (0.95, 0.42, 0.24)), k=0.12)  # thick lips
    f.add(E((0, -2.05, -1.82), (0.85, 0.42, 0.26)), k=0.12)
    f.sub(Tube([P((x, -2.55 + 0.25 * x * x, -1.58 - 0.1 * x * x)) for x in np.linspace(-0.9, 0.9, 7)], [0.12 * hs] * 7), k=0.06)

    # ---- the cigar, from the mouth through the right fist
    mouth, hand = P((-0.42, -2.0, -1.58)), J[("hand", -1)]
    ca = _n(hand - mouth)
    end = hand + ca * 3.9
    f.add(Tube([mouth, mouth + (hand - mouth) * 0.6, end], [0.85, 1.1, 1.35], exact=True), k=0.03)
    e1 = _n(np.cross(ca, up))
    e2 = np.cross(e1, ca)
    L = float(np.linalg.norm(end - mouth))
    if not config.FDM:  # the wrapper's spiral seam
        Q = []
        for t in np.linspace(0.05, 0.93, 90):
            a = 2 * math.pi * t * 5.0
            Q.append(mouth + ca * t * L + (e1 * math.cos(a) + e2 * math.sin(a)) * (0.86 + 0.48 * t))
        f.sub(Tube(Q, [0.1] * len(Q)), k=0.04)
    f.add(Torus(hand + ca * 2.2, ca, 1.18, 0.24), k=0.05)  # leaf band
    f.sub(Torus(end + ca * 0.25, ca, 1.36, 0.17), k=0.05)  # char line behind the ember
    for i in range(9):  # crumbling ember
        a = 2 * math.pi * i / 9
        f.add(Sphere(end + ca * rng.uniform(0.6, 1.0) + (e1 * math.cos(a) + e2 * math.sin(a)) * 0.78, rng.uniform(0.42, 0.58)), k=0.08)
    fb, fd = fist_ops(hand, ca, _n(hand - J[("elbow", -1)]) * 0.6 + np.array([-0.7, -0.5, 0.2]), s=1.72, rh=1.0)
    f.apply_ops(fb + fd)
    f.add(Cone(J[("wrist", -1)], hand, 0.8 * s, 0.7 * s), k=0.4)

    # ---- mane and beard
    f.add(Displace(E((0, 0.65, 0.65), (2.08, 2.1, 2.1)), strand, 0.12), k=0.25)
    for layer in range(3):
        n = 15
        for j in range(n):
            a = math.radians(-118 + 236 * (j + 0.5 * (layer % 2)) / (n - 1))
            if abs(a) > math.radians(122):
                continue
            c, sn = math.cos(a), math.sin(a)
            zt = (2.4, 1.6, 0.6)[layer]
            wd = (0.9, 1.75, 2.15)[layer]
            r1, r2 = P((wd * sn, 0.5 + wd * c, zt)), P((2.25 * sn, 0.55 + 2.3 * c, zt - 1.7))
            out = _n(np.array([r2[0] - J["head"][0], r2[1] - J["head"][1], 0.0]))
            ln = rng.uniform(2.6, 4.4) + 1.0 * max(0.0, c)
            r3 = r2 + out * rng.uniform(0.5, 1.3) - up * ln * 0.6 + rng.uniform(-0.4, 0.4, 3)
            r4 = r3 + out * rng.uniform(0.0, 1.1) - up * ln * 0.5 + rng.uniform(-0.5, 0.5, 3)
            Q = spline([P((0.5 * wd * sn, 0.4 + 0.5 * wd * c, zt + 0.25)), r1, r2, r3, r4], 4)
            f.add(Displace(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.5, 1], [0.5, 0.72, fp(0.28, 0.5)]).tolist()), strand, 0.12), k=0.08)
    for sx in (-1, 1):  # forelocks from a ragged parting, swept aside over the forehead
        for j in range(6):
            x = 0.08 + 0.17 * j
            Q = spline([P((sx * 0.1, 0.7 - 0.25 * j, 2.75 - 0.03 * j)), P((sx * (0.35 + x), -0.95 - 0.12 * (5 - j), 2.05)),
                        P((sx * (0.75 + 1.05 * x), -1.55 + 0.6 * x, 1.45 - 0.1 * j)),
                        P((sx * (1.35 + 0.75 * x), -1.35 + 0.8 * x, 0.55 - 0.18 * j + rng.uniform(-0.15, 0.15)))], 4)
            f.add(Displace(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.5, 1], [0.55, 0.66, fp(0.28, 0.5)]).tolist()), strand, 0.12), k=0.08)
    for row, (n, y0, z0, ln0) in enumerate(((11, -1.25, -1.7, 2.2), (9, -1.75, -2.25, 3.4))):  # beard
        for j in range(n):
            u = -1 + 2 * j / (n - 1)
            p = P((1.75 * u * (1 - 0.25 * row), y0 + 0.95 * u * u, z0 + 0.75 * u * u))
            d = Rh @ _n(np.array([0.6 * u, -0.75 + 0.5 * u * u, -0.2]))
            tip = p + d * 1.2 * hs * 0.6 - up * (ln0 * (1.1 - 0.5 * abs(u)) + rng.uniform(-0.3, 0.6)) + np.array([rng.uniform(-0.3, 0.3), 0, 0])
            Q = spline([p, p + d * 1.0, 0.5 * (p + d * 1.4 + tip), tip], 3)
            f.add(Displace(Tube(Q, np.interp(np.linspace(0, 1, len(Q)), [0, 0.4, 1], [0.6, 0.72, fp(0.28, 0.5)]).tolist()), strand, 0.12), k=0.08)
    for sx in (-1, 1):  # moustache over the upper lip
        Q = spline([P((sx * 0.12, -2.4, -1.12)), P((sx * 0.7, -2.4, -1.25)), P((sx * 1.25, -2.1, -1.75)), P((sx * 1.45, -1.95, -2.5))], 3)
        f.add(Displace(Tube(Q, np.linspace(0.42, fp(0.3, 0.5), len(Q)).tolist()), strand, 0.12), k=0.08)
    HEAD_TOP = float(P((0, 0.6, 2.75))[2] - H)

    # ---- left hand on the knee, bare feet
    ho = OpList()
    wr = J[("wrist", 1)]
    fw = _n(kn + np.array([-0.3, -3.2, 1.0]) - wr)
    _hand(ho, wr, fw, np.array([0.0, -0.25, -1.0]), s=1.95, spread=13.0, curl=20.0, talon=0.4, thumb_curl=12.0)
    _bare_foot(ho, J[("ankle", 1)], J[("toe", 1)], Z(0.35), 1.72)
    _bare_foot(ho, J[("ankle", -1)], J[("toe", -1)], Z(3.35), 1.72)
    f.apply_ops(ho.ops)

    # ---- bahag and belt
    bn = Rp @ np.array([0, -0.12, 1.0])
    bc = Pp((0, -0.25, 1.35))
    ring = []
    for a in np.linspace(0, 2 * math.pi, 41):
        d = Rp @ np.array([math.sin(a), -math.cos(a), 0.12 * -math.cos(a)])
        q = f.surface_point(bc, d, t_max=8.5)
        if q is not None:
            ring.append(q)
    f.add(Tube(ring, [0.62] * len(ring)), k=0.12)
    f.add(Tube([q - up * 0.95 for q in ring], [0.5] * len(ring)), k=0.12)
    kf = f.surface_point(bc, Rp @ np.array([0, -1.0, 0]), t_max=9.0)
    f.add(Box(kf + np.array([0, -0.3, -0.45]), (1.0, 0.45, 0.95), 0.3), k=0.1)  # knot plate of the belt
    f.sub(Torus(kf + np.array([0, -0.75, -0.45]), (0, -1.0, 0), 0.5, 0.13), k=0.04)
    f.add(_flap(kf + np.array([0, 0.1, -0.7]), (1.0, 0, 0), (0, -1.0, 0), 6.6, 1.7, 2.2, fp(0.95, 1.2), 0.3, 3, seed, lean=0.0, jag=0.7), k=0.15)

    # ---- the balete: a trunk of fused roots
    bark = lambda X, Y, Z: 0.2 * nz(X * 1.3, Y * 1.3, Z * 0.28) + 0.08 * nz(X * 3.0, Y * 3.0, Z * 0.8)  # noqa: E731
    T = lambda pts, r0, r1, k=0.35, n=4: f.add(Displace(Tube(*(lambda Q: (Q, np.linspace(r0, r1, len(Q)).tolist()))(spline(pts, n))), bark, 0.3), k=k)  # noqa: E731
    tc = np.array([TRUNK[0], TRUNK[1], 0.0])
    f.add(Displace(Cone(tc + up * (G - 1), tc + up * Z(35.0), 5.6, 4.3), bark, 0.3), k=0.1)
    n = 13
    for j in range(n):  # roots winding down the trunk and running out as buttresses
        a = 2 * math.pi * j / n + rng.uniform(-0.12, 0.12)
        tw = rng.choice([-1, 1]) * rng.uniform(0.25, 0.7)
        c = lambda t, r: tc + np.array([math.cos(a + tw * t), math.sin(a + tw * t), 0.0]) * r  # noqa: E731,B023
        foot = c(0, 5.6)
        lim = 9.0
        while lim > 6.0 and np.hypot(*c(0, lim)[:2]) > R_top - 1.3:
            lim -= 0.3
        T([c(1, 3.7) + up * Z(36.5 + rng.uniform(-1.5, 2.5)), c(0.75, 4.5) + up * Z(27), c(0.4, 5.1) + up * Z(16),
           foot + up * Z(6.5), c(0, 0.5 * (5.8 + lim)) + up * Z(2.2), c(0, lim) + up * (G - 0.2)], rng.uniform(0.8, 1.2), rng.uniform(1.1, 1.5))
    for j in range(7):  # splintered top
        a = 2 * math.pi * j / 7 + 0.3
        b = tc + np.array([math.cos(a) * 2.9, math.sin(a) * 2.9, Z(34.5)])
        f.add(Displace(Cone(b, b + np.array([math.cos(a) * 0.5, math.sin(a) * 0.5, rng.uniform(3.0, 6.5)]), 1.6, fp(0.45, 0.6)), bark, 0.3), k=0.3)
    # the seat: a great root rising from the trunk, over the ground, and a lower one under the drawn-up foot
    T([tc + up * Z(6.0), np.array([-0.4, 7.5, Z(5.6)]), np.array([0.2, 2.6, Z(4.3)]), np.array([1.6, -2.8, Z(1.8)]), np.array([2.4, -6.4, G - 0.6])], 4.6, 2.0, k=0.5)
    T([tc + np.array([-3, -2, Z(7.0)]), np.array([-8.0, 6.5, Z(5.0)]), np.array([-9.0, 0.5, Z(2.6)]), np.array([-8.6, -6.5, Z(1.5)]),
       np.array([-9.6, -12.2, Z(0.9)]), np.array([-12.0, -17.0, G - 0.5])], 2.2, 1.5, k=0.5)
    f.add(Displace(Ellipsoid((-8.3, -8.0, Z(1.4)), (2.5, 4.2, 2.1)), bark, 0.3), k=0.5)  # knot in it, under the foot
    # the limb over his left shoulder, and its aerial roots
    lb = [tc + np.array([2.0, 0, Z(29.0)]), np.array([6.5, 13.0, Z(34.0)]), np.array([12.0, 11.0, Z(36.5)]), np.array([17.0, 7.5, Z(36.0)]), np.array([19.0, 5.4, Z(37.5)])]
    T(lb, 3.0, 1.15, k=0.8)
    T([lb[2], np.array([13.6, 13.0, Z(39.0)]), np.array([14.2, 14.6, Z(42.0)])], 1.5, 0.8, k=0.4)  # broken side branch
    for (x0, y0, z0, x1, y1, r) in ((10.0, 11.9, 35.5, 11.6, 14.6, 0.95), (13.4, 10.0, 36.0, 14.6, 10.4, 0.85), (16.8, 7.6, 35.6, 18.6, 7.4, 0.95), (14.9, 9.0, 36.0, 17.6, 9.6, 0.75)):
        w = lambda: rng.uniform(-0.5, 0.5, 3) * [1, 1, 0]  # noqa: E731
        A, B = np.array([x0, y0, Z(z0)]), np.array([x1, y1, G - 0.3])
        T([A, A + (B - A) * 0.3 + w(), A + (B - A) * 0.62 + w(), A + (B - A) * 0.88 + w(), B], r, r * 1.35, k=0.35)
        for a in (0.5, 2.6, 4.6):  # splayed foot
            d = np.array([math.cos(a + x1), math.sin(a + x1), 0.0])
            T([B + up * 2.4, B + d * 1.2 + up * 0.9, B + d * 2.4], r * 0.8, 0.5, k=0.3)

    # ---- the traveller's salakot, lying tilted, and his bolo
    hc, hM = np.array([13.2, -11.6, G + 0.1]), rot_matrix(-14, 16, 0)
    ax = hM @ up
    rb, ht, th = 4.4, 3.0, fp(0.0, 0.3)

    def hat(X, Y, Z):
        dx, dy, dz = X - hc[0], Y - hc[1], Z - hc[2]
        t = dx * ax[0] + dy * ax[1] + dz * ax[2]
        r = np.sqrt(np.maximum(dx * dx + dy * dy + dz * dz - t * t, 0))
        u = dx * hM[0, 0] + dy * hM[1, 0] + dz * hM[2, 0]
        v = dx * hM[0, 1] + dy * hM[1, 1] + dz * hM[2, 1]
        prof = 0.7 + ht * (1 - r / rb) + 0.35 * np.cos(np.clip(r / rb, 0, 1) * math.pi)  # a cone with a soft flare
        ribs = 0.09 * np.cos(16 * np.arctan2(v, u)) * np.clip(r / 1.2, 0, 1) + 0.05 * np.cos(r * 2 * math.pi / 0.9)
        return np.maximum(np.maximum((t - prof - ribs - th) * 0.8, -t - 1.6), r - rb)

    f.add(Func(hat, hc - 6.0, hc + 6.0), k=0.05)
    f.add(Sphere(hc + ax * (ht + 1.2 + th), 0.6), k=0.12)  # finial
    f.add(Torus(hc + ax * 0.45, ax, rb - 0.1, fp(0.3, 0.45)), k=0.06)  # bound brim

    kb = np.array([1.2, -17.0, G - 0.3])  # the bolo, stuck in the ground
    kd = _n(np.array([0.32, 0.1, 1.0]))
    kf2 = _n(np.array([0.25, -1.0, 0.0]) - kd * (np.array([0.25, -1.0, 0.0]) @ kd))
    kw = np.cross(kd, kf2)
    Mk = np.stack([kw, kf2, kd], 1)
    f.add(Box(kb + kd * 2.3, (0.95, fp(0.38, 0.55), 2.4), 0.12, Mk), k=0.02)
    f.add(Box(kb + kd * 4.0 + kw * 0.1, (0.72, fp(0.38, 0.55), 1.2), 0.12, Mk), k=0.2)
    f.add(Torus(kb + kd * 5.3, kd, 0.5, 0.26), k=0.1)
    f.add(Tube(spline([kb + kd * 5.0, kb + kd * 6.6, kb + kd * 7.9 + kw * 0.35], 3), [0.55, 0.5, 0.5, 0.52, 0.56, 0.6, 0.68]), k=0.08)

    # ---- cigar stubs and stones
    for (x, y, yaw) in ((-2.6, -13.6, 35), (-4.2, -18.2, -50)):
        d = rot_matrix(0, 0, yaw) @ np.array([1.3, 0, 0])
        c = np.array([x, y, G + 0.55])
        f.add(Cone(c - d, c + d + up * 0.15, 0.78, 0.92), k=0.03)
        f.sub(Torus(c + d * 0.4, d, 0.98, 0.14), k=0.03)
        f.sub(Sphere(c + d * 1.85 + up * 0.15, 0.55), k=0.1)
    crag = lambda X, Y, Z: 0.25 * nz(X * 0.9, Y * 0.9, Z * 0.9)  # noqa: E731
    for (x, y, r) in ((7.0, -18.6, 1.4), (19.6, -5.0, 1.8), (17.4, -2.6, 1.1), (-17.6, -8.0, 1.9), (-19.6, -4.4, 1.2), (-17.0, 11.0, 1.5)):
        f.add(Displace(Ellipsoid((x, y, G), (r, r * 0.8, r * 0.75)), crag, 0.3), k=0.2)

    # ---- clip to the base
    X, Y, Zg = f.grid()
    low = np.clip((np.broadcast_to(Zg, f.d.shape) - Z(6.0)) / 6.0, 0, 1)  # the crown may use the full footprint
    rr = np.sqrt(np.broadcast_to(X, f.d.shape) ** 2 + np.broadcast_to(Y, f.d.shape) ** 2)
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, rr - (R_top - 0.3) - 0.6 * low).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        keep = [q for q in parts if q.volume() > 0.5 and q.bounding_box()[2] < H]
        print("dropped", [(round(q.volume(), 2), [round(v, 1) for v in q.bounding_box()]) for q in parts if q not in keep])
        m = keep[0]
        for q in keep[1:]:
            m = m + q
    base, _ = textured_base(D, "earth", seed=seed)
    return base + m


def measure_height(m):
    """Top of the head above the base top."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/kapre.py",
#  "items": [
#   {"id": "detail:kapre", "name": "Kapre", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 36.0, "preview": "dnd-minis/previews/detail/kapre.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["giant"],
#     "environment": ["forest", "jungle"],
#     "features": ["aerial roots", "balete tree", "beard", "bolo knife", "giant cigar", "salakot hat", "shaggy hair", "wild mane"],
#     "gear": ["belt", "cigar", "loincloth"],
#     "origin": ["philippine"],
#     "pose": ["seated on a root against a balete tree, smoking, one foot drawn up"],
#     "race": ["kapre"],
#     "role": ["tree-dwelling trickster"],
#     "weapons": ["fists"]}}
#  ]}
# ///
