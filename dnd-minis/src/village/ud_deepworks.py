"""Underdark Cavern City (#99), batch 4: Magma Forge (#108), Ore Lift and Crusher (#109), Deep-Dwarf Barracks (#110).

The deep-dwarf building tradition of the set: squat battered walls of great stone slabs, strapped and riveted.
Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.ud_kit import (PH, ball, basket, cave_plate, chest, crystal, crystals, fungi, glow_lamp, lathe, lean_in, polar, rock, spire,
                            stool, toadstool, turn, urn)
from village.ud_market import cask, heap, lump
from village.vkit import CLEAR, D, U, box, cyl, cyl_x, cyl_y, pointed_shape, rod


# ------------------------------------------------------------------ slab-work kit
def hull(pts):
    return Manifold.hull_points([tuple(map(float, p)) for p in pts])


def frustum(a, z0, b, z1):
    """Hull of rectangle a = (x0, x1, y0, y1) at z0 and rectangle b at z1."""
    return hull([(x, y, z0) for x in a[:2] for y in a[2:]] + [(x, y, z1) for x in b[:2] for y in b[2:]])


def inset(r, g):
    return (r[0] + g, r[1] - g, r[2] + g, r[3] - g)


def on_side(m, side, r):
    """Place a face-local solid (u along the face, outward -Y, face plane y = 0) on a side of rectangle r."""
    x0, x1, y0, y1 = r
    xc, yc = (x0 + x1) / 2, (y0 + y1) / 2
    return {"front": lambda: turn(m, xc, y0, 0), "right": lambda: turn(m, x1, yc, 90), "back": lambda: turn(m, xc, y1, 180), "left": lambda: turn(m, x0, yc, -90)}[side]()


def side_len(side, r):
    return r[1] - r[0] if side in ("front", "back") else r[3] - r[2]


def rivet(u, z, y=0.0, r=0.75):
    return ball(u, y, z, r, (1, 0.8, 1), 12)


def oct_slab(u, z0, w, h, y0, y1, grow=0.0, c=None):
    """Opening or panel with chamfered upper corners (45 degrees), foot at z0."""
    c = w * 0.3 if c is None else c
    a, t = w / 2 + grow, z0 + h + grow
    c = c + grow * 0.6
    return hull([(u + sx * q, y, z) for y in (y0, y1) for sx in (-1, 1) for q, z in ((a, z0), (a, t - c), (a - c, t))])


def straps(L, z, h, slope, zb, p=0.7, step=5.2, ends=True):
    """Riveted iron strap along a face."""
    n = max(2, int(round((L - 3) / step)))
    m = [box(-L / 2 - p * ends, L / 2 + p * ends, -p, 1.5, z, z + h), hull([(sx * (L / 2 + p * ends), y, q) for sx in (-1, 1) for y, q in ((-p, z), (0.2, z), (0.2, z - p - 0.2), (1.5, z - p - 0.2), (1.5, z))])]
    m += [rivet(-L / 2 + 1.5 + (L - 3) * k / n, z + h / 2, -p) for k in range(n + 1)]
    return lean_in(U(m), zb, slope)


def slab_joints(L, z0, z1, slope, rng, pitch=9.0, skip=()):
    """Cutters: open joints between great slabs, courses staggered; none in the u ranges of `skip`."""
    g, dep = fdm_pick(0.4, 0.6), fdm_pick(0.45, 0.4)
    out = []
    n = max(1, int(round((z1 - z0) / 10.5)))
    for k in range(n):
        za, zb = z0 + (z1 - z0) * k / n, z0 + (z1 - z0) * (k + 1) / n
        if k:
            out.append(box(-L / 2 - 2, L / 2 + 2, -1, dep, za - g / 2, za + g / 2))
        m = max(1, int(round(L / pitch)))
        for j in range(m):
            u = -L / 2 + L * (j + 0.5 * (1 + k % 2)) / m + rng.uniform(-0.9, 0.9)
            if abs(u) < L / 2 - 2.5 and not any(a - 0.8 < u < b + 0.8 for a, b in skip):
                out.append(box(u - g / 2, u + g / 2, -1, dep, za, zb))
    return lean_in(U(out), z0, slope)


def slit(u, z, h=13.0, w=2.0, t=9.0):
    """Arrow slit: riveted plate, pointed slit, splayed reveal. Returns (solid, cutter)."""
    gw = 1.9
    pl = D(oct_slab(u, z - 2.2, w + 2 * gw, h + 4.6, -0.8, 1.5, c=1.6), [])
    pl = U([pl] + [rivet(u + sx * (w / 2 + 1.0), q, -0.8, 0.6) for sx in (-1, 1) for q in (z - 1.1, z + h * 0.45, z + h - 1.0)])
    c = U([pointed_shape(u, z, w, h, -4, t), hull([(u + sx * q, y, zz) for sx in (-1, 1) for q, y in ((w / 2, 1.2), (w / 2 + 2.0, t)) for zz in (z, z + h - 1.6 - 0.0 * q)])])
    return pl, c


def slab_door(u, w=12.0, h=31.0, z0=PH, y1=9.0):
    """Squat riveted door surround with a hammer-and-anvil keystone. Returns (solid, cutter)."""
    a = oct_slab(u, z0 - 0.4, w, h + 0.4, -1.2, y1, 2.6)
    b = oct_slab(u, z0 - 0.4, w, h + 0.4, -0.4, y1, 4.2)
    out = [a, b]
    for s in (-1, 1):
        out += [frustum((u + s * (w / 2 + 2.4) - 2.6, u + s * (w / 2 + 2.4) + 2.6, -2.0, y1), z0 - 0.4, (u + s * (w / 2 + 2.4) - 2.0, u + s * (w / 2 + 2.4) + 2.0, -1.3, y1), z0 + 4.6)]
        out += [rivet(u + s * (w / 2 + 1.4), z, -1.2) for z in np.arange(z0 + 7, z0 + h - 3.5, 4.6)]
    zt = z0 + h + 1.2
    out += [hull([(u + q, y, z) for y in (-2.0, 1.5) for q, z in ((-2.4, zt - 1), (2.4, zt - 1), (-3.4, zt + 3.6), (3.4, zt + 3.6))]),
            hull([(u + q, y, z) for y, dz in ((-2.0, 0), (1.0, -3.0)) for q in (-2.4, 2.4) for z in (zt - 1.0 + dz * (y > 0), zt)])]
    hm = [box(u - 0.55, u + 0.55, -2.7, -1.8, zt - 0.4, zt + 2.0), box(u - 1.7, u + 1.7, -2.8, -1.8, zt + 1.6, zt + 3.1)]
    return U(out + hm), oct_slab(u, z0, w, h, -6, y1 + 3)


def fort(r, z0, z1, batter, t, rng, faces, joints=True):
    """Battered slab house: outer rectangle r at z0 leaning in by `batter` at z1, vertical inner faces, wall t thick
    at the top. faces = {side: [(kind, u, ...)]}. Returns (solid, cutters, inner rectangle)."""
    top = inset(r, batter)
    inn = inset(top, t)
    s = batter / (z1 - z0)
    add, cut = [frustum(r, z0, top, z1)], []
    for side in ("front", "right", "back", "left"):
        L = side_len(side, r)
        ops = faces.get(side, [])
        skip = []
        fa, fc = [], []
        for o in ops:
            if o[0] == "slit":
                a, c = slit(o[1], o[2], t=batter + t + 3)
                a, c = lean_in(a, z0, s), lean_in(c, z0, s)
                skip.append((o[1] - 3.2, o[1] + 3.2))
            else:
                a, c = slab_door(o[1], y1=batter + t + 0.5)
                skip.append((o[1] - 11, o[1] + 11))
            fa.append(a)
            fc.append(c)
        if joints:
            add[0] = add[0] - on_side(slab_joints(L, z0, z1, s, rng, skip=skip), side, r)
        fa.append(straps(L - 2 * s * (z1 - 0.8 - z0), z1 - 3.4, 2.6, s, z0))
        door = [o[1] for o in ops if o[0] == "door"]
        if not door:
            fa.append(straps(L - 0.4, z0 + 1.6, 2.4, s, z0))
        else:                                                       # low strap broken by the door
            for a, b in ((-L / 2, door[0] - 10.2), (door[0] + 10.2, L / 2)):
                fa.append(straps(b - a, z0 + 5.4, 2.4, s, z0, ends=False).translate(((a + b) / 2, 0, 0)))
        add += [on_side(m, side, r) for m in fa]
        cut += [on_side(m, side, r) for m in fc]
    for x, y in ((0, 2), (1, 2), (0, 3), (1, 3)):                  # riveted corner plates
        sx, sy = (1 if x == 0 else -1), (1 if y == 2 else -1)
        q0 = sorted((r[x] - sx * 0.55, r[x] + sx * 4.2)) + sorted((r[y] - sy * 0.55, r[y] + sy * 4.2))
        q1 = sorted((top[x] - sx * 0.55, top[x] + sx * 4.2)) + sorted((top[y] - sy * 0.55, top[y] + sy * 4.2))
        add.append(frustum(q0, z0, q1, z1 - 0.8))
        for q in np.arange(0.2, 0.85, 0.16):
            z = z0 + (z1 - z0) * q
            b = batter * q
            add += [ball(r[x] + sx * (b + 2.3), r[y] + sy * (b - 0.5), z, 0.75, seg=12), ball(r[x] + sx * (b - 0.5), r[y] + sy * (b + 2.3), z, 0.75, seg=12)]
    return U(add), cut, inn


def seat_hole(inn, z0, z1, g=2.2):
    """Room cutter whose top opens at 45 degrees by g: the seat of a lift-off roof."""
    return [box(*inn, z0, z1 + 5), frustum(inn, z1 - g, inset(inn, -g - 0.5), z1 + 0.5)]


def seat_plate(inn, z, g=2.2):
    c = CLEAR
    return frustum(inset(inn, c), z - g, inset(inn, -g + c), z + 0.02)


# ------------------------------------------------------------------ Magma Forge
def lava(x0, x1, y0, y1, z, rng):
    """Molten channel: a swirled glowing surface under drifting plates of dark crust."""
    out = [box(x0, x1, y0, y1, PH - 0.3, z)]
    p = 3.5
    for i, x in enumerate(np.arange(x0 + 0.9, x1, p)):
        for y in np.arange(y0 + 0.6 + (p / 2 if i % 2 else 0), y1, p):
            r = rng.uniform(1.6, 1.95)
            cx, cy, h = x + rng.uniform(-0.3, 0.3), y + rng.uniform(-0.3, 0.3), rng.uniform(0.5, 0.85)
            a0 = rng.uniform(0, 72)
            pts = [polar(cx, cy, r * rng.uniform(0.78, 1.12), a0 + 60 * k) for k in range(6)]
            tl = rng.uniform(-0.12, 0.12, 2)
            out.append(hull([(a, b, z - 0.3) for a, b in pts] + [(cx + (a - cx) * 0.93, cy + (b - cy) * 0.93, z + h + tl[0] * (a - cx) + tl[1] * (b - cy)) for a, b in pts]))
    return U(out) ^ box(x0, x1, y0, y1, 0, z + 3)


def lava_forge(seed=108):
    """Magma Forge (#108), 3x2. Pieces: base, roof."""
    rng = np.random.default_rng(seed)
    ZW = 38.0
    r = (-36.6, 21.4, -9.6, 23.8)
    ops = [("add", spire(x, y, [(0, a), (h * 0.3, a * 0.62), (h * 0.7, a * 0.35), (h, 0.6)], seed + k, 7, 0.6), 1.2) for k, (x, y, a, h) in enumerate(
        [(33.0, 21.2, 5.2, 34), (26.6, 22.4, 3.4, 20), (35.4, 13.2, 2.8, 15), (35.6, -23.0, 2.6, 13), (-35.8, -23.2, 2.4, 12)])]
    plate = cave_plate(3, 2, seed, flat=[(-38, 38, -26, 26)], ops=ops)
    dx = -8.0                                                                                   # door axis
    faces = {"front": [("door", dx - (r[0] + r[1]) / 2), ("slit", -22.5, 14), ("slit", 12.5, 14), ("slit", 22.5, 14)], "left": [("slit", -8, 14), ("slit", 8, 14)],
             "back": [("slit", u, 16) for u in (-20, 0, 20)], "right": []}
    walls, cuts, inn = fort(r, PH - 0.3, ZW, 1.8, 3.4, rng, faces)
    hy = 2.6                                                                                    # hearth arch in the east wall
    arch = turn(oct_slab(0, PH, 11.0, 13.0, -1.0, 6.0, 2.4), r[1], hy, 90)
    cuts += [turn(oct_slab(0, PH + 1.0, 11.0, 12.0, -6, 9), r[1], hy, 90)]
    # magma channel: from the rock at the back right, past the hearth, round the corner and along the front
    zl = PH + 1.0
    ch_x, ch_y = (24.6, 31.4), (-20.9, -14.1)
    lv = [lava(ch_x[0], ch_x[1], ch_y[0], 20.0, zl, rng), lava(-34.0, ch_x[0] + 0.1, ch_y[0], ch_y[1], zl, rng), lava(inn[1] - 3.0, ch_x[0] + 0.1, hy - 5.5, hy + 5.5, zl, rng)]
    curb = []

    def kerb(x0, x1, y0, y1):
        along = x1 - x0 > y1 - y0
        L = (x1 - x0) if along else (y1 - y0)
        n = max(1, int(round(L / 5.5)))
        for k in range(n):
            a, b = L * k / n + 0.0, L * (k + 1) / n
            h = 3.0 + rng.uniform(-0.25, 0.35)
            q = (x0 + a, x0 + b, y0, y1) if along else (x0, x1, y0 + a, y0 + b)
            curb.append(frustum(q, PH - 0.3, inset(q, 0.35), PH + h))
    kerb(-36.0, 34.0, ch_y[0] - 2.2, ch_y[0])
    kerb(-36.0, ch_x[0], ch_y[1], ch_y[1] + 2.2)
    kerb(ch_x[1], ch_x[1] + 2.2, ch_y[0], 17.0)
    kerb(ch_x[0] - 2.2, ch_x[0], ch_y[1] + 2.2, hy - 7.8)
    kerb(ch_x[0] - 2.2, ch_x[0], hy + 7.8, 17.0)
    kerb(-36.2, -34.0, ch_y[0], ch_y[1])
    # grated bridge
    zb = PH + 3.0
    b0, b1 = dx - 6.2, dx + 6.2
    grate = box(b0, b1, ch_y[0] - 2.2, ch_y[1] + 2.2, zb, zb + 1.6)
    bw = fdm_pick(1.0, 1.2)
    nx, ny = 5, 4
    holes = []
    for i in range(nx):
        for j in range(ny):
            ax, ay = b0 + 1.4 + (b1 - b0 - 2.8 + bw) * i / nx, ch_y[0] + (ch_y[1] - ch_y[0] + bw) * j / ny
            holes.append(box(ax, ax + (b1 - b0 - 2.8 + bw) / nx - bw, ay, ay + (ch_y[1] - ch_y[0] + bw) / ny - bw, zb - 1, zb + 3))
    br = [D(grate, holes)]
    for s in (-1, 1):
        x = dx + s * 5.6
        br += [box(x - 0.7, x + 0.7, ch_y[0] - 2.0, ch_y[1] + 2.0, zb + 7.6, zb + 8.9)]
        for y in (ch_y[0] - 1.3, (ch_y[0] + ch_y[1]) / 2, ch_y[1] + 1.3):
            br += [box(x - 0.7, x + 0.7, y - 0.7, y + 0.7, zb, zb + 8.8), ball(x, y, zb + 9.2, 1.1, seg=16)]
        br += [hull([(x + a, y, z) for a in (-0.6, 0.6) for y, z in ((ch_y[0] - 1.8 + (6.8 + 3.6) * 0.5 * q, zb + 0.8 + 6.8 * c) for q, c in ((k, 0), (k + 0.22, 0), (k + 0.78, 1), (k + 1, 1)))]) for k in (0, 1)]
    br += [box(b0 + 0.4, b1 - 0.4, ch_y[1] + 2.1, r[2] + 0.9, PH - 0.3, PH + 1.6), box(b0 + 0.4, b1 - 0.4, -24.6, ch_y[0] - 2.1, PH - 0.3, PH + 1.6)]
    base = D(U([plate, walls, arch]), seat_hole(inn, PH, ZW) + cuts)
    g = fdm_pick(0.35, 0.5)
    flags = [box(x - g / 2, x + g / 2, inn[2], inn[3], PH - 0.3, PH + 0.5) for x in np.arange(inn[0] + 7, inn[1] - 14, 7.4)] + [box(inn[0], inn[1] - 14.5, y - g / 2, y + g / 2, PH - 0.3, PH + 0.5) for y in np.arange(inn[2] + 6, inn[3] - 2, 6.6)]
    base = D(base, [U(flags)])
    # ---- interior
    hx = inn[1]
    fur = []
    # hearth: kerbed bay of magma against the east wall, stone breast above
    fur += [box(hx - 5.2, hx - 3.0, hy - 7.6, hy + 7.6, PH - 0.3, PH + 5.4), box(hx - 5.2, hx + 0.5, hy + 5.5, hy + 7.7, PH - 0.3, PH + 5.4), box(hx - 5.2, hx + 0.5, hy - 7.7, hy - 5.5, PH - 0.3, PH + 5.4)]
    fur += [box(hx - 5.6, hx - 2.8, hy - 8.0, hy + 8.0, PH + 5.3, PH + 6.6)]
    fur += [hull([(x, hy + s * 8.0, z) for s in (-1, 1) for x, z in ((hx + 0.5, PH + 15), (hx + 0.5, ZW - 3.0), (hx - 0.6, PH + 15), (hx - 5.4, PH + 20), (hx - 5.4, PH + 23), (hx - 2.0, ZW - 3.0))])]
    fur += [ball(hx - 5.4, hy + q, PH + 21.5, 0.8, seg=12) for q in (-6, -2, 2, 6)]
    # anvil on its block
    ax, ay = 1.0, 1.6
    zt = PH + 6.0
    fur += [lathe([(0, -0.3), (4.4, -0.3), (3.8, 1.2), (3.6, 6.0), (0, 6.0)], ax, ay, PH, 8), lathe([(3.0, 2.6), (4.4, 2.6), (4.4, 3.9), (3.0, 3.9)], ax, ay, PH, 8)]
    fur += [frustum((ax - 3.0, ax + 3.0, ay - 1.9, ay + 1.9), zt - 0.1, (ax - 1.7, ax + 1.7, ay - 1.1, ay + 1.1), zt + 1.6), frustum((ax - 1.7, ax + 1.7, ay - 1.1, ay + 1.1), zt + 1.55, (ax - 3.6, ax + 3.4, ay - 1.7, ay + 1.7), zt + 3.2),
            box(ax - 3.6, ax + 3.4, ay - 1.7, ay + 1.7, zt + 3.1, zt + 4.6), hull([(ax + 3.3, ay + s * 1.6, z) for s in (-1, 1) for z in (zt + 2.7, zt + 4.6)] + [(ax + 7.0, ay + s * 0.5, z) for s in (-1, 1) for z in (zt + 3.9, zt + 4.6)]),
            box(ax - 1.2, ax + 3.0, ay - 0.6, ay + 0.6, zt + 4.5, zt + 5.4), box(ax - 3.0, ax - 0.8, ay - 1.3, ay + 1.3, zt + 4.5, zt + 6.4)]
    # quench trough
    qx, qy = -9.0, 15.4
    tr = frustum((qx - 6.0, qx + 6.0, qy - 2.9, qy + 2.9), PH - 0.3, (qx - 6.6, qx + 6.6, qy - 3.5, qy + 3.5), PH + 7.0)
    fur += [D(tr, [box(qx - 5.0, qx + 5.0, qy - 1.9, qy + 1.9, PH + 5.4, PH + 9)])] + [box(qx + u - 0.7, qx + u + 0.7, qy - 3.7, qy + 3.7, PH - 0.3, PH + 6.0) for u in (-4.2, 0, 4.2)]
    fur += [rod((qx + 2.5, qy + 0.4, PH + 5.0), (qx + 6.8, qy - 3.0, PH + 12.0), fdm_pick(0.6, 0.7), 12), cyl_y(qx - 2.4, PH + 5.3, 0.5, qy - 1.95, qy + 1.95, 10)]
    # tool wall on the back wall: rail and hanging tools
    yw = inn[3]
    fur += [box(-33.0, -17.5, yw - 1.2, yw + 0.5, z, z + 1.5) for z in (PH + 21, PH + 11)] + [hull([(x, y, z) for x in (-33.0, -17.5) for y, z in ((yw - 1.2, z0), (yw + 0.4, z0), (yw + 0.4, z0 - 1.8))]) for z0 in (PH + 21.05, PH + 11.05)]
    rt = fdm_pick(0.6, 0.7)
    ty = yw - 1.0
    for k, u in enumerate((-31.6, -28.2, -24.8, -21.4, -18.6)):
        fur.append(cyl(u, ty - 0.2, PH + 12.0, rt, 11.6, 12))
        if k % 2 == 0:
            fur += [hull([(u + sx * 1.6, y, z) for sx in (-1, 1) for y in (ty - 1.3, yw) for z in (PH + 23.4, PH + 25.6)]), hull([(u + sx * 1.6, y, z) for sx in (-1, 1) for y, z in ((ty - 1.3, PH + 23.5), (yw, PH + 23.5), (yw, PH + 21.9))])]
        elif k == 1:
            fur += [rod((u, ty - 0.2, PH + 23), (u - 1.2, ty - 0.2, PH + 26), rt, 12), rod((u, ty - 0.2, PH + 23), (u + 1.2, ty - 0.2, PH + 26), rt, 12)]
        else:
            fur += [cyl_y(u, PH + 24.6, 1.9, ty - 0.9, yw, 20)]
    wb = [box(-33.4, -17.2, yw - 6.0, yw + 0.3, PH + 7.4, PH + 8.9)] + [box(x - 1.0, x + 1.0, yw - 5.6, yw + 0.3, PH - 0.3, PH + 7.5) for x in (-32.2, -25.4, -18.4)]   # bench below
    wb += [box(-31.5, -28.0, yw - 4.6, yw - 2.2, PH + 8.8, PH + 10.0), lump(-24.0, yw - 3.4, PH + 8.8, 1.3, rng), rod((-22.4, yw - 5.0, PH + 9.4), (-18.8, yw - 2.8, PH + 9.4), 0.7, 12)]
    fur += wb
    # lever bellows blowing into the hearth
    bx, by, zq = 9.6, 14.2, PH + 6.0
    fur += [box(bx - 6.2, bx - 4.4, by - 3.2, by + 3.2, PH - 0.3, PH + 6.2), box(bx - 0.6, bx + 1.2, by - 2.8, by + 2.8, PH - 0.3, PH + 6.2)]
    lo = hull([(bx - 7.0, by - 4.2, z) for z in (zq, zq + 1.3)] + [(bx - 7.0, by + 4.2, z) for z in (zq, zq + 1.3)] + [(bx + 3.4, by + s * 1.4, z) for s in (-1, 1) for z in (zq, zq + 1.3)])
    folds = []
    for k in range(3):
        g_ = 0.35 if k % 2 == 0 else 0.0
        z_a, z_b = zq + 1.2 + 1.5 * k, zq + 1.2 + 1.5 * (k + 1)
        folds.append(hull([(bx - 6.6 + g_, by + s * (3.8 - g_), z) for s in (-1, 1) for z in (z_a, z_b)] + [(bx + 3.2, by + s * (1.2), zq + 1.2 + 0.9 * q) for s in (-1, 1) for q in (k, k + 1)]))
    up = hull([(bx - 7.0, by + s * 4.2, z) for s in (-1, 1) for z in (zq + 5.6, zq + 6.9)] + [(bx + 3.4, by + s * 1.4, z) for s in (-1, 1) for z in (zq + 3.8, zq + 5.1)])
    noz = hull([(bx + 3.0, by + s * 1.2, z) for s in (-1, 1) for z in (zq + 0.4, zq + 3.6)] + [(hx - 2.4 + s * 0.9, hy + 7.2, z) for s in (-1, 1) for z in (zq - 0.4, zq + 1.6)])
    fur += [lo] + folds + [up, noz, box(bx + 2.4, bx + 4.2, by - 1.4, by + 1.4, PH - 0.3, zq + 0.8)]
    post = [box(bx - 1.0, bx + 0.6, by - 6.2, by - 4.6, PH - 0.3, PH + 21.0), box(bx - 1.8, bx + 1.4, by - 6.9, by - 3.9, PH - 0.3, PH + 1.6)]
    lev = [rod((bx - 10.6, by - 4.4, PH + 14.4), (bx + 4.4, by - 4.4, PH + 21.6), fdm_pick(0.75, 0.85), 14), ball(bx - 10.8, by - 4.4, PH + 14.3, 1.2, seg=14), cyl_y(bx - 0.2, PH + 19.4, 1.1, by - 6.8, by - 3.2, 16),
           box(bx - 7.0, bx - 5.4, by - 5.1, by - 3.4, zq + 5.6, PH + 17.4)]
    fur += post + lev
    fur += [cask(-31.0, -3.4, PH, 2.7, 7.2), heap(-24.8, -2.6, PH, 3.0, rng, 9, 1.4), chest(-19.0, -4.0, PH, 0, 6.4, 4.0, 3.4)]
    fur = U(fur) ^ box(inn[0] - 0.6, inn[1] + 0.6, inn[2] - 0.6, inn[3] + 0.6, PH - 0.4, ZW - 2.4)
    yard = [glow_lamp(-30.6, -11.8, PH, 10.0), heap(16.0, -10.6, PH, 1.8, rng, 6, 1.0), crystals(35.6, 5.0, PH, 4, 7, rng, 1.1, 1.8)]
    lim = box(-37.9, 37.9, -25.2, 25.2, 0, 200)
    base = U([base, fur] + lv + curb + br + yard) ^ lim

    # ---- stone slab roof: hipped at 45 degrees, straps on the hips, flue over the hearth
    top = inset(r, 1.8)
    hr = (top[3] - top[2]) / 2 - 3.4
    e = inset(top, -1.0)
    m = [frustum(top, ZW, e, ZW + 1.0), frustum(e, ZW + 0.99, e, ZW + 2.4), frustum(e, ZW + 2.39, inset(e, hr), ZW + 2.4 + hr), seat_plate(inn, ZW)]
    k = 4                                                                                      # overlapping slab courses
    for i in range(1, k):
        q = hr * i / k
        m.append(frustum(inset(e, q - 0.75), ZW + 2.4 + q - 0.0, inset(e, q + 1.6), ZW + 2.4 + q + 2.35))
        m.append(frustum(inset(e, q), ZW + 1.65 + q, inset(e, q - 0.75), ZW + 2.41 + q))
    rf = U(m)
    g = fdm_pick(0.45, 0.65)
    jc = []                                                                                    # joints between the slabs
    for side in ("front", "back", "left", "right"):
        L = side_len(side, e)
        for i in range(k):
            q0, q1 = hr * i / k, hr * (i + 1) / k
            n = int((L - 2 * q1) / 9.5)
            for j in range(n + 1):
                u = (j - n / 2 + (0.25 if i % 2 else -0.25)) * 9.5
                if abs(u) < L / 2 - q1 - 2.5:
                    jc.append(on_side(hull([(u + s * g / 2, y, z) for s in (-1, 1) for y, z in ((q0 + 0.2, ZW + 2.4 + q0 + (0.75 if i else 0.1)), (q1 - 0.4, ZW + 2.4 + q1 - 0.1), (q0 + 0.2 - 3, ZW + 2.4 + q0 + 3), (q1 - 3.4, ZW + 2.4 + q1 + 3))]), side, e))
    rf = D(rf, jc)
    zr = ZW + 2.4 + hr
    hips = []
    tr_ = inset(e, hr)
    for x, y in ((0, 2), (1, 2), (0, 3), (1, 3)):
        a, b = np.array([e[x], e[y], ZW + 2.2]), np.array([tr_[x], tr_[y], zr])
        w_ = 1.5
        hips.append(Manifold.batch_hull([ball(*p, w_, seg=8) for p in (a + (b - a) * 0.04, b)]))
        hips += [ball(*(a + (b - a) * q + np.array([0, 0, 1.2])), 1.0, seg=12) for q in (0.2, 0.4, 0.6, 0.8)]
    ridge = [frustum(inset(tr_, -1.6), zr - 1.0, inset(tr_, -0.6), zr + 1.6)] + [ball(x, y, zr + 1.6, 0.9, seg=12) for x in np.linspace(tr_[0], tr_[1], 6) for y in (tr_[2] + 0.6, tr_[3] - 0.6)]
    fx, fy = 13.0, 4.0
    flue = [frustum((fx - 4.0, fx + 4.0, fy - 4.0, fy + 4.0), ZW + 8, (fx - 3.4, fx + 3.4, fy - 3.4, fy + 3.4), zr + 9), frustum((fx - 3.4, fx + 3.4, fy - 3.4, fy + 3.4), zr + 8.9, (fx - 4.6, fx + 4.6, fy - 4.6, fy + 4.6), zr + 10.2),
            box(fx - 4.6, fx + 4.6, fy - 4.6, fy + 4.6, zr + 10.1, zr + 11.8)]
    for s in ("front", "back", "left", "right"):
        flue += [on_side(straps(7.0, zr + 4.4, 1.8, 0.0, 0, 0.6, 2.6), s, (fx - 3.6, fx + 3.6, fy - 3.6, fy + 3.6))]
    vents = []
    for vx in (-24.0, -12.0):
        vents += [frustum((vx - 2.6, vx + 2.6, 4.9, 10.1), zr - 2, (vx - 2.2, vx + 2.2, 5.3, 9.7), zr + 4.2), frustum((vx - 2.2, vx + 2.2, 5.3, 9.7), zr + 4.1, (vx - 3.2, vx + 3.2, 4.3, 10.7), zr + 5.1), box(vx - 3.2, vx + 3.2, 4.3, 10.7, zr + 5.09, zr + 6.2), frustum((vx - 3.2, vx + 3.2, 4.3, 10.7), zr + 6.19, (vx - 1.0, vx + 1.0, 6.5, 8.5), zr + 8.0)]
    b = inset(inn, 2.0)
    hb = (b[3] - b[2]) / 2 - 1.6
    core = [box(*b, ZW - 6, ZW + 0.6), frustum(b, ZW + 0.59, inset(b, hb), ZW + 0.6 + hb), frustum((fx - 2.0, fx + 2.0, fy - 2.0, fy + 2.0), ZW + 5, (fx - 2.0, fx + 2.0, fy - 2.0, fy + 2.0), zr + 20)]
    roof = D(U([rf] + hips + ridge + flue + vents), core)
    return {"base": base, "roof": roof ^ lim}


lava_forge.open_view = (("roof",),)


# ------------------------------------------------------------------ Ore Lift and Crusher
def _chain(x, y, z0, z1, r=None):
    """Hanging chain: a cord with link beads (alternating links would fall below the minimum feature)."""
    r = r or fdm_pick(0.5, 0.6)
    n = max(2, int((z1 - z0) / 2.0))
    return U([cyl(x, y, z0, r, z1 - z0, 10)] + [ball(x, y, z0 + (z1 - z0) * (k + 0.5) / n, r + 0.42, (1, 0.7, 1.1) if k % 2 else (0.7, 1, 1.1), 10) for k in range(n)])


def ore_cart(x, y, z, rng, load=True):
    """Riveted ore cart on four wheels, axis along X; wheels stand on z."""
    zb = z + 2.6
    a, b = (-5.0, 5.0, -3.2, 3.2), (-6.2, 6.2, -4.2, 4.2)
    m = D(frustum(a, zb, b, zb + 6.4), [frustum(inset(a, 1.0), zb + 4.2, inset(b, 1.2), zb + 6.5)])
    m = [m, D(box(-6.6, 6.6, -4.6, 4.6, zb + 5.2, zb + 6.8), [box(-5.0, 5.0, -3.0, 3.0, zb, zb + 9)]), frustum((-6.0, 6.0, -4.0, 4.0), zb + 4.6, (-6.6, 6.6, -4.6, 4.6), zb + 5.21)]
    for s in (-1, 1):
        for u in (-3.4, 0, 3.4):
            m.append(hull([(u + q, s * v, zz) for q in (-0.7, 0.7) for v, zz in ((3.0, zb), (3.7, zb), (4.4, zb + 5.4), (3.0, zb + 5.4))]))
            m += [ball(u, s * (3.75 + 0.1 * q), zb + q, 0.6, seg=10) for q in (1.4, 3.6)]
        m += [cyl_y(u, z + 1.9, 2.0, *sorted((s * 1.9, s * 3.3)), config.seg(24)) for u in (-2.9, 2.9)] + [cyl_y(u, z + 1.9, 0.8, *sorted((s * 1.9, s * 4.0)), 14) for u in (-2.9, 2.9)]
        m.append(box(s * 7.2 - 0.6, s * 7.2 + 0.6, -1.0, 1.0, zb + 0.2, zb + 2.0) + box(*sorted((s * 4.6, s * 7.4)), -1.0, 1.0, zb + 0.2, zb + 1.6))
    m += [box(-4.6, 4.6, -2.2, 2.2, z + 1.2, zb + 0.2)]
    if load:
        m += [heap(0, 0, zb + 5.0, 3.0, rng, 9, 1.35)] + [lump(u, v, zb + 5.0, 1.4, rng) for u in (-3.6, 3.6) for v in (-1.6, 1.6)] + [crystal(3.0, 0.4, zb + 5.4, 0.8, 3.6, 20, 60)]
    return U(m).translate((x, y, 0))


def ore_works(seed=109):
    """Ore Lift and Crusher (#109), 2x2. One piece: open hoist and stamp mill between two riveted slab walls."""
    rng = np.random.default_rng(seed)
    sx, sy = -11.6, 9.0                                                                          # shaft axis
    ops = [("add", spire(x, y, [(0, a), (h * 0.35, a * 0.6), (h, 0.6)], seed + k, 6, 0.5), 1.0) for k, (x, y, a, h) in enumerate([(-22.4, -22.6, 2.6, 13), (-17.8, -23.4, 1.7, 7), (22.8, 5.4, 2.2, 11)])]
    plate = cave_plate(2, 2, seed, flat=[(-26, 26, -26, 26)], ops=ops)
    out = [plate]
    # back wall and west wall: battered slabs, strapped both sides
    t, ZT, bt = 3.6, 34.0, 0.7
    rb = (-24.2, 24.2, 19.9, 24.2)
    rw = (-24.2, -20.2, -6.0, 24.2)
    for rr, sides, zz in ((rb, ("front", "back"), ZT), (rw, ("left", "right"), 26.0)):
        m = frustum(rr, PH - 0.3, inset(rr, bt), zz)
        s = bt / (zz - PH + 0.3)
        for sd in sides:
            L = side_len(sd, rr)
            m = m - on_side(slab_joints(L, PH, zz, s, rng, 8.5), sd, rr)
        dress = [on_side(straps(side_len(sd, rr) - 1.6, z, 2.4, s, PH), sd, rr) for sd in sides for z in (PH + 3.0, zz - 9.5)]
        cap = frustum(inset(rr, bt), zz - 0.02, inset(rr, bt - 0.8), zz + 0.8) + box(*inset(rr, bt - 0.8), zz + 0.78, zz + 2.6)
        out.append(U([m, cap] + dress))
    out.append(frustum((-24.4, -20.0, -7.6, -4.4), PH - 0.3, (-23.8, -20.6, -7.0, -5.0), 29.0) + lathe([(0, 0), (1.6, 0), (2.2, 1.0), (2.2, 2.0), (0, 4.4)], -22.2, -6.0, 28.9, 6))
    # shaft: octagonal strapped kerb round a dark pit with rungs
    rk = 7.6
    k8 = 1 / math.cos(math.pi / 8)
    o = lambda r0, z0, h, r1=None: cyl(sx, sy, z0, r0 * k8, h, 8, r2=(r1 or r0) * k8).translate((-sx, -sy, 0)).rotate((0, 0, 22.5)).translate((sx, sy, 0))
    pit = D(U([o(rk + 0.9, PH - 0.3, 1.4), o(rk, PH, 6.0), o(rk, PH + 4.6, 0.7, rk + 0.7), o(rk + 0.7, PH + 5.28, 1.4)] + [turn(rivet(u, PH + 3.0, -rk), sx, sy, a) for a in range(0, 360, 45) for u in (-2.0, 2.0)]), [])
    out.append(pit)
    cut = [o(rk - 2.0, 0.9, 20)]
    rungs = [box(sx - 1.8, sx + 1.8, sy + rk - 3.4, sy + rk - 1.8, z, z + 1.1) for z in (2.0, 4.4, 6.8)]
    # hoist: two slab legs, head beam, sheave, winch drum with crank, chain, bucket
    zb = 40.0
    h = []
    for s in (-1, 1):
        x = sx + s * 7.7
        h += [frustum((x - 1.3, x + 1.3, sy - 3.4, sy + 3.4), PH - 0.3, (x - 1.0, x + 1.0, sy - 1.3, sy + 1.3), zb)]
        h += [ball(x + q, sy, z, 0.7, seg=10) for z in (14, 20, 34) for q in ((1.2,) if s > 0 else (-1.2,))]
    h += [box(sx - 9.8, sx + 9.8, sy - 1.5, sy + 1.5, zb - 0.1, zb + 2.6), hull([(sx + u, sy + v, z) for v in (-1.5, 1.5) for u, z in ((-9.8, zb + 2.5), (9.8, zb + 2.5), (-6, zb + 4.4), (6, zb + 4.4))])]
    h += [hull([(sx + s * a, sy + v, z) for v in (-0.9, 0.9) for a, z in ((7.2, 32.4), (7.2, 34.6), (2.0, zb), (4.2, zb))]) for s in (-1, 1)]
    h += [cyl_x(sy, 26.0, 1.9, sx - 7.4, sx + 7.4, config.seg(28)), cyl_x(sy, 26.0, 0.9, sx + 7.0, sx + 11.6, 16)]
    h += [cyl_x(sy, 26.0, 2.7, sx + a, sx + a + 1.2, config.seg(28)) for a in (-5.6, 4.4)] + [cyl_x(sy, 26.0, 2.3, sx + a, sx + a + 1.1, config.seg(28)) for a in (-3.4, -1.3, 0.8, 2.6)]
    h += [box(sx + 10.4, sx + 11.6, sy - 0.8, sy + 0.8, 20.6, 26.4), cyl_x(sy, 20.8, fdm_pick(0.7, 0.8), sx + 10.5, sx + 14.0, 12)]
    h += [_chain(sx, sy - 1.6, 15.8, 26.0)]
    zq = 9.4                                                                                     # bucket: steep keel, hoops, bail
    bk = D(lathe([(0, -3.4), (0.5, -3.4), (3.2, 0), (3.9, 5.0), (0, 5.0)], sx, sy - 1.6, zq, 28), [lathe([(0, 3.4), (2.6, 3.4), (2.9, 6), (0, 6)], sx, sy - 1.6, zq, 28)])
    h += [bk, lathe([(2.6, 3.4), (4.0, 3.4), (4.4, 3.8), (4.4, 5.2), (2.9, 5.2)], sx, sy - 1.6, zq, 28), heap(sx, sy - 1.6, zq + 3.4, 2.4, rng, 6, 1.0)]
    h += [rod((sx + s * 3.7, sy - 1.6, zq + 4.8), (sx, sy - 1.6, zq + 9.2), fdm_pick(0.6, 0.7), 12) for s in (-1, 1)] + [ball(sx, sy - 1.6, zq + 9.2, 1.0, seg=12)]
    # stamp mill
    mx, my = 11.6, 15.6
    ml = [frustum((mx - 8.6, mx + 8.6, my - 3.4, my + 3.2), PH - 0.3, (mx - 8.2, mx + 8.2, my - 3.0, my + 3.2), PH + 4.4)]
    for s in (-1, 1):
        x = mx + s * 8.6
        ml += [frustum((x - 1.4, x + 1.4, my - 3.2, my + 3.0), PH - 0.3, (x - 1.1, x + 1.1, my - 1.6, my + 2.0), 31.0), box(x - 1.5, x + 1.5, my - 5.6, my, PH - 0.3, PH + 11.6)]
        ml += [ball(x, my - 5.6, z, 0.75, (1, 0.7, 1), 12) for z in (PH + 3, PH + 7)]
    for z in (20.4, 29.0):
        ml.append(box(mx - 9.6, mx + 9.6, my - 1.5, my + 1.9, z, z + 2.4))
        ml += [ball(mx + u, my - 1.5, z + 1.2, 0.75, (1, 0.7, 1), 12) for u in (-8.6, -2.8, 2.8, 8.6)]
    ml.append(frustum((mx - 9.6, mx + 9.6, my - 1.5, my + 1.9), 31.39, (mx - 8.4, mx + 8.4, my - 0.5, my + 0.9), 33.0))
    lifts = (0.6, 5.2, 2.8)
    for u, q in zip((-5.4, 0.0, 5.4), lifts):
        z = PH + 4.4 + q
        x = mx + u
        ml += [frustum((x - 1.0, x + 1.0, my - 1.2, my + 1.2), z - 0.4, (x - 2.0, x + 2.0, my - 2.2, my + 2.2), z + 0.8), box(x - 2.0, x + 2.0, my - 2.2, my + 2.2, z + 0.79, z + 5.4), frustum((x - 2.0, x + 2.0, my - 2.2, my + 2.2), z + 5.38, (x - 1.0, x + 1.0, my - 1.0, my + 1.0), z + 6.4)]
        ml += [box(x - 1.0, x + 1.0, my - 0.8, my + 1.0, z + 5, 34.2 + q), box(x - 1.3, x + 1.3, my - 3.4, my + 0.4, z + 9.0, z + 10.6), hull([(x + a, y, zz) for a in (-1.3, 1.3) for y, zz in ((my - 3.4, z + 9.01), (my - 0.7, z + 9.01), (my - 0.7, z + 6.4))])]
        ml += [lump(x + a, my - 2.4, PH + 4.3, 0.95, rng) for a in (-1.6, 1.4)]
        ml.append(box(x - 1.0, x + 1.0, my - 0.8, my + 0.8, PH + 4.0, z)) if q > 0 else None
    # cam shaft with lifting arms and a flywheel at its east end
    zc, yc = PH + 11.0, my - 4.4
    ml += [cyl_x(yc, zc, 1.3, mx - 9.6, mx + 13.2, config.seg(24))]
    for u, a in zip((-5.4, 0.0, 5.4), (200, 70, 320)):
        ml += [cyl_x(yc, zc, 1.9, mx + u - 1.2, mx + u + 1.2, config.seg(24)), hull([(mx + u + b, yc + math.cos(math.radians(a + d)) * r_, zc + math.sin(math.radians(a + d)) * r_) for b in (-0.8, 0.8) for d, r_ in ((-40, 1.8), (40, 1.8), (-9, 3.3), (9, 3.3))])]
    fx = mx + 11.6
    wr = 11.0
    whl = D(cyl_x(yc, zc, wr, fx - 0.9, fx + 0.9, config.seg(64)), [cyl_x(yc, zc, wr - 1.8, fx - 3, fx + 3, config.seg(64))])
    ml += [whl, cyl_x(yc, zc, 2.4, fx - 1.4, fx + 1.4, config.seg(24))] + [(box(fx - 0.7, fx + 0.7, -wr + 0.6, wr - 0.6, -0.8, 0.8)).rotate((a, 0, 0)).translate((0, yc, zc)) for a in (15, 75, 135)]
    # rails, cart, sorting table
    ry = -10.4
    tk = [box(x - 1.1, x + 1.1, ry - 5.2, ry + 5.2, PH - 0.4, PH + 0.9) for x in np.arange(-22.6, 23.5, 4.5)]
    for s in (-1, 1):
        y = ry + s * 2.7
        tk += [box(-24.0, 24.0, y - 0.55, y + 0.55, PH - 0.3, PH + 2.0), box(-24.0, 24.0, y - 0.75, y + 0.75, PH + 1.3, PH + 2.0) if not config.FDM else box(-24, 24, y - 0.6, y + 0.6, PH, PH + 2.0)]
    tk += [frustum((-24.6, -22.4, ry - 4.4, ry + 4.4), PH - 0.3, (-24.4, -23.0, ry - 4.0, ry + 4.0), PH + 6.0)]
    ct = ore_cart(-9.0, ry, PH + 1.95, rng)
    tx, ty = 10.6, -20.4
    tb = [box(tx - 9.0, tx + 9.0, ty - 3.8, ty + 3.8, PH + 7.6, PH + 9.0)] + [frustum((x - 1.6, x + 1.6, ty - 3.2, ty + 3.2), PH - 0.3, (x - 1.0, x + 1.0, ty - 3.4, ty + 3.4), PH + 7.7) for x in (tx - 6.8, tx + 6.8)]
    tb += [D(box(tx - 9.4, tx + 9.4, ty - 4.2, ty + 4.2, PH + 7.6, PH + 10.2), [box(tx - 8.4, tx + 8.4, ty - 3.2, ty + 3.2, PH, PH + 20)]), box(tx - 0.6, tx + 0.6, ty - 3.6, ty + 3.6, PH + 8.9, PH + 10.2)]
    tb += [heap(tx - 5.6, ty + 0.4, PH + 8.9, 2.4, rng, 8, 1.1), lump(tx - 2.2, ty - 1.4, PH + 8.9, 1.0, rng), crystals(tx + 4.2, ty + 0.2, PH + 8.9, 7, 5.2, rng, 0.9, 2.2), crystal(tx + 7.0, ty - 1.4, PH + 8.9, 0.8, 2.8, 10, 40)]
    misc = [basket(-1.4, -21.2, PH, 2.4, 4.0), glow_lamp(-11.0, -21.0, PH, 11.0), crystals(21.6, -3.0, PH, 5, 7.5, rng, 1.2), heap(1.8, 1.8, PH, 3.2, rng, 10, 1.4), stool(1.6, -17.6, PH, 4.6, 1.8),
            rod((6.4, 1.4, PH), (9.4, 3.0, PH + 12.5), fdm_pick(0.6, 0.7), 12), hull([(9.4 + a, 3.0 + b, PH + 12.4 + c) for a, b, c in ((-3.2, -0.4, -1.8), (-3.2, 0.4, -1.8), (3.2, -0.4, -1.8), (3.2, 0.4, -1.8), (-0.9, -0.8, 0.9), (0.9, 0.8, 0.9), (-0.9, 0.8, -0.8), (0.9, -0.8, -0.8))]),
            toadstool(-20.4, -17.8, PH, 3.0, 2.0)]
    body = D(U(out), cut)
    return {"works": U([body] + rungs + h + ml + tk + [ct] + tb + misc) ^ box(-25.2, 25.2, -25.2, 25.2, 0, 200)}


# ------------------------------------------------------------------ Deep-Dwarf Barracks
def bunk(x, y, z, w=9.0, l=17.0, ang=0.0):
    """Two-tier stone bunk: head at local +Y, slab ends, two mattresses with bolsters and turned-back blankets, foot rungs."""
    m = [box(-w / 2 - 1.0, w / 2 + 1.0, l / 2 - 1.4, l / 2, z - 0.3, z + 19.0), box(-w / 2 - 1.0, w / 2 + 1.0, -l / 2, -l / 2 + 1.4, z - 0.3, z + 17.0)]
    m += [box(s * (w / 2 + 0.4) - 0.6, s * (w / 2 + 0.4) + 0.6, -l / 2, l / 2, z + a, z + a + b) for s in (-1, 1) for a, b in ((-0.3, 4.4), (11.0, 3.2))]
    for s in (-1, 1):
        m.append(hull([(s * a, y_, zz) for y_ in (-l / 2 + 1.0, l / 2 - 1.0) for a, zz in ((w / 2 + 1.0, z + 11.1), (w / 2 - 2.2, z + 11.1), (w / 2 - 0.2, z + 8.8), (w / 2 + 1.0, z + 8.8))]) ^ U([box(-w, w, -l / 2, -l / 2 + 3.4, 0, 99), box(-w, w, l / 2 - 3.4, l / 2, 0, 99)]))
    for q in (0.0, 10.4):
        b = z + q
        m += [box(-w / 2, w / 2, -l / 2 + 0.5, l / 2 - 0.5, b + (0.6 if q else -0.3), b + 2.6), frustum((-w / 2 + 0.3, w / 2 - 0.3, -l / 2 + 1.0, l / 2 - 1.0), b + 2.5, (-w / 2 + 0.9, w / 2 - 0.9, -l / 2 + 1.6, l / 2 - 1.0), b + 3.7),
              cyl_x(l / 2 - 2.9, b + 3.9, 1.2, -w / 2 + 1.2, w / 2 - 1.2, 20), frustum((-w / 2 + 0.1, w / 2 - 0.1, -l / 2 + 0.8, l * 0.14), b + 2.5, (-w / 2 + 0.7, w / 2 - 0.7, -l / 2 + 1.4, l * 0.14), b + 4.4), cyl_x(l * 0.14, b + 3.9, 0.8, -w / 2 + 0.3, w / 2 - 0.3, 14)]
    m += [box(-2.6, 2.6, -l / 2 - 1.0, -l / 2 + 0.3, z + a, z + a + 1.3) for a in (3.0, 6.6, 10.2, 13.8)]
    m += [ball(s * (w / 2 - 0.6), -l / 2, z + 15.2, 0.75, (1, 0.8, 1), 12) for s in (-1, 1)]
    return turn(U(m), x, y, ang)


def _arms_rack(x, y, z, ang, L=17.0):
    """Wall rack with axes, hammers, spears and two round shields; back at local y = 0, front to local -Y."""
    m = [box(-L / 2, L / 2, -4.4, 0.5, z - 0.3, z + 1.8), box(-L / 2, L / 2, -2.6, 0.5, z + 13.0, z + 14.4), hull([(u, a, zz) for u in (-L / 2, L / 2) for a, zz in ((-2.6, z + 13.05), (0.4, z + 13.05), (0.4, z + 10.2))])]
    m += [box(s * (L / 2 - 0.6) - 0.8, s * (L / 2 - 0.6) + 0.8, -2.8, 0.5, z - 0.3, z + 19.0) for s in (-1, 1)]
    r = fdm_pick(0.6, 0.7)
    y0 = -2.5
    for k, u in enumerate(np.linspace(-L / 2 + 3.0, L / 2 - 3.0, 5)):
        m.append(rod((u, y0 - 0.9, z + 1.5), (u, y0 - 0.1, z + 19.0), r, 12))
        if k % 2 == 0:                                       # axe: broad blade growing at 45 degrees from the haft
            m.append(hull([(u + a, y0 - 0.3 + b, z + c) for b in (-0.55, 0.55) for a, c in ((-0.4, 14.2), (0.4, 14.2), (2.3, 16.2), (2.3, 18.6), (-0.4, 18.2))]))
            m.append(hull([(u + a, y0 - 0.3 + b, z + c) for b in (-0.55, 0.55) for a, c in ((0.4, 14.2), (-0.4, 14.2), (-2.0, 16.2), (-2.0, 18.4), (0.4, 18.2))]) if k == 2 else box(u - 1.4, u, y0 - 0.9, y0 + 0.3, z + 15.6, z + 17.2))
        else:
            m += [frustum((u - 0.7, u + 0.7, y0 - 1.0, y0 + 0.4), z + 14.6, (u - 1.9, u + 1.9, y0 - 1.5, y0 + 0.9), z + 15.8), box(u - 1.9, u + 1.9, y0 - 1.5, y0 + 0.9, z + 15.79, z + 18.2)]
    for u in (-3.0, 3.0):
        s = lathe([(0, 0), (3.1, 0), (3.1, 0.6), (2.3, 1.3), (0, 1.6)], 0, 0, 0, 28) + ball(0, 0, 1.6, 0.9, seg=14)
        m.append(s.rotate((72, 0, 0)).translate((u, y0 - 1.6, z + 4.7)))
    return turn(U(m), x, y, ang)


def map_table(x, y, z, rng, w=11.0, d=7.6):
    """Slab table with a relief map of caverns, markers and a rolled chart."""
    m = [box(-w / 2, w / 2, -d / 2, d / 2, z + 7.2, z + 8.8)] + [frustum((s * w * 0.3 - 1.4, s * w * 0.3 + 1.4, -d / 2 + 0.8, d / 2 - 0.8), z - 0.3, (s * w * 0.3 - 1.0, s * w * 0.3 + 1.0, -d / 2 + 0.6, d / 2 - 0.6), z + 7.3) for s in (-1, 1)]
    zt = z + 8.75
    m += [box(-w / 2 + 0.8, w / 2 - 2.8, -d / 2 + 0.8, d / 2 - 0.8, zt, zt + 0.6)]
    m += [lathe([(0, 0), (a, 0), (a * 0.4, a * 1.1), (0, a * 1.2)], u, v, zt + 0.55, 10) for u, v, a in ((-3.2, 1.2, 1.3), (-1.4, -1.2, 1.0), (0.6, 1.4, 0.9))]
    m += [cyl(u, v, zt + 0.5, 0.6, 1.8, 10) + ball(u, v, zt + 2.5, 0.75, seg=10) for u, v in ((-3.4, -1.6), (1.4, -1.4))]
    m += [cyl_y(w / 2 - 1.5, zt + 0.8, 0.95, -d / 2 + 0.8, d / 2 - 0.8, 16)]
    return U(m).translate((x, y, 0))


def deep_barracks(seed=110):
    """Deep-Dwarf Barracks (#110), 3x2. Pieces: base, roof."""
    rng = np.random.default_rng(seed)
    ZW = 38.0
    r = (-36.4, 36.4, -15.6, 23.8)
    ops = [("add", spire(x, y, [(0, a), (h * 0.35, a * 0.6), (h, 0.6)], seed + k, 6, 0.5), 1.0) for k, (x, y, a, h) in enumerate([(-34.6, -22.4, 2.8, 15), (-29.6, -23.4, 1.8, 8), (34.8, -22.6, 2.5, 12)])]
    plate = cave_plate(3, 2, seed, flat=[(-38, 38, -16, 26), (0, -20, 8)], ops=ops, puddles=[(22.0, -21.0, 5.6, 2.6)])
    dx = -4.0
    faces = {"front": [("door", dx)] + [("slit", u, 15) for u in (-29, -20.5, 13, 21, 29)], "back": [("slit", u, 21, 9.0) for u in (-28.5, -14.5, 0, 14.5, 28.5)], "left": [("slit", 9.5, 15), ("slit", -11, 15)], "right": [("slit", u, 15) for u in (-10, 0, 10)]}
    walls, cuts, inn = fort(r, PH - 0.3, ZW, 2.0, 3.2, rng, faces)
    base = D(U([plate, walls]), seat_hole(inn, PH, ZW) + cuts)
    g = fdm_pick(0.35, 0.5)
    fl = [box(inn[0], inn[1], y - g / 2, y + g / 2, PH - 0.3, PH + 0.5) for y in np.arange(inn[2] + 5, inn[3], 6.2)] + [box(x - g / 2, x + g / 2, inn[2], inn[3], PH - 0.3, PH + 0.5) for x in np.arange(inn[0] + 6, inn[1], 8.4)]
    base = D(base, [U(fl)])
    fur = []
    yb = inn[3]
    for x in (inn[0] + 6.4, inn[0] + 21.0, inn[0] + 35.6):                                       # three two-tier bunks: six berths
        fur.append(bunk(x, yb - 8.3, PH))
        fur.append(chest(x, yb - 20.4, PH, 0, 5.8, 3.4, 2.8))
    # officer's corner behind a low slab screen
    px = 14.6
    fur += [frustum((px - 1.2, px + 1.2, 4.0, yb + 0.5), PH - 0.3, (px - 0.9, px + 0.9, 4.4, yb + 0.5), PH + 17.0), frustum((px - 1.6, px + 1.6, 2.6, 5.4), PH - 0.3, (px - 1.2, px + 1.2, 3.0, 5.0), PH + 20.0), box(px - 1.4, px + 1.4, 4.0, yb + 0.5, PH + 16.9, PH + 18.6)]
    fur += [ball(px + s * 1.05, y, PH + 14.0, 0.7, seg=12) for s in (-1, 1) for y in (8, 12, 16)]
    fur += [map_table(23.4, 10.6, PH, rng), box(21.4, 25.6, 16.4, 17.8, PH - 0.3, PH + 13.0), box(21.4, 25.6, 14.0, 17.6, PH - 0.3, PH + 4.6), hull([(23.5 + a, y, z) for y in (16.4, 17.8) for a, z in ((-2.1, PH + 12.9), (2.1, PH + 12.9), (0, PH + 15.2))]),
            chest(29.0, 1.0, PH, -90, 6.0, 4.0, 3.4), urn(17.6, 16.6, PH, 1.5, 4.4), stool(17.8, 6.0, PH, 4.6, 1.8)]
    # weapon rack on the front wall, mess table, stove
    fur += [_arms_rack(20.2, inn[2], PH, 180, 17.0)]
    fur += [box(-26.0, -14.6, -5.4, -1.0, PH + 7.0, PH + 8.5)] + [frustum((x - 1.5, x + 1.5, -5.0, -1.4), PH - 0.3, (x - 1.1, x + 1.1, -5.0, -1.4), PH + 7.1) for x in (-23.6, -17.0)]
    fur += [box(-25.4, -15.2, y - 1.3, y + 1.3, PH + 3.4, PH + 4.8) + U([box(x - 0.9, x + 0.9, y - 1.1, y + 1.1, PH - 0.3, PH + 3.5) for x in (-23.8, -16.8)]) for y in (-8.0,)]
    fur += [lathe([(0, -0.1), (0.85, -0.1), (0.95, 1.9), (0, 1.9)], x, y, PH + 8.5, 14) for x, y in ((-24.4, -2.4), (-19.0, -4.0), (-16.4, -2.2))] + [ball(-21.6, -2.8, PH + 9.0, 1.2, (1.3, 0.9, 0.7), 14)]
    fur += [cask(-28.6, -7.6, PH, 2.3, 6.4)]
    fur = U(fur) ^ box(inn[0] - 0.6, inn[1] + 0.6, inn[2] - 0.6, inn[3] + 0.6, PH - 0.4, ZW - 2.6)
    # outside: rungs up the west wall to the roof, lamp, growths
    s = 2.0 / (ZW - PH + 0.3)
    rg = [box(-2.9, 2.9, -2.4, 1.5, z, z + 1.4) for z in np.arange(PH + 5.5, ZW - 5, 4.4)]
    rg += [hull([(u + a, y, zz) for a in (-0.8, 0.8) for y, zz in ((-2.4, z + 0.01), (1.2, z + 0.01), (1.2, z - 3.0))]) for z in np.arange(PH + 5.5, ZW - 5, 4.4) for u in (-2.1, 2.1)]
    rungs = on_side(lean_in(U(rg), PH, s), "left", r)
    yard = [glow_lamp(-15.6, -20.4, PH, 11), fungi(28.6, -20.4, PH + 0.1, rng, 4, 0.7), crystals(12.6, -21.6, PH, 5, 7, rng, 1.2), box(dx - 7.4, dx + 7.4, -19.6, r[2] + 1, PH - 0.4, PH + 1.0)]
    lim = box(-37.9, 37.9, -25.2, 25.2, 0, 200)
    base = U([base, fur, rungs] + yard) ^ lim

    # ---- roof: waffle-vaulted slab (the ribs stand on the print bed), flagged walk, crenellated parapet, hatch, signal brazier
    top = inset(r, 2.0)
    e = inset(top, -1.2)
    zf = ZW + 4.6                                                                                # walking surface
    rf = [frustum(top, ZW, e, ZW + 1.2), box(*e, ZW + 1.19, zf), seat_plate(inn, ZW)]
    b = inset(inn, 1.6)
    nx, ny = 6, 3
    rw = fdm_pick(1.6, 1.8)
    px_, py_ = (b[1] - b[0] + rw) / nx, (b[3] - b[2] + rw) / ny
    cof = []
    for i in range(nx):
        for j in range(ny):
            q = (b[0] + i * px_, b[0] + (i + 1) * px_ - rw, b[2] + j * py_, b[2] + (j + 1) * py_ - rw)
            dq = min(min(q[1] - q[0], q[3] - q[2]) / 2 - 0.6, zf - 1.8 - (ZW - 2.2))
            cof += [frustum(inset(q, -0.02), ZW - 2.4, inset(q, dq), ZW - 2.2 + dq)]
    g = fdm_pick(0.4, 0.6)
    fl = [box(-40, 40, y - g / 2, y + g / 2, zf - 0.4, zf + 1) for y in np.linspace(e[2], e[3], 6)[1:-1]]
    rows = np.linspace(e[2], e[3], 6)
    for k in range(5):
        fl += [box(x - g / 2, x + g / 2, rows[k], rows[k + 1], zf - 0.4, zf + 1) for x in np.arange(e[0] + (4 if k % 2 else 9), e[1] - 3, 10.0)]
    slab = D(U(rf), cof + [U(fl) ^ box(*inset(e, 2.4), 0, 99)])
    par = [D(box(*e, zf - 0.5, zf + 4.6), [box(*inset(e, 2.6), zf - 2, zf + 9)])]
    for side in ("front", "right", "back", "left"):
        L = side_len(side, e)
        n = int(round(L / 9.2))
        pt = L / n
        for k in range(n):
            u = -L / 2 + (k + 0.5) * pt
            w = pt * 0.32
            par.append(on_side(U([box(u - w, u + w, 0, 2.6, zf + 4.5, zf + 7.8), hull([(u + a, y, z) for a, y, z in ((-w, 0, zf + 7.79), (w, 0, zf + 7.79), (-w, 2.6, zf + 7.79), (w, 2.6, zf + 7.79), (-w + 1, 1.0, zf + 9.0), (w - 1, 1.0, zf + 9.0), (-w + 1, 1.6, zf + 9.0), (w - 1, 1.6, zf + 9.0))]), rivet(u, zf + 6.2, 0)]), side, e))
        par.append(on_side(straps(L, zf + 0.4, 2.2, 0, 0, 0.6), side, e))
    hx, hy = -27.0, 5.0
    ht = [frustum((hx - 4.6, hx + 4.6, hy - 4.6, hy + 4.6), zf - 0.5, (hx - 4.2, hx + 4.2, hy - 4.2, hy + 4.2), zf + 1.2), box(hx - 3.5, hx + 3.5, hy - 3.5, hy + 3.5, zf, zf + 1.9), box(hx - 3.9, hx + 3.9, hy - 2.2, hy - 0.9, zf, zf + 2.6), box(hx - 3.9, hx + 3.9, hy + 0.9, hy + 2.2, zf, zf + 2.6)]
    ht += [ball(hx + a, hy + c, zf + 2.6, 0.7, seg=10) for a in (-2.8, 2.8) for c in (-1.55, 1.55)] + [box(hx - 0.8, hx + 0.8, hy - 3.4, hy - 2.1, zf + 1.8, zf + 2.9)]
    bx, by = 24.0, 6.0
    bz = [lathe([(0, -0.5), (4.0, -0.5), (4.0, 1.0), (2.6, 2.4), (2.4, 4.4), (3.9, 6.4), (3.8, 8.0), (0, 8.0)], bx, by, zf, 8), crystals(bx, by, zf + 7.9, 6, 9.0, rng, 1.5, 2.2)]
    bz += [turn(hull([(a, y, z) for a in (-0.9, 0.9) for y, z in ((-3.9, zf + 5.4), (-2.4, zf + 5.4), (-4.9, zf + 8.0), (-3.0, zf + 8.0), (-4.7, zf + 10.6), (-3.3, zf + 10.6))]), bx, by, q) for q in (0, 90, 180, 270)]
    roof = U([slab] + par + ht + bz)
    return {"base": base, "roof": roof ^ lim}


deep_barracks.open_view = (("roof",),)

UD_DEEPWORKS = {
    "ud_lava_forge": ("Magma Forge", (3, 2), lava_forge),
    "ud_ore_works": ("Ore Lift and Crusher", (2, 2), ore_works),
    "ud_deep_barracks": ("Deep-Dwarf Barracks", (3, 2), deep_barracks),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/ud_deepworks.py",
#  "items": [
#   {"id": "village:ud_deep_barracks", "name": "Deep-Dwarf Barracks", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/ud_deep_barracks.jpg", "function": "deep_barracks",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}},
#   {"id": "village:ud_lava_forge", "name": "Magma Forge", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/ud_lava_forge.jpg", "function": "lava_forge",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}},
#   {"id": "village:ud_ore_works", "name": "Ore Lift and Crusher", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/ud_ore_works.jpg", "function": "ore_works",
#    "tags": {
#     "environment": ["underdark", "urban"],
#     "set": ["underdark"]}}
#  ]}
# ///
