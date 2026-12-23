"""Weapons and held props as SDF nodes.

Item frame: origin = center of the grip, +Z = haft/blade direction (toward the
working end), blade plane = XZ (edges at +-X, flats facing +-Y). Shields use
their own frame: face toward -Y, top toward +Z, center at the origin.

item(kind, ground=None) returns (node, grip_radius). `ground` is the distance
from the grip down to the floor for items that rest on the ground (staves,
spears); the humanoid passes it when the haft is near vertical.
"""
import math

import numpy as np

import quality as QL
import sdf as S
import surface as T


def bolt2d(h=10.0, w=4.0):
    """Lightning-bolt outline (x, y), h tall, base at y=0 (same shape as the baseline emblem)."""
    s = h / 10.0
    pts = [(0.4, 0), (w * 0.55, 4.6), (w * 0.12, 4.9), (w * 0.62, 10), (-w * 0.35, 4.3), (w * 0.05, 4.0),
           (-w * 0.35, 0.8)]
    return [(x, y * s) for x, y in pts]


def _xz(pts, dx=0.0, dz=0.0, sx=1.0, sz=1.0):
    return [(x * sx + dx, y * sz + dz) for x, y in pts]


def haft(z0, z1, r, grip=None, grain=True, r1=None):
    """Wooden haft along Z with grain; grip=(za, zb) adds a spiral leather wrap there."""
    r = QL.fr(r, 0.5)
    r1 = r if r1 is None else QL.fr(r1, 0.5)
    h = S.round_cone((0, 0, z0), (0, 0, z1), r, r1)
    if grain:
        h = S.displace(h, T.wood_grain((0, 0, z0), (0, 0, z1), 0.04), 0.04)
    if grip:
        w = S.round_cone((0, 0, grip[0]), (0, 0, grip[1]), r + 0.06, r + 0.06)
        w = S.displace(w, T.wrap((0, 0, grip[0]), (0, 0, grip[1]), 0.42, 0.1), 0.1)
        h = S.union(h, w)
    return h


def rivet(p, r=0.17):
    return S.sphere(p, QL.fr(r, 0.17))


def blade(L, w0, w1, t, tip, z0=0.0, fuller=True):
    poly = [(-w0 / 2, z0), (w0 / 2, z0), (w1 / 2, z0 + L - tip), (0, z0 + L), (-w1 / 2, z0 + L - tip)]
    t = max(t, QL.min_feature() * 1.15)  # items scale down to 0.9x; keep the flat >= the minimum
    b = S.prism_xz(poly, t, round=min(0.22, t / 2.6))
    if fuller and L > 6:
        g = [S.round_cone((0, s * (t / 2 + 0.13), z0 + 0.4), (0, s * (t / 2 + 0.13), z0 + L * 0.62), 0.22, 0.16)
             for s in (-1, 1)]
        b = S.subtract(b, *g)
    return b


def crossguard(w, z, t=0.55, curl=0.35):
    bar = S.round_cone((-w / 2, 0, z + curl), (0, 0, z), 0.3, 0.32)
    bar = S.union(bar, S.round_cone((0, 0, z), (w / 2, 0, z + curl), 0.32, 0.3))
    block = S.box((0, 0, z + 0.05), (0.45, t / 2 + 0.08, 0.38), round=0.12)
    tips = [S.sphere((s * w / 2, 0, z + curl), 0.36) for s in (-1, 1)]
    return S.union(bar, block, *tips, k=0.12)


def wheel_pommel(z, r=0.72):
    disc = S.cylinder((0, -0.3, z), (0, 0.3, z), r, round=0.15)
    boss = S.union(S.sphere((0, -0.3, z), 0.32), S.sphere((0, 0.3, z), 0.32))
    neck = S.round_cone((0, 0, z + 0.2), (0, 0, z + 0.8), 0.32, 0.4)
    return S.union(disc, boss, neck, k=0.1)


def sword(kind):
    L = {"sword": 11.0, "longsword": 13.0, "shortsword": 8.5, "dagger": 5.0}[kind]
    g = {"sword": 1.3, "longsword": 1.7, "shortsword": 1.1, "dagger": 0.8}[kind]
    w = 1.5 if kind != "dagger" else 1.2
    parts = [haft(-g, g, 0.45, grip=(-g + 0.1, g - 0.1), grain=False),
             wheel_pommel(-g - 0.45, 0.72 if kind != "dagger" else 0.55),
             crossguard(3.9 if kind != "dagger" else 2.5, g + 0.15),
             blade(L, w, w * 0.78, 0.62, 2.0 if kind != "dagger" else 1.4, z0=g + 0.3)]
    return S.union(*parts, k=0.06), 0.45


def scimitar():
    pts = [(-0.7, 0), (0.75, 0), (1.25, 4), (1.1, 7.5), (0.3, 10.3), (-0.3, 10.6), (0.05, 7.6), (-0.05, 4.0)]
    b = S.prism_xz(_xz(pts, dz=1.8), max(0.62, QL.min_feature() * 0.9), round=0.22)
    parts = [haft(-1.3, 1.3, 0.45, grip=(-1.2, 1.2), grain=False), crossguard(3.0, 1.45, curl=-0.3),
             S.union(S.sphere((0, 0, -1.75), 0.6), S.round_cone((0, 0, -1.6), (0.5, 0, -2.1), 0.4, 0.25)), b]
    return S.union(*parts, k=0.06), 0.45


def warhammer(storm=True, L=11.0):
    hz = L
    parts = [haft(-3.2, hz, 0.52, grip=(-2.4, 1.6))]
    parts.append(S.round_cone((0, 0, -3.5), (0, 0, -3.0), 0.75, 0.6))  # butt cap
    sock = S.box((0, 0, hz), (0.78, 0.78, 1.25), round=0.15)
    face = S.box((1.55, 0, hz), (1.05, 0.95, 0.95), round=0.18)
    flare = S.box((2.55, 0, hz), (0.15, 1.08, 1.08), round=0.1)
    spike = S.tube([(-0.6, 0, hz), (-2.0, 0, hz - 0.2), (-3.4, 0, hz - 0.8)], [0.72, 0.42, 0.13], n=4)
    top = S.round_cone((0, 0, hz + 1.1), (0, 0, hz + 3.0), 0.55, 0.14)
    lang = [S.box((0, s * 0.62, hz - 2.0), (0.32, 0.12, 1.1), round=0.05) for s in (-1, 1)]
    parts += [sock, face, flare, spike, top] + lang
    parts += [rivet((x, s * 0.8, z)) for s in (-1, 1) for x, z in ((0.0, hz - 0.6), (0.0, hz + 0.6))]
    if storm:  # raised bolt inlay on both cheeks of the hammer face
        bolt = S.prism_xz(_xz(bolt2d(1.7, 1.1), dx=1.55, dz=hz - 0.85), 2.2, round=0.04)
        parts.append(bolt)
    return S.union(*parts, k=0.05), 0.52


def smith_hammer():
    parts = [haft(-1.8, 5.8, 0.48, grip=(-1.6, 0.8)), S.box((0.4, 0, 6.0), (1.7, 0.7, 0.7), round=0.12),
             S.round_cone((-1.2, 0, 6.0), (-2.0, 0, 6.0), 0.65, 0.35)]
    return S.union(*parts, k=0.05), 0.48


def mace():
    head = S.sphere((0, 0, 7.6), 1.15)
    fl = []
    for i in range(6):
        a = i * math.pi / 3
        R = S.rot((0, 0, 1), math.degrees(a))
        fl.append(S.transform(S.prism_xz([(0, -1.3), (1.65, -0.5), (1.65, 0.7), (0, 1.5)], 0.66, round=0.1),
                              R, (0, 0, 7.6)))
    parts = [haft(-2.4, 7.0, 0.55, grip=(-2.2, 1.2), grain=False), head, S.sphere((0, 0, -2.6), 0.7),
             S.round_cone((0, 0, 8.6), (0, 0, 9.6), 0.5, 0.15)] + fl
    return S.union(*parts, k=0.08), 0.55


def axe(kind):
    L = {"axe": 9.0, "greataxe": 15.0, "handaxe": 6.0}[kind]
    w = {"axe": 1.0, "greataxe": 1.3, "handaxe": 0.8}[kind]
    poly = [(0.2, -1.0 * w), (2.2 * w, -2.7 * w), (3.5 * w, -1.1 * w), (3.6 * w, 0.3), (3.5 * w, 1.7 * w),
            (2.2 * w, 2.9 * w), (0.2, 1.1 * w)]
    b = S.prism_xz(_xz(poly, dz=L - 1.0), 0.72, round=0.2)
    if kind == "greataxe":
        b = S.union(b, S.mirror_x(b))
    eye = S.cylinder((0, 0, L - 2.1), (0, 0, L + 0.3), 0.85, round=0.15)
    bot = -7.0 if kind == "greataxe" else -3.0
    parts = [haft(bot, L + 0.9, 0.6, grip=(bot + 0.5, bot + 4.0) if kind == "greataxe" else (-2.5, 1.0)), b, eye,
             rivet((0, -0.86, L - 1.4)), rivet((0, 0.86, L - 1.4))]
    return S.union(*parts, k=0.06), 0.6


def club(great=False):
    L, r0, r1 = (15.0, 1.0, 2.5) if great else (9.0, 0.7, 1.6)
    c = S.round_cone((0, 0, -2.0), (0, 0, L), r0, r1)
    knots = [S.sphere((r1 * 0.8 * math.cos(a), r1 * 0.8 * math.sin(a), L * f), r1 * 0.35)
             for a, f in ((0.3, 0.8), (2.4, 0.62), (4.4, 0.9), (1.4, 0.95))]
    c = S.union(c, *knots, k=0.5)
    c = S.displace(c, T.add(T.wood_grain((0, 0, 0), (0, 0, L), 0.06), lambda P: 0.15 * S.fbm(P * 0.8)), 0.2)
    return c, r0


def staff(ground, top_len=14.0, kind="staff"):
    bot = -ground
    if kind == "druid_staff":
        pts = [(0, 0, bot), (0.25, 0.1, bot * 0.5), (0, 0, 0), (0.3, -0.2, top_len * 0.5), (0, 0, top_len)]
        s = S.tube(pts, [0.7, 0.62, 0.6, 0.62, 0.72])
        s = S.displace(s, T.add(T.wood_grain((0, 0, bot), (0, 0, top_len), 0.06),
                                lambda P: 0.12 * S.fbm(P * 1.2, 2, 4)), 0.18)
        leaves = []
        for i, (a, z) in enumerate([(0.3, 0.6), (2.1, 1.2), (4.0, 0.9), (5.3, 1.8), (1.2, 2.2)]):
            R = S.rot((0, 0, 1), math.degrees(a)) @ S.rot((1, 0, 0), -55)
            leaves.append(S.ellipsoid((0.9 * math.cos(a), 0.9 * math.sin(a), top_len + z), (0.55, 0.16, 1.0), R))
        gem = S.ellipsoid((0, 0, top_len + 1.4), (0.75, 0.75, 1.0))
        cage = [S.tube([(0.5 * math.cos(a), 0.5 * math.sin(a), top_len - 0.2),
                        (1.0 * math.cos(a), 1.0 * math.sin(a), top_len + 1.2),
                        (0.3 * math.cos(a), 0.3 * math.sin(a), top_len + 2.6)], 0.3, n=4)
                for a in (0.0, 2.1, 4.2)]
        return S.union(s, gem, *leaves, *cage, k=0.12), 0.62
    s = haft(bot, top_len, 0.62)
    knots = [S.ellipsoid((0.55, 0, z), (0.25, 0.3, 0.45)) for z in (bot * 0.4, top_len * 0.35)]
    if kind == "crook":
        hook = S.tube([(0, 0, top_len - 0.2), (0, -0.7, top_len + 1.9), (0, -2.3, top_len + 2.6),
                       (0, -3.4, top_len + 1.6), (0, -3.0, top_len + 0.6)], [0.62, 0.62, 0.6, 0.55, 0.45])
        return S.union(s, hook, *knots, k=0.15), 0.62
    crystal = S.revolve([(0, -1.0), (0.72, 0.0), (0.5, 1.2), (0, 2.0)], (0, 0, top_len + 1.2))
    prongs = [S.tube([(0.45 * math.cos(a), 0.45 * math.sin(a), top_len - 0.3),
                      (0.95 * math.cos(a), 0.95 * math.sin(a), top_len + 0.9),
                      (0.55 * math.cos(a), 0.55 * math.sin(a), top_len + 2.1)], [0.34, 0.3, 0.2], n=4)
              for a in (0.0, 2.1, 4.2)]
    collar = S.torus((0, 0, top_len - 0.5), 0.62, 0.22)
    return S.union(s, crystal, collar, *prongs, *knots, k=0.1), 0.62


def spear(ground, kind="spear"):
    top = 16.0
    s = haft(-ground, top, 0.55)
    if kind == "spear":
        leaf = S.prism_xz([(0, top), (0.95, top + 1.5), (0.7, top + 3.0), (0, top + 4.6), (-0.7, top + 3.0),
                           (-0.95, top + 1.5)], 0.6, round=0.2)
        rib = S.round_cone((0, 0, top + 0.6), (0, 0, top + 3.8), 0.32, 0.12)
        sock = S.round_cone((0, 0, top - 1.2), (0, 0, top + 0.4), 0.68, 0.5)
        return S.union(s, leaf, rib, sock, k=0.08), 0.55
    if kind == "halberd":
        s = haft(-ground, top + 2.0, 0.55)
        b = S.prism_xz([(0.3, top - 1.6), (3.2, top - 2.5), (3.5, top + 0.3), (3.3, top + 1.9), (0.3, top + 1.0)],
                       0.7, round=0.2)
        hook = S.prism_xz([(-0.3, top - 0.6), (-2.6, top - 0.2), (-2.2, top + 0.4), (-0.3, top + 0.6)], 0.6,
                          round=0.18)
        spike = S.round_cone((0, 0, top + 2.0), (0, 0, top + 4.6), 0.5, 0.14)
        return S.union(s, b, hook, spike, k=0.08), 0.55
    # pitchfork
    bar = S.round_cone((-1.7, 0, top), (1.7, 0, top), 0.42, 0.42)
    tines = [S.tube([(x, 0, top), (x * 1.05, -0.2, top + 2.0), (x * 1.05, -0.5, top + 3.9)], [0.4, 0.34, 0.2], n=4)
             for x in (-1.6, 0.0, 1.6)]
    return S.union(s, bar, *tines, k=0.12), 0.55


def bow():
    pts = [(0, -0.2 - 2.0 * (1 - t * t) + 0.5 * t ** 4, 8.5 * t) for t in np.linspace(-1, 1, 9)]
    # Tips and string kept above 0.36 mm radius: the goblin archer scales the bow down, and thinner
    # tips measured under the 0.6 mm minimum wall (3.6% thin with manifold3d 4).
    limb = S.tube(pts, lambda t: QL.fr(0.62 - 0.22 * abs(2 * t - 1), 0.45))
    grip = S.round_cone((0, -2.2, -1.2), (0, -2.2, 1.2), 0.72, 0.72)
    grip = S.displace(grip, T.wrap((0, -2.2, -1.2), (0, -2.2, 1.2), 0.4, 0.1), 0.1)
    string = S.round_cone(pts[0], pts[-1], QL.fr(0.4), QL.fr(0.4))
    nocks = [S.sphere(pts[0], 0.45), S.sphere(pts[-1], 0.45)]
    m = S.union(limb, grip, string, *nocks, k=0.1)
    return S.translate(m, (0, 2.2, 0)), 0.72


def crossbow():
    stock = S.box((0, -2.5, 0), (0.62, 3.6, 0.66), round=0.25)
    butt = S.box((0, 1.0, -0.4), (0.7, 1.0, 0.95), round=0.3)
    prod = S.tube([(-4.0, -4.6, 0), (-2, -5.7, 0), (0, -6.1, 0), (2, -5.7, 0), (4.0, -4.6, 0)], 0.52)
    string = S.round_cone((-4.0, -4.6, 0), (0, -1.6, 0.3), QL.fr(0.3), QL.fr(0.3))
    string = S.union(string, S.round_cone((0, -1.6, 0.3), (4.0, -4.6, 0), QL.fr(0.3), QL.fr(0.3)))
    stir = S.torus((0, -6.6, 0), 0.65, 0.22, axis=(0, 0, 1))
    bolt = S.round_cone((0, -1.6, 0.75), (0, -6.6, 0.75), 0.3, 0.3)
    tip = S.round_cone((0, -6.6, 0.75), (0, -7.3, 0.75), 0.42, 0.08)
    trig = S.round_cone((0, -0.4, -0.6), (0, 0.0, -1.4), 0.28, 0.22)
    return S.union(stock, butt, prod, string, stir, bolt, tip, trig, k=0.12), 0.62


def round_shield(r=4.6):
    disc = S.cylinder((0, -0.45, 0), (0, 0.45, 0), r - 0.2, round=0.1)
    planks = [S.box((x, -0.52, 0), (0.07, 0.12, r), round=0.0) for x in np.arange(-r + 1.15, r - 1.0, 1.15)]
    disc = S.subtract(disc, *planks)
    disc = S.displace(disc, T.wood_grain((0, 0, -r), (0, 0, r), 0.04), 0.04)
    rim = S.torus((0, -0.1, 0), r - 0.25, 0.36, axis=(0, 1, 0))
    boss = S.intersect(S.sphere((0, 0.2, 0), 1.35), S.plane((0, -0.3, 0), (0, 1, 0)))
    flange = S.cylinder((0, -0.45, 0), (0, -0.3, 0), 1.6, round=0.06)
    riv = [rivet(((r - 0.9) * math.cos(a), -0.42, (r - 0.9) * math.sin(a)))
           for a in np.linspace(0, 2 * math.pi, 14, endpoint=False)]
    riv += [rivet((1.25 * math.cos(a), -0.5, 1.25 * math.sin(a)), 0.14) for a in np.linspace(0, 2 * math.pi, 6, endpoint=False)]
    return S.union(disc, rim, flange, boss, *riv, k=0.05)


HEATER = [(-4.2, 4.8), (4.2, 4.8), (4.2, 0.5), (3.4, -2.2), (1.8, -4.4), (0, -5.9), (-1.8, -4.4), (-3.4, -2.2),
          (-4.2, 0.5)]


def heater_shield(storm=False, scale=1.0):
    out = [(x * scale, y * scale) for x, y in HEATER]
    inner = [(x * 0.86, y * 0.86 + 0.25 * scale) for x, y in out]
    face = S.prism_xz(out, 1.15 if QL.Q["fdm"] else 0.8, round=0.18)
    # the cutter is much thicker than the plate: a cutter only 0.375 mm proud of each face leaves a skin over
    # the hole once the FDM build grows everything by 0.2 mm (the offset of a subtraction is not exact; #86)
    rim = S.subtract(S.prism_xz(out, 1.25, round=0.2), S.prism_xz(inner, 4.0))
    parts = [face, S.translate(rim, (0, -0.12, 0))]
    # rivets along the rim
    poly = np.array(out + [out[0]])
    seg = np.diff(poly, axis=0)
    lens = np.linalg.norm(seg, axis=1)
    for t in np.linspace(0, lens.sum(), 22, endpoint=False):
        i = np.searchsorted(np.cumsum(lens), t)
        f = (t - (np.cumsum(lens)[i] - lens[i])) / lens[i]
        p = poly[i] + seg[i] * f
        c = np.array([0, 0.25 * scale])
        q = c + (p - c) * 0.93
        parts.append(rivet((q[0], -0.72, q[1])))
    if storm:
        bolt = S.prism_xz(_xz(bolt2d(6.4 * scale, 3.4 * scale), dx=-0.25, dz=-4.3 * scale), 0.5, round=0.08)
        parts.append(S.translate(bolt, (0, -0.55, 0)))
        cloud = []
        for x, z, r in ((-2.4, 2.9, 0.85), (-1.3, 3.4, 1.0), (0.0, 3.55, 1.1), (1.3, 3.4, 1.0), (2.4, 2.9, 0.85),
                        (-1.8, 2.5, 0.7), (1.8, 2.5, 0.7)):
            cloud.append(S.cylinder((x * scale, -0.7, z * scale), (x * scale, -0.35, z * scale), r * scale, round=0.1))
        parts.append(S.union(*cloud, k=0.25))
    else:
        parts.append(S.box((0, -0.55, 0.3), (0.38, 0.22, 4.2), round=0.08))
        parts.append(S.box((0, -0.55, 1.8), (3.0, 0.22, 0.38), round=0.08))
    sh = S.union(*parts, k=0.05)
    # gentle curvature: bend around the vertical axis
    return S.warp(sh, lambda P: P + np.stack([np.zeros(len(P)), -0.03 * P[:, 0] ** 2, np.zeros(len(P))], 1), 0.6)


def holy_symbol(r=1.25, chain_len=0.0):
    ring = S.torus((0, 0, 0), r, QL.fr(0.34), axis=(0, 1, 0))
    disc = S.cylinder((0, -QL.fr(0.34), 0), (0, QL.fr(0.34), 0), r, round=0.08)
    bolt = S.prism_xz(_xz(bolt2d(2.0 * r * 0.9, 1.1 * r), dx=-0.05 * r, dz=-0.9 * r), 2 * QL.fr(0.3) + 0.3,
                      round=0.08)
    parts = [ring, disc, bolt, S.torus((0, 0, r + 0.45), 0.36, QL.fr(0.3), axis=(1, 0, 0))]
    if chain_len > 0:
        n = int(chain_len / 0.62)
        for i in range(n):
            ax = (1, 0, 0) if i % 2 == 0 else (0, 1, 0)
            parts.append(S.torus((0, 0, r + 1.05 + i * 0.62), 0.42, QL.fr(0.3), axis=ax))
    return S.union(*parts, k=0.03)


def lightning_bolt(height=12.0, seed=2):
    """Branching 3D bolt (main + two forks) rising along +Z, rooted at the origin, capped by a cloud swirl."""
    rng = np.random.default_rng(seed)
    zs = np.linspace(0, height, 8)
    main = [(0, 0, 0)] + [((-1) ** i * rng.uniform(0.5, 1.0), rng.uniform(-0.4, 0.4), z) for i, z in enumerate(zs[1:])]
    r = QL.fr(0.7, 0.6)
    parts = [S.tube(main, [r * 1.15] + [r] * (len(main) - 1), smooth=False)]
    for k, (i0, dx) in enumerate(((2, 1), (4, -1))):
        p0 = np.array(main[i0])
        pts = [p0, p0 + (dx * 1.6, -0.4, 1.0), p0 + (dx * 2.0, 0.3, 2.4), p0 + (dx * 3.0, 0.0, 3.0)]
        parts.append(S.tube(pts, [r * 0.95, r * 0.9, r * 0.88, r * 0.86], smooth=False))  # >= 1.2 mm thick
    top = np.array(main[-1])
    cloud = [S.ellipsoid(top + (x, y, z), (rr, rr * 0.8, rr * 0.7)) for x, y, z, rr in
             ((0, 0, 0.6, 1.3), (1.5, 0.2, 0.9, 1.1), (-1.4, -0.2, 0.9, 1.1), (0.4, 0.4, 1.8, 0.9), (-0.6, -0.3, 1.6, 0.9), (2.6, 0, 0.4, 0.7),
              (-2.5, 0.2, 0.5, 0.7))]
    cl = S.union(*cloud, k=0.6)
    swirl = S.tube([top + (2.6 * math.cos(a), 1.6 * math.sin(a) * 0.4, 1.2 + 0.25 * a) for a in np.linspace(0, 4.5, 9)],
                   0.4)
    cl = S.displace(S.union(cl, swirl, k=0.3), lambda P: 0.25 * S.fbm(P * 1.4, 2, 8), 0.25)
    return S.union(*parts, cl, k=0.15)


def orb():
    o = S.sphere((0, 0, 1.9), 1.6)
    o = S.displace(o, lambda P: 0.12 * np.sin(6 * np.arctan2(P[:, 1], P[:, 0]) + 3 * P[:, 2]), 0.12)
    return o, 0.5


def wand():
    w = S.round_cone((0, 0, -1.0), (0, 0, 5.4), 0.42, 0.3)
    w = S.displace(w, T.wood_grain((0, 0, -1), (0, 0, 5.4), 0.03), 0.03)
    rings = [S.torus((0, 0, z), 0.4, 0.14) for z in (1.4, 1.8)]
    return S.union(w, *rings, S.sphere((0, 0, 5.6), 0.5), S.sphere((0, 0, -1.1), 0.5), k=0.06), 0.42


def book():
    cover = S.box((0, 0, 0), (1.85, 0.75, 2.35), round=0.15)
    pages = S.box((0.12, 0, 0), (1.72, 0.6, 2.2), round=0.05)  # overlaps the covers past the page ripple
    cover = S.subtract(cover, S.box((1.0, 0, 0), (1.0, 0.55, 2.22)))
    pages = S.displace(pages, lambda P: 0.04 * np.sin(P[:, 1] * 40), 0.04)
    bands = [S.box((-1.82, 0, z), (0.12, 0.82, 0.16), round=0.05) for z in (-1.4, 0, 1.4)]
    clasp = S.box((1.85, 0, 0), (0.18, 0.9, 0.3), round=0.06)
    corner = [S.box((1.6, 0, s * 2.15), (0.32, 0.8, 0.3), round=0.06) for s in (-1, 1)]
    return S.union(cover, pages, clasp, *bands, *corner, k=0.03)


def lute():
    fdm = QL.Q["fdm"]
    body = S.intersect(S.ellipsoid((0, 0, 0), (2.6, 1.5, 3.1)), S.plane((0, -0.2, 0), (0, -1, 0)))
    hole = S.cylinder((0, -0.6, 0.6), (0, 0.1, 0.6), 0.65)
    if fdm:
        # FDM (gnome_bard, #511): no domed soundboard lens; its rim tapers to nothing round the bowl and,
        # grown, stays a 0.2-0.3 mm flange. The bowl's flat face is the soundboard. One string band sunk
        # into it from the hole to the neck replaces the three 0.24 mm strings.
        body = S.subtract(body, hole)
        strings = [S.box((0, -0.3, 4.4), (0.45, 0.22, 3.0), round=0.1)]
    else:
        top = S.ellipsoid((0, -0.2, 0), (2.6, 0.18, 3.1))
        body = S.subtract(S.union(body, top), hole)
        strings = [S.round_cone((x, -0.45, -1.2), (x, -0.42, 7.4), 0.12, 0.12) for x in (-0.25, 0.0, 0.25)]
    neck = S.box((0, -0.05, 5.0), (0.5, 0.35, 2.6), round=0.12)
    peg = S.box((0, 0.35, 8.1), (0.55, 0.3, 0.75), R=S.rot((1, 0, 0), 25), round=0.1)
    bridge = S.box((0, -0.35, -1.3), (0.9, 0.15, 0.15), round=0.05)
    return S.union(body, neck, peg, bridge, *strings, k=0.05)


def torch():
    h = haft(-2.5, 4.4, 0.55)
    head = S.displace(S.round_cone((0, 0, 3.8), (0, 0, 5.4), 0.9, 1.0), T.wrap((0, 0, 3.8), (0, 0, 5.4), 0.4, 0.12), 0.12)
    flame = S.union(*[S.tube([(0, 0, 5.4), (0.6 * math.cos(a), 0.6 * math.sin(a), 6.6),
                              (0.3 * math.cos(a + 1), 0.3 * math.sin(a + 1), 7.8 + 0.4 * i)], [0.75, 0.5, 0.15], n=4)
                      for i, a in enumerate((0.0, 2.1, 4.2))], k=0.3)
    return S.union(h, head, flame, k=0.1), 0.55


def lantern():
    frame = S.box((0, 0, -2.4), (1.0, 1.0, 1.25), round=0.15)
    glass = S.subtract(frame, S.box((0, 0, -2.4), (1.1, 0.75, 0.95)), S.box((0, 0, -2.4), (0.75, 1.1, 0.95)))
    core = S.box((0, 0, -2.4), (0.8, 0.8, 0.95))
    lid = S.round_cone((0, 0, -1.15), (0, 0, -0.5), 1.0, 0.35)
    ring = S.torus((0, 0, 0.0), 0.45, 0.16, axis=(1, 0, 0))
    return S.union(glass, core, lid, ring, k=0.05), 0.3


def tankard():
    c = S.cylinder((0, 0, -0.6), (0, 0, 2.2), 1.2, round=0.15)
    bands = [S.torus((0, 0, z), 1.22, 0.12) for z in (-0.2, 1.7)]
    foam = S.displace(S.ellipsoid((0, 0, 2.2), (1.15, 1.15, 0.45)), lambda P: 0.15 * S.fbm(P * 2.5), 0.15)
    handle = S.intersect(S.torus((1.5, 0, 0.8), 0.8, 0.25, axis=(0, 1, 0)), S.plane((1.1, 0, 0), (-1, 0, 0)))
    return S.union(c, foam, handle, *bands, k=0.08), 0.6


def purse():
    p = S.ellipsoid((0, 0, -1.6), (1.3, 1.1, 1.5))
    neck = S.round_cone((0, 0, -0.5), (0, 0, 0.3), 0.55, 0.75)
    tie = S.torus((0, 0, -0.35), 0.55, 0.15)
    p = S.displace(p, lambda P: 0.1 * np.abs(np.sin(np.arctan2(P[:, 1], P[:, 0]) * 7)), 0.1)
    return S.union(p, neck, tie, k=0.12), 0.4


def basket():
    shell = S.subtract(S.cone_frustum((0, 0, -3.6), (0, 0, -1.2), 2.4, 2.8),
                       S.cone_frustum((0, 0, -2.85), (0, 0, -1.0), 1.6, 2.0))  # >= 0.75 mm wall under the weave
    shell = S.displace(shell, lambda P: 0.12 * (np.sin(np.arctan2(P[:, 1], P[:, 0]) * 18) *
                                                np.sin(P[:, 2] * 8) > 0), 0.12)
    fill = [S.sphere((x, y, -1.4), 0.75) for x, y in ((-0.8, 0.3), (0.7, -0.4), (0.1, 0.8))]
    handle = S.intersect(S.torus((0, 0, -1.2), 2.5, QL.fr(0.34), axis=(1, 0, 0)), S.plane((0, 0, -1.3), (0, 0, -1)))
    return S.union(shell, handle, *fill, k=0.05), 0.3


def tray():
    plate = S.cylinder((0, -1.2, 0.35), (0, -1.2, 1.05), 2.8, round=0.15)
    rim = S.torus((0, -1.2, 0.95), 2.7, 0.15)
    cup = S.union(S.cone_frustum((0.6, -1.4, 1.0), (0.6, -1.4, 1.4), 0.3, 0.15),
                  S.round_cone((0.6, -1.4, 1.4), (0.6, -1.4, 2.6), QL.fr(0.3), QL.fr(0.3)),
                  S.cone_frustum((0.6, -1.4, 2.5), (0.6, -1.4, 3.3), 0.25, 0.65))
    return S.union(plate, rim, cup, k=0.05), 0.3


def sickle():
    h = haft(-2.0, 2.4, 0.48, grip=(-1.8, 2.0))
    b = S.tube([(0, 0, 2.4), (1.5, 0, 4.2), (1.1, 0, 6.0), (-0.7, 0, 6.5)], [0.55, 0.5, 0.38, 0.2])
    b = S.intersect(b, S.box((0.4, 0, 4.4), (2.5, 0.3, 3.0)))
    return S.union(h, b, k=0.08), 0.48


def item(kind, ground=None):
    """Return (node, grip_radius) in the item frame, or (None, 0.4) for unknown kinds."""
    g = ground if ground is not None else 8.0
    if kind in ("sword", "longsword", "shortsword", "dagger"):
        return sword(kind)
    if kind == "scimitar":
        return scimitar()
    if kind == "warhammer":
        return warhammer(True)
    if kind == "smith_hammer":
        return smith_hammer()
    if kind == "mace":
        return mace()
    if kind in ("axe", "greataxe", "handaxe"):
        return axe(kind)
    if kind in ("club", "greatclub"):
        return club(kind == "greatclub")
    if kind in ("staff", "crook", "druid_staff"):
        return staff(g, 14.0 if kind == "staff" else 13.0, kind)
    if kind in ("spear", "halberd", "pitchfork"):
        return spear(g, kind)
    if kind == "broom":
        h = haft(-g + 3.3, 10.0, 0.55)
        bristle = S.displace(S.cone_frustum((0, 0, -g), (0, 0, -g + 3.6), 1.9, 0.8),
                             lambda P: 0.12 * np.abs(np.sin(np.arctan2(P[:, 1], P[:, 0]) * 20)), 0.12)
        return S.union(h, bristle, S.torus((0, 0, -g + 3.3), 0.75, 0.2), k=0.08), 0.55
    if kind == "bow":
        return bow()
    if kind == "crossbow":
        return crossbow()
    if kind == "orb":
        return orb()
    if kind == "wand":
        return wand()
    if kind == "torch":
        return torch()
    if kind == "lantern":
        return lantern()
    if kind == "tankard":
        return tankard()
    if kind == "purse":
        return purse()
    if kind == "basket":
        return basket()
    if kind == "tray":
        return tray()
    if kind == "sickle":
        return sickle()
    return None, 0.4
