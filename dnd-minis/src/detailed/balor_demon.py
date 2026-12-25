"""Balor, Huge in the SRD, on the 50 mm Large base like the other Huge figures (#1102): the demon general of the
Abyss striding over a field of split basalt, wings thrown up, a blade of forked lightning raised in the right fist
and a whip of fire trailing from the left across the ground in front.

The key is `balor_demon`: `balor` is the Fomorian king of Irish mythology, a different creature.

Built here:
- Body: own anatomy from muscle masses (`body`): a deep hunched chest, heavy trapezius, long arms, goat-jointed legs
  on cloven hooves. The hide is cooled lava: `crust` splits it into irregular plates with sunken seams between.
- Head: a horned beast skull with a dropped, roaring jaw, two tooth rows and tusks, a scowling brow over slanted
  eyes, cheek spines and two great ringed horns sweeping out and up.
- Fire: tongues of flame (`flame`) from the crown down the spine, on the shoulders, along the whip and at the hooves.
- Wings: arm, three bowed fingers and a claw each, with billowing scalloped membranes (`membrane.membrane_ops`).
- Lightning blade: one zigzag plate with bevelled edges and a barb thrown off at each kink (`lightning_blade`).
- Base: tilted basalt plates with deep cracks (`basalt`), a broken fluted column under the left hoof, a skull.

FDM: thicker blade, membranes, flame tips and claws; shallower, wider seams.

Statistics: name, size and hit points (HP 287) from the SRD 5.2 (Wizards of the Coast, CC-BY-4.0). The sculpt is an
original design: no published artwork or miniature was used as a reference.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from scipy.spatial import cKDTree

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Ellipsoid, Field, Func, Noise3, Sphere, frame, rot_matrix, smax
from detailed.canine import _n
from detailed.membrane import bezier, membrane_ops, polyline
from detailed.parts import skull_ops
from detailed.purple_worm import spike
from detailed.undead import tube_chunks
from detailed.young_dragon import catmull

META = {"name": "Balor", "diam": 50.0, "size": "L", "height": 39.0, "color": (150, 62, 40)}
TAGS = {"category": "monster", "race": "balor", "creature_type": "fiend", "role": "demon general",
        "weapons": ["lightning blade", "flame whip"], "gear": ["sword", "whip"], "armor": "none",
        "features": ["bat wings", "horns", "hooves", "tail", "flames", "cracked lava hide", "fangs"],
        "pose": "striding, wings raised, blade high, whip trailing across the ground"}
HEAD_TOP = None
A3 = lambda *q: np.array(q, float)  # noqa: E731


def _path(ops, pts, rs, k=0.3, n_per=7):
    """Tapered tube on a spline; rs are radii at the control points."""
    Q = catmull(pts, n_per)
    r = np.interp(np.linspace(0, len(pts) - 1, len(Q)), np.arange(len(pts)), rs)
    for c in tube_chunks(Q, list(r), 10, exact=True):
        ops.append(("add", c, k))
    return Q


def _muscle(ops, a, b, w, t, k=0.6, over=1.12, up=(0, -1, 0)):
    """Belly of a muscle from a to b: half width w, half thickness t."""
    u, v, d = frame(b - a, up)
    ops.append(("add", Ellipsoid((a + b) / 2, (w, t, np.linalg.norm(b - a) / 2 * over), np.column_stack([u, v, d])), k))


def flame(ops, p, d, L, r, curl, k=0.25):
    """A tongue of fire: swells above the root, then draws out into an S-curved point."""
    d, c = _n(d), np.asarray(curl, float)
    c = c - d * (c @ d)
    c = _n(c) if np.linalg.norm(c) > 1e-6 else c
    pts = [p - d * 0.4, p + d * 0.25 * L + c * 0.10 * L, p + d * 0.55 * L + c * 0.12 * L,
           p + d * 0.8 * L - c * 0.02 * L, p + d * L - c * 0.16 * L]
    _path(ops, pts, [0.8 * r, r, 0.8 * r, 0.52 * r, config.fdm_pick(0.34, 0.54)], k)


def crust(f, seed, mask):
    """Split the skin into irregular plates with sunken seams: distance between the two nearest cell centres."""
    cell, width, depth = 2.5, config.fdm_pick(0.40, 0.46), config.fdm_pick(0.34, 0.28)
    idx = np.nonzero(np.abs(f.d) < 1.2)
    P = f.lo + f.h * np.stack(idx, 1)
    lo, hi = P.min(0) - cell, P.max(0) + cell
    g = np.stack(np.meshgrid(*[np.arange(a, b, cell) for a, b in zip(lo, hi)], indexing="ij"), -1).reshape(-1, 3)
    g = g + np.random.default_rng(seed).uniform(-0.45, 0.45, g.shape) * cell
    n = Noise3(1.6, seed)
    warp = 0.35 * np.stack([n(P[:, 0] + 31 * i, P[:, 1], P[:, 2]) for i in range(3)], 1)
    q, _ = cKDTree(g).query(P + warp, k=2, workers=-1)
    seam = np.exp(-((q[:, 1] - q[:, 0]) / width) ** 2)
    dome = 0.10 * np.clip(1 - q[:, 0] / (0.7 * cell), 0, 1)
    f.d[idx] += (mask(P) * (depth * seam - dome) - 0.04 * n(*(1.9 * P.T))).astype(np.float32)


def limb_arm(ops, sh, el, wr, sg):
    """Upper arm and forearm with separate deltoid, biceps, triceps and forearm bellies."""
    ops.append(("add", Cone(sh, el, 2.0, 1.55), 0.5))
    ops.append(("add", Cone(el, wr, 1.6, 1.15), 0.5))
    ax, fa = _n(el - sh), _n(wr - el)
    bend = _n(fa - ax * (fa @ ax))  # side toward which the elbow closes
    _muscle(ops, sh - ax * 1.6 + A3(sg * 0.5, 0, 0.5), sh + (el - sh) * 0.55, 2.75, 2.7, 0.5)
    _muscle(ops, sh + (el - sh) * 0.25 + bend * 0.85, sh + (el - sh) * 0.95 + bend * 0.75, 1.6, 1.6, 0.4)
    _muscle(ops, sh + (el - sh) * 0.15 - bend * 0.9, sh + (el - sh) * 0.9 - bend * 0.8, 1.7, 1.6, 0.4)
    side = np.cross(ax, bend)
    for s2 in (-1, 1):
        _muscle(ops, el - fa * 0.4 + side * s2 * 0.8, el + (wr - el) * 0.62 + side * s2 * 0.55, 1.35, 1.45, 0.4)


def fist(ops, wr, fw, ax, rh):
    """Clawed fist closed round a grip along ax; returns the grip centre. fw: along the forearm."""
    ax = _n(ax)
    fw = _n(fw - ax * (fw @ ax))
    q = np.cross(ax, fw)
    g = wr + fw * (rh + 2.1)
    ops.append(("add", Ellipsoid(g - fw * (rh + 0.65), (2.45, 1.35, 1.75), np.column_stack([ax, fw, q])), 0.45))
    R = rh + 0.52
    for i in range(4):
        o = ax * (i - 1.5) * 1.22
        pts = [g + o + (fw * math.cos(t) + q * math.sin(t)) * R / max(abs(math.cos(t)), abs(math.sin(t))) ** 0.55  # squared at the knuckles
               for t in np.linspace(math.pi * 0.72, -math.pi * 0.62, 8)]
        _path(ops, pts, [0.74, 0.82, 0.66, 0.76, 0.62, 0.7, 0.6, 0.45], 0.07, 3)
    th = [g - fw * R * 0.9 - q * 0.9 + ax * 2.0, g - q * R * 1.1 + ax * 2.6, g - q * R * 0.75 + fw * R * 0.7 + ax * 2.3]
    _path(ops, th, [0.85, 0.75, 0.5], 0.12, 4)
    return g


def leg(ops, hip, kn, hk, ft, sg):
    """Goat-jointed leg on a cloven hoof whose sole is at ft."""
    ops.append(("add", Cone(hip, kn, 2.9, 2.0), 0.7))
    _muscle(ops, hip + A3(sg * 0.9, -0.8, 0.6), kn + (hip - kn) * 0.12, 2.6, 2.9, 0.6)
    _muscle(ops, hip + A3(-sg * 0.3, 1.5, -0.2), kn + (hip - kn) * 0.25 + A3(0, 1.5, 0), 2.3, 2.1, 0.6)
    ops.append(("add", Sphere(kn, 2.05), 0.4))
    ops.append(("add", Cone(kn, hk, 1.95, 1.4), 0.5))
    _muscle(ops, kn + (hk - kn) * 0.05 + A3(0, 0.7, -0.8), kn + (hk - kn) * 0.72 + A3(0, 0.2, -0.3), 2.0, 2.0, 0.5)
    ops.append(("add", Sphere(hk, 1.65), 0.4))
    fet = ft + A3(0, 0.5, 2.5)
    ops.append(("add", Cone(hk, fet, 1.5, 1.45), 0.4))
    ops.append(("add", Sphere(fet + A3(0, -0.1, 0.1), 1.75), 0.35))


def hoof(ops, ft, sg):
    for s2 in (-1, 1):  # two toes, splayed, flat-soled
        yaw = rot_matrix(0, 0, s2 * 9 + sg * 14)
        c = ft + yaw @ A3(s2 * 1.12, -0.8, 0)

        def toe(X, Y, Z, c=c, R=yaw):
            dx, dy, z = X - c[0], Y - c[1], Z - c[2]
            x, y = dx * R[0, 0] + dy * R[1, 0], dx * R[0, 1] + dy * R[1, 1]
            t = np.clip(z / 2.6, 0, 1)
            e = np.sqrt((x / (1.1 - 0.12 * t)) ** 2 + ((y - 0.75 * t) / (2.3 - 0.9 * t)) ** 2)
            ring = 0.07 * np.cos(2 * math.pi * z / 0.75)
            return smax((e - 1) * 0.85 + ring * 0.6, np.maximum(z - 2.6, -0.8 - z), 0.25) * 0.85

        ops.append(("add", Func(toe, c - 2.9, c + 3.1), 0.12))


def body(ops, J):
    """Torso from pelvis to neck: ribcage, pectorals, lats, trapezius and a banded belly."""
    ch, pv, nk, hd = J["chest"], J["pelvis"], J["neck"], J["head"]
    Rt = rot_matrix(16, 0, 0)  # hunched forward
    add = lambda c, r, k=0.7, R=Rt: ops.append(("add", Ellipsoid(c, r, R), k))  # noqa: E731
    add(ch, (6.3, 4.5, 6.0), 0.0)
    ops.append(("add", Cone(ch + A3(0, 0.6, -3), pv, 4.7, 4.1), 1.2))
    add(pv, (4.9, 3.6, 3.3), 1.0)
    ops.append(("add", Cone(nk, hd, 3.0, 2.3), 0.9))
    for sg in (-1, 1):
        add(ch + A3(sg * 2.9, -3.3, 1.9), (3.35, 1.9, 2.5), 0.35, rot_matrix(20, 0, sg * 22))  # pectorals
        add(ch + A3(sg * 4.6, 1.2, -0.6), (2.0, 3.1, 5.6), 1.1, rot_matrix(12, sg * 12, 0))  # lats
        ops.append(("add", Cone(nk + A3(sg * 1.2, 1.2, 1.4), J["sh"][sg] + A3(-sg * 0.8, 0.4, 1.3), 2.3, 1.9), 0.9))
        for i in range(3):  # belly blocks
            add(pv + A3(sg * 1.35, -3.75 - 0.12 * i, 0.9 + 2.0 * i), (1.42, 0.95, 1.05), 0.22, rot_matrix(8, 0, sg * 12))
        add(ch + A3(sg * 2.5, 3.7, 2.0), (2.4, 1.7, 3.5), 0.6)  # shoulder blades


def head(ops, C, a, up, s):
    """Roaring horned head at C facing a."""
    U = _n(up - a * (up @ a))
    S = np.cross(U, -a)  # its left
    R = np.column_stack([S, a, U])
    Q = lambda x, y, z: C + s * (S * x + a * y + U * z)  # noqa: E731
    E = lambda c, r, M=R: Ellipsoid(c, np.asarray(r, float) * s, M)  # noqa: E731
    add = lambda p, k: ops.append(("add", p, k))  # noqa: E731
    sub = lambda p, k: ops.append(("sub", p, k))  # noqa: E731
    tip = config.fdm_pick(0.33, 0.52)
    add(E(Q(0, 0, 0.6), (2.6, 2.9, 2.6)), 0.6)
    add(E(Q(0, 2.7, 0.15), (1.75, 2.35, 1.2), R @ rot_matrix(-10, 0, 0)), 0.6)  # muzzle
    J = R @ rot_matrix(-34, 0, 0)
    K = lambda x, y, z: Q(0, 0.5, -1.0) + s * (J @ A3(x, y, z))  # noqa: E731
    add(E(K(0, 1.9, -0.75), (1.75, 2.6, 0.95), J), 0.5)  # dropped jaw
    add(E(K(0, 3.9, -1.0), (0.95, 0.7, 0.9), J), 0.4)
    sub(E(Q(0, 3.1, -1.35), (1.3, 2.9, 0.95), R @ rot_matrix(-19, 0, 0)), 0.2)  # mouth
    _path(ops, [K(0, 0.4, 0.0), K(0, 1.9, 0.35), K(0.15, 3.2, 0.5), K(0.35, 4.3, 1.1)], [0.8 * s, 0.75 * s, 0.6 * s, tip], 0.2, 5)
    for sg in (-1, 1):
        add(E(Q(sg * 1.75, 0.9, -0.75), (0.95, 1.5, 1.2)), 0.5)  # cheek
        for y, x, ln in ((4.35, 0.6, 1.0), (3.7, 1.15, 1.75), (2.75, 1.38, 0.95), (1.95, 1.45, 0.85)):  # upper teeth
            for c in spike(Q(sg * x, y, -0.45), -U + a * 0.1, (ln + 0.3) * s, config.fdm_pick(0.42, 0.55), tip, bend=-a * 0.15):
                add(c, 0.1)
        for y, x, ln in ((4.0, 0.5, 0.7), (3.4, 1.05, 2.1), (2.4, 1.3, 0.8), (1.6, 1.4, 0.7)):  # lower teeth and tusk
            for c in spike(K(sg * x, y, -0.35), J @ A3(sg * 0.12, 0.1, 1), (ln + 0.3) * s, config.fdm_pick(0.44, 0.56), tip):
                add(c, 0.1)
        add(Cone(Q(sg * 0.45, 3.1, 1.15), Q(sg * 2.35, 1.5, 2.15), 0.62 * s, 0.85 * s), 0.3)  # scowling brow
        sub(E(Q(sg * 1.35, 2.35, 1.0), (0.95, 0.75, 0.5), R @ rot_matrix(0, -sg * 24, sg * -28)), 0.12)
        add(E(Q(sg * 1.3, 1.95, 0.98), (0.6, 0.5, 0.34), R @ rot_matrix(0, -sg * 24, sg * -28)), 0.0)  # eye
        sub(Sphere(Q(sg * 0.55, 4.7, 0.62), 0.3 * s), 0.12)  # nostril
        add(Cone(Q(sg * 0.7, 4.1, 0.55), Q(sg * 1.5, 2.6, -0.05), 0.5 * s, 0.45 * s), 0.2)  # snarl fold
        for y, z, ln in ((0.6, -1.3, 2.3), (-0.5, -0.5, 2.7), (-1.0, 0.7, 2.4)):  # cheek spines
            for c in spike(Q(sg * 2.1, y, z), S * sg - a * 0.9 - U * 0.25, ln * s, 0.68 * s, tip, bend=U * 0.3):
                add(c, 0.25)
        H = catmull([Q(sg * 1.7, -0.6, 2.0), Q(sg * 3.9, -0.9, 3.3), Q(sg * 6.2, -0.1, 4.9), Q(sg * 6.7, 1.3, 7.2), Q(sg * 5.4, 2.4, 9.3)], 10)
        t = np.linspace(0, 1, len(H))
        r = np.interp(t, (0, 0.4, 1), (1.3 * s, 1.1 * s, config.fdm_pick(0.38, 0.55))) + 0.13 * np.sin(t * 2 * math.pi * 12) * (t < 0.8)
        for c in tube_chunks(H, list(r), 8, exact=True):
            add(c, 0.3)
    add(E(Q(0, 4.5, 0.65), (0.6, 0.5, 0.4)), 0.25)  # nose
    for y, z in ((1.5, 3.0), (3.0, 1.55)):  # brow boss and snout ridge
        for c in spike(Q(0, y, z - 0.3), U + a * 0.2, 1.3 * s, 0.6 * s, tip, bend=-a * 0.3):
            add(c, 0.25)
    for z in (-1, 0, 1):  # chin beard of spines
        for c in spike(K(z * 0.65, 3.6 - abs(z) * 0.5, -1.4), J @ A3(z * 0.2, 0.25, -1), (2.0 - 0.5 * abs(z)) * s, 0.5 * s, tip, bend=-a * 0.3):
            add(c, 0.2)
    return S, U


def wing(ops, J, sg):
    """Raised bat wing: arm, three bowed fingers, thumb claw and four membrane panels."""
    M = lambda x, y, z: A3(sg * x, y, J["H"] + z)  # noqa: E731
    t = config.fdm_pick(0.82, 1.12)
    root, el, wr = M(2.8, 4.0, 32.5), M(8.6, 10.2, 38.0), M(11.0, 11.8, 49.0)
    tips = [M(20.4, 9.4, 53.5), M(20.8, 9.8, 39.0), M(16.2, 15.6, 27.0)]
    mids = [M(16.0, 10.0, 55.0), M(18.4, 12.0, 48.5), M(15.4, 16.6, 39.5)]
    ops += [("add", Cone(root, el, 1.9, 1.3), 0.5), ("add", Cone(el, wr, 1.3, 1.0), 0.3), ("add", Sphere(el, 1.5), 0.3),
            ("add", Sphere(wr, 1.25), 0.3)]
    _muscle(ops, root, el, 1.7, 1.9, 0.5, 0.95)
    _muscle(ops, el, el + (wr - el) * 0.7, 1.3, 1.5, 0.4)
    F = [bezier(wr, m, q) for m, q in zip(mids, tips)]
    hint = A3(sg * 0.3, 1, 0)
    for A, B in zip(F[:-1], F[1:]):
        ops += membrane_ops(A, B, t, nu=12, nv=8, scallop=0.17, sag=1.1, hint=hint)
    # membrane between the last finger and the arm, reaching down to the hip
    ops += membrane_ops(F[2], polyline([wr, el, root + A3(sg * 0.6, 0.6, -1.0), M(3.2, 5.2, 24.0)]), t, nu=16, nv=12,
                        scallop=0.13, sag=1.4, hint=hint)
    for n, (fn, q) in enumerate(zip(F, tips)):
        u = np.linspace(0, 1, 15)
        r = np.interp(u, (0, 1), (0.95, config.fdm_pick(0.48, 0.62))) + 0.22 * np.exp(-((u - 0.42) / 0.05) ** 2)
        for c in tube_chunks([fn(x) for x in u], list(r), 7, exact=True):
            ops.append(("add", c, 0.25))
        for c in spike(q, _n(fn(1.0) - fn(0.9)), 1.6, 0.55, config.fdm_pick(0.34, 0.54)):
            ops.append(("add", c, 0.15))
    for c in spike(wr, (sg * -0.35, -0.75, 0.8), 4.2, 0.95, config.fdm_pick(0.36, 0.54), bend=(sg * 0.2, -0.4, -0.2)):
        ops.append(("add", c, 0.3))


def lightning_blade(ops, g, ax, wide):
    """Forked-lightning sword: g is the grip centre, ax points to the tip, wide spans the blade's flat."""
    u = _n(wide - ax * (wide @ ax))
    v = np.cross(ax, u)
    add = lambda p, k=0.1: ops.append(("add", p, k))  # noqa: E731
    z0, L = 3.8, 17.0
    kz = np.array([0, 3.0, 5.0, 8.0, 10.0, 12.8, 14.4, 17.0])  # kinks along the blade
    kx = np.array([0, 1.3, -1.25, 1.1, -1.05, 0.8, -0.6, 0.1])
    lo = config.fdm_pick(0.36, 0.56)

    def blade(X, Y, Z):
        dx, dy, dz = X - g[0], Y - g[1], Z - g[2]
        x, y, z = (dx * q[0] + dy * q[1] + dz * q[2] for q in (u, v, ax))
        z = z - z0
        w = np.interp(z, (0, 13, L), (1.9, 1.25, lo))
        e = (np.abs(x - np.interp(z, kz, kx)) - w) * 0.8
        th = np.maximum(config.fdm_pick(0.7, 0.85) + 0.36 * e, lo)  # thickest along the middle, bevelled to the edges
        return smax(smax(np.abs(y) - th, e, 0.12), np.maximum(z - L, -0.5 - z), 0.15) * 0.85

    add(Func(blade, np.minimum(g, g + ax * 22) - 3.2, np.maximum(g, g + ax * 22) + 3.2))
    for i in range(1, 6):  # a barb of lightning off each kink
        sd = math.copysign(1.0, kx[i])
        p = g + ax * (z0 + kz[i]) + u * (kx[i] + sd * 0.9)
        t = p + u * sd * (2.5 - 0.22 * i) + ax * (2.6 - 0.2 * i)
        for q in (0.0, 0.5):  # two cones side by side: a flat, straight fork
            add(Cone(p + ax * (q - 0.5), t, 0.62, lo), 0.08)
    add(Cone(g - ax * 3.4, g + ax * 3.2, config.r_haft(0.72)))
    for sd in (-1, 1):  # crossguard of two hooked spines
        _path(ops, [g + ax * 3.4, g + ax * 3.5 + u * sd * 2.0, g + ax * 4.5 + u * sd * 3.6, g + ax * 6.1 + u * sd * 4.0],
              [1.1, 0.95, 0.7, lo], 0.2, 5)
    add(Sphere(g - ax * 3.9, 1.15), 0.2)
    for c in spike(g - ax * 4.4, -ax, 1.8, 0.7, lo):
        add(c, 0.15)


def basalt(H, R_top, seed):
    """Split basalt: Voronoi plates at slightly different heights and tilts, with deep cracks between them."""
    rng = np.random.default_rng(seed)
    g = np.stack(np.meshgrid(np.arange(-27, 28, 7.0), np.arange(-27, 28, 7.0), indexing="ij"), -1).reshape(-1, 2)
    g = g + rng.uniform(-2.7, 2.7, g.shape)
    hs, tl = rng.uniform(0.75, 1.75, len(g)), rng.uniform(-0.07, 0.07, (len(g), 2))
    tree, n = cKDTree(g), Noise3(1.7, seed)

    def fn(X, Y, Z):
        x, y = (np.broadcast_to(q[:, :, :1], (X.shape[0], Y.shape[1], 1))[:, :, 0] for q in (X, Y))
        P = np.stack([x.ravel(), y.ravel()], 1)
        wv = np.stack([n(P[:, 0], P[:, 1], np.full(len(P), c)) for c in (0.0, 9.0)], 1) * 0.45
        q, i = tree.query(P + wv, k=2)
        gap = q[:, 1] - q[:, 0]
        i = i[:, 0]
        top = hs[i] + ((P - g[i]) * tl[i]).sum(1) + 0.12 * n(P[:, 0] * 2, P[:, 1] * 2, np.zeros(len(P)))
        top = top * np.clip((gap - 0.35) / 0.75, 0, 1) ** 0.5 + 0.05
        top = top * np.clip((R_top - 0.7 - np.hypot(*P.T)) / 0.9, 0, 1) ** 0.5
        return (Z - H - top.reshape(x.shape)[:, :, None]) * 0.7

    return Func(fn, (-R_top, -R_top, H - 0.7), (R_top, R_top, H + 2.6))


def column(ops, c, R, r, L):
    """Fallen fluted column drum along R's local z, broken at the far end."""
    n = Noise3(1.8, 5)

    def fn(X, Y, Z):
        dx, dy, dz = X - c[0], Y - c[1], Z - c[2]
        x, y, z = (dx * R[0, i] + dy * R[1, i] + dz * R[2, i] for i in range(3))
        q, t = np.sqrt(x * x + y * y), np.arctan2(y, x)
        flute = 0.32 * np.abs(np.sin(t * 6)) ** 0.7 * (z > -L + 1.3)
        end = np.maximum(-L - z, z - L + 1.1 * n(x, y, z * 0) + 0.25 * x)
        return smax(q - r - 0.3 + flute, end, 0.2) * 0.8

    ops.append(("add", Func(fn, c - L - 2, c + L + 2), 0.15))


def build(seed=1102):
    global HEAD_TOP
    D = META["diam"]
    _, H, R_top = base_dims(D)
    rng = np.random.default_rng(seed)
    V = lambda x, y, z: A3(x, y, H + z)  # noqa: E731
    J = {"H": H, "pelvis": V(0.2, 2.6, 20.0), "chest": V(0.0, 0.4, 28.6), "neck": V(-0.2, -1.6, 33.6), "head": V(-0.8, -5.6, 36.2),
         "sh": {-1: V(-8.0, 0.6, 33.0), 1: V(8.0, 0.2, 31.6)}}
    f = Field((-R_top, -R_top, H - 0.8), (R_top, R_top, H + 60.0), config.vox(config.fdm_pick(0.18, 0.18)))
    # ---- body and limbs, then the cracked hide over them
    ops = []
    body(ops, J)
    el = {-1: V(-14.6, 1.2, 31.6), 1: V(13.4, 1.6, 25.2)}
    wr = {-1: V(-15.4, -3.6, 37.2), 1: V(14.4, -4.6, 21.4)}
    for sg in (-1, 1):
        limb_arm(ops, J["sh"][sg], el[sg], wr[sg], sg)
    hock = {-1: V(-8.6, 7.0, 8.0), 1: V(8.4, -0.6, 10.2)}
    feet = {-1: V(-8.6, 4.6, 1.3), 1: V(8.4, -5.0, 4.2)}
    leg(ops, V(-3.6, 2.6, 19.0), V(-8.4, -1.6, 13.6), hock[-1], feet[-1], -1)
    leg(ops, V(3.8, 2.0, 19.0), V(8.2, -5.4, 15.6), hock[1], feet[1], 1)
    tail = _path(ops, [V(0, 4.6, 19.5), V(0.4, 9.4, 15.6), V(1.6, 13.4, 9.4), V(6.6, 16.8, 4.0), V(13.0, 14.6, 2.6), V(17.6, 8.4, 3.0),
                       V(18.6, 3.0, 5.6)], [2.7, 2.2, 1.8, 1.45, 1.15, 0.9, 0.65], 0.6, 9)
    f.apply_ops(ops)
    belly = J["chest"] + A3(0, -5.0, -2.5)

    def mask(P):  # quieter over the muscles of the chest and belly
        return 1.0 - 0.72 * np.exp(-(((P - belly) / A3(5.5, 3.0, 8.0)) ** 2).sum(1))

    crust(f, seed, mask)
    ops = []
    # ---- tail spines and barb
    for i in range(6, len(tail) - 4, 5):
        d = _n(tail[i + 1] - tail[i - 1])
        up = _n(A3(0, 0.5, 1) - d * (d @ A3(0, 0.5, 1)))
        w = 1 - i / len(tail)
        for c in spike(tail[i] + up * (0.5 + 1.6 * w), up + d * 0.7, 1.5 + 1.7 * w, 0.55 + 0.45 * w, config.fdm_pick(0.35, 0.54)):
            ops.append(("add", c, 0.3))
    flame(ops, tail[-1], (0.0, -0.35, 1), 6.0, 1.35, (0, 1, 0), 0.3)
    flame(ops, tail[-1], (-0.55, -0.5, 1), 4.0, 0.95, (0, -1, 0), 0.3)
    # ---- spurs at the elbows and hocks
    for sg in (-1, 1):
        ax, fa = _n(el[sg] - J["sh"][sg]), _n(wr[sg] - el[sg])
        back = _n(ax - fa)
        for q, d, ln in ((el[sg] + back * 0.7, back, 3.8), (hock[sg] + A3(0, 0.7, 0.3), A3(0, 0.75, 0.7), 3.4)):
            for c in spike(q, d, ln, 1.1, config.fdm_pick(0.36, 0.54), bend=A3(0, 0, 0.3)):
                ops.append(("add", c, 0.4))
    # ---- head, wings, fists
    aim = _n(A3(-0.14, -0.97, 0.16))
    S, U = head(ops, J["head"], aim, A3(0, 0, 1), 1.24)
    for sg in (-1, 1):
        wing(ops, J, sg)
        hoof(ops, feet[sg], sg)
    ax = _n(A3(-0.03, 0.05, 1.0))
    g = fist(ops, wr[-1], wr[-1] - el[-1], ax, 0.72)
    lightning_blade(ops, g, ax, A3(1, -0.25, 0))
    wa = _n(A3(0.2, -0.9, 0.42))
    gw = fist(ops, wr[1], wr[1] - el[1], wa, 0.72)
    # ---- whip of fire: out of the fist, over and down, then snaking across the ground in front
    ops.append(("add", Cone(gw - wa * 3.6, gw + wa * 3.0, config.r_haft(0.72)), 0.1))
    ops.append(("add", Sphere(gw - wa * 3.8, 1.05), 0.2))
    wp = [gw + wa * 2.4, gw + wa * 4.4, V(15.9, -12.5, 20.4), V(15.8, -14.5, 16.8), V(15.4, -15.3, 11.0), V(13.6, -16.4, 5.4), V(9.0, -18.6, 2.3),
          V(2.0, -17.6, 2.0), V(-4.0, -14.4, 2.0), V(-10.4, -15.6, 2.2), V(-15.4, -13.4, 2.8), V(-17.0, -8.6, 5.2), V(-14.8, -6.0, 8.6)]
    W = _path(ops, wp, [0.95, 1.0, 1.0, 1.0, 1.0, 1.05, 1.0, 0.95, 0.9, 0.85, 0.8, 0.7, 0.5], 0.2, 8)
    for i in range(6, len(W) - 3, 4):
        d = _n(W[i + 1] - W[i - 1])
        out = -A3(W[i][0], W[i][1], 0) / 45 + A3(0, 0, 1) + d * rng.uniform(0.2, 0.9) + rng.uniform(-0.45, 0.45, 3)
        flame(ops, W[i], out, rng.uniform(2.6, 4.4), rng.uniform(0.75, 0.95), d * rng.choice([-1, 1]), 0.35)
    # ---- mane of fire from the crown down the spine, and off the shoulders
    C = J["head"]
    for row, (y, z, ln, w) in enumerate(((0.2, 2.9, 5.4, 1.2), (2.2, 2.6, 7.0, 2.6), (4.2, 1.6, 7.8, 3.6), (6.4, -0.2, 7.4, 4.2))):
        for x in np.linspace(-1, 1, 3 + (row > 0) + (row > 1)):
            p = C + A3(x * w * 0.75, y + 0.4 * abs(x), z - 0.9 * abs(x))
            flame(ops, p, A3(0.38 * x, 0.55 + 0.12 * row, 1.0 - 0.1 * row), ln * rng.uniform(0.8, 1.1), 1.2, A3(rng.uniform(-1, 1), 0.6, 0), 0.5)
    for z, y, ln in ((29.5, 5.6, 5.4), (26.0, 5.6, 4.8), (22.8, 5.6, 4.0)):
        for x in (-1, 1):
            flame(ops, V(x * 1.0, y - 0.6, z), (0.25 * x, 1.0, 0.95), ln * rng.uniform(0.85, 1.1), 1.05, A3(x, 0, 0.5), 0.4)
    for sg in (-1, 1):
        for x, y, ln in ((0.0, 0.0, 4.6), (1.5, -0.9, 3.4), (1.3, 1.3, 3.8)):
            flame(ops, J["sh"][sg] + A3(sg * x, y, 2.2 - 0.35 * x), (sg * 0.5, 0.25, 1), ln, 1.0, A3(0, 1, 0), 0.4)
    # ---- ground: basalt, column under the left hoof, skull, flames at the hooves
    ops.append(("add", basalt(H, R_top, seed), 0.0))
    column(ops, V(9.6, -3.8, 1.8), rot_matrix(0, 0, 24) @ rot_matrix(0, 90, 0), 2.6, 6.6)
    ops += skull_ops(V(-7.6, -7.6, 2.6), yaw=-18.0, pitch=-12.0, scale=0.95)
    for x, y, ln in ((-12.2, 3.0, 4.6), (-11.8, 6.6, 5.6), (-5.4, 7.6, 4.8), (-13.6, 9.8, 3.6), (-4.6, 3.6, 3.4), (1.0, 7.6, 3.6)):
        flame(ops, V(x, y, 1.2), (rng.uniform(-0.2, 0.2), 0.2, 1), ln, 1.15, A3(rng.uniform(-1, 1), 1, 0), 0.5)
    f.apply_ops(ops)
    X, Y, Zg = f.grid()
    f.d = np.maximum(f.d, (H - 0.6) - np.broadcast_to(Zg, f.d.shape)).astype(np.float32)
    f.d = np.maximum(f.d, np.broadcast_to(np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.2), f.d.shape)).astype(np.float32)
    f.d[f.d == 0] = 1e-4
    HEAD_TOP = float(J["head"][2] + 3.2 * 1.24 - H)  # crown of the skull under the fire
    base, _ = textured_base(D, "rocky", seed=seed)
    parts = sorted((base + f.to_manifold()).decompose(), key=lambda q: -q.volume())
    for q in parts[1:]:  # only sub-millimetre crumbs cut off by the rim may be dropped
        if q.volume() > 0.5:
            raise RuntimeError(f"detached piece of {q.volume():.2f} mm3 at {q.bounding_box()}")
    return parts[0]


def measure_height(m):
    """Crown of the skull above the base top (horns, fire, wings and blade excluded)."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/balor_demon.py",
#  "items": [
#   {"id": "detail:balor_demon", "name": "Balor", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 39.0, "preview": "dnd-minis/previews/detail/balor_demon.jpg", "hp": 287, "armor_class": 19, "challenge": 19.0, "stat_block": "Balor (SRD 5.2)", "engraved": "HP 287",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["fiend"],
#     "damage": ["fire", "force", "lightning"],
#     "environment": ["abyss"],
#     "features": ["bat wings", "cracked lava hide", "fangs", "flames", "hooves", "horns", "tail"],
#     "gear": ["sword", "whip"],
#     "immunity": ["fire", "poison"],
#     "origin": ["irish"],
#     "pose": ["striding, wings raised, blade high, whip trailing across the ground"],
#     "race": ["balor"],
#     "resistance": ["cold", "lightning"],
#     "role": ["demon general"],
#     "weapons": ["flame whip", "lightning blade"]}}
#  ]}
# ///
