"""Ethereal Mist Village (#1496): shared set kit.

  mist_plate          ground plate of drifting mist (SDF): billows, spiral eddies, level areas, extra solids blended in.
  mist_column, bank   SDF parts for it: a fluted, twisting column that widens at 45 degrees to carry a raised floor;
                      a heap of rounded billows.
  curl, wisp, drift   scroll of mist; ribbon of mist; a ribbon that carries blocks of masonry away from a broken edge.
  fade                breaks a corner of a solid up into stepped blocks. What is left stays one body.
  star, star_disc, mark, constellation     star motifs and invented marks, flat or face-local.
  window, doorway, rose, door_leaf         pointed openings with star tracery and stepped surrounds: (solid, cutter).
  ashlar, courses, string_course, buttress     wall dress for outer faces, joints for inner faces.
  gable_roof, spire_roof, seat_cut         concave slate roofs with a 45-degree seat in the wall head.
  crystal_row, star_finial, moon_finial    ridge crystals and finials.
  sheet, veil         draped cloth of even thickness from a grid of points.
  lantern             star lantern on a scrolled bracket.
  pale_hearth, star_chart, spiral_stair     interior pieces.

Nothing in the set really floats: every shard, veil and eddy is joined to a wall, a column or a ribbon of mist.
Solids for a wall face are built at the front in face-local coordinates (x along the face, y = 0 the wall surface,
relief towards -y, z up); `put` places them on another side. Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold, Mesh

from detailkit import config
from detailkit.config import fdm_pick
from detailkit.sdf import Ellipsoid, Func, Noise2, Noise3
from village.hell_kit import horn
from village.ud_deepworks import frustum, hull, inset
from village.ud_kit import PH, ball, crystal, lathe, polar, rock, turn  # noqa: F401  (turn, polar: part of the interface)
from village.vkit import CLEAR, D, G, T, U, box, cyl, cyl_y, pointed_shape, prism

SEAT = 1.2                              # width of the 45-degree seat in a wall head
C8 = math.cos(math.pi / 8)


# ------------------------------------------------------------------ placement
def put(m, face, r):
    """Place a face-local solid on an outer face of the rectangle r = (x0, x1, y0, y1); x runs from the middle."""
    xc, yc = (r[0] + r[1]) / 2, (r[2] + r[3]) / 2
    a, x, y = {"front": (0, xc, r[2]), "right": (90, r[1], yc), "back": (180, xc, r[3]), "left": (270, r[0], yc)}[face]
    return m.rotate((0, 0, a)).translate((x, y, 0))


def put_in(m, face, r):
    """Place a face-local solid on the inner face of the wall `face` of the room r (outward = into the room)."""
    xc, yc = (r[0] + r[1]) / 2, (r[2] + r[3]) / 2
    a, x, y = {"back": (0, xc, r[3]), "left": (90, r[0], yc), "front": (180, xc, r[2]), "right": (270, r[1], yc)}[face]
    return m.rotate((0, 0, a)).translate((x, y, 0))


def length(face, r):
    return r[1] - r[0] if face in ("front", "back") else r[3] - r[2]


def extrude(cs, z0, z1):
    return Manifold.extrude(cs, z1 - z0).translate((0, 0, z0))


# ------------------------------------------------------------------ mist (SDF)
def mist_column(x, y, z0, z1, r0, seed, sx=1.0, sy=1.0, waist=0.36, flutes=6, twist=9.0, amp=1.7, clip=None):
    """Twisting column of mist from z0 to z1: narrowest (r0) at `waist` of its height, a spread foot, and above it a
    45-degree flare that carries a floor. sx, sy stretch the plan of the waist, not the flare. clip: rectangle the
    flare stays inside."""
    zw = z0 + waist * (z1 - z0)
    n1 = Noise3(4.5, seed)

    def fn(X, Y, Z):
        dx, dy = X - x, Y - y
        a = np.arctan2(dy, dx)
        c, s = np.cos(a), np.sin(a)
        plan = r0 / np.sqrt((c / sx) ** 2 + (s / sy) ** 2)      # ellipse radius along a
        rise = np.clip(Z - zw, 0, None)
        foot = np.clip(zw - Z, 0, None)
        r = plan + rise + 0.35 * foot ** 1.6
        fl = np.sqrt(np.cos(flutes * a / 2 + math.radians(twist) * (Z - z0) * flutes / 2) ** 2 + 0.02)
        r = r - amp * (1 - fl) + 0.5 * n1(X, Y, Z)
        d = np.maximum(np.maximum((np.sqrt(dx * dx + dy * dy) - r) * 0.6, z0 - Z), Z - z1)
        if clip:
            e = np.maximum(np.maximum(clip[0] - X, X - clip[1]), np.maximum(clip[2] - Y, Y - clip[3]))
            d = np.maximum(d, np.minimum(e + 0.8 * (1 - fl), (Z - zw + 1.0) * 0.7))
        return d
    R = r0 * max(sx, sy) + (z1 - z0) + 1.5
    return ("add", Func(fn, (x - R, y - R, z0), (x + R, y + R, z1)), 0.6)


def bank(x, y, r, h, rng, z=PH, n=6, k=0.45):
    """Heap of rounded billows about r across the middle and h high, as SDF ops."""
    ops = [("add", Ellipsoid((x, y, z), (r * 0.62, r * 0.62, h)), k)]
    a0 = rng.uniform(0, 360)
    for i in range(n):
        q, s = r * rng.uniform(0.45, 0.72), rng.uniform(0.32, 0.5)
        px, py = polar(x, y, q, a0 + 360 * i / n + rng.uniform(-14, 14))
        ops.append(("add", Ellipsoid((px, py, z), (r * s, r * s, h * rng.uniform(0.45, 0.8))), k))
    return ops


def mist_plate(nx, ny, seed, flat=(), eddies=(), ops=(), rough=1.25, margin=0.2, h=0.3):
    """Ground plate of nx x ny squares covered in low mist. flat: areas kept level at PH, (x, y, r) or
    (x0, x1, y0, y1). eddies: (x, y, r, hand) spiral swirls. ops: SDF ops blended into the mist, clipped to the
    plate."""
    hx, hy = nx * G / 2 - margin, ny * G / 2 - margin
    n1, n2, w1, w2 = Noise2(6.5, seed), Noise2(2.9, seed + 1), Noise2(9.0, seed + 2), Noise2(9.0, seed + 3)
    pitch = fdm_pick(2.5, 3.2)

    def fn(X, Y, Z):
        qx, qy = X + 3.2 * w1(X, Y), Y * 1.7 + 3.2 * w2(X, Y)      # warped and stretched: streaks along x
        b = rough * (0.9 * np.abs(n1(qx, qy)) ** 0.8 + 0.35 * np.abs(n2(qx, qy)) ** 0.8)      # sharp creases, round tops
        for ex, ey, er, hand in eddies:
            dx, dy = X - ex, Y - ey
            rho = np.sqrt(dx * dx + dy * dy)
            s = 0.5 + 0.5 * np.cos(np.arctan2(dy, dx) * hand + 2 * np.pi * rho / pitch)
            w = np.clip((er - rho) / 1.6, 0, 1)
            b = b * (1 - w) + (0.15 + 1.05 * np.sqrt(s) * (1.15 - 0.5 * rho / er)) * w
        m = np.ones_like(b)
        for f in flat:
            if len(f) == 3:
                e = np.sqrt((X - f[0]) ** 2 + (Y - f[1]) ** 2) - f[2]
            else:
                e = np.maximum(np.maximum(f[0] - X, X - f[1]), np.maximum(f[2] - Y, Y - f[3]))
            m = m * np.clip(e / 1.5, 0, 1)
        d = (Z - PH - b * m) * 0.7
        ed = np.minimum(hx - np.abs(X), hy - np.abs(Y))
        return np.maximum(np.maximum(d, (Z - (PH - 0.7) - ed) * 0.7), -ed)
    allops = [("add", Func(fn, (-hx, -hy, -1.0), (hx, hy, PH + 2.4)), 0.0)] + list(ops)
    return rock(allops, h) ^ box(-hx, hx, -hy, hy, 0.0, 400.0)


# ------------------------------------------------------------------ ribbons of mist
def wisp(pts, r0=0.8, r1=0.55, seg=14):
    """Ribbon of mist through pts, never thinner than the print target allows."""
    return horn(pts, max(r0, fdm_pick(0.6, 0.72)), max(r1, fdm_pick(0.45, 0.6)), seg=seg)


def curl_points(p, s, ang, hand=1, turns=1.35, lift=0.0, n=11):
    """Points of a scroll that starts at p, rises and rolls over: vertical plane towards `ang` (0 = +x), s its height."""
    c, d = np.asarray(p, float), np.array([math.cos(math.radians(ang)), math.sin(math.radians(ang)), 0.0])
    out = []
    for i in range(n):
        t = i / (n - 1)
        q = s * 0.5 * (1 - 0.72 * t)
        a = -90 + 360 * turns * t
        out.append(tuple(c + d * (q * math.cos(math.radians(a)) + s * 0.10 * t) * hand + np.array([0, 0, s * 0.5 + q * math.sin(math.radians(a)) + lift * t])))
    return out


def curl(x, y, z, s, ang=0.0, r=0.95, turns=1.35):
    """Standing scroll of mist, s mm tall, rooted at (x, y, z)."""
    P = curl_points((x, y, z), s, ang, turns=turns)
    return U([wisp(P, r, r * 0.62), ball(*P[-1], max(r * 0.95, fdm_pick(0.7, 0.8)), seg=14), ball(*P[0], r * 1.25, seg=14)])


def shard(x, y, z, s, rng):
    """Block of masonry about s mm across that tumbles away: it stands on a corner, so it prints without supports."""
    a, b, c = s * rng.uniform(0.85, 1.1), s * rng.uniform(0.6, 0.8), s * rng.uniform(0.6, 0.8)
    m = box(-a / 2, a / 2, -b / 2, b / 2, -c / 2, c / 2).rotate((45 + rng.uniform(-5, 5), 0, 0)).rotate((0, 35.3 + rng.uniform(-4, 6), 0))
    return m.rotate((0, 0, rng.uniform(0, 360))).translate((x, y, z))


def smooth(pts, k=5):
    """Catmull-Rom curve through pts, k points a span."""
    P = np.asarray(pts, float)
    Q = np.vstack([2 * P[0] - P[1], P, 2 * P[-1] - P[-2]])
    out = [P[0]]
    for i in range(1, len(Q) - 2):
        a, b, c, d = Q[i - 1:i + 3]
        for t in np.arange(1, k + 1) / k:
            out.append(0.5 * (2 * b + (c - a) * t + (2 * a - 5 * b + 4 * c - d) * t ** 2 + (3 * b - a - 3 * c + d) * t ** 3))
    return np.array(out)


def drift(pts, rng, n=4, s0=4.2, s1=2.2, r=0.8, end=4.0, ang=0.0):
    """Ribbon of mist through pts that carries n shards on alternate sides, large near the wall and small at the far
    end, and rolls up in a scroll `end` mm tall."""
    P = smooth(pts)
    cum = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(P, axis=0), axis=1))])
    cum /= cum[-1]
    at = lambda t: np.array([np.interp(t, cum, P[:, i]) for i in range(3)])
    out = []
    for k in range(n):
        t = (k + 0.65) / (n + 0.2)
        s = s0 + (s1 - s0) * k / max(1, n - 1)
        d = at(min(1, t + 0.05)) - at(max(0, t - 0.05))
        side = np.array([d[1], -d[0], 0.0]) / max(1e-6, math.hypot(d[0], d[1])) * (1 if k % 2 else -1)
        out.append(shard(*(at(t) + side * s * 0.26), s, rng))
    path = [tuple(p) for p in pts]
    if end:
        C = curl_points(P[-1], end, ang)
        path += C[1:]
        out.append(ball(*C[-1], max(0.8, fdm_pick(0.7, 0.8)), seg=14))
    return U([wisp(path, r, r * 0.72)] + out)


def fade(m, corner, zs, reach, rng, cell=(4.2, 4.2, 3.6), ang=0.0, rand=2.2, sides=(-1, -1), first=T + 0.7):
    """m with the part round `corner` = (x, y), a point on the outer wall face, broken away in stepped blocks. sides:
    where the solid lies from the corner along each axis of the block grid (-1, 1, or 0 = both ways); on a one-sided
    axis the first block is `first` long and takes the full wall thickness, so no sliver of a wall is left. reach: function of z giving how
    far everything is gone. zs = (z0, z1): from there up to the wall head. ang turns the block grid. Loose blocks are dropped."""
    zs = np.linspace(zs[0], zs[1], max(1, round((zs[1] - zs[0]) / cell[2])) + 1)      # whole rows, no sliver at the top
    zs[-1] += 1.0
    R = max(reach(z) for z in zs) + rand

    def cells(side, a, off):
        """(near edge, far edge, distance of the middle) of the blocks along one axis."""
        n = int(R / a) + 2
        if side == 0:
            return [((i + off - 0.5) * a, (i + off + 0.5) * a, abs(i + off) * a) for i in range(-n, n + 1)]
        out, q = [(-60.0, first, 0.0)], first
        for i in range(n):
            w = a * (0.5 + off) if i == 0 else a
            out.append((q, q + w, q + w / 2 - first / 2))
            q += w
        return [(lo, hi, d) if side > 0 else (-hi, -lo, d) for lo, hi, d in out]
    cut = []
    for k, (z, zt) in enumerate(zip(zs[:-1], zs[1:])):
        off = (k % 2) * 0.5
        e = 0.02 + 0.013 * (k % 3)                              # no two blocks end in the same plane
        for xa, xb, dx in cells(sides[0], cell[0], off):
            for ya, yb, dy in cells(sides[1], cell[1], off):
                if dx + dy < reach((z + zt) / 2) + rng.uniform(-rand, 0):
                    cut.append(box(xa - e, xb + e, ya - e, yb + e, z - 0.01, zt + 0.01))
    r = D(m, [U(cut).rotate((0, 0, ang)).translate((*corner, 0))])
    parts = r.decompose()
    return max(parts, key=lambda p: p.volume()) if len(parts) > 1 else r


# ------------------------------------------------------------------ stars
def star(r, n=8, q=0.40, short=0.76, turn_=0.0):
    """Star as a CrossSection: n points, every second one `short` as long; q: depth of the notches."""
    if config.FDM:                                              # broader arms; small stars keep four points
        n, q = (4 if r < 1.9 else n), max(q, 0.5)
    p = []
    w = fdm_pick(0.16, 0.3) * min(1.0, 2.0 / r)                  # blunt tips
    for k in range(n):
        R = r * (1.0 if k % 2 == 0 else short)
        a = 2 * math.pi * k / n + math.radians(turn_ + 90)
        b = a + math.pi / n
        p += [(R * math.cos(a) + r * w * math.sin(a), R * math.sin(a) - r * w * math.cos(a)), (R * math.cos(a) - r * w * math.sin(a), R * math.sin(a) + r * w * math.cos(a)), (r * q * math.cos(b), r * q * math.sin(b))]
    return CrossSection([p])


def upright(cs, y0, y1):
    """CrossSection (x, z) as face-local relief from y0 to y1."""
    return Manifold.extrude(cs, y1 - y0).rotate((90, 0, 0)).translate((0, y1, 0))


def star_disc(x, y, z, r, h=0.5, ring=True, ang=0.0):
    """Paving stone with a raised star inlay, its foot 0.8 mm under z."""
    m = [cyl(x, y, z - 0.8, r, 0.8 + 0.15, config.seg(48)), extrude(star(r * 0.72), z, z + h).rotate((0, 0, ang)).translate((x, y, 0))]
    if ring and r > 3:
        w = fdm_pick(0.7, 1.0)
        m.append(cyl(x, y, z, r, h, config.seg(48)) - cyl(x, y, z - 1, r - w, h + 2, config.seg(48)))
    return U(m)


def _line(pts, w, y0, y1):
    d = [cyl_y(a, b, w / 2, y0, y1, 12) for a, b in pts]
    return [Manifold.batch_hull([a, b]) for a, b in zip(d[:-1], d[1:])]


def mark(k, r, y0, y1):
    """Invented mark k (0-2) of radius r about (0, 0), face-local relief: a star inside a broken ring; a scroll of mist
    with three sparks; a tall lozenge between two ripples."""
    w = max(0.2 * r, fdm_pick(0.7, 1.15))
    y0 = max(y0, y1 - fdm_pick(9.0, 0.85))                      # lower relief on FDM, where its edges are blunt
    if k % 3 == 0:
        a = np.radians(np.linspace(-65, 245, 26))
        return U(_line([(r * math.cos(t), r * math.sin(t)) for t in a], w, y0, y1) + [upright(star(r * 0.62), y0, y1)])
    if k % 3 == 1:
        a = np.linspace(0, 1, 26)
        P = [(r * (0.92 - 0.62 * t) * math.cos(-0.5 * math.pi + 3.0 * math.pi * t), r * (0.92 - 0.62 * t) * math.sin(-0.5 * math.pi + 3.0 * math.pi * t) + 0.05 * r) for t in a]
        s = [cyl_y(r * x, r * z, w * 0.62, y0, y1, 12) for x, z in ((-0.8, -0.85), (0.72, -0.85), (1.12, -0.35))]
        return U(_line(P, w, y0, y1) + s)
    out = _line([(0, r), (0.36 * r, 0), (0, -r), (-0.36 * r, 0), (0, r)], w, y0, y1)
    for s in (-1, 1):
        for q in (0.72, 1.12):
            out += _line([(s * r * q * math.cos(t), r * q * math.sin(t)) for t in np.radians(np.linspace(-38, 38, 7))], w, y0, y1)
    return U(out)


def constellation(pts, links, s, y0, y1, r=1.0):
    """Stars at pts (x, z) * s joined by the lines `links`, face-local relief."""
    w, r = fdm_pick(0.75, 1.2), r * fdm_pick(1.0, 1.35)
    y0 = max(y0, y1 - fdm_pick(9.0, 0.85))
    out = []
    for i, j in links:
        out += _line([(pts[i][0] * s, pts[i][1] * s), (pts[j][0] * s, pts[j][1] * s)], w, y0 + 0.15, y1)
    return U(out + [upright(star(r * (1.25 if i % 3 == 0 else 0.95)), y0, y1).translate((x * s, 0, z * s)) for i, (x, z) in enumerate(pts)])


# ------------------------------------------------------------------ openings (face-local, wall from y = 0 to t)
def _ring(u, z0, w, h, y0, y1, g0, g1):
    return pointed_shape(u, z0, w, h, y0, y1, grow=g1) - pointed_shape(u, z0 - 5, w, h + 5, y0 - 1, y1 + 1, grow=g0)


def window(u, z0, w, h, t=T, sill=True, tracery=True, inner=True):
    """Pointed window: two-step surround, sill on a 45-degree corbel, and tracery of two lancets under a star.
    Returns (solid, cutter)."""
    cut = pointed_shape(u, z0, w, h, -4, t + 4)
    out = [_ring(u, z0, w, h, -0.95, 0.4, -0.02, 1.1), _ring(u, z0, w, h, -0.45, 0.4, 1.0, 2.2)]
    if inner:
        out.append(_ring(u, z0, w, h, t - 0.4, t + 0.6, -0.02, 1.2))
    if sill:
        a = w / 2 + 2.6
        out.append(hull([(u + s * q, y, z) for s in (-1, 1) for q, y, z in ((a, 0.4, z0), (a, -1.5, z0), (a, -1.5, z0 - 1.0), (a - 1.4, 0.4, z0 - 2.9), (a - 1.4, 0.0, z0 - 2.5))]))
    if tracery:
        b, yt = fdm_pick(0.85, 1.3), fdm_pick(0.6, 0.75)
        y0, y1 = t / 2 - yt, t / 2 + yt
        zs = z0 + h - w * math.sqrt(3) / 2
        hs = zs - z0 + w * 0.32
        bars = [pointed_shape(u + s * w / 4, z0 - 1, w / 2, hs + 1, y0, y1, grow=b / 2) - pointed_shape(u + s * w / 4, z0 - 2, w / 2, hs + 2, y0 - 1, y1 + 1, grow=-b / 2) for s in (-1, 1)]
        zc = zs + w * 0.42
        bars.append(upright(star(w * 0.25, 4, 0.36), y0, y1).translate((u, 0, zc)))
        bars.append(box(u - b / 2, u + b / 2, y0, y1, z0 - 0.5, z0 + h + 0.5))
        bars.append(box(u - w, u + w, y0, y1, zc - b / 2, zc + b / 2))
        out.append(U(bars) ^ pointed_shape(u, z0 - 0.3, w, h + 0.3, y0 - 1, y1 + 1, grow=0.3))
    return U(out), cut


def doorway(u, z0, w, h, t=T, crest=True):
    """Pointed doorway: three stepped orders on moulded blocks, slim shafts in the jambs, a star over the apex.
    Returns (solid, cutter)."""
    cut = pointed_shape(u, z0, w, h, -5, t + 4)
    out = [_ring(u, z0, w, h, -y, 0.4, g0, g1) for y, g0, g1 in ((0.6, -0.02, 1.0), (1.2, 0.9, 2.1), (1.8, 2.0, 3.0))]
    out.append(_ring(u, z0, w, h, t - 0.4, t + 0.6, -0.02, 1.4))
    zs = z0 + h - w * math.sqrt(3) / 2
    for s in (-1, 1):
        x = u + s * (w / 2 + 1.75)
        out += [hull([(x + i * a, y, z) for i in (-1, 1) for a, y, z in ((1.6, 0.4, z0 - 0.4), (1.6, -2.3, z0 - 0.4), (1.6, -2.3, z0 + 2.0), (1.6, 0.4, z0 + 2.6), (1.1, -1.7, z0 + 2.6))]),
                cyl(x, -1.4, z0, 0.75, zs - z0, 16),
                lathe([(0, -1.0), (0.75, -1.0), (1.3, 0), (1.3, 0.8), (0, 0.8)], x, -1.4, zs, 16)]
    if crest:
        za = z0 + h + 3.0
        out += [upright(star(2.9), -1.7, 0.4).translate((u, 0, za + 1.6)), upright(star(1.4, 4), -2.2, 0.4).translate((u, 0, za + 1.6))]
    return U(out), cut


def rose(u, z, r, t=T, n=8):
    """Round window with a star of tracery. Its crown spans little enough to print upright. Returns (solid, cutter)."""
    s = config.seg(56)
    b, yt = fdm_pick(0.85, 1.3), fdm_pick(0.6, 0.75)
    cut = cyl_y(u, z, r, -4, t + 4, s)
    out = [cyl_y(u, z, r + g1, -y, 0.4, s) - cyl_y(u, z, r + g0, -5, 5, s) for y, g0, g1 in ((0.95, -0.02, 1.1), (0.45, 1.0, 2.1))]
    y0, y1 = t / 2 - yt, t / 2 + yt
    bars = [box(-b / 2, b / 2, y0, y1, 0, r + 0.3).rotate((0, 360 * k / n, 0)) for k in range(n)]
    bars += [upright(star(r * 0.55, n, 0.52, 0.8), y0, y1), cyl_y(0, 0, r * 0.68 + b / 2, y0, y1, s) - cyl_y(0, 0, r * 0.68 - b / 2, y0 - 1, y1 + 1, s)]
    out.append(U(bars).translate((u, 0, z)))
    return U(out), cut


def door_leaf(w, h, t=None):
    """Pointed plank leaf standing on z = 0, hinge edge at x = 0, free edge at x = w, thickness from y = 0 to t, with
    star-ended straps on both sides."""
    t = t or fdm_pick(1.6, 2.0)
    m = pointed_shape(w / 2, 0, w, h, 0, t)
    g = [box(x - 0.17, x + 0.17, y, y + 0.6, 0.8, h) for x in np.arange(2.7, w - 1, 2.7) for y in (-0.3, t - 0.3)]
    m = D(m, g)
    s = fdm_pick(0.9, 1.2)
    for z in (h * 0.16, h * 0.55):
        m = U([m, box(0, w * 0.62, -0.4, t + 0.4, z - s / 2, z + s / 2), upright(star(fdm_pick(1.7, 2.2)), -0.4, t + 0.4).translate((w * 0.62, 0, z))])
    return U([m, ball(w - 1.6, -0.5, h * 0.36, 0.85, seg=14), ball(w - 1.6, t + 0.5, h * 0.36, 0.85, seg=14)])


# ------------------------------------------------------------------ wall dress
def ashlar(L, z0, z1, rng, course=(3.5, 4.3), size=(5.0, 9.0), quoins=True, proud=(0.12, 0.4)):
    """Dressed pale stone for a face of length L: blocks with a chamfered edge, a few of them starred."""
    gap = fdm_pick(0.35, 0.55)
    out, z, row = [], z0, 0
    while z < z1 - 0.01:
        h = rng.uniform(*course)
        if z1 - z - h < 2.2:
            h = z1 - z
        x = -L / 2
        first = True
        while x < L / 2 - 0.01:
            w = (4.8 if row % 2 else 3.2) if quoins and first else rng.uniform(*size)
            rest = L / 2 - x - w
            tail = (3.2 if row % 2 else 4.8) if quoins else 3.0
            if rest < tail + 2.6 and rest > 0.01:
                w = L / 2 - x - tail if abs(rest - tail) > 0.01 and L / 2 - x - tail > 2.0 else w
            if L / 2 - x - w < 1.5:
                w = L / 2 - x
            p = 0.55 if quoins and (first or x + w > L / 2 - 0.02) else rng.uniform(*proud)
            a, b, c, d = x + gap / 2, x + w - gap / 2, z + gap / 2, z + h - gap / 2
            if x <= -L / 2 + 0.01:
                a = x - (p if quoins else 0)
            if x + w >= L / 2 - 0.01:
                b = x + w + (p if quoins else 0)
            q = 0.3
            out.append(hull([(i, 0.3, j) for i in (a, b) for j in (c, d)] + [(i, -p + 0.12, j) for i in (a, b) for j in (c, d)] + [(i, -p, j) for i in (a + q, b - q) for j in (c + q, d - q)]))
            x += w
            first = False
        z += h
        row += 1
    return U(out)


def courses(L, z0, z1, rng, dep=0.35, course=(3.5, 4.3), size=(5.5, 9.0)):
    """Cutter: ashlar joints for a flat inner face (face-local, the wall towards +y)."""
    g = fdm_pick(0.32, 0.5)
    out, z = [], z0
    while z < z1 - 1.5:
        h = rng.uniform(*course)
        x = -L / 2 + rng.uniform(2, size[0])
        zt = min(z + h, z1)
        while x < L / 2 - 1.2:
            out.append(box(x - g / 2, x + g / 2, -0.5, dep, z, zt))
            x += rng.uniform(*size)
        z = zt
        if z < z1 - 1.0:
            out.append(box(-L / 2, L / 2, -0.5, dep, z - g / 2, z + g / 2))
    return U(out)


def string_course(r, z, p=0.9, h=1.5):
    """Moulded band round the rectangle r: 45 degrees below, a slope above."""
    e = inset(r, -p)
    m = U([frustum(inset(r, 0.3), z - p - 0.3, e, z), box(*e, z - 0.01, z + h * 0.45), frustum(e, z + h * 0.44, inset(r, 0.3), z + h * 0.45 + p)])
    return m - box(*inset(r, 1.0), z - 9, z + 9)


def buttress(h, w=3.0, reach=2.6, gem=True):
    """Two-stage buttress with sloped offsets and a crystal on the upper one, face-local, standing on z = 0."""
    hm = h * 0.52
    r2 = reach * 0.58
    out = [box(-w / 2, w / 2, -reach, 0.4, -0.3, hm), hull([(i * w / 2, y, z) for i in (-1, 1) for y, z in ((-reach, hm - 0.01), (0.4, hm - 0.01), (0.4, hm + reach * 1.3), (-r2, hm + (reach - r2) * 1.3))]),
           box(-w * 0.42, w * 0.42, -r2, 0.4, hm, h - r2 * 1.5), hull([(i * w * 0.42, y, z) for i in (-1, 1) for y, z in ((-r2, h - r2 * 1.5 - 0.01), (0.4, h - r2 * 1.5 - 0.01), (0.4, h))]),
           hull([(i * (w / 2 + 0.45), y, z) for i in (-1, 1) for y, z in ((-reach - 0.45, -0.3), (0.4, -0.3), (-reach - 0.45, 1.6), (0.4, 2.2))])]
    m = U(out)
    m = D(m, [box(-0.35, 0.35, -reach - 1, -reach + 0.35, 3.2, hm - 1.2)])
    if gem:
        m = U([m, crystal(0, -r2 + 0.2, hm + 0.6, 0.85, 5.0)])
    return m


# ------------------------------------------------------------------ roofs
def seat_cut(inn, z, z0=None):
    """Cutter for a room `inn` up to the wall head z: 45-degree seat for a lift-off roof."""
    out = [frustum(inset(inn, 0.0), z - SEAT, inset(inn, -SEAT - 0.5), z + 0.5)]
    return U(out + ([box(*inn, z0, z + 1)] if z0 is not None else []))


def _seat(inn, z, depth=3.0):
    c = CLEAR
    return U([box(*inset(inn, c), z - depth, z - SEAT + 0.01), frustum(inset(inn, c), z - SEAT, inset(inn, -SEAT + c), z + 0.02)])


def _rows(X, H, n, lap):
    """Slate rows of a concave slope. X(t): half width at the height fraction t. Returns (outline right side from the
    eave up, [(quad of the slate layer)])."""
    line, quads = [], []
    bt = fdm_pick(0.55, 0.7)
    for k in range(n):
        a, b = H * k / n, H * (k + 1) / n
        xa, xb = X(k / n), X((k + 1) / n)
        if k:
            line.append((xa, a - lap))
        line += [(xa + lap, a), (xa + lap, a + bt)]
        quads.append([(xa - 0.1, a - lap - 0.2), (xa + lap + 5, a - lap - 0.2), (xa + lap + 5, b - lap), (xb, b - lap), (xa + 0.02, a + 0.3)])
    return line, quads


def _core(X, H, over, t, a0):
    """Right half of the hollow under a slope X(t), as (half width, height over the wall head) from the seat up."""
    c = [(X(q) - t, H * q + over) for q in np.linspace(0, 1, 15) if X(q) - t > 0.4]
    return [(a0, -5.0), (a0, 0.0)] + [p for p in c if p[0] < a0 - 0.05] + [(0.0, c[-1][1] + c[-1][0])]


def gable_hollow(r, z, H, over=1.7, bow=1.3, t=2.7):
    """Room inside a gable_roof of the same measures."""
    xc, hw = (r[0] + r[1]) / 2, (r[1] - r[0]) / 2
    X = lambda q: 0.5 + (hw + over - 0.5) * (1 - q) ** bow
    inn = inset(r, T)
    core = _core(X, H, over, t, hw - T - 1.5)
    C = CrossSection([core + [(-a, b) for a, b in core[-2::-1]]])
    solid = lambda a, b: Manifold.extrude(C, b - a).rotate((90, 0, 0)).translate((xc, b, z))
    return solid(inn[2] + 1.9, inn[3] - 1.9) + (solid(inn[2], inn[3]) ^ box(-999, 999, -999, 999, z + 2.2, 999))      # gable walls T thick above the seat


def gable_roof(r, z, H, rng, n=9, over=1.7, rake=None, bow=1.3, t=2.7, lap=None, gable="rose", plain=(0, 0.0), joints=None):
    """Lift-off roof for the wall rectangle r and wall head z, ridge along Y at z + H + over: concave slate slopes that
    flare at the eaves (never flatter than 45 degrees for H >= bow * half width), ashlar gables with a rose window or
    a pair of lancets, a seat that fits `seat_cut` and a hollow inside.
    plain = (rows, length): the lowest rows have no joints that near the front, where a turret cuts into them.
    joints: dict that receives the joints of every row, for fade_gable. Returns the roof; ridge crystals are separate."""
    lap, rake = lap or fdm_pick(0.75, 0.95), rake or fdm_pick(1.2, 1.6)
    xc, hw = (r[0] + r[1]) / 2, (r[1] - r[0]) / 2
    inn = inset(r, T)
    W = hw + over
    X = lambda q: 0.5 + (W - 0.5) * (1 - q) ** bow
    line, quads = _rows(X, H, n, lap)
    right = [(hw, 0.0), (W + lap, over + lap), (W + lap, over + lap + fdm_pick(0.5, 0.7))] + [(a, b + over) for a, b in line[2:]] + [(X(1.0), H + over)]
    P = right + [(-a, b) for a, b in right[::-1]]
    y0, y1 = r[2] - rake, r[3] + rake
    solid = lambda poly, a, b: Manifold.extrude(CrossSection([poly]), b - a).rotate((90, 0, 0)).translate((xc, b, z))
    full = solid(P, y0, y1)
    hollow = gable_hollow(r, z, H, over, bow, t)
    verge = [(a - fdm_pick(1.9, 3.0), b - 0.2) for a, b in right if a > 2.0]      # open the overhang in front of each gable wall
    verge = verge + [(0.0, verge[-1][1] + 0.1)] + [(-a, b) for a, b in verge[::-1]]
    m = [D(full, [solid(verge, r[2] - 9, r[2]), solid(verge, r[3], r[3] + 9)]), _seat(inn, z)]
    gw = fdm_pick(0.17, 0.28)
    cu = []
    for k, qd in enumerate(quads):
        q = [(a, b + over) for a, b in qd]
        for s in (-1, 1):
            y = y0 + rng.uniform(1.4, 4.2) + (plain[1] if k < plain[0] else 0.0)
            row = [] if joints is None else joints.setdefault((s, k), [])
            while y < y1 - 1.3:
                row.append(y)
                cu.append(solid([(s * a, b) for a, b in q][::s], y - gw, y + gw))
                y += rng.uniform(3.6, 5.4)
    m = D(D(U(m), cu), [hollow])
    face = solid(verge, -200, 200)
    adds, cuts = [], []
    for f in ("front", "back"):
        L = 2 * hw
        blocks = ashlar(L, z, z + H * 0.93, rng, quoins=False)
        if gable == "rose":
            zr = z + over + H * 0.27
            q = min(hw * 0.27, 6.4)
            sol, c = rose(0, zr, q)
            mk = upright(star(fdm_pick(min(2.2, hw * 0.1), 2.6)), -0.9, 0.3).translate((0, 0, zr + q + 5.2)) if hw > 14 and f == "front" else None
        else:
            pair = [window(s * 3.7, z + 3.2, 4.6, 11.0, sill=True) for s in (-1, 1)]
            sol, c = U([p[0] for p in pair]), U([p[1] for p in pair])
            mk = None
        blocks = D(blocks, [c, U([sol])])
        adds.append(put(U([blocks, mk]), f, r) ^ face)
        adds.append(put(sol, f, r))
        cuts.append(put(D(c, [sol]), f, r))
    # ridge roll
    adds.append(box(xc - 1.1, xc + 1.1, y0, y1, z + H + over - 1.6, z + H + over + 0.8))
    return U([D(m, cuts)] + adds)


def spire_roof(x, y, a, z, H, rng, n=11, over=1.8, bow=1.45, t=2.6, lap=None, joints=None):
    """Lift-off eight-sided spire for an octagonal room of outer apothem a (flat sides to the axes) and wall head z:
    concave slate faces, ribs on the hips, seat ring and hollow. Its top is at z + over + H."""
    lap = lap or fdm_pick(0.75, 0.95)
    X = lambda q: 0.7 + (a + over - 0.7) * (1 - q) ** bow
    line, quads = _rows(X, H, n, lap)
    prof = [(0, 0), (a, 0), (a + over + lap, over + lap), (a + over + lap, over + lap + fdm_pick(0.5, 0.7))] + [(p, q + over) for p, q in line[2:]] + [(0.7, H + over), (0, H + over)]
    oct_ = lambda P: Manifold.revolve(CrossSection([[(p / C8, q) for p, q in P]]), 8).rotate((0, 0, 22.5)).translate((x, y, z))
    m = [oct_(prof), oct_([(0, -3.0), (a - T - CLEAR, -3.0), (a - T - CLEAR, -SEAT), (a - T + SEAT - CLEAR, 0.02), (0, 0.02)])]
    cu, gw = [], fdm_pick(0.17, 0.28)
    for k in range(n):
        q = [(-p, w + over + z) for p, w in quads[k]]
        L = 2 * X((k + 1) / n) * math.tan(math.pi / 8)          # at the top of the row, where it is narrowest
        for f in range(8):
            u = -L / 2 + 1.3 + rng.uniform(0.0, 2.4)
            row = [] if joints is None else joints.setdefault((f, k), [])
            while u < L / 2 - 1.3:
                row.append(u)
                cu.append(turn(prism(q, u - gw, u + gw), x, y, 45 * f))
                u += rng.uniform(3.4, 5.2)
    core = [(0, -5.0)] + _core(X, H, over, t, a - T - 1.7)
    m = D(D(U(m), cu), [oct_(core)])
    rr = fdm_pick(0.6, 0.7)
    ribs = []
    for f in range(8):
        P = [(*polar(x, y, (X(q) + lap * 0.75) / C8, 45 * f + 22.5), z + over + H * q) for q in np.linspace(0.0, 1.0, 13)]
        b = [ball(*p, rr, seg=10) for p in P]
        ribs += [Manifold.batch_hull([p, q]) for p, q in zip(b[:-1], b[1:])]
        ribs.append(crystal(*polar(x, y, (a + over) / C8 - 0.9, 45 * f + 22.5), z + over + 0.9, 0.95, 5.2))
    return U([m] + ribs)


def _biggest(m):
    return max(m.decompose(), key=lambda p: p.volume())


def _row_cutters(X, z, H, n, over, t, a0, lap, rows):
    """For each of the lowest `rows` slate rows (corners, both): corners (half width, z) of a block that takes away
    just that row, cut square to the slope; both: so near the ridge that both slopes go together."""
    core = np.array(_core(X, H, over, t, a0)).T[::-1]
    q = np.linspace(0, 1, n + 1)
    p = [np.array([X(a), z + over + H * a - lap]) for a in q]
    d = [np.array([H, X(max(0, a - 0.02)) - X(min(1, a + 0.02))]) / [1.0, min(1, a + 0.02) - max(0, a - 0.02)] for a in q]
    d = [v / np.linalg.norm(v) for v in d]                      # outward normal of the slope at every row end
    out = []
    for k in range(rows):
        low = [np.array([np.interp(p[1][1] - z, *core) - 2.0, z - 4.0]), np.array([a0 + 60, z - 4.0])] if k == 0 else [p[k] - d[k] * (t + 1.8), p[k] + d[k] * 12]
        out.append((low + [p[k + 1] + d[k + 1] * 12, p[k + 1] - d[k + 1] * (t + 1.8)], np.interp(p[k + 1][1] - z, *core) < 2.4))
    return out


def _nearest(v, q):
    return min(q, key=lambda a: abs(a - v)) if q else v


def fade_gable(m, r, z, H, rng, n, over, bow, slope, wall, joints, t=2.7, lap=None):
    """Break up the rear right part of a gable_roof of the same measures, row by row along the joints, so that no
    sliver of slate is left. slope = (at the eave, at the ridge): how far from the back the slope is gone. wall: how
    much of the gable wall is gone, from its right end."""
    lap = lap or fdm_pick(0.75, 0.95)
    xc, hw = (r[0] + r[1]) / 2, (r[1] - r[0]) / 2
    X = lambda q: 0.5 + (hw + over - 0.5) * (1 - q) ** bow
    e = [z - 4.0] + [z + over + H * k / n - lap for k in range(1, n)] + [z + H + over + 30.0]
    cut, top = [], None
    for k, (c, both) in enumerate(_row_cutters(X, z, H, n, over, t, hw - T - 1.5, lap, n)):
        d = max(2.4, slope[0] + (slope[1] - slope[0]) * k / (n - 1) + (1.9 if k % 2 else -1.9) * rng.uniform(0.5, 1.0))
        y0, y1 = _nearest(r[3] - d, joints[1, k]), r[3] + 9
        for s in ((1, -1) if both else (1,)):
            cut.append(hull([(xc + s * a, y, b) for a, b in c for y in (y0, y1)]))
        top = y0
        cut.append(box(xc + hw - wall + rng.uniform(-1.0, 1.0), xc + 60, r[3] - T - 0.7, y1, e[k] - 0.01, e[k + 1] + 0.01))
    cut.append(box(xc - 60, xc + 60, top, r[3] + 9, z + H + over - 2.4, z + H + over + 30))      # the ridge roll
    return _biggest(D(m, cut))


def fade_spire(m, x, y, a, z, H, rng, n, over, bow, face, rows, joints, t=2.6):
    """Break the lower rows of one face of a spire_roof of the same measures away between its hips; face: 0 = front,
    counted anticlockwise."""
    X = lambda q: 0.7 + (a + over - 0.7) * (1 - q) ** bow
    cut = []
    for k, (c, _) in enumerate(_row_cutters(X, z, H, n, over, t, a - T - 1.7, fdm_pick(0.75, 0.95), rows)):
        w = (X((k + 1) / n) * math.tan(math.pi / 8) - 1.7) * (1.0 - 0.45 * k / rows)      # half width between the hip ribs
        q = joints[face, k]
        u0, u1 = [_nearest(s * w * rng.uniform(0.7, 1.0), [u for u in q if u * s > 0]) for s in (-1, 1)]
        cut.append(turn(hull([(u, -p, q) for p, q in c for u in (u0, u1)]), x, y, 45 * face))
    return _biggest(D(m, cut))


def crystal_row(p, q, z, rng, n=7, h=(3.5, 8.0), r=(0.85, 1.3), peak=0.5):
    """Row of slender upright crystals from p to q = (x, y), tallest at the fraction `peak` of the way."""
    out = []
    for k in range(n):
        t = (k + 0.5) / n
        e = 1 - min(1.0, abs(t - peak) / max(peak, 1 - peak))
        hh = h[0] + (h[1] - h[0]) * e * rng.uniform(0.8, 1.0) + (0.9 if k % 2 else 0.0)
        out.append(crystal(p[0] + (q[0] - p[0]) * t, p[1] + (q[1] - p[1]) * t, z, r[0] + (r[1] - r[0]) * e, hh, rng.uniform(0, 5), rng.uniform(0, 360), 15))
    return U(out)


def star_finial(x, y, z, r=2.6, h=3.0):
    """Eight-pointed faceted star on a tapering stem."""
    c = z + h + r
    e = fdm_pick(0.18, 0.42)
    out = [lathe([(0, -0.8), (1.2, -0.8), (0.65, h * 0.6), (0.65, h + r * 0.6), (0, h + r * 0.6)], x, y, z, 16)]
    for k in range(8):
        a = math.radians(45 * k)
        R = r * (1.0 if k % 2 == 0 else 0.68)
        w = r * 0.3
        d, s = np.array([math.sin(a), 0, math.cos(a)]), np.array([math.cos(a), 0, -math.sin(a)])
        o = np.array([x, y, c])
        out.append(hull([o + s * w * i for i in (-1, 1)] + [o + np.array([0, j * w * 1.1, 0]) for j in (-1, 1)] + [o - d * w] + [o + d * R + s * e * i + np.array([0, e * j, 0]) for i in (-1, 1) for j in (-1, 1)]))
    return U(out)


def moon_finial(x, y, z, r=3.6, h=2.4):
    """Crescent on a stem, horns up, with a long crystal standing between the horns."""
    w = fdm_pick(1.3, 1.6)
    m = cyl_y(0, 0, r, -w / 2, w / 2, config.seg(48)) - cyl_y(0, r * 0.42, r * 0.72, -w, w, config.seg(48))
    m = m ^ box(-r, r, -w, w, -r, r * 0.62)
    return U([lathe([(0, -0.8), (1.5, -0.8), (0.8, h * 0.7), (0.8, h + 0.6), (0, h + 0.6)], x, y, z, 16), m.translate((x, y, z + h + r)), crystal(x, y, z + h + r * 0.55, 0.8, r * 1.7)])


# ------------------------------------------------------------------ cloth
def sheet(P, t):
    """Cloth of thickness t through the grid of points P (n, m, 3)."""
    P = np.asarray(P, float)
    n, m = P.shape[:2]
    N = np.cross(np.gradient(P, axis=0), np.gradient(P, axis=1))
    N /= np.linalg.norm(N, axis=2, keepdims=True)
    v = np.concatenate([(P + N * t / 2).reshape(-1, 3), (P - N * t / 2).reshape(-1, 3)])
    i = np.arange(n * m).reshape(n, m)
    a, b, c, d = (q.ravel() for q in (i[:-1, :-1], i[1:, :-1], i[1:, 1:], i[:-1, 1:]))
    o = n * m
    f = [np.stack([a, b, c], 1), np.stack([a, c, d], 1), np.stack([a, c, b], 1) + o, np.stack([a, d, c], 1) + o]
    rim = np.concatenate([i[:, 0], i[-1, 1:], i[-2::-1, -1], i[0, -2:0:-1]])
    nx = np.roll(rim, -1)
    f += [np.stack([rim, rim + o, nx + o], 1), np.stack([rim, nx + o, nx], 1)]
    f = np.concatenate(f)
    s = Manifold(Mesh(vert_properties=np.ascontiguousarray(v, np.float32), tri_verts=np.ascontiguousarray(f, np.uint32)))
    if s.volume() < 0:
        s = Manifold(Mesh(vert_properties=np.ascontiguousarray(v, np.float32), tri_verts=np.ascontiguousarray(f[:, ::-1], np.uint32)))
    return s


def veil(top, bottom, folds=5, amp=0.8, t=None, sag=0.0, n=40, m=26, phase=0.0, pinch=0.0, at=0.6, to=None):
    """Hanging veil between the curve `top` and the curve `bottom` (each a list of 3D points, left to right), with
    upright folds that deepen downward. pinch: how far it is gathered at the fraction `at`, towards its middle or
    towards the point `to` = (x, y)."""
    t = t or fdm_pick(1.0, 1.25)
    if config.QUALITY == "draft":
        n, m = n // 2, m // 2

    def along(c, u):
        c = np.asarray(c, float)
        s = np.concatenate([[0], np.cumsum(np.linalg.norm(np.diff(c, axis=0), axis=1))])
        s /= s[-1]
        return np.stack([np.interp(u, s, c[:, k]) for k in range(3)], 1)
    u = np.linspace(0, 1, n)
    A, B = along(top, u), along(bottom, u)
    d = np.gradient(A, axis=0)
    nrm = np.stack([d[:, 1], -d[:, 0], np.zeros(n)], 1)
    nrm /= np.maximum(np.linalg.norm(nrm, axis=1, keepdims=True), 1e-9)
    rows = []
    for v in np.linspace(0, 1, m):
        w, q = A + (B - A) * v, 1.0
        if pinch:
            g = pinch * math.exp(-((v - at) / 0.22) ** 2)
            c = w.mean(axis=0) if to is None else np.array([*to, w[:, 2].mean()])
            w = w + (c - w) * g
            q = (1 - g) ** 3                                    # shallow folds where the cloth is gathered
        w = w + nrm * (amp * q * (0.35 + 0.65 * v) * np.sin(2 * np.pi * folds * u + phase))[:, None]
        w[:, 2] -= sag * math.sin(math.pi * v)
        rows.append(w)
    return sheet(np.array(rows), t)


# ------------------------------------------------------------------ fittings
def lantern(x, y, z, reach=4.6, ang=0.0, s=1.0):
    """Star lantern hanging from a scrolled bracket on a front face at (x, y); z = height of the bracket."""
    r = fdm_pick(0.55, 0.7)
    yy = -reach
    out = [wisp([(0, 0.5, -3.4), (0, -reach * 0.35, -1.6), (0, -reach * 0.75, -0.2), (0, yy, 0.0)], r * 1.25, r, 10), wisp([(0, 0.5, 0.0), (0, -reach * 0.5, 0.35), (0, yy - 0.3, 0.0)], r * 1.25, r, 10),
           box(-1.1, 1.1, -0.6, 0.5, -4.4, 1.2)]
    b = 1.75 * s
    out.append(lathe([(0, 0.2), (r, 0.2), (r, -1.0), (b * 0.5, -1.4), (b * 1.15, -2.5), (b * 1.15, -2.9), (b * 0.86, -3.2), (b * 0.86, -5.2), (b * 1.1, -5.5), (b * 1.1, -5.9), (0.35, -7.6), (0, -7.6)][::-1], 0, yy, 0, 24))
    out += [turn(upright(star(1.25 * s, 4, 0.4), -b * 0.86 - 0.4, 0), 0, yy, a).translate((0, 0, -4.2)) for a in (0, 90, 180, 270)]
    return U(out).rotate((0, 0, ang)).translate((x, y, z))


def pale_hearth(w=12.0, h=17.0, dep=3.6, rng=None):
    """Chimney piece for an inner wall, face-local (the room towards -y), standing on z = 0: pointed fire arch with pale
    flames that end in scrolls, a shelf and a star."""
    ow, oh = w - 4.6, h * 0.62
    m = hull([(s * q, y, z) for s in (-1, 1) for q, y, z in ((w / 2, 0.4, -0.3), (w / 2, -dep, -0.3), (w / 2, -dep, h - 2.0), (w / 2, 0.4, h - 2.0))])
    hood = hull([(s * q, y, z) for s in (-1, 1) for q, y, z in ((w / 2, 0.4, h), (w / 2, -dep, h), (w * 0.3, 0.4, h + 9.0), (w * 0.3, -1.0, h + 9.0))])
    shelf = hull([(s * q, y, z) for s in (-1, 1) for q, y, z in ((w / 2, 0.4, h - 2.6), (w / 2, -dep, h - 2.6), (w / 2 + 0.9, 0.4, h - 1.4), (w / 2 + 0.9, -dep - 0.9, h - 1.4), (w / 2 + 0.9, 0.4, h), (w / 2 + 0.9, -dep - 0.9, h))])
    m = D(U([m, hood, shelf]), [pointed_shape(0, 0.4, ow, oh, -dep - 2, -0.5)])
    out = [m, _ring(0, 0.4, ow, oh, -dep - 0.5, -dep + 0.4, -0.02, 1.0), upright(star(1.9), -dep - 0.45, -dep + 0.4).translate((0, 0, h - 4.2))]
    for x, q in ((-1.7, 4.2), (0.2, 6.4), (1.9, 3.8)):
        out.append(horn([(x, -dep * 0.5, 0.0), (x - 0.5, -dep * 0.55, q * 0.4), (x + 0.4, -dep * 0.5, q * 0.75), (x, -dep * 0.5, q)], 1.25, fdm_pick(0.4, 0.55), seg=12))
    out.append(cyl(0, -dep * 0.5, -0.2, 2.6, 0.9, 20) ^ box(-3, 3, -dep, 0.4, -1, 3))
    return U(out)


def star_chart(w=11.0, h=9.0, y=0.4):
    """Framed chart of an invented sky, face-local relief centred on (0, 0)."""
    f = fdm_pick(0.8, 1.15)
    P = [(-0.72, -0.35), (-0.4, 0.25), (-0.02, -0.05), (0.3, 0.42), (0.72, 0.1), (0.42, -0.42)]
    m = [box(-w / 2, w / 2, -0.5, y, -h / 2, h / 2) - box(-w / 2 + f, w / 2 - f, -2, -0.1, -h / 2 + f, h / 2 - f), box(-w / 2, w / 2, -0.95, -0.4, h / 2 - f, h / 2), box(-w / 2, w / 2, -0.95, -0.4, -h / 2, -h / 2 + f),
         box(-w / 2, -w / 2 + f, -0.95, -0.4, -h / 2, h / 2), box(w / 2 - f, w / 2, -0.95, -0.4, -h / 2, h / 2)]
    s = min(w, h * 1.15) / 2 - f
    return U(m + [constellation(P, ((0, 1), (1, 2), (2, 3), (3, 4), (2, 5)), s, -0.75, 0.2, max(0.95, w * 0.1))])


def spiral_stair(x, y, z0, z1, r, start=0.0, step=22.5, rise=2.1, hand=1):
    """Winding stair round a post: treads whose undersides rise at 45 degrees from the post."""
    n = max(2, int(round((z1 - z0) / rise)))
    dz = (z1 - z0) / n
    e = dz + 0.6                                                # each tread rests on the one below
    out = [cyl(x, y, z0 - 0.3, 1.5, z1 - z0 + 0.3, config.seg(24))]
    for k in range(n):
        a = start + hand * step * k
        zt = z0 + dz * (k + 1)
        p = []
        for b in (-step * 0.62, step * 0.62):
            q = polar(0, 0, r, b)
            p += [(*q, zt), (*q, max(z0 - 0.3, zt - e)), (*(np.array(q) * 0.1), zt), (*(np.array(q) * 0.1), max(z0 - 0.3, zt - e - r * 0.8))]
        p += [(*polar(0, 0, r, 0), zt), (*polar(0, 0, r, 0), max(z0 - 0.3, zt - e))]
        out.append(turn(hull(p), x, y, a))
    return U(out)
