"""Shared kit for the Arctic Village set (#188): snow plate with drifts, sastrugi and snow-capped
boulders, snow caps for stones and sills, stitched hide seams and rumpled fur pelts.

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import U, bevel_plate, box, rod

SP = 2.0          # snow plate top height


def _plate_boulder(x, y, r, zg, rng):
    """Low lumpy boulder bedded in the plate: a hull of jittered flattened spheres."""
    pts = [Manifold.sphere(r * rng.uniform(0.55, 0.8), config.seg(20)).scale((1, 1, 0.6)).translate(
        (x + o[0], y + o[1], zg + 0.2 + o[2] * 0.5)) for o in rng.normal(0, r * 0.3, (5, 3))]
    return Manifold.batch_hull(pts) ^ box(x - 3 * r, x + 3 * r, y - 3 * r, y + 3 * r, zg - 0.5, 100)


def snow_cap(x, y, z, rx, ry, h):
    """Flattened half-ellipsoid of snow lying on a surface at height z."""
    e = Manifold.sphere(1.0, config.seg(20)).scale((rx, ry, h))
    return e.translate((x, y, z)) ^ box(x - rx - 1, x + rx + 1, y - ry - 1, y + ry + 1, z - 0.2, z + h + 1)


def snow_plate(hp, rng, keep_out, drifts=4, rocks=3, hy=None):
    """Snow plate of half-size hp (z 0..SP; hy: half-size along Y if not square) with low drifts,
    wind-carved sastrugi and snow-capped boulders, all kept off keep_out (a Manifold)."""
    hx, hy = hp, hy or hp
    parts = [bevel_plate(-hx, hx, -hy, hy, SP, 0.6)]
    placed = 0
    for _ in range(drifts):
        a, b, c = rng.uniform(4, 7), rng.uniform(2.5, 4), rng.uniform(0.8, 1.4)
        for _t in range(100):
            x = rng.uniform(-hx + 0.8 + a, hx - 0.8 - a)
            y = rng.uniform(-hy + 0.8 + a, hy - 0.8 - a)
            m = Manifold.sphere(1, config.seg(32)).scale((a, b, c)).rotate((0, 0, rng.uniform(0, 180))).translate((x, y, SP - 0.2))
            if (m ^ keep_out).is_empty():
                parts.append(m)
                break
    wind = rng.uniform(0, 180)
    w = fdm_min(0.8, 1.0)
    sph = Manifold.sphere(1.0, config.seg(12))
    n_s = int(rng.integers(6, 11))
    for _ in range(n_s * 6):
        if n_s <= 0:
            break
        L = rng.uniform(3, 6)
        x, y = rng.uniform(-hx + 3, hx - 3), rng.uniform(-hy + 3, hy - 3)
        ang = math.radians(wind + rng.uniform(-15, 15))
        dx, dy = math.cos(ang) * (L / 2 - w / 2), math.sin(ang) * (L / 2 - w / 2)
        e = sph.scale((w / 2, w / 2, fdm_pick(0.4, 0.9)))
        r = Manifold.batch_hull([e.translate((x - dx, y - dy, SP - 0.1)), e.translate((x + dx, y + dy, SP - 0.1))])
        if (r ^ keep_out).is_empty():
            parts.append(r)
            n_s -= 1
    placed = 0
    for _ in range(rocks * 60):
        if placed >= rocks:
            break
        rr = rng.uniform(1.6, 2.4)
        x, y = rng.uniform(-hx + 4, hx - 4), rng.uniform(-hy + 4, hy - 4)
        rock = _plate_boulder(x, y, rr, SP, rng)
        if rock.is_empty() or not (rock ^ keep_out).is_empty():
            continue
        parts.append(rock)
        cap = Manifold.sphere(1.0, config.seg(20)).scale((rr * 0.7, rr * 0.7, rr * 0.4 * 0.7)).translate((x, y, SP + rr * 0.35))
        parts.append(cap)
        placed += 1
    return U(parts)


def flat_rod(p0, p1, hw, hh, normal):
    """Flat raised band from p0 to p1: half-width hw across, half-height hh along `normal` (hull of two
    flattened discs lying in the surface). Wide, low bands measure thicker than round rods of the same height."""
    p0, p1 = np.asarray(p0, float), np.asarray(p1, float)
    d = p1 - p0
    d = d / np.linalg.norm(d)
    n = np.asarray(normal, float)
    n = n - d * float(np.dot(n, d))
    n = n / np.linalg.norm(n)
    side = np.cross(d, n)
    mat = np.column_stack([side, d, n])
    e = Manifold.sphere(1.0, config.seg(16)).scale((hw, hw, hh)).transform(np.hstack([mat, np.zeros((3, 1))]))
    return Manifold.batch_hull([e.translate(tuple(p0)), e.translate(tuple(p1))])


def stitch_seam(p0, p1, r, n, normal=None):
    """Raised seam from p0 to p1 (half-width r) with n transverse stitch ticks evenly spaced along it.
    With a surface `normal` the seam and ticks are flat bands lying in the surface (ticks 0.6 mm
    resin / 1.2 mm FDM wide, 0.25 / 0.45 proud); without, a rod with small sphere ticks."""
    p0, p1 = np.asarray(p0, float), np.asarray(p1, float)
    d = (p1 - p0) / np.linalg.norm(p1 - p0)
    if normal is None:
        parts = [rod(p0, p1, r, config.seg(12))]
        rt = fdm_min(0.35, 0.5)
        parts += [Manifold.sphere(rt, config.seg(10)).translate(tuple(p0 + (p1 - p0) * (i + 0.5) / n)) for i in range(n)]
        return U(parts)
    nn = np.asarray(normal, float)
    nn = nn / np.linalg.norm(nn)
    side = np.cross(d, nn)
    side = side / np.linalg.norm(side)
    hh = fdm_pick(0.35, 0.5)
    parts = [flat_rod(p0, p1, r, hh, nn)]
    tl, tw = fdm_pick(1.4, 2.0), fdm_pick(0.3, 0.6)
    for i in range(n):
        c = p0 + (p1 - p0) * (i + 0.5) / n
        parts.append(flat_rod(c - side * tl, c + side * tl, tw, hh, nn))
    return U(parts)


def fur(x0, x1, y0, y1, z, rng):
    """Rumpled pelt lying on a surface at z: a 1.0 mm slab with irregular outline and shallow fold ridges."""
    t = fdm_pick(1.0, 1.3)
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    hx, hy = (x1 - x0) / 2, (y1 - y0) / 2
    s = Manifold.sphere(1.0, config.seg(12))
    rc = 0.5
    k = int(rng.integers(6, 9))
    pts = []
    for i in range(k):
        a = 2 * math.pi * i / k + rng.uniform(-0.2, 0.2)
        f = rng.uniform(0.75, 1.0)
        pts.append((cx + math.cos(a) * (hx - rc) * f, cy + math.sin(a) * (hy - rc) * f))
    slab = Manifold.batch_hull([s.scale((rc, rc, t / 2)).translate((px, py, z + t / 2 - 0.1)) for px, py in pts])
    parts = [slab]
    tall = Manifold.batch_hull([s.scale((rc, rc, t)).translate((px, py, z + t / 2 - 0.1)) for px, py in pts])
    rr = fdm_pick(0.4, 0.6)
    for _ in range(int(rng.integers(3, 6))):
        u = rng.uniform(-0.6, 0.6)
        a = (cx + u * hx, cy - hy * 0.8)
        b = (cx + u * hx + rng.uniform(-1, 1), cy + hy * 0.8)
        ridge = rod((a[0], a[1], z + t - 0.1), (b[0], b[1], z + t - 0.1), rr, config.seg(10)) ^ tall
        parts.append(ridge)
    return U(parts)
