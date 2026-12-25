"""Demilich, Tiny (on a 25 mm base): the skull of a lich so old that the rest of it has gone to dust, risen
howling from its own broken reliquary with cut gems for eyes and teeth.

Skull: about twice the size of the Flameskull's and bare bone, with no fire. Own anatomy at this scale: a broad
cranium with parietal bosses, slanting brow ridges, deep orbits, a nasal bridge over a heart-shaped aperture,
cheekbones and arches, hollow temples and cheeks, and a jaw dropped in a howl. A faceted gem sits in each orbit,
one in a beaded bezel on the forehead with sigils engraved round it, and the canines are gems too.
Jagged cracks run over the cranium, and a shard has broken out of the left side.

Dust: a whirl of grave dust (a funnel with a spiral ridge relief) spins up out of the reliquary under the back of
the skull and holds it aloft, with bands of dust winding round it that carry a vertebra, bone chips and a gem.

Base (flagstone): the stone reliquary, its panels carved, heaped with dust; its lid lies broken in two; round it
grave goods: a goblet on its side, coins, two loose gems, a rib and a long bone.

Sources: Tiny undead, listed as such by World Anvil and Monster Almanac; gems and arcane sigils on the skull
follow the published descriptions. The sculpt is original. No stat block in SRD 5.1 or SRD 5.2, so the base
carries the name only.

Conventions: millimetres, Z up, the skull faces -Y, x > 0 is its left side.
"""
import math

import numpy as np
from manifold3d import Manifold, OpType

from detailkit import config
from detailkit.bases import base_dims, textured_base
from detailkit.sdf import Box, Cone, Ellipsoid, Func, Local, Sphere, field_from_ops, frame, rot_matrix
from detailed.canine import _n
from detailed.parts import bezier_tube_ops, bone_ops

META = {"name": "Demilich", "diam": 25.0, "size": "S", "height": 19.0, "color": (206, 196, 172)}
TAGS = {"category": "monster", "race": "demilich", "creature_type": "undead", "role": "spellcaster",
        "weapons": ["howl", "life drain"], "gear": ["gems", "reliquary", "goblet", "coins", "bones"], "armor": "none",
        "features": ["skull", "gem eyes", "gem teeth", "sigils", "open jaw", "floating", "dust"],
        "pose": "hovering on a whirl of grave dust, howling"}
HEAD_TOP = None
S = 2.1           # skull scale: mm per skull unit


def gem(c, d, r, spin=0.0, n=8, crown=0.5, pavilion=0.9):
    """Faceted cut gem of girdle radius r at c, its table facing d."""
    d = _n(d)
    u, v, _ = frame(d)
    c = np.asarray(c, float)
    pts = []
    for k in range(n):
        a = spin + 2 * math.pi * k / n
        e, e2 = (math.cos(t) * u + math.sin(t) * v for t in (a, a + math.pi / n))
        pts += [c + e * r, c + d * 0.12 * r + e * r, c + d * crown * r + e2 * 0.56 * r]
    pts.append(c - d * pavilion * r)
    return Manifold.hull_points([tuple(map(float, p)) for p in pts])


def _arch(L, z, rad, yc, half, J, r, n=9):
    """Alveolar ridge: an arc of round cones along the tooth line."""
    q = [J((rad * math.sin(a), yc - rad * math.cos(a), z)) for a in np.radians(np.linspace(-half, half, n))]
    return [("add", L.cone(a, b, r), 0.12) for a, b in zip(q[:-1], q[1:])]


def _skull(L, jaw):
    """Skull operations in skull units; returns (ops, J), J mapping closed-jaw points to the open jaw."""
    ops = []
    zr = config.fdm_pick(0.2, 0.27)                                         # radius of the slender arches

    def A(p, k):
        ops.append(("add", p, k))

    def C(p, k):
        ops.append(("sub", p, k))
    I = lambda q: np.asarray(q, float)  # noqa: E731, E741
    hinge = np.array([0.0, 0.0, -1.15])
    Rj = rot_matrix(jaw, 0, 0)
    J = lambda q: hinge + Rj @ (np.asarray(q, float) - hinge)  # noqa: E731
    A(L.ell((0, 0.35, 0.15), (1.82, 2.3, 1.95)), 0.0)                       # cranium
    A(L.ell((0, -1.1, 0.45), (1.58, 1.1, 1.4)), 0.5)                        # frontal bone
    A(L.ell((0, 1.75, -0.65), (1.35, 0.85, 0.95)), 0.5)                     # occiput
    A(L.ell((0, 0.4, -1.15), (1.15, 1.6, 0.55)), 0.4)                       # skull base
    A(L.ell((0, -1.45, -0.3), (1.38, 0.8, 0.95)), 0.35)                     # face, a solid mass the orbits are carved from
    A(L.ell((0, -1.6, -1.3), (0.92, 0.74, 0.68)), 0.35)                     # maxilla
    ops.extend(_arch(L, -1.8, 0.86, -1.5, 75, I, 0.22))
    for sx in (-1, 1):
        A(L.ell((sx * 0.95, 0.75, 0.75), (0.9, 1.1, 0.95)), 0.5)            # parietal boss
        A(L.ell((sx * 0.82, -1.98, 0.2), (0.78, 0.36, 0.26), rot_matrix(0, sx * -17, 0) @ rot_matrix(0, 0, sx * 14)), 0.3)   # brow
        A(L.cone((sx * 1.4, -1.72, 0.2), (sx * 1.36, -1.72, -0.75), 0.26, 0.28), 0.3)         # outer orbital rim
        A(L.ell((sx * 1.12, -1.78, -1.0), (0.52, 0.42, 0.3)), 0.3)          # cheekbone
        A(L.cone((sx * 1.4, -1.5, -0.95), (sx * 1.8, -0.7, -0.88), max(0.24, zr), zr), 0.25)          # zygomatic arch
        A(L.cone((sx * 1.8, -0.7, -0.88), (sx * 1.62, 0.3, -0.8), zr), 0.25)
        A(L.ell((sx * 1.4, 0.6, -1.3), (0.32, 0.45, 0.5)), 0.3)             # mastoid
    A(L.cone((0, -2.0, 0.0), (0, -2.2, -0.42), 0.2, 0.17), 0.3)          # nasal bridge
    for sx in (-1, 1):
        C(L.ell((sx * 0.74, -2.2, -0.36), (0.5, 0.86, 0.47), rot_matrix(0, sx * -14, 0)), 0.08)  # orbit
        C(L.ell((sx * 1.98, -0.9, -0.05), (0.4, 0.72, 0.7)), 0.3)           # hollow temple
        C(L.ell((sx * 1.2, -1.7, -1.55), (0.34, 0.45, 0.26)), 0.16)         # hollow cheek
        C(L.cone((sx * 0.04, -2.45, -0.66), (sx * 0.21, -2.4, -1.14), 0.17, 0.25), 0.05)        # nasal aperture
    # lower jaw: chin, a deep body and a broad ramus
    A(L.ell(J((0, -1.95, -2.62)), (0.62, 0.32, 0.38), Rj), 0.25)
    for sx in (-1, 1):
        for dz, rr in ((0.0, 0.25), (0.3, 0.22)):
            q = [J((sx * a, b, c + dz)) for a, b, c in ((0.0, -1.95, -2.62), (0.62, -1.8, -2.6), (1.1, -1.2, -2.54), (1.44, -0.38, -2.4))]
            for a, b in zip(q[:-1], q[1:]):
                A(L.cone(a, b, rr), 0.18)
        for y0, y1, z1 in ((-0.34, 0.0, -1.15), (-0.62, -0.28, -1.3), (-0.88, -0.58, -1.42)):     # ramus, a fan of three
            A(L.cone(J((sx * 1.42, y0, -2.3)), J((sx * 1.58, y1, z1)), max(0.24, zr), zr), 0.25)
    ops.extend(_arch(L, -2.28, 0.8, -1.3, 72, J, 0.2))
    return ops, J, Rj


def _crack(f, L, pts, r):
    """Jagged crack: cutters laid on the bone between points given as directions from the cranium centre."""
    q = [f.surface_point(L.p((0, 0.2, 0.2)), L.R @ _n(p)) for p in pts]
    for i, (a, b) in enumerate(zip(q[:-1], q[1:])):
        t = 1.0 - 0.45 * i / max(1, len(q) - 2)
        f.sub(Cone(a, b, r * t, r * max(0.5, t - 0.2)), k=0.03)


def build(seed=1120):
    D = META["diam"]
    R, H, R_top = base_dims(D)
    h = config.vox(0.085)
    rng = np.random.default_rng(seed)
    rf, pick = config.r_feature, config.fdm_pick
    sc = np.array([0.0, -0.9, H + 14.2])                                    # cranium centre
    sR = rot_matrix(-12.0, 0.0, 12.0)                                       # chin up, turned a little to its left
    L = Local(sc, sR, S)
    ops, J, Rj = _skull(L, 25.0)
    f = field_from_ops(ops, h, pad=1.2)
    gems = []
    # ---- teeth: square crowns, the canines replaced by gems
    nt = 7
    for up in (True, False):
        rad, yc, z, half = (0.9, -1.5, -2.08, 66) if up else (0.84, -1.3, -2.02, 64)
        for i in range(nt):
            a = math.radians(-half + 2 * half * i / (nt - 1))
            q = np.array([rad * math.sin(a), yc - rad * math.cos(a), z])
            M = sR if up else sR @ Rj
            p = L.p(q if up else J(q))
            dn = M @ np.array([0, 0, -1.0 if up else 1.0])
            if i in (1, nt - 2):
                gems.append(gem(p - dn * 0.1, dn, pick(0.52, 0.7), n=6, crown=pick(2.0, 1.3), pavilion=1.6))
            else:
                T = M @ rot_matrix(0, 0, -math.degrees(a) * -1)
                f.add(Box(p, (pick(0.33, 0.55), pick(0.3, 0.55), 0.62), 0.08, T), k=0.04)
    # ---- gem eyes, seated deep under the brows
    for sx in (-1, 1):
        d = sR @ _n((sx * 0.16, -1.0, 0.0))
        c = L.p((sx * 0.74, -1.5, -0.36))
        gems.append(gem(c, d, 0.86, spin=0.2, crown=0.7, pavilion=1.2))
    # ---- forehead gem in a raised mount, a ring of sigils engraved round it
    o = L.p((0, -0.6, 0.35))
    fd = _n(sR @ np.array([0, -1.0, 0.62]))
    fp = f.surface_point(o, fd)
    u, v, _ = frame(fd)

    def on(px, py):
        """Point on the bone px, py mm across the forehead from the gem."""
        return f.surface_point(o, _n(fp + u * px + v * py - o))
    hor = _n(sR @ np.array([1.0, 0, 0]))                                    # u, v turned to run across and up the brow
    u, v = hor, _n(np.cross(fd, hor))
    rim = [on(1.05 * math.cos(a), 1.25 * math.sin(a)) for a in np.linspace(0, 2 * math.pi, 19)]
    for a, b in zip(rim[:-1], rim[1:]):                                     # beaded bezel
        f.add(Cone(a, b, rf(0.3)), k=0.08)
    gems.append(gem(fp + fd * 0.12, fd, 0.95, crown=0.6, pavilion=1.2))
    er = pick(0.15, 0.26)
    # sigils: strokes cut across the forehead on both sides of the gem and above it
    glyphs = (((0, -0.6), (0, 0.6)), ((0, 0.6), (0.45, 0.1)), ((0, 0.0), (-0.45, -0.45))), \
             (((-0.4, -0.5), (0.0, 0.6)), ((0.0, 0.6), (0.4, -0.5)), ((-0.2, 0.0), (0.2, 0.0))), \
             (((-0.35, 0.55), (0.35, 0.0)), ((0.35, 0.0), (-0.35, -0.55)))
    cuts = []
    for sx in (-1, 1):
        for g, (gx, gy) in zip(glyphs, ((2.6, -0.2), (2.2, 1.75), (0.0, 2.75))):
            if not (gx == 0.0 and sx < 0 or config.FDM and gx == 2.2):
                cuts += [[on(sx * (gx + 1.25 * x), gy + 1.25 * y) for x, y in ab] for ab in g]
    for a, b in cuts:                                                       # cut after every point is on the uncut bone
        f.sub(Cone(a, b, er), k=0.02)
    # ---- cracks and the missing shard
    cr = pick(0.17, 0.28)
    _crack(f, L, [(0.75, -1.2, 1.5), (0.95, -0.7, 1.6), (0.75, -0.3, 1.8), (1.1, 0.1, 1.6), (0.9, 0.6, 1.7), (1.3, 1.0, 1.3)], cr)
    _crack(f, L, [(1.1, 0.1, 1.6), (1.5, 0.0, 1.1), (1.5, 0.35, 0.8)], cr)
    _crack(f, L, [(-0.9, -1.3, 1.2), (-1.25, -0.8, 1.1), (-1.2, -0.2, 1.4), (-1.6, 0.3, 1.0), (-1.4, 1.0, 1.1)], cr)
    _crack(f, L, [(-1.2, -0.2, 1.4), (-0.7, 0.2, 1.8), (-0.75, 0.9, 1.6), (-0.2, 1.5, 1.5)], cr)
    sd = _n(sR @ np.array([1.5, 0.75, 0.75]))
    sp = f.surface_point(L.p((0, 0.3, 0.2)), sd)
    su, sv, _ = frame(sd)
    poly = [(1.5, 0.2), (0.8, 1.25), (-0.5, 1.0), (-1.45, 0.3), (-0.7, -1.1), (0.7, -0.9)]
    shard = Manifold.hull_points([tuple(map(float, sp + sd * z + su * x * w + sv * y * w)) for x, y in poly for z, w in pick(((-0.95, 0.8), (1.5, 1.2)), ((-0.6, 0.55), (1.2, 1.75)))])
    # ---- whirl of grave dust: a funnel with spiral ridges from the reliquary to the back of the skull
    cb = np.array([0.0, 1.9, 0.0])                                          # reliquary centre
    bot, top = np.array([0.0, 1.9, H + 2.2]), L.p((0, 0.75, -1.0))
    zlen = top[2] - bot[2]

    def axis(t):
        return (bot[0] + (top[0] - bot[0]) * t + 0.9 * np.sin(math.pi * t) * np.cos(2.2 * t),
                bot[1] + (top[1] - bot[1]) * t + 0.35 * np.sin(math.pi * t))

    def rad(t):
        return 1.35 + 0.35 * (1 - t) ** 4 + 1.35 * t ** 1.4

    def funnel(X, Y, Z):
        t = np.clip((Z - bot[2]) / zlen, 0, 1)
        ax, ay = axis(t)
        dx, dy = X - ax, Y - ay
        th = np.arctan2(dy, dx)
        rel = np.abs(np.sin(1.5 * th - 7.5 * t + 0.4 * np.sin(5 * t))) ** 1.6
        e = np.maximum(bot[2] - Z, Z - top[2])
        return np.maximum((np.sqrt(dx * dx + dy * dy) - rad(t) - 0.5 * rel + 0.25) * 0.82, e)
    dops = [("add", Func(funnel, (-5, -4, bot[2] - 0.2), (5, 7, top[2] + 0.2)), 0.0)]
    ends = []
    for a0, t0, t1, turn in ((0.3, 0.04, 0.62, 4.6), (2.5, 0.2, 0.8, 4.2), (4.4, 0.1, 0.72, 4.0)):    # bands peeling off
        pts, rs = [], []
        for w in np.linspace(0, 1, 22):
            t = t0 + (t1 - t0) * w
            ax, ay = axis(t)
            r = rad(t) + 0.15 + 1.25 * max(0.0, w - 0.45) ** 1.3 * 1.6
            a = a0 + turn * w
            pts.append(np.array([ax + r * math.cos(a), ay + r * math.sin(a), bot[2] + zlen * t]))
            rs.append(rf(0.62 - 0.26 * abs(2 * w - 0.8)))
        dops += [("add", Cone(p, q, ra, rb), 0.25) for p, q, ra, rb in zip(pts[:-1], pts[1:], rs[:-1], rs[1:])]
        ends.append((pts[-1], _n(pts[-1] - pts[-2])))
    # what the bands carry: a vertebra, a bone chip and a gem
    p, d = ends[0]
    uu, vv, _ = frame(d)
    c = p + d * 0.6
    dops.append(("add", Cone(c - d * 0.35, c + d * 0.35, 0.8), 0.1))
    for w, l in ((uu, 1.5), (-uu, 1.5), (vv, 1.3)):
        dops.append(("add", Cone(c, c + w * l, rf(0.42), rf(0.3)), 0.12))
    p, d = ends[1]
    gems.append(gem(p + d * 0.35, d, 0.85, n=6, crown=1.0, pavilion=1.2))
    p, d = ends[2]
    dops += [("add", Cone(p, p + d * 1.5 + np.array([0, 0, 0.3]), rf(0.4), rf(0.5)), 0.1),
             ("add", Sphere(p + d * 1.7 + np.array([0.2, 0, 0.5]), rf(0.55)), 0.15)]
    dust = field_from_ops(dops, h, pad=0.6)
    # ---- reliquary, carved, heaped with dust
    gops = []
    hx, hy, hz = 4.7, 3.0, 3.4
    pd = pick(0.38, 0.3)                                                    # panel depth, 0.1 mm of it outside
    Rc = rot_matrix(0, 0, 8)
    B = Local(np.array([cb[0], cb[1], H]), Rc)
    gops.append(("add", B.box((0, 0, 0.35), (hx + 0.45, hy + 0.45, 0.45), 0.12), 0.0))        # plinth
    gops.append(("add", B.box((0, 0, hz / 2), (hx, hy, hz / 2), 0.12), 0.04))
    gops.append(("add", B.box((0, 0, hz - pick(0.25, 0.45)), (hx + 0.3, hy + 0.3, pick(0.32, 0.55)), 0.1), 0.04))      # rim moulding
    gops.append(("sub", B.box((0, 0, hz + pick(0.6, 1.0)), (hx - pick(0.8, 1.2), hy - pick(0.8, 1.2), 1.5), 0.15), 0.05))
    for sy in (-1, 1):                                                      # sunk panels, on resin with a lozenge in each
        for x in (-3.05, 0.0, 3.05):
            gops.append(("sub", B.box((x, sy * (hy + 0.1), 1.75), (1.2, pd, 0.78), 0.05), 0.03))
            if not config.FDM:
                gops.append(("add", B.box((x, sy * (hy - 0.12), 1.75), (0.46, 0.3, 0.46), 0.04, rot_matrix(0, 45, 0)), 0.03))
    for sx in (-1, 1):
        gops.append(("sub", B.box((sx * (hx + 0.1), 0, 1.75), (pd, 1.9, 0.78), 0.05), 0.03))
        if not config.FDM:
            gops.append(("add", B.box((sx * (hx - 0.12), 0, 1.75), (0.3, 0.46, 0.46), 0.04, rot_matrix(45, 0, 0)), 0.03))
    if not config.FDM:
        gops.append(("sub", B.box((hx + 0.1, -hy - 0.1, hz + 0.2), (1.1, 0.9, 0.8), 0.1, rot_matrix(20, 25, 40)), 0.05))    # broken corner
    gops.append(("add", B.ell((0, 0, hz - 1.3), (hx - 0.4, hy - 0.4, 1.5)), 0.3))              # dust heap
    for x, y, r in ((-2.6, -0.6, 1.0), (2.5, 0.7, 1.1), (1.9, -1.0, 0.8)):
        gops.append(("add", B.ell((x, y, hz - 0.5), (r * 1.3, r, 0.8)), 0.4))
    # the lid, broken in two: one half leaning on the front of the reliquary, the other flat on the floor
    for c, M, e in (((-4.5, -3.6, H + 1.75), rot_matrix(0, 0, 14) @ rot_matrix(52, 0, 0), (2.7, 2.0, 0.45)),
                    ((7.2, -3.4, H + 0.45), rot_matrix(0, 0, -62), (2.4, 1.9, 0.45))):
        Q = Local(np.array(c), M)
        gops.append(("add", Q.box((0, 0, 0), e, 0.1), 0.0))
        gops.append(("add", Q.box((0, 0, 0.4), (e[0] - 0.55, e[1] - 0.5, 0.2), 0.08), 0.03))   # raised field
        gops.append(("sub", Q.box((e[0] + 0.25, 0.6, 0), (0.6, 0.9, 1.2), 0.05, rot_matrix(0, 0, 30)), 0.03))      # broken edge
        gops.append(("sub", Q.box((e[0] + 0.2, -1.2, 0), (0.5, 0.8, 1.2), 0.05, rot_matrix(0, 0, -25)), 0.03))
        for a in (0, 60, 120):                                              # star cut in the field
            w = np.array([math.cos(math.radians(a)), math.sin(math.radians(a)), 0]) * 0.95
            gops.append(("sub", Q.cone((-0.4 - w[0], -w[1], 0.66), (-0.4 + w[0], w[1], 0.66), pick(0.16, 0.25)), 0.02))
    gops.append(("add", Ellipsoid((-4.6, -3.9, H + 0.5), (1.9, 1.0, 0.9)), 0.3))               # rubble and dust under the leaning half
    # goblet lying on its side
    g = Local(np.array([1.4, -6.6, H + 1.0]), rot_matrix(0, 0, 25))
    gops.append(("add", g.cone((0.3, 0, 0), (1.3, 0, 0.05), pick(0.85, 1.0), pick(0.98, 1.2)), 0.1))
    gops.append(("add", g.cone((-1.5, 0, -0.25), (0.0, 0, 0), rf(0.36)), 0.15))
    gops.append(("add", Ellipsoid(g.p((-1.6, 0, -0.25)), (pick(0.32, 0.5), 0.85, 0.85), g.R), 0.08))
    gops.append(("sub", g.cone((pick(1.6, 2.2), 0, 0.1), (3.4, 0, 0.1), pick(0.72, 0.66)), 0.04))
    gops.append(("sub", g.box((3.0, 0, 0), (1.1, 1.5, 1.5)), 0.02))
    # coins, a spill of dust, bones
    for x, y in ((3.9, -7.2), (4.6, -8.0), (3.4, -8.3), (4.3, -7.5), (-1.6, -8.9), (-2.5, -8.2)):
        z = H + 0.42 + (0.38 if (x, y) == (4.3, -7.5) else 0.0)
        cp = Cone((x, y, z), (x, y, z), 0.8)
        gops.append(("add", Ellipsoid(cp.a, (0.85, 0.85, pick(0.36, 0.5)), rot_matrix(*rng.uniform(-10, 10, 2), 0)), 0.02))
    gops += bone_ops((-9.2, -0.6, H + 0.55), (-7.4, 5.4, H + 0.55), r=0.45, knob=0.8)
    gops += bezier_tube_ops((-4.6, 7.2, H + 0.4), (-1.0, 11.2, H + 0.7), (3.4, 8.0, H + 0.4), rf(0.42), rf(0.34), n=10, k=0.05)
    gops += bezier_tube_ops((6.6, 3.0, H + 0.4), (10.4, 4.0, H + 0.6), (7.6, 7.4, H + 0.4), rf(0.42), rf(0.34), n=10, k=0.05)
    ground = field_from_ops(gops, config.vox(0.08), pad=0.6)
    for fl in (f, dust, ground):
        X, Y, Z = fl.grid()
        fl.d = np.maximum(fl.d, (H - 0.6) - np.broadcast_to(Z, fl.d.shape)).astype(np.float32)
        fl.d = np.maximum(fl.d, np.sqrt(X ** 2 + Y ** 2) - (R_top - 0.25)).astype(np.float32)
    gems += [gem((-1.0, -6.6, H + 0.75), (0.2, -0.3, 1), 0.85, pavilion=1.0), gem((-7.8, -5.0, H + 0.7), (-0.3, -0.4, 1), 0.75, n=6, pavilion=1.0)]
    global HEAD_TOP
    tp = f.surface_point(sc, (0, 0, 1))
    HEAD_TOP = float(tp[2] - H) if tp is not None else None
    base, _ = textured_base(D, "flagstone", seed=seed)
    bone = f.to_manifold() - shard
    return Manifold.batch_boolean([base, ground.to_manifold(), dust.to_manifold(), bone] + gems, OpType.Add)


def measure_height(m):
    """Top of the cranium above the base top."""
    return HEAD_TOP


if __name__ == "__main__":
    import time
    t = time.time()
    m = build()
    print(m.status(), m.num_tri(), len(m.decompose()), m.bounding_box(), HEAD_TOP, time.time() - t)


# /// mesh_viewer
# {"path": "dnd-minis/src/detailed/demilich.py",
#  "items": [
#   {"id": "detail:demilich", "name": "Demilich", "kind": "monster", "size": "S", "base_mm": 25.0, "height_mm": 19.0, "preview": "dnd-minis/previews/detail/demilich.jpg", "hp_note": "No SRD stat block", "engraved": null,
#    "tags": {
#     "armor": ["none"],
#     "creature_type": ["undead"],
#     "environment": ["tomb"],
#     "features": ["dust", "floating", "gem eyes", "gem teeth", "open jaw", "sigils", "skull"],
#     "gear": ["bones", "coins", "gems", "goblet", "reliquary"],
#     "pose": ["hovering on a whirl of grave dust, howling"],
#     "race": ["demilich"],
#     "role": ["spellcaster"],
#     "weapons": ["howl", "life drain"]}}
#  ]}
# ///
