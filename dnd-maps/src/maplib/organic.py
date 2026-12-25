"""Natural-looking geometry: splines, noise, organic outlines and the cell
raster derived from them. All coordinates are grid units (squares, y south).

The rules raster (which squares are trail, water, bank ...) is always taken
from the smooth, un-noised geometry by a cell-centre test, so it does not
change when the art noise changes."""
import math

import numpy as np
from shapely.geometry import LineString, MultiPolygon, Point, Polygon
from shapely.ops import unary_union
from shapely.prepared import prep

from .grid import COLS, ROWS


# ------------------------------------------------------------ splines
def catmull_rom(pts, closed=False, per_seg=10):
    """Centripetal-free uniform Catmull-Rom through `pts`."""
    P = [tuple(map(float, p)) for p in pts]
    if len(P) < 2:
        return P
    if closed:
        ext = [P[-1]] + P + [P[0], P[1]]
        nseg = len(P)
    else:
        ext = [(2 * P[0][0] - P[1][0], 2 * P[0][1] - P[1][1])] + P + \
              [(2 * P[-1][0] - P[-2][0], 2 * P[-1][1] - P[-2][1])]
        nseg = len(P) - 1
    out = []
    for i in range(nseg):
        p0, p1, p2, p3 = ext[i], ext[i + 1], ext[i + 2], ext[i + 3]
        for k in range(per_seg):
            t = k / per_seg
            t2, t3 = t * t, t * t * t
            out.append(tuple(0.5 * ((2 * p1[j]) + (-p0[j] + p2[j]) * t + (2 * p0[j] - 5 * p1[j] + 4 * p2[j] - p3[j]) * t2
                                    + (-p0[j] + 3 * p1[j] - 3 * p2[j] + p3[j]) * t3) for j in (0, 1)))
    if not closed:
        out.append(P[-1])
    return out


def _arclen(pts):
    s = [0.0]
    for a, b in zip(pts, pts[1:]):
        s.append(s[-1] + math.hypot(b[0] - a[0], b[1] - a[1]))
    return s


def _normals(pts, closed):
    n = len(pts)
    out = []
    for i in range(n):
        if closed:
            a, b = pts[i - 1], pts[(i + 1) % n]
        else:
            a, b = pts[max(i - 1, 0)], pts[min(i + 1, n - 1)]
        dx, dy = b[0] - a[0], b[1] - a[1]
        L = math.hypot(dx, dy) or 1.0
        out.append((-dy / L, dx / L))
    return out


# ------------------------------------------------------------ noise
class Noise1D:
    """Smooth 1-D noise as a sum of sines; periodic over `period` if given."""

    def __init__(self, rng, wavelength=2.0, octaves=3, period=None):
        self.terms = []
        amp = 1.0
        total = 0.0
        for o in range(octaves):
            wl = wavelength / (2 ** o)
            f = 2 * math.pi / wl
            if period:
                k = max(1, round(period / wl))
                f = 2 * math.pi * k / period
            self.terms.append((amp, f, rng.uniform(0, 2 * math.pi)))
            total += amp
            amp *= 0.5
        self.norm = total

    def __call__(self, s):
        return sum(a * math.sin(f * s + ph) for a, f, ph in self.terms) / self.norm


class Noise2D:
    """Value noise on a lattice of `scale` squares, smoothstep-interpolated,
    in [0, 1]."""

    def __init__(self, rng, scale=4.0, octaves=3):
        self.layers = []
        for o in range(octaves):
            sc = scale / (2 ** o)
            nx, ny = int(COLS / sc) + 3, int(ROWS / sc) + 3
            g = np.array([[rng.random() for _ in range(nx)] for _ in range(ny)])
            self.layers.append((sc, g, 0.5 ** o))
        self.norm = sum(w for _, _, w in self.layers)

    def __call__(self, x, y):
        v = 0.0
        for sc, g, w in self.layers:
            fx, fy = x / sc + 1, y / sc + 1
            ix, iy = int(math.floor(fx)), int(math.floor(fy))
            tx, ty = fx - ix, fy - iy
            tx, ty = tx * tx * (3 - 2 * tx), ty * ty * (3 - 2 * ty)
            ix = min(max(ix, 0), g.shape[1] - 2)
            iy = min(max(iy, 0), g.shape[0] - 2)
            a = g[iy, ix] * (1 - tx) + g[iy, ix + 1] * tx
            b = g[iy + 1, ix] * (1 - tx) + g[iy + 1, ix + 1] * tx
            v += w * (a * (1 - ty) + b * ty)
        return v / self.norm


# ------------------------------------------------------------ outlines
def densify(pts, step=0.2, closed=True):
    out = []
    seq = list(pts) + ([pts[0]] if closed else [])
    for a, b in zip(seq, seq[1:]):
        L = math.hypot(b[0] - a[0], b[1] - a[1])
        n = max(1, int(L / step))
        for k in range(n):
            t = k / n
            out.append((a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t))
    if not closed:
        out.append(pts[-1])
    return out


def displace(pts, rng, amp, wavelength=2.5, closed=True):
    """Move points along their normals by smooth noise of amplitude `amp`."""
    if amp <= 0 or len(pts) < 3:
        return list(pts)
    s = _arclen(pts + ([pts[0]] if closed else []))
    per = s[-1] if closed else None
    nz = Noise1D(rng, wavelength, 3, per)
    nm = _normals(pts, closed)
    return [(p[0] + n[0] * amp * nz(si), p[1] + n[1] * amp * nz(si)) for p, n, si in zip(pts, nm, s)]


def chaikin(pts, iters=2, closed=True):
    for _ in range(iters):
        out = []
        n = len(pts)
        rng_ = range(n) if closed else range(n - 1)
        if not closed:
            out.append(pts[0])
        for i in rng_:
            p, q = pts[i], pts[(i + 1) % n]
            out.append((0.75 * p[0] + 0.25 * q[0], 0.75 * p[1] + 0.25 * q[1]))
            out.append((0.25 * p[0] + 0.75 * q[0], 0.25 * p[1] + 0.75 * q[1]))
        if not closed:
            out.append(pts[-1])
        pts = out
    return pts


def organic_ring(loop, rng, amp, wavelength=2.5, smooth=2):
    """A grid-aligned loop made natural: densified, noise-displaced, smoothed."""
    pts = densify(loop, 0.25, True)
    pts = chaikin(pts, smooth, True) if smooth else pts
    pts = displace(pts, rng, amp, wavelength, True)
    return chaikin(pts, 1, True)


def fix(geom):
    if not geom.is_valid:
        geom = geom.buffer(0)
    return geom


# ------------------------------------------------------------ primitives
def curve_spine(points):
    return catmull_rom(points, closed=False, per_seg=12)


def curve_polygon(points, width, rng=None, width_var=0.0, edge_amp=0.0, wavelength=3.0):
    """Polygon of a path of `width` squares along a spline through `points`.
    With rng: width varies by +/- width_var and edges get noise edge_amp."""
    sp = curve_spine(points)
    s = _arclen(sp)
    nm = _normals(sp, False)
    if rng is not None and (width_var or edge_amp):
        wn = Noise1D(rng, wavelength * 2, 2)
        ln = Noise1D(rng, wavelength, 3)
        rn = Noise1D(rng, wavelength, 3)
    left, right = [], []
    for p, n, si in zip(sp, nm, s):
        w = width / 2.0
        el = er = 0.0
        if rng is not None and (width_var or edge_amp):
            w *= 1 + width_var * wn(si)
            el, er = edge_amp * ln(si), edge_amp * rn(si)
        left.append((p[0] + n[0] * (w + el), p[1] + n[1] * (w + el)))
        right.append((p[0] - n[0] * (w + er), p[1] - n[1] * (w + er)))
    return fix(Polygon(left + right[::-1]))


def poly_outline(points, rng=None, amp=0.0, wavelength=2.5):
    pts = catmull_rom(points, closed=True, per_seg=10)
    if rng is not None and amp:
        pts = displace(pts, rng, amp, wavelength, True)
    return fix(Polygon(pts))


def blob_points(center, radius, rng, n=9, irregular=0.25):
    cx, cy = center
    rx, ry = (radius, radius) if not isinstance(radius, (list, tuple)) else radius
    return [(cx + rx * (1 + rng.uniform(-irregular, irregular)) * math.cos(2 * math.pi * i / n),
             cy + ry * (1 + rng.uniform(-irregular, irregular)) * math.sin(2 * math.pi * i / n)) for i in range(n)]


def wall_band(points, width):
    """Band of `width` along straight segments (mitred corners, square ends)."""
    return fix(LineString(points).buffer(width / 2.0, cap_style=2, join_style=2))


def arc_points(center, r, a0, a1, step=5.0):
    """Points on a circle from angle a0 to a1 (degrees, clockwise from east on the map)."""
    n = max(2, int(abs(a1 - a0) / step) + 1)
    return [(center[0] + r * math.cos(math.radians(a0 + (a1 - a0) * k / (n - 1))),
             center[1] + r * math.sin(math.radians(a0 + (a1 - a0) * k / (n - 1)))) for k in range(n)]


def arc_band(center, radii, a0, a1):
    """Ring sector between two radii; a full disc if the inner radius is 0."""
    r0, r1 = radii
    if r0 <= 0:
        return Point(center).buffer(r1, resolution=32)
    return fix(Polygon(arc_points(center, r1, a0, a1) + arc_points(center, r0, a1, a0)))


def cells_in(geom):
    """Squares whose centre lies inside `geom`."""
    pg = prep(geom)
    out = set()
    minx, miny, maxx, maxy = geom.bounds
    for c in range(max(0, int(minx) - 1), min(COLS, int(maxx) + 2)):
        for r in range(max(0, int(miny) - 1), min(ROWS, int(maxy) + 2)):
            if pg.contains(Point(c + 0.5, r + 0.5)):
                out.add((c, r))
    return out


def polygons(geom):
    if geom.is_empty:
        return []
    if isinstance(geom, Polygon):
        return [geom]
    if isinstance(geom, MultiPolygon):
        return list(geom.geoms)
    return [g for g in getattr(geom, "geoms", []) if isinstance(g, Polygon)]


def union(geoms):
    return unary_union([g for g in geoms if g is not None and not g.is_empty])


def line(pts):
    return LineString(pts)
