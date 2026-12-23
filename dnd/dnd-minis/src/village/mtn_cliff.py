"""Mountain Stone Town (#167): Rock-Cut Dwelling (`mtn_cliff_dwelling`, #169).

A two-storey dwelling carved into a cliff face, 2x1 squares. The rock mass is one SDF (stratified,
cracked crag) that is cut at the two storey lines into three stacked prints:

    lower  - ground-floor room behind a dressed, recessed facade: carved door frame, window,
             carved chevron lintel band (the string course), corbels for the balcony
    upper  - upper room with its floor slab and a locating lip; balcony ledge with a stone rail
             in front of the upper door; carved cornice band at the top of the facade
    crown  - the craggy cliff top, with a lip that drops into the upper room

Lifting the crown shows the upper room; lifting the upper storey shows the ground-floor room.
Frame: front = -Y (the facade), x along the facade, z up.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from detailkit.sdf import Box, Displace, Ellipsoid, Noise3, field_from_ops, rot_matrix
from village.mountain import rune_band
from village.vkit import CLEAR, FLOOR, G, D, U, box, rod, cyl, cyl_x, cyl_y, door_leaf, opening_cut, opening_dress

YF = -8.0          # dressed facade plane
XF = 17.0          # half-width of the facade recess
TF = 3.5           # facade (front wall) thickness
Z1, Z2 = 38.0, 76.0  # storey splits: lower | upper | crown
RX, RY0, RY1 = 18.0, YF + TF, 8.0     # lower room: |x| < RX, RY0 < y < RY1
UX = 17.0                              # upper room half-width


def F(m):
    """Facade-local (x, y into the rock from the facade plane, z) -> world."""
    return m.translate((0, YF, 0))


def _crag(seed):
    """Stratified rock displacement, biased outward so the rock only bulges past the core (which
    keeps the room walls thick): long horizontal beds, broad bulges, ridged cracks, fine grain."""
    n1, n2, n3, n4 = Noise3(3.2, seed), Noise3(4.5, seed + 1), Noise3(0.9, seed + 2), Noise3(9.0, seed + 3)

    def f(X, Y, Z):
        beds = -0.95 * (n1(X * 0.3, Y * 0.3, Z * 1.2) + 1.0) / 2
        bulge = -0.95 * (n4(X, Y, Z * 0.7) + 1.0) / 2
        cracks = 0.5 * np.abs(n2(X, Y * 0.6, Z * 0.5))
        grain = 0.14 * n3(X, Y, Z)
        return beds + bulge + cracks + grain
    return f


def rock_mass(seed, top=84.0):
    """The cliff block as one SDF mesh: a core whose front reaches past the facade plane (the
    facade is cut flat into it), cheek buttresses that frame the recess, craggy outcrops breaking
    the skyline and two boulders at the foot. Plain backing boxes keep the walls round the rooms
    and behind the facade solid wherever the noise dips."""
    crag = _crag(seed)
    rng = np.random.default_rng(seed)
    A = 2.1
    ops = [("add", Displace(Box((0, -0.1, top / 2), (21.6, 10.1, top / 2), r=2.0), crag, A), 0.0),
           ("add", Box((0, -6.5, (Z2 + 4) / 2), (XF + 1.0, 3.5, (Z2 + 4) / 2)), 0.0),
           ("add", Box((0, 0.0, (Z2 + 4) / 2), (RX + 1.4, 9.6, (Z2 + 4) / 2), r=1.0), 0.0)]
    for s in (-1, 1):  # cheeks framing the recess, set slightly forward of the core
        ops.append(("add", Displace(Box((s * 20.4, -0.3, 40.0), (2.2, 9.9, 40.0), r=1.5), crag, A), 1.2))
    for k in range(4):  # skyline crags
        x = -16.0 + k * 10.6 + rng.uniform(-2.5, 2.5)
        rz = rng.uniform(5.0, 8.5)
        ops.append(("add", Displace(Ellipsoid((x, rng.uniform(1.0, 4.0), top - 1.0), (rng.uniform(5.5, 8.0), 7.0, rz),
                                              rot_matrix(rng.uniform(-12, 12), rng.uniform(-15, 15), 0)), crag, A), 2.0))
    for s, sc in ((-1, 1.0), (1, 0.8)):  # boulders at the foot of the cheeks
        ops.append(("add", Displace(Ellipsoid((s * 20.5, -8.8, 1.5), (3.0 * sc, 2.4 * sc, 3.2 * sc),
                                              rot_matrix(0, 0, rng.uniform(-30, 30))), crag, A), 1.0))
    m = field_from_ops(ops, config.vox(0.3), pad=0.8).to_manifold()
    # flat underside, and keep inside the 2x1 footprint
    return m ^ box(-G + 0.6, G - 0.6, -G / 2 + 0.4, G / 2 - 0.4, 0.0, 200.0)


def facade_cut():
    """Recess cut into the rock: flat facade plane at YF, sloping back at 45 degrees above the
    cornice so the overhanging crag prints without supports."""
    return Manifold.batch_hull([box(-XF, XF, -30, YF, -1, Z2), box(-XF - 0.01, XF + 0.01, -30, YF - 6.0, -1, Z2 + 6.0)])


def lip_ring(x0, x1, y0, y1, z_top, depth=3.0, width=1.6):
    """Locating lip hanging below z_top that drops into the opening x0..x1, y0..y1."""
    a, b, c, e = x0 + CLEAR, x1 - CLEAR, y0 + CLEAR, y1 - CLEAR
    return box(a, b, c, e, z_top - depth, z_top) - box(a + width, b - width, c + width, e - width, z_top - depth - 1, z_top + 1)


def flags(x0, x1, y0, y1, z, rng, size=4.6):
    g = []
    for y in np.arange(y0 + size, y1 - 1.0, size):
        g.append(box(x0, x1, y - 0.2, y + 0.2, z - 0.3, z + 0.1))
    ys = list(np.arange(y0, y1 - 1.0, size)) + [y1]
    for ya, yb in zip(ys[:-1], ys[1:]):
        g += [box(x - 0.2, x + 0.2, ya, yb, z - 0.3, z + 0.1) for x in np.arange(x0 + rng.uniform(1, size), x1 - 1.0, size)]
    return U(g)


def tool_marks(x0, x1, z0, z1, rng, skip=()):
    """Shallow diagonal pick marks on the dressed facade (cutters, facade-local)."""
    if config.FDM:
        return Manifold()
    cuts = []
    for z in np.arange(z0 + 1.5, z1 - 1.0, 2.6):
        for x in np.arange(x0 + 1.0 + rng.uniform(0, 1.5), x1 - 1.0, 2.2):
            if any(a - 0.8 < x < b + 0.8 and c - 0.8 < z < e + 0.8 for a, b, c, e in skip):
                continue
            g = box(-0.55, 0.55, -1, 0.12, -0.12, 0.12).rotate((0, rng.uniform(30, 50), 0))
            cuts.append(g.translate((x + rng.uniform(-0.3, 0.3), 0, z + rng.uniform(-0.4, 0.4))))
    return U(cuts)


# ------------------------------------------------------------------ facade features (facade-local)
def carved_frame(u, z0, w, h, step=1.6, proud=0.7):
    """Two-step carved surround of a rectangular opening: a raised architrave and a fillet."""
    outer = box(u - w / 2 - 2 * step, u + w / 2 + 2 * step, -proud, 0.2, z0, z0 + h + 2 * step)
    inner = box(u - w / 2 - step, u + w / 2 + step, -proud - 0.5, 0.2, z0, z0 + h + step)
    return D(U([outer, inner]), [box(u - w / 2, u + w / 2, -3, 3, z0 - 1, z0 + h)])


def balcony(x0, x1, z0, rng):
    """Ledge slab (z0 .. z0+2) from the facade to y=-12.2 world, with a stone rail: corner posts,
    turned balusters, a moulded top rail, and side rails returning to the facade."""
    yo = -G / 2 + 0.6 - YF          # facade-local front edge
    slab = box(x0, x1, yo, 0.2, z0, z0 + FLOOR)
    zr = z0 + FLOOR + 11.0          # rail top
    pw = fdm_min(1.8, 2.0)
    ps = [box(x - pw / 2, x + pw / 2, yo + 0.1, yo + 0.1 + pw, z0 + FLOOR - 0.1, zr) for x in (x0 + pw / 2 + 0.1, x1 - pw / 2 - 0.1)]
    ps += [box(x - pw / 2, x + pw / 2, -pw + 0.2, 0.2, z0 + FLOOR - 0.1, zr) for x in (x0 + pw / 2 + 0.1, x1 - pw / 2 - 0.1)]
    caps = [Manifold.batch_hull([box(p.bounding_box()[0], p.bounding_box()[3], p.bounding_box()[1], p.bounding_box()[4], zr, zr + 0.01),
                                 box(p.bounding_box()[0] + 0.5, p.bounding_box()[3] - 0.5, p.bounding_box()[1] + 0.5,
                                     p.bounding_box()[4] - 0.5, zr + 1.0, zr + 1.01)]) for p in ps[:2]]
    rh = fdm_min(1.4, 1.6)
    yr = yo + 0.1 + pw / 2
    top = [box(x0 + 0.1, x1 - 0.1, yr - rh / 2 - 0.2, yr + rh / 2 + 0.2, zr - rh, zr),
           box(x0 + 0.1, x1 - 0.1, yr - rh / 2, yr + rh / 2, z0 + FLOOR - 0.1, z0 + FLOOR + 1.2)]  # top rail, plinth
    for x in (x0 + pw / 2 + 0.1, x1 - pw / 2 - 0.1):  # side rails back to the facade
        top.append(box(x - rh / 2 - 0.2, x + rh / 2 + 0.2, yo + 0.1, 0.2, zr - rh, zr))
        top.append(box(x - rh / 2, x + rh / 2, yo + 0.1, 0.2, z0 + FLOOR - 0.1, z0 + FLOOR + 1.2))
    bal = []
    rb = fdm_pick(0.65, 0.85)
    zb0, zb1 = z0 + FLOOR + 1.1, zr - rh + 0.1
    for x in np.arange(x0 + pw + 1.9, x1 - pw - 1.0, 3.0):
        b = cyl(x, yr, zb0, rb, zb1 - zb0, config.seg(20))
        bulb = Manifold.batch_hull([cyl(x, yr, zb0 + 1.2, rb, 0.01, config.seg(20)),
                                    cyl(x, yr, zb0 + 3.4, rb + 0.4, 0.01, config.seg(20)),
                                    cyl(x, yr, zb0 + 5.6, rb, 0.01, config.seg(20))])
        bal += [b, bulb]
    return U([slab] + ps + caps + top + bal)


def corbel(x, z_top, depth, w=2.4, h=5.0):
    """Corbel under the balcony slab: 45-degree-or-steeper underside (facade-local)."""
    return Manifold.batch_hull([box(x - w / 2, x + w / 2, -0.8, 0.2, z_top - h, z_top - h + 0.01),
                                box(x - w / 2, x + w / 2, -depth, 0.2, z_top - 0.01, z_top)])


# ------------------------------------------------------------------ interior
def barrel(x, y, z, r=2.4, h=7.6):
    b = cyl(x, y, z, r, h, config.seg(40)) + cyl(x, y, z + h * 0.35, r + 0.25, h * 0.3, config.seg(40))
    hoops = [cyl(x, y, zz, r + 0.15, fdm_min(0.6, 1.0), config.seg(40)) for zz in (z + 0.7, z + h - 1.5)]
    return U([b] + hoops)


def lower_interior(rng):
    z = FLOOR
    out = []
    # rock-cut bench along the west wall, with a rolled fleece on it
    out.append(box(-RX - 0.1, -RX + 4.5, RY0 + 1.0, RY1 + 0.1, z - 0.3, z + 6.5))
    out.append(cyl_y(-RX + 2.3, z + 7.6, 1.3, RY0 + 2.5, RY1 - 2.0, config.seg(32)))
    # rock-cut shelf ledge on the back wall, corbelled at 45 degrees, with crocks
    sx0, sx1, sz = -10.0, 6.0, z + 20.0
    out.append(Manifold.batch_hull([box(sx0, sx1, RY1 - 0.1, RY1 + 0.1, sz - 2.6, sz - 2.59),
                                    box(sx0, sx1, RY1 - 2.6, RY1 + 0.1, sz - 0.01, sz)]))
    for k, x in enumerate(np.arange(sx0 + 1.8, sx1 - 1.0, 3.4)):
        r = 1.1 + 0.2 * (k % 2)
        jar = cyl(x, RY1 - 1.3, sz - 0.05, r, 2.6 + 0.8 * (k % 3), config.seg(24), r2=r * 0.7)
        out.append(jar)
    # hearth pit with a stone kerb, logs and a pot on a tripod (east half)
    hx, hy = 9.0, 2.0
    kerb = cyl(hx, hy, z - 0.3, 4.2, 1.9, config.seg(40)) - cyl(hx, hy, z - 1, 3.0, 4, config.seg(40))
    stones = D(kerb, [box(hx - 0.17, hx + 0.17, hy - 5, hy + 5, z + 0.6, z + 2)] +
               [box(hx - 5, hx + 5, hy - 0.17, hy + 0.17, z + 0.6, z + 2)]) if not config.FDM else kerb
    logs = [cyl_x(hy - 1.2 + 1.2 * k, z + 0.9 + 0.4 * (k == 1), 0.7, hx - 2.3, hx + 2.3, 20) for k in range(3)]
    rl = config.r_haft(0.45)
    legs = []
    for a in (90, 210, 330):
        px, py = hx + 3.4 * math.cos(math.radians(a)), hy + 3.4 * math.sin(math.radians(a))
        legs.append(rod((px, py, z - 0.2), (hx, hy, z + 12.5), rl, 12))
    pot = cyl(hx, hy, z + 5.0, 1.9, 3.2, config.seg(32), r2=2.2)
    pot = D(pot, [cyl(hx, hy, z + 6.4, fdm_pick(1.4, 1.2), 3, config.seg(32))])
    chain = box(hx - 0.35, hx + 0.35, hy - 0.35, hy + 0.35, z + 8.0, z + 12.6)
    out += [stones, pot, chain] + logs + legs
    # table and a stool by the bench
    tz, tt = z + 9.0, fdm_min(1.2, 1.4)
    tx0, tx1, ty0, ty1 = -12.0, -3.0, RY0 + 2.0, RY0 + 8.5
    out.append(box(tx0, tx1, ty0, ty1, tz - tt, tz))
    out += [box(x - 0.7, x + 0.7, y - 0.7, y + 0.7, z - 0.3, tz - tt + 0.05) for x in (tx0 + 1.1, tx1 - 1.1) for y in (ty0 + 1.0, ty1 - 1.0)]
    out.append(cyl(-7.5, ty0 + 3.0, tz - 0.05, 1.2, 0.9, 24, r2=1.4))
    out.append(cyl(3.5, RY0 + 7.0, z - 0.3, 1.8, 5.8, config.seg(32)))  # stool
    out.append(barrel(RX - 3.0, RY1 - 3.0, z - 0.3))
    return U(out)


def upper_interior(z):
    out = []
    # rock-cut bed platform against the back wall, west end, with straw mattress and blanket roll
    bx0, bx1, by0, by1 = -UX - 0.1, -UX + 14.0, RY1 - 8.0, RY1 + 0.1
    side = fdm_min(1.0, 1.2)
    plat = D(box(bx0, bx1, by0, by1, z - 0.3, z + 5.0), [box(bx0 + side + 0.1, bx1 - side, by0 + side, by1 - side, z + 2.6, z + 6)])
    matt = Manifold.batch_hull([box(bx0 + side + 0.1, bx1 - side, by0 + side, by1 - side, z + 2.5, z + 2.6),
                                box(bx0 + side + 0.7, bx1 - side - 0.6, by0 + side + 0.6, by1 - side - 0.6, z + 4.3, z + 4.4)])
    roll = cyl_y(bx1 - side - 2.2, z + 5.0, 1.4, by0 + side + 0.3, by1 - side - 0.3, config.seg(32))
    out += [plat, matt, roll]
    # chest at the foot of the bed
    cx0, cx1, cy0, cy1 = 8.0, 15.0, RY1 - 4.6, RY1 - 0.2
    chest = box(cx0, cx1, cy0, cy1, z - 0.3, z + 4.2) + cyl_x((cy0 + cy1) / 2, z + 4.2, (cy1 - cy0) / 2, cx0, cx1, config.seg(32)) \
        ^ box(cx0 - 1, cx1 + 1, cy0 - 1, cy1 + 1, z - 1, z + 4.2 + (cy1 - cy0) / 2 - 0.6)
    bands = [box(x - 0.4, x + 0.4, cy0 - 0.25, cy1 + 0.25, z - 0.3, z + 6.0) ^ (cyl_x((cy0 + cy1) / 2, z + 4.2, (cy1 - cy0) / 2 + 0.25, cx0 - 1, cx1 + 1, config.seg(32)) + box(cx0 - 1, cx1 + 1, cy0 - 0.3, cy1 + 0.3, z - 0.3, z + 4.2)) for x in (cx0 + 1.2, cx1 - 1.2)]
    out += [chest] + bands
    return U(out)


# ------------------------------------------------------------------ builder
def cliff_dwelling(seed=169):
    """Rock-Cut Dwelling (#169), 2x1. See the module docstring."""
    rng = np.random.default_rng(seed)
    rock = rock_mass(seed) - facade_cut()
    top = rock.bounding_box()[5]

    # ---- openings (facade-local; wall thickness TF)
    door = {"kind": "door", "u": -6.0, "z0": FLOOR, "w": 11.0, "h": 30.5, "leaf": None}
    win = {"kind": "window", "u": 9.5, "z0": 14.0, "w": 7.0, "h": 9.0}
    udoor = {"kind": "door", "u": 4.0, "z0": Z1 + FLOOR, "w": 10.0, "h": 26.0, "leaf": None}
    uwin = {"kind": "window", "u": -10.5, "z0": Z1 + 12.0, "w": 6.0, "h": 8.5}
    loop_ = {"kind": "round", "u": 13.0, "z0": Z1 + 14.0, "w": 5.0, "h": 5.0}

    # ---- lower storey
    lower = rock ^ box(-50, 50, -50, 50, -1, Z1)
    room = box(-RX, RX, RY0, RY1, FLOOR, Z1 + 1)
    cuts = [room] + [F(opening_cut(o, TF)) for o in (door, win)]
    band_z0, band_z1 = Z1 - 5.0, Z1 - 0.4                    # carved lintel band (string course)
    band = box(-XF, XF, -1.0, 0.2, band_z0, band_z1)
    if config.FDM:  # FDM: a carved dentil course (the chevron's acute lands would be under 1 mm)
        band = D(U([band] + [box(x, x + 1.6, -1.8, -0.9, band_z0 + 0.9, band_z1 - 0.9) for x in np.arange(-XF + 1.2, XF - 2.6, 3.0)]),
                 [box(-XF - 1, XF + 1, -2, -0.6, z - 0.3, z + 0.3) for z in (band_z0 + 0.4, band_z1 - 0.4)])
    else:
        band = D(band, [rune_band(-XF + 0.6, XF - 0.6, band_z0, band_z1, -1.0, pitch=3.2)])
    pil = [box(s * XF - (2.2 if s > 0 else 0), s * XF + (2.2 if s < 0 else 0), -0.8, 0.2, 0, Z2) for s in (-1, 1)]
    plinth = box(-XF, XF, -1.2, 0.2, 0, FLOOR + 0.4)
    marks = tool_marks(-XF + 2.2, XF - 2.2, FLOOR + 0.6, band_z0 - 0.2, rng,
                       skip=[(door["u"] - 9, door["u"] + 9, 0, 40), (win["u"] - 6, win["u"] + 6, 11, 27)])
    feats = [band, plinth] + [p ^ box(-50, 50, -50, 50, -1, Z1) for p in pil] + [carved_frame(door["u"], door["z0"], door["w"], door["h"]),
                                    carved_frame(win["u"], win["z0"], win["w"], win["h"], step=1.3, proud=0.6),
                                    opening_dress(win, "stone", TF)]
    # door leaf standing open against the facade, threshold slab and a worn rock-cut step
    du, dw = door["u"], door["w"]
    # door leaf swung open into the room against the east jamb (world coordinates, added below)
    leaf = door_leaf(0.0, dw - 1.2, FLOOR - 0.2, FLOOR + 30.0).rotate((0, 0, 90)).translate((du + dw / 2 - 1.1, RY0, 0))
    step = box(du - dw / 2 - 2.0, du + dw / 2 + 2.0, -3.2, 0.2, 0, FLOOR)
    step = D(step, [box(du - dw / 2 - 3, du + dw / 2 + 3, -1.7, -1.35, FLOOR - 0.35, FLOOR + 1)])
    feats.append(step)
    # balcony corbels sit on the lintel band
    bx0, bx1 = -4.5, 12.5
    feats += [corbel(x, Z1, G / 2 - 0.8 + YF, h=4.2) for x in (bx0 + 2.0, bx1 - 2.0)]
    facade = D(F(U(feats)), [])
    lower = D(lower, cuts + [F(marks)])
    lower = U([lower, D(facade, [F(opening_cut(door, TF) ^ box(-50, 50, -0.1, 20, -50, 200)), room])])
    lower = lower - flags(-RX, RX, RY0, RY1, FLOOR, rng)
    lower = lower + leaf
    lower = U([lower, lower_interior(rng)])

    # ---- upper storey
    upper = rock ^ box(-50, 50, -50, 50, Z1, Z2)
    uroom = box(-UX, UX, RY0, RY1, Z1 + FLOOR, Z2 + 1)
    ucuts = [uroom] + [F(opening_cut(o, TF)) for o in (udoor, uwin, loop_)]
    cz0, cz1 = Z2 - 6.0, Z2 - 2.4                              # carved cornice band
    corn = box(-XF, XF, -1.0, 0.2, cz0, cz1)
    if config.FDM:  # the chevron's acute lands are under 1 mm at FDM sizes: a dentil course instead
        corn = U([corn] + [box(x, x + 1.6, -1.8, -0.9, cz0 + 0.8, cz1 - 0.8) for x in np.arange(-XF + 1.2, XF - 2.6, 3.0)])
    else:
        corn = D(corn, [rune_band(-XF + 0.6, XF - 0.6, cz0, cz1, -1.0, pitch=2.6)])
    cap = U([Manifold.batch_hull([box(-XF, XF, -1.0, 0.2, cz1 - 0.01, cz1), box(-XF, XF, -2.2, 0.2, cz1 + 1.2, cz1 + 1.21)]),
             box(-XF, XF, -2.2, 0.2, cz1 + 1.2, Z2)])
    umarks = tool_marks(-XF + 2.2, XF - 2.2, Z1 + FLOOR + 0.5, cz0 - 0.2, rng,
                        skip=[(udoor["u"] - 8, udoor["u"] + 8, Z1, Z2), (uwin["u"] - 5.5, uwin["u"] + 5.5, Z1 + 9, Z1 + 24),
                              (loop_["u"] - 4.5, loop_["u"] + 4.5, Z1 + 11, Z1 + 22), (bx0 - 1, bx1 + 1, Z1, Z1 + 16)])
    ufeats = [corn, cap, carved_frame(udoor["u"], udoor["z0"], udoor["w"], udoor["h"], step=1.4, proud=0.6),
              carved_frame(uwin["u"], uwin["z0"], uwin["w"], uwin["h"], step=1.3, proud=0.6),
              opening_dress(uwin, "stone", TF), opening_dress(loop_, "stone", TF)]
    ufeats += [p ^ box(-50, 50, -50, 50, Z1, Z2) for p in pil]
    # small chevron lintel stone over the upper door
    ul0 = udoor["z0"] + udoor["h"] + 2.6
    ul = box(udoor["u"] - 7.5, udoor["u"] + 7.5, -1.2, 0.2, ul0, ul0 + 3.0)
    ufeats.append(ul if config.FDM else D(ul, [rune_band(udoor["u"] - 7.2, udoor["u"] + 7.2, ul0, ul0 + 3.0, -1.2, pitch=2.4)]))
    ufeats.append(balcony(bx0, bx1, Z1, rng))
    upper = D(upper, ucuts + [F(umarks)])
    upper = U([upper, D(F(U(ufeats)), [F(opening_cut(udoor, TF) ^ box(-50, 50, -0.1, 20, -50, 200)), uroom])])
    # floor flags and the locating lip into the lower room
    upper = upper + box(-UX - 0.2, UX + 0.2, RY0, RY1, Z1, Z1 + FLOOR)
    upper = upper - flags(-UX, UX, RY0, RY1, Z1 + FLOOR, rng)
    upper = U([upper, lip_ring(-RX, RX, RY0, RY1, Z1), upper_interior(Z1 + FLOOR)])

    # ---- crown: the cliff top, with a lip into the upper room
    crown = rock ^ box(-50, 50, -50, 50, Z2, top + 1)
    crown = U([crown, box(-UX - 0.2, UX + 0.2, RY0, RY1, Z2, Z2 + 2.0), lip_ring(-UX, UX, RY0, RY1, Z2)])
    return {"lower": lower, "upper": upper, "crown": crown}


cliff_dwelling.open_view = (("crown",), ("crown", "upper"))

CLIFF = {
    "mtn_cliff_dwelling": ("Rock-Cut Dwelling", (2, 1), cliff_dwelling),
}
