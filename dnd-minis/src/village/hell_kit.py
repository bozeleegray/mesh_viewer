"""Infernal Citadel (#229): shared set kit.

  basalt_plate          ground plate paved with irregular basalt cells, with glowing cracks and sunken areas.
  pave, crack           the paving and the crack cutter on their own, for floors and wall walks.
  lava_pool             crusted lava in any outline (the crust plates of ud_deepworks.lava).
  columns               cluster of six-sided basalt columns with broken tops.
  lava_plate            ground plate of crust slabs over glowing cracks, for ground that burns.
  cells, flags          Voronoi cells of a rectangle; cutter for cracked floor slabs.
  basalt_face           columnar-basalt relief for a flat wall face; oct_faces puts it on an octagonal tower;
                        basalt_joints cuts the same joints into a face that must stay flush.
  corner_irons          riveted iron angles on the corners of a square tower.
  horn, hook, fang      curved, tapering horn through its points (optional growth rings); the same along a Bezier curve
                        that only leans towards them; short pointed tooth.
  horned_merlon, horned_parapet    battlements: a block that ends in two horns; a corbelled run of them.
  claw_buttress         buttress shaped like a talon hooked over the wall foot.
  fanged_arch           stepped pointed surround with fangs under the arch and tusks at the foot.
  horned_spire          octagonal spire with ridge ribs, two crowns of horns and a barbed tip.
  chain, ring_bolt, spike     ironwork that passes the FDM audit.
  flame, brazier        fire forms.
  mark                  four invented infernal marks, face-local relief.
  glyph                 eight invented letters (and their mirror images) for rows and panels.
  chained_figure        damned soul hung in chains, high relief.
  bone, skull, sinew    demon growths: knuckled bone, horned skull, knotted tendon.

Placement: solids for a wall face are built at the front (-Y side) in face-local coordinates (x along the face,
y = 0 the wall surface, relief towards -y, z up); `turn` places them on another side.
Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, JoinType, Manifold
from scipy.spatial import Voronoi

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.steppe_wagons import chain as link_chain
from village.ud_deepworks import hull, lava
from village.ud_kit import ball, lathe, polar, turn
from village.vkit import G, D, U, _ccw, box, cyl, cyl_y, pointed_shape, rod
from village.vkit_organic import chain as limb

PH = 2.0               # ground plate top
WALK = 36.0            # wall-walk height of the gatehouse and every wall module
C8 = math.cos(math.pi / 8)


# ------------------------------------------------------------------ ground
def rect(x0, x1, y0, y1):
    """Rectangle as a CrossSection."""
    return CrossSection([[(x0, y0), (x1, y0), (x1, y1), (x0, y1)]])


def extrude(cs, z0, z1):
    return Manifold.extrude(cs, z1 - z0).translate((0, 0, z0))


def _cells(cs, size, rng, gap):
    """Irregular polygonal cells about `size` across that fill the outline cs, `gap` apart."""
    x0, y0, x1, y1 = cs.bounds()
    pts = []
    for j, y in enumerate(np.arange(y0 - 2 * size, y1 + 2 * size, size * 0.87)):
        for x in np.arange(x0 - 2 * size + (size / 2 if j % 2 else 0), x1 + 2 * size, size):
            pts.append((x + rng.uniform(-0.24, 0.24) * size, y + rng.uniform(-0.24, 0.24) * size))
    v = Voronoi(np.array(pts))
    out = []
    for r in v.point_region:
        reg = v.regions[r]
        if not reg or -1 in reg:
            continue
        q = CrossSection([_ccw([v.vertices[i] for i in reg])])
        q = q.offset(-gap / 2, JoinType.Miter) ^ cs
        q = q.offset(-0.55, JoinType.Miter).offset(0.55, JoinType.Miter) ^ cs      # drop parts under 1.1 mm wide
        if q.area() > 1.6:
            out.append(q)
    return out


def pave(cs, z, rng, size=5.5, rise=0.25):
    """Basalt cells standing on a bed 0.45 mm below z, their tops from z to z + rise."""
    gap = fdm_pick(0.4, 0.6)
    return U([extrude(q, z - 0.6, z + rng.uniform(0, rise)) for q in _cells(cs, size, rng, gap)])


def crack(pts, z, w=1.3, dep=0.9):
    """Cutter: a jagged glowing crack of half-round section along pts in a floor at z, tapering to both ends."""
    n = len(pts)
    r = [max(0.35, w / 2 * math.sin(math.pi * (i + 0.6) / (n + 0.2))) for i in range(n)]
    b = [cyl(x, y, z - dep, q * 0.7, dep + 1.5, 10, r2=q * 1.25) for (x, y), q in zip(pts, r)]
    return U([Manifold.batch_hull([p, q]) for p, q in zip(b[:-1], b[1:])])


def jag(p, q, rng, n=6, amp=1.4):
    """Jagged polyline from p to q for `crack`."""
    p, q = np.asarray(p, float), np.asarray(q, float)
    d = (q - p) / np.linalg.norm(q - p)
    e = np.array([-d[1], d[0]])
    return [tuple(p + (q - p) * i / n + e * (rng.uniform(0.4, 1.0) * amp * (-1) ** i if 0 < i < n else 0)) for i in range(n + 1)]


def basalt_plate(nx, ny, rng, cracks=(), skip=None, size=5.5, inset=0.2, top=PH):
    """Ground plate of nx x ny squares paved with basalt cells. cracks: polylines for `crack`; skip: CrossSection
    left unpaved (the plate bed there is 0.45 mm lower), for walls and pools."""
    hx, hy = nx * G / 2 - inset, ny * G / 2 - inset
    b = 0.6
    slab = Manifold.batch_hull([box(-hx, hx, -hy, hy, 0, top - 0.45 - b), box(-hx + b, hx - b, -hy + b, hy - b, 0, top - 0.45)])
    area = rect(-hx + b + 0.2, hx - b - 0.2, -hy + b + 0.2, hy - b - 0.2)
    if skip is not None:
        area = area - skip
    return D(U([slab, pave(area, top, rng, size)]), [crack(c, top + 0.1) for c in cracks])


def lava_pool(cs, z, rng, z0=0.6):
    """Crusted lava filling the outline cs: molten surface at z with drifting plates, solid down to z0."""
    x0, y0, x1, y1 = cs.bounds()
    zl = PH + 0.4                                              # ud_deepworks.lava expects a surface above the plate
    return U([lava(x0, x1, y0, y1, zl, rng).translate((0, 0, z - zl)) ^ extrude(cs, z - 0.3, z + 3), extrude(cs, z0, z)])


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


def lava_plate(hx, hy, rng, pitch=5.6, keep=None):
    """Plate of 2 hx by 2 hy: dark crust slabs over a glowing lava bed, the cracks between them cut 0.8 mm down to the bed.
    The slabs reach the grid line, so that tiles meet without a trench. keep: solid under the building, where the slabs
    give way to a flat floor. For ground that burns; `basalt_plate` is the paved ground."""
    gap = fdm_pick(0.7, 0.9)
    m = [box(-hx, hx, -hy, hy, 0, PH - 0.8)]
    lim = np.array([hx, hy])
    for c in cells(-hx, hx, -hy, hy, pitch, rng):
        mid = c.mean(axis=0)
        a = mid + (c - mid) * (1.0 - 0.5 * gap / max(np.linalg.norm(c - mid, axis=1).min(), 1.2))
        on = np.abs(np.abs(c) - lim) < 1e-6
        a[on] = c[on]
        b = mid + (a - mid) * 0.86
        h = rng.uniform(-0.05, 0.45)
        m.append(hull([(*p, PH - 0.9) for p in a] + [(*p, PH - 0.25) for p in a] + [(*p, PH + h) for p in b]))
    m = U(m)
    if keep is not None:
        k = keep ^ box(-hx, hx, -hy, hy, 0, 99)
        m = D(m, [k ^ box(-99, 99, -99, 99, PH, PH + 3)]) + (k ^ box(-99, 99, -99, 99, 0, PH))
    return m



def flags(x0, x1, y0, y1, z, rng, pitch=4.6):
    """Cutter: cracked floor slabs, 0.35 mm deep."""
    g = fdm_pick(0.3, 0.6)
    m = []
    for c in cells(x0, x1, y0, y1, pitch, rng):
        for a, b in zip(c, np.roll(c, -1, 0)):
            if np.linalg.norm(b - a) > 0.3 and a[0] + a[1] * 1.7 < b[0] + b[1] * 1.7:
                m.append(rod((*a, z), (*b, z), g / 2 + 0.05, 8))
    return U(m) ^ box(x0, x1, y0, y1, z - 0.35, z + 1)


def columns(x, y, z, rng, n=5, h=9.0, r=1.7):
    """Cluster of n six-sided basalt columns touching side to side, the tallest (h) first, with sloping broken tops."""
    p = r * math.sqrt(3) * 0.96
    ring = [(0.0, 0.0)] + [(p * math.cos(math.radians(60 * k + 30)), p * math.sin(math.radians(60 * k + 30))) for k in range(6)]
    out = []
    for i, (dx, dy) in enumerate(ring[:n]):
        q = h * (1.0 if i == 0 else rng.uniform(0.35, 0.85))
        t = rng.uniform(-0.25, 0.25, 2)
        hexa = [(r * math.cos(math.radians(60 * k)), r * math.sin(math.radians(60 * k))) for k in range(6)]
        out.append(hull([(x + dx + a, y + dy + b, z - 0.5) for a, b in hexa] + [(x + dx + a, y + dy + b, z + q + t[0] * a + t[1] * b) for a, b in hexa]))
    return U(out)


# ------------------------------------------------------------------ walls
def basalt_face(L, z0, z1, rng, width=(2.8, 4.4), seg=(6.0, 13.0), proud=(0.15, 0.8), cuts=()):
    """Columnar-basalt relief for a face of length L from z0 to z1: upright prismatic columns, broken across at
    irregular heights, each length standing proud by its own amount. cuts: solids taken out of it."""
    gap = fdm_pick(0.35, 0.5)
    out = []
    x = -L / 2
    while x < L / 2 - 0.01:
        w = rng.uniform(*width)
        if L / 2 - x - w < width[0] * 0.7:
            w = L / 2 - x
        a, b = x + gap / 2, x + w - gap / 2
        z = z0
        while z < z1 - 0.01:
            h = rng.uniform(*seg)
            if z1 - z - h < seg[0] * 0.6:
                h = z1 - z
            p = rng.uniform(*proud)
            k = (b - a) * rng.uniform(0.18, 0.32)
            prof = [(a, 0.3), (a, -0.35 * p), (a + k, -p), (b - k, -p), (b, -0.35 * p), (b, 0.3)]
            out.append(extrude(CrossSection([_ccw(prof)]), z + gap / 2, z + h - gap / 2))
            z += h
        x += w
    return D(U(out), list(cuts)) if cuts else U(out)


def corner_irons(W, z0, z1):
    """Iron angle on each corner of a square tower of half-size W, over the ends of the basalt columns, with a rivet
    every 6 mm."""
    e = fdm_pick(0.9, 1.1)
    m = [box(-W - e, W + e, -W - e, W + e, z0, z1) - box(-W - 2, W + 2, -W + 1.3, W - 1.3, z0 - 1, z1 + 1)
         - box(-W + 1.3, W - 1.3, -W - 2, W + 2, z0 - 1, z1 + 1) - box(-W + 0.5, W - 0.5, -W + 0.5, W - 0.5, z0 - 1, z1 + 1)]
    for z in np.arange(z0 + 3.0, z1 - 1.5, 6.0):
        m += [ball(i * a, j * b, z, 0.6, seg=12) for i in (-1, 1) for j in (-1, 1) for a, b in ((W + e, W - 0.2), (W - 0.2, W + e))]
    return U(m)


def basalt_joints(L, z0, z1, rng, dep=0.4):
    """Cutter: the joints of columnar basalt in a flat face (face-local), for faces that must stay flush, such as the
    ends of wall modules and the sides of a passage."""
    g = fdm_pick(0.35, 0.5)
    out, x = [], -L / 2
    while x < L / 2 - 1.8:
        w = min(rng.uniform(3.0, 4.6), L / 2 - x)
        if L / 2 - x - w < 1.8:
            w = L / 2 - x
        else:
            out.append(box(x + w - g / 2, x + w + g / 2, -1, dep, z0, z1))
        z = z0 + rng.uniform(4, 11)
        while z < z1 - 2:
            out.append(box(x - g / 2, x + w + g / 2, -1, dep, z - g / 2, z + g / 2))
            z += rng.uniform(6, 13)
        x += w
    return U(out) ^ box(-L / 2, L / 2, -2, dep + 1, z0, z1)


def octagon(x, y, z0, z1, a, a2=None):
    """Octagonal prism or frustum of apothem a (a2 at the top), flat sides to the axes."""
    r = a / C8
    return Manifold.cylinder(z1 - z0, r, r if a2 is None else a2 / C8, 8).rotate((0, 0, 22.5)).translate((x, y, z0))


def oct_faces(x, y, a, z0, z1, rng, skip=(), **kw):
    """basalt_face on the sides of an octagonal tower of apothem a (side k faces k * 45 degrees from the front)."""
    L = 2 * a * math.tan(math.pi / 8)
    return U([turn(basalt_face(L, z0, z1, rng, **kw).translate((0, -a, 0)), x, y, 45.0 * k) for k in range(8) if k not in skip])


# ------------------------------------------------------------------ horns and teeth
def horn(pts, r0, r1, rings=0, seg=16, power=1.0):
    """Horn along a smooth curve through pts, tapering from r0 to r1; rings: growth rings on the lower part."""
    P = np.asarray(pts, float)
    n = 5 * (len(P) - 1) if config.QUALITY == "print" else 3 * (len(P) - 1)
    t = np.linspace(0, len(P) - 1, n + 1)
    Q = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    C = []
    for u in t:
        i = min(int(u), len(P) - 2)
        f = u - i
        a, b, c, d = Q[i], Q[i + 1], Q[i + 2], Q[i + 3]
        C.append(0.5 * (2 * b + (c - a) * f + (2 * a - 5 * b + 4 * c - d) * f * f + (3 * b - a - 3 * c + d) * f ** 3))
    R = [r0 + (r1 - r0) * (k / n) ** power for k in range(n + 1)]
    b = [ball(*c, r, seg=seg) for c, r in zip(C, R)]
    out = [Manifold.batch_hull([p, q]) for p, q in zip(b[:-1], b[1:])]
    for k in range(rings):
        f = 0.12 + 0.62 * k / max(1, rings)
        i = min(n - 1, int(f * n))
        c, d, r = C[i], C[i + 1] - C[i], R[i]
        d = d / np.linalg.norm(d)
        w = fdm_pick(0.35, 0.55)
        ph, th = math.degrees(math.atan2(d[1], d[0])), math.degrees(math.acos(max(-1, min(1, d[2]))))
        m = U([Manifold.cylinder(w, r * 0.95, r + 0.32, seg), Manifold.cylinder(w, r + 0.32, r * 0.95, seg).translate((0, 0, w - 0.01))])
        out.append(m.rotate((0, th, ph)).translate(tuple(c)))
    return U(out)


def hook(pts, r0, r1=None, n=9, seg=14):
    """Horn or claw along the Bezier curve with the control points pts (3: quadratic, 4: cubic), tapering from r0 to r1. The
    curve only leans towards the inner points; `horn` passes through them."""
    r1 = r1 or fdm_pick(0.45, 0.6)
    P = np.asarray(pts, float)
    out = []
    for t in np.linspace(0, 1, n):
        q = P
        while len(q) > 1:
            q = q[:-1] * (1 - t) + q[1:] * t
        out.append(q[0])
    return limb(out, list(np.linspace(r0, r1, n)), config.seg(seg))


def fang(x, y, z, L, r=1.3, lean=(0.0, 0.0), up=False):
    """Tooth with its root at (x, y, z), L long, pointing down (or up); lean: shift of the tip in x and y."""
    s = 1 if up else -1
    tip = fdm_pick(0.35, 0.5)
    return horn([(x, y, z - s * 0.8), (x + lean[0] * 0.25, y + lean[1] * 0.25, z + s * L * 0.5), (x + lean[0], y + lean[1], z + s * (L - tip))], r, tip, seg=12)


def horned_merlon(x, y, z, w=6.0, d=2.6, h=5.0, hl=5.5, ang=0.0):
    """Merlon block w x d x h standing on z whose top corners run out into two horns, a groove down its face."""
    r = max(1.0, d * 0.42)
    b = hull([(s * (w / 2 - q), t * (d / 2 - q * 0.4), zz) for s in (-1, 1) for t in (-1, 1) for q, zz in ((0, -0.4), (0, h * 0.75), (0.7, h))])
    b = D(b, [box(-0.35, 0.35, -d, -d / 2 + 0.4, 0.6, h + 1)] + ([hull([(q, t, zz) for t in (-d, d) for q, zz in ((-1.1, h + 0.1), (1.1, h + 0.1), (0, h - 1.6))])]))
    horns = [horn([(s * (w / 2 - r), 0, h - 1.2), (s * (w / 2 - r * 0.75), 0, h + hl * 0.35), (s * (w / 2 - r * 1.1), 0, h + hl * 0.72), (s * (w / 2 - r * 2.1), 0, h + hl)], r, fdm_pick(0.4, 0.55), seg=14) for s in (-1, 1)]
    return U([b] + horns).rotate((0, 0, ang)).translate((x, y, z))


def horned_parapet(x0, x1, y, z, n, t=2.4, breast=3.0, corbel=3.0, reach=0.0, hl=5.5, h=4.4):
    """Parapet along X with its outer face at y - reach: a 45-degree corbel table, a breast wall and n horned merlons."""
    yo = y - reach
    out = [box(x0, x1, yo, yo + t, z - 0.3, z + breast)]
    if reach > 0:
        out.append(hull([(x, yy, zz) for x in (x0, x1) for yy, zz in ((y + 0.4, z - corbel - reach), (y, z - corbel - reach), (yo, z - corbel), (yo, z + 0.1), (y + 0.4, z + 0.1))]))
    p = (x1 - x0) / n
    for i in range(n):
        out.append(horned_merlon(x0 + (i + 0.5) * p, yo + t / 2, z + breast, min(p * 0.62, 7.0), t, h, hl))
    m = max(3, int((x1 - x0) / 4.2))
    q = (x1 - x0) / m
    if reach > 0:                                              # a tooth under every bay of the corbel table
        out += [hull([(x0 + (i + 0.5) * q + a, yy, zz) for a in (-0.7, 0.7) for yy, zz in ((yo + 0.05, z - corbel + 0.6), (y + 0.4, z - corbel + 0.6))] + [(x0 + (i + 0.5) * q + a, y - 0.3 + b, z - corbel - reach - 1.8) for a in (-0.4, 0.4) for b in (0, 0.7)]) for i in range(m)]
    return U(out)


def claw_buttress(h, reach=3.0, w=4.2):
    """Talon-shaped buttress on a wall foot, face-local (wall at y = 0, ground z = 0): a knuckled finger that comes
    out of the wall at height h and hooks into the ground `reach` mm in front of it."""
    k = [(0.0, h), (-reach * 0.42, h * 0.80), (-reach * 0.62, h * 0.62), (-reach * 0.55, h * 0.50), (-reach * 0.88, h * 0.34), (-reach * 0.78, h * 0.22), (-reach, h * 0.10), (-reach, 0.0)]
    ws = [0.42, 0.82, 1.0, 0.8, 1.05, 0.82, 0.8, 0.62]
    out = []
    for (y0, z0), (y1, z1), a, b in zip(k[:-1], k[1:], ws[:-1], ws[1:]):
        out.append(hull([(s * w * f / 2, yy, zz) for s in (-1, 1) for yy, zz, f in ((0.6, z0, a), (y0 * 0.55, z0, a), (0.6, z1, b), (y1 * 0.55, z1, b))] + [(s * w * f * 0.22, yy, zz) for s in (-1, 1) for yy, zz, f in ((y0, z0, a), (y1, z1, b))]))
    return U(out)


# ------------------------------------------------------------------ openings
def arch_point(w, z0, h, t):
    """Point (x, z) of the right half of a vkit.pointed_shape outline at t degrees (0 springing, 60 apex)."""
    zs = z0 + h - w * math.sqrt(3) / 2
    return -w / 2 + w * math.cos(math.radians(t)), zs + w * math.sin(math.radians(t))


def fanged_arch(w, h, y0, y1, z0=PH, u=0.0, teeth=((24, 4.0), (37, 6.0), (49, 3.2)), tusks=True, rings=(1.4, 2.8)):
    """Pointed door surround in the plane y0 running back to y1: two stepped rings, fangs at (angle, length) under the
    arch and a tusk on each side of the foot. Returns (solid, cutter); union the solid after cutting."""
    c = pointed_shape(u, z0, w, h, y0 - 8, y1 + 3)
    out = [pointed_shape(u, z0 - 0.3, w, h + 0.3, y0 + 0.8 * i, y1, grow=g) for i, g in enumerate(rings)]
    out = [D(U(out), [c])]
    r = fdm_pick(1.0, 1.15)
    for t, L in teeth:
        x, z = arch_point(w, z0, h, t)
        for s in (-1, 1):
            out.append(fang(u + s * (x + 0.3), y0 + 1.5, z + 0.5, L, r * (0.8 + L * 0.06), (-s * 0.5, -0.2)))
    if tusks:
        x = u + w / 2 + 1.9
        for s in (-1, 1):
            q = lambda a: u + s * (w / 2 + a)
            out.append(horn([(q(2.0), y0 + 1.2, z0 - 0.3), (q(3.0), y0 + 0.2, z0 + 3.5), (q(2.6), y0 + 0.1, z0 + 7.5), (q(1.5), y0 + 0.3, z0 + 10.5)], 1.6, fdm_pick(0.45, 0.6), seg=14))
    return U(out), c


# ------------------------------------------------------------------ spires
def horned_spire(x, y, z, a, h, over=1.0, horns=8, rows=5, tip=True):
    """Octagonal spire on a tower of apothem a: a 45-degree flare to a + over, concave ribbed faces with stepped courses,
    a crown of horns at the eave, four crockets higher up and a barbed iron tip. Flat underside at z; add a plug below."""
    A = a + over
    zz = [0.0, over, over + 1.6]
    out = [octagon(x, y, z, z + over, a, A), octagon(x, y, z + over - 0.01, z + over + 1.6, A)]
    prof = lambda f: A * ((1 - f) ** 1.25 * 0.92 + 0.08)       # apothem at the fraction f of the height, concave
    zb = z + zz[2]
    st = fdm_pick(0.45, 0.55)
    for i in range(rows):
        f0, f1 = i / rows, (i + 1) / rows
        a0, a1 = prof(f0), prof(f1)
        out.append(octagon(x, y, zb + h * f0 - 0.01, zb + h * f1, a0, a1))
        if i:                                                  # course edge: 45-degree step under each course
            out.append(U([octagon(x, y, zb + h * f0 - st, zb + h * f0, a0, a0 + st), octagon(x, y, zb + h * f0 - 0.01, zb + h * f0 + h / rows * 0.5, a0 + st, (a0 + a1) / 2)]))
    rr = fdm_pick(0.55, 0.65)
    for k in range(8):                                         # ridge ribs
        ang = 45 * k + 22.5
        P = [(*polar(x, y, prof(f) / C8 - 0.1, ang), zb + h * f) for f in np.linspace(0, 1, rows + 1)]
        b = [ball(*p, rr, seg=10) for p in P]
        out += [Manifold.batch_hull([p, q]) for p, q in zip(b[:-1], b[1:])]
    for k in range(horns):
        ang = 360.0 * k / horns + 22.5
        e = lambda q, w: (*polar(x, y, q, ang), z + w)
        R = A / C8
        out.append(horn([e(R - 1.7, over + 0.9), e(R - 1.35, over + 3.2), e(R - 1.0, over + 5.6), e(R - 1.7, over + 8.2)], 1.25, fdm_pick(0.4, 0.55), seg=12))
    for k in range(4):
        ang = 90.0 * k + 22.5
        f = 0.45
        q0 = prof(f) / C8
        out.append(horn([(*polar(x, y, q0 - 0.5, ang), zb + h * f), (*polar(x, y, q0 + 0.9, ang), zb + h * f + 2.0), (*polar(x, y, q0 + 0.8, ang), zb + h * f + 4.4)], 1.0, fdm_pick(0.4, 0.55), seg=12))
    if tip:
        zt = zb + h
        r = fdm_pick(0.6, 0.75)
        out += [ball(x, y, zt + 0.6, A * 0.08 + 0.9, seg=20), cyl(x, y, zt, r, 6.4, 14, r2=0.4)]
        out += [horn([(x, y, zt + 1.4), (*polar(x, y, 1.9, b), zt + 2.6), (*polar(x, y, 2.0, b), zt + 4.6)], r, fdm_pick(0.35, 0.5), seg=10) for b in (0, 90, 180, 270)]
    return U(out)


# ------------------------------------------------------------------ ironwork
def chain(p0, p1, sag=1.5, s=None):
    """`steppe_wagons.chain`; s: link size. The default keeps every wire well above the resin minimum of 0.6 mm."""
    return link_chain(p0, p1, sag, s or fdm_pick(1.75, 1.15))


def ring_bolt(x, y, z, r=1.5):
    """Iron ring hanging flat against a front face at y from a square boss."""
    t = fdm_pick(0.42, 0.6)
    ring = Manifold.revolve(CrossSection.circle(t, 10).translate((r, 0)), 24).rotate((90, 0, 0)).translate((x, y - t * 0.7, z - r))
    return U([ring, hull([(x + s * q, y + yy, z + a * q) for s in (-1, 1) for a in (-1, 1) for q, yy in ((1.2, 0.4), (1.2, -0.4), (0.7, -1.1))])])


def spike(p, q, r=0.95):
    """Forged spike from p to q with a collar at its foot and a blunt point."""
    p, q = np.asarray(p, float), np.asarray(q, float)
    d = (q - p) / np.linalg.norm(q - p)
    return U([horn([p - d * 0.6, (p + q) / 2, q - d * 0.4], fdm_min(r, 0.95), fdm_pick(0.35, 0.5), seg=12), ball(*(p + d * 0.5), r + 0.5, seg=14)])


# ------------------------------------------------------------------ fire
def flame(x, y, z, h, r, rng, n=5):
    """Fire: one tall twisting tongue among n - 1 shorter ones that lean outward from a common root."""
    tip = fdm_pick(0.35, 0.5)
    out = [ball(x, y, z + r * 0.35, r, (1, 1, 0.8), 16)]
    a0 = rng.uniform(0, 360)
    for k in range(n):
        a = a0 + 360.0 * k / max(1, n - 1)
        q, H, s = (0.0, h, r * 0.62) if k == 0 else (r * 0.55, h * rng.uniform(0.45, 0.72), r * 0.42)
        b = a + rng.uniform(60, 120)
        w = r * 0.42
        p = lambda d, z_, m: (*(np.array(polar(x, y, d, a)) + np.array(polar(0, 0, w * m, b))), z + z_)
        out.append(horn([p(q, 0.2, 0), p(q * 1.35, H * 0.35, 0.8), p(q * 1.3, H * 0.68, -0.5), p(q * 1.1, H, 0.35)], max(s, tip + 0.2), tip, seg=12))
    return U(out)


def brazier(x, y, z, rng, h=7.0, r=2.8, fire=6.0):
    """Iron fire bowl on a clawed pedestal, with three horns on the rim and a fire."""
    b = lathe([(0, -0.4), (r * 0.75, -0.4), (r * 0.6, 0.9), (r * 0.32, 1.8), (r * 0.32, h - r * 0.9 - 0.6), (r * 0.5, h - r * 0.9), (r, h - r * 0.4), (r, h), (0, h)], x, y, z, 32)
    hs = [horn([(*polar(x, y, r - 0.5, a), z + h - 1.0), (*polar(x, y, r + 0.1, a), z + h + 1.2), (*polar(x, y, r - 0.5, a), z + h + 3.0)], 0.75, fdm_pick(0.4, 0.5), seg=10) for a in (60, 180, 300)]
    return U([b, flame(x, y, z + h - 0.5, fire, r * 0.72, rng)] + hs)


# ------------------------------------------------------------------ marks
# Original designs, each symmetric about its upright axis. Keep new ones clear of real-world emblems and runes: check
# a render, above all for crosses with bent arms.
_MARKS = (
    # slit eye over three falling drops
    ([(-1, 0.3), (-0.45, 0.72), (0, 0.85), (0.45, 0.72), (1, 0.3), (0.45, -0.1), (0, -0.22), (-0.45, -0.1), (-1, 0.3)], [(0, 0.5), (0, 0.1)],
     [(-0.5, -0.55), (-0.5, -0.75)], [(0, -0.65), (0, -0.95)], [(0.5, -0.55), (0.5, -0.75)]),
    # trident over a hanging hook
    ([(0, 1), (0, -0.9)], [(-0.8, 0.95), (-0.8, 0.4), (-0.45, 0.05), (0, -0.05), (0.45, 0.05), (0.8, 0.4), (0.8, 0.95)], [(-0.55, -0.45), (0, -0.9), (0.55, -0.45)]),
    # horned head: two horns on a lozenge
    ([(-0.62, 1), (-0.95, 0.55), (-0.75, 0.1), (0, -0.05), (0.75, 0.1), (0.95, 0.55), (0.62, 1)], [(0, -0.05), (0.42, -0.5), (0, -1), (-0.42, -0.5), (0, -0.05)]),
    # flame in a bowl
    ([(0, 1), (0.42, 0.35), (0.3, -0.12), (0, -0.25), (-0.3, -0.12), (-0.42, 0.35), (0, 1)], [(-0.95, -0.1), (-0.65, -0.65), (0, -0.88), (0.65, -0.65), (0.95, -0.1)]),
)


def mark(k, r, y0, y1, ring=True, w=None):
    """Invented infernal mark k (0-3) of radius r about (0, 0), face-local relief from y0 to y1; ring: a rim round it."""
    w = w or max(0.2 * r, fdm_pick(0.7, 1.05))
    out = []
    q = r * (0.68 if ring else 1.0)
    for line in _MARKS[k % len(_MARKS)]:
        d = [cyl_y(a * q, b * q, w / 2, y0, y1, 12) for a, b in line]
        out += [Manifold.batch_hull([a, b]) for a, b in zip(d[:-1], d[1:])]
    if ring:
        out.append(cyl_y(0, 0, r, y0, y1, config.seg(40)) - cyl_y(0, 0, r - w, y0 - 1, y1 + 1, config.seg(40)))
    return U(out)


# Invented letters for rows and panels (`mark` is the single emblem): strokes in a unit cell, x -0.5..0.5, z 0..1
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


# ------------------------------------------------------------------ bone and sinew
def bone(p, q, r=1.0):
    """Long bone from p to q with two knuckles at each end."""
    p, q = np.asarray(p, float), np.asarray(q, float)
    d = (q - p) / np.linalg.norm(q - p)
    e = np.cross(d, (0.3, 0.9, 0.2))
    e = e / np.linalg.norm(e)
    r = max(r, fdm_pick(0.45, 0.6))
    return U([rod(p, q, r, 14)] + [ball(*(c + s * e * r * 0.75), r * 1.25, seg=14) for c in (p, q) for s in (-1, 1)])


def skull(x, y, z, s=2.4, ang=0.0, horns=True):
    """Horned skull resting on z, facing the front, about 2 s wide. Resin: grooves part the 1.24 s wide jaw into up to five equal
    teeth, as many as stay as wide as the minimum feature, and none below three."""
    m = [ball(0, 0.15 * s, 1.25 * s, s, (0.92, 1.05, 0.92), 24), hull([(q * s * 0.62, yy * s, zz * s) for q in (-1, 1) for yy, zz in ((-0.95, 0.85), (-0.95, 0.12), (0.2, 0.9), (0.1, 0.0))]),
         hull([(q * s * 0.8, yy * s, zz * s) for q in (-1, 1) for yy, zz in ((-0.82, 1.5), (-0.7, 1.75), (0.1, 1.6), (0.1, 1.0), (-0.75, 1.15))])]
    cut = [ball(q * s * 0.4, -s * 0.98, s * 1.18, s * 0.27, (1, 1.2, 0.9), 14) for q in (-1, 1)] + [hull([(a * s, yy * s, zz * s) for yy in (-1.5, -0.8) for a, zz in ((-0.14, 0.66), (0.14, 0.66), (0, 0.95))])]
    if not config.FDM:
        n = min(5, int(1.24 * s / (config.min_feature() + 0.24)))
        cut += [box(a - 0.12, a + 0.12, -1.2 * s, -0.85 * s, 0.05 * s, 0.42 * s)
                for a in (1.24 * s * (i / n - 0.5) for i in range(1, n))] if n > 2 else []
    m = D(U(m), cut)
    if horns:
        m = U([m] + [horn([(q * s * 0.7, 0, 1.7 * s), (q * s * 1.25, -0.1 * s, 2.0 * s), (q * s * 1.35, -0.15 * s, 2.6 * s), (q * s * 1.05, -0.1 * s, 3.2 * s)], s * 0.3, fdm_pick(0.35, 0.5), seg=12) for q in (-1, 1)])
    return m.rotate((0, 0, ang)).translate((x, y, z))


def sinew(pts, r=0.9, knots=3):
    """Tendon along pts: a strand that swells at `knots` places."""
    r = max(r, fdm_pick(0.45, 0.6))
    P = np.asarray(pts, float)
    m = [horn(P, r, r, seg=12)]
    for k in range(knots):
        t = (k + 0.5) / knots * (len(P) - 1)
        i = min(int(t), len(P) - 2)
        m.append(ball(*(P[i] + (P[i + 1] - P[i]) * (t - i)), r * 1.5, (1, 1, 1.4), 14))
    return U(m)


# ------------------------------------------------------------------ the damned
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
    m += [hook([(hd[0] + q * 0.8, -2.6, 11.3), (hd[0] + q * 1.8, -2.4, 11.8), (hd[0] + q * 1.8, -1.6, 13.0)], 0.5, fdm_pick(0.35, 0.5), 5, 10)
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
