"""Infernal Citadel (#229), batch 2: three towers of the infernal set.

  hell_obelisk           Infernal Obelisk (#236, 1x1): basalt pillar of law on a stepped plinth. Chained figures in high
                         relief on the four faces of the die, claw horns at its corners, four faces of invented marks,
                         glowing cracks down the edges, and a tip that seems to float on a pin hidden among shards.
  hell_summoning_tower   Summoning Tower (#235, 2x2): square devil tower in three prints. Ground floor with a barred
                         binding cell, a library above it, and an open platform with a carved summoning circle between
                         four horned pillars hung with chains. An outside stair climbs three faces to the platform.
  hell_bone_spire        Bone Spire (#233, 2x2): demon tower grown from bone and sinew in four prints. Eight ribs wind up
                         the wall through every storey; a toothed mouth is the door, an eye looks out of the middle
                         level, and cocoons and cages hang from claw arms at the four corners.

Common parts: `lava_plate` (crust plates over glowing cracks), `horn` (curved tapering horn or claw), `flame`,
`glyph` (invented marks), `basalt_face` (columnar basalt relief), `fanged_arch`.

Units mm, Z up, front = -Y. Every piece is centred on its plate.
"""
import math

import numpy as np
from manifold3d import CrossSection, JoinType, Manifold, Mesh
from scipy.spatial import Voronoi

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.capital_civic import bookcase
from village.jungle_ceremonial import skull
from village.steppe_wagons import chain as link_chain
from village.ud_outskirts import shackles
from village.vkit import CLEAR, D, G, T, U, box, cyl, cyl_y, on_face, prism, rod
from village.vkit_arch import arch_cut, springing, voussoirs
from village.vkit_organic import chain as limb

ZG = 2.0                                          # plate top
XZ = [[1, 0, 0], [0, 0, -1], [0, 1, 0]]           # prism map: profile (x, z), extruded towards -Y


# ------------------------------------------------------------------ shared parts
def hull(pts):
    return Manifold.hull_points([tuple(map(float, p)) for p in pts])


def ball(x, y, z, r, s=(1, 1, 1), seg=20):
    return Manifold.sphere(r, config.seg(seg)).scale(s).translate((x, y, z))


def frustum(a, z0, b, z1, x=0.0, y=0.0):
    """Square frustum about (x, y): half-size a at z0, b at z1."""
    return hull([(x + i * h, y + j * h, z) for h, z in ((a, z0), (b, z1)) for i in (-1, 1) for j in (-1, 1)])


def pol(r, deg, z=None):
    a = math.radians(deg)
    p = (r * math.cos(a), r * math.sin(a))
    return p if z is None else p + (z,)


def horn(pts, r0, r1=None, n=9, seg=14):
    """Curved horn through the control points (quadratic or cubic Bezier), tapering from r0 to r1."""
    r1 = r1 or fdm_pick(0.45, 0.6)
    P = np.asarray(pts, float)
    out = []
    for t in np.linspace(0, 1, n):
        q = P
        while len(q) > 1:
            q = q[:-1] * (1 - t) + q[1:] * t
        out.append(q[0])
    return limb(out, list(np.linspace(r0, r1, n)), config.seg(seg))


def chain(p0, p1, sag):
    """Oval-link chain between two points (`steppe_wagons.chain`), with larger links on resin so that every wire is well
    above the 0.6 mm minimum."""
    k = fdm_pick(1.75, 1.15)
    return link_chain(np.divide(p0, k), np.divide(p1, k), sag / k).scale((k, k, k))


def flame(x, y, z, h, r, rng, n=5):
    """Twisting tongues round a tall central one; tips stay at the print minimum."""
    rt = fdm_pick(0.4, 0.55)
    m = [horn([(x, y, z), (x + 0.25 * r, y, z + 0.5 * h), (x - 0.1 * r, y, z + h)], 0.62 * r, rt)]
    for k in range(n):
        a = 360.0 * k / n + rng.uniform(-12, 12)
        q = [np.add((x, y), pol(f * r, a + t)) for f, t in ((0.5, 0), (0.95, 25), (0.6, 60))]
        hh = h * rng.uniform(0.5, 0.75)
        m.append(horn([(*q[0], z), (*q[1], z + 0.5 * hh), (*q[2], z + hh)], 0.42 * r, rt, 7, 12))
    return U(m)


# Invented marks: strokes in a unit cell, x -0.5..0.5, z 0..1
GLYPHS = (
    [((-.5, 1), (0, .55), (.5, 1)), ((0, .55), (0, 0)), ((-.35, .2), (.35, .2))],
    [((-.45, 0), (-.45, 1), (.45, .6), (-.1, .35), (.45, 0))],
    [((0, 0), (0, 1)), ((-.5, .75), (0, .45), (.5, .75)), ((-.5, .3), (0, 0), (.5, .3))],
    [((-.5, 1), (.5, .7), (-.5, .4), (.5, .1)), ((.5, 1), (.5, .7))],
    [((-.5, .5), (0, 1), (.5, .5), (0, 0), (-.5, .5)), ((0, .7), (0, .3))],
    [((-.5, 0), (-.2, 1), (.2, 0), (.5, 1)), ((-.5, .5), (.5, .5))],
    [((-.5, 1), (-.5, .45), (.5, .45), (.5, 1)), ((0, 1), (0, 0)), ((-.3, 0), (.3, 0))],
    [((.45, 1), (-.45, .75), (.45, .5), (-.45, .25), (.1, 0))],
)


def glyph(k, w, h, y0, y1, lw=None):
    """Mark k as a flat solid in the face frame (x, z), thick from y0 to y1, w wide and h tall, foot at z = 0. Marks
    8 to 15 are the first eight mirrored."""
    lw = lw or fdm_pick(0.8, 1.15)
    s = -1 if (k // 8) % 2 else 1
    m = []
    for line in GLYPHS[k % 8]:
        for (xa, za), (xb, zb) in zip(line[:-1], line[1:]):
            m.append(Manifold.batch_hull([cyl_y(s * x * (w - lw), lw / 2 + q * (h - lw), lw / 2, y0, y1, 12)
                                          for x, q in ((xa, za), (xb, zb))]))
    return U(m)


def cells(x0, x1, y0, y1, pitch, rng):
    """Jittered-grid Voronoi cells of a rectangle, as convex polygons."""
    nx, ny = max(2, int(round((x1 - x0) / pitch))), max(2, int(round((y1 - y0) / pitch)))
    px, py = (x1 - x0) / nx, (y1 - y0) / ny
    p = np.array([(x0 + (i + 0.5 + rng.uniform(-0.34, 0.34)) * px, y0 + (j + 0.5 + rng.uniform(-0.34, 0.34)) * py)
                  for i in range(nx) for j in range(ny)])
    n = len(p)
    q = np.vstack([p, p * (-1, 1) + (2 * x0, 0), p * (-1, 1) + (2 * x1, 0), p * (1, -1) + (0, 2 * y0), p * (1, -1) + (0, 2 * y1)])
    v = Voronoi(q)
    return [v.vertices[v.regions[v.point_region[i]]] for i in range(n)]


def lava_plate(hp, rng, pitch=5.4, keep=None):
    """Base plate of dark crust plates over a glowing lava bed: the cracks between the plates are cut 0.8 mm down to
    the bed. keep: solid under the building, where the plates give way to a flat floor."""
    gap = fdm_pick(0.7, 0.9)
    m = [box(-hp, hp, -hp, hp, 0, ZG - 0.8)]
    for c in cells(-hp, hp, -hp, hp, pitch, rng):
        mid = c.mean(axis=0)
        d = np.linalg.norm(c - mid, axis=1).min()
        f = 1.0 - 0.5 * gap / max(d, 1.2)
        # crust plates reach the grid line, so that tiles meet without a trench
        a = mid + (c - mid) * f
        for ax in (0, 1):
            on = np.abs(np.abs(c[:, ax]) - hp) < 1e-6
            a[on, ax] = c[on, ax]
        b = mid + (a - mid) * 0.86
        h = rng.uniform(-0.05, 0.45)
        m.append(hull([(*p, ZG - 0.9) for p in a] + [(*p, ZG - 0.25) for p in a] + [(*p, ZG + h) for p in b]))
    m = U(m)
    if keep is not None:
        m = D(m, [keep ^ box(-hp, hp, -hp, hp, ZG, ZG + 3)]) + (keep ^ box(-hp, hp, -hp, hp, 0, ZG))
    return m


def basalt_face(L, z0, z1, rng, cuts=(), width=(3.0, 4.6), run=(5.0, 11.0)):
    """Face-local relief of columnar basalt: broken columns side by side, each stacked from blocks with slanted ends
    that stand out by different amounts."""
    gap = fdm_pick(0.35, 0.7)
    xs = [-L / 2]
    while xs[-1] < L / 2 - width[0]:
        xs.append(xs[-1] + rng.uniform(*width))
    xs = np.asarray(xs[:-1] + [L / 2]) if L / 2 - xs[-2] < width[1] + 1.5 else np.asarray(xs + [L / 2])
    m = []
    for xa, xb in zip(xs[:-1], xs[1:]):
        z, sl = z0, 0.0
        while z < z1 - 0.5:
            ze = z + rng.uniform(*run)
            if ze > z1 - 3.0:
                ze = z1
            s2 = 0.0 if ze == z1 else rng.uniform(-0.8, 0.8)
            p = rng.choice(fdm_pick((0.2, 0.45, 0.75), (0.4, 0.55, 0.8)))
            g = gap / 2
            m.append(prism([(xa + g, z + g - sl), (xb - g, z + g + sl), (xb - g, ze - g + s2), (xa + g, ze - g - s2)], -0.3, p, A=XZ))
            z, sl = ze, s2
    return D(U(m), list(cuts)) ^ box(-L, L, -3, 3, z0, z1)


def corner_irons(z0, z1):
    """Iron angle on each corner of the square tower, over the ends of the basalt columns, with a rivet every 6 mm."""
    e = fdm_pick(0.9, 1.1)
    m = [box(-W - e, W + e, -W - e, W + e, z0, z1) - box(-W - 2, W + 2, -W + 1.3, W - 1.3, z0 - 1, z1 + 1)
         - box(-W + 1.3, W - 1.3, -W - 2, W + 2, z0 - 1, z1 + 1) - box(-W + 0.5, W - 0.5, -W + 0.5, W - 0.5, z0 - 1, z1 + 1)]
    for z in np.arange(z0 + 3.0, z1 - 1.5, 6.0):
        m += [ball(i * a, j * b, z, 0.6, seg=12) for i in (-1, 1) for j in (-1, 1) for a, b in ((W + e, W - 0.2), (W - 0.2, W + e))]
    return U(m)


def inner_joints(h, z0, z1, rng, skip=()):
    """Cutter: staggered block joints on the four inner faces of a square room of half-size h."""
    g, dep = fdm_pick(0.35, 0.6), 0.35
    m = []
    zs = list(np.arange(z0 + 4.4, z1 - 1.0, 4.4))
    for f in range(4):
        c = [box(-h + 0.4, h - 0.4, h - 0.2, h + dep, z - g / 2, z + g / 2) for z in zs]
        for i, z in enumerate([] if config.FDM else [z0] + zs):     # FDM: courses only
            for x in np.arange(-h + (3.4 if i % 2 else 6.8), h - 1.5, 6.8):
                x += rng.uniform(-0.7, 0.7)
                c.append(box(x - g / 2, x + g / 2, h - 0.2, h + dep, z, min(z + 4.4, z1)))
        m.append(U(c).rotate((0, 0, 90 * f)))
    return D(U(m), list(skip))


def flags(x0, x1, y0, y1, z, rng, pitch=4.6):
    """Cutter: cracked floor slabs, 0.35 mm deep."""
    g = fdm_pick(0.3, 0.6)
    m = []
    for c in cells(x0, x1, y0, y1, pitch, rng):
        for a, b in zip(c, np.roll(c, -1, 0)):
            if np.linalg.norm(b - a) > 0.3 and a[0] + a[1] * 1.7 < b[0] + b[1] * 1.7:
                m.append(rod((*a, z), (*b, z), g / 2 + 0.05, 8))
    return U(m) ^ box(x0, x1, y0, y1, z - 0.35, z + 1)


def fanged_arch(u, z0, w, h, t=T, teeth=(14, 30, 46), L=2.3, ring=2.2):
    """Face-local dress of a pointed doorway: a voussoir ring, block jambs, teeth hanging from both sides of the head
    and two tusks that rise beside the threshold."""
    zs = springing("pointed", z0, w, h)
    m = [voussoirs("pointed", u, z0, w, h, ring=ring, y0=-0.9, y1=0.5, imposts=False)]
    g = fdm_pick(0.35, 0.0)
    for s in (-1, 1):
        n = max(2, int((zs - z0) / 4.2))
        dz = (zs - z0) / n
        for i in range(n):
            wd = ring if i % 2 else ring - 0.5
            m.append(box(*sorted((u + s * w / 2, u + s * (w / 2 + wd))), -0.9 if i % 2 else -0.7, 0.5, z0 + i * dz, z0 + (i + 1) * dz - g + 0.01))
        for i, a in enumerate(teeth):
            q = math.radians(a)
            x, z = u + s * (-w / 2 + w * math.cos(q)), zs + w * math.sin(q)
            ln = L * (1.25 if i == 1 else 0.85)
            tip = fdm_pick(0.3, 0.5)
            m.append(Manifold.batch_hull([ball(x + s * 0.5, -0.1, z + 0.5, 1.0, (0.95, 0.8, 1), 12),
                                          ball(x - s * 0.45 * ln, -0.5, z - ln, tip, seg=10)]))
    return U(m)


# ------------------------------------------------------------------ Infernal Obelisk
def chained_figure(rng, pose=0):
    """Damned soul in high relief on a face (y = 0, outward -Y), kneeling with both arms dragged up by chains; feet at
    z = 0, wrists at z = 12.6, 9.6 mm wide. pose: lean of the head and body."""
    s = (-1, 1)[pose % 2]
    r = fdm_pick(0.75, 0.85)
    hip, chest = (0.3 * s, -1.0, 4.0), (-0.3 * s, -1.6, 8.0)
    m = [Manifold.batch_hull([ball(*hip, 1.45, (1, 0.9, 0.9), 16), ball(*chest, 1.75, (1.05, 0.8, 1), 18)]),
         ball(chest[0] - 0.95, chest[1] - 0.95, 8.4, 0.85, seg=12), ball(chest[0] + 0.95, chest[1] - 0.95, 8.4, 0.85, seg=12)]
    hd = (chest[0] + 0.5 * s, -2.7, 10.5)
    m += [ball(*hd, 1.35, (0.88, 1, 1.12), 18), limb([chest, hd], 0.8, 12)]
    m += [horn([(hd[0] + q * 0.8, -2.6, 11.3), (hd[0] + q * 1.8, -2.4, 11.8), (hd[0] + q * 1.8, -1.6, 13.0)], 0.5, fdm_pick(0.35, 0.5), 5, 10)
          for q in ((-1, 1) if pose >= 2 else ())]
    for q in (-1, 1):
        kn = (q * 2.7, -2.7, 3.2 if q == s else 1.0)
        ft = (q * (2.4 if q == s else 3.0), -1.4 if q != s else -2.4, 0.6)
        m += [limb([(q * 0.8, -1.0, 3.9), kn], [1.1, 0.9], 14), limb([kn, ft], [0.9, r], 14), ball(ft[0], ft[1] - 0.5, 0.5, 0.8, (0.8, 1.3, 0.75), 12)]
        el = (q * 3.5, -1.8, 9.2 + 0.8 * (q == s))
        wr = (q * 4.1, -0.9, 12.2)
        m += [limb([(chest[0] + q * 1.6, -1.6, 9.0), el, wr], [0.95, r, r - 0.1], 14), ball(wr[0], wr[1], wr[2] + 0.8, 0.8, seg=12)]
        m.append(rod((wr[0] - 0.1, wr[1], wr[2] - 0.5), (wr[0], wr[1] + 0.1, wr[2] + 0.2), 1.05, 14))
        m.append(U([ball(wr[0] + q * 0.12 * i, -0.35, wr[2] + 1.8 + 1.35 * i, 0.95, ((0.6, 0.9, 1.05) if i % 2 else (1.0, 0.75, 1.0)), 12) for i in range(3)]))
    # chain across the waist, over the thighs
    m += [ball(-3.6 + 1.2 * i, -1.9 - 0.75 * math.sin(math.pi * i / 6), 5.0 - 0.5 * math.sin(math.pi * i / 6), 0.8,
               ((1.1, 0.8, 0.6) if i % 2 else (0.95, 0.8, 1.0)), 12) for i in range(7)]
    return U(m)


def obelisk(seed=236):
    rng = np.random.default_rng(seed)
    hp = G / 2 - 0.2
    zd, zc, zs, zt = 6.4, 24.0, 27.0, 73.0           # die foot, cornice foot, shaft foot, shaft head
    hd, h0, h1 = 7.2, 6.3, 3.9                         # half-sizes: die, shaft foot, shaft head
    m = [frustum(11.0, 0.5, 10.6, 4.8), frustum(10.1, 4.7, 9.7, zd), box(-hd, hd, -hd, hd, zd - 0.1, zc + 0.1),
         frustum(hd, zc - 1.6, hd + 1.7, zc + 0.2), frustum(hd + 1.7, zc + 0.19, hd + 1.7, zc + 1.4), frustum(hd + 1.0, zc + 1.3, h0 - 0.2, zs + 0.6)]
    shaft = frustum(h0, zs - 1.0, h1, zt) ^ frustum(math.sqrt(2) * (h0 - 0.5), zs - 1.0, math.sqrt(2) * (h1 - 0.5), zt).rotate((0, 0, 45))   # edges cut back 1 mm
    cut, add = [], []
    lean = math.degrees(math.atan((h0 - h1) / (zt - zs + 1.0)))
    half = lambda z: h0 + (h1 - h0) * (z - zs + 1.0) / (zt - zs + 1.0)
    for f in range(4):
        ro = lambda q: q.rotate((0, 0, 90 * f))
        lay = lambda q: ro(q.rotate((-lean, 0, 0)).translate((0, -h0, zs - 1.0)))      # face frame of the shaft
        z = 3.4
        for k in range(5):                             # five sunk panels, each with a raised mark
            h = 7.8 - 0.55 * k
            b = half(zs - 1.0 + z + h) - 1.9
            a = half(zs - 1.0 + z) - 1.9
            if not config.FDM:                         # FDM: the marks stand proud of the plain face
                cut.append(lay(prism([(-a, z), (a, z), (b, z + h), (0, z + h + 0.9), (-b, z + h)], -0.7, 2.0, A=XZ)))
            add.append(lay(glyph(5 * f + 3 * k, 2 * b - 0.8, h - 1.2, fdm_pick(-0.1, -0.65), 0.8, fdm_pick(0.85, 1.45)).translate((0, 0, z + 0.75))))
            z += h + 1.75
        add.append(ro(chained_figure(rng, f).translate((0, -hd + 0.15, zd))))
        # fangs under the cornice, between the chains
        for x in (-5.9, -2.0, 0.0, 2.0, 5.9):
            ln = 2.6 if x else 3.6
            add.append(ro(Manifold.batch_hull([ball(x, -hd - 0.4, zc - 0.7, 0.95, seg=12), ball(x, -hd - 0.15, zc - 0.7 - ln, fdm_pick(0.35, 0.5), seg=10)])))
        # skulls along the lower step
        for x in (-5.2, 0.0, 5.2):
            add.append(ro(skull(x, -10.9, 3.75, 2.7)))
        for x in np.linspace(-7.6, 7.6, 7):             # rivets on the cornice band
            add.append(ro(ball(x, -hd - 1.7, zc + 0.8, 0.55, (1, 0.8, 1), 12)))
        # claw horns on the plinth corners, clasping the die and flaring past the cornice
        c = ro(horn([(10.3, -10.3, 2.4), (11.6, -11.6, 11.0), (7.4, -7.4, 20.0), (10.8, -10.8, 28.5)], 1.75, fdm_pick(0.45, 0.6), 14))
        add.append(c)
        add += [ro(limb([(9.0, -11.0, 3.2), (10.9, -11.9, 2.0)], [1.1, 0.7], 12)), ro(limb([(11.0, -9.0, 3.2), (11.9, -10.9, 2.0)], [1.1, 0.7], 12))]
    # glowing cracks: jagged clefts down the shaft edges, with side branches between the panels
    rc = fdm_pick(0.42, 0.5)
    for f in range(4):                                 # clefts that climb the die on both sides of the figure
        for q in (-1, 1):
            p, z = [], zd + 0.4
            while z < zc - 6.5:
                p.append((q * (hd - 1.3 - 1.3 * (len(p) % 2) - rng.uniform(0, 0.5)), -hd, z))
                z += rng.uniform(1.5, 2.6)
            p2 = [p[len(p) // 2], np.add(p[len(p) // 2], (-q * 2.0, 0, 1.6)), np.add(p[len(p) // 2], (-q * 2.6, 0, 3.4))]
            cut.append(U([Manifold.batch_hull([ball(*a, rc, seg=8), ball(*b, rc, seg=8)]) for l in (p, p2) for a, b in zip(l[:-1], l[1:])]).rotate((0, 0, 90 * f)))
    for f in range(4):
        z, pts, q = zs + 1.5 + 2 * f, [], 1
        while z < zt - 4 - 3 * (f % 2):                # zigzag down the middle of the cut-back edge
            h, e = half(z) - 0.5, q * rng.uniform(0.12, 0.28)
            pts.append((h + e, -h + e, z))
            z += rng.uniform(1.5, 2.8)
            q = -q
        c = [Manifold.batch_hull([ball(*a, rc, seg=10), ball(*b, rc, seg=10)]) for a, b in zip(pts[:-1], pts[1:])]
        if config.FDM:                                 # FDM: a line of long gashes instead of one fine crack
            c = [ball(half(z) - 0.3, -half(z) + 0.3, z, 0.75, (1, 1, 2.4), 12) for z in np.arange(zs + 4 + f, zt - 5, 7.4)]
        cut.append(U(c).rotate((0, 0, 90 * f)))
    m = D(U(m + [shaft]), cut)
    # shattered head, hidden pin, drifting shards and the floating tip
    for f in range(4):
        t = 1.4 + 1.6 * rng.uniform(0.2, 1)
        add.append(hull([(h1 - 0.15, -h1 + 0.15, zt - 0.5), (h1 - 2.9, -h1 + 0.15, zt - 0.5), (h1 - 0.15, -h1 + 2.9, zt - 0.5),
                         (h1 - 2.2, -h1 + 2.2, zt - 0.5), (h1 - 0.7, -h1 + 0.6, zt + t), (h1 - 1.4, -h1 + 0.7, zt + t - 0.3), (h1 - 0.8, -h1 + 1.5, zt + t - 0.4)]).rotate((0, 0, 90 * f)))
        x, y = pol(1.7, 90 * f + 20)
        zz = zt + 2.4 + 0.9 * f
        o = hull([(1.5, 0, 0), (-1.4, 0.2, 0.1), (0, 1.2, 0), (0.1, -1.2, 0), (0.2, 0, 1.7), (0, 0.1, -1.6)])
        add.append(o.rotate((15, 20, 70 * f)).translate((x, y, zz)))
    add.append(cyl(0, 0, zt - 1.0, fdm_pick(1.05, 1.2), 9.0, 16))
    zq = zt + 5.0
    tip = U([frustum(0.9, zq, 4.0, zq + 4.4), frustum(4.0, zq + 4.39, 0.55, zq + 19.0)])
    tip = tip + frustum(4.0, zq + 4.39, 4.0, zq + 5.6)
    for f in range(4):
        tl = math.degrees(math.atan(3.45 / 14.6))
        tip = tip if config.FDM else tip - glyph((0, 2, 8, 6)[f], 3.0, 4.4, -0.4, 1.0, fdm_pick(0.6, 0.75)).rotate((-tl, 0, 0)).translate((0, -4.0 + 3.45 / 14.6 * 2.6, zq + 4.4 + 2.6)).rotate((0, 0, 90 * f))
    add.append(tip)
    keep = frustum(11.0, 0.0, 11.0, 5.0)
    m = U([lava_plate(hp, rng, fdm_pick(4.2, 7.0), keep), m] + add) ^ box(-hp, hp, -hp, hp, 0, 200)
    return {"obelisk": m}


# ------------------------------------------------------------------ Summoning Tower
W, WI = 15.0, 15.0 - T                    # half-size of the walls, outside and inside
Z1, Z2 = 34.4, 70.4                       # seams: ground floor / library / platform
FL = 3.6                                  # floor top above its seam
LIP = 1.6
SW = 7.9                                  # reach of the stair from the wall


def sq_ring(a, b, z0, z1):
    return box(-a, a, -a, a, z0, z1) - box(-b, b, -b, b, z0 - 1, z1 + 1)


def sq_lip(z):
    """Ledge with a 45-degree underside round the inside of the wall top z, and the locating lip on it."""
    led = sq_ring(WI + 0.3, WI - LIP, z - 0.8 - LIP, z) - frustum(WI, z - 0.8 - LIP - 0.001, WI - LIP, z - 0.8)
    return led + sq_ring(WI, WI - LIP, z - 0.01, z + 1.8)


def sq_groove(z):
    return sq_ring(WI + CLEAR, WI - LIP - CLEAR, z - 1, z + 2.1)


def corbel_step(a0, a1, zt, run):
    """One step on a corbel: tread zt from a0 to a1 along the wall, underside rising outward at 45 degrees. Built for the
    back wall (`run` "x") or the left wall ("y")."""
    p = [(W - 0.3, zt), (W + SW, zt), (W + SW, zt - 2.4), (W - 0.3, zt - 2.4 - SW - 0.3)]
    if run == "x":
        return prism(p, a0, a1)
    return prism(p, a0, a1).rotate((0, 0, 90))         # back wall -> left wall: x -> y


def stair_solids():
    """Outside stair: solid flight up the right wall, corbelled flights along the back and up the left wall."""
    m = []
    zt = ZG
    y = -15.3
    for i in range(11):                                # flight A, solid
        zt += 2.4
        m.append(box(W - 0.3, W + SW, y + 2.8 * i, W + 0.6, ZG - 0.5, zt))
    zt += 2.4                                          # 30.8: corner pier
    m.append(box(W - 0.3, W + SW, W - 0.2, W + SW, ZG - 0.5, zt))
    x = 15.2
    for w in (2.8, 2.8, 11.2, 3.3, 3.3, 3.3, 3.3):      # flight B; the third is the library landing at 38
        zt += 2.4
        m.append(corbel_step(x - w, x + 0.05, zt, "x"))
        x -= w
    zt = 50.0                                          # corner landing on a claw-like corbel
    s, e = W + SW, W - 0.3
    m.append(hull([(-a, b, z) for a in (e, s) for b in (e, s) for z in (zt - 2.4, zt)] + [(-e, e, zt - 14.4), (-e, W + 1, zt - 14.0), (-W - 1, e, zt - 14.0)]))
    y = 17.6
    for i in range(10):                                # flight C; the last is the platform landing at 74
        w = 2.6 if i < 9 else 9.2
        zt += 2.4
        m.append(corbel_step(y - w, y + 0.05, zt, "y"))
        y -= w
    return U(m)


def stair_dress(rng):
    """Dress of the stair by piece: claw ribs under the corbels, nosings' posts and chains, arches in the solid flight."""
    lo, mid, top = [], [], []
    pr = fdm_pick(0.6, 0.8)

    def post(x, y, z, h=5.2):
        q = pr + 0.35
        return U([cyl(x, y, z - 0.4, pr, h + 0.4, 12), frustum(q, z + h - 1.2, q, z + h - 0.2, x, y), frustum(q, z + h - 0.21, fdm_pick(0.35, 0.5), z + h + 1.5, x, y)])

    pts = [(W + SW - 1.1, -15.3 + 2.8 * (i + 0.5), ZG + 2.4 * (i + 1)) for i in (0, 3, 6, 9)] + [(W + SW - 1.1, W + SW - 1.1, 30.8)]
    lo += [post(*p) for p in pts] + [chain(np.add(p, (0, 0, 4.4)), np.add(q, (0, 0, 4.4)), 0.9) for p, q in zip(pts[:-1], pts[1:])]
    yo = W + SW - 1.1
    pts = [(8.6, yo, 38.0), (-0.6, yo, 38.0), (-3.25 - 3.3 * 1.5 - 1.6, yo, 45.2), (-W - SW + 1.1, yo, 50.0)]
    mid += [post(*p) for p in pts] + [chain(np.add(p, (0, 0, 4.4)), np.add(q, (0, 0, 4.4)), 0.9) for p, q in zip(pts[:-1], pts[1:])]
    pts = [(-yo, 17.6 - 2.6 * (i + 0.5), 50.0 + 2.4 * (i + 1)) for i in (0, 3, 6)]
    mid += [post(*p) for p in pts] + [chain(np.add(p, (0, 0, 4.4)), np.add(q, (0, 0, 4.4)), 0.9) for p, q in zip(pts[:-1], pts[1:])]
    pts = [(-yo, -6.8, 74.0), (-yo, -14.0, 74.0)]
    top += [post(*p) for p in pts] + [chain(np.add(pts[0], (0, 0, 4.4)), np.add(pts[1], (0, 0, 4.4)), 0.9)]
    # claw ribs under the corbels (above the seam they belong to the library)
    def rib(a, zt, face):
        c = horn([(a, W - 0.4, zt - 12.6), (a, W + 2.6, zt - 9.6), (a, W + SW - 0.4, zt - 5.6), (a, W + SW - 0.6, zt - 2.6)], 1.15, 0.7, 7, 12)
        return c if face == "x" else c.rotate((0, 0, 90))
    mid += [rib(-3.25, 40.4 + 7.6, "x"), rib(-9.9, 45.2 + 2.4, "x")]
    mid += [rib(17.6 - 2.6 * (i + 0.5), 50.0 + 2.4 * (i + 1), "y") for i in (1, 3, 5, 7)] + [rib(-10.2, 72.4, "y")]
    return lo, mid, top


def horned_mask(s=1.0):
    """Devil mask in relief on a face (y = 0, outward -Y), centred on the bridge of the nose: horns, brow, tusks."""
    m = [ball(0, 0.2, -0.6, 3.2, (0.85, 0.75, 1.1), 28), Manifold.batch_hull([ball(0, -1.2, -2.6, 1.6, seg=16), ball(0, -1.2, -4.6, 0.9, seg=14)]),
         Manifold.batch_hull([ball(0, -2.3, 0.6, 0.6, seg=12), ball(0, -3.0, -1.4, 0.75, seg=12)])]
    for q in (-1, 1):
        m += [Manifold.batch_hull([ball(q * 0.4, -2.3, 0.6, 0.65, seg=12), ball(q * 2.6, -1.5, 1.9, 0.7, seg=12)]),
              horn([(q * 1.7, -0.7, 2.0), (q * 4.8, -1.4, 2.6), (q * 5.4, -1.0, 6.4)], 1.2, fdm_pick(0.45, 0.6)),
              horn([(q * 0.9, -2.0, -3.5), (q * 1.6, -2.9, -3.3), (q * 1.5, -2.7, -1.7)], 0.55, fdm_pick(0.35, 0.5), 5, 10),
              Manifold.batch_hull([ball(q * 2.2, -0.6, -0.8, 0.8, seg=12), ball(q * 4.4, -0.2, 0.6, 0.45, seg=10)])]
    cut = [ball(q * 1.25, -2.35, -0.05, 0.62, (1.3, 1, 0.7), 12) for q in (-1, 1)]
    return D(U(m), cut).scale((s, s, s))


def sconce(x, y, z, ang, rng):
    """Wall torch: claw bracket and flame; wall behind at +Y before the turn."""
    b = [horn([(0, 0.3, -2.6), (0, -2.0, -2.4), (0, -1.9, 0)], 0.75, 0.6, 6, 12), cyl(0, -1.9, -0.6, 0.7, 1.4, 16, 1.25)]
    return (U(b) + flame(0, -1.9, 0.7, 3.4, 1.0, rng, 4)).rotate((0, 0, ang)).translate((x, y, z))


def cell(rng):
    """Binding cell in the back half of the ground floor: a barred screen with a hinged gate, wall shackles, a carved
    binding ring in the floor and what is left of the last guest. Returns (solids, cutters)."""
    y, r = 1.6, fdm_pick(0.5, 0.65)
    zt = ZG + 22.0
    m = [box(-WI - 0.2, WI + 0.2, y - 0.75, y + 0.75, z - 0.7, z + 0.7) for z in (ZG + 0.8, ZG + 11.0, zt)]
    for i, x in enumerate(np.arange(-11.2, 11.3, 2.24)):
        m += [cyl(x, y, ZG, r, zt - ZG, 12), cyl(x, y, zt + 0.5, r + 0.25, 2.6, 12, fdm_pick(0.35, 0.55))]
    m += [box(x - 0.8, x + 0.8, y - 1.05, y + 1.05, ZG, zt + 0.7) for x in (-3.36, 5.6)]         # gate posts
    m += [box(3.0, 5.4, y - 1.2, y + 1.0, ZG + 9.4, ZG + 12.6)]                                     # lock case
    m += [box(-4.6, -2.0, y - 1.05, y + 1.0, z - 0.9, z + 0.9) for z in (ZG + 4.5, ZG + 17.0)]       # hinges
    m += [shackles(-6.2, WI + 0.1, ZG + 17.5, 7.0), shackles(6.2, WI + 0.1, ZG + 17.5, 7.0)]
    m += [skull(-9.6, 9.6, ZG + 1.3, 3.2, 35.0), limb([(-10.6, 5.2, ZG + 0.5), (-7.2, 6.6, ZG + 0.5)], 0.6, 12), limb([(-10.2, 6.8, ZG + 0.6), (-8.0, 4.6, ZG + 0.6)], 0.6, 12)]
    lw = fdm_pick(0.6, 0.8)
    c = [cyl(1.5, 7.2, ZG - 0.45, q + lw / 2, 1, 48) - cyl(1.5, 7.2, ZG - 1, q - lw / 2, 3, 48) for q in (4.4, 2.8)]
    c += [box(-0.4, 0.4, 3.0, 4.2, ZG - 0.45, ZG + 1).rotate((0, 0, 45 * k)).translate((1.5, 7.2, 0)) for k in range(8)]
    return m, c


def marks_row(L, n, k0, z, w, h, proud=0.55):
    return U([glyph(k0 + i, w, h, -proud, 0.4).translate((x, 0, z)) for i, x in enumerate(np.linspace(-L / 2, L / 2, n))])


def tower_ground(rng, stair, dress):
    w = 2 * W
    walls = box(-W, W, -W, W, 0, Z1) - box(-WI, WI, -WI, WI, ZG, Z1 + 1)
    door = arch_cut("pointed", 0, ZG, 10.0, 30.0)
    m = [lava_plate(G - 0.2, rng, 5.6, box(-W - 0.8, W + SW, -W - 0.8, W + 0.8, 0, 10) + box(W - 1, W + SW, W - 1, W + SW, 0, 10)), walls, sq_lip(Z1)]
    m += [frustum(W + 1.3, 0.5, W + 1.3, ZG + 2.2) - box(-W + 1, W - 1, -W + 1, W - 1, -1, 9), frustum(W + 1.3, ZG + 2.19, W, ZG + 3.5) - box(-W + 1, W - 1, -W + 1, W - 1, -1, 9)]
    door_f = on_face(door, "front", w, w)
    faces = [on_face(basalt_face(w, ZG + 3.0, Z1, rng), f, w, w) for f in ("front", "left", "back")]
    m += [stair ^ box(-30, 30, -30, 30, 0, Z1)]
    # right side: the solid flight is faced like the walls, with two sunken arches holding skulls
    side = basalt_face(W + SW + 15.3, ZG, 30.8, rng).rotate((0, 0, 90)).translate((W + SW - 0.02, (W + SW - 15.3) / 2, 0))
    clip = U([box(0, 30, -15.3 + 2.8 * i, 30, 0, ZG + 2.4 * (i + 1) - 0.5) for i in range(11)] + [box(0, 30, W, 30, 0, 30.3)])
    pier = basalt_face(SW + 0.6, ZG, 30.3, rng).rotate((0, 0, 180)).translate((W + SW / 2, W + SW - 0.02, 0))
    m += [(side ^ clip), pier]
    m.append(on_face(basalt_face(w, ZG, Z1, rng), "right", w, w))
    m = U(m)
    # arched recesses in the stair wall
    niches, fill = [], []
    for y, h in ((3.0, 11.0), (10.6, 17.5), (18.9, 23.5)):
        c = arch_cut("pointed", 0, ZG + 2.0, 4.6, h, 4.0).translate((0, -0.8, 0)) ^ box(-9, 9, -3, 2.6, 0, 60)
        put = lambda q: q.rotate((0, 0, 90)).translate((W + SW, y, 0))
        niches.append(put(c))
        fill += [put(voussoirs("pointed", 0, ZG + 2.0, 4.6, h, ring=1.2, y0=-1.0, y1=0.4, imposts=False, key=False)), put(box(-3.4, 3.4, -1.3, 1.5, ZG + 1.0, ZG + 2.2))]
        for k in range(int((h - 2.5) // 4.6)):
            fill.append(put(skull(0, 1.3, ZG + 4.2 + 4.6 * k, 3.5)))
            fill.append(put(box(-2.5, 2.5, 0.2, 2.8, ZG + 6.4 + 4.6 * k - 0.5, ZG + 6.4 + 4.6 * k + 0.4)))
    # the shell and its faces, then cut the door and joints
    cs, cc = cell(rng)
    cut = [door_f + box(-5.0, 5.0, -W - 2.5, -W, ZG, ZG + 21.34), inner_joints(WI, ZG, Z1 - 2.6, rng), flags(-WI + 0.1, WI - 0.1, -WI + 0.1, 0.4, ZG, rng)] + cc + niches
    m = D(U([m] + faces), cut)
    add = [on_face(fanged_arch(0, ZG, 10.0, 30.0) ^ box(-20, 20, -5, 5, 0, Z1), "front", w, w), corner_irons(ZG, Z1)] + cs + fill + dress
    # claw buttresses beside the door and up the left wall
    for f, xs in (("front", (-11.0, 11.0)), ("left", (-11.0, 0.0, 11.0))):
        for x in xs:
            b = [horn([(x, -6.6, ZG - 0.6), (x, -6.2, 12.0), (x, -0.6, 20.0), (x, -2.6, 33.2)], 1.9, fdm_pick(0.5, 0.65), 13, 16)]
            b += [horn([(x + q * 0.8, -6.0, ZG + 1.4), (x + q * 2.2, -8.0, ZG + 2.0), (x + q * 2.0, -8.6, ZG - 0.3)], 0.95, 0.55, 5, 12) for q in (-1, 1)]
            b += [hull([(x + q, yy, zz) for q in (-0.8, 0.8) for yy, zz in ((0.2, ZG), (-6.0, ZG), (-5.0, 9.0), (0.2, 21.0))])]
            add.append(on_face(U(b), f, w, w))
    for f, x in (("left", -5.5), ("left", 5.5), ("back", 6.5), ("back", -1.0)):
        nz = 5 if f == "left" else 4
        for k in range(nz):
            z = ZG + 6.0 + 5.4 * k
            if f == "back" and z > 17 and x < 0:
                continue
            add.append(on_face(glyph(int(3 * k + 5 + x), 3.0, 4.0, -1.35, 0.3).translate((x, 0, z)), f, w, w))
    # entrance hall: sconces and a brazier-lectern corner
    add += [sconce(-WI, -6.0, ZG + 17.0, 90.0, rng), sconce(WI, -6.0, ZG + 17.0, -90.0, rng)]
    add += [sconce(-8.8, -WI, ZG + 17.0, 180.0, rng), sconce(8.8, -WI, ZG + 17.0, 180.0, rng)]
    # tusks at the threshold
    add += [horn([(q * 8.0, -W - 3.4, ZG - 0.4), (q * 8.6, -W - 5.4, 6.0), (q * 6.6, -W - 4.0, 10.5)], 1.35, fdm_pick(0.45, 0.6)) for q in (-1, 1)]
    hp = G - 0.2
    return U([m] + add) ^ box(-hp, hp, -hp, hp, 0, 200)


def lectern(x, y, z, ang):
    """Bone-footed lectern with an open book."""
    b = [cyl(0, 0, z - 0.1, 2.2, 0.9, 24, 1.6), limb([(0, 0, z), (0.3, 0, z + 3.0), (-0.2, 0, z + 6.6)], [1.0, 0.75, 1.0], 14)]
    top = U([box(-3.0, 3.0, -2.0, 2.0, -0.5, 0.6), box(-2.7, -0.15, -1.7, 1.7, 0.5, 1.3), box(0.15, 2.7, -1.7, 1.7, 0.5, 1.3), box(-0.3, 0.3, -1.7, 1.7, 0.5, 0.95)])
    if not config.FDM:
        top = D(top, [box(q + 0.5, q + 2.0, v, v + 0.25, 1.1, 2) for q in (-2.6, 0.2) for v in (-1.0, -0.4, 0.2, 0.8)])
    return U(b + [top.rotate((25, 0, 0)).translate((0, 0, z + 7.0))]).rotate((0, 0, ang)).translate((x, y, 0))


def tower_library(rng, stair, dress):
    w, zf = 2 * W, Z1 + FL
    m = [box(-W, W, -W, W, Z1, Z2) - box(-WI, WI, -WI, WI, zf, Z2 + 1), sq_lip(Z2)]
    # string course under the front window, then broken columns
    m += [on_face(basalt_face(w, Z1, Z2, rng), f, w, w) for f in ("front", "right", "left", "back")]
    m += [stair ^ box(-30, 30, -30, 30, Z1, Z2)]
    door = on_face(arch_cut("pointed", -4.0, zf, 10.0, 30.0), "back", w, w) + box(-1.0, 9.0, W, W + 3.0, zf, zf + 21.34)
    win = on_face(arch_cut("pointed", 0, 48.0, 9.0, 18.0), "front", w, w)
    lan = [on_face(arch_cut("pointed", x, 45.0, 3.6, 19.0), "right", w, w) for x in (-7.0, 0.0, 7.0)]
    cut = [sq_groove(Z1), door, win, Manifold() if config.FDM else inner_joints(WI, zf, Z2 - 2.6, rng), flags(-WI + 0.1, WI - 0.1, -WI + 0.1, WI - 0.1, zf, rng, 5.0)] + lan
    m = D(U(m), cut)
    add = [on_face(fanged_arch(-4.0, zf, 10.0, 30.0, L=2.0, ring=1.9), "back", w, w), corner_irons(Z1, Z2)]
    # front window: tracery of a forked flame, voussoirs, sill with teeth, mask below
    r = fdm_pick(0.55, 0.7)
    tr = [rod((0, 1.2, 47.8), (0, 1.2, 65.5), r + 0.1, 14)]
    for q in (-1, 1):
        tr += [horn([(0, 1.2, 51.5), (q * 4.4, 1.2, 54.0), (q * 1.0, 1.2, 60.5), (q * 3.4, 1.2, 62.4)], r, r, 9, 12),
               horn([(0, 1.2, 50.2), (q * 2.8, 1.2, 50.0), (q * 4.8, 1.2, 53.0)], r, r, 6, 12)]
    add += [on_face(U(tr + [voussoirs("pointed", 0, 48.0, 9.0, 18.0, ring=2.0, y0=-1.0, y1=0.5, imposts=False),
                            hull([(q * a, yy, zz) for q in (-1, 1) for a, yy, zz in ((6.8, -1.9, 48.0), (6.8, 0.3, 48.0), (6.8, 0.3, 45.6), (6.8, -1.9, 47.0))]) - box(-9, 9, 0.29, 9, 40, 60)]
                       + [box(*sorted((q * 4.5, q * 6.4)), -0.9, 0.4, 47.9, springing("pointed", 48.0, 9.0, 18.0) + 0.05) for q in (-1, 1)]), "front", w, w)]
    add.append(on_face(horned_mask(0.92).translate((0, -0.5, 40.9)), "front", w, w))
    for q in (-1, 1):                                  # chains from the mask's sides to iron rings at the corners
        add.append(on_face(U([ball(q * (5.6 + 1.25 * i), -0.75, 41.4 + 2.4 * (i / 5) ** 2, 0.95, ((1.1, 0.75, 0.6) if i % 2 else (0.95, 0.75, 1.0)), 12) for i in range(6)]
                             + [cyl_y(q * 12.6, 44.6, 1.9, -1.4, 0.2, 24) - cyl_y(q * 12.6, 44.6, 0.75, -3, 0.0, 16)]), "front", w, w))
        for k in range(4):
            add.append(on_face(glyph(4 * (q > 0) + k + 2, 3.0, 4.0, -1.35, 0.3).translate((q * 10.4, 0, 48.4 + 5.4 * k)), "front", w, w))
    # right wall: three lancets with hoods and a frieze
    for x in (-7.0, 0.0, 7.0):
        add.append(on_face(U([voussoirs("pointed", x, 45.0, 3.6, 19.0, ring=1.2, y0=-1.0, y1=0.4, imposts=False, key=False),
                              box(x - 3.0, x + 3.0, -1.6, 0.4, 43.9, 45.05), rod((x, 1.2, 44.9), (x, 1.2, 63.6), r, 12)]
                             + [box(*sorted((x + q * 1.8, x + q * 2.9)), -0.9, 0.4, 45.0, 61.0) for q in (-1, 1)]), "right", w, w))
    add.append(on_face(marks_row(21.0, 6, 1, 37.8, 3.0, 4.2, 1.35), "right", w, w))
    # left wall under the upper flight: marks; back wall above the landing: marks
    add.append(on_face(U([glyph(k + 3, 3.0, 4.2, -1.35, 0.3).translate((x, 0, z)) for k, (x, z) in enumerate(((-3.0, 37.2), (2.0, 37.2), (7.0, 37.2), (7.0, 43.4), (12.0, 37.2), (12.0, 43.4), (12.0, 49.6), (7.0, 49.6)))]), "left", w, w))
    add.append(on_face(U([glyph(k + 1, 3.0, 4.2, -1.35, 0.3).translate((x, 0, z)) for k, (x, z) in enumerate(((5.0, 53.0), (10.6, 56.0), (5.0, 59.4), (10.6, 62.4), (-12.6, 45.0), (-12.6, 51.4), (-12.6, 57.8)))]), "back", w, w))
    for f, us in (("front", np.arange(-13.2, 13.3, 2.4)), ("right", np.arange(-13.2, 13.3, 2.4)), ("back", np.arange(-13.2, 13.3, 2.4))):      # teeth under the cornice
        add.append(on_face(U([Manifold.batch_hull([ball(u, -0.5, Z2 - 0.9, 0.95, (1, 0.9, 0.9), 12), ball(u, -0.6, Z2 - (3.4 if i % 2 else 2.6), fdm_pick(0.35, 0.5), seg=10)])
                              for i, u in enumerate(us) if not (abs(u) < 3.5 and f == "front") and not (abs(u + 4) < 3.5 and f == "back")]), f, w, w))
    # shelves hang 3.6 mm above the floor, so that a figure's base slides under them
    zb = zf + 3.6
    bc = lambda a, b, h, n: bookcase(a, b, WI + 0.1, zb, h, +1, 2.6, n, rng)
    add += [bc(-11.4, 11.4, 22.0, 4).rotate((0, 0, 90))]                                       # left wall
    add += [bc(-12.2, -5.6, 18.0, 3).rotate((0, 0, 180)), bc(5.6, 12.2, 18.0, 3).rotate((0, 0, 180))]     # beside the window
    add += [bc(-12.2, -3.2, 22.0, 4)]                                                            # beside the door
    add += [lectern(0.0, -8.6, zf, 180.0), skull(9.6, -8.0, zf + 1.4, 3.2, 30.0), box(8.2, 11.4, 5.8, 9.4, zf - 0.1, zf + 1.3), box(8.6, 11.2, 6.2, 9.0, zf + 1.2, zf + 2.5).rotate((0, 0, 0)),
            box(8.4, 10.8, 6.0, 9.2, zf + 2.4, zf + 3.5)]
    hp = G - 0.2
    return U([m] + add + dress) ^ box(-hp, hp, -hp, hp, Z1, 200)


PX = 12.9                                 # pillar centres on the platform


def summoning_circle(z):
    """Cutter: two rings, a seven-pointed star, marks between the rings and an eye in the middle, 0.5 mm deep."""
    lw = fdm_pick(0.65, 0.75)
    ring = lambda r, w: cyl(0, 0, z - 0.5, r + w / 2, 1.5, config.seg(96)) - cyl(0, 0, z - 1, r - w / 2, 3, config.seg(96))
    ri = fdm_pick(7.3, 8.0)                             # FDM: clear of the star, so no small islands stay between them
    m = [ring(10.2, lw), ring(ri, lw), ring(2.6, lw)]
    p = [pol(7.3, 90 + 360 * k / 7) for k in range(7)]
    star = [Manifold.batch_hull([cyl(*p[k], z - 0.5, lw / 2, 1.5, 12), cyl(*p[(k + 2) % 7], z - 0.5, lw / 2, 1.5, 12)]) for k in range(7)]
    m.append(U(star) - cyl(0, 0, z - 1, 2.6, 3, 48))
    m += [cyl(*q, z - 0.5, fdm_pick(0.95, 1.4), 1.5, 24) for q in p]          # a round cup at each point of the star
    m.append(cyl(0, 0, z - 0.5, 1.2, 1.5, 32) if config.FDM else (cyl(0, -1.4, z - 0.5, 2.2, 1.5, 32) ^ cyl(0, 1.4, z - 0.5, 2.2, 1.5, 32)) - cyl(0, 0, z - 1, 0.4, 3, 12))
    for k in range(7):                                 # bars, forks and paired dots in turn, midway between the points
        if k in (0, 3, 6) or config.FDM:
            g = box(-0.45, 0.45, ri, 10.2, z - 0.5, z + 1)
        elif k % 2:
            g = U([cyl(q * 0.95, 8.75, z - 0.5, 0.5, 1.5, 16) for q in (-1, 1)])
        else:
            g = box(-0.45, 0.45, 7.3, 9.0, z - 0.5, z + 1) + box(-1.4, 1.4, 8.4, 9.25, z - 0.5, z + 1)
        m.append(g.rotate((0, 0, 360 * (k + 0.5) / 7)))
    return U(m)


def pillar(sx, sy, z, rng):
    """Horned pillar: spiked foot, twisted square shaft, block head with a ring on each inner side, two horns that sweep
    out along the parapets and a flame between them."""
    x, y = sx * PX, sy * PX
    tw = Manifold.extrude(CrossSection.square((1.7, 1.7), True).offset(0.55, JoinType.Round, 2.0, 24), 15.0, 30, 180.0 * sx * sy).translate((x, y, z + 4.4))
    m = [frustum(2.05, z - 0.2, 2.05, z + 3.0, x, y), frustum(2.05, z + 2.99, 1.4, z + 4.8, x, y), tw, cyl(x, y, z + 4, 1.45, 16, 24),
         frustum(1.4, z + 18.6, 2.1, z + 20.0, x, y), frustum(2.1, z + 19.99, 2.1, z + 22.4, x, y)]
    for d in ((-sx, 0), (0, -sy)):
        dx, dy = d
        m.append(horn([(x + dx * 1.2, y + dy * 1.2, z + 21.6), (x + dx * 6.4, y + dy * 6.4, z + 22.0), (x + dx * 5.2, y + dy * 5.2, z + 29.5)], 1.3, fdm_pick(0.45, 0.6), 10))
    m.append(flame(x, y, z + 22.2, 6.0, 1.6, rng, 4))
    for f in range(4):
        m.append(glyph(f + 2 * (sx + sy), 2.4, 2.4, -0.35, 0.2, fdm_pick(0.55, 0.92)).translate((0, -2.05, z + 0.35)).rotate((0, 0, 90 * f)).translate((x, y, 0)))
    return U(m)


def tower_platform(rng, stair, dress):
    zf = Z2 + FL
    slab = [box(-W, W, -W, W, Z2, zf), hull([(x, y, z) for x, y, z in [(-W, -W, Z2), (W, -W, Z2), (W, W, Z2), (-W, W, Z2)] + [(a, b, c) for c in (Z2 + 1.6, zf) for a in (-W, W + 1.6) for b in (-W - 1.6, W + 1.6)]])]
    m = U(slab + [stair ^ box(-30, 30, -30, 30, Z2, 200)])
    ring_keep = cyl(0, 0, 0, fdm_pick(11.3, 12.4), 200, 64)
    fl = flags(-W, W, -W, W, zf, rng, 4.4) - ring_keep
    m = D(m, [sq_groove(Z2), summoning_circle(zf), fl])
    add = []
    # parapet with horned merlons on three sides; on the left it leaves the stair head open
    for f in range(4):
        a, b = -PX, PX
        span = [(a, b)] if f != 3 else [(-6.0 + 11.6, PX)]           # left face, local x = -y ... see below
        for s0, s1 in span:
            p = [box(s0, s1, -W - 0.6 if f != 3 else -W, -W + 1.4, zf - 0.1, zf + 3.6)]
            n = max(1, int((s1 - s0) / 5.6))
            for i in range(n):
                x = s0 + (s1 - s0) * (i + 0.5) / n
                p += [horn([(x + q * 0.7, -W + 0.4, zf + 3.0), (x + q * 2.9, -W + 0.4, zf + 4.2), (x + q * 1.7, -W + 0.4, zf + 7.4)], 0.95, fdm_pick(0.4, 0.55), 6, 12) for q in (-1, 1)]
                p.append(glyph(2 * i + f, 2.2, 2.4, -W - 0.95 if f != 3 else -W - 0.4, -W + 0.2, fdm_pick(0.55, 0.75)).translate((x, 0, zf + 0.6)))
            add.append(U(p).rotate((0, 0, {0: 0, 1: 90, 2: 180, 3: -90}[f])))
    for sx in (-1, 1):
        for sy in (-1, 1):
            add.append(pillar(sx, sy, zf, rng))
    zc = zf + 20.6
    for a, b in (((-1, -1), (1, -1)), ((1, -1), (1, 1)), ((1, 1), (-1, 1)), ((-1, 1), (-1, -1))):
        d = np.subtract(b, a) / 2.0
        p, q = np.multiply(a, PX) + d * 1.9, np.multiply(b, PX) - d * 1.9
        add.append(chain((*p, zc), (*q, zc), 3.2))
    # fangs under the cornice: front, right, back
    hp = G - 0.2
    return U([m] + add + dress) ^ box(-hp, hp, -hp, hp, Z2, 200)


def summoning_tower(seed=235):
    rng = np.random.default_rng(seed)
    st = stair_solids()
    lo, mid, top = stair_dress(rng)
    return {"ground": tower_ground(rng, st, lo), "library": tower_library(rng, st, mid), "platform": tower_platform(rng, st, top)}


summoning_tower.open_view = ((), ("platform",), ("platform", "library"))
summoning_tower.open_el = 62.0


# ------------------------------------------------------------------ Bone Spire
S1, S2, S3 = 34.4, 64.4, 92.0             # seams of the bone spire; floors lie FL above the first two
NR = 8                                     # spiral ribs
TW = 1.15                                  # twist of the ribs, degrees per mm


def spire_r(z):
    """Outer radius of the flesh wall between the ribs."""
    z = np.asarray(z, float)
    return np.where(z < S3, np.interp(z, (0, ZG, 8, 18, S1, 48, S2, 80, S3), (21.0, 20.6, 18.9, 17.9, 17.4, 17.9, 16.5, 15.8, 16.3)),
                    1.5 + 14.8 * np.clip((127.6 - z) / 34.0, 0, 1) ** 1.5)


def rib_u(th, z):
    """Distance from the nearest rib in rib spacings, -0.5 to 0.5. th in degrees."""
    u = (th - 90.0 - 22.5 - TW * (z - 17.0)) / (360.0 / NR)
    return u - np.round(u)


def skin(th, z):
    """Outer surface: ribs with knuckled vertebrae, and strands of sinew that cross the flesh between them."""
    u = rib_u(th, z)
    k = np.clip(spire_r(z) / 15.0, 0.25, 1.1)
    rib = 1.1 * np.exp(-(np.abs(u) / 0.15) ** 3)
    n = fdm_pick(18, 14)
    sin_ = np.abs(np.cos(np.radians(n * (th + 2.1 * z) / 2)))
    sinew = fdm_pick(0.75, 0.55) * sin_ ** 0.8 * np.clip((np.abs(u) - 0.14) / 0.1, 0, 1)
    return spire_r(z) + k * (rib + sinew)


def bore(th, z):
    """Inner surface: the wall is T thick at its thinnest; low rib bows stand into the room."""
    u = (th + 40.0 + 0.9 * z) / 30.0
    u -= np.round(u)
    return spire_r(z) - T - 0.6 * np.exp(-(np.abs(u) / 0.2) ** 3)


def warped(fn, z0, z1, dz=None, nt=None):
    """Solid of the radius function fn(theta in degrees, z) from z0 to z1."""
    nt = nt or config.seg(360)
    zs = np.linspace(z0, z1, max(3, int((z1 - z0) / (dz or config.vox(0.45)))))
    th = np.arange(nt) * 360.0 / nt
    A, Z = np.meshgrid(th, zs)
    R = np.maximum(fn(A, Z), 0.3)
    v = np.stack([R * np.cos(np.radians(A)), R * np.sin(np.radians(A)), Z], -1).reshape(-1, 3)
    v = np.vstack([v, [(0, 0, z0), (0, 0, z1)]])
    i = np.arange(nt)
    j = (i + 1) % nt
    f = []
    for k in range(len(zs) - 1):
        a, b = k * nt, (k + 1) * nt
        f += [np.stack([a + i, a + j, b + j], 1), np.stack([a + i, b + j, b + i], 1)]
    c0, c1 = len(v) - 2, len(v) - 1
    e = (len(zs) - 1) * nt
    f += [np.stack([np.full(nt, c0), j, i], 1), np.stack([np.full(nt, c1), e + i, e + j], 1)]
    return Manifold(Mesh(np.ascontiguousarray(v, np.float32), np.ascontiguousarray(np.vstack(f), np.uint32)))


def spiral_ribs(z0, z1):
    """The eight ribs as strings of long bones: slim shafts between knuckled ends, half sunk in the tendon that `skin`
    raises along the same helix. Cut flat at z0 and z1, so that they run on from piece to piece."""
    L = 8.6                                            # one bone, joint to joint
    m = []
    for k in range(NR):
        zs = np.arange(math.floor((z0 - 3) / (L / 8)), math.ceil((z1 + 3) / (L / 8)) + 1) * (L / 8)
        zs = zs[(zs > ZG - 0.9) & (zs < 97.0)]
        p = [pol(float(spire_r(z)) + 1.0, 90 + 22.5 + 45 * k + TW * (z - 17.0), z) for z in zs]
        j = np.abs(((zs / L + 0.31 * k) % 1.0) - 0.5) * 2       # 0 at mid-shaft, 1 at the joint
        rr = np.where(j > 0.93, 1.05, 1.12 + 0.75 * np.clip((j - 0.45) / 0.4, 0, 1) ** 1.5)
        m.append(limb(p, list(rr), config.seg(14)))
    return U(m) ^ box(-40, 40, -40, 40, z0, z1)


def sector(ri, ro, a0, a1, z0, z1):
    n = max(3, int(abs(a1 - a0) / 6) + 2)
    p = [pol(ro, a) for a in np.linspace(a0, a1, n)] + [pol(ri, a) for a in np.linspace(a1, a0, n)]
    return Manifold.extrude(CrossSection([p]), z1 - z0).translate((0, 0, z0))


def rd_lip(z, gap=None):
    """Ledge with a 45-degree underside inside the wall top z and the locating lip on it; the lip is left out over the
    hatch (gap = (a0, a1)), which also keys how the next piece turns."""
    r = float(spire_r(z)) - T
    led = cyl(0, 0, z - LIP - 0.8, r + 0.8, LIP + 0.8, config.seg(96)) - cyl(0, 0, z - 9, r - LIP, 20, config.seg(96)) \
        - Manifold.cylinder(LIP + 0.6, r + 0.6, r - LIP, config.seg(96)).translate((0, 0, z - LIP - 0.81))
    lip = cyl(0, 0, z - 0.01, r, 1.8, config.seg(96)) - cyl(0, 0, z - 1, r - LIP, 9, config.seg(96))
    m = led + lip
    return m if gap is None else m - sector(3.0, r + 0.02, gap[0] - 5.5, gap[1] + 5.5, z - 9, z + 9)


def rd_groove(z, gap=None):
    r = float(spire_r(z)) - T
    m = cyl(0, 0, z - 1, r + CLEAR, 3.1, config.seg(96)) - cyl(0, 0, z - 2, r - LIP - CLEAR, 9, config.seg(96))
    return m if gap is None else m - sector(3.0, 30.0, gap[0] - 4, gap[1] + 4, z - 9, z + 9)


def bone_stair(z0, z1, a0, sweep, n, ri, ro):
    """Winding stair of n solid steps against the wall, every tread a bone slab with a knuckled nose."""
    m = []
    for k in range(n):
        a, b = a0 + sweep * k / n, a0 + sweep * (k + 1) / n
        zt = z0 + (z1 - z0) * (k + 1) / n
        m += [sector(ri + 0.5, ro, a, b + 0.6, z0 - 0.3, zt - 0.4), sector(ri, ro, a, b + 0.6, zt - fdm_pick(1.0, 1.2), zt)]
        m.append(ball(*pol(ri + 0.35, (a + b) / 2), zt - 0.8, 0.9, seg=12))
    return U(m)


def cocoon(x, y, z, L, r, rng):
    """Wrapped victim hanging head down from a thread at the top z: wound with silk, face pressing through."""
    prof = lambda t: r * np.clip(np.sin(np.pi * np.clip(0.06 + 0.88 * t, 0, 1)), 0, 1) ** 0.6 * (0.82 + 0.28 * (1 - t))
    fn = lambda th, q: np.maximum(prof((q + L) / L) + fdm_pick(0.2, 0.25) * np.sin(2 * np.pi * q / fdm_pick(1.5, 2.2) + np.radians(th)) + 0.12 * np.sin(np.radians(3 * th)), 0.5)
    b = warped(fn, -L, 0, 0.3, config.seg(64))
    out = math.degrees(math.atan2(y, x))
    face = U([ball(0.62 * r, 0, -0.76 * L, 0.55 * r, (1, 0.85, 1.15), 20), ball(0.5 * r, 0, -0.42 * L, 0.62 * r, (1, 1.1, 1.2), 20)])
    face = D(face, [ball(1.14 * r, q * 0.2 * r, -0.74 * L, 0.17 * r, seg=10) for q in (-1, 1)])
    return (b + face).rotate((0, 0, out)).translate((x, y, z))


def cage(x, y, z, L, r):
    """Round iron cage hanging from its top z: bowed bars, two hoops, a spiked floor and a skull inside."""
    br = fdm_pick(0.5, 0.65)
    m = [cyl(x, y, z - L, r, 1.1, 32), cyl(x, y, z - L - 1.4, 0.5, 1.45, 24, r * 0.8), cyl(x, y, z - 1.6, r * 0.8, 1.6, 32, 0.8)]
    for k in range(6):
        a = 60 * k + 15
        m.append(horn([np.add((x, y, 0), pol(r - 0.5, a, z - L + 0.8)), np.add((x, y, 0), pol(r + 0.5, a, z - L / 2)), np.add((x, y, 0), pol(r * 0.72, a, z - 1.2))], br, br, 7, 10))
    zh = z - 0.45 * L
    m.append(cyl(x, y, zh - 0.55, r + 0.35, 1.1, 32) - cyl(x, y, zh - 2, r - 0.75, 4, 32))
    out = math.degrees(math.atan2(y, x))
    m += [skull(x, y, z - L + 2.3, fdm_pick(3.0, 3.4), out + 90), limb([(x - 1.4, y - 1.0, z - L + 1.3), (x + 1.4, y + 1.0, z - L + 1.3)], 0.6, 10)]
    return U(m)


def gibbet(ang, z, kind, rng):
    """Claw arm that grows out of the wall at height z over a plate corner and holds a cocoon or a cage."""
    r = float(spire_r(z))
    x, y = pol(26.4, ang)
    m = [horn([pol(r - 1.0, ang, z - 7.0), pol(r + 5.0, ang, z - 2.0), pol(r + 6.0, ang, z + 4.0), pol(27.6, ang, z + 2.0), pol(28.4, ang, z - 2.4)], 1.8, fdm_pick(0.55, 0.65), 14),
         horn([pol(r + 3.0, ang, z - 1.4), pol(r + 4.6, ang, z + 2.6), pol(r + 2.0, ang, z + 6.4)], 1.0, fdm_pick(0.45, 0.6), 7)]
    zt = z - 2.6
    m.append(cyl(x, y, zt - 0.6, fdm_pick(0.55, 0.65), z + 1.4 - zt, 12))
    m.append(cocoon(x, y, zt, 13.5, 3.2, rng) if kind == "cocoon" else cage(x, y, zt, 11.5, 3.3))
    return U(m)


def lipped(outline, r_lip, ring_r, z_c, teeth=(), tooth=2.4):
    """Fleshy lips along an outline [(u, z)] laid on the front of the wall, with teeth at the given outline indices that
    point at (0, z_c)."""
    y_of = lambda u, z: -math.sqrt(max(1.0, (float(spire_r(z)) + r_lip) ** 2 - u * u))
    P = [(u, y_of(u, z), z) for u, z in outline]
    m = [limb(P, ring_r, 14)]
    for k, ln in teeth:
        p = np.array(P[k])
        d = np.array([-p[0], 0.0, z_c(p[2]) - p[2]])
        d /= np.linalg.norm(d)
        q = p + d * (ring_r + ln * tooth) + (0, -0.3, 0)
        m.append(Manifold.batch_hull([ball(*(p + d * 0.4), 1.05, seg=12), ball(*q, fdm_pick(0.3, 0.5), seg=10)]))
    return U(m)


def mouth_outline():
    """Half-widths of the mouth: wide jaws, pointed palate 30.6 mm above the floor."""
    prof = [(ZG - 0.4, 5.4), (6.0, 6.0), (11.0, 6.2), (16.0, 6.0), (20.5, 5.4), (24.5, 4.4), (28.0, 3.0), (30.8, 1.4), (32.6, 0.0)]
    left = [(-w, z) for z, w in prof]
    return left + [(-u, z) for u, z in left[-2::-1]]


def spire_base(rng, hatch):
    m = [warped(skin, ZG - 0.8, S1), spiral_ribs(ZG - 0.8, S1)]
    m = D(U(m), [warped(bore, ZG, S1 + 1)])
    mo = mouth_outline()
    door = prism([(u, max(z, ZG)) for u, z in mo], 10.0, 30.0, A=XZ)
    m = D(m, [door])
    add = [rd_lip(S1, hatch)]
    ch = lambda z: min(z - 5.0, 24.0)
    teeth = [(k, ln) for k, ln in ((4, 0.55), (5, 0.8), (6, 1.0))] + [(16 - k, ln) for k, ln in ((4, 0.55), (5, 0.8), (6, 1.0))]
    lips = lipped(mo, 0.9, 1.55, ch, teeth)
    add.append(lips)
    # lower jaw: tusks either side of the threshold and a tongue of steps
    add += [horn([(q * 7.6, -20.6, ZG - 0.3), (q * 8.8, -23.4, 6.0), (q * 6.6, -22.4, 11.5)], 1.5, fdm_pick(0.45, 0.6)) for q in (-1, 1)]
    add += [hull([(q * a, y, z) for q in (-1, 1) for a, y, z in ((5.0, -17.6, ZG - 0.2), (4.6, -17.6, ZG + 0.4), (4.4, -22.0, ZG + 0.4), (2.6, -24.6, ZG + 0.3), (4.6, -22.0, ZG - 0.2), (2.8, -25.0, ZG - 0.2))]) - rod((0, -17, ZG + 0.75), (0, -26, ZG + 0.6), 0.55, 10)]
    # roots: every rib runs out over the crust as a claw
    for k in range(NR):
        a = 90 + 22.5 + 45 * k + TW * (9.0 - 17.0)
        if abs((a + 90 + 180) % 360 - 180) < 26:
            continue
        lim = min(25.6 / max(abs(math.cos(math.radians(a + 10))), abs(math.sin(math.radians(a + 10)))), 29.5) - 1.2
        add.append(horn([pol(19.0, a, 11.0), pol(21.5, a + 2, 7.0), pol(lim - 2.5, a + 8, 5.0), pol(lim, a + 12, ZG - 0.2)], 1.9, 0.75, 9, 16))
        add.append(horn([pol(20.4, a + 9, 5.0), pol(22.5, a + 16, 4.0), pol(min(lim - 1.0, 26.0), a + 22, ZG)], 1.1, 0.6, 7, 12))
    add.append(bone_stair(ZG, S1 - 0.2, -62.0, 250.0, 15, 11.8, 17.0) ^ warped(lambda t, z: spire_r(z) - 0.8, 0, S1 + 1, 2.0))
    # floor: slabs like fused bone, a carved spiral, remains
    fl = flags(-11.5, 11.5, -11.5, 11.5, ZG, rng, 4.2) ^ cyl(0, 0, 0, 11.4, 50, 48)
    add += [skull(-9.0, -10.6, ZG + 1.4, 3.3, -40.0), limb([(-12.6, -7.2, ZG + 0.5), (-9.2, -6.2, ZG + 0.5)], 0.6, 10)]
    hp = G - 0.2
    keep = cyl(0, 0, 0, 20.4, 10, 64)
    m = U([lava_plate(hp, rng, 5.4, keep), m] + add)
    return D(m, [fl]) ^ box(-hp, hp, -hp, hp, 0, 300)


def eye(z, a, b):
    """Eye in the front wall: almond opening (half-width a, half-height b), fleshy lids with lashes of bone, and a
    slit-pupilled ball held in the opening by four cords. Returns (cutter, solid)."""
    t = np.linspace(0, 2 * math.pi, 33)[:-1]
    al = [(a * math.cos(q), z + b * math.sin(q) * (abs(math.sin(q)) ** 0.35)) for q in t]
    cut = prism(al, 8.0, 30.0, A=XZ)
    lids = lipped(al + al[:1], 0.7, 1.25, lambda q: z)
    r = 3.3
    yc = -float(spire_r(z)) + 1.9
    ey = ball(0, yc, z, r, seg=48)
    d = fdm_pick(0.45, 0.5)
    slit = hull([(0.0, yc - r - 1, z + q * 2.1) for q in (-1, 1)] + [(q * 0.65, yc - r - 1, z) for q in (-1, 1)] + [(0.0, yc - r + d + 0.3, z + q * 1.7) for q in (-1, 1)] + [(q * 0.6, yc - r + d + 0.3, z) for q in (-1, 1)])
    iris = (cyl_y(0, z, 2.25, yc - 9, yc, 40) - cyl_y(0, z, 1.75, yc - 10, yc + 1, 40)) - ball(0, yc, z, r - 0.35, seg=48)
    ey = D(ey, [slit, iris])
    cords = [limb([(0, yc + 0.3, z), (q * a * 0.62, yc - 0.1, z + s * b * 0.72)], fdm_pick(0.75, 0.85), 12) for q in (-1, 1) for s in (-1, 1)]
    lash = []
    for q in (35, 62, 90, 118, 145):
        qq = math.radians(q)
        u, zz = a * math.cos(qq), z + b * math.sin(qq) ** 1.35
        y = -math.sqrt((float(spire_r(zz)) + 0.8) ** 2 - u * u)
        lash.append(horn([(u, y, zz + 0.6), (u * 1.12, y - 2.0, zz + 2.4), (u * 1.3, y - 1.8, zz + 4.8)], 0.95, fdm_pick(0.4, 0.55), 7, 12))
    return cut, U([lids, ey] + cords + lash)


def eggs(x, y, z, rng, n=5, s=1.0):
    m = [cyl(x, y, z - 0.2, 3.9 * s, 1.0, 28, 3.0 * s)]
    m += [ball(x + a * s, y + b * s, z + 1.9 * s, 1.45 * s, (1, 1, 1.45), 18) for a, b in [(0, 0)] + [pol(2.1, 360 * k / (n - 1)) for k in range(n - 1)]]
    m += [limb([np.add((x, y, 0), pol(3.6 * s, 45 * k, z + 0.2)), np.add((x, y, 0), pol(3.0 * s, 45 * k + 22, z + 1.8))], fdm_pick(0.5, 0.6), 10) for k in range(8)]
    return U(m)


def heart(ang, z, r_wall):
    """Living heart fused to the inner wall, with its vessels."""
    m = [Manifold.batch_hull([ball(-1.0, -1.0, 1.0, 1.9, seg=18), ball(1.1, -1.0, 1.2, 1.7, seg=18), ball(0.3, -0.9, -2.6, 0.9, seg=14)])]
    for p in (((-1.0, -0.8, 2.0), (-2.6, 0.2, 5.4), (-1.6, 0.8, 9.0)), ((1.0, -0.8, 2.4), (2.4, 0.4, 5.0), (3.6, 0.9, 8.0)), ((-1.8, -0.4, 0.2), (-4.4, 0.6, 0.6), (-5.0, 1.0, -3.0)), ((1.6, -0.4, 0.0), (4.2, 0.6, -0.8), (4.6, 1.0, -4.0))):
        m.append(horn(p, 0.9, 0.65, 7, 12))
    return U(m).translate((0, r_wall, z)).rotate((0, 0, ang - 90))


def spire_mid(rng, below, hatch):
    zf = S1 + FL
    m = D(warped(skin, S1, S2) + spiral_ribs(S1, S2), [warped(bore, zf, S2 + 1), rd_groove(S1, below), sector(10.9, float(spire_r(zf)) - T - 0.1, below[0], below[1], S1 - 1, zf + 1)])
    cut, solid = eye(54.0, 7.4, 4.9)
    fl = (flags(-15, 15, -15, 15, zf, rng, 4.4) ^ cyl(0, 0, 0, 14.6, 90, 48)) - sector(9.8, 17, below[0] - 5, below[1] + 5, 0, 90)
    st = bone_stair(zf, S2 - 0.2, 198.0, 242.0, 13, 10.6, 16.0) ^ warped(lambda t, z: spire_r(z) - 0.8, S1, S2 + 1, 2.0)
    m = D(m, [cut, fl])
    m = U([m, st - cut, solid, rd_lip(S2, hatch)] + [gibbet(a, z, k, rng) for a, z, k in ((-45, 57.0, "cage"), (-135, 60.0, "cocoon"), (45, 60.0, "cocoon"), (135, 56.0, "cage"))])
    m = U([m, heart(103.0, zf + 11.0, float(spire_r(50)) - T + 0.1)])
    hp = G - 0.2
    return m ^ box(-hp, hp, -hp, hp, S1, 300)


def bone_throne(ang, r, z):
    """Seat of long bones with a fan of rib spikes, back to the wall."""
    m = [box(-2.6, 2.6, -2.0, 2.4, z - 0.2, z + 4.4), box(-3.0, 3.0, -2.4, 2.4, z + 4.2, z + 5.4), box(-2.8, 2.8, 1.2, 2.6, z + 4.2, z + 11.0)]
    m += [horn([(1.1 * k, 1.8, z + 10.0), (1.6 * k, 1.8, z + 13.0), (1.9 * k, 1.8, z + 16.0 - abs(k))], 0.8, fdm_pick(0.45, 0.6), 6, 12) for k in (-2, -1, 0, 1, 2)]
    m += [limb([(q * 2.7, -1.9, z + 5.0), (q * 2.9, -1.9, z + 7.6), (q * 2.7, 1.6, z + 8.2)], 0.75, 12) for q in (-1, 1)] + [skull(q * 2.8, -2.0, z + 8.6, 2.6) for q in (-1, 1)]
    return U(m).translate((0, r, 0)).rotate((0, 0, ang - 90))


def spire_top(rng, below):
    zf = S2 + FL
    m = D(warped(skin, S2, S3) + spiral_ribs(S2, S3), [warped(bore, zf, S3 + 1), rd_groove(S2, below), sector(9.7, float(spire_r(zf)) - T - 0.1, below[0], below[1], S2 - 1, zf + 1)])
    # lancets between the ribs, turning with them
    w = 4.3
    cut = []
    for k in range(NR):
        s = []
        for z, q in zip(np.linspace(73.0, 87.4, 8), (0.25, 0.8, 1, 1, 1, 0.9, 0.6, 0.12)):
            a = 90 + 45 * k + TW * (z - 17.0)
            s.append(box(9.0, 22.0, -w * q / 2, w * q / 2, z - 0.05, z + 0.05).rotate((0, 0, a)))
        cut.append(U([Manifold.batch_hull([p, q]) for p, q in zip(s[:-1], s[1:])]))
    fl = (flags(-13.5, 13.5, -13.5, 13.5, zf, rng, 4.2) ^ cyl(0, 0, 0, 13.4, 90, 48)) - sector(8.6, 17, below[0] - 5, below[1] + 5, 0, 90)
    m = D(m, cut + [fl])
    fr = []                                            # gristle rim round every lancet
    zq, wq = np.linspace(73.0, 87.4, 8), np.array((0.25, 0.8, 1, 1, 1, 0.9, 0.6, 0.12)) * w / 2
    for k in range(NR):
        side = lambda q: [pol(math.hypot(float(spire_r(z)) + 0.35, h), 90 + 45 * k + TW * (z - 17.0) + q * math.degrees(math.atan2(h, float(spire_r(z)) + 0.35)), z) for z, h in zip(zq, wq)]
        o = side(1) + side(-1)[::-1]
        fr.append(limb(o + o[:1], fdm_pick(0.95, 1.2), config.seg(14)))
    m = U([m] + fr + [rd_lip(S3), bone_throne(200.0, 10.4, zf), eggs(*pol(9.2, 285.0), zf, rng, 5, 0.85), skull(*pol(10.6, 330.0), zf + 1.3, 3.0, 60.0)])
    # a brow of small claws under the seam
    for k in range(NR):
        a = 90 + 45 * k + TW * (89.0 - 17.0)
        r = float(spire_r(88.5))
        m = m + horn([pol(r - 0.4, a, 87.6), pol(r + 2.6, a, 88.0), pol(r + 2.6, a, 91.6)], 1.0, fdm_pick(0.45, 0.6), 6, 12)
    return m ^ box(-30, 30, -30, 30, S2, 300)


def spire_crown(rng):
    r = float(spire_r(S3)) - T
    cav = U([cyl(0, 0, S3 - 1, r + CLEAR, 3.1, config.seg(96)), Manifold.cylinder(r + CLEAR - 0.6, r + CLEAR - 0.6, 0.02, config.seg(96)).translate((0, 0, S3 + 2.09))])
    m = warped(skin, S3, 119.5)
    m = D(m, [cav])
    for k in range(NR):                               # rib claws spring from the ribs and close round the spike
        a = 90 + 22.5 + 45 * k + TW * (S3 + 1.5 - 17.0)
        h = 20.0 if k % 2 else 15.0
        m = m + horn([pol(r + 2.2, a, S3 + 2.0), pol(r + 8.0, a + 8, S3 + 8.0), pol(r + 3.0, a + 26, S3 + h), pol(r - 5.5, a + 36, S3 + h + 6)], 1.7, fdm_pick(0.5, 0.65), 13, 16)
    m = m + horn([(0, 0, 118.0), (0.2, 0, 122.0), (2.6, 0, 126.0), (0.4, 0.8, 131.0)], 2.6, fdm_pick(0.5, 0.65), 8, 16)
    return m ^ box(-30, 30, -30, 30, S3, 300)


def bone_spire(seed=233):
    rng = np.random.default_rng(seed)
    h1, h2 = (128.0, 190.0), (20.0, 82.0)              # hatch sectors in the two upper floors
    return {"base": spire_base(rng, h1), "middle": spire_mid(rng, h1, h2), "top": spire_top(rng, h2), "crown": spire_crown(rng)}


bone_spire.open_view = (("crown",), ("crown", "top"), ("crown", "top", "middle"))
bone_spire.open_el = 62.0

HELL_TOWERS = {
    "hell_bone_spire": ("Bone Spire", (2, 2), bone_spire),
    "hell_summoning_tower": ("Summoning Tower", (2, 2), summoning_tower),
    "hell_obelisk": ("Infernal Obelisk", (1, 1), obelisk),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/hell_towers.py",
#  "items": [
#   {"id": "village:hell_bone_spire", "name": "Bone Spire", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/hell_bone_spire.jpg", "function": "bone_spire",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_obelisk", "name": "Infernal Obelisk", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/hell_obelisk.jpg", "function": "obelisk",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}},
#   {"id": "village:hell_summoning_tower", "name": "Summoning Tower", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/hell_summoning_tower.jpg", "function": "summoning_tower",
#    "tags": {
#     "environment": ["nine-hells", "urban"],
#     "set": ["infernal"]}}
#  ]}
# ///
