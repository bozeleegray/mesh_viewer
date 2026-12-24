"""Underdark Cavern City (#99): shared set kit.

  cave_plate            damp cave-floor ground plate (SDF): lumpy flowstone, rimstone puddles, stalagmites.
  spire, rock           fluted stalagmite primitive for SDF op lists; mesh an op list as rock.
  room                  ribbed, tapered round room cutter with a flat floor.
  seat_cut, seat_plug   self-centring keyed joint between stacked round pieces: a solid plug with a
                        45-degree shoulder, so upper storeys and caps print upright without supports.
  portal, lancet        stepped pointed door surround; tall narrow window for a round wall.
  web_panel             spider web in a pointed opening, strands thick enough for FDM.
  crystals              cluster of leaning hexagonal crystals.
  toadstool .. bracket  fungus shapes (toadstool, puffball, trumpet, morel, bracket); fungi = mixed cluster.
  spider, crescent, emblem    carved motifs (face-local relief).
  hearth, table, stool, bed, chest, cabinet, urn, basket, glow_lamp    furnishings.

Angles for things on round walls: degrees about the wall axis, 0 = front (-Y), positive towards +X.
Units mm, Z up, front = -Y."""
import functools
import math

import numpy as np
import trimesh
from manifold3d import Error, Manifold, Mesh, CrossSection

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from detailkit.sdf import Func, Noise3, field_from_ops
from village.vkit import CLEAR, G, D, U, box, cyl, cyl_x, cyl_y, pointed_shape, rod

PH = 2.0               # ground plate top
WALL = 3.0             # carved-rock shell thickness at the thinnest flute


# ------------------------------------------------------------------ placement
def turn(m, x, y, ang):
    """Place a solid built at the front (-Y side) of the origin onto a round wall about (x, y)."""
    return m.rotate((0, 0, ang)).translate((x, y, 0))


def polar(x, y, r, ang):
    a = math.radians(ang)
    return x + r * math.sin(a), y - r * math.cos(a)


def lathe(prof, x=0.0, y=0.0, z=0.0, seg=32):
    return Manifold.revolve(CrossSection([prof]), config.seg(seg)).translate((x, y, z))


def ball(x, y, z, r, s=(1, 1, 1), seg=20):
    return Manifold.sphere(r, config.seg(seg)).scale(s).translate((x, y, z))


# ------------------------------------------------------------------ rock
def spire(x, y, prof, seed, flutes=11, amp=0.9, lean=(0.0, 0.0)):
    """Fluted stalagmite as an SDF primitive. prof: [(z, r), ...] rising; the flutes stand up to `amp`
    outside r, so a room of radius r - WALL keeps its wall. lean: (dx, dy) of the axis at the top."""
    zs, rs = np.array([p[0] for p in prof], float), np.array([p[1] for p in prof], float)
    z0, z1 = zs[0], zs[-1]
    n1, n2, n3 = Noise3(9.0, seed), Noise3(3.0, seed + 1), Noise3(1.7, seed + 2)

    def fn(X, Y, Z):
        t = np.clip((Z - z0) / (z1 - z0), 0, 1) ** 2
        dx, dy = X - x - lean[0] * t, Y - y - lean[1] * t
        rho = np.sqrt(dx * dx + dy * dy)
        a = np.arctan2(dy, dx)
        r = np.interp(Z, zs, rs)
        k = np.clip(r / 6.0, 0.25, 1.0)                    # relief fades out towards the tip
        wob = n1(X, Y, Z * 0.5)
        fl = 0.7 * np.abs(np.cos(flutes * a / 2 + 1.5 * wob)) ** 0.8
        bed = 0.38 * (0.5 + 0.5 * n2(X * 0.25, Y * 0.25, Z * 0.8)) + 0.3 * np.abs(n3(X, Y, Z * 0.35))
        d = (rho - r - amp * k * (fl + bed)) * 0.85
        return np.maximum(np.maximum(d, z0 - Z), Z - z1)
    R = max(rs) + 1.4 * amp + 0.3
    lx, ly = lean
    return Func(fn, (x - R + min(0, lx), y - R + min(0, ly), z0), (x + R + max(0, lx), y + R + max(0, ly), z1))


def rock(ops, h=0.3):
    """Mesh an op list [(op, prim, k), ...]."""
    return field_from_ops(ops, config.vox(h), pad=0.8).to_manifold()


def small_spire(x, y, h, r, seed, z0=PH - 0.6):
    """Small solid stalagmite for a plate: broad foot, blunt tip."""
    return spire(x, y, [(z0, r * 1.45), (z0 + 0.14 * h, r), (z0 + 0.55 * h, r * 0.55), (z0 + h, 0.55)], seed, 5, 0.45)


def cave_plate(nx, ny, seed, flat=(), puddles=(), spires=(), ops=(), rough=0.7, margin=0.2):
    """Ground plate of nx x ny squares. flat: areas kept level at PH, (x, y, r) discs or (x0, x1, y0, y1)
    rectangles. puddles: (x, y, rx, ry) still pools inside a rimstone lip. spires: (x, y, h, r) small
    stalagmites. ops: extra SDF ops blended in the same mesh (clipped to the plate)."""
    hx, hy = nx * G / 2 - margin, ny * G / 2 - margin
    n1, n2 = Noise3(7.0, seed), Noise3(1.9, seed + 1)

    def fn(X, Y, Z):
        z0 = np.zeros_like(X + Y)
        b = rough * (0.55 + 0.7 * n1(X, Y, z0) + 0.3 * n2(X, Y, z0))
        m = np.ones_like(b)
        for f in flat:
            if len(f) == 3:
                e = np.sqrt((X - f[0]) ** 2 + (Y - f[1]) ** 2) - f[2]
            else:
                e = np.maximum(np.maximum(f[0] - X, X - f[1]), np.maximum(f[2] - Y, Y - f[3]))
            m = m * np.clip(e / 2.0, 0, 1)
        h = PH + b * m
        for px, py, rx, ry in puddles:
            a = np.arctan2(Y - py, X - px)
            q = np.sqrt(((X - px) / rx) ** 2 + ((Y - py) / ry) ** 2) - 1 + 0.09 * np.sin(5 * a + px) + 0.05 * np.sin(9 * a)
            e = q * min(rx, ry)
            lip = PH + 1.0 - 0.5 * np.clip(np.abs(e - 0.7) - 0.5, 0, 9)
            s = np.clip(e / 0.6 + 0.5, 0, 1)
            h = (PH - 0.55) * (1 - s) + np.maximum(h, lip) * s
        d = (Z - h) * 0.8
        # 45-degree bevel round the top edge
        ed = np.minimum(hx - np.abs(X), hy - np.abs(Y))
        return np.maximum(np.maximum(d, (Z - (PH - 0.8) - ed) * 0.7), -ed)
    allops = [("add", Func(fn, (-hx, -hy, -1.0), (hx, hy, PH + 2.0)), 0.0)]
    allops += [("add", small_spire(x, y, h, r, seed + 10 + i), 0.8) for i, (x, y, h, r) in enumerate(spires)]
    allops += list(ops)
    return rock(allops) ^ box(-hx, hx, -hy, hy, 0.0, 400.0)


def room(x, y, r0, z0, r1, z1, ribs=14, dep=0.5):
    """Round room cutter from radius r0 at the floor z0 to r1 at z1, the wall left with shallow ribs."""
    a = np.linspace(0, 2 * math.pi, 8 * ribs if config.QUALITY == "draft" else 16 * ribs, endpoint=False)
    r = r0 - dep * np.clip(np.cos(ribs * a), 0, 1) ** 2
    cs = CrossSection([[(float(p * math.cos(t)), float(p * math.sin(t))) for p, t in zip(r, a)]])
    return Manifold.extrude(cs, z1 - z0, scale_top=(r1 / r0, r1 / r0)).translate((x, y, z0))


# ------------------------------------------------------------------ stacked joints
SEAT_C, SEAT_D = 1.8, 3.0


def seat_cut(x, y, r, z, key=180.0):
    """Cutter for the wall top at z of a room of radius r: 45-degree shoulder and a key slot."""
    s = 96
    k = turn(box(-1.5, 1.5, -r - 1.3, -r + 2, z - SEAT_D - 0.6, z + 1), x, y, key)
    return U([cyl(x, y, z - SEAT_D - 0.6, r, SEAT_D + 2, config.seg(s)),
              cyl(x, y, z - SEAT_C, r, SEAT_C + 0.01, config.seg(s), r2=r + SEAT_C), k])


def seat_plug(x, y, r, z, key=180.0, bore=0.0):
    """Plug that drops into seat_cut: add it under the upper piece's flat underside at z.
    bore > 0 hollows it with a 45-degree cone of that mouth radius."""
    s, c = 96, CLEAR
    k = turn(box(-1.2, 1.2, -r - 0.9, -r + 2, z - SEAT_D, z + 0.01), x, y, key)
    p = U([cyl(x, y, z - SEAT_D, r - c, SEAT_D + 0.01, config.seg(s)),
           cyl(x, y, z - SEAT_C, r - c, SEAT_C + 0.01, config.seg(s), r2=r - c + SEAT_C), k])
    return D(p, [cyl(x, y, z - SEAT_D - 0.01, bore, bore, config.seg(s), r2=0.05)]) if bore else p


def foot(m, x, y, r, z):
    """Chamfer the outer lower rim of an upper storey or cap at z (r = nominal outer radius there): no sharp
    rim on the bed, and a shadow line at the joint."""
    return m ^ U([cyl(x, y, z - 10, r + 0.1, 10.01, config.seg(96)), cyl(x, y, z, r + 0.1, 1.8, config.seg(96), r2=r + 1.9),
                  cyl(x, y, z + 1.79, r + 30, 300, config.seg(96))])


# ------------------------------------------------------------------ openings
def portal(w, h, y0, y1, z0=PH, u=0.0, crest="crescent"):
    """Pointed door surround in the plane y = y0 (outer face) running back to y1: three stepped orders,
    plinth blocks and a crest over the apex. Returns (solid, cutter)."""
    ys = (y0 + 1.6, y0 + 0.8, y0)
    out = [pointed_shape(u, z0, w, h, y, y1, grow=g) for y, g in zip(ys, (3.6, 2.4, 1.2))]
    for s in (-1, 1):
        x = u + s * (w / 2 + 1.9)
        out.append(Manifold.batch_hull([box(x - 1.9, x + 1.9, y0 - 0.5, y1, z0 - 0.5, z0 + 3.0),
                                        box(x - 1.9, x + 1.7, y0 + 0.4, y1, z0 + 3.0, z0 + 4.2)]))
    zt = z0 + h + 3.6
    if crest == "crescent":
        m = crescent(2.6, y0 - 0.2, y0 + 3.0).translate((u, 0, zt + 0.9))
        out += [m, Manifold.batch_hull([box(u - 1.2, u + 1.2, y0 + 0.6, y1, zt - 2.0, zt - 1.0), box(u - 0.8, u + 0.8, y0 + 0.6, y1, zt - 0.6, zt - 0.5)])]
    elif crest == "knob":
        out.append(Manifold.batch_hull([box(u - 1.6, u + 1.6, y0 + 0.4, y1, zt - 2.6, zt - 1.6), box(u - 0.5, u + 0.5, y0 + 1.0, y1, zt + 2.6, zt + 2.7)]))
    return U(out), pointed_shape(u, z0, w, h, y0 - 5, y1 + 3)


def lean_in(m, z0, slope):
    """Shear a front-face solid back into a tapering wall: y += slope * (z - z0)."""
    return m.transform(np.array([[1, 0, 0, 0], [0, 1, slope, -slope * z0], [0, 0, 1, 0]], float))


def lancet(x, y, ang, z0, w, h, r_out, r_in, bar=False, proud=0.7, slope=0.0, blind=0.0):
    """Tall narrow window through a round wall about (x, y): r_out = wall radius at the sill, slope =
    how much the wall recedes per mm of height. blind > 0: a niche that deep instead of a window.
    Returns (frame, cutter)."""
    f = pointed_shape(0, z0, w, h, -r_out - proud, -r_in, grow=fdm_pick(1.3, 1.6))
    e = fdm_pick(0.0, 0.7)                                    # FDM: a thicker sill
    sill = Manifold.batch_hull([box(-w / 2 - 1.8, w / 2 + 1.8, -r_out - proud - 0.7, -r_in, z0 - 1.4 - e, z0 + 0.05),
                                box(-w / 2 - 1.0, w / 2 + 1.0, -r_out + 1.2, -r_in, z0 - 3.4 - e, z0 - 3.3 - e)])
    c = pointed_shape(0, z0, w, h, -r_out - 5, -r_out + blind if blind else -r_in + 3)
    fr = D(U([f, sill]), [c])
    if bar:
        b = fdm_min(0.9, 1.1)
        ym = -(r_out + r_in) / 2
        fr = U([fr, box(-w / 2 - 0.3, w / 2 + 0.3, ym - 0.6, ym + 0.6, z0 + h * 0.42, z0 + h * 0.42 + b)])
    return tuple(turn(lean_in(m, z0, slope), x, y, ang) for m in (fr, c))


def web_panel(w, h, z0, y0, y1, u=0.0, spokes=9, rings=3, grow=0.4, hub=None):
    """Spider web filling a pointed opening (face-local): radial strands and sagging cross strands."""
    s = fdm_pick(0.8, 1.1)
    cz = z0 + h * 0.5 if hub is None else hub
    R = h
    out = [cyl_y(u, cz, s * 1.1, y0, y1, 16)]
    A = [2 * math.pi * (k + 0.25) / spokes for k in range(spokes)]

    def bar(p, q):
        L = math.hypot(q[0] - p[0], q[1] - p[1])
        an = math.degrees(math.atan2(q[1] - p[1], q[0] - p[0]))
        return box(-s / 2, L + s / 2, y0, y1, -s / 2, s / 2).rotate((0, -an, 0)).translate((p[0], 0, p[1]))
    for a in A:
        out.append(bar((u, cz), (u + R * math.cos(a), cz + R * math.sin(a))))
    r = max(1.9, fdm_pick(1.9, 2.9))
    step = max(w * 0.27, fdm_pick(2.0, 2.9))
    for k in range(rings):
        rr = r + k * step
        for a, b in zip(A, A[1:] + [A[0] + 2 * math.pi]):
            m = (a + b) / 2
            p, q = [(u + rr * math.cos(t), cz + rr * math.sin(t)) for t in (a, b)]
            c = (u + rr * 0.8 * math.cos(m), cz + rr * 0.8 * math.sin(m))
            out += [bar(p, c), bar(c, q)]
    return U(out) ^ pointed_shape(u, z0 - grow, w, h + grow, y0 - 1, y1 + 1, grow=grow)


# ------------------------------------------------------------------ growths
def crystal(x, y, z, r, h, tilt=0.0, ang=0.0, twist=0.0):
    r = max(r, fdm_pick(0.5, 0.65))
    m = U([cyl(0, 0, -1.2, r * 0.82, 1.2 + h * 0.7, 6, r2=r), cyl(0, 0, h * 0.7 - 0.01, r, h * 0.3, 6, r2=r * 0.12)])
    return m.rotate((0, 0, twist)).rotate((tilt, 0, 0)).rotate((0, 0, ang)).translate((x, y, z))


def crystals(x, y, z, n, h, rng, r=1.3, spread=2.4, tilt=26.0):
    """Cluster of n leaning hexagonal crystals, the tallest (h) near upright in the middle, on a rough foot."""
    out = [crystal(x, y, z, r, h, rng.uniform(0, 7), rng.uniform(0, 360), rng.uniform(0, 60)),
           ball(x, y, z - 0.3, spread * 0.8, (1, 1, 0.45), 14)]
    a0 = rng.uniform(0, 360)
    for k in range(n - 1):
        a = a0 + 360.0 * k / (n - 1) + rng.uniform(-15, 15)
        s = rng.uniform(0.4, 0.75)
        d = spread * rng.uniform(0.45, 0.8)
        px, py = polar(x, y, d, a)
        out.append(crystal(px, py, z, r * (0.55 + 0.45 * s), h * s, rng.uniform(0.6, 1.0) * tilt, a, rng.uniform(0, 60)))
    return U(out)


def toadstool(x, y, z, h, rc, rs=None, spots=None, seg=32):
    """Mushroom h tall to the gill rim start, cap radius rc: skirted stalk, 45-degree underside, domed cap."""
    rs = max(rs if rs else rc * 0.3, fdm_pick(0.5, 0.6))
    rc = max(rc, rs + 0.7)
    zr = h + rc - rs
    e = fdm_pick(0.5, 0.9)
    prof = [(0, -0.6), (rs * 1.5, -0.6), (rs * 1.15, h * 0.18), (rs, h * 0.55), (rs, h * 0.7), (rs * 1.35, h * 0.72),
            (rs, h * 0.8), (rs, h), (rc, zr), (rc, zr + e), (rc * 0.93, zr + max(rc * 0.28, e + 0.1)), (rc * 0.7, zr + rc * 0.52),
            (rc * 0.35, zr + rc * 0.68), (0, zr + rc * 0.74)]
    m = [lathe(prof, x, y, z, seg)]
    if spots is not None and rc > 2.4:
        for _ in range(int(3 + rc)):
            a, q = spots.uniform(0, 360), spots.uniform(0.2, 0.85)
            zz = z + zr + float(np.interp(q, [0, .35, .7, .93, 1], [rc * .74, rc * .68, rc * .52, rc * .28, .5]))
            px, py = polar(x, y, rc * q, a)
            m.append(ball(px, py, zz - 0.1, rc * spots.uniform(0.1, 0.17) + 0.25, (1, 1, 0.7), 14))
    return U(m)


def puffball(x, y, z, r):
    """Round fungus on a short neck with a puckered crown."""
    m = lathe([(0, -0.6), (r * 0.62, -0.6), (r * 0.6, 0), (r * 0.93, r * 0.55), (r, r * 0.95), (r * 0.9, r * 1.4), (r * 0.6, r * 1.78),
               (r * 0.25, r * 1.9), (0, r * 1.9)], x, y, z)
    n = fdm_pick(max(5, int(r * 2.2)), 4)
    return U([m, lathe([(0, -0.5), (r * 0.3, -0.5), (r * 0.2, r * 0.18), (0, r * 0.2)], x, y, z + r * 1.9)]
             + [ball(*polar(x, y, r * 0.93, 360 * k / n + 40 * (k % 2)), z + r * (1.0 + 0.35 * (k % 2)), 0.35 + r * 0.06, seg=12) for k in range(n)])


def trumpet(x, y, z, h, r):
    """Funnel fungus: 45-degree-or-steeper flare, hollow mouth with a wavy lip."""
    rs = max(r * 0.28, fdm_pick(0.5, 0.65))
    t = fdm_pick(0.8, 1.25)
    zf = h - (r - rs)
    m = lathe([(0, -0.6), (rs * 1.5, -0.6), (rs, h * 0.25), (rs, zf), (r, h), (r, h + 0.3), (r - t, h + 0.3), (rs * 0.5, zf + t * 1.4), (0, zf + t * 1.4)], x, y, z, 40)
    n = 7
    return U([m] + [ball(*polar(x, y, r - t * 0.55, 360 * k / n), z + h + 0.2, t * 0.75, (1.2, 1.2, 0.9), 12) for k in range(n)])


def morel(x, y, z, h, r):
    """Honeycombed cone cap on a thick stalk."""
    zc = h * 0.42
    m = U([cyl(x, y, z - 0.6, r * 0.62, zc + 1.2, config.seg(24)),
           lathe([(0, 0), (r * 0.6, 0), (r, r * 0.45), (r * 0.92, (h - zc) * 0.45), (r * 0.5, (h - zc) * 0.85), (0, h - zc)], x, y, z + zc)])
    pits = []
    for i, q in enumerate((0.22, 0.45, 0.67)):
        n = max(4, int(round(2 * math.pi * r / fdm_pick(1.7, 2.3) * (1 - 0.35 * i))))
        rr = r * (1.0, 0.95, 0.72)[i]
        for k in range(n):
            px, py = polar(x, y, rr + 0.1, 360 * (k + 0.5 * (i % 2)) / n)
            pits.append(ball(px, py, z + zc + q * (h - zc), fdm_pick(0.55, 0.65), (1, 1, 1.25), 10))
    return D(m, pits)


def bracket(x, y, z, r, ang=0.0):
    """Shelf fungus growing out of a wall surface point (x, y) at height z, facing outward along ang."""
    m = lathe([(0, -r * 1.05), (0.4, -r * 1.05), (r, fdm_pick(-0.5, -0.9)), (r, 0.1), (r * 0.8, 0.5), (0, 0.75)], 0, 0, 0, 32)
    m = D(m, [lathe([(r * q - 0.18, 0.4), (r * q + 0.18, 0.4), (r * q + 0.18, 2), (r * q - 0.18, 2)], 0, 0, 0, 32) for q in ((0.55,) if r > 1.6 else ())])
    return turn(m.scale((1, 0.85, 1)).translate((0, 0, z)), x, y, ang)


def fungi(x, y, z, rng, n=5, s=1.0, spread=3.2):
    """Mixed cluster: toadstools of falling size round the first, with a puffball."""
    out = [toadstool(x, y, z, 5.0 * s, 2.5 * s, spots=rng)]
    a0 = rng.uniform(0, 360)
    for k in range(n - 1):
        px, py = polar(x, y, spread * s * rng.uniform(0.75, 1.1), a0 + 360 * k / (n - 1))
        q = rng.uniform(0.4, 0.75) * s
        out.append(puffball(px, py, z, 1.5 * q + 0.3) if k % 3 == 2 else toadstool(px, py, z, 4.6 * q, 2.2 * q))
    return U(out)


# ------------------------------------------------------------------ motifs (face-local, u along x, relief from y0 to y1)
def crescent(r, y0, y1, open_ang=90.0):
    """Crescent moon of radius r centred on (0, 0), horns towards open_ang (90 = up), tips blunted."""
    m = cyl_y(0, 0, r, y0, y1, config.seg(48)) - cyl_y(r * 0.45, 0, r * 0.62, y0 - 1, y1 + 1, config.seg(48))
    m = m - box(r * fdm_pick(0.6, 0.4), 2 * r, y0 - 2, y1 + 2, -2 * r, 2 * r)
    return m.rotate((0, -open_ang, 0))


def spider(s, y0, y1):
    """Spider relief about (0, 0), about 2 s across the legs, head up."""
    w = max(s * 0.13, fdm_pick(0.7, 1.05))
    out = [cyl_y(0, -s * 0.28, s * 0.36, y0 - 0.4, y1, config.seg(32)), cyl_y(0, s * 0.22, s * 0.24, y0 - 0.2, y1, config.seg(24))]

    def seg_(p, q):
        L = math.hypot(q[0] - p[0], q[1] - p[1])
        an = math.degrees(math.atan2(q[1] - p[1], q[0] - p[0]))
        return U([box(0, L, y0, y1, -w / 2, w / 2).rotate((0, -an, 0)).translate((p[0], 0, p[1])), cyl_y(q[0], q[1], w / 2, y0, y1, 12)])
    legs = [((0.1, 0.3), (0.62, 0.62), (0.5, 1.05)), ((0.1, 0.22), (0.85, 0.32), (1.0, 0.62)),
            ((0.1, 0.1), (0.85, -0.12), (1.0, -0.5)), ((0.1, 0.0), (0.62, -0.55), (0.55, -1.05))]
    for sgn in (-1, 1):
        for a, b, c in legs:
            a, b, c = [(sgn * p[0] * s, p[1] * s) for p in (a, b, c)]
            out += [seg_(a, b), seg_(b, c)]
    return U(out)


def emblem(r, y0, y1):
    """House emblem: a spider hanging in the horns of a crescent, on a pointed lozenge shield."""
    sh = [(0, -1.55 * r), (1.1 * r, -0.1 * r), (0.8 * r, 1.15 * r), (0, 1.5 * r), (-0.8 * r, 1.15 * r), (-1.1 * r, -0.1 * r)]

    def plate(k, ya, yb):
        m = Manifold.extrude(CrossSection([[(a * k, b * k) for a, b in sh]]), yb - ya)
        return m.rotate((90, 0, 0)).translate((0, yb, 0))
    rim = plate(1.0, y0 + 0.4, y1) - plate(0.84, y0 - 1, y0 + 1.0)
    return U([rim, crescent(0.72 * r, y0 + 0.2, y1).translate((0, 0, -0.42 * r)), spider(0.46 * r, y0 + 0.2, y1).translate((0, 0, 0.42 * r))])


# ------------------------------------------------------------------ furnishings
def hearth(x, y, z, r=4.2):
    """Round kerb of set stones, logs and a lidded cauldron on three stub feet."""
    out = [cyl(x, y, z - 0.3, r - 0.6, 0.7, config.seg(40))]
    n = 11
    for k in range(n):
        b = Manifold.batch_hull([box(-0.95, 0.95, -r - 0.2, -r + 1.3, z - 0.3, z + 1.2), box(-0.6, 0.6, -r + 0.2, -r + 1.1, z + 1.7, z + 1.75)])
        out.append(turn(b, x, y, 360 * k / n))
    out += [turn(cyl_y(0, z + 0.9, 0.75, -r + 1.4, r - 1.4, 16), x, y, a) for a in (20, 80, 140)]
    out.append(lathe([(0, 1.2), (r * 0.36, 1.2), (r * 0.6, 2.8), (r * 0.62, 4.2), (r * 0.5, 5.0), (r * 0.6, 5.2), (r * 0.6, 5.9), (r * 0.3, 6.4), (0.6, 6.5), (0.6, 7.3), (0, 7.4)], x, y, z))
    return U(out)


def table(x, y, z, r=4.6, h=8.5):
    """Round pedestal table carved like a stalagmite, laid with a plate, a cup and a loaf."""
    top = fdm_min(1.2, 1.3)
    prof = [(0, -0.3), (2.6, -0.3), (1.6, 1.6), (1.4, h - top - r + 1.4), (r, h - top), (r, h), (0, h)]
    return U([lathe(prof, x, y, z, 40), lathe([(0, 0), (1.4, 0), (1.7, 0.7), (0, 0.7)], x - r * 0.35, y, z + h - 0.05),
              lathe([(0, 0), (0.6, 0), (0.8, 1.6), (0, 1.6)], x + r * 0.45, y - r * 0.35, z + h - 0.05),
              ball(x + r * 0.35, y + r * 0.4, z + h + 0.3, 1.2, (1.3, 0.8, 0.7))])


def stool(x, y, z, h=5.0, r=2.1):
    return lathe([(0, -0.3), (r * 0.75, -0.3), (r * 0.5, 1.0), (r * 0.5, h - r * 0.5 - 0.7), (r, h - 0.7), (r, h - 0.2), (r * 0.7, h), (0, h)], x, y, z)


def bed(x, y, z, w=9.0, l=17.0, ang=0.0):
    """Carved stone bed: pointed headboard with a crescent, mattress, bolster and a turned-back blanket.
    Local frame: length along Y, head at +Y."""
    hb = pointed_shape(0, z - 0.3, w + 1.2, 10.8, l / 2 - 1.4, l / 2) - pointed_shape(0, z + 4.4, w - 3.0, (w - 3.0) * 0.87 + 0.4, l / 2 - 2, l / 2 - 0.9)
    out = [hb, crescent(1.5, l / 2 - 1.4, l / 2 - 0.5).translate((0, 0, z + 6.5)),
           box(-w / 2, w / 2, -l / 2, l / 2 - 0.5, z - 0.3, z + 3.2),
           Manifold.batch_hull([box(-w / 2 + 0.5, w / 2 - 0.5, -l / 2 + 0.9, l / 2 - 1, z + 3.1, z + 4.0), box(-w / 2 + 1.2, w / 2 - 1.2, -l / 2 + 1.6, l / 2 - 1, z + 4.6, z + 4.7)]),
           cyl_x(l / 2 - 3.2, z + 5.0, 1.3, -w / 2 + 1.2, w / 2 - 1.2, config.seg(24)),
           box(-w / 2 - 0.25, w / 2 + 0.25, -l / 2 + 0.6, l * 0.12, z + 1.6, z + 4.4),
           Manifold.batch_hull([box(-w / 2 - 0.25, w / 2 + 0.25, -l / 2 + 0.6, l * 0.12, z + 4.3, z + 4.4), box(-w / 2 + 0.7, w / 2 - 0.7, -l / 2 + 1.4, l * 0.12, z + 5.1, z + 5.2)]),
           cyl_x(l * 0.12, z + 4.7, 0.75, -w / 2, w / 2, 16), box(-w / 2 - 0.5, w / 2 + 0.5, -l / 2 - 0.5, -l / 2 + 1.0, z - 0.3, z + 4.6)]
    g = [cyl_y(s * w * q, z + 5.25, 0.3, -l / 2 + 1.2, l * 0.08, 8) for s in (-1, 1) for q in (0.12, 0.3)]
    return turn(D(U(out), g), x, y, ang)


def chest(x, y, z, ang=0.0, w=7.0, d=4.4, h=3.6):
    """Coffered chest with a rounded lid, straps and a lock plate; front towards local -Y."""
    lid = (cyl_x(0, z + h, d / 2, -w / 2, w / 2, config.seg(32)) ^ box(-w, w, -d, d, z + h - 0.1, z + h + d * 0.4))
    b = U([box(-w / 2, w / 2, -d / 2, d / 2, z - 0.3, z + h), lid])
    b = D(b, [box(-w, w, -d, -d / 2 + 0.3, z + h - 0.2, z + h + 0.15)])
    sw = fdm_min(0.8, 1.1)
    band = U([cyl_x(0, z + h, d / 2 + 0.35, -w, w, config.seg(32)) ^ box(-w, w, -d, d, z + h - 0.1, z + h + d * 0.4 + 0.3),
              box(-w, w, -d / 2 - 0.35, d / 2 + 0.35, z - 0.3, z + h)])
    out = [b] + [band ^ box(q - sw / 2, q + sw / 2, -9, 9, z - 1, z + 20) for q in (-w * 0.32, w * 0.32)]
    out.append(box(-0.8, 0.8, -d / 2 - 0.6, 0, z + h - 1.4, z + h + 0.8))
    return turn(U(out), x, y, ang)


def urn(x, y, z, r=1.5, h=3.6):
    return lathe([(0, -0.2), (r * 0.6, -0.2), (r, h * 0.42), (r * 0.85, h * 0.68), (r * 0.5, h * 0.8), (r * 0.72, h * 0.92), (r * 0.72, h), (0, h)], x, y, z, 24)


def cabinet(x, y, ang, r_in, z, w=11.0, h=22.0, dep=4.2, rows=2, cols=2):
    """Storage niches: a carved block standing against a round room wall (radius r_in), with pointed
    niches holding urns, bottles and rolled scrolls."""
    yb = -r_in - 0.4
    ya = yb + dep + r_in - math.sqrt(max(0.1, r_in ** 2 - (w / 2) ** 2))
    blk = Manifold.batch_hull([box(-w / 2, w / 2, yb, ya, z - 0.3, z + h - 2.5), box(-w / 2 + 2, w / 2 - 2, yb, ya - 1.2, z + h - 0.01, z + h)])
    blk = blk ^ cyl(0, 0, z - 1, r_in + 0.4, h + 3, config.seg(96))
    m = 1.1
    cw, ch = (w - m) / cols, (h - 3.4) / rows
    cuts, goods = [], []
    for i in range(cols):
        for j in range(rows):
            u, zn = -w / 2 + m / 2 + cw * (i + 0.5), z + 1.0 + ch * j
            cuts.append(pointed_shape(u, zn, cw - m, ch - m, ya - dep + 0.9, ya + 2, seg=48))
            k = i + 2 * j
            yy = ya - 1.7
            if k % 3 == 0:
                goods.append(urn(u, yy, zn, min(1.4, cw * 0.32), min(4.2, ch * 0.55)))
            elif k % 3 == 1:
                goods += [cyl_y(u + q, zn + 0.65 + r, 0.75, ya - dep + 0.5, ya - 0.4, 12) for q, r in ((-0.75, 0), (0.75, 0), (0, 1.25))]
            else:
                goods.append(lathe([(0, -0.2), (0.95, -0.2), (0.95, 2.0), (0.55, 2.7), (0.55, 3.6), (0, 3.6)], u, yy, zn, 20))
    return turn(U([D(blk, cuts)] + goods), x, y, ang)


def basket(x, y, z, r=2.8, h=4.2, fill=None, rng=None):
    """Woven basket heaped with small mushrooms (fill = 'fungi') or tubers."""
    n = fdm_pick(5, 3)
    b = fdm_pick(0.45, 0.65)
    rows = [cyl(x, y, z - 0.2 + k * h / n, r * (0.8 + 0.2 * k / n), h / n + 0.02, config.seg(32), r2=r * (0.84 + 0.2 * k / n) + 0.15) for k in range(n)]
    m = [U(rows), cyl(x, y, z + h - 0.3, r * 1.04 + 0.3, fdm_pick(0.9, 1.2), config.seg(32))]
    m = [D(U(m), [cyl(x, y, z + h - 0.4, r * fdm_pick(0.8, 0.7), 3, config.seg(32))])]
    m += [turn(box(-b, b, -r - 0.05, -r + 0.9, z - 0.2, z + h), x, y, 360 * k / 8) for k in range(8)]
    m.append(ball(x, y, z + h - 0.4, r * 0.82, (1, 1, fdm_pick(0.45, 0.55)), 20))
    rng = rng or np.random.default_rng(3)
    for k in range(7):
        px, py = polar(x, y, r * (0.52 if k else 0), 60 * k + 10)
        zz = z + h - 0.1 + (0.0 if k else 0.8)
        m.append(toadstool(px, py, zz - 0.5, 0.5, r * 0.36, r * 0.2, seg=16) if fill == "fungi" and not config.FDM else ball(px, py, zz + (0.2 if k else -0.3), max(r * 0.3, 0.7), (1, 1.2, 0.8), 12))
    return U(m)


def glow_lamp(x, y, z, h=11.0):
    """Street lamp: a stalagmite post holding a caged crystal between three claws."""
    r = fdm_pick(0.8, 0.95)
    post = lathe([(0, -0.5), (2.3, -0.5), (1.3, 1.2), (r, 3.0), (r, h - 2.4), (2.1, h - 1.1), (2.1, h), (0, h)], x, y, z)
    c = crystal(x, y, z + h, 1.1, 4.4)
    rl = fdm_pick(0.45, 0.55)
    claws = []
    for k in range(3):
        p = [polar(x, y, q, 120 * k + 30) for q in (1.6, 2.4, 1.3)]
        zs = (h - 0.4, h + 2.0, h + 4.0)
        pts = [(a, b, z + q) for (a, b), q in zip(p, zs)]
        claws += [Manifold.batch_hull([ball(*pts[i], rl, seg=12), ball(*pts[i + 1], rl, seg=12)]) for i in range(2)]
    return U([post, c] + claws)


# ------------------------------------------------------------------ registration
def filled(table):
    """Wrap every builder of a BUILDINGS table so that sealed voids inside its pieces are filled: on a resin printer
    they would trap liquid."""
    def fill(m):
        w = m.to_mesh()
        t = trimesh.Trimesh(w.vert_properties[:, :3], w.tri_verts, process=False)
        lab = trimesh.graph.connected_component_labels(t.face_adjacency, node_count=len(t.faces))
        vol = np.bincount(lab, np.einsum("ij,ij->i", t.triangles[:, 0], np.cross(t.triangles[:, 1], t.triangles[:, 2])))
        if (vol > 0).all():
            return m
        r = Manifold(Mesh(vert_properties=w.vert_properties[:, :3], tri_verts=w.tri_verts[(vol > 0)[lab]]))
        return r if r.status() == Error.NoError else m

    def wrap(f):
        @functools.wraps(f)
        def g(*a, **k):
            return {n: fill(m) for n, m in f(*a, **k).items()}
        return g
    return {key: (title, size, wrap(f)) for key, (title, size, f) in table.items()}
