"""Mapinguari, Large, 50 mm base: the giant one-eyed beast of Amazonian folklore, a shaggy, ground-sloth-like
monster with huge hooked claws, a single great eye, a gaping fanged mouth in its belly and backward-turned feet.
It has reared up beside a rubber tree that somebody was tapping: one hand is hooked round the trunk, the other is
raised to strike, and the belly roars.

Detail pass (modelled from scratch; it was the shared human figure under lumpy noise, with stick fingers):
- Body: a ground sloth's, very broad in the hips, pot-bellied, propped on a thick tail.
- Belly mouth: an upright maw with swollen lips, two staggered rows of fangs, a ribbed gullet and a long tongue
  hanging out over the lower lip; bare, creased skin round it.
- Head: small and low, one great lidded eye under a single brow, short wrinkled snout, bared teeth, round ears.
- Hands: three fingers each, with a sloth's long hooked claws. Feet: turned backward, heels to the front.
- Coat: overlapping matted locks combed down the back, arms, flanks, legs and tail; mane and beard.
- Base (earth): the tapped rubber tree, snapped off above the hand, with buttress roots, slanting tapping cuts, a
  latex cup, claw furrows and a liana; mud with the beast's back-to-front tracks; the tapper's straw hat and
  machete; ribbed leaves and a bromeliad.

Folklore creature (no SRD statistics).

FDM: surfaces grow by 0.2 mm, lock tips, claws and teeth are blunter, and the tapping
cuts are fewer and wider apart.

Conventions: millimetres, Z up, it faces -Y, x > 0 is its left side.
"""
import math

import numpy as np

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Cone, Displace, Ellipsoid, Field, Func, Local, Noise3, OpList, Sphere, rot_matrix, smax
from detailed.barlgura import _coat, _horn, _tip, lock
from detailed.canine import _n
from detailed.folk import Torus
from detailed.loft import Loft, cord, muscle, no_specks
from detailed.undead import Tube, ik, spline

META = {"name": "Mapinguari", "diam": 50.0, "size": "L", "height": 37.0, "color": (128, 92, 62)}
TAGS = {"category": "monster", "race": "mapinguari", "creature_type": "monstrosity", "role": "brute",
        "weapons": ["claws", "bite"], "gear": ["straw hat", "machete", "latex cup"], "armor": "none",
        "features": ["one eye", "belly mouth", "shaggy hair", "huge claws", "backward feet", "long tongue", "tail",
                     "rubber tree"],
        "pose": "reared up, one hand hooked round a tree, the other raised to strike"}
HEAD_TOP = None
GROW = 0.2  # the FDM field grows by this much (mm)
UP = np.array([0, 0, 1.0])
BX = -3.0  # the beast stands a little to its right of the centre, the tree on its left
MOUTH_Z, MOUTH_W, MOUTH_H = 16.6, 4.7, 6.2  # belly mouth: height of its centre, half width, half height
TREE, TREE_R, TREE_H = (14.6, 3.4), 3.1, 38.0


def _perp(n, d):
    n = np.asarray(n, float)
    return _n(n - d * float(n @ d))


def _claw_hand(f, wr, d, n, s=1.0, curl=(0.15, 0.45), hook=1.5, spread=0.3, claw=7.0):
    """Sloth's hand: a long palm and three thick fingers, each ending in a long hooked claw. d: finger
    direction, n: palm side, hook: how far (radians) the claw turns toward the palm."""
    d = _n(d)
    n = _perp(n, d)
    w = np.cross(d, n)
    M = np.stack([w, n, d], 1)
    f.add(Ellipsoid(wr + d * 1.7 * s, (2.5 * s, 1.35 * s, 2.6 * s), M), 0.8)
    for i in (-1, 0, 1):
        f.add(Ellipsoid(wr + (d * 2.6 + w * 1.55 * i + n * 0.75) * s, (0.8 * s, 0.6 * s, 1.0 * s), M), 0.25)  # pads
        e = _n(d + w * spread * i)
        nn = _perp(n, e)
        p = wr + (d * (3.3 - 0.3 * abs(i)) + w * 1.65 * i) * s
        a, pts = 0.0, [p]
        for c, ln in zip(curl, (1.7, 1.5)):
            a += c
            p = p + (e * math.cos(a) + nn * math.sin(a)) * ln * s
            pts.append(p)
        for k in range(2):
            f.add(Cone(pts[k], pts[k + 1], (1.05 - 0.08 * k) * s, (0.97 - 0.05 * k) * s), 0.2)
            f.add(Sphere(pts[k] - nn * 0.22 * s, (1.12 - 0.06 * k) * s), 0.2)  # knuckle
        q, L = pts[2], claw * s * (1.0 if i == 0 else 0.9)
        cl = [q - (e * math.cos(a) + nn * math.sin(a)) * 0.5 * s]
        for k in range(6):
            b = a - 0.25 + hook * k / 5
            q = q + (e * math.cos(b) + nn * math.sin(b)) * L / 6
            cl.append(q)
        _horn(f, cl, 0.86 * s, 0.3, 0.05, 1.7)
        f.add(Torus(pts[2] + (e * math.cos(a) + nn * math.sin(a)) * 0.25 * s, e * math.cos(a) + nn * math.sin(a), 0.72 * s, 0.33), 0.12)  # cuticle


def _tree(H, nz):
    """The rubber tree: buttress roots, smooth ringed bark, the tapped panel, a splintered top."""
    cx, cy = TREE
    fins = [math.radians(a) for a in (-75, -12, 48, 112, 176)]

    def fn(X, Y, Z):
        X, Y, Z = np.broadcast_arrays(X, Y, Z)
        z = Z - H
        x, y = X - cx - 0.03 * z, Y - cy
        r, th = np.sqrt(x * x + y * y), np.arctan2(y, x)
        fl = np.zeros_like(r)
        for i, a in enumerate(fins):
            da = np.angle(np.exp(1j * (th - a - 0.07 * (r - 3) * (-1) ** i)))
            across = np.abs(r * np.sin(da))  # a plank of root: width falls off with distance from its plane
            fl = np.maximum(fl, np.where(np.cos(da) > 0, np.exp(-(across / 1.0) ** 2), 0))
        flare = fl * (5.2 * np.exp(-np.clip(z, 0, None) / 3.6))
        bark = 0.05 * np.clip(np.sin(2.3 * z + 1.3 * nz(X * 0.4, Y * 0.4, Z * 0.4)), 0.3, 1) + 0.2 * nz(X * 1.0, Y * 1.0, Z * 0.22) + 0.1 * nz(X * 2.1, Y * 2.1, Z * 0.7)
        side = (r - (TREE_R - 0.014 * z + flare + bark)) * (0.8 - 0.25 * (fl > 0.05) * (z < 9))
        jag = config.fdm_pick(1.8, 0.8) * nz(x * 0.8, y * 0.8, z * 0.05) + config.fdm_pick(0.7, 0) * nz(x * 1.8, y * 1.8, z * 0.05)
        return np.maximum(side, (z - (TREE_H + jag - 0.7 * x)) * 0.5)
    return Func(fn, (cx - 9, cy - 9, H - 1), (cx + 10.5, cy + 9, H + TREE_H + 5))


def _trunk_pt(H, ang, z, out=0.0):
    a = math.radians(ang)
    r = TREE_R - 0.014 * z + out
    return np.array([TREE[0] + 0.03 * z + r * math.cos(a), TREE[1] + r * math.sin(a), H + z])


def _leaf(f, p, yaw, L, w, H, rise=0.5, roll=0.0):
    """A big fallen leaf, curling up at its tip, with a midrib and side veins."""
    yaw = math.radians(yaw)
    d, s = np.array([math.cos(yaw), math.sin(yaw), 0]), np.array([-math.sin(yaw), math.cos(yaw), 0])
    p = np.asarray(p, float)
    t = config.fdm_pick(0.36, 0.5)

    def top(u):
        return 0.35 + rise * 2.2 * (2 * u - 0.75) ** 2

    def fn(X, Y, Z):
        q = [X - p[0], Y - p[1], Z - p[2]]
        a = (q[0] * d[0] + q[1] * d[1]) / L + 0.5
        b = q[0] * s[0] + q[1] * s[1]
        c = np.clip(a, 0, 1)
        hw = w * np.maximum(np.sin(math.pi * c ** 0.8), 0) ** 0.75
        z0 = top(c) + 0.16 * (b / w) ** 2 * w + roll * b
        rib = 0.26 * np.exp(-(b / 0.32) ** 2) + 0.13 * np.clip(np.cos((a * L - 0.7 * np.abs(b)) * 2 * math.pi / 1.5), 0, 1)
        d1 = np.maximum(q[2] - z0 - t - rib, z0 - t - q[2])
        return smax(smax(d1 * 0.75, (np.abs(b) - hw - 0.12) * 0.6, 0.3), np.maximum(-a, a - 1) * L, 0.3)
    m = max(L, 2 * w) / 2 + 0.6
    f.add(Func(fn, p - (m, m, 0.8), p + (m, m, 3.6 + abs(roll) * w)), 0.08)
    f.add(cord([p - d * (L / 2 + 1.4) + UP * 0.35, p - d * L / 2 + UP * (top(0) + 0.1), p - d * L * 0.3 + UP * (top(0.2) + 0.1)], [0.42, 0.4, 0.36]), 0.08)


def _base_props(f, H, nz, rng):
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    # ---- the rubber tree
    f.add(_tree(H, nz), 0.15)
    gw = config.fdm_pick(0.34, 0.5)
    for i in range(config.fdm_pick(6, 4)):  # tapping cuts: half spirals sloping down to a channel, cut one under another
        z = 11.4 + config.fdm_pick(1.55, 2.4) * i
        f.sub(Tube([_trunk_pt(H, a, z + (a + 150) * 0.026, 0.12) for a in np.linspace(-150, -52, 14)], [gw] * 14), 0.08)
    f.sub(Tube([_trunk_pt(H, -152, z, 0.1) for z in np.linspace(10.2, 19.6, 8)], [gw] * 8), 0.08)
    sp = _trunk_pt(H, -152, 9.6, 0.2)  # spout and cup
    o = _n([math.cos(math.radians(-152)), math.sin(math.radians(-152)), 0])
    f.add(Cone(sp - o * 0.4, sp + o * 1.1 - UP * 0.3, 0.45, 0.4), 0.08)
    c = sp + o * 1.25 - UP * 2.6
    f.add(Cone(c, c + UP * 1.3, 0.85, 1.25), 0.1)
    f.add(Torus(c + UP * 1.75, UP, 1.15, config.fdm_pick(0.36, 0.5)), 0.08)
    f.add(Sphere(c - o * 1.0 + UP * 0.6, 0.8), 0.3)
    f.add(cord([c + o * 1.2 + UP * 1.7, c + o * 1.42 + UP * 0.8, c + o * 1.2 - UP * 0.4], [0.4, 0.4, 0.45]), 0.15)  # latex running over
    for i in range(3):  # claw furrows raked down the trunk
        f.sub(Tube([_trunk_pt(H, -78 + 17 * i + 0.5 * t, 26.0 - t, 0.15) for t in np.linspace(0, 7.5 - i, 9)],
                   np.interp(np.linspace(0, 1, 9), [0, 0.2, 1], [0.3, config.fdm_pick(0.5, 0.6), 0.2])), 0.1)
    # liana wound up the trunk, its end hanging
    lp = [_trunk_pt(H, 20 + 330 * t, 1.5 + 34 * t, 0.45 + 2.2 * max(0, 0.12 - t) / 0.12) for t in np.linspace(0, 1, 22)]
    f.add(cord(lp, [config.fdm_pick(0.6, 0.65)] * 22), 0.12)
    for k in (4, 8, 12, 16, 19):  # leaves on it
        p = lp[k]
        o = _n([p[0] - TREE[0] - 0.03 * (p[2] - H), p[1] - TREE[1], 0])
        sd = _n(np.cross(UP, o) * (-1) ** k + o * 0.7 - UP * 0.6)
        M = np.stack([_n(np.cross(sd, o)), _perp(o, sd), sd], 1)
        f.add(Ellipsoid(p + sd * 1.3, (0.95, 0.42, 1.5), M), 0.12)
    # ---- mud with the tracks: they point the way it came from
    f.add(Displace(Ellipsoid(P(-3.6, 12.6, -0.2), (16.0, 8.2, 1.15)), lambda X, Y, Z: 0.14 * nz(X * 0.7, Y * 0.7, Z * 0.7), 0.2), 0.3)
    for x, y, yaw in ((-14.4, 13.0, 14), (6.2, 17.4, -12)):
        a = math.radians(yaw)
        d, s = np.array([-math.sin(a), math.cos(a), 0]), np.array([math.cos(a), math.sin(a), 0])
        c = P(x, y, 1.0)
        f.add(Ellipsoid(c - UP * 0.5, (3.0, 3.5, 0.95), np.stack([s, d, UP], 1)), 0.5)  # squeezed-up rim
        f.sub(Ellipsoid(c + UP * 0.25 - d * 0.5, (1.8, 2.5, 0.85), np.stack([s, d, UP], 1)), 0.2)
        for i in (-1, 0, 1):
            q = c + d * 2.1 + s * 1.25 * i + UP * 0.1
            f.sub(Cone(q, q + d * 1.7 + s * 0.35 * i, 0.62, 0.35), 0.12)
    # ---- the tapper's straw hat, crown stove in
    S = Local(P(6.6, -17.2, 0.9), rot_matrix(-9, 7, 25))
    weave = lambda X, Y, Z: config.fdm_pick(0.09, 0.05) * np.sin(np.sqrt((X - S.c[0]) ** 2 + (Y - S.c[1]) ** 2) * 6.5)  # noqa: E731
    f.add(Displace(S.ell((0, 0, 0), (4.6, 4.3, 0.62)), weave, 0.12), 0.1)
    f.add(Displace(S.ell((0, 0, 0.7), (2.35, 2.2, 2.3)), lambda X, Y, Z: config.fdm_pick(0.08, 0.05) * np.sin(Z * 7), 0.1), 0.25)
    f.add(Tube([S.p((2.36 * math.cos(a), 2.22 * math.sin(a), 0.85)) for a in np.linspace(0, 2 * math.pi, 33)], [0.36] * 33), 0.06)
    f.sub(S.ell((0.5, -0.3, 3.3), (1.8, 1.0, 1.25), rot_matrix(0, 0, 30)), 0.25)
    # ---- machete
    M = rot_matrix(0, 0, 28)
    C = Local(P(-6.4, -16.6, 0.62), M)
    bl = config.fdm_pick(0.42, 0.52)

    def blade(X, Y, Z):
        q = np.stack(np.broadcast_arrays(X - C.c[0], Y - C.c[1], Z - C.c[2]), -1) @ M
        u, v, w = q[..., 0], q[..., 1], q[..., 2]
        v = v - 0.022 * (u + 4.4) ** 2  # the blade sweeps up to its point
        hw = 0.75 + 0.1 * (u + 4)
        tip = 0.75 * (u - 4.4) + 0.66 * (v - 0.2)
        return smax(smax(np.abs(v) - hw, np.abs(w) - bl * np.clip(1.0 - 0.3 * (np.abs(v) - 0.2), 0.75, 1.0), 0.25), smax(tip, -4.4 - u, 0.1), 0.25)
    f.add(Func(blade, C.c - 6.5, C.c + 6.5), 0.06)
    f.add(C.cone((-4.2, 0, 0), (-7.2, -0.35, 0.1), 0.62, 0.8), 0.08)
    for u in (-5.0, -6.2):  # rivets
        f.add(C.sphere((u, -0.15, 0.5), 0.4), 0.03)
    # ---- leaves and a bromeliad
    for x, y, yaw, L, w, ri in ((13.4, -14.4, 60, 7.4, 1.9, 0.45), (-15.8, -12.0, 118, 7.6, 2.0, 0.5), (19.2, -7.2, 100, 6.2, 1.7, 0.45),
                                (-20.4, 1.0, 80, 6.6, 1.8, 0.45), (-9.4, 19.6, 160, 6.0, 1.6, 0.45)):
        _leaf(f, P(x, y, 0.1), yaw, L, w, H, ri, rng.uniform(-0.12, 0.12))
    for ring, (m, L, up) in enumerate(((7, 5.4, 0.9), (5, 4.4, 2.2))):  # a bromeliad: rosettes of arching strap leaves
        for i in range(m):
            a = 2 * math.pi * (i + 0.5 * ring) / m
            d = np.array([math.cos(a), math.sin(a), 0])
            c0 = P(17.6, 12.2, 0.4 + 0.5 * ring)
            f.add(lock(c0 + d * 0.3, d + UP * up, L, 0.95, np.cross(UP, d), d * 0.8 - UP * 0.55, t=0.4, wob=0.0), 0.12)
    for x, y, q in ((-19.6, -5.6, 1.1), (1.8, -14.2, 0.9), (-12.8, -16.8, 0.8), (20.6, -1.6, 0.9), (-3.4, 21.6, 0.9)):
        f.add(Displace(Ellipsoid(P(x, y, 0.2), (q * 1.25, q, q * 0.85), rot_matrix(9, 12, 57 * x)), lambda X, Y, Z: 0.2 * nz(X, Y, Z), 0.3), 0.2)


def _belly_mouth(f, snap, H, belly):
    """The maw: gullet, lips, fangs and tongue, set on the surface of the belly."""
    o = np.array([BX, belly[1], H + MOUTH_Z])

    def rim(a, k=1.0):
        """Point and outward direction on the belly at angle a round the mouth (0 = its left corner), at k rim radii."""
        c, s = math.cos(a), math.sin(a)
        w = MOUTH_W * k * np.sign(c) * abs(c) ** 1.15
        q = np.array([BX + w, belly[1] - 1.0, H + MOUTH_Z + MOUTH_H * k * s])
        p = snap.surface_point(q, (0, -1.0, 0), t_max=12.0)
        g = np.array([snap.sample([p + v * 0.4])[0] - snap.sample([p - v * 0.4])[0] for v in np.eye(3)])
        return p, _n(g)
    front = rim(0, 0.0)[0]
    # creases of bare skin, spreading from the lips
    for i in range(22):
        a = 2 * math.pi * (i + 0.5) / 22
        pts = [rim(a, k)[0] for k in (1.1, 1.26, 1.4)]
        f.add(Tube(spline(pts, 4), np.linspace(0.62, 0.3, 9)), 0.4)
    n = 40
    A = np.linspace(0, 2 * math.pi, n + 1)
    f.add(Tube([rim(a, 1.04)[0] + rim(a)[1] * 0.1 for a in A], [1.0 + 0.1 * math.sin(7 * a) for a in A[:-1]] + [1.0]), 0.4)  # lips
    f.sub(Ellipsoid(front + [0, 0.9, 0], (MOUTH_W * 0.97, 7.6, MOUTH_H * 0.94)), 0.35)
    # gullet: rings of muscle narrowing into the dark, and the gums
    for j, (k, y) in enumerate(((0.86, 4.0), (0.75, 5.4), (0.63, 6.4))):
        f.add(Tube([np.array([BX + MOUTH_W * k * math.cos(a), front[1] + y, H + MOUTH_Z + MOUTH_H * k * math.sin(a)]) for a in A], [0.55] * (n + 1)), 0.3)
    f.add(Tube([rim(a, 0.93)[0] + [0, 1.25, 0] for a in A], [0.7] * (n + 1)), 0.35)
    for row, (k, dy, L, r, m) in enumerate(((0.97, 0.4, 2.1, 0.66, 20), (0.84, 2.2, 1.35, 0.5, 16))):
        for i in range(m):
            a = 2 * math.pi * (i + 0.5) / m
            if abs(math.sin(a) + 1) < (0.09 if row == 0 else 0.2):  # room for the tongue
                continue
            p, nr = rim(a, k)
            p = p + [0, dy, 0]
            inn = _n(np.array([-math.cos(a) * 1.0, 0, -math.sin(a) * 0.75]))
            ln = L * (1.0 + 0.22 * math.cos(2 * a) + 0.18 * (-1) ** i)
            q = p + inn * ln * 0.55 + nr * 0.55
            _horn(f, [p - inn * 0.3, q, p + inn * ln + nr * (0.45 if row == 0 else 0.1)], r, 0.3, 0.12, 1.5)
    # tongue, out over the lower lip and down
    lo, nl = rim(-math.pi / 2, 1.0)
    pts = [np.array([BX + 0.1, front[1] + 8.4, H + MOUTH_Z - 2.2]), np.array([BX - 0.1, front[1] + 4.0, H + MOUTH_Z - 3.4]), lo + [0, -0.3, 1.3], lo + [0.35, -2.1, -0.6],
           lo + [0.7, -2.2, -3.0], lo + [0.2, -2.6, -5.2], lo + [-0.8, -3.6, -6.4]]
    c = spline(pts, 6)
    u = np.linspace(0, 1, len(c))
    hw = np.interp(u, [0, 0.3, 0.6, 0.85, 1], [1.5, 1.6, 1.45, 1.05, 0.5])
    f.add(Loft([(*p, w, max(0.62, 0.44 * w), max(0.62, 0.44 * w)) for p, w in zip(c, hw)], (0, -1.0, 0.45), n=40), 0.12)
    f.sub(Tube([p + _n([0, -0.9, 0.5]) * 0.72 for p in c[13:-6]], [config.fdm_pick(0.2, 0.28)] * len(c[13:-6])), 0.12)
    return front


def _head(f, hc, Mh, rng):
    global HEAD_TOP
    K = Local(hc, Mh, 1.22)
    rf = config.fdm_pick
    h = OpList()
    h.add(K.ell((0, 0.4, 0.7), (3.4, 3.6, 3.1)))
    for sx in (-1, 1):
        h.add(K.ell((sx * 1.95, -1.2, -1.0), (1.1, 1.7, 1.35)), 0.8)  # cheeks
    h.add(K.ell((0, -3.0, -1.1), (1.85, 2.3, 1.25), rot_matrix(8, 0, 0)), 0.7)  # muzzle
    jaw = rot_matrix(20, 0, 0)
    h.add(K.ell((0, -2.4, -3.15), (1.7, 2.5, 0.85), jaw), 0.4)
    h.sub(K.ell((0, -3.9, -2.3), (1.5, 2.8, 0.85), rot_matrix(12, 0, 0)), 0.15)
    h.add(K.ell((0, -3.0, -2.75), (0.8, 1.6, 0.35), jaw), 0.12)
    f.apply_ops(h.ops)
    tube = lambda pts, r, k: f.add(Tube(spline([K.p(p) for p in pts], 6), [r] * (6 * (len(pts) - 1) + 1)), k)  # noqa: E731
    tube([(-1.65, -2.7, -1.85), (-1.25, -4.5, -1.8), (0, -5.15, -1.7), (1.25, -4.5, -1.8), (1.65, -2.7, -1.85)], 0.42, 0.2)
    tube([(-1.6, -2.4, -2.8), (-1.25, -4.1, -3.3), (0, -4.75, -3.5), (1.25, -4.1, -3.3), (1.6, -2.4, -2.8)], 0.42, 0.2)
    # the eye: ball, heavy lids, iris ring and pupil
    e = np.array([0, -2.55, 1.35])
    f.sub(K.sphere(e + [0, -0.5, 0], 1.75), 0.35)
    f.add(K.sphere(e, 1.62), 0.04)
    ax = _n(np.array([0, -1.0, 0.06]))
    f.add(Torus(K.p(e + ax * 1.42), Mh @ ax, 0.82 * 1.22, rf(0.2, 0.26)), 0.06)
    f.sub(Ellipsoid(K.p(e + ax * 1.72), (0.36, 0.5, 0.72), Mh), 0.05)
    for sg, r, y in ((1, 0.62, -0.95), (-1, 0.5, -0.85)):  # lids arch over and under the ball
        f.add(Tube(spline([K.p(e + q) for q in ((-1.85, -0.1, 0.05 * sg), (-1.15, y, 1.02 * sg), (0, y - 0.35, 1.32 * sg), (1.15, y, 1.02 * sg), (1.85, -0.1, 0.05 * sg))], 6), [r] * 25), 0.18)
    f.add(Tube(spline([K.p(q) for q in ((-2.9, -1.3, 2.7), (-1.6, -2.8, 3.2), (0, -3.6, 2.75), (1.6, -2.8, 3.2), (2.9, -1.3, 2.7))], 6), [0.72] * 25), 0.6)  # one brow
    for i in range(3):  # frown over the snout
        tube([(-1.3, -2.9 - 0.45 * i, -0.45 - 0.12 * i), (0, -3.65 - 0.5 * i, -0.28 - 0.12 * i), (1.3, -2.9 - 0.45 * i, -0.45 - 0.12 * i)], 0.3, 0.14)
    f.add(K.ell((0, -5.0, -0.7), (1.05, 0.65, 0.62)), 0.2)  # nose
    for sx in (-1, 1):
        f.sub(K.ell((sx * 0.5, -5.6, -0.75), (0.3, 0.5, 0.26), rot_matrix(0, sx * 25, 0)), 0.08)
        ea = K.p((sx * 3.3, 0.9, 2.1))  # small round ears
        R = Mh @ rot_matrix(0, sx * 25, sx * 20)
        f.add(Ellipsoid(ea, (1.5, 0.85, 1.6), R), 0.2)
        f.sub(Ellipsoid(ea + R @ np.array([sx * 0.15, -0.85, 0.1]), (0.85, 0.55, 0.95), R), 0.12)
        _horn(f, [K.p((sx * 1.05, -4.5, -1.7)), K.p((sx * 1.15, -4.85, -2.7)), K.p((sx * 1.1, -4.7, -3.7))], 0.6, 0.3, 0.06)
        _horn(f, [K.p((sx * 0.4, -4.55, -3.45)), K.p((sx * 0.42, -4.75, -2.9)), K.p((sx * 0.42, -4.7, -2.45))], 0.42, 0.3, 0.06)
        for i in range(3):  # folds from the corner of the mouth up the cheek
            tube([(sx * (1.55 + 0.35 * i), -3.1 + 0.45 * i, -2.1 + 0.1 * i), (sx * (2.05 + 0.33 * i), -2.6 + 0.5 * i, -1.1 + 0.1 * i), (sx * (1.9 + 0.4 * i), -2.75 + 0.55 * i, -0.2)], 0.28, 0.16)
        for y in (-3.5, -2.8):
            f.add(K.cone((sx * 1.4, y, -1.85), (sx * 1.35, y, -2.5), 0.36, _tip(0.3)), 0.04)
    # hair: crest swept back from the brow, ruff on the cheeks, beard
    for i in range(6):
        for j in range(-3, 4):
            x = j * 0.85 + 0.4 * (i % 2) + rng.uniform(-0.12, 0.12)
            y = -2.4 + 1.05 * i + 0.2 * abs(j)
            z = 0.7 + 3.1 * math.sqrt(max(0.04, 1 - (x / 3.5) ** 2 - ((y - 0.4) / 3.7) ** 2))
            nr = _n([x / 3.4 ** 2, (y - 0.4) / 3.6 ** 2, (z - 0.7) / 3.1 ** 2])
            tg = _perp([x * 0.25, 1.0, -0.2], nr)
            f.add(lock(K.p((x, y, z)) - Mh @ nr * 0.3, Mh @ (tg + nr * 0.45), rng.uniform(3.6, 4.8), 0.85, Mh @ np.cross(nr, tg), Mh @ (tg - UP * 0.5), t=0.42, wob=rng.uniform(-0.1, 0.1)), 0.1)
    for sx in (-1, 1):
        for i in range(7):
            q = (sx * (3.25 - 0.12 * i), 0.6 - 0.55 * i, 0.6 - 0.62 * i)
            for b in (0, 1):
                f.add(lock(K.p(np.array(q) + [sx * -0.1 * b, 0.9 * b, -0.5 * b]), Mh @ np.array([sx * 0.8, 0.35, -0.6]), rng.uniform(3.4, 4.6), 0.85, Mh @ np.array([0.2, 1.0, 0]), Mh @ np.array([sx * 0.12, 0.25, -1.0]), t=0.42), 0.12)
    for j in range(-2, 3):
        f.add(lock(K.p((j * 0.62, -3.4 + 0.25 * abs(j), -3.7)), Mh @ np.array([j * 0.15, -0.3, -1.0]), 4.2 - 0.5 * abs(j), 0.75, Mh @ np.array([1.0, 0, 0]), Mh @ np.array([0, 0.35, -1.0]), t=0.42), 0.12)
    HEAD_TOP = float(K.p((0, 0.4, 3.8))[2])


def build(seed=1540):
    global HEAD_TOP
    D = META["diam"]
    R_b, H, R_top = base_dims(D)
    f = Field((-R_b - 0.4, -R_b - 0.4, H - 0.7), (R_b + 0.4, R_b + 0.4, H + 50.0), config.vox(0.185))
    P = lambda x, y, z: np.array([x, y, H + z], float)  # noqa: E731
    rng = np.random.default_rng(seed)
    nz = Noise3(1.0, seed)

    # ---- trunk: heavy hips, hanging paunch, sloping shoulders
    pelvis, belly, chest = P(BX, 4.6, 12.2), P(BX, 1.4, 16.8), P(BX, 0.6, 25.6)
    ops = OpList()
    ops.add(Ellipsoid(pelvis, (7.6, 6.2, 6.4)))
    ops.add(Ellipsoid(belly, (8.4, 7.6, 7.8)), 1.6)
    ops.add(Ellipsoid(chest, (7.0, 5.6, 6.0), rot_matrix(10, 0, 0)), 2.2)
    ops.add(Ellipsoid(chest + [0, 1.8, 3.4], (6.0, 4.2, 3.4)), 1.6)  # hump
    for sx in (-1, 1):
        ops.add(Ellipsoid(chest + [sx * 3.0, -4.2, 1.6], (3.2, 1.8, 2.3), rot_matrix(0, sx * 16, 0)), 0.6)
    tail = spline([pelvis + [0, 3.6, -2.6], P(BX + 0.3, 12.6, 5.0), P(BX + 1.0, 16.6, 2.2), P(BX + 2.2, 20.0, 1.5)], 6)
    ops.add(Tube(tail, np.linspace(3.5, 1.3, len(tail)), exact=True), 1.2)
    legs = {}
    for sx in (-1, 1):
        hip = pelvis + [sx * 4.2, -0.6, -1.2]
        kn, an = P(BX + sx * 8.6, -1.6, 8.6), P(BX + sx * 7.9, 1.6, 2.6)
        legs[sx] = (hip, kn, an)
        ops.add(muscle(hip - _n(kn - hip) * 1.8, kn + _n(kn - hip) * 0.8, 4.0, 3.9), 1.2)
        ops.add(Sphere(kn, 2.7), 0.8)
        ops.add(Cone(kn, an, 2.6, 2.1), 0.6)

    # ---- arms: left hooked round the trunk, right raised
    arms = {}
    wL, wR = P(9.4, -2.2, 27.4), P(-15.4, -4.8, 32.8)
    for sx, sh, wr, pole in ((1, chest + [7.0, -0.2, 2.6], wL, (0.35, -0.7, -1.0)), (-1, chest + [-7.0, -0.2, 2.8], wR, (-0.8, 0.5, -0.9))):
        el = ik(sh, wr, 8.6, 9.4, pole)
        arms[sx] = (sh, el, wr)
        u, v = _n(el - sh), _n(wr - el)
        ops.add(Sphere(sh, 3.5), 1.4)
        ops.add(muscle(sh - u * 2.2, el + u * 0.8, 3.2, 3.2), 0.8)
        ops.add(Cone(sh, el, 2.7, 2.2), 0.6)
        ops.add(Sphere(el, 2.3), 0.5)
        ops.add(muscle(el - v * 0.8, el + v * 7.6, 2.8, 2.8), 0.6)
        ops.add(Cone(el, wr, 2.3, 1.85), 0.5)
    hc = P(BX - 0.5, -6.2, 32.4)
    ops.add(Cone(chest + [0, 0.6, 3.0], hc + [0, 2.0, -0.4], 4.6, 3.6), 1.4)
    f.apply_ops(ops.ops)
    snap = Field(f.lo, f.lo + f.h * (f.n - 1), f.h)
    snap.d = f.d.copy()

    # ---- coat
    mz = H + MOUTH_Z

    def bare(p):  # skin round the maw, and above it as far as a lock would hang down over it
        return p[1] < belly[1] - 2 and ((p[0] - BX) / (MOUTH_W * 1.42)) ** 2 + ((p[2] - mz - 3.0) / (MOUTH_H + 4.6)) ** 2 < 1

    def trunk_skip(a, b):
        a, b = np.asarray(a, float), np.asarray(b, float)

        def fn(t, d):
            p = snap.surface_point(a + (b - a) * t, d, t_max=10.0)
            return p is None or bare(p)
        return fn
    a, b = chest + [0, 0.8, 4.6], belly + [0, 0.6, 1.0]
    _coat(f, snap, rng, a, b, 7, 26, (0, 0.12, -1), 5.8, 1.0, 10.0, trunk_skip(a, b), droop=0.6)
    a, b = belly + [0, 0.6, 0.4], pelvis + [0, 0.2, -3.0]
    _coat(f, snap, rng, a, b, 6, 26, (0, 0.12, -1), 5.4, 1.0, 10.0, trunk_skip(a, b), droop=0.6)
    for sx in (-1, 1):
        sh, el, wr = arms[sx]
        u, v = _n(el - sh), _n(wr - el)
        inn = np.array([-sx, 0, 0.0])
        for i in range(75):  # cap of the shoulder
            d = _n(np.array([0.35 * sx, 0.35 * (i % 2), 0.7]) + rng.normal(0, 0.5, 3))
            p = snap.surface_point(sh, d, t_max=7.0)
            if p is not None:
                tg = _perp(u - UP * 0.4 + 1e-3, d)
                f.add(lock(p - d * 0.3, tg + d * 0.3, rng.uniform(4.2, 5.6), 0.95, np.cross(d, tg), _n(tg - UP * 0.5 - d * 0.2), t=0.42), 0.08)
        _coat(f, snap, rng, sh, el, 4, 13, u * 0.6 - UP * 0.5, 5.0, 0.95, 5.0, lambda t, d: d @ inn > 0.7, droop=0.7)
        hang = v if sx > 0 else -v * 0.35 - UP * 0.65
        _coat(f, snap, rng, el - v * 1.0, wr - v * 0.6, 5, 13, hang, 4.8, 0.95, 4.4, droop=0.9)
        hip, kn, an = legs[sx]
        _coat(f, snap, rng, hip + _n(kn - hip) * 1.0, kn, 4, 14, _n(kn - hip) * 0.3 - UP * 0.8, 4.6, 0.95, 5.2, lambda t, d: d @ inn > 0.75)
        _coat(f, snap, rng, kn + (an - kn) * 0.05, an - (an - kn) * 0.3, 3, 13, an - kn, 3.2, 0.9, 4.2, lambda t, d: t > 0.4 and d[1] < -0.2)  # the heel stays bare
    _coat(f, snap, rng, tail[2], tail[-2], 6, 12, tail[-1] - tail[4], 4.2, 0.9, 5.0, lambda t, d: d[2] < -0.45, droop=0.35)
    _coat(f, snap, rng, hc + [0, 2.6, 0.4], chest + [0, 1.6, 5.0], 4, 18, (0, 1.0, -0.4), 5.6, 1.0, 7.5, lambda t, d: d[2] < -0.5, droop=0.5, lift=0.45)

    # ---- hands and feet
    _claw_hand(f, wL, (1.0, 0.05, 0.1), (0, 1.0, -0.1), 1.0, curl=(0.1, 0.5), hook=1.55, spread=0.3)
    _claw_hand(f, wR, (-0.12, -0.25, 1.0), (0.25, -1.0, -0.1), 1.08, curl=(0.05, 0.3), hook=1.5, spread=0.42)
    for sx in (-1, 1):
        _, kn, an = legs[sx]
        d = _n(np.array([sx * 0.28, 1.0, 0]))  # toes to the rear
        s = np.cross(d, UP)
        M = np.stack([s, d, UP], 1)
        g = np.array([an[0], an[1], H + 1.2])
        f.add(Ellipsoid(g - d * 1.7 + UP * 0.35, (2.25, 2.1, 1.7), M), 0.7)  # heel, to the front
        f.add(Ellipsoid(g + d * 2.4, (2.6, 3.9, 1.25), M), 0.7)
        for i in range(3):  # creases round the heel
            z = 0.5 + 0.55 * i
            f.sub(Tube([g - d * 1.7 + UP * (z - 0.9) + (s * math.cos(t) * 2.35 - d * math.sin(t) * 2.2) for t in np.linspace(0.6, math.pi - 0.6, 9)], [config.fdm_pick(0.16, 0.2)] * 9), 0.15)
        for i in (-1, 0, 1):
            e = _n(d + s * 0.26 * i)
            q = g + d * (5.2 - 0.4 * abs(i)) + s * 1.7 * i
            f.add(Cone(q, q + e * 1.6, 1.05, 0.95), 0.25)
            f.add(Sphere(q + e * 1.0 + UP * 0.25, 1.0), 0.2)
            c = q + e * 2.0
            _horn(f, [c, c + e * 1.6 + UP * 0.35, c + e * 3.0 - UP * 0.15, c + e * 3.9 - UP * 0.75], 0.75, 0.3, 0.05)
    _belly_mouth(f, snap, H, belly)
    _head(f, hc, rot_matrix(6, 0, -8), rng)
    HEAD_TOP -= H

    # ---- hide: fine grain on the bare skin
    X, Y, Z = f.grid()
    band = np.abs(f.d) < 0.4
    Xb, Yb, Zb = (np.broadcast_to(q, f.d.shape)[band] for q in (X, Y, Z))
    f.d[band] += (0.05 * nz(Xb * 1.1, Yb * 1.1, Zb * 1.1)).astype(np.float32)

    _base_props(f, H, nz, rng)
    if config.FDM:
        f.d -= GROW
    Zf = np.broadcast_to(Z, f.d.shape)
    rad = np.broadcast_to(np.sqrt(X ** 2 + Y ** 2), f.d.shape)
    f.d = np.maximum(f.d, (H - 0.6) - Zf).astype(np.float32)
    f.d = np.where(Zf < H + 1.3, np.maximum(f.d, rad - (R_top - 0.3)), f.d).astype(np.float32)
    f.d = np.maximum(f.d, rad - (R_b - 0.05)).astype(np.float32)
    f.fill_voids()
    base, _ = textured_base(D, "earth", seed=seed)
    parts = (base + f.to_manifold()).decompose()
    if len(parts) > 1:
        print("pieces", [(round(p.volume(), 2), [round(c, 1) for c in p.bounding_box()]) for p in parts])
    return no_specks(max(parts, key=lambda q: q.volume()), n=400)


def measure_height(m):
    """Top of the head above the base top; the raised claws and the tree are higher."""
    return HEAD_TOP


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/mapinguari.py",
#  "items": [
#   {"id": "detail:mapinguari", "name": "Mapinguari", "kind": "monster", "size": "L", "base_mm": 50.0, "height_mm": 37.0, "preview": "dnd-minis/previews/detail/mapinguari.jpg", "hp_note": "Folklore", "engraved": "Folklore",
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["monstrosity"],
#     "environment": ["jungle"],
#     "features": ["backward feet", "belly mouth", "huge claws", "long tongue", "one eye", "rubber tree", "shaggy hair", "tail"],
#     "gear": ["latex cup", "machete", "straw hat"],
#     "origin": ["latin american"],
#     "pose": ["reared up, one hand hooked round a tree, the other raised to strike"],
#     "race": ["mapinguari"],
#     "region": ["amazonian"],
#     "role": ["brute"],
#     "weapons": ["bite", "claws"]}}
#  ]}
# ///
