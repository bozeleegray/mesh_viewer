"""Redcap, Small, 25 mm base: the murderous goblin of the ruined peel towers of the Scottish Borders, who keeps his cap
red by dipping it in the blood of travellers.

Detail pass, sculpted from scratch after the old descriptions (a short, thickset old man with long prominent teeth, skinny
fingers armed with talons like an eagle's, large eyes, grisly hair streaming down his shoulders, iron boots, a pikestaff
in his left hand and a red cap on his head):
- Pose: hunched, one iron boot stamped down on the helmet of his last victim, the pikestaff planted beside him and his
  free hand reaching out with its talons spread.
- Head: hooked nose, big sunken eyes under a knotted brow, a wide gape of long teeth, a jutting bearded chin, long ears,
  and stringy hair to the shoulders. The tall wool cap slumps to one side over a rolled brim, dripping down his brow.
- Clothes: a laced, ragged leather jerkin with split skirts, rolled shirt sleeves, creased breeches, a broad belt with
  a sheathed dirk and a ring of dungeon keys, and riveted iron boots of overlapping plates.
- Base: the threshold of the tower: cracked flagstones, a corner of coursed wall with a gun loop, a thistle, bones, and
  the skull of a Border reiver grinning out of his steel bonnet in a pool of blood.
In FDM the fingers, hair, teeth, keys and thistle are thicker and fewer.

Folklore creature (no SRD statistics).

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side. The figure is built with z = 0 at the base top.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import _voronoi_height, base_dims, bevel_base
from detailkit.sdf import Box, Cone, Ellipsoid, Field, Func, Local, Noise2, Noise3, Sphere, rot_matrix, smax, smin
from detailed.canine import FlatCone, _n
from detailed.folk import Torus
from detailed.gray_ooze import _curve
from detailed.krampus import _along, _seg
from detailed.rusalka import _limb

META = {"name": "Redcap", "diam": 25.0, "size": "S", "height": 17.0, "color": (150, 60, 52)}
TAGS = {"category": "monster", "race": "redcap", "creature_type": "fey", "role": "brute",
        "weapons": ["pike", "claws"], "gear": ["pointed cap", "iron boots", "jerkin", "dagger", "keys", "belt"], "armor": "leather",
        "features": ["pointed ears", "hooked nose", "long teeth", "talons", "long hair", "beard", "skull", "ruined wall"],
        "pose": "boot on a victim's helmet, pike planted, talons reaching"}
HEAD_TOP = None
A = np.array
HEAD = Local((-0.15, -2.9, 14.6), rot_matrix(-11, 5, -14), 1.26)
HELM = Local((-3.0, -4.5, 1.95), rot_matrix(-4, -5, -10), 1.05)
# joints, by side: -1 = its right
HIP = {-1: A([-1.5, 0.8, 8.3]), 1: A([1.5, 1.2, 8.2])}
KNEE = {-1: A([-3.3, -3.0, 9.2]), 1: A([3.5, -0.5, 5.0])}
ANK = {-1: A([-3.0, -2.8, 5.4]), 1: A([3.5, 2.6, 1.6])}
TOE = {-1: _n(A([-0.12, -1.0, -0.1])), 1: _n(A([0.42, -1.0, 0.0]))}
SHO = {-1: A([-3.0, -0.7, 13.0]), 1: A([3.0, -0.5, 13.0])}
ELB = {-1: A([-6.1, -0.4, 11.9]), 1: A([6.1, 1.0, 10.9])}
WRI = {-1: A([-6.3, -3.4, 12.9]), 1: A([6.3, -1.9, 11.6])}
PIKE = A([6.35, -3.3, 12.2])
PIKE_AX = _n(A([0.035, 0.06, 1.0]))


# ------------------------------------------------------------------ body and clothes
def _torso(f):
    f.add(Ellipsoid((0, 1.1, 8.7), (2.5, 2.0, 1.5)), k=0.3)
    f.add(Ellipsoid((0, 0.1, 10.1), (2.5, 2.2, 1.8), rot_matrix(12, 0, 0)), k=0.6)  # paunch
    f.add(Ellipsoid((0, -0.2, 12.2), (2.8, 2.0, 2.1), rot_matrix(28, 0, 0)), k=0.6)
    f.add(Ellipsoid((0, 0.6, 13.2), (2.3, 1.5, 1.3), rot_matrix(30, 0, 0)), k=0.5)  # hunched back
    f.add(Cone(SHO[-1] * A([0.8, 1, 1]), SHO[1] * A([0.8, 1, 1]), 1.05), k=0.5)


def _limbs(f):
    pick = config.fdm_pick
    f.add(Cone((0, -0.6, 13.4), HEAD.p((0, 0.6, -0.2)), 1.35, 1.2), k=0.5)
    for s in (-1, 1):
        hp, kn, an = HIP[s], KNEE[s], ANK[s]
        f.add(Cone(hp, kn, 1.6, 1.12), k=0.5)
        f.add(_seg(hp, kn, 1.55), k=0.4)
        f.add(Sphere(kn, 1.2), k=0.3)
        f.add(Cone(kn, an, 1.0, 0.8), k=0.3)
        # breeches bagging over the knee and creased behind it
        d, u = _n(kn - hp), _n(an - kn)
        b = _n(np.cross(d, u))
        for t, r0, w in pick(((0.35, 1.5, 0.28), (0.58, 1.42, 0.3), (0.8, 1.25, 0.32)), ((0.7, 1.35, 0.4),)):
            c = hp + (kn - hp) * t
            n = np.cross(b, d)
            P = [c + (b * math.cos(q) + n * math.sin(q)) * r0 * 0.93 + d * 0.5 * math.sin(2 * q + t * 9) for q in np.linspace(-0.6, 3.9, 8)]
            f.add(_limb(P, [w * 0.6, w, w, w * 0.6], 5), k=0.3)
        for j, o in enumerate(pick((0.35, 0.95), ())):  # cloth pulled into the boot
            P = [kn + u * o + (b * math.cos(q) - np.cross(u, b) * math.sin(q)) * (1.13 - 0.1 * j) + u * 0.3 * math.cos(2 * q + 2 * j) for q in np.linspace(-0.4, 3.5, 8)]
            f.add(_limb(P, [0.12, 0.22, 0.24, 0.12], 5), k=0.16)
        # arms: shirt sleeve rolled above the elbow, sinewy forearm
        sh, el, wr = SHO[s], ELB[s], WRI[s]
        d = _n(el - sh)
        f.add(Ellipsoid(sh + d * 0.4, (1.3, 1.25, 1.2)), k=0.4)
        f.add(Cone(sh, el - d * 0.7, 1.08, 1.0), k=0.4)
        R = _along(d)
        for j, t in enumerate(pick((1.0, 1.6, 2.2), (1.5,))):
            a0 = 1.3 * j
            P = [sh + d * (t + 0.22 * math.sin(2 * q + j)) + (R[:, 0] * math.cos(q + a0) + R[:, 1] * math.sin(q + a0)) * 1.02 for q in np.linspace(0, 3.6, 7)]
            f.add(_limb(P, [0.15, 0.26, 0.26, 0.15], 5), k=0.22)
        q = el - d * 0.72
        for o, r in ((0.0, 0.36), (0.42, 0.33)):
            f.add(Torus(q - d * o, d + A([0.1, 0.06, 0]) * (1 if o else -1), 0.92, pick(r, 0.42)), k=0.06)
        f.add(Cone(q, el, 0.8, 0.68), k=0.06)
        f.add(Sphere(el, 0.74), k=0.2)
        f.add(Cone(el, wr, 0.68, 0.5), k=0.2)
        f.add(_seg(el, el + (wr - el) * 0.72, 0.84), k=0.25)
        if not config.FDM:  # tendons and veins
            R = _along(wr - el)
            for q in (0.4, 1.5, 2.7, 4.2):
                o = R[:, 0] * math.cos(q) + R[:, 1] * math.sin(q)
                f.add(_limb([el + o * 0.55, el + (wr - el) * 0.4 + o * 0.78, el + (wr - el) * 0.75 + o * 0.6, wr + o * 0.42], [0.16, 0.2, 0.18, 0.14], 5), k=0.18)


def _ring(a, z, r=0.0):
    """Point on the belt line at azimuth a (0 = front, positive toward its left)."""
    return A([(2.72 + r) * math.sin(a), 0.75 - (2.42 + r) * math.cos(a), z])


def _jerkin(f, T, rng):
    """Leather shell over the torso field T, laced down the front, with split and ragged skirts below the belt."""
    pick = config.fdm_pick
    X, Y, Z = (np.broadcast_to(q, f.d.shape) for q in f.grid())
    m = (Z > 5.5) & (Z < 15.5) & (np.abs(X) < 4.6) & (Y > -5) & (Y < 5)
    x, y, z, t = X[m], Y[m], Z[m], T.d[m]
    n1, n2 = Noise3(1.5, 51), Noise3(0.5, 52)
    crease = 0.15 * n1(x, y, z * 1.6) + pick(0.03, 0.0) * n2(x, y, z)
    a = np.arctan2(x, 0.75 - y)
    front = np.where(y < 0, np.abs(x + 0.12 * np.sin(1.7 * z)) - (0.26 + 0.07 * np.maximum(z - 10.2, 0) ** 1.3), 1.0)
    shell = t - pick(0.34, 0.45) - crease
    seam = 0.16 * np.exp(-(x / 0.13) ** 2) * (y > 1) * pick(1.0, 0.0)  # back seam and its stitches
    seam = seam - 0.2 * np.exp(-(((z * 1.5) % 1 - 0.5) / 0.2) ** 2) * (np.abs(x) < 0.42) * (y > 1) * pick(1.0, 0.0)
    shell = shell + seam
    hem = -pick(0.1, 0.0) * np.exp(-((front - 0.2) / 0.14) ** 2)  # raised edge along the lacing
    shell = smax(np.maximum(shell + hem, 8.7 - z), 0.0 - front, pick(0.08, 0.35))
    shell = np.maximum(shell, np.abs(x) - 3.05 - 0.1 * np.sin(5 * z))
    f.d[m] = smin(f.d[m], shell, 0.05)
    # skirts: folded leather hanging from the belt, open in front, split at the sides, torn at the hem
    g = np.clip((9.3 - z) / 3.4, 0, 1)
    fold = 0.24 * g * np.sin(9 * a + 0.8) + 0.12 * g * np.sin(17 * a)
    rho = 1 / np.sqrt((np.sin(a) / (2.62 + 1.15 * g)) ** 2 + (np.cos(a) / (2.35 + 1.05 * g)) ** 2)
    r = np.hypot(x, y - 0.75)
    out = (r - rho - fold) * 0.9
    th = pick(1.25, 1.8)
    tear = 6.05 + 0.32 * np.abs(((a * 2.55) % 2) - 1) + 0.35 * np.sin(6.3 * a + 1.0)
    gap = np.minimum(np.abs(a) - 0.62, np.abs(np.abs(a) - 1.75) - 0.09 * g * 2)
    sk = smax(smax(out, -(out + th), 0.1), np.maximum(tear - z, z - 9.4), 0.35)
    sk = smax(sk, -gap * 2.6, 0.35)
    f.d[m] = smin(f.d[m], sk, 0.05)
    # lacing
    if config.FDM:
        zs = ()
    else:
        zs = (10.2, 10.9, 11.6, 12.3)
    F = lambda px, pz: T.surface_point((px, 0.4, pz), (0, -1.0, -0.05))  # noqa: E731
    for i, z0 in enumerate(zs):
        for s in (-1, 1):
            w = 0.62 + 0.07 * i
            p, q = F(-s * w, z0), F(s * w, z0 + pick(0.62, 0.7))
            c = F(0, z0 + 0.32)
            if p is None or q is None or c is None:
                continue
            o = A([0, -0.27, 0])
            f.add(_limb([p + o, c + o * 0.9, q + o], [pick(0.24, 0.32)] * 3, 4), k=0.08)
            f.add(Sphere(p + o, pick(0.25, 0.36)), k=0.05)


def _belt(f, rng):
    pick = config.fdm_pick
    zb = 9.25
    for a in np.linspace(0, 2 * math.pi, 44, endpoint=False):
        tilt = zb - 0.12 * math.cos(a)
        yaw = math.degrees(math.atan2(2.42 * math.sin(a), 2.72 * math.cos(a)))
        f.add(Box(_ring(a, tilt, 0.12), (0.34, pick(0.34, 0.5), 0.55), 0.1, rot_matrix(0, 0, yaw)), k=0.04)
    for dz in pick((-0.42, 0.42), ()):  # raised edges
        P = [_ring(a, zb + dz - 0.12 * math.cos(a), 0.32) for a in np.linspace(0, 2 * math.pi, 25)]
        f.add(_limb(P, [0.24] * 3, 3), k=0.06)
    b = _ring(0, zb - 0.12, 0.42)
    f.add(Box(b, (0.85, 0.3, 0.8), 0.18), k=0.03)
    f.sub(Box(b - A([0, 0.4, 0]), (0.48, 0.25, 0.44), 0.08), k=0.03)
    f.add(Cone(b + A([-0.1, -0.12, 0]), b + A([0.55, -0.15, 0]), pick(0.17, 0.25)), k=0.03)
    f.add(_limb([b + A([0.7, 0.1, 0]), b + A([1.25, 0.05, -0.5]), b + A([1.35, -0.1, -1.7])], [pick(0.34, 0.54)] * 3, 5), k=0.05)  # belt end
    # dirk in its sheath, on its left hip
    p = _ring(1.25, zb - 0.1, 0.75)
    d = _n(A([0.28, 0.42, -1.0]))
    sd = _n(np.cross(d, _ring(1.25, 0) - A([0, 0.75, 0])))
    f.add(FlatCone(p - d * 0.2, p + d * 3.1, 0.62, 0.32, pick(0.72, 1.05), side=sd, rr=0.2), k=0.06)
    f.add(Sphere(p + d * 3.35, pick(0.4, 0.52)), k=0.05)
    f.add(Box(p - d * 0.3, (0.95, pick(0.34, 0.5), 0.28), 0.12, np.stack([sd, np.cross(d, sd), d], 1)), k=0.03)
    f.add(Cone(p - d * 0.3, p - d * 1.6, pick(0.34, 0.5), pick(0.42, 0.52)), k=0.03)
    if not config.FDM:
        for t in (0.75, 1.1, 1.45):
            f.add(Torus(p - d * t, d, 0.36, 0.13), k=0.03)
    f.add(Sphere(p - d * 1.8, pick(0.52, 0.6)), k=0.03)
    f.add(Cone(p, _ring(1.25, zb - 0.1), 0.45), k=0.1)
    # dungeon keys on a ring, on its right hip
    c = _ring(-1.05, zb - 1.0, 1.0)
    n = _n(_ring(-1.05, 0) - A([0, 0.75, 0]))
    f.add(Cone(_ring(-1.05, zb), c + A([0, 0, 0.55]), pick(0.32, 0.5)), k=0.05)
    f.add(Torus(c, n, 0.64, pick(0.31, 0.5)), k=0.04)
    sd = _n(np.cross(n, (0, 0, 1.0)))
    for q in pick((-0.45, 0.4), (0.0,)):
        e = _n(A([0, 0, -1.0]) + sd * q)
        k0 = c + e * 0.75 + n * 0.1
        rr = pick(0.31, 0.5)
        f.add(Torus(k0 + e * 0.25, n, 0.38, pick(0.31, 0.5)), k=0.03)
        f.add(Cone(k0 + e * 0.6, k0 + e * 2.3, rr), k=0.03)
        x = _n(np.cross(n, e)) * (1 if q > 0 else -1)
        for t in pick((1.75, 2.25), (2.0,)):
            f.add(Cone(k0 + e * t, k0 + e * t + x * 0.62, pick(0.32, 0.5)), k=0.02)


def _boot(f, s):
    """Iron boot: a thick sole, a plated foot, and a riveted shaft of three lames under a rolled top."""
    pick = config.fdm_pick
    an, kn, tf = ANK[s], KNEE[s], TOE[s]
    up = _n(np.cross(np.cross(tf, (0, 0, 1.0)), tf))
    B = Local(an, np.stack([np.cross(up, -tf) * -1, -tf, up], 1), 1.0)
    if np.linalg.det(B.R) < 0:
        B.R[:, 0] *= -1
    f.add(B.box((0, -0.85, -1.3), (1.12, 2.15, 0.3), 0.22), k=0.02)  # sole
    f.add(B.ell((0, -2.0, -1.3), (1.3, 1.3, 0.3)), k=0.08)
    f.add(B.ell((0, -1.35, -0.75), (1.12, 1.85, 0.95)), k=0.15)  # foot
    f.add(B.ell((0, 0.25, -0.45), (1.05, 1.1, 1.1)), k=0.2)  # heel
    f.add(B.ell((0, -2.35, -0.72), (1.24, 1.05, 0.85)), k=0.03)  # toe cap
    if not config.FDM:
        for y, w, z in ((-0.55, 1.1, 0.3), (-1.2, 1.14, 0.12)):  # lames over the instep
            P = [B.p((w * 1.02 * math.sin(q), y - 0.25 * math.cos(q), -1.0 + (z + 1.02) * math.cos(q))) for q in np.linspace(-1.35, 1.35, 9)]
            f.add(_limb(P, [0.26] * 3, 3), k=0.05)
    for q in pick((-0.8, 0.0, 0.8), ()):
        f.add(B.sphere((1.12 * math.sin(q), -1.75, -0.72 + 0.83 * math.cos(q)), 0.2), k=0.02)
    d = kn - an
    R = _along(d)
    r = lambda t: 1.08 + 0.42 * t  # noqa: E731
    top = 0.74
    f.add(Cone(an, an + d * (top - 0.04), r(0), r(top)), k=0.12)
    f.add(Cone(an + d * 0.5, kn, 1.12), k=0.12)  # breeches tucked in
    for t in (0.06, 0.3, 0.53):
        n = 26
        for i in range(n):  # lame edges, dipping to a point in front
            q0, q1 = 2 * math.pi * i / n, 2 * math.pi * (i + 1) / n
            pt = lambda q: an + d * t + (R[:, 0] * math.cos(q) + R[:, 1] * math.sin(q)) * (r(t) + 0.02) - _n(d) * 0.3 * max(0.0, float((R[:, 0] * math.cos(q) + R[:, 1] * math.sin(q)) @ tf)) ** 3  # noqa: E731
            f.add(Cone(pt(q0), pt(q1), pick(0.24, 0.3)), k=0.09)
        for q in np.linspace(0, 2 * math.pi, pick(7, 1), endpoint=False)[:pick(7, 0)]:
            o = R[:, 0] * math.cos(q + 0.3) + R[:, 1] * math.sin(q + 0.3)
            f.add(Sphere(an + d * (t + 0.1) + o * (r(t + 0.1) + 0.02), 0.2), k=0.02)
    f.add(Torus(an + d * top, d, r(top) + 0.02, pick(0.35, 0.45)), k=0.04)


# ------------------------------------------------------------------ head and cap
def _head(f, rng):
    pick, rf = config.fdm_pick, config.r_feature
    H = HEAD
    f.add(H.ell((0, 0.15, 0.4), (1.6, 1.75, 1.55)), k=0.4)
    f.add(H.ell((0, -0.9, -0.55), (1.35, 1.1, 1.1)), k=0.3)
    f.add(H.cone((0, -0.4, -1.5), (0, -1.55, -2.3), 0.95, 0.6), k=0.3)  # dropped jaw
    f.add(H.ell((0, -1.8, -2.45), (0.5, 0.42, 0.4)), k=0.25)  # jutting chin
    # hooked nose
    f.add(_limb([H.p(p) for p in ((0, -1.45, 0.8), (0, -2.1, 0.55), (0, -2.65, 0.1), (0, -2.7, -0.4))], [0.36, 0.46, 0.46, 0.3], 6), k=0.14)
    for s in (-1, 1):
        if not config.FDM:
            f.add(H.ell((s * 0.36, -2.05, -0.12), (0.27, 0.36, 0.26)), k=0.08)
        f.add(H.ell((s * 1.12, -1.25, -0.3), (0.52, 0.6, 0.42), rot_matrix(0, s * 25, 0)), k=0.35)  # cheekbone
        # big sunken eyes, half lidded
        e = A([s * 0.78, -1.36, 0.42])
        f.sub(H.sphere(e + A([0, -0.2, 0]), 0.62), k=0.08)
        f.add(H.sphere(e, 0.52), k=0.02)
        if not config.FDM:
            f.sub(H.sphere(e + A([-s * 0.03, -0.56, -0.02]), 0.2), k=0.05)
            f.add(_limb([H.p(p) for p in ((s * 0.3, -1.85, 0.1), (s * 0.75, -1.9, -0.1), (s * 1.2, -1.55, 0.15))], [0.15, 0.17, 0.13], 5), k=0.07)  # bag under the eye
        f.add(_limb([H.p(p) for p in ((s * 0.14, -1.85, 0.78), (s * 0.7, -1.88, 1.12), (s * 1.3, -1.45, 1.22), (s * 1.6, -0.85, 0.95))], [pick(q, 0.5) for q in (0.32, 0.36, 0.34, 0.27)], 6), k=0.1)
    # gape and teeth
    f.sub(H.ell((0, -1.8, -1.32), (1.06, pick(0.66, 0.5), 0.72), rot_matrix(10, 0, 0)), k=0.08)
    lip = lambda x, z, y0: H.p((x, y0 + 0.5 * x * x, z))  # noqa: E731
    xs = (-1.12, -0.6, 0, 0.6, 1.12)
    f.add(_limb([lip(x, -0.62 - 0.3 * x * x, -1.98) for x in xs], [pick(0.23, 0.42)] * 3, 5), k=0.07)
    f.add(_limb([lip(x, -2.02 + 0.55 * x * x, -1.9) for x in xs], [pick(0.23, 0.42)] * 3, 5), k=0.07)
    for x, L in pick(((-0.88, 0.95), (-0.45, 0.6), (-0.02, 0.72), (0.42, 0.52), (0.86, 1.05)), ((-0.7, 0.8), (0.0, 0.6), (0.7, 0.85))):
        q = A([x, -1.92 + 0.48 * x * x, -0.62 - 0.25 * x * x])
        f.add(H.cone(q, q + A([0, -0.1, -L]), pick(0.24, 0.4), pick(0.19, 0.34)), k=0.05)
    for x, L in pick(((-0.6, 0.72), (-0.2, 0.45), (0.22, 0.52), (0.62, 0.62)), ()):
        q = A([x, -1.84 + 0.45 * x * x, -1.95 + 0.35 * x * x])
        f.add(H.cone(q, q + A([0, -0.05, L]), 0.22, 0.18), k=0.05)
    # long ears, notched and cupped
    for s in (-1, 1):
        r, t = H.p((s * 1.45, -0.1, 0.1)), H.p((s * 3.7, 1.15, 0.85 - 0.25 * s))
        n = _n(H.R @ A([-s * 0.25, -1.0, 0.1]))
        sd = np.cross(_n(t - r), n)
        f.add(FlatCone(r, t, 0.88, pick(0.32, 0.5), pick(0.82, 1.25), side=sd, rr=0.2), k=0.12)
        m = r + (t - r) * 0.36
        f.sub(Ellipsoid(m + n * pick(0.58, 0.72), (0.42, 0.36, 1.15), np.stack([_n(sd), n, _n(t - r)], 1)), k=0.1)
        if s < 0 and not config.FDM:
            f.sub(Sphere(r + (t - r) * 0.62 - _n(sd) * 0.62, 0.28), k=0.04)
    for x, y, z in pick(((1.15, -1.75, -0.35), (-0.25, -2.75, 0.42)), ()):  # warts
        f.add(H.sphere((x, y, z), 0.2), k=0.04)


def _lock(f, P, r, rng, n=3, w=0.22):
    P = [A(p, float) for p in P]
    d = _n(P[-1] - P[0])
    sd = _n(np.cross(d, A([0.3, -0.8, 0.4])))
    for j in range(n):
        o = (j - (n - 1) / 2) * w
        Q = [p + sd * o * (1 - 0.6 * i / (len(P) - 1)) * 1.4 + rng.normal(size=3) * 0.05 * i for i, p in enumerate(P)]
        f.add(_limb(Q, [r, r * 1.05, r, r * 0.92], 5), k=0.04)


def _hair(f, body, rng):
    """Grisly hair from under the brim to the shoulders and down the hunched back; a thin beard."""
    pick = config.fdm_pick
    H = HEAD
    r = pick(0.325, 0.52)
    ns = pick(3, 1)
    for i, a in enumerate(np.linspace(84, 276, pick(17, 9))):
        t = math.radians(a)
        x, y = 1.62 * math.sin(t), 0.15 - 1.78 * math.cos(t)
        back = max(0.0, -math.cos(t))
        s = 1 if x > 0 else -1
        q = A([x, y, 0.75])
        L = 3.5 + 1.0 * back + rng.uniform(-0.5, 0.6)
        P = [H.p(q * A([0.92, 0.92, 1.0])), H.p(q + A([x * 0.22, 0.35 * back, -1.1])), H.p(q + A([x * 0.34 + rng.uniform(-0.2, 0.2), 0.75 * back + 0.25, -0.6 * L])), H.p(q + A([x * 0.52 + rng.uniform(-0.25, 0.25), 1.25 * back + 0.35, -L]))]
        if back > 0.3:  # over the hunched back: on its surface, spreading downward
            x0, P = P[0][0], P[:1]
            for j, e in enumerate((72, 42, 14, -10 - rng.uniform(0, 12))):
                xw, e = x0 * (1 + 0.16 * j) + rng.uniform(-0.12, 0.12), math.radians(e)
                d = _n(A([x0 * 0.05, math.cos(e), math.sin(e)]))
                q = body.surface_point((xw * 0.9, 0.3, 12.1), d)
                P.append(q + d * 0.24)
        else:
            for j in range(2, 4):  # clear of the shoulders
                v = float(body.sample([P[j]])[0])
                if v < 0.2:
                    P[j] = P[j] + A([s * 0.25, -0.8, 0.1]) * min(0.25 - v, 1.3)
        _lock(f, P, r, rng, ns)
    for x, L in pick(((-0.62, 0.9), (-0.32, 1.4), (0.0, 1.9), (0.32, 1.5), (0.62, 1.0)), ((-0.32, 1.2), (0.3, 1.5))):
        q = A([x, -1.85 + 0.7 * x * x, -2.75 + 0.3 * abs(x)])
        q = H.p(q)
        P = [q + A([0, 0.1, 0.25]), q + A([x * 0.2, -0.1, -0.35 * L]), q + A([x * 0.1 + 0.1, 0.15, -0.75 * L]), q + A([-x * 0.3 + 0.05, 0.05, -1.15 * L])]
        _lock(f, P, r, rng, pick(2, 1))


def _cap(f, rng):
    """Tall wool cap, slumped to its right over a rolled brim, soaked and dripping."""
    pick = config.fdm_pick
    H = HEAD
    C = _curve([H.p(p) for p in ((0, 0.15, 0.8), (0.05, 0.25, 2.2), (-0.1, 0.5, 3.6), (-0.8, 0.85, 4.8), (-2.0, 1.2, 5.2), (-3.0, 1.5, 4.5), (-3.55, 1.7, 3.3))], 12)
    L = np.r_[0, np.cumsum(np.linalg.norm(np.diff(C, axis=0), axis=1))]
    u = L / L[-1]
    rr = np.interp(u, [0, 0.12, 0.3, 0.5, 0.7, 0.88, 1.0], [1.95, 2.0, 1.6, 1.18, 0.82, 0.56, 0.5])
    for i in range(len(C) - 1):
        f.add(Cone(C[i], C[i + 1], rr[i], rr[i + 1]), k=0.02)
    # heavy folds where the wool sinks and bends, each running part of the way round
    sag = ((0.2, -0.4, 4.4, 0.34, 0.5), (0.3, 1.7, 3.9, 0.32, -0.6), (0.4, -1.6, 3.6, 0.3, 0.5), (0.47, 0.6, 3.6, 0.28, -0.4), (0.56, 2.6, 3.8, 0.27, 0.4), (0.65, 0.0, 3.4, 0.24, -0.3), (0.76, 1.6, 3.6, 0.22, 0.2))
    for t, a0, span, w, sl in sag:
        P = []
        for q in np.linspace(0, 1, 8):
            v = t + sl * 0.12 * (q - 0.5)
            i = int(np.clip(np.searchsorted(u, v), 1, len(C) - 2))
            R = _along(C[i + 1] - C[i - 1])
            a = a0 + span * q
            P.append(C[i] + (R[:, 0] * math.cos(a) + R[:, 1] * math.sin(a)) * rr[i] * 0.95)
        f.add(_limb(P, [w * 0.45, w, w * 1.05, w, w * 0.4], 5), k=pick(0.2, 0.3))
    # rolled brim, lumpy
    n = 34
    B = lambda a: H.p((1.86 * math.sin(a), 0.15 - 2.0 * math.cos(a), 1.45 + 0.4 * math.cos(a) - 0.1 * math.sin(3 * a)))  # noqa: E731
    for i in range(n):
        a, b = 2 * math.pi * i / n, 2 * math.pi * (i + 1) / n
        w = 0.43 + 0.06 * math.sin(5 * a) + 0.04 * math.sin(9 * a + 1)
        f.add(Cone(B(a), B(b), w * H.s), k=0.05)
        if not config.FDM:  # twist of the roll
            q = B(a)
            o = _n(q - H.p((0, 0.15, 1.3)))
            f.add(Cone(q + o * 0.36 * H.s + A([0, 0, 0.3]), B(b + 0.12) + o * 0.36 * H.s - A([0, 0, 0.32]), 0.17), k=0.12)
    # blood running from the brim: over the brow, the temple and the hair
    for a, L in pick(((-0.08, 0.35), (0.95, 0.9), (1.3, 1.7), (-0.9, 0.7), (-1.25, 1.5)), ((0.8, 1.1), (-0.8, 1.1))):
        q = B(a) + _n(B(a) - H.p((0, 0.15, 1.3))) * 0.36
        e = q - A([0, 0, 0.35 + L])
        f.add(Cone(q, e, pick(0.32, 0.52), pick(0.3, 0.5)), k=0.12)
        f.add(Sphere(e, pick(0.38, 0.56)), k=0.1)


# ------------------------------------------------------------------ hands and pike
def _claw_hand(f):
    """Right hand reaching out, palm forward and down, skinny fingers spread and hooked into talons."""
    pick = config.fdm_pick
    wr = WRI[-1]
    d = _n(A([0.12, -1.0, 0.3]))  # along the hand
    sd = _n(np.cross(d, (0.25, 0.3, 1.0)))  # toward its thumb side
    if sd[0] < 0:
        sd = -sd
    up = np.cross(sd, d)
    if up[2] < 0:
        up = -up
    c = wr + d * 1.15
    f.add(Cone(wr, c, 0.52, 0.6), k=0.2)
    f.add(Ellipsoid(c + d * 0.1, (1.0, 0.98, 0.52), np.stack([sd, d, up], 1)), k=0.2)
    r = pick(0.33, 0.52)
    for x, sp, L, cu in pick(((-0.78, -0.42, 0.9, 0.05), (-0.26, -0.13, 1.05, 0.0), (0.28, 0.14, 1.08, -0.05), (0.8, 0.42, 0.98, 0.1)), ((-0.8, -0.42, 0.9, 0.0), (0.0, 0.0, 1.05, 0.0), (0.8, 0.42, 0.95, 0.0))):
        P = [c + d * 0.62 + sd * x + up * 0.12]
        for l_, e in ((1.35, 0.42 - cu), (1.05, -0.32), (0.75, -1.15)):
            P.append(P[-1] + _n(d + sd * sp + up * e) * l_ * L * pick(1.0, 0.88))
        for i in range(3):
            f.add(Cone(P[i], P[i + 1], r * (1.1 - 0.05 * i), r * (1.0 - 0.03 * i)), k=0.05)
            f.add(Sphere(P[i], r * 1.3), k=0.1)
        f.add(_limb([P[3] - up * 0.0, P[3] + _n(d * 0.35 + sd * sp - up) * 0.75, P[3] + _n(-d * 0.1 + sd * sp * 0.6 - up) * 1.45], [r * 1.05, r, pick(0.31, 0.5)], 5), k=0.03)  # talon
    P = [c + sd * 0.7 - d * 0.35, c + sd * 1.6 + d * 0.45 - up * 0.15, c + sd * 2.0 + d * 1.35 - up * 0.45]
    f.add(Cone(P[0], P[1], r * 1.25, r * 1.1), k=0.12)
    f.add(Sphere(P[1], r * 1.3), k=0.08)
    f.add(Cone(P[1], P[2], r * 1.1, r), k=0.04)
    f.add(_limb([P[2], P[2] + d * 0.55 - up * 0.4, P[2] + d * 0.7 - up * 1.1], [r, r * 0.95, pick(0.31, 0.5)], 5), k=0.03)


def _fist(f, c, ax, palm, wr, rh):
    """Bony left fist closed round a shaft of radius rh through c; `palm` points from the shaft to the palm."""
    pick = config.fdm_pick
    r = pick(0.36, 0.52)
    palm = _n(palm - ax * (palm @ ax))
    b = np.cross(ax, palm)
    pm = c + palm * (rh + 0.42)
    f.add(Ellipsoid(pm, (0.56, 0.85, 1.3), np.stack([palm, b, ax], 1)), k=0.15)
    f.add(Cone(wr, pm, 0.52, 0.6), k=0.25)

    def pt(o, a, x=0.0):
        a = math.radians(a)
        return c + ax * o + (palm * math.cos(a) + b * math.sin(a)) * (rh + r * 0.75 + x)
    for o, k in pick(((-1.02, -14), (-0.34, 0), (0.34, 4), (1.02, -6)), ((-0.95, -8), (0.0, 0), (0.95, -4))):
        P = [pt(o * 0.9, 28, 0.25), pt(o, 78 + k, 0.36), pt(o, 150 + k, 0.22), pt(o * 0.97, 212 + k, 0.04)]
        for i in range(3):
            f.add(Cone(P[i], P[i + 1], r * (1.02 - 0.05 * i), r * (0.95 - 0.04 * i)), k=0.04)
            f.add(Sphere(P[i], r * (1.24 - 0.05 * i)), k=0.09)
        f.add(_limb([P[3], pt(o * 0.97 - 0.05, 238 + k, 0.1), pt(o * 0.97 - 0.15, 262 + k, 0.35)], [r * 0.95, r * 0.9, pick(0.31, 0.5)], 4), k=0.03)
    f.add(_limb([pt(0.7, -12, 0.12), pt(1.35, -65, 0.12), pt(1.5, -125, 0.02)], [r * 1.2, r * 1.12, r], 6), k=0.06)
    f.add(_limb([pt(1.5, -125, 0.02), pt(1.6, -160, 0.2)], [r * 0.95, pick(0.28, 0.5)], 4), k=0.03)


def _pike(f, rng):
    pick = config.fdm_pick
    c, ax = PIKE, PIKE_AX
    at = lambda z: c + ax * (z - c[2]) / ax[2]  # noqa: E731
    r = pick(0.5, 0.62)
    zs = np.linspace(0.1, 19.0, 40)
    w = Noise2(1.0, 5)(zs, zs * 0)
    for i in range(len(zs) - 1):  # hand-hewn ash
        f.add(Cone(at(zs[i]), at(zs[i + 1]), r + 0.04 * w[i], r + 0.04 * w[i + 1]), k=0.02)
    f.add(Cone(at(0.0), at(1.5), 0.6, 0.72), k=0.03)  # iron shoe
    R = _along(ax)
    x = _n(A([1.0, 0.35, 0]) - ax * (ax @ A([1.0, 0.35, 0])))
    y = np.cross(ax, x)
    # langets, socket, collar
    for s in (-1, 1):
        f.add(Box((at(17.0) + at(19.2)) / 2 + x * s * r * 0.85, (0.24, 0.34, 1.35), 0.1, np.stack([x, y, ax], 1)), k=0.03)
        if not config.FDM:
            for z in (16.5, 17.7):
                f.add(Sphere(at(z) + x * s * (r + 0.13), 0.19), k=0.02)
    f.add(Cone(at(18.6), at(20.2), 0.68, 0.5), k=0.03)
    f.add(Torus(at(18.7), ax, 0.55, pick(0.3, 0.4)), k=0.04)
    f.add(Torus(at(20.2), ax, 0.42, pick(0.28, 0.36)), k=0.04)
    # leaf blade with a midrib, and two lugs below it
    th = pick(0.9, 1.45)
    M = np.stack([x, y, ax], 1)
    b0, Lb = at(20.1), 5.0

    def blade(X, Y, Z):
        p = [(X - b0[0]) * M[0, i] + (Y - b0[1]) * M[1, i] + (Z - b0[2]) * M[2, i] for i in range(3)]
        v = np.clip(p[2] / Lb, 0, 1)
        half = 1.32 * np.interp(v, [0, 0.12, 0.33, 0.6, 0.85, 1.0], [0.3, 0.75, 1.0, 0.78, 0.36, 0.02])
        half = half.reshape(v.shape)
        side = np.abs(p[0]) - half
        t = th / 2 * (1 - 0.35 * np.clip(np.abs(p[0]) / np.maximum(half, 0.05), 0, 1)) + 0.2 * np.exp(-(p[0] / 0.2) ** 2) * (v < 0.9)
        return smax(smax(side * 0.85, np.abs(p[1]) - t, 0.08), np.maximum(-p[2], p[2] - Lb), 0.05) * 0.85
    f.add(Func(blade, b0 - 2.2 + ax * 2, b0 + 2.2 + ax * Lb), k=0.05)
    f.add(Cone(b0 + ax * (Lb - 1.3), b0 + ax * (Lb - 0.35), pick(0.33, 0.52), pick(0.3, 0.5)), k=0.1)
    # a victim's hair and a rag of plaid knotted below the socket
    for i in range(pick(7, 3)):
        a = 2 * math.pi * i / pick(7, 3) + 0.3
        o = R[:, 0] * math.cos(a) + R[:, 1] * math.sin(a)
        q = at(16.1) + o * r
        s = 1.6 + rng.uniform(0, 1.0)
        f.add(_limb([q, q + o * 0.3 - A([0, 0, 0.5 * s]), q + o * 0.15 - A([-0.15, -0.1, s])], [pick(0.31, 0.5), pick(0.36, 0.52), pick(0.3, 0.5)], 5), k=0.05)
    f.add(Torus(at(16.15), ax, r + 0.08, pick(0.28, 0.4)), k=0.05)
    f.add(Torus(at(15.8), ax, r + 0.06, pick(0.26, 0.4)), k=0.05)


# ------------------------------------------------------------------ base
def _ground(seed, RT):
    n1, n2, n3 = Noise2(3.4, seed), Noise2(1.1, seed + 1), Noise2(0.4, seed + 2)

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        x, y = X[:, :, 0], Y[:, :, 0]
        t = 0.12 + _voronoi_height(x, y, 4.4, seed + 3, joint=0.5, relief=0.42) + 0.07 * n1(x, y) + 0.05 * n2(x, y) + 0.025 * n3(x, y)
        crack = np.abs(Noise2(4.0, seed + 9)(x, y))
        t = t - 0.2 * np.clip(1 - crack / 0.07, 0, 1)
        # pool of blood round the helmet, level and round-edged, with a run along a joint
        q = np.hypot((x + 2.6) / 3.5, (y + 6.0) / 2.6) + 0.13 * np.sin(5 * np.arctan2(y + 6.0, x + 2.6) + 1) - 1
        q = np.minimum(q, np.hypot((x - 1.8) / 1.4, (y + 7.4) / 0.95) - 1)
        for cx, cy, rr in ((3.9, -8.2, 0.55), (4.5, -6.7, 0.4), (-6.6, -3.2, 0.5)):
            q = np.minimum(q, (np.hypot(x - cx, y - cy) - rr) / 1.2)
        lvl = 0.62 + 0.13 * np.clip(-q / 0.12, 0, 1) ** 0.5
        t = np.where(q < 0, lvl, t)
        r = np.hypot(x, y)
        t = t * np.clip((RT - r) / 0.8, 0, 1) ** 0.5
        return np.maximum(np.maximum(Z - t[:, :, None], -0.6 - Z), np.sqrt(X * X + Y * Y) - RT) * 0.85
    return Func(fn, (-RT, -RT, -0.7), (RT, RT, 1.6))


def _helm(f):
    """Reiver's steel bonnet with its cheek pieces, and his skull inside it."""
    pick = config.fdm_pick
    H = HELM
    f.add(H.ell((0, 0.15, 0.35), (1.45, 1.85, 1.5)), k=0.05)  # skull
    f.add(H.ell((0, -1.05, -0.75), (0.95, 0.85, 0.85)), k=0.2)  # upper jaw
    for s in (-1, 1):
        f.sub(H.ell((s * 0.6, -1.75, 0.0), (pick(0.44, 0.36), pick(0.55, 0.32), pick(0.42, 0.36))), k=0.06)
        if not config.FDM:
            f.add(H.ell((s * 1.05, -1.1, -0.5), (0.42, 0.5, 0.32)), k=0.15)
    if not config.FDM:
        f.sub(H.ell((0, -1.85, -0.5), (0.2, 0.4, 0.3)), k=0.05)
    for x in pick((-0.6, -0.2, 0.2, 0.6), ()):
        f.add(H.cone((x, -1.75 + 0.35 * x * x, -0.95), (x, -1.72 + 0.35 * x * x, -1.45), 0.2), k=0.02)

    def bowl(X, Y, Z):
        p = [(X - H.c[0]) * H.R[0, i] + (Y - H.c[1]) * H.R[1, i] + (Z - H.c[2]) * H.R[2, i] for i in range(3)]
        e = np.sqrt((p[0] / 1.85) ** 2 + ((p[1] - 0.2) / 2.0) ** 2 + ((p[2] - 0.2) / 1.85) ** 2)
        d = (e - 1) * 1.8
        return smax(d, -np.maximum(p[1] + 0.3, p[2] - 0.62), 0.08)
    f.add(Func(bowl, H.c - 2.3, H.c + 2.3), k=0.03)
    # brim to a point in front, comb, cheek pieces, rivets
    for s in (-1, 1):
        f.add(_limb([H.p(p) for p in ((0, -2.4, 1.0), (s * 0.95, -1.85, 0.85), (s * 1.75, -0.7, 0.6), (s * 1.95, 0.6, 0.35), (s * 1.3, 1.9, 0.1), (0, 2.45, 0.0))], [pick(0.32, 0.5)] * 6, 7), k=0.08)
        f.add(H.ell((s * 1.6, -0.45, -0.7), (pick(0.4, 0.56), 0.75, 1.15), rot_matrix(0, 0, s * 12)), k=0.05)
        for y in pick((-1.0, -0.2, 0.6, 1.3), ()):
            x = 1.85 * math.sqrt(max(0, 1 - ((y - 0.2) / 2.0) ** 2 - 0.12))
            f.add(H.sphere((s * x, y, 0.95), 0.19), k=0.02)
    f.add(H.box((0, -1.8, 0.95), (0.75, 0.55, pick(0.3, 0.5)), 0.2, rot_matrix(8, 0, 0)), k=0.12)
    P = [H.p((0, 0.2 - 2.05 * math.cos(a), 0.2 + 1.95 * math.sin(a))) for a in np.linspace(0.45, 2.9, 9)]
    f.add(_limb(P, [pick(0.3, 0.5)] * 3, 4), k=0.08)


def _wall(f, seed, RT):
    """Corner of the peel tower: courses of squared rubble with a gun loop, broken down in steps."""
    pick = config.fdm_pick
    rng = np.random.default_rng(seed)
    nz, nf = Noise3(1.3, seed + 4), Noise3(0.45, seed + 5)
    W = Local((-3.4, 7.5, 0.0), rot_matrix(0, 0, 14), 1.0)
    top = lambda x: float(np.interp(x, [-6, -3.6, -2.3, -0.5, 0.6, 2.2, 3.6, 5.5], [9.0, 9.0, 9.0, 6.4, 5.0, 3.9, 2.4, 1.2]))  # noqa: E731
    for x in np.arange(-5.3, 5.2, 0.5):  # mortar core under the ragged top
        t = max(0.4, top(x) - 0.75)
        f.add(W.box((x, 0, t / 2), (0.4, 1.0, t / 2), 0.1), k=0.05)
    z, row = 0.0, 0
    while z < 9.2:
        hh = rng.uniform(1.15, 1.6)
        x = -6.4 + (0.5 if row % 2 else 0.0)
        while x < 5.8:
            w = rng.uniform(1.5, 2.7)
            xc = x + w / 2
            if z + hh * 0.55 < top(xc):
                R = W.R @ rot_matrix(rng.uniform(-3, 3), rng.uniform(-2.5, 2.5), rng.uniform(-3, 3))
                b = Box(W.p((xc, rng.uniform(-0.12, 0.12), z + hh / 2)), (w / 2 - pick(0.07, 0.09), 1.28, hh / 2 - pick(0.07, 0.09)), 0.22, R)
                fn = lambda X, Y, Z, b=b: b(X, Y, Z) + 0.12 * nz(X, Y, Z) + pick(0.05, 0.02) * nf(X, Y, Z)  # noqa: E731
                lo, hi = b.bbox()
                f.add(Func(fn, lo - 0.2, hi + 0.2), k=0.05)
            x += w
        z += hh
        row += 1
    # inverted-keyhole gun loop with a dressed surround
    for y in pick((-1.25, 1.25), (-0.95, 0.95)):
        g = A([-1.8, y, 3.3])
        f.add(W.box(g + A([0, 0, 0.2]), (1.15, pick(0.32, 0.5), 1.75), 0.15), k=0.04)
    f.sub(W.box((-1.8, 0, 3.95), (0.33, 2.5, 1.15), 0.1), k=0.05)
    f.sub(W.cone((-1.8, -2.5, 2.75), (-1.8, 2.5, 2.75), pick(0.62, 0.5)), k=0.05)
    # fallen blocks
    for c, e, r in (((4.4, 7.9, 0.75), (1.2, 0.85, 0.7), (8, 12, 25)), ((7.0, 6.4, 0.6), (0.95, 0.8, 0.6), (-10, 6, -30)), ((5.0, 8.2, 1.75), (0.9, 0.8, 0.6), (12, -14, 50))):
        b = Box(c, e, 0.2, rot_matrix(*r))
        lo, hi = b.bbox()
        f.add(Func(lambda X, Y, Z, b=b: b(X, Y, Z) + 0.14 * nz(X, Y, Z) + 0.04 * nf(X, Y, Z), lo - 0.2, hi + 0.2), k=0.05)


def _thistle(f, rng):
    pick = config.fdm_pick
    root = A([8.3, 3.4, 0.3])
    r = pick(0.36, 0.55)
    for top, s in pick(((A([8.7, 3.8, 6.2]), 1.0), (A([7.6, 4.6, 4.3]), 0.8), (A([9.3, 2.5, 3.6]), 0.72)), ((A([8.6, 3.8, 5.6]), 1.0), (A([8.4, 2.6, 3.4]), 0.9))):
        m = (root + top) / 2 + A([0.3, -0.3, -0.1])
        f.add(_limb([root, m, top], [r, r * 0.95, r * 0.95], 6), k=0.1)
        f.add(Ellipsoid(top + A([0, 0, 0.5 * s]), A([0.88, 0.88, 0.92]) * s), k=0.05)
        n = pick(7, 0)
        for j in range(n):  # spiny bracts
            for lv, el in ((0.05, 0.5), (0.5, 1.1), (0.85, 1.8)):
                a = 2 * math.pi * (j + lv) / n
                o = A([math.cos(a), math.sin(a), 0])
                q = top + A([0, 0, lv * s]) + o * (0.72 - 0.5 * (lv - 0.45) ** 2) * s
                f.add(Cone(q, q + _n(o + A([0, 0, el])) * 0.42 * s, 0.3, 0.17), k=0.08)
        for j in range(pick(8, 4)):  # tuft of florets
            a = 2 * math.pi * j / pick(8, 4)
            o = A([math.cos(a), math.sin(a), 0]) * 0.4 * s
            f.add(Cone(top + A([0, 0, 1.1 * s]) + o * 0.6, top + A([0, 0, 2.0 * s]) + o * 1.6, pick(0.34, 0.52)), k=0.08)
        f.add(Cone(top + A([0, 0, 1.0 * s]), top + A([0, 0, 1.9 * s]), 0.45 * s), k=0.05)
    for a, L, up in pick(((200, 2.4, 0.5), (265, 2.6, 0.4), (320, 2.0, 0.6), (120, 2.2, 0.6), (165, 2.2, 1.1)), ((210, 2.3, 0.5), (285, 2.4, 0.5), (130, 2.0, 0.6))):  # lobed, spiny leaves
        t = math.radians(a)
        d, sd = A([math.cos(t), math.sin(t), 0]), A([-math.sin(t), math.cos(t), 0])
        at = lambda v: root + d * L * v + A([0, 0, 0.15 + up * 2.4 * v * (1 - v) + 0.35 * v])  # noqa: E731
        f.add(_limb([at(0), at(0.4), at(0.75), at(1.0)], [r, r * 1.05, r, pick(0.3, 0.5)], 5), k=0.05)
        for v in pick((0.35, 0.6, 0.82), (0.5,)):
            for s in (-1, 1):
                w = 0.95 * (1.1 - v * 0.6)
                f.add(Cone(at(v), at(v + 0.16) + sd * s * w + A([0, 0, 0.12]), pick(0.34, 0.5), pick(0.27, 0.48)), k=0.08)


def _bones(f):
    pick = config.fdm_pick
    r = pick(0.36, 0.52)
    for a, b in ((A([3.0, -7.6, 0.75]), A([6.6, -6.7, 0.8])), (A([-8.6, 1.2, 0.7]), A([-6.6, 3.9, 0.85]))):
        d = _n(b - a)
        sd = _n(np.cross(d, (0, 0, 1.0)))
        f.add(Cone(a, b, r), k=0.05)
        for q, o in ((a, -1), (b, 1)):
            for s in (-1, 1):
                f.add(Sphere(q + d * o * 0.12 + sd * s * 0.34, r * 1.35), k=0.08)
    c = A([-8.3, -4.6, 0.35])  # ribs of a rib cage sunk between the flags
    for i in range(pick(4, 3)):
        q = c + A([0.35, 1.0, 0]) * (i * pick(0.95, 1.35))
        f.add(_limb([q + A([-0.9, 0.2, 0]), q + A([-0.75, 0.05, 1.3 - 0.12 * i]), q + A([0.35, -0.2, 1.75 - 0.15 * i]), q + A([1.2, -0.35, 1.1 - 0.1 * i])], [pick(0.33, 0.52), pick(0.36, 0.55), pick(0.34, 0.52), pick(0.3, 0.5)], 6), k=0.06)


def build(seed=1313):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(config.fdm_pick(0.08, 0.09))
    hb = config.vox(0.09)
    rng = np.random.default_rng(seed)
    RT = R_top - 0.2

    def clip(f, RT=RT):
        X, Y, Z = f.grid()
        f.d = np.maximum(f.d, np.maximum(np.sqrt(X * X + Y * Y) - RT, -0.6 - Z)).astype(np.float32)
        return f

    lo, hi = (-11.6, -11.6, -0.7), (11.6, 7.0, 26.0)
    T = Field(lo, hi, h)
    _torso(T)
    f = Field(lo, hi, h)
    f.d = T.d.copy()
    _limbs(f)
    _jerkin(f, T, rng)
    del T
    if not config.FDM:  # weave and skin texture
        b = np.abs(f.d) < 0.3
        g = [np.broadcast_to(q, f.d.shape)[b] for q in f.grid()]
        f.d[b] += (0.03 * Noise3(0.4, seed + 7)(*g)).astype(np.float32)
    body = Field(lo, hi, h)
    body.d = f.d.copy()
    for s in (-1, 1):
        _boot(f, s)
    _belt(f, rng)
    _head(f, rng)
    _hair(f, body, rng)
    _cap(f, rng)
    _claw_hand(f)
    _pike(f, rng)
    _fist(f, PIKE, PIKE_AX, WRI[1] - PIKE + A([0.0, 0.4, 0]), WRI[1], config.fdm_pick(0.5, 0.62))
    g = Field((-R_top, -R_top, -0.7), (R_top, R_top, 11.0), hb)
    g.add(_ground(seed, RT))
    _wall(g, seed, RT)
    _helm(g)
    _bones(g)
    _thistle(g, rng)
    global HEAD_TOP
    HEAD_TOP = float(HEAD.p((0, 0.15, 1.95))[2])
    f.fill_voids()
    slim = lambda m: m.simplify(0.01) if config.QUALITY == "print" else m  # noqa: E731
    m = slim(clip(f, R - 0.15).to_manifold()) + slim(clip(g).to_manifold())
    m = bevel_base(D) + m.translate((0, 0, H))
    parts = m.decompose()
    if len(parts) > 1:
        print("pieces", sorted(((round(p.volume(), 2), [round(v, 1) for v in p.bounding_box()]) for p in parts), key=lambda q: q[0])[:-1])
        m = max(parts, key=lambda q: q.volume())
    return m


def measure_height(m):
    """Top of the skull above the base top (cap and pike excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/redcap.py",
#  "items": [
#   {"id": "detail:redcap", "name": "Redcap", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 17.0, "preview": "dnd-minis/previews/detail/redcap.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["leather"],
#     "creature_type": ["fey"],
#     "environment": ["ruins"],
#     "features": ["beard", "hooked nose", "long hair", "long teeth", "pointed ears", "ruined wall", "skull", "talons"],
#     "gear": ["belt", "dagger", "iron boots", "jerkin", "keys", "pointed cap"],
#     "origin": ["britannic", "scottish"],
#     "pose": ["boot on a victim's helmet, pike planted, talons reaching"],
#     "race": ["redcap"],
#     "role": ["brute"],
#     "weapons": ["claws", "pike"]}}
#  ]}
# ///
