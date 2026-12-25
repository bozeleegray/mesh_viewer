"""Valkyrie, Medium, 25 mm base: a chooser of the slain from Norse mythology, as the Eddic poems describe her: helmeted, in a coat of mail, with shield and a spear whose head shines, and a cloak of swan feathers. She stands on a battlefield among broken weapons, her spear raised, her round shield on her arm, looking down for the fallen she will choose.

Built here:
- A slender woman on the human kit (`human.solve_pose`, `torso_ops`, `arm_ops`, `leg_ops`, `boot_ops`),
  left foot forward, head bowed; the face of `bandit_kit.head_ops`.
- A knee-length mail coat with short sleeves (`tailor.mail_texture`) over a tunic, a belt, leather boots.
- The rounded nasal helm of `human_fighter.helm_ops` and a long three-strand braid down her back.
- A swan-feather cloak from shoulders to calves: staggered rows of small feathers, long ones at the hem.
- A spear held upright in her right fist, leaf-shaped head; a round planked shield with a domed boss and
  rim on her left forearm.
- A broken sword (`parts.sword_ops`), a broken spear shaft and a dropped helmet on the ground.

Base (earth): a trampled battlefield.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Sphere, field_from_ops, frame, rot_matrix
from detailed.bandit_kit import head_ops
from detailed.canine import _basis, _n
from detailed.folk import Dress, Torus
from detailed.goblin_boss import Disc
from detailed.human import (Blade, Inter, Plane, add_strap, arm_ops, boot_ops, fist_ops, leg_ops, solve_pose,
                            surface_ring, torso_ops)
from detailed.human_fighter import helm_ops
from detailed.parts import sword_ops
from detailed.tailor import mail_texture
from detailed.undead import Tube

META = {"name": "Valkyrie", "diam": 25.0, "size": "M", "height": 24.7, "color": (176, 172, 166)}
TAGS = {"category": "monster", "race": "valkyrie", "creature_type": "celestial", "role": "chooser of the slain",
        "weapons": ["spear"], "gear": ["round shield", "helmet", "swan-feather cloak"], "armor": "mail",
        "features": ["helmet", "mail coat", "braided hair", "swan-feather cloak", "battlefield"],
        "pose": "standing with spear raised and shield on arm, looking down"}
HEAD_TOP = None
SC = 0.78
CROWN = 23.4


def pose(H):
    g = H - 0.1
    za = g + 1.35 * SC
    p = {"scale": SC, "head_scale": 1.16, "pelvis": (0.0, 0.0, 0.0), "span_mul": 0.9,
         "pelvis_rot": (0, 0, 6), "chest_rot": (3, 0, -4), "head_rot": (11, 0, -8),
         "ankle": {-1: (-1.6, 1.2, za), 1: (1.5, -2.2, za)},
         "toe": {-1: (-0.35, -1.0, 0), 1: (0.15, -1.0, 0)},
         "hand": {-1: (-5.0, -2.0, 0.0), 1: (4.8, -2.8, 0.0)},
         "elbow_pole": {-1: (-0.7, 0.6, -0.8), 1: (0.9, 0.6, -0.5)}}
    J = solve_pose(p)
    p["pelvis"] = (0.0, 0.0, H + CROWN - (J["crown"][2] - J["pelvis"][2]))
    J = solve_pose(p)
    p["hand"] = {-1: (-5.1, -2.0, float(J["chest"][2]) + 0.6), 1: (4.6, -2.9, float(J["pelvis"][2]) + 1.2)}
    return p, g


def cloak_y(x, z, zt, y0):
    """Outer mid-surface of the cloak: falls away behind her with depth and wraps forward at the sides."""
    d = np.clip(zt - z, 0.0, None)
    return y0 + 0.17 * d - 0.085 * x * x + 0.22 * np.sin(1.9 * x) * np.clip(d / 8.0, 0.0, 1.0)


def cloak_hw(z, zt):
    d = np.clip(zt - z, 0.0, None)
    return 3.3 + 1.7 * np.clip(d / 12.0, 0.0, 1.0)


class Cloak:
    """Prim: a sheet of thickness t following cloak_y between heights zb and zt."""

    def __init__(self, zt, zb, y0, t):
        self.zt, self.zb, self.y0, self.t, self.pad = zt, zb, y0, t, 0.6

    def bbox(self):
        return (np.array([-5.8, self.y0 - 3.2, self.zb - 0.5]),
                np.array([5.8, self.y0 + 0.17 * (self.zt - self.zb) + 1.5, self.zt + 0.8]))

    def __call__(self, X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        rr = 0.3
        d1 = np.abs(Y - cloak_y(X, Z, self.zt, self.y0)) * 0.75 - self.t / 2 + rr
        d2 = np.abs(X) - cloak_hw(Z, self.zt) + rr
        d3 = np.maximum(Z - self.zt, self.zb - Z) + rr
        q = np.stack([np.maximum(d1, 0), np.maximum(d2, 0), np.maximum(d3, 0)])
        return np.sqrt((q ** 2).sum(0)) + np.minimum(np.maximum(np.maximum(d1, d2), d3), 0) - rr


def feather(f, x, z, length, hw, zt, y0, t, lift, splay=0.0):
    """One feather laid on the outer face of the cloak, its root at (x, z), pointing down."""
    def surf(x_, z_):
        return np.array([x_, cloak_y(x_, z_, zt, y0) + 0.6 * t, z_])
    a, b = surf(x, z), surf(x + splay, z - length)
    n = _n(np.array([0.17 * x, 1.0, 0.17]))
    b = b + n * lift
    d = _n(b - a)
    w = _n(np.cross(n, d))
    n = np.cross(d, w)
    L = float(np.linalg.norm(b - a))
    tf = config.fdm_pick(0.42, 0.75)
    R = np.stack([w, n, d], 1)
    f.add(Ellipsoid((a + b) / 2, (hw, tf, L * 0.54), R), k=0.04)
    f.sub(Cone(a + d * 0.2 + n * (tf + 0.05), b - d * 0.9 + n * (tf + 0.03), 0.1, 0.08), k=0.03)  # shaft


def braid(f, pts, r):
    """Three-strand plait along the polyline pts: overlapping slanted lobes, left and right in turn."""
    pts = np.asarray(pts, float)
    seg = np.linalg.norm(np.diff(pts, axis=0), axis=1)
    s = np.concatenate([[0], np.cumsum(seg)])
    step = r * 0.95
    for a, b in zip(pts[:-1], pts[1:]):
        f.add(Cone(a, b, r * 0.55), k=0.08)
    for i, u in enumerate(np.arange(0, s[-1] - 0.3, step)):
        c = np.array([np.interp(u, s, pts[:, k]) for k in range(3)])
        d = _n(np.array([np.interp(u + 0.5, s, pts[:, k]) for k in range(3)]) - c)
        side = _n(np.cross(d, (0, 1.0, 0)))
        sg = 1 if i % 2 else -1
        rr = r * (1.0 - 0.3 * u / s[-1])
        ax = _n(d * 0.8 + side * sg * 0.75)
        f.add(Ellipsoid(c + side * sg * rr * 0.42, (rr * 0.72, rr * 0.72, rr * 1.25), _basis(ax, (0, 1.0, 0))), k=0.04)
    e, d = pts[-1], _n(pts[-1] - pts[-2])
    f.add(Torus(e - d * 0.35, d, r * 0.45, config.r_feature(0.28)), k=0.05)  # binding
    f.add(Cone(e - d * 0.3, e + d * 1.3, config.r_feature(0.42), config.r_feature(0.22)), k=0.08)  # tuft


def shield(f, c, nrm):
    """Planked round shield: rim, eight radial plank grooves, domed boss on a flange."""
    rf = config.r_feature
    n = _n(nrm)
    M = _basis(n, (0, 0, 1.0))
    a_, b_ = M[:, 0], M[:, 1]
    Rs, t = 5.0, config.fdm_pick(0.9, 1.2)
    f.add(Disc(c, n, Rs, t, rr=0.2), k=0.05)
    front = c + n * t / 2
    W = lambda x, y, z=0.0: front + a_ * x + b_ * y + n * z  # noqa: E731
    for i in range(8):
        a = 2 * math.pi * (i + 0.5) / 8
        u, v = math.cos(a), math.sin(a)
        f.sub(Cone(W(1.7 * u, 1.7 * v, 0.04), W((Rs - 0.6) * u, (Rs - 0.6) * v, 0.04), 0.15), k=0.04)
    f.add(Torus(c, n, Rs - 0.1, max(t * 0.6, rf(0.45))), k=0.05)
    f.add(Torus(W(0, 0, 0.02), n, 1.65, rf(0.3)), k=0.05)
    f.add(Inter(Sphere(W(0, 0, -0.5), 1.5), Plane(W(0, 0, 0.0), -n), 0.05), k=0.08)
    for i in range(8):
        a = 2 * math.pi * i / 8
        f.add(Sphere(W((Rs - 0.75) * math.cos(a), (Rs - 0.75) * math.sin(a), 0.02), rf(0.25)), k=0.03)


def battlefield(H, R_top):
    """A snapped sword, a broken spear shaft and a dropped helmet lying on the ground."""
    rf = config.r_feature
    g = []
    # broken sword, lying flat: snapped blade with a jagged end, the point a little way off
    tip = np.array([0.2, -8.9, H + 0.4])
    d = _n((-1.0, 0.16, 0.0))
    u, v, w = frame(d)
    R0 = np.stack([u, v, w], 1)
    spin = math.degrees(math.atan2(-R0[2, 0], R0[2, 1]))  # local y (blade thickness) up
    if (R0 @ rot_matrix(0, 0, spin))[2, 1] < 0:
        spin += 180.0
    g += sword_ops(tip, d, blade_len=3.8, spin=spin)
    side = np.cross((0, 0, 1.0), d)
    for k, off in enumerate((-0.6, 0.45)):  # jagged break
        q = tip + side * off - d * (0.1 - 0.35 * k)
        g.append(("sub", Box(q, (0.7, 0.7, 1.0), 0.02, rot_matrix(0, 0, 40 + 20 * k)), 0.02))
    p0 = np.array([2.2, -9.3, H + 0.3])
    g += [("add", Blade([p0, p0 + (1.2, 0.1, 0), p0 + (2.7, 0.35, 0)], [0.85, 0.8, 0.05], 0.8, (0, 0, 1.0)), 0.05),
          ("add", Cone(p0 + (0.2, 0, -0.3), p0 + (1.9, 0.2, -0.3), 0.45, 0.35), 0.15)]
    # broken spear shaft in two pieces, splintered ends, the head still on one
    for a, b in (((-9.2, 2.4), (-6.0, 6.2)), ((-5.4, 7.6), (-2.6, 8.9))):
        a, b = np.array([a[0], a[1], H + 0.45]), np.array([b[0], b[1], H + 0.45])
        g.append(("add", Cone(a, b, 0.55, 0.55), 0.05))
        e = _n(b - a)
        for off in (-0.25, 0.25):
            sd = np.cross((0, 0, 1.0), e) * off
            end, out = (b, e) if a[0] < -8 else (a, -e)
            g.append(("add", Cone(end + sd, end + sd * 1.8 + out * (0.9 + off), 0.35, rf(0.2)), 0.05))
    a, e = np.array([-9.2, 2.4, H + 0.4]), _n((-0.64, -0.76, 0))
    g.append(("add", Cone(a, a + e * 0.5, 0.65, 0.6), 0.1))
    g.append(("add", Blade([a + e * 0.3, a + e * 1.1, a + e * 2.3], [0.4, 0.8, 0.0], 0.75, (0, 0, 1.0)), 0.1))
    # dropped helmet, tipped on its side
    c = np.array([7.2, 4.6, H + 0.9])
    ax = _n((0.55, -0.45, 0.7))
    dome = Ellipsoid(c, (1.75, 1.75, 1.9), _basis(ax, (0, 0, 1.0)))
    g.append(("add", Inter(dome, Plane(c - ax * 0.25, -ax), 0.05), 0.0))
    g.append(("sub", Ellipsoid(c - ax * 0.35, (1.05, 1.05, 1.1), _basis(ax, (0, 0, 1.0))), 0.05))
    g.append(("add", Torus(c - ax * 0.2, ax, 1.65, rf(0.33)), 0.05))
    M = _basis(ax, (0, 0, 1.0))
    for k in (0, 1):  # crossed ridge straps over the dome
        pts = [c + 1.8 * (math.cos(t) * M[:, k] + 1.05 * math.sin(t) * ax) for t in np.linspace(0.05, math.pi - 0.05, 11)]
        g += [("add", Cone(a_, b_, rf(0.26)), 0.05) for a_, b_ in zip(pts[:-1], pts[1:])]
    ground = field_from_ops(g, config.vox(0.09), pad=0.6)
    Xg, Yg, Zg = ground.grid()
    ground.d = np.maximum(ground.d, (H - 0.6) - np.broadcast_to(Zg, ground.d.shape)).astype(np.float32)
    ground.d = np.maximum(ground.d, np.sqrt(Xg ** 2 + Yg ** 2) - (R_top - 0.2)).astype(np.float32)
    return ground.to_manifold()


def build(seed=2113):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rf = config.r_feature
    p, g = pose(H)
    J = solve_pose(p)
    s, hs, Rh, Rc, Rp = J["s"], J["hs"], J["Rh"], J["Rc"], J["Rp"]
    pel, chest = J["pelvis"], J["chest"]
    Pc = lambda q: chest + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    up = np.array([0, 0, 1.0])
    fwd = np.array([0, -1.0, 0])
    ops = torso_ops(J, belly=-0.4, chest_mul=0.95)
    det = []
    for sx in (-1, 1):
        ops.append(("add", Ellipsoid(Pc((sx * 1.3, -1.35, 0.35)), np.array([1.3, 1.05, 1.15]) * s, Rc), 0.6))
        ops += arm_ops(J, sx, sleeve=0.92)
        ops += leg_ops(J, sx, trouser=0.95)
        bb, bd = boot_ops(J, sx, cuff=True, top=0.55, ground=g)
        ops += bb
        det += bd
    hb, hd, P = head_ops(J, ears=False, hair=None, jaw=0.82)
    f = Field((-R_top, -R_top, H - 0.7), (R_top, R_top, H + 33.0), config.vox(config.fdm_pick(0.095, 0.1)))
    f.apply_ops(ops + det + hb)
    for op, q, k in hd:
        f.apply(q, op, k)
    # ---- tunic under a knee-length mail coat
    zw = pel[2] + 1.4 * s
    zk = min(J[("knee", 1)][2], J[("knee", -1)][2])
    skw = dict(flare=0.17, folds=(0.14, 12), hem_amp=0.08, yaw=6)
    tunic = Dress((pel[0], pel[1] - 0.35, 0), 2.6 * s, 2.35 * s, zw, zk - 0.3, bead=config.fdm_pick(0.3, 0.5),
                  seed=seed, **skw)
    mail = Dress((pel[0], pel[1] - 0.35, 0), 2.95 * s, 2.7 * s, zw + 0.3, zk + 1.1, bead=config.fdm_pick(0.32, 0.55),
                 seed=seed + 1, **skw)
    f.add(tunic, k=0.2)
    f.add(mail, k=0.25)
    for sx in (-1, 1):  # short mail sleeves with a rolled edge
        sh, el = J[("sh", sx)], J[("elbow", sx)]
        au = _n(el - sh)
        end = sh + au * 3.0 * s
        f.add(Cone(sh, end, 1.45 * s, 1.3 * s), k=0.3)
        f.add(Torus(end, au, 1.18 * s, rf(0.3)), k=0.08)
    arms = [(J[("sh", sx)], J[("elbow", sx)]) for sx in (-1, 1)]

    def in_mail(X):
        ok = (X[:, 2] > mail.zb + 0.35) & (X[:, 2] < J["neck"][2] - 0.4)
        near = np.hypot(X[:, 0] - pel[0], X[:, 1] - pel[1] + 0.35) < 4.6
        for sh, el in arms:  # no rings on the forearms and hands
            ab = el - sh
            t = (X - sh) @ ab / float(ab @ ab)
            near &= ~((t > 0.66) & (np.linalg.norm(X - sh - np.outer(t, ab), axis=1) < 1.6))
        return ok & near

    mail_texture(f, in_mail, (pel[0], pel[1], 0), up, (0, 1.0, 0), config.fdm_pick(0.8, 1.3), config.fdm_pick(0.11, 0.1))
    f.add(Torus(J["neck"] - up * 0.7 * s, _n(up - fwd * 0.3), 1.3 * s, rf(0.3)), k=0.08)  # neck edge
    waist = pel + up * 1.6 * s
    ring = surface_ring(f, waist, up, fwd, 0.3, n=44, out=0.08)
    add_strap(f, ring, waist, config.fdm_min(0.85, 1.15), config.fdm_min(0.5, 1.0), k=0.08)
    bk = f.surface_point(waist, fwd, t_max=7.0)
    if bk is not None:
        f.add(Box(bk, (0.65, 0.4, 0.55), 0.15), k=0.05)
        f.sub(Box(bk + fwd * 0.4, (0.28, 0.25, 0.22), 0.05), k=0.02)
    # ---- swan-feather cloak
    zt = float(J["neck"][2]) - 0.7
    y0 = float(chest[1]) + 2.0
    zb = H + 4.6
    t = config.fdm_pick(0.95, 1.25)
    f.add(Cloak(zt, zb, y0, t), k=0.2)
    if config.FDM:  # a cord along each side edge, where the slanting sheet would end in a thin wedge
        for sx in (-1, 1):
            zz = np.linspace(zt - 0.4, zb + 0.6, 12)
            xx = sx * (cloak_hw(zz, zt) - 0.35)
            f.add(Tube(list(np.stack([xx, cloak_y(xx, zz, zt, y0), zz], 1)), [0.75] * len(zz)), k=0.1)
    for sx in (-1, 1):  # over the shoulders, with a clasp at each
        sh = J[("sh", sx)]
        back = np.array([sx * 2.7, cloak_y(sx * 2.7, zt - 0.4, zt, y0), zt - 0.4])
        top = sh + np.array([-sx * 0.5, 0.2, 1.1 * s])
        front = sh + np.array([-sx * 0.9, -1.45 * s, 0.35])
        f.add(Cone(back, top, 0.75, 0.75), k=0.45)
        f.add(Cone(top, front, 0.75, 0.55), k=0.3)
        f.add(Disc(front + fwd * 0.3, _n((sx * 0.2, -1.0, 0.3)), 0.75, config.fdm_pick(0.7, 1.0), rr=0.15), k=0.05)
    f.add(Cone((-2.6, y0 - 0.55, zt - 0.3), (2.6, y0 - 0.55, zt - 0.3), 0.7, 0.7), k=0.6)
    z, row = zb + 2.3, 0
    while z < zt - 0.3:  # staggered rows from the hem up, each overlapping the one below
        hw = float(cloak_hw(z - 1.0, zt))
        for x in np.arange(-hw + 0.55 + 0.6 * (row % 2), hw - 0.45, 1.2):
            feather(f, x, z, 2.5, 0.66, zt, y0, t, 0.18)
        z += 1.55
        row += 1
    for x in (-2.4, -1.2, 1.2, 2.4):  # small feathers over the shoulders
        feather(f, x, zt + 0.1, 1.9, 0.62, zt, y0, t, 0.05)
    for x in np.arange(-4.2, 4.3, 1.2):  # long flight feathers at the hem
        feather(f, x, zb + 2.0, 4.1 + 0.3 * math.cos(x * 2.0), 0.62, zt, y0, t, 0.1, splay=0.08 * x)
    # ---- face, helm, braid
    for op, q, k in hd:
        f.apply(q, op, k)
    for op, q, k in helm_ops(J, P):
        f.apply(q, op, k)
    for sx in (-1, 1):  # hair showing at the temples under the helm
        f.add(Cone(P((sx * 1.75, -0.4, 0.3)), P((sx * 1.55, 0.3, -1.6)), 0.55 * hs, 0.45 * hs), k=0.15)
    f.add(Ellipsoid(P((0, 1.15, -0.5)), np.array([1.75, 1.4, 1.5]) * hs, Rh), k=0.2)  # hair at the nape
    start = P((0, 2.15, -0.9))
    path = [start]
    for z in (zt - 0.4, zt - 2.2, zt - 4.0, zt - 5.4):
        path.append(np.array([0.0, max(cloak_y(0.0, z, zt, y0) + 0.6 * t + 0.85, start[1] - 0.3), z]))
    braid(f, path, 0.9)
    # ---- spear upright in the right fist
    rh = J[("hand", -1)]
    rs = config.r_haft(0.5)
    fb, fd = fist_ops(rh, up, (-1.0, 0.1, 0.0), s=s * 1.05, rh=rs)
    for op, q, k in fb + fd:
        f.apply(q, op, k)
    butt = np.array([rh[0], rh[1], H + 6.0])
    head0 = np.array([rh[0], rh[1], H + 26.0])
    f.add(Cone(butt, head0, rs, rs), k=0.08)
    f.add(Cone(butt - up * 0.2, butt + up * 0.9, rs + 0.18, rs + 0.05), k=0.05)
    f.add(Cone(head0 - up * 0.7, head0 + up * 0.5, rs + 0.25, rs + 0.1), k=0.05)  # socket
    f.add(Torus(head0 - up * 0.6, up, rs + 0.15, rf(0.25)), k=0.05)
    bt = config.fdm_pick(0.75, 1.15)
    f.add(Blade([head0 + up * z for z in (0.3, 1.5, 2.6, 4.1)], [0.45, 1.15, 0.8, 0.05], bt, (0, 1.0, 0)), k=0.08)
    f.add(Cone(head0, head0 + up * 3.3, rf(0.36), rf(0.2)), k=0.08)  # midrib
    # ---- shield on the left forearm
    lh = J[("hand", 1)]
    fb, fd = fist_ops(lh, up, (0.6, -0.8, 0.0), s=s, rh=0.4)
    for op, q, k in fb + fd:
        f.apply(q, op, k)
    n = _n((0.55, -0.84, 0.04))
    mid = (lh + J[("elbow", 1)]) / 2
    c = lh * 0.7 + J[("elbow", 1)] * 0.3 + n * 1.35
    shield(f, c, n)
    f.add(Cone(mid, c - n * 0.2, 0.6, 0.7), k=0.15)  # arm strap behind the boss
    Zg = f.grid()[2]
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    top = f.surface_point(P((0, 0.3, 1.0)), (0, 0, 1), t_max=6.0)
    HEAD_TOP = float(top[2] - H) if top is not None else float(J["crown"][2] - H)
    m = f.to_manifold()
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", len(parts), sorted(round(q.volume(), 2) for q in parts)[-4:])
        m = max(parts, key=lambda q: q.volume())
    base, _ = textured_base(D, "earth", seed=seed)
    return base + battlefield(H, R_top) + m


def measure_height(m):
    """Top of the helm above the base top (spear excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/valkyrie.py",
#  "items": [
#   {"id": "detail:valkyrie", "name": "Valkyrie", "kind": "monster", "size": "M", "base_mm": 25.0, "height_mm": 24.7, "preview": "dnd-minis/previews/detail/valkyrie.jpg", "hp_note": "Myth", "engraved": "Myth",
#    "tags": {
#     "armor": ["mail"],
#     "creature_type": ["celestial"],
#     "environment": ["grassland", "mountain"],
#     "features": ["battlefield", "braided hair", "helmet", "mail coat", "swan-feather cloak"],
#     "gear": ["helmet", "round shield", "swan-feather cloak"],
#     "origin": ["norse"],
#     "pose": ["standing with spear raised and shield on arm, looking down"],
#     "race": ["valkyrie"],
#     "role": ["chooser of the slain"],
#     "weapons": ["spear"]}}
#  ]}
# ///
