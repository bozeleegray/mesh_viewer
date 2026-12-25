"""Pirate Captain (#1070), Medium, 25 mm base: a scarred old sea wolf on his own quarterdeck, the left boot up on a
powder keg, the peg leg braced behind, rapier raised in the right fist and a flintlock levelled in the left.

- Head: a two-cornered hat, its flaps turned up fore and aft, with braided edges and a skull over crossed bones on
  the front; an eye patch, a hooked nose, a big moustache and a combed beard ending in three plaits; long hair.
- Clothes: a long coat with a standing collar, lapels, buttons, deep cuffs, a flared skirt and fringed epaulettes, over
  a buttoned waistcoat; a baldric, a wide sash with hanging ends and a belt with a buckle; a second pistol in the sash.
- Legs: breeches; one bucket-topped boot, one turned peg leg set in a leather cup at the knee.
- A parrot on the left shoulder.
- Base: ship's deck (planks with seams, butt joints and nails), the keg, stacked round shot, a coil of rope, spilt coins.

FDM: thicker blade, barrels and lock tips; the finest grooves left out.

Name, size and hit points from SRD 5.2 (CC-BY-4.0); original sculpt.

Conventions: millimetres, Z up, he faces -Y, x > 0 is his left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, bevel_base
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Field, Func, Noise3, OpList, Sphere, rot_matrix, smin
from detailed import bandit_kit as bk
from detailed.canine import _basis, _n
from detailed.folk import Torus
from detailed.human import Blade, Skirt, sleeve_folds, solve_pose, torso_ops
from detailed.undead import Tube, spline

META = {"name": "Pirate Captain", "diam": 25.0, "size": "M", "height": 31.0, "color": (138, 112, 92)}
TAGS = {"category": "npc", "race": "human", "creature_type": "humanoid", "role": "pirate captain",
        "weapons": ["rapier", "pistol"], "gear": ["bicorne hat", "long coat", "eye patch", "baldric", "sash", "belt", "powder keg"],
        "armor": "none", "features": ["peg leg", "parrot", "braided beard", "skull and crossbones", "epaulettes", "ship's deck", "round shot"],
        "pose": "left boot on a powder keg, rapier raised, pistol levelled"}
INFO = {}
UP = np.array([0, 0, 1.0])
CROWN = 30.6
KEG = np.array([4.3, -5.0])
KEG_H = 4.5
V = lambda *a: np.array(a, float)  # noqa: E731


def pose(H):
    s = 1.04
    p = {"scale": s, "pelvis": (-0.6, 1.0, 0.0), "pelvis_rot": (-2, -3, 8), "chest_rot": (-6, 2, -8), "head_rot": (3, 0, 12),
         "ankle": {-1: (-3.2, 2.0, H + 1.2), 1: (KEG[0] - 0.2, KEG[1] + 1.0, H + KEG_H + 1.25 * s)},
         "toe": {-1: (-0.4, -1.0, 0), 1: (0.25, -1.0, 0)},
         "knee_pole": {-1: (-0.3, -1.0, 0.0), 1: (0.45, -1.0, 0.3)},
         "hand": {-1: (-8.3, -3.0, H + 23.6), 1: (6.3, -5.0, H + 20.3)},
         "elbow_pole": {-1: (-0.6, 0.5, -1.0), 1: (0.9, 0.5, -0.7)}}
    J0 = solve_pose(p)
    p["pelvis"] = (-0.6, 1.0, H + CROWN - J0["crown"][2])
    return p


def pistol(f, c, a, u, s=1.0):
    """Flintlock: grip centre c, barrel along a, `u` up. Returns the grip axis."""
    fp = config.fdm_pick
    a = _n(a)
    u = _n(np.asarray(u, float) - a * (np.asarray(u, float) @ a))
    sd = np.cross(a, u)
    at = lambda x, y, z=0.0: c + (a * x + u * y + sd * z) * s  # noqa: E731
    rb = fp(0.36, 0.55)
    f.add(Tube(spline([at(-0.75, -1.35), at(-0.35, -0.3), at(0.25, 0.65), at(1.4, 0.85), at(3.6, 0.95)], 4),
               [0.52 * s] * 5 + [0.55 * s] * 7 + [max(0.4 * s, rb)] * 5), k=0.05)  # stock
    f.add(Cone(at(0.1, 1.3), at(4.7, 1.3), 0.45 * s, rb * s), k=0.05)  # barrel
    f.add(Torus(at(4.7, 1.3), a, 0.36 * s, fp(0.26, 0.32) * s), k=0.05)  # muzzle ring
    if not fp(False, True):
        f.sub(Cone(at(4.45, 1.3), at(5.6, 1.3), 0.2 * s), k=0.02)  # bore
    for x in (2.0, 3.4):
        f.add(Torus(at(x, 1.12), a, 0.44 * s, 0.17 * s), k=0.04)
    f.add(Ellipsoid(at(-0.85, -1.6), V(0.62, 0.62, 0.45) * s, _basis(at(-0.85, -1.6) - at(-0.35, -0.3), a)), k=0.05)  # butt cap
    for z in (-1, 1):  # lock plate, cock and frizzen on both sides read as one mass from any view
        f.add(Box(at(0.8, 0.95, 0.42 * z), V(0.95, 0.35, 0.16) * s, 0.08 * s, np.stack([a, u, sd], 1)), k=0.04)
    f.add(Tube([at(0.3, 1.2, 0.25), at(-0.05, 1.95, 0.2), at(0.45, 2.3, 0.15)], [fp(0.33, 0.55) * s] * 3), k=0.05)
    f.add(Tube([at(1.05, 1.5, 0.15), at(1.25, 2.1, 0.1)], [fp(0.33, 0.55) * s] * 2), k=0.05)
    f.add(Tube(spline([at(1.6, 0.5), at(1.2, -0.25), at(0.35, -0.2)], 4), [fp(0.2, 0.42) * s] * 9), k=0.04)  # trigger guard


def rapier(f, c, ax, out, L):
    """Cup-hilted rapier: grip centre c, blade along ax; `out`: the knuckle side."""
    fp = config.fdm_pick
    ax = _n(ax)
    o = _n(np.asarray(out, float) - ax * (np.asarray(out, float) @ ax))
    w = np.cross(o, ax)
    f.add(Cone(c - ax * 1.3, c + ax * 1.3, config.r_haft(0.42)), k=0.0)
    g = c + ax * 1.45
    pts = [g + ax * L * t for t in (0, 0.3, 0.7, 0.93, 1.0)]
    f.add(Blade(pts, [fp(0.52, 0.66), fp(0.47, 0.62), fp(0.4, 0.58), fp(0.32, 0.55), fp(0.05, 0.5)], fp(0.66, 1.15), w), k=0.05)
    f.add(Cone(g, g + ax * 1.5, 0.5, 0.36), k=0.1)  # ricasso

    def cup(X, Y, Z):
        dx, dy, dz = X - g[0], Y - g[1], Z - g[2]
        h_ = dx * ax[0] + dy * ax[1] + dz * ax[2]
        r2 = dx * dx + dy * dy + dz * dz - h_ * h_
        q = np.sqrt(np.maximum(r2, 0) + (h_ + 1.35) ** 2)  # bowl opening towards the hand
        return np.maximum(np.abs(q - 1.75) - fp(0.3, 0.5), -h_ - 0.75)

    f.add(Func(cup, g - 2.4, g + 2.4), k=0.04)
    f.add(Torus(g - ax * 0.75, ax, 1.65, fp(0.27, 0.5)), k=0.04)
    f.add(Tube([g + ax * 0.1 - w * 2.7, g + ax * 0.1 + w * 2.7], [fp(0.3, 0.5)] * 2), k=0.08)
    for sg in (-1, 1):
        f.add(Sphere(g + ax * 0.1 + w * sg * 2.7, fp(0.44, 0.58)), k=0.05)
    f.add(Tube(spline([g - ax * 0.7 + o * 1.5, c - ax * 0.4 + o * 1.75, c - ax * 1.75 + o * 0.3], 5), [fp(0.3, 0.5)] * 11), k=0.08)  # knuckle bow
    f.add(Ellipsoid(c - ax * 1.85, (0.62, 0.62, 0.75), _basis(ax, o)), k=0.08)


def parrot(f, foot, fwd, s=1.0):
    """Macaw perched at `foot`, facing fwd (horizontal)."""
    fp = config.fdm_pick
    fw = _n(V(fwd[0], fwd[1], 0))
    sd = np.cross(fw, UP)
    M = np.stack([sd, fw, UP], 1)
    P = lambda x, y, z: foot + M @ (V(x, y, z) * s)  # noqa: E731
    tilt = rot_matrix(-20, 0, 0)
    f.add(Ellipsoid(P(0, -0.1, 1.5), V(0.88, 0.85, 1.5) * s, M @ tilt), k=0.1)
    f.add(Ellipsoid(P(0, 0.45, 3.05), V(0.68, 0.82, 0.74) * s, M), k=0.3)
    f.add(Tube(spline([P(0, 1.0, 3.2), P(0, 1.55, 3.05), P(0, 1.68, 2.45)], 4), np.linspace(0.44, fp(0.24, 0.52), 9) * s), k=0.06)  # hooked beak
    f.add(Sphere(P(0, 1.05, 2.72), 0.27 * s), k=0.06)
    for sg in (-1, 1):
        f.add(Sphere(P(sg * 0.6, 0.72, 3.22), 0.2 * s), k=0.02)
        for i, (r, z1) in enumerate(((0.5, 0.15), (0.42, -0.45), (0.36, -1.1))):  # folded wing in three rows of feathers
            f.add(Tube(spline([P(sg * 0.82, 0.25 - 0.3 * i, 2.15 - 0.15 * i), P(sg * 0.95, -0.3 - 0.3 * i, 1.1 - 0.1 * i), P(sg * 0.5, -0.95 - 0.22 * i, z1)], 4),
                       np.linspace(r, fp(0.32, 0.54), 9) * s), k=0.04)
        f.add(Cone(P(sg * 0.35, 0.3, 0.3), P(sg * 0.38, 0.6, -0.2), fp(0.32, 0.54) * s), k=0.08)
    for x, ln in ((-0.3, 3.4), (0.3, 3.7), (0.0, 4.6)):
        f.add(Tube(spline([P(x, -0.7, 0.5), P(x * 1.2, -1.35, -0.6), P(x * 1.1, -1.75, -ln + 1.0)], 4), np.linspace(0.42, fp(0.33, 0.56), 9) * s), k=0.06)


def build(seed=1070):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    fp, fdm = config.fdm_pick, config.FDM
    h = config.vox(fp(0.122, 0.126))
    p = pose(H)
    J = solve_pose(p)
    s, hs, Rc, Rp, Rh = J["s"], J["hs"], J["Rc"], J["Rp"], J["Rh"]
    INFO["reach"] = {sx: float(np.linalg.norm(J[("ankle", sx)] - np.asarray(p["ankle"][sx]))) for sx in (-1, 1)}
    INFO["crown"] = float(J["crown"][2] - H)
    rng = np.random.default_rng(seed)
    nz = Noise3(0.8, seed)
    Pc = lambda q: J["chest"] + Rc @ (np.asarray(q, float) * s)  # noqa: E731
    Pp = lambda q: J["pelvis"] + Rp @ (np.asarray(q, float) * s)  # noqa: E731
    P = lambda q: J["head"] + Rh @ (np.asarray(q, float) * hs)  # noqa: E731
    f = Field((-R - 0.3, -R - 0.3, H - 0.7), (R + 0.3, R + 0.3, H + 41.0), h)

    # ---- torso and legs
    ops = torso_ops(J, belly=0.35, chest_mul=1.06) + bk.torso_extra_ops(J) + bk.garment_ops(J, chest=1.05)
    ops += bk.leg_ops(J, 1, trouser=1.12)
    ops += bk.leg_ops(J, -1, trouser=1.14)[:6]
    f.apply_ops(ops)

    # coat over the waistcoat, its lapels and the baldric: steps in the surface, in body coordinates
    def torso_band(band=1.2):
        idx = np.nonzero(np.abs(f.d) < band)
        W = f.lo + f.h * np.stack(idx, 1)
        q = (W - J["chest"]) @ Rc / s
        z0 = ((W - J["pelvis"]) @ Rp)[:, 2] / s
        return idx, q, np.clip((z0 - 0.2) / 0.3, 0, 1) * np.clip((q[:, 2] - 3.6) / -0.4, 0, 1)

    ss = lambda x, w=0.24: np.clip(0.5 + x / (2 * w), 0, 1)  # noqa: E731
    idx, q, m = torso_band()
    x, y, z = np.abs(q[:, 0]), q[:, 1], q[:, 2]
    front = y < 0.3
    edge = 1.15 + 0.10 * np.clip(z + 1.0, 0, 9) ** 1.5  # half gap between the coat fronts, wider upward
    coat = np.where(front, ss(x - edge), 1.0)
    lap = np.where(front, ss(x - edge) * ss(edge + (0.55 + 0.42 * np.clip(z + 1.8, 0, 3.2)) - x) * ss(z + 2.6), 0.0)
    seam = np.where(~front, np.exp(-(q[:, 0] / 0.1) ** 2), 0.0)
    f.d[idx] = (f.d[idx] - m * (0.42 * coat + 0.34 * lap - fp(0.12, 0.0) * seam)).astype(np.float32)

    fwd = _n(Rc @ V(0, -1, 0))
    n_b = 6
    for i in range(n_b):  # waistcoat: button line
        c = f.surface_point(Pc((0, 0, -2.9 + 0.95 * i)), fwd, t_max=6)
        if c is not None:
            f.add(Sphere(c, fp(0.27, 0.5)), k=0.03)
    if not fdm:
        for z_ in np.arange(-3.4, 2.0, 0.1):
            c = f.surface_point(Pc((0.38, 0, z_)), fwd, t_max=6)
            if c is not None:
                f.sub(Sphere(c, 0.09), k=0.03)
    for sx in (-1, 1):
        for z_ in (-3.0, -1.9, -0.8):  # coat buttons outside the edge
            e = 1.15 + 0.10 * max(0.0, z_ + 1.0) ** 1.5
            c = f.surface_point(Pc((sx * (e + 1.15), 0, z_)), _n(fwd + Rc @ V(sx * 0.25, 0, 0)), t_max=6)
            if c is not None:
                f.add(Ellipsoid(c, (0.36, 0.36, 0.36)), k=0.03)

    # baldric from the right shoulder to the left hip
    idx, q, m = torso_band()
    bn = _n(V(0.72, 0.0, 0.69))
    dist = q @ bn - 0.25
    f.d[idx] = (f.d[idx] - np.clip((3.6 - q[:, 2]) / 0.3, 0, 1) * m * fp(0.46, 0.5) * ss(0.75 - np.abs(dist))).astype(np.float32)

    # ---- coat skirt, windblown folds
    pel = J["pelvis"]
    f.add(Skirt((pel[0], pel[1] + 0.1, 0), 2.95 * s, 2.2 * s, pel[2] + 1.0, pel[2] - 9.6 * s, fp(0.95, 1.25), flare=0.29, open0=0.3, open1=1.25,
                folds=(0.42, 11), hem_amp=0.35, vent=0.0, yaw=10), k=0.3)
    # pocket flaps
    for sx in (-1, 1):
        d = _n(Rp @ V(sx * 1.0, -0.12, 0))
        c = f.surface_point(Pp((0, 0, -2.6)), d, t_max=8)
        if c is not None:
            f.add(Box(c + d * 0.08, (1.05, fp(0.32, 0.5), 0.5), 0.12, _basis(V(-d[0] * 0.28, -d[1] * 0.28, 1.0), d)), k=0.05)
            for o in (-0.6, 0.6):
                f.add(Sphere(c + d * 0.42 + np.cross(d, UP) * o - UP * 0.15, fp(0.22, 0.5)), k=0.03)

    # ---- sash, belt, buckle, sash ends
    wc = Pp((0, 0, 1.55))

    def ring(c, up, n=60):
        out = []
        for a in np.linspace(0, 2 * math.pi, n + 1):
            d = Rp @ V(math.sin(a), -math.cos(a), 0)
            q_ = f.surface_point(c, d, t_max=5.5)
            if q_ is not None:
                out.append(q_)
        return out

    up_p = Rp @ UP
    rows = [(ring(wc + up_p * dz, up_p), dz) for dz in (-0.75, -0.25, 0.25, 0.75)]
    for i, (rg, dz) in enumerate(rows):  # sash: four soft rolls, slightly wavering
        rg = [q_ + up_p * 0.13 * math.sin(0.35 * j + 1.7 * i) for j, q_ in enumerate(rg)]
        rg[-1] = rg[0]
        f.add(Tube(rg, [fp(0.4, 0.52)] * len(rg)), k=0.1)
    rg = ring(wc - up_p * 0.25, up_p)
    fr = rg[0]
    for dz in (-0.28, 0.28):
        f.add(Tube([q_ + up_p * dz for q_ in rg], [fp(0.32, 0.5)] * len(rg)), k=0.25)
    fd_ = _n(Rp @ V(0, -1, 0))
    Mb = np.stack([np.cross(fd_, up_p), fd_, up_p], 1)
    f.add(Box(fr + fd_ * 0.2, (1.15, 0.45, 0.95), 0.2, Mb), k=0.05)
    f.sub(Box(fr + fd_ * 0.85, (0.68, 0.45, 0.5), 0.1, Mb), k=0.03)
    f.add(Cone(fr + fd_ * 0.35, fr + fd_ * 0.4 + Mb[:, 0] * 0.9, fp(0.2, 0.35)), k=0.03)
    kd = _n(Rp @ V(-0.72, -0.7, 0))
    kn = f.surface_point(wc, kd, t_max=6)
    f.add(Ellipsoid(kn + kd * 0.1, (0.75, 0.75, 0.62)), k=0.12)
    for w_, ln, r1 in ((-0.35, 5.4, 0.62), (0.45, 4.2, 0.56)):
        sd_ = np.cross(kd, UP)
        Q = spline([kn + kd * 0.1, kn + kd * 0.75 + sd_ * w_ - UP * 1.3, kn + kd * 1.15 + sd_ * w_ * 1.8 - UP * ln * 0.65, kn + kd * 1.7 + sd_ * w_ * 2.4 - UP * ln], 4)
        nr = _n(kd + UP * 0.25)
        Q = [q_ - nr * ((q_ - Q[0]) @ nr) for q_ in Q]  # a Blade is flat: keep its line in the plane
        f.add(Blade(Q, np.linspace(0.42, r1 + 0.12, len(Q)), fp(0.7, 1.05), nr), k=0.08)
        if not fdm:
            for o in (-0.22, 0.2):
                f.sub(Tube([q_ + sd_ * o + nr * 0.38 for q_ in Q[3:]], [0.08] * (len(Q) - 3)), k=0.04)
        for o in np.linspace(-0.5, 0.5, fp(4, 2)):
            e = Q[-1] + sd_ * o
            f.add(Cone(e, e - UP * 0.95 + kd * 0.1, fp(0.24, 0.5), fp(0.2, 0.5)), k=0.05)

    # ---- second pistol, thrust through the sash at the left front
    dl = _n(Rp @ V(0.62, -0.8, 0))
    c = f.surface_point(wc, dl, t_max=6)
    pistol(f, c + dl * 0.15 + UP * 1.5, _n(V(0.45, 0.1, -1.0)), _n(np.cross(dl, V(0.45, 0.1, -1.0))) * -1, s=0.86)

    # ---- arms: sleeves, folds, cuffs
    ao = []
    for sx in (-1, 1):
        ao += bk.arm_ops(J, sx, sleeve=1.2)
    f.apply_ops(ao)
    for sx in (-1, 1):
        el, wr, sh = J[("elbow", sx)], J[("wrist", sx)], J[("sh", sx)]
        sleeve_folds(f, el, sh, 1.12 * s, n=fp(3, 1), s=s, side=wr - el)
        sleeve_folds(f, el, wr, 1.05 * s, n=fp(2, 1), s=s, side=sh - el)
        ax = _n(wr - el)
        a_, b_ = wr - ax * 0.25, wr - ax * 2.2  # deep cuff, flaring to the elbow, with braid and buttons
        f.add(Cone(a_, b_, 1.02 * s, 1.36 * s), k=0.0)
        f.add(Cone(el, b_ + ax * 0.2, 1.0 * s, 0.95 * s), k=0.2)
        f.add(Torus(b_ - ax * 0.3, ax, 1.34 * s, fp(0.2, 0.45)), k=0.05)
        f.add(Torus(a_ + ax * 0.65, ax, 0.88 * s, fp(0.24, 0.4)), k=0.05)
        e1 = _n(np.cross(ax, UP)) * sx
        e2 = np.cross(ax, e1)
        for a in (-0.9, 0.0, 0.9):
            d = e1 * math.cos(a) + e2 * math.sin(a)
            f.add(Sphere(b_ + ax * 0.75 + d * 1.3 * s, fp(0.3, 0.5)), k=0.03)
        for j in range(fp(11, 7)):  # lace at the wrist
            a = 2 * math.pi * j / fp(11, 7)
            d = e1 * math.cos(a) + e2 * math.sin(a)
            f.add(Cone(wr + ax * 0.35 + d * 0.6, wr + ax * 1.0 + d * 0.95, fp(0.3, 0.45), fp(0.22, 0.45)), k=0.12)

    # ---- epaulettes with bullion fringe
    for sx in (-1, 1):
        sh = J[("sh", sx)]
        ax = _n(J[("elbow", sx)] - sh)
        out = _n(V(sx, 0, 0) * 0.8 + ax * 0.45)
        top = sh + UP * 1.15 + out * 0.35
        nrm = _n(UP + out * 0.45)
        M = _basis(nrm, V(0, 1, 0))
        f.add(Ellipsoid(top, (1.75, 1.55, 0.5), M), k=0.08)
        f.add(Box(top - _n(np.cross(V(0, 1, 0), nrm)) * sx * 1.5 + UP * 0.05, (1.2, 0.75, 0.36), 0.15, M), k=0.1)
        cen = top - nrm * 0.1
        n_f = fp(17, 9)
        for j in range(n_f):
            a = math.radians(-105 + 210 * j / (n_f - 1))
            d = M @ V(sx * math.cos(a) * 1.7 * (1 if M[0, 0] > 0 else -1), math.sin(a) * 1.5, 0)
            q0 = cen + d
            f.add(Cone(q0, q0 + _n(d) * 0.3 - UP * 1.25, fp(0.27, 0.5), fp(0.23, 0.48)), k=0.05)
        f.add(Tube([cen + UP * 0.18 + M @ V(math.cos(a) * 1.62, math.sin(a) * 1.44, 0) for a in np.linspace(0, 2 * math.pi, 25)], [fp(0.27, 0.45)] * 25), k=0.05)

    # ---- collar
    up_c = Rc @ UP
    col = []
    for a in np.linspace(-2.25, 2.25, 25):
        col.append(J["neck"] + Rc @ (V(1.72 * math.sin(a), 0.1 + 1.72 * math.cos(a), -0.45 + 0.1 * math.cos(a)) * s))
    for dz, r_ in ((0.0, 0.5), (0.45, 0.48), (0.9, 0.46), (1.3, 0.5)):
        f.add(Tube([q_ + up_c * dz + (q_ - J["neck"]) * 0.06 * dz for q_ in col], [fp(r_, 0.55)] * len(col)), k=0.12)

    # ---- boot, and the peg leg
    g = H + KEG_H - 0.32
    bo, bd = bk.boot_ops(J, 1, ground=g, top=0.62, cuff=False, sole_fdm=0.3)
    f.apply_ops(bo + bd)
    an, kn_ = J[("ankle", 1)], J[("knee", 1)]
    ax = _n(kn_ - an)
    t0 = an + (kn_ - an) * 0.58
    f.add(Cone(t0, t0 + ax * 1.7, 1.12 * s, 1.5 * s), k=0.12)  # bucket top
    f.add(Torus(t0 + ax * 2.3, ax, 1.5 * s, fp(0.3, 0.45)), k=0.08)
    f.sub(Cone(t0 + ax * 3.4, t0 + ax * 4.2, 1.35 * s, 1.2 * s), k=0.08)
    f.apply_ops(bk.leg_ops(J, 1, trouser=1.12)[:7])  # breeches bloused into the bucket top
    kr, ar = J[("knee", -1)], J[("ankle", -1)]
    foot = V(ar[0], ar[1], H - 0.2)
    ax = _n(foot - kr)
    L = float(np.linalg.norm(foot - kr))
    f.add(Cone(kr + ax * 0.5, kr + ax * 2.6, 1.42 * s, 1.0 * s), k=0.06)  # leather cup
    f.add(Torus(kr + ax * 0.25, ax, 1.3 * s, 0.36), k=0.08)
    f.add(Torus(kr + ax * 1.7, ax, 1.2 * s, fp(0.24, 0.4)), k=0.05)
    prof = [(2.4, 0.8), (3.1, 0.92), (3.5, 0.62), (3.9, 0.86), (4.4, 0.72), (0.62 * L, 0.66), (0.86 * L, 0.55), (L, 0.52)]
    f.add(Tube([kr + ax * t for t, _ in prof], [r_ * s for _, r_ in prof]), k=0.05)
    f.add(Cone(foot - ax * 1.3, foot, 0.7), k=0.03)  # iron ferrule
    f.add(Cone(foot - ax * 0.35, foot, 0.85), k=0.05)

    # ---- hands and weapons
    hr = J[("hand", -1)]
    r_ax = _n(V(-0.1, -0.12, 1.0))
    fa = _n(hr - J[("elbow", -1)])
    f.add(Cone(J[("wrist", -1)], hr - fa * 0.3, 0.55 * s, 0.6 * s), k=0.2)
    rapier(f, hr, r_ax, V(-0.35, -1.0, 0), 12.6)
    f.apply_ops(bk.grip_ops(hr, r_ax, V(-1.0, -0.15, 0), config.r_haft(0.42), s=s, thumb_end=1))
    hl = J[("hand", 1)]
    a_l = _n(V(0.05, -1.0, 0.1))
    fa = _n(hl - J[("elbow", 1)])
    f.add(Cone(J[("wrist", 1)], hl - fa * 0.2, 0.55 * s, 0.62 * s), k=0.2)
    pistol(f, hl, a_l, UP, s=1.08)
    f.apply_ops(bk.grip_ops(hl, _n(UP * 0.93 + a_l * 0.38), _n(V(0.8, 0.55, 0)), 0.5 * s, s=0.95 * s, thumb_end=1))

    # ---- head
    hb, hd, _ = bk.head_ops(J, age=1.0, jaw=1.06)
    f.apply_ops(hb + hd)
    E = lambda q_, r_, M=None: Ellipsoid(P(q_), np.asarray(r_, float) * hs, Rh if M is None else Rh @ M)  # noqa: E731
    f.add(Tube(spline([P((0, -2.2, 0.1)), P((0, -2.72, -0.3)), P((0, -2.72, -0.88))], 4), np.linspace(0.2, 0.31, 9) * hs), k=0.12)  # hooked nose
    for sx in (-1, 1):  # bushy brows
        f.add(Tube(spline([P((sx * 0.25, -2.3, 0.4)), P((sx * 0.75, -2.3, 0.62)), P((sx * 1.3, -1.85, 0.42))], 3), [fp(0.24, 0.45)] * 7), k=0.08)
    # patch over his left eye, strap round the head
    f.add(E((0.68, -2.08, -0.05), (0.62, 0.34, 0.58)), k=0.05)
    for A, B, C_ in (((0.3, -2.3, 0.35), (-0.7, -2.1, 0.75), (-1.75, -0.8, 0.95)), ((1.15, -1.9, 0.1), (1.75, -0.9, 0.35), (1.95, 0.2, 0.6))):
        f.add(Tube(spline([P(A), P(B), P(C_)], 4), [fp(0.17, 0.42) * hs] * 9), k=0.04)

    strand = lambda X, Y, Zz: 0.07 * nz(X * 2.2, Y * 2.2, Zz * 0.45)  # noqa: E731

    def lock(Q, r0, r1, r2):
        w = np.interp(np.linspace(0, 1, len(Q)), [0, 0.45, 1], [r0, r1, fp(r2, max(r2, 0.56))])
        return Displace(Tube(Q, w.tolist(), exact=True), strand, 0.1)

    for j in range(15):  # long hair from under the hat to the collar
        a = math.radians(-108 + 216 * j / 14)
        c, sn = math.cos(a), math.sin(a)
        r1, r2 = P((1.85 * sn, 0.3 + 2.05 * c, 0.6)), P((2.05 * sn, 0.35 + 2.3 * c, -1.0))
        o = _n(V(r2[0] - J["head"][0], r2[1] - J["head"][1], 0))
        ln = rng.uniform(2.4, 3.3) + 1.0 * max(0.0, c)
        f.add(lock(spline([r1, r2, r2 + o * 0.5 - UP * ln * 0.55, r2 + o * rng.uniform(0.8, 1.3) - UP * ln + rng.uniform(-0.2, 0.2, 3)], 4), 0.46, 0.54, 0.32), k=0.06)

    # beard: two rows of combed locks, then three plaits
    f.add(E((0, -1.7, -2.5), (1.15, 0.85, 1.1)), k=0.3)
    for row, (nb, y0, z0, ln0) in enumerate(((13, -1.15, -1.3, 2.5), (9, -1.8, -1.95, 2.9))):
        for j in range(nb):
            u = -1 + 2 * j / (nb - 1)
            q0 = P((1.6 * u * (1 - 0.2 * row), y0 + 0.95 * u * u, z0 + 0.95 * u * u))
            d = Rh @ _n(V(0.45 * u, -0.8 + 0.5 * u * u, -0.2))
            tip = q0 + d * 0.75 - UP * (ln0 * (1.1 - 0.35 * abs(u))) + V(-0.4 * u, -0.25, 0)
            f.add(lock(spline([q0, q0 + d * 0.6, 0.5 * (q0 + d * 0.9 + tip), tip], 3), 0.36, 0.5, 0.24), k=0.04)

    def braid(pts, r0, r1, turns):
        Q = np.array(spline(pts, 10))
        T = np.gradient(Q, axis=0)
        core = np.linspace(r0, r1, len(Q))
        f.add(Tube(list(Q), (core * 0.75).tolist()), k=0.04)
        for i in range(3):
            out = []
            for j in range(len(Q)):
                t_ = _n(T[j])
                sd_ = _n(np.cross(t_, Rh @ V(0, -1.0, 0)))
                w_ = 2 * math.pi * (turns * j / (len(Q) - 1) + i / 3)
                out.append(Q[j] + sd_ * core[j] * 0.7 * math.sin(w_) + np.cross(sd_, t_) * core[j] * 0.42 * math.sin(2 * w_))
            f.add(Tube(out, (core * 0.6).tolist()), k=0.03)

    for sx, ln in ((-1, 3.0), (1, 3.0), (0, 4.0)):
        r0 = fp(0.68, 0.72) * (1.1 if sx == 0 else 1.0)
        a = P((sx * 1.05, -2.0 - 0.3 * (sx == 0), -3.3 - 0.35 * (sx == 0)))
        e = a + V(sx * 1.0, -0.8, -ln)
        braid([a, a + V(sx * 0.7, -0.7, -ln * 0.5), e], r0, r0 * 0.8, 1.7 if sx == 0 else 1.3)
        d = V(0, 0, -1.0)
        f.add(Torus(e, d, r0 * 0.75, fp(0.27, 0.35)), k=0.04)  # ribbon
        f.add(Cone(e, e + d * 0.2, r0 * 0.75), k=0.04)
        f.add(lock([e, e + d * 0.55, e + d * 1.3], 0.42, 0.52, 0.24), k=0.05)
    for sx in (-1, 1):
        f.add(lock(spline([P((sx * 0.05, -2.5, -1.12)), P((sx * 0.7, -2.52, -1.35)), P((sx * 1.35, -2.2, -1.85)), P((sx * 2.0, -2.0, -1.75)), P((sx * 2.3, -1.9, -1.25))], 4), 0.34, 0.46, 0.16), k=0.05)

    # ---- bicorne
    W_, YC, t = 4.15, 2.75, fp(0.38, 0.56) / hs * 1.02
    zlo = lambda x_: 0.82 + 0.85 * (np.abs(x_) / W_) ** 1.8  # noqa: E731
    ztop = lambda x_: 1.45 + 0.42 + 2.35 * np.clip(1 - (np.abs(x_) / W_) ** 2.2, 0, 1) ** 0.85  # noqa: E731

    def hat(X, Y, Zz):
        dx, dy, dz = X - J["head"][0], Y - J["head"][1], Zz - J["head"][2]
        a_, b_, c_ = ((dx * Rh[0, i] + dy * Rh[1, i] + dz * Rh[2, i]) / hs for i in range(3))
        b_ = b_ - 0.1
        lean = 1.0 + 0.10 * np.clip(c_ - 0.6, 0, 4)  # the flaps open a little upward
        yc = YC * np.clip(1 - (a_ / W_) ** 2, 0, 1) ** 0.75 * lean
        sl = np.sqrt(1 + (YC * 1.5 * a_ / W_ ** 2) ** 2)
        side = (np.abs(b_) - yc) / sl
        over = np.abs(a_) - W_
        shell = np.maximum(np.abs(side) - t, over)
        zt = ztop(a_) - 0.25 * (b_ > 0)
        d1 = np.maximum(np.maximum(shell, (c_ - zt) * 0.75), (zlo(a_) - c_) * 0.85)
        # crown inside the flaps, closed below by the brim
        crown = np.maximum(np.sqrt((a_ / 2.2) ** 2 + (b_ / 2.4) ** 2 + (np.maximum(c_ - 0.9, 0) / 2.0) ** 2) - 1.0, 0.75 - c_) * 1.5
        floor = np.maximum(np.maximum(side, over), np.maximum(zlo(a_) - c_, c_ - zlo(a_) - 0.75) * 0.85)
        return smin(d1, np.minimum(crown, floor), 0.1) * hs * 0.9

    c = P((0, 0.1, 2))
    f.add(Func(hat, c - 6.2, c + 6.2), k=0.0)
    for sg in (-1, 1):  # braid along the flap edges and the lower rim
        for zf, r_ in ((lambda x_: ztop(x_) - 0.25 * (sg > 0), 0.3), (zlo, 0.26)):
            Q = []
            for x_ in np.sin(np.linspace(-math.pi / 2, math.pi / 2, 37)) * W_ * 0.985:
                z_ = zf(x_)
                Q.append(P((x_, 0.1 + sg * YC * max(0.0, 1 - (x_ / W_) ** 2) ** 0.75 * (1 + 0.10 * max(0.0, z_ - 0.6)), z_)))
            f.add(Tube(Q, [fp(r_ * hs, 0.56)] * len(Q)), k=0.05)
    # skull and crossed bones on the front flap
    yf = lambda z_: 0.1 - YC * (1 + 0.10 * (z_ - 0.6)) - t  # noqa: E731
    for sx in (-1, 1):
        A, B = (sx * 1.45, 1.15), (-sx * 1.45, 2.85)
        pt = lambda q_: P((q_[0], yf(q_[1]) + 0.2 * abs(q_[0]) ** 2 * 0.3, q_[1]))  # noqa: E731
        f.add(Tube([pt((A[0] + (B[0] - A[0]) * u, A[1] + (B[1] - A[1]) * u)) for u in np.linspace(0, 1, 7)], [fp(0.24, 0.4)] * 7), k=0.04)
        for q_ in (A, B):
            for o in (-0.17, 0.17):
                f.add(Sphere(pt((q_[0], q_[1] + o)), fp(0.27, 0.4)), k=0.04)
    f.add(E((0, yf(2.25) + 0.05, 2.25), (0.78, 0.42, 0.72)), k=0.04)
    f.add(E((0, yf(1.6) + 0.02, 1.6), (0.46, 0.36, 0.36)), k=0.06)
    for sx in (-1, 1):
        f.sub(Sphere(P((sx * 0.3, yf(2.15) - 0.38, 2.12)), 0.25 * hs), k=0.03)
    f.sub(Sphere(P((0, yf(1.8) - 0.36, 1.8)), 0.13 * hs), k=0.02)
    if not fdm:
        for x_ in (-0.18, 0.0, 0.18):
            f.sub(Cone(P((x_, yf(1.5) - 0.36, 1.25)), P((x_, yf(1.6) - 0.36, 1.58)), 0.055 * hs), k=0.02)

    # ---- parrot on the left epaulette
    sh = J[("sh", 1)]
    parrot(f, sh + V(1.35, -0.1, 1.55), V(0.35, -1.0, 0), s=0.98)

    # ---- keg
    kc = V(KEG[0], KEG[1], 0)

    def keg(X, Y, Zz):
        dx, dy = X - kc[0], Y - kc[1]
        r_ = np.sqrt(dx * dx + dy * dy)
        u = (Zz - H) / KEG_H * 2 - 1
        rad = 2.75 - 0.42 * u * u
        a = np.arctan2(dy, dx) * 14 / (2 * math.pi)
        gr = np.abs(a - np.round(a)) * 2 * math.pi / 14 * 2.6
        rad = rad - fp(0.16, 0.0) * np.clip(1 - gr / 0.12, 0, 1)
        lid = np.where(r_ < 2.0, 0.12, 0.0)
        return np.maximum(r_ - rad, np.maximum(Zz - (H + KEG_H - lid), H - 0.5 - Zz)) * 0.95

    kf = Func(keg, kc + V(-3, -3, H - 0.6), kc + V(3, 3, H + KEG_H + 0.1))
    f.add(kf, k=0.03)
    for z_ in (0.75, 1.55, KEG_H - 1.45, KEG_H - 0.6):
        u = z_ / KEG_H * 2 - 1
        rr = 2.75 - 0.42 * u * u
        f.add(Func(lambda X, Y, Zz, z_=z_, rr=rr: np.maximum(np.abs(np.sqrt((X - kc[0]) ** 2 + (Y - kc[1]) ** 2) - rr) - 0.17, np.abs(Zz - H - z_) - fp(0.24, 0.32)),
                   kc + V(-3.3, -3.3, H + z_ - 0.5), kc + V(3.3, 3.3, H + z_ + 0.5)), k=0.03)
    f.add(Sphere(kc + V(-0.5, -2.75, H + KEG_H / 2), 0.38), k=0.05)  # bung

    # ---- round shot, rope coil, coins
    r_ = 1.12
    b0 = V(-6.6, -4.6, H + 0.25 + r_ * 0.86)
    tri = [b0 + V(0, 0, 0), b0 + V(2.2, 0.25, 0), b0 + V(0.9, 2.1, 0)]
    for q_ in tri + [sum(tri) / 3 + UP * 1.72]:
        f.add(Sphere(q_, r_), k=0.12)
    rc = V(5.3, 5.2, H + 0.2)
    Q = []
    for a in np.linspace(0, 2 * math.pi * 3.3, 110):
        lv = a / (2 * math.pi)
        Q.append(rc + V(2.45 * math.cos(a) * (1 - 0.03 * lv), 2.45 * math.sin(a) * (1 - 0.03 * lv), 0.42 + 0.78 * lv))
    Q += [Q[-1] + V(0.0, -0.9, -0.5), Q[-1] + V(-0.5, -2.0, -1.7), Q[-1] + V(-1.3, -2.8, -2.55)][:3]

    def rope(X, Y, Zz):  # laid strands on the coil
        a = np.arctan2(Y - rc[1], X - rc[0])
        return 0.07 * np.sin(26 * a + 6.0 * (Zz - rc[2]) + 3.0 * np.hypot(X - rc[0], Y - rc[1]))

    f.add(Displace(Tube(Q, [fp(0.52, 0.62)] * len(Q)), rope, 0.1), k=0.05)
    for x_, y_, tx, ty in ((-0.6, -7.6, 0.1, 0), (0.7, -8.4, 0, 0.2), (-1.6, -8.9, 0.15, 0.1), (-2.6, -7.4, -0.1, 0.2), (-0.4, -9.7, 0, -0.1),
                           (-3.4, -8.8, 0.2, 0.0), (0.0, -8.5, 0.4, 0.3)):
        c = V(x_, y_, H + fp(0.42, 0.45) + (0.3 if tx == 0.4 else 0))
        n_ = _n(V(tx, ty, 1.0))
        f.add(Cone(c, c + n_ * 0.01, 0.2), k=0)
        f.add(Func(lambda X, Y, Zz, c=c, n_=n_: np.maximum(np.sqrt(np.maximum((X - c[0]) ** 2 + (Y - c[1]) ** 2 + (Zz - c[2]) ** 2 - ((X - c[0]) * n_[0] + (Y - c[1]) * n_[1] + (Zz - c[2]) * n_[2]) ** 2, 0)) - 0.68,
                                                       np.abs((X - c[0]) * n_[0] + (Y - c[1]) * n_[1] + (Zz - c[2]) * n_[2]) - fp(0.26, 0.4)), c - 1.0, c + 1.0), k=0.05)
        f.add(Torus(c + n_ * fp(0.24, 0.36), n_, 0.5, 0.12), k=0.03)

    # ---- deck: planks across the base
    pw = 2.9
    off = rng.uniform(0, 1, 12)
    lift = rng.uniform(-0.07, 0.07, 40)

    def deck(X, Y, Zz):
        X, Y, Zz = np.broadcast_arrays(X, Y, Zz)
        yaw = math.radians(12)
        u = X * math.cos(yaw) + Y * math.sin(yaw)
        v = -X * math.sin(yaw) + Y * math.cos(yaw)
        i = np.floor(v / pw + 0.5).astype(int)
        e = pw * (0.5 - np.abs(v / pw - i))  # distance to the seam
        ph = u / 13.0 + off[i % 12]
        j = np.floor(ph).astype(int)
        eb = np.minimum(ph - j, 1 - (ph - j)) * 13.0  # to the butt joint
        g_ = np.minimum(e, eb)
        top = H + 0.26 + lift[(i * 7 + j * 3) % 40] - 0.42 * np.clip(1 - g_ / 0.24, 0, 1)
        top = top + 0.035 * np.sin(v * 9 + 1.3 * np.sin(u * 0.55 + i) + i) * np.clip(g_ / 0.5, 0, 1)  # grain
        nail = np.hypot(eb - 0.65, np.abs(v / pw - i) * pw - 0.85)
        top = top + 0.13 * np.clip((0.33 - nail) / 0.08, 0, 1)
        r = np.sqrt(X * X + Y * Y)
        top = top - 0.45 * np.clip((r - (R_top - 0.9)) / 0.7, 0, 1) ** 2  # worn down to the rim
        return np.maximum((Zz - top) * 0.9, r - (R_top - 0.2))

    f.add(Func(deck, (-R, -R, H - 0.7), (R, R, H + 0.8)), k=0.06)

    # ---- clip and join
    X, Y, Zg = f.grid()
    rr = np.sqrt(X ** 2 + Y ** 2)
    low = np.clip((Zg - H - 1.0) / 3.0, 0, 1)
    f.d = np.maximum(f.d, (H - 0.6) - Zg).astype(np.float32)
    f.d = np.maximum(f.d, rr - (R_top - 0.2) - 0.95 * low).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    m_ = f.to_manifold()
    parts = sorted(m_.decompose(), key=lambda q_: -q_.volume())
    INFO["dropped"] = [(round(q_.volume(), 3), [round(b, 1) for b in q_.bounding_box()]) for q_ in parts[1:]]
    if INFO["dropped"]:
        print("dropped", INFO["dropped"])
    return bevel_base(D) + parts[0]


def measure_height(m):
    """Crown of the skull above the base top (the hat rises above it)."""
    return INFO.get("crown")


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/pirate_captain.py",
#  "items": [
#   {"id": "detail:pirate_captain", "name": "Pirate Captain", "kind": "npc", "size": "M", "base_mm": 25.0, "height_mm": 31.0, "preview": "dnd-minis/previews/detail/pirate_captain.jpg", "hp": 84, "armor_class": 17, "challenge": 6.0, "stat_block": "Pirate Captain (SRD 5.2)", "engraved": "HP 84",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["humanoid"],
#     "damage": ["piercing"],
#     "environment": ["coast", "urban", "water"],
#     "features": ["braided beard", "epaulettes", "parrot", "peg leg", "round shot", "ship's deck", "skull and crossbones"],
#     "gear": ["baldric", "belt", "bicorne hat", "eye patch", "long coat", "powder keg", "sash"],
#     "pose": ["left boot on a powder keg, rapier raised, pistol levelled"],
#     "race": ["human"],
#     "role": ["pirate captain"],
#     "weapons": ["pistol", "rapier"]}}
#  ]}
# ///
