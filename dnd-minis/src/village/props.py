"""Village terrain props (#76): 1 x 1 square each, on a thin bevelled plate.
Organic props (haystack, tree, campfire, dry-stone wall, rocks) are SDF-modelled; the rest are CSG."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from detailkit.sdf import Box, Cone, Displace, Ellipsoid, Noise3, Sphere, field_from_ops, rot_matrix
from village.buildings import barrel
from village.vkit import G, D, U, bevel_plate, box, cyl, cyl_x, cyl_y, prism, rod

S = G - 1.8  # plate size
PH = 1.4     # plate height


def plate(sx=S, sy=S):
    return bevel_plate(-sx / 2, sx / 2, -sy / 2, sy / 2, PH, 0.5)


def _mesh(ops, h):
    return field_from_ops(ops, config.vox(h), pad=0.6).to_manifold()


def _grain(n, seed, amp, stretch_z=0.25):
    """Noise displacement stretched along Z (bark, straw)."""
    def f(X, Y, Z):
        return amp * n(X * 3.0, Y * 3.0, Z * stretch_z)
    return f


# ------------------------------------------------------------------ barrels
def barrels():
    return {"prop": U([plate(), barrel(-5.0, -4.2, PH), barrel(5.0, -4.0, PH, r=4.0, h=10.0),
                       barrel(0.2, 5.0, PH, r=4.3, h=11.5)])}


# ------------------------------------------------------------------ crates
def crate(s, rng):
    h = s / 2
    core = box(-h, h, -h, h, 0, s)
    g = []
    for k in range(1, 4):
        z = s * k / 4
        g += [box(-h - 1, h + 1, -h - 0.2, -h + 0.25, z - 0.15, z + 0.15), box(-h - 1, h + 1, h - 0.25, h + 0.2, z - 0.15, z + 0.15),
              box(-h - 0.2, -h + 0.25, -h - 1, h + 1, z - 0.15, z + 0.15), box(h - 0.25, h + 0.2, -h - 1, h + 1, z - 0.15, z + 0.15)]
        x = -h + s * k / 4
        g.append(box(x - 0.15, x + 0.15, -h - 1, h + 1, s - 0.25, s + 0.2))
    core = D(core, g)
    e, p = 1.0, 0.4
    edges = []
    for sx in (-1, 1):
        for sy in (-1, 1):
            edges.append(box(sx * h - e / 2 - sx * 0.1, sx * h + e / 2 + sx * p, sy * h - e / 2, sy * h + e / 2, 0, s)
                         if False else box(min(sx * (h - e + 0.1), sx * (h + p)), max(sx * (h - e + 0.1), sx * (h + p)),
                                           min(sy * (h - e + 0.1), sy * (h + p)), max(sy * (h - e + 0.1), sy * (h + p)), 0, s))
    for z0 in (0.0, s - e):
        edges.append(box(-h - p, h + p, -h - p, h + p, z0, z0 + e) - box(-h + e, h - e, -h + e, h - e, z0 - 1, z0 + e + 1))
    for sy in (-1, 1):  # diagonal braces on two faces
        L = math.hypot(s - 2 * e, s - 2 * e)
        br = box(-L / 2, L / 2, 0, 0, -0.5, 0.5)
        br = box(-L / 2, L / 2, -0.5, 0.5, -0.5, 0.5).rotate((0, -45, 0)).translate((0, sy * (h + p - 0.5), s / 2))
        edges.append(br ^ box(-h, h, -h - p - 1, h + p + 1, e - 0.1, s - e + 0.1))
    return U([core] + edges)


def crates(seed=1):
    rng = np.random.default_rng(seed)
    c1 = crate(9.0, rng).translate((-5.0, -3.0, PH))
    c2 = crate(9.0, rng).rotate((0, 0, 8)).translate((5.2, -2.6, PH))
    c3 = crate(8.0, rng).rotate((0, 0, -12)).translate((0.0, -2.8, PH + 9.0))
    c4 = crate(7.0, rng).rotate((0, 0, 25)).translate((3.5, 6.5, PH))
    return {"prop": U([plate(), c1, c2, c3, c4])}


# ------------------------------------------------------------------ hand cart
def wheel(x, y, zc, r=4.8, w=1.2):
    rh = config.r_haft(0.45)
    rim = cyl_x(y, zc, r, x - w / 2, x + w / 2) - cyl_x(y, zc, r - 0.9, x - 1, x + 1)
    hub = cyl_x(y, zc, 1.1, x - 1.1, x + 1.1)
    spokes = [rod((x, y, zc), (x, y + (r - 0.6) * math.cos(a), zc + (r - 0.6) * math.sin(a)), rh)
              for a in np.radians(np.arange(0, 360, 45) + 22.5)]
    return U([rim, hub] + spokes)


def cart(seed=2):
    z0 = PH
    r = 4.8
    zc = z0 + r
    bed = box(-4.6, 4.6, -6.5, 8.0, zc + 0.4, zc + 1.4)
    wi = fdm_pick(1.0, 1.3)  # side wall thickness
    gd = fdm_pick(0.3, 0.25)  # plank groove depth
    sides = box(-4.6, 4.6, -6.5, 8.0, zc + 1.4, zc + 5.0) - box(-4.6 + wi, 4.6 - wi, -6.5 + wi, 8.0 - wi, zc + 1.2, zc + 6)
    planks = [box(-5, 5, -7, 9, z - 0.15, z + 0.15) - box(-4.6 + gd, 4.6 - gd, -6.5 + gd, 8.0 - gd, 0, 30)
              for z in (zc + 2.6, zc + 3.8)]
    stakes = [box(sx * 4.6 - 0.5, sx * 4.6 + 0.5, y - 0.5, y + 0.5, zc + 0.4, zc + 5.6) for sx in (-1, 1) for y in (-6.0, 1.0, 7.5)]
    axle = cyl_x(2.0, zc, 0.7, -6.4, 6.4)
    wheels = [wheel(sx * 5.4, 2.0, zc, r) for sx in (-1, 1)]
    rh = config.r_haft(0.55)
    handles = [rod((sx * 3.8, -6.0, zc + 1.0), (sx * 3.8, -11.2, z0 + 0.7), rh) for sx in (-1, 1)]
    cross = rod((-3.8, -10.4, z0 + 1.6), (3.8, -10.4, z0 + 1.6), rh)
    leg = box(-0.6, 0.6, 6.6, 7.6, z0 - 0.1, zc + 0.5)
    sack1 = Manifold.sphere(1.0, config.seg(48)).scale((3.0, 2.4, 1.9)).translate((-1.0, -2.0, zc + 3.0))
    sack2 = Manifold.sphere(1.0, config.seg(48)).scale((2.4, 2.8, 2.2)).rotate((0, 0, 30)).translate((1.2, 3.0, zc + 3.4))
    tie = cyl(1.2, 3.0, zc + 5.3, 0.9, 0.9, 24)
    body = D(U([bed, sides] + stakes), planks)
    return {"prop": U([plate(), body, axle, cross, leg, sack1, sack2, tie] + wheels + handles)}


# ------------------------------------------------------------------ haystack
def haystack(seed=3):
    n1, n2 = Noise3(1.0, seed), Noise3(2.6, seed + 1)
    fs = fdm_pick(0.22, 0.1)  # fine straw relief; FDM keeps the coarse lumps but not the thin crevices
    straw = lambda X, Y, Z: fs * n1(X * 3.0, Y * 3.0, Z * 0.3) + 0.35 * n2(X, Y, Z)
    ops = [("add", Displace(Ellipsoid((0, 0, PH + 3.5), (9.2, 8.6, 6.0)), straw, 0.6), 0.0),
           ("add", Displace(Ellipsoid((0.3, 0.2, PH + 8.0), (6.6, 6.2, 6.5)), straw, 0.6), 2.0),
           ("add", Displace(Ellipsoid((0.5, 0.3, PH + 13.0), (3.0, 2.8, 2.4)), straw, 0.6), 2.0)]
    hay = _mesh(ops, 0.13) ^ box(-30, 30, -30, 30, PH - 0.3, 60)
    rh = config.r_haft(0.5)
    a, b = np.array([2.0, -2.0, PH + 10.0]), np.array([9.0, -8.5, PH + 19.0])
    fork = rod(a, b, rh)
    tines = [rod(a + (dx, 0, 0), a + (dx * 1.4, -0.6, -3.0), config.r_feature(0.32)) for dx in (-0.8, 0, 0.8)]
    bar = rod(a + (-0.9, 0, 0.2), a + (0.9, 0, 0.2), config.r_feature(0.4))
    return {"prop": U([plate(), hay, fork, bar] + tines)}


# ------------------------------------------------------------------ fence and dry-stone wall segments
def fence(seed=4):
    rng = np.random.default_rng(seed)
    base = plate(S, 5.6)
    posts = []
    for x in (-10.4, 0.0, 10.4):
        p = box(x - 0.9, x + 0.9, -0.9, 0.9, PH - 0.2, PH + 11.0)
        tip = Manifold.batch_hull([box(x - 0.9, x + 0.9, -0.9, 0.9, PH + 11.0, PH + 11.01),
                                   box(x - 0.25, x + 0.25, -0.25, 0.25, PH + 12.4, PH + 12.41)])
        grain = [box(x - 1, x + 1, y - 0.1, y + 0.1, PH + 0.5, PH + 10.5) - box(x - 0.75, x + 0.75, -1, 1, 0, 30) for y in ()]
        grain = [] if config.FDM else [box(x - 1.0, x + 1.0, -0.12, 0.12, PH + 1, PH + 10.5) - box(x - 0.7, x + 0.7, -1, 1, 0, 30)]
        posts.append(D(p, grain) + tip)
    rails = []
    for z in (PH + 4.2, PH + 8.6):
        for (xa, xb) in ((-11.3, 0.5), (-0.5, 11.3)):
            dz = rng.uniform(-0.3, 0.3)
            ht = fdm_pick(0.6, 0.75)  # rail half thickness; the rail's front face is at y = 0.9 - ht
            r = box(xa, xb, 0.9 - ht, 0.9 + ht, z - 0.7 + dz, z + 0.7 + dz)
            if not config.FDM:  # one grain groove, 0.2 mm deep, along the middle of the front face (lands 0.59 mm)
                r = D(r, [box(xa - 1, xb + 1, 0.9 - ht - 0.1, 0.9 - ht + 0.2, z + dz - 0.11, z + dz + 0.11)])
            rails.append(r)
    return {"prop": U([base] + posts + rails)}


def stone_wall(seed=5):
    rng = np.random.default_rng(seed)
    base = plate(S, 5.6)
    ops = []
    z = PH - 0.2
    L = S / 2 - 0.4
    while z < PH + 8.0:
        ch = rng.uniform(1.8, 2.6)
        x = -L - rng.uniform(0, 2)
        while x < L:
            ln = rng.uniform(2.6, 4.6)
            xa, xb = max(x, -L), min(x + ln, L)
            if xb - xa > 1.0:
                R = rot_matrix(rng.uniform(-4, 4), rng.uniform(-6, 6), rng.uniform(-5, 5))
                ops.append(("add", Box(((xa + xb) / 2, rng.uniform(-0.2, 0.2), z + ch / 2),
                                       ((xb - xa) / 2 - 0.15, rng.uniform(2.0, 2.4), ch / 2 - 0.1), 0.45, R), 0.0))
            x += ln
        z += ch
    x = -L
    while x < L - 0.8:  # coping stones on edge
        wd = rng.uniform(*fdm_pick((1.0, 1.6), (1.5, 2.1)))
        R = rot_matrix(0, rng.uniform(-12, 12), 0)
        ops.append(("add", Box((x + wd / 2, 0, z + 1.4), (wd / 2 - 0.1, 2.2, 1.6), 0.35, R), 0.0))
        x += wd
    n = Noise3(0.9, seed)
    ops = [(o, Displace(p, lambda X, Y, Z: 0.12 * n(X, Y, Z), 0.15), k) for o, p, k in ops]
    wall = _mesh(ops, 0.1) ^ box(-S / 2, S / 2, -2.8, 2.8, PH - 0.3, 30)
    return {"prop": U([base, wall])}


# ------------------------------------------------------------------ tree
def tree(seed=6):
    rng = np.random.default_rng(seed)
    bark = _grain(Noise3(0.8, seed), seed, 0.22)
    ops = [("add", Displace(Cone((0, 0, PH - 0.3), (0.6, 0.4, PH + 24.0), 2.4, 1.2), bark, 0.25), 0.0)]
    for a in np.radians([20, 110, 200, 290]):
        d = np.array([math.cos(a), math.sin(a), 0])
        ops.append(("add", Displace(Cone(np.array([0, 0, PH + 2.5]), d * 5.5 + (0, 0, PH + 0.1), 1.3, 0.55), bark, 0.25), 0.8))
    tips = []
    for a, zr, ln in [(40, 15, 8.0), (160, 18, 7.5), (260, 20, 7.0), (330, 13, 6.5)]:
        a = math.radians(a)
        p0 = np.array([0.3, 0.2, PH + zr])
        p1 = p0 + np.array([math.cos(a) * ln * 0.8, math.sin(a) * ln * 0.8, ln * 0.7])
        ops.append(("add", Displace(Cone(p0, p1, 0.95, config.r_haft(0.5)), bark, 0.25), 0.6))
        tips.append(p1)
    leaf = Noise3(1.1, seed + 1)
    leaf2 = Noise3(3.2, seed + 2)
    clump = lambda X, Y, Z: 0.45 * leaf(X, Y, Z) + 0.6 * leaf2(X, Y, Z)
    centers = [(0.5, 0.3, PH + 33.0, 7.0)] + [(p[0], p[1], p[2] + 2.0, rng.uniform(4.6, 5.6)) for p in tips]
    centers += [(rng.uniform(-5, 5), rng.uniform(-5, 5), PH + rng.uniform(28, 38), rng.uniform(4.0, 5.0)) for _ in range(5)]
    for cx, cy, cz, r in centers:
        rr = math.hypot(cx, cy)
        if rr + r > 10.8:
            cx, cy = cx * (10.8 - r) / rr, cy * (10.8 - r) / rr
        ops.append(("add", Displace(Sphere((cx, cy, cz), r), clump, 1.0), 1.2))
    t = _mesh(ops, 0.15) ^ box(-S / 2, S / 2, -S / 2, S / 2, PH - 0.3, 80)
    return {"prop": U([plate(), t])}


# ------------------------------------------------------------------ campfire
def campfire(seed=7):
    rng = np.random.default_rng(seed)
    n = Noise3(0.9, seed)
    rough = lambda X, Y, Z: 0.18 * n(X, Y, Z)
    ops = []
    for a in np.radians(np.arange(0, 360, 40) + rng.uniform(-8, 8, 9)):
        c = (5.4 * math.cos(a), 5.4 * math.sin(a), PH + 0.5)
        ops.append(("add", Displace(Ellipsoid(c, (rng.uniform(1.4, 1.8), rng.uniform(1.0, 1.3), 1.15),
                                              rot_matrix(0, 0, math.degrees(a) + 90)), rough, 0.2), 0.0))
    bark = _grain(Noise3(0.6, seed + 3), seed, 0.15)
    apex = np.array([0.2, 0.1, PH + 6.6])
    for a in np.radians(np.arange(0, 360, 72) + 15):
        foot = np.array([3.3 * math.cos(a), 3.3 * math.sin(a), PH + 0.5])
        ops.append(("add", Displace(Cone(foot, apex + (foot - apex) * 0.08, 0.75, 0.55), bark, 0.2), 0.15))
    fl = Noise3(0.8, seed + 4)
    for k, (ox, oy, hgt, rad) in enumerate([(0, 0, 11.5, 2.0), (1.2, -0.6, 8.5, 1.3), (-1.1, 0.8, 9.0, 1.3), (0.3, 1.3, 7.2, 1.0)]):
        p0 = np.array([ox, oy, PH + 1.0])
        tip = np.array([ox + rng.uniform(-1, 1), oy + rng.uniform(-1, 1), PH + hgt])
        twist = lambda X, Y, Z, kk=k: 0.35 * fl(X + kk * 7, Y, Z * 0.6)
        ops.append(("add", Displace(Cone(p0, tip, rad, config.r_feature(0.35)), twist, 0.4), 0.6))
    for a in np.radians([60, 230]):  # seat logs
        c = np.array([9.0 * math.cos(a), 9.0 * math.sin(a), PH + 1.1])
        d = np.array([-math.sin(a), math.cos(a), 0]) * 4.2
        ops.append(("add", Displace(Cone(c - d, c + d, 1.25), bark, 0.2), 0.0))
    for _ in range(14):
        a, r = rng.uniform(0, 2 * math.pi), rng.uniform(0.5, 3.6)
        ops.append(("add", Sphere((r * math.cos(a), r * math.sin(a), PH + 0.1), rng.uniform(0.45, 0.7)), 0.15))
    f = _mesh(ops, 0.1) ^ box(-S / 2, S / 2, -S / 2, S / 2, PH - 0.3, 40)
    return {"prop": U([plate(), f])}


# ------------------------------------------------------------------ chest
def chest(seed=8):
    L, Wd, H = 11.0, 7.0, 5.0
    z0 = PH
    body = box(-L / 2, L / 2, -Wd / 2, Wd / 2, z0, z0 + H)
    lid = (cyl_x(0, z0 + H, Wd / 2, -L / 2, L / 2) ^ box(-L, L, -Wd, Wd, z0 + H, z0 + H + Wd))
    g = [box(-L, L, -Wd / 2 - 0.2, -Wd / 2 + 0.25, z, z + 0.3) for z in (z0 + 1.6, z0 + 3.3)]
    g += [box(-L, L, Wd / 2 - 0.25, Wd / 2 + 0.2, z, z + 0.3) for z in (z0 + 1.6, z0 + 3.3)]
    g += [box(-L, L, -Wd, Wd, z0 + H - 0.15, z0 + H + 0.15) - box(-L / 2 + 0.6, L / 2 - 0.6, -Wd, Wd, 0, 50)]
    lid_g = [(cyl_x(0, z0 + H, Wd / 2 + 0.2, -L, L) - cyl_x(0, z0 + H, Wd / 2 - 0.25, -L, L)) ^
             box(-L, L, -Wd, Wd, z0 + H + 0.2, 50) ^ (box(-L, L, y - 0.15, y + 0.15, 0, 50).rotate((0, 0, 0))) for y in ()]
    lid_slats = [D(lid, [box(-L, L, -Wd, Wd, 0, 50) ^ (cyl_x(0, z0 + H, Wd / 2 + 1, -L, L) - cyl_x(0, z0 + H, Wd / 2 - 0.25, -L, L))
                         ^ box(-L, L, -Wd, Wd, 0, 50).rotate((a, 0, 0), ) ^ box(-L, L, -0.15, 0.15, 0, 50).rotate((a, 0, 0)).translate((0, 0, 0))
                         for a in ()])]
    shell_ = D(U([body] + lid_slats), g)
    bands = []
    for x in (-L / 2 + 1.6, L / 2 - 1.6):
        bands.append(box(x - 0.6, x + 0.6, -Wd / 2 - 0.35, Wd / 2 + 0.35, z0, z0 + H))
        bands.append((cyl_x(0, z0 + H, Wd / 2 + 0.35, x - 0.6, x + 0.6) ^ box(-L, L, -Wd, Wd, z0 + H, 50)))
    lock = box(-1.1, 1.1, -Wd / 2 - 0.5, -Wd / 2, z0 + H - 2.2, z0 + H + 0.8)
    hole = box(-0.25, 0.25, -Wd / 2 - 1, -Wd / 2 - 0.2, z0 + H - 1.4, z0 + H - 0.4)
    handles = [cyl_x(0, z0 + H - 1.4, 1.1, sx * L / 2 - (0.4 if sx > 0 else 0), sx * L / 2 + (0.4 if sx < 0 else 0)) -
               cyl_x(0, z0 + H - 1.4, 0.55, -L, L) for sx in (-1, 1)]
    feet = [box(sx * L / 2 - (1.2 if sx > 0 else -0.0) - (0 if sx > 0 else 0), sx * L / 2 + (0 if sx > 0 else 1.2) - 0, sy * Wd / 2 - (1.2 if sy > 0 else 0),
                sy * Wd / 2 + (0 if sy > 0 else 1.2), z0 - 0.1, z0 + 0.6) for sx in (-1, 1) for sy in (-1, 1)]
    coins = [cyl(rx, ry, PH - 0.1, 0.8, 0.5, 20) for rx, ry in ((7.5, -6.0), (8.6, -4.4), (-8.0, 6.2), (8.0, 5.0))]
    return {"prop": U([plate(), shell_, lock] + bands + handles + feet + coins) - hole}


# ------------------------------------------------------------------ gravestones
def gravestones(seed=9):
    parts = [plate()]
    def headstone(w, t, h, round_top=True):
        s = box(-w / 2, w / 2, -t / 2, t / 2, 0, h - (w / 2 if round_top else 0))
        if round_top:
            s = s + cyl_y(0, h - w / 2, w / 2, -t / 2, t / 2)
        bi, ii = fdm_pick(0.7, 1.1), fdm_pick(1.2, 1.8)  # border groove: outer and inner inset
        border = (box(-w / 2 + bi, w / 2 - bi, -t / 2 - 0.1, -t / 2 + 0.3, 1.0, h - (w / 2 if round_top else 0)) +
                  (cyl_y(0, h - w / 2, w / 2 - bi, -t / 2 - 0.1, -t / 2 + 0.3) if round_top else Manifold()))
        inner = (box(-w / 2 + ii, w / 2 - ii, -t, t, 1.5, h - (w / 2 if round_top else 0)) +
                 (cyl_y(0, h - w / 2, w / 2 - ii, -t, t) if round_top else Manifold()))
        groove = border - inner
        lines = [box(-w / 2 + 1.8, w / 2 - 1.8, -t / 2 - 0.1, -t / 2 + 0.3, z, z + 0.35) for z in fdm_pick((h * 0.45, h * 0.55, h * 0.65), (h * 0.42, h * 0.62))]
        return D(s, [groove] + lines)
    a = headstone(6.5, fdm_min(1.6, 2.0), 10.5).rotate((-4, 0, 6)).translate((-5.5, 2.0, PH - 0.4))
    b = headstone(5.0, fdm_min(1.4, 2.0), 8.0).rotate((7, 0, -10)).translate((5.5, 3.5, PH - 0.4))
    cross = (box(-0.8, 0.8, -0.8, 0.8, 0, 11.0) + box(-3.2, 3.2, -0.8, 0.8, 6.6, 8.2)).rotate((0, -5, 0)).translate((1.0, -6.5, PH - 0.4))
    cbase = box(-2.2, 2.2, -1.6, 1.6, 0, 1.6).translate((1.0, -6.5, PH - 0.4))
    mound = Manifold.sphere(1.0, config.seg(64)).scale((2.6, 5.0, 1.3)).translate((-5.5, -4.0, PH - 0.3))
    flowers = [Manifold.sphere(fdm_min(0.5, 0.65), 12).translate((x, y, PH + 1.0)) for x, y in ((-5.0, -3.2), (-5.9, -4.6), (-4.9, -5.2))]
    return {"prop": U(parts + [a, b, cross, cbase, mound] + flowers)}


# ------------------------------------------------------------------ signpost
def signpost(seed=10):
    rng = np.random.default_rng(seed)
    post = box(-0.9, 0.9, -0.9, 0.9, PH - 0.2, PH + 24.0)
    if not config.FDM:  # one grain line per face
        post = D(post, [box(-1.0, 1.0, -0.12, 0.12, PH + 1, PH + 23) - box(-0.75, 0.75, -2, 2, 0, 40)])
    cap = Manifold.batch_hull([box(-1.2, 1.2, -1.2, 1.2, PH + 24.0, PH + 24.0 + fdm_min(0.4, 1.0)), box(-0.2, 0.2, -0.2, 0.2, PH + 25.6, PH + 25.7)])
    boards = []
    for z, ang, flip in ((PH + 21.5, 20, 1), (PH + 18.0, 140, -1), (PH + 14.5, 255, 1)):
        L, Hh, t = 9.6, 2.6, fdm_min(0.9, 1.4)
        poly = [(0.0, -Hh / 2), (L - 1.6, -Hh / 2), (L, 0.0), (L - 1.6, Hh / 2), (0.0, Hh / 2)]
        b = prism([(px, pz) for px, pz in poly], -t / 2, t / 2,
                  A=np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float))  # (a, b, e) -> (a, e, b): proper after fix below
        b = b ^ box(-1, L + 1, -t / 2, t / 2, -Hh, Hh)
        # lettering: two engraved lines 0.2 mm deep on each face (resin only; the lands would be < 1 mm in FDM)
        lines = [] if config.FDM else [box(1.4, L - 2.4, y0, y1, zz - 0.12, zz + 0.12) for zz in (-0.5, 0.5)
                                       for y0, y1 in ((-t, -t / 2 + 0.2), (t / 2 - 0.2, t))]
        nails = [cyl_y(0.6, zz, fdm_min(0.3, 0.55), -t / 2 - 0.25, t / 2 + 0.25, 12) for zz in (-0.7, 0.7)]
        b = D(b, lines) + U(nails)
        boards.append(b.translate((0.8, 0, 0)).rotate((0, 0, ang)).translate((0, 0, z)))
    rocks = []
    for k in range(5):
        a = rng.uniform(0, 2 * math.pi)
        c = np.array([2.2 * math.cos(a), 2.2 * math.sin(a), PH])
        pts = c + rng.normal(0, 1, (14, 3)) * np.array([1.0, 1.0, 0.7])
        pts[:, 2] = np.maximum(pts[:, 2], PH - 0.3)
        rocks.append(Manifold.hull_points(pts))
    return {"prop": U([plate(), post, cap] + boards + rocks)}


# ------------------------------------------------------------------ rocks
def rocks(seed=11):
    n1, n2 = Noise3(2.2, seed), Noise3(0.7, seed + 1)
    crag = lambda X, Y, Z: 0.7 * n1(X, Y, Z) + 0.15 * n2(X, Y, Z) - 0.35 * np.abs(n1(X * 1.7, Y * 1.7, Z * 1.7))
    ops = [("add", Displace(Ellipsoid((-2.5, 1.0, PH + 2.5), (6.5, 5.0, 5.0), rot_matrix(0, 8, 20)), crag, 1.2), 0.0),
           ("add", Displace(Ellipsoid((5.0, -3.5, PH + 1.6), (3.8, 3.0, 3.2), rot_matrix(10, 0, -30)), crag, 1.2), 0.4),
           ("add", Displace(Ellipsoid((3.5, 6.0, PH + 0.8), (2.6, 2.2, 2.0)), crag, 1.2), 0.3),
           ("add", Displace(Ellipsoid((-7.0, -6.0, PH + 0.5), (1.6, 1.4, 1.3)), crag, 1.2), 0.3)]
    r = _mesh(ops, 0.12) ^ box(-S / 2, S / 2, -S / 2, S / 2, PH - 0.3, 40)
    return {"prop": U([plate(), r])}


PROPS = {
    "barrels": ("Barrels", (1, 1), barrels),
    "crates": ("Crate Stack", (1, 1), crates),
    "cart": ("Hand Cart", (1, 1), cart),
    "haystack": ("Haystack", (1, 1), haystack),
    "fence": ("Fence Segment", (1, 1), fence),
    "stone_wall": ("Dry-Stone Wall Segment", (1, 1), stone_wall),
    "tree": ("Tree", (1, 1), tree),
    "campfire": ("Campfire", (1, 1), campfire),
    "chest": ("Treasure Chest", (1, 1), chest),
    "gravestones": ("Gravestones", (1, 1), gravestones),
    "signpost": ("Signpost", (1, 1), signpost),
    "rocks": ("Rocks", (1, 1), rocks),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/props.py",
#  "items": [
#   {"id": "village:barrels", "name": "Barrels", "kind": "prop", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/barrels.jpg", "function": "barrels",
#    "tags": {
#     "environment": ["any"]}},
#   {"id": "village:campfire", "name": "Campfire", "kind": "prop", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/campfire.jpg", "function": "campfire",
#    "tags": {
#     "environment": ["any"]}},
#   {"id": "village:cart", "name": "Hand Cart", "kind": "prop", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/cart.jpg", "function": "cart",
#    "tags": {
#     "environment": ["any"]}},
#   {"id": "village:chest", "name": "Treasure Chest", "kind": "prop", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/chest.jpg", "function": "chest",
#    "tags": {
#     "environment": ["any"]}},
#   {"id": "village:crates", "name": "Crate Stack", "kind": "prop", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/crates.jpg", "function": "crates",
#    "tags": {
#     "environment": ["any"]}},
#   {"id": "village:fence", "name": "Fence Segment", "kind": "prop", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/fence.jpg", "function": "fence",
#    "tags": {
#     "environment": ["any"]}},
#   {"id": "village:gravestones", "name": "Gravestones", "kind": "prop", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/gravestones.jpg", "function": "gravestones",
#    "tags": {
#     "environment": ["tomb"]}},
#   {"id": "village:haystack", "name": "Haystack", "kind": "prop", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/haystack.jpg", "function": "haystack",
#    "tags": {
#     "environment": ["any"]}},
#   {"id": "village:rocks", "name": "Rocks", "kind": "prop", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/rocks.jpg", "function": "rocks",
#    "tags": {
#     "environment": ["any"]}},
#   {"id": "village:signpost", "name": "Signpost", "kind": "prop", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/signpost.jpg", "function": "signpost",
#    "tags": {
#     "environment": ["any"]}},
#   {"id": "village:stone_wall", "name": "Dry-Stone Wall Segment", "kind": "prop", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/stone_wall.jpg", "function": "stone_wall",
#    "tags": {
#     "environment": ["any"]}},
#   {"id": "village:tree", "name": "Tree", "kind": "prop", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/tree.jpg", "function": "tree",
#    "tags": {
#     "environment": ["forest"]}}
#  ]}
# ///
