"""Forest Treetop Village (#314): Hillside Burrow Home (#324, `forest_burrow_home`, 2x2).

A hobbit-style home dug into a grassy hill. Base: a moss plate carries the lower hill as a 2.4 mm shell
whose flat front facade holds a round plank door (recessed leaf with vertical plank grooves, two iron
straps and a round knob) in a raised stone frame with a keystone, flanked by fitted facade stones along
the foot and up both edges. Two round flank windows have raised rings and cross mullions. The hill is
dotted with grass tufts and little flower clusters. Inside stand a stone hearth with an arched firebox,
embers and a chamfered mantel shelf, a pedestal round table, two stools, a bed with a pillow and a hooped
barrel. In the front yard are a stepping-stone path, a cabbage patch with leaf rosettes, a hooped water
barrel, toadstools and moss. Hilltop: a separate solid grassy cap with a tufted dome and a stacked stone
chimney (stone courses, cap slab and flue); a locating plug drops into the hollow below with a
0.3 mm clearance, so lifting the cap off reveals the furnished interior.

Detail pass: picket fence, lantern post, woodpile with chopping block, a hearth pot, a braided rug and a crock
shelf. Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.vkit import CLEAR, G, T, D, U, box, cyl, cyl_x, cyl_y
from village.vkit_fit import make_room
from village.forest_moonwell import PH, _leaf, _toadstool, _rock, _moss_plate

HC = (0.0, 4.5, PH)
RX, RY, RZ = 24.0, 20.5, 48.0
YF = -8.0
ZS = PH + 34.0
DW, DH = 13.0, 16.0
ZD = PH + 15.0


def _ell(rx, ry, rz):
    return Manifold.sphere(1.0, config.seg(96)).scale((rx, ry, rz)).translate(HC)


def _surface(th, ph):
    return np.array([HC[0] + RX * math.cos(ph) * math.cos(th), HC[1] + RY * math.cos(ph) * math.sin(th),
                     HC[2] + RZ * math.sin(ph)])


def _samples(rng, n, zlo, zhi, win=True):
    """n surface points of the outer ellipsoid (theta, phi uniform) between zlo and zhi, on the open
    sides (y > YF + 1.5), clear of the flank windows."""
    th = rng.uniform(0, 2 * math.pi, 40000)
    ph = rng.uniform(-math.pi / 2, math.pi / 2, 40000)
    out = []
    for t, p in zip(th, ph):
        q = _surface(t, p)
        if not (q[1] > YF + 1.5 and abs(q[0]) < 24.8 and abs(q[1]) < 24.8 and zlo < q[2] < zhi):
            continue
        if win and abs(q[0]) > 14 and math.hypot(q[1] - 2.0, q[2] - (PH + 14.0)) < 5.8:
            continue
        out.append(q)
        if len(out) >= n:
            break
    return out


def _slice_prism(rx, ry, rz, z0, z1):
    """Vertical prism over the horizontal section of the ellipsoid (rx, ry, rz) at z = ZS."""
    k = math.sqrt(1 - ((ZS - PH) / rz) ** 2)
    return cyl(0, 0, z0, 1.0, z1 - z0, config.seg(96)).scale((rx * k, ry * k, 1.0)).translate((HC[0], HC[1], 0))


def _tufts(pts):
    """Flat grass tufts lying on the slope (short axis along the surface normal), 0.2 mm sunk in."""
    out = []
    hc = np.array(HC)
    for q in pts:
        d = hc - q
        c = q + d / np.linalg.norm(d) * 0.2
        nrm = np.array([q[0] - HC[0], q[1] - HC[1], q[2] - HC[2]]) / np.array([RX ** 2, RY ** 2, RZ ** 2])
        nrm /= np.linalg.norm(nrm)
        tilt = math.degrees(math.acos(max(-1.0, min(1.0, nrm[2]))))
        yaw = math.degrees(math.atan2(nrm[1], nrm[0]))
        tuft = Manifold.sphere(1.0, config.seg(12)).scale((1.3, 1.3, fdm_pick(0.55, 0.8))).rotate((0, tilt, yaw))
        out.append(tuft.translate(tuple(c)))
    return U(out)


def _flowers(rng, n):
    out = []
    r = fdm_pick(0.6, 0.8)
    for q in _samples(rng, n, PH + 2, ZS - 1.5):
        nrm = np.array([q[0] - HC[0], q[1] - HC[1], q[2] - HC[2]]) / np.array([RX ** 2, RY ** 2, RZ ** 2])
        nrm /= np.linalg.norm(nrm)
        t1 = np.cross(nrm, (0, 0, 1.0))
        t1 /= np.linalg.norm(t1)
        t2 = np.cross(nrm, t1)
        a0 = rng.uniform(0, 2 * math.pi)
        for k in range(3):
            a = a0 + k * 2 * math.pi / 3
            c = q + 0.9 / math.sqrt(3) * (math.cos(a) * t1 + math.sin(a) * t2) + nrm * (0.3 - r)
            out.append(Manifold.sphere(r, config.seg(12)).translate(tuple(c)))
    return U(out)


def _barrel(x, y):
    sg = config.seg(32)
    hp, hh = fdm_pick(0.3, 0.5), fdm_pick(0.6, 1.0)
    return U([cyl(x, y, PH - 0.1, 2.6, 6.0, sg)] + [cyl(x, y, PH + z, 2.6 + hp, hh, sg) for z in (1.0, 4.4)])


def _stool(x, y):
    sg = config.seg(24)
    return U([cyl(x, y, PH + 3.0, 0.8, 1.2, sg, r2=2.0), cyl(x, y, PH + 4.2, 2.0, fdm_pick(0.7, 1.0), sg),
              cyl(x, y, PH - 0.1, config.r_haft(0.8), 3.3, config.seg(12))])


def _lantern_post(x, y):
    """Crook-topped post beside the path with a lantern hanging from the crook: a tapered post, a curved
    arm (three straight segments), a short chain link and a round-capped lantern with recessed panes."""
    rp = config.r_haft(0.7)
    zt = PH + 15.0
    parts = [cyl(x, y, PH - 0.2, 0.95, zt - PH + 0.2, config.seg(16), r2=0.75)]
    pts = [(x, y, zt), (x - 0.6, y, zt + 1.4), (x - 2.0, y, zt + 2.0), (x - 3.4, y, zt + 1.5)]
    for a, b in zip(pts[:-1], pts[1:]):
        parts += [Manifold.sphere(rp, 12).translate(a), _rod(a, b, rp)]
    lx, ly = pts[-1][0], y
    lz = zt - 3.6
    parts.append(_rod(pts[-1], (lx, ly, lz + 2.6), config.r_haft(0.45)))
    body = cyl(lx, ly, lz, 1.0, 2.2, config.seg(20))
    if not config.FDM:
        body = D(body, [box(lx - 0.45, lx + 0.45, ly - 1.2, ly - 0.75, lz + 0.4, lz + 1.8),
                        box(lx - 1.2, lx - 0.75, ly - 0.45, ly + 0.45, lz + 0.4, lz + 1.8),
                        box(lx + 0.75, lx + 1.2, ly - 0.45, ly + 0.45, lz + 0.4, lz + 1.8)])
    parts += [body, cyl(lx, ly, lz + 2.1, 1.3, 0.9, config.seg(20), r2=0.4), cyl(lx, ly, lz - 0.5, 0.7, 0.55, config.seg(16), r2=1.0)]
    return U(parts)


def _rod(a, b, r):
    a, b = np.array(a, float), np.array(b, float)
    d = b - a
    L = float(np.linalg.norm(d))
    c = Manifold.cylinder(L, r, r, config.seg(12))
    tilt = math.degrees(math.acos(max(-1.0, min(1.0, d[2] / L))))
    az = math.degrees(math.atan2(d[1], d[0]))
    return c.rotate((0, tilt, 0)).rotate((0, 0, az)).translate(tuple(a))


def _woodpile(x0, y0):
    """Split-log pile against the facade right of the door: logs along X stacked 3-2-1 with end rings
    (resin) and a chopping block with a hatchet beside it."""
    r = 0.95
    L = 4.4
    parts = []
    for row, n in enumerate((3, 2, 1)):
        for k in range(n):
            y = y0 + r + (k + row * 0.5) * 2 * r * 0.95
            z = PH + r - 0.1 + row * 2 * r * 0.86
            log = cyl_x(y, z, r, x0, x0 + L, config.seg(14))
            if not config.FDM:
                log = D(log, [cyl_x(y, z, r * 0.55 + 0.15, xe - 0.3, xe + 0.3) - cyl_x(y, z, r * 0.55 - 0.15, xe - 1, xe + 1)
                              for xe in (x0, x0 + L)])
            parts.append(log)
    bx, by = x0 + 1.4, y0 - 2.6
    parts.append(cyl(bx, by, PH - 0.1, 1.5, 2.6, config.seg(20)))
    hz = PH + 2.5
    parts.append(_rod((bx - 0.3, by, hz), (bx + 0.6, by - 2.6, hz + 1.2), config.r_haft(0.45)))
    hb = config.fdm_pick(0.6, 1.0)
    parts.append(Manifold.batch_hull([box(bx - 1.0, bx + 0.4, by - hb / 2, by + hb / 2, hz - 0.5, hz + 0.3),
                                      box(bx - 1.6, bx - 1.4, by - hb / 2, by + hb / 2, hz - 1.1, hz + 0.6)]))
    return U(parts)


def _picket_fence(pts):
    """Low picket fence along a polyline: pointed pickets every 1.6 mm on two rails."""
    pw = config.fdm_pick(0.9, 1.1)
    tp = 0.1
    parts = []
    for (xa, ya), (xb, yb) in zip(pts[:-1], pts[1:]):
        L = math.hypot(xb - xa, yb - ya)
        n = int(L // 1.6) + 1
        for i in range(n):
            t = i / max(1, n - 1)
            x, y = xa + (xb - xa) * t, ya + (yb - ya) * t
            parts.append(box(x - pw / 2, x + pw / 2, y - pw / 2, y + pw / 2, PH - 0.2, PH + 4.2))
            if not config.FDM:                                                  # pointed tops (flat in FDM)
                parts.append(Manifold.batch_hull([box(x - pw / 2, x + pw / 2, y - pw / 2, y + pw / 2, PH + 4.19, PH + 4.2),
                                                  box(x - tp, x + tp, y - tp, y + tp, PH + 5.0, PH + 5.01)]))
        for z in (PH + 1.4, PH + 3.3):
            parts.append(_rod((xa, ya, z), (xb, yb, z), config.r_haft(0.5)))
    return U(parts)


def _crock_shelf():
    """Shelf on the right inner wall with three crocks and a bracket under it."""
    zt = PH + 11.0
    parts = [box(16.8, 21.9, -2.0, 6.0, zt - config.fdm_pick(1.0, 1.3), zt),
             Manifold.batch_hull([box(20.6, 21.9, 1.4, 2.6, zt - 1.0, zt - 0.99), box(21.0, 21.9, 1.4, 2.6, zt - 4.0, zt - 3.99)])]
    for y, r, h in ((-0.6, 1.0, 2.6), (2.2, 1.2, 2.0), (4.7, 0.9, 3.0)):
        parts.append(cyl(18.8, y, zt - 0.05, r, h, config.seg(20), r2=r * 0.75))
        parts.append(cyl(18.8, y, zt + h - 0.1, r * 0.55, config.fdm_pick(0.5, 0.9), config.seg(20)))      # lid knob
    return U(parts)


def _rug(rng):
    """Oval braided rug on the floor under the table (concentric grooves on resin)."""
    rug = cyl(0, 0, PH - 0.1, 1.0, 0.6, config.seg(48)).scale((7.0, 4.6, 1.0)).translate((3.0, 4.0, 0))
    if not config.FDM:
        cuts = [(cyl(0, 0, PH + 0.3, 1.0, 1, config.seg(48)).scale((k + 0.15, (k + 0.15) * 4.6 / 7.0, 1.0)) -
                 cyl(0, 0, PH + 0.2, 1.0, 1.2, config.seg(48)).scale((k - 0.15, (k - 0.15) * 4.6 / 7.0, 1.0))).translate((3.0, 4.0, 0))
                for k in (2.2, 3.8, 5.4)]
        rug = D(rug, cuts)
    return rug


@make_room(("base", "hilltop"))
def forest_burrow_home(seed=324):
    """Hillside Burrow Home (2x2). Pieces: base, hilltop."""
    rng = np.random.default_rng(seed)
    outer = _ell(RX, RY, RZ)
    inner = _ell(RX - T, RY - T, RZ - T)
    solid = outer ^ box(-30, 30, YF, 30, PH - 0.3, 100)
    hollow = inner ^ box(-30, 30, YF + T, 30, PH, 100)
    shell = solid - hollow
    grown = _ell(RX + 1.0, RY + 1.0, RZ + 1.0)

    # ---- door cut, leaf, frame, keystone
    def ell_y(rx, rz, y0, y1):
        return cyl_y(0, 0, 1.0, y0, y1, config.seg(64)).scale((rx, 1, rz)).translate((0, 0, ZD))
    door_cut = ell_y(DW, DH, YF - 5, YF + 5) ^ box(-30, 30, -30, 30, PH, 100)
    shell = shell - door_cut
    leaf = ell_y(DW - 0.2, DH - 0.2, YF + 1.0, YF + 2.6) ^ box(-30, 30, -30, 30, PH - 0.1, 100)
    gw, gd = fdm_pick(0.3, 0.8), fdm_pick(0.35, 0.5)
    grooves = [box(k * 2.6 - gw / 2, k * 2.6 + gw / 2, YF + 0.9, YF + 1.0 + gd, PH - 1, ZD + DH) for k in range(-5, 6)]
    leaf = D(leaf, grooves)
    leaf_ell = ell_y(DW - 0.2, DH - 0.2, YF, YF + 3.0)
    straps = [box(-DW, DW, YF + 0.5, YF + 1.3, ZD + dz - 0.5, ZD + dz + 0.5) ^ leaf_ell for dz in (-7.0, 7.0)]
    knob = Manifold.sphere(1.3, config.seg(20)).translate((0, YF + 0.5, ZD))
    frame = (ell_y(DW + 2.2, DH + 2.2, YF - 1.2, YF + 0.5) - ell_y(DW, DH, YF - 2, YF + 1)) \
        ^ box(-30, 30, -30, 30, PH - 0.3, 100)
    keystone = box(-1.6, 1.6, YF - 1.6, YF + 0.5, ZD + DH + 0.6, ZS - 0.3)

    # ---- facade stones
    stones = []
    xs = list(np.linspace(-19, -14.5, 5)) + list(np.linspace(14.5, 19, 4))
    for x in xs:
        stones.append(_rock(float(x), YF - 0.8, PH - 0.3, rng.uniform(2.2, 3.0), 1.4, rng.uniform(2.5, 4.0), rng,
                            yaw=float(rng.uniform(-10, 10))))
    ry_f = math.sqrt(1 - ((YF - HC[1]) / RY) ** 2)
    for h in (8.0, 16.0, 24.0):
        xe = RX * ry_f * math.sqrt(1 - (h / (RZ * ry_f)) ** 2) - 1.5
        for s in (-1, 1):
            stones.append(_rock(s * xe, YF - 0.5, PH + h, rng.uniform(2.2, 3.0), 1.4, rng.uniform(2.5, 4.0), rng,
                                yaw=float(rng.uniform(-10, 10))))

    # ---- round flank windows
    holes, rings, mulls = [], [], []
    wz = PH + 14.0
    mw = fdm_pick(0.9, 1.2)
    for s in (-1, 1):
        x0, x1 = (0, 30) if s > 0 else (-30, 0)
        hole = cyl_x(2.0, wz, 2.8, x0, x1)
        ring = (cyl_x(2.0, wz, 4.0, x0, x1) ^ grown) - hole - hollow
        bars = U([box(x0, x1, 2.0 - mw / 2, 2.0 + mw / 2, wz - 3.0, wz + 3.0),
                  box(x0, x1, 2.0 - 3.0, 2.0 + 3.0, wz - mw / 2, wz + mw / 2)]) ^ (grown - hollow)
        holes.append(hole)
        rings.append(ring)
        mulls.append(bars)
    shell = U([D(shell, holes)] + rings + mulls)

    # ---- grass
    base_tufts = _tufts(_samples(rng, 150, PH + 2, ZS - 1.5))
    top_tufts = _tufts(_samples(rng, 90, ZS + 1.0, 1e9))
    flowers = _flowers(rng, 12)

    # ---- interior
    sg = config.seg(32)
    hearth = box(-12, -4, 16.5, 23.0, PH - 0.1, PH + 9.0)
    firebox = U([box(-10.5, -5.5, 16.0, 19.0, PH, PH + 4.5), cyl_y(-8.0, PH + 4.5, 2.5, 16.0, 19.0, sg)])
    hearth = hearth - firebox
    embers = [Manifold.sphere(0.9, config.seg(12)).translate((x, 17.8, PH + 0.5)) for x in (-9.2, -8.0, -6.8)]
    mantel = box(-13, -3, 15.4, 17.0, PH + 9.0, PH + 10.0)
    chamfer = Manifold.batch_hull([box(-13, -3, 16.3, 16.7, PH + 7.9, PH + 9.0),
                                   box(-13, -3, 15.4, 15.6, PH + 8.9, PH + 9.1)])
    table = [cyl(4.0, 6.0, PH - 0.1, config.r_haft(1.0), 7.0, config.seg(16)),
             cyl(4.0, 6.0, PH + 6.0, 4.0, 1.0, sg), cyl(4.0, 6.0, PH + 3.2, 1.2, 2.8, sg, r2=4.0)]
    bed = Manifold.sphere(1.0, sg).scale((5.5, 3.0, 1.6)).translate((12.0, 14.0, PH + 0.8))
    pillow = Manifold.sphere(1.0, sg).scale((1.8, 1.4, 1.0)).translate((16.0, 14.0, PH + 2.0))
    pot = U([Manifold.sphere(1.3, config.seg(20)).scale((1, 1, 0.85)).translate((-8.0, 17.6, PH + 2.6)) -
             cyl(-8.0, 17.6, PH + 3.2, config.fdm_pick(0.8, 0.4), 2, config.seg(16)),
             _rod((-8.0, 17.6, PH + 2.4), (-8.0, 17.6, PH + 7.6), config.r_haft(0.4))])
    interior = U([hearth, mantel, chamfer, bed, pillow, _stool(-1.0, 6.5), _stool(9.0, 5.0), _barrel(-14.0, 2.0)]
                 + embers + table + [pot, _rug(rng), _crock_shelf()])

    # ---- front yard
    path = [_rock(float(0.5 - 0.5 * k / 3), float(-23 + 12.5 * k / 3), PH - 0.3, 2.6, 1.8, 1.0, rng,
                  yaw=float(rng.uniform(-15, 15))) for k in range(4)]
    cabbages = []
    cab_xy = [(x, y) for y in (-20.0, -15.0) for x in (-20.0, -16.5, -13.0, -9.5)]
    for x, y in cab_xy:
        cabbages.append(Manifold.sphere(1.8, config.seg(20)).scale((1.0, 1.0, 0.8)).translate((x, y, PH + 1.0)))
        for k in range(4):
            cabbages.append(_leaf((x, y, PH + 1.0), 90.0 * k + 20.0, 30.0, 1.6))
    water = _barrel(16.5, -12.0)
    shroom_xy = [(20.0, -20.0), (21.5, -17.5), (11.0, -22.5)]
    shrooms = [_toadstool(x, y, PH - 0.2, 2.0, 1.4) for x, y in shroom_xy]
    fence = _picket_fence([(-23.4, -23.6), (-6.2, -23.6), (-6.2, -11.6)])
    yard = U(path + cabbages + [water] + shrooms + [_lantern_post(5.4, -17.0), _woodpile(8.6, -12.6), fence])

    keep = [(0, 4.5, 21.0), (-12, 4.5, 13), (12, 4.5, 13)]
    keep += [(0.5 - 0.5 * k / 3, -23 + 12.5 * k / 3, 3.4) for k in range(4)]
    keep += [(x, y, 3.2) for x, y in cab_xy] + [(16.5, -12.0, 3.6)] + [(x, y, 2.4) for x, y in shroom_xy]
    keep += [(5.4, -17.0, 1.6), (10.8, -11.0, 3.0), (10.0, -15.2, 2.0)]
    plate = _moss_plate(rng, keep)

    hx = G - 0.05
    foot = box(-hx, hx, -hx, hx, -1, ZS)
    # the rim is cut square: the top 1.2 mm of the wall is a vertical prism (no thin 63-degree wedge)
    rim = (_slice_prism(RX, RY, RZ, ZS - 1.2, ZS) ^ box(-30, 30, YF, 30, 0, 100)) - hollow
    base_shell = U([shell ^ box(-30, 30, -30, 30, -1, ZS - 1.2), rim])
    base = U([plate, base_shell, leaf] + straps + [knob, frame, keystone] + stones
             + [base_tufts, flowers, interior, yard]) ^ foot

    # ---- hilltop: solid cap, tufts, plug, chimney
    # a 1.2 mm vertical skirt under the dome keeps the rim from ending in a thin 63-degree wedge
    cap = U([outer ^ box(-30, 30, YF, 30, ZS, 100), _slice_prism(RX, RY, RZ, ZS, ZS + 1.2) ^ box(-30, 30, YF, 30, 0, 100)])
    # plug: the same hollow-minus-clearance section, extruded vertically so its lower rim is square
    plug = _slice_prism(RX - T - CLEAR, RY - T - CLEAR, RZ - T - CLEAR, ZS - 2.5, ZS + 0.01) \
        ^ box(-30, 30, YF + T + CLEAR, 30, ZS - 2.5, ZS + 0.01)
    cx, cy = -8.0, 11.0
    z0, z1 = ZS + 1.0, PH + 50.0
    chim = [box(cx - 2.5, cx + 2.5, cy - 2.5, cy + 2.5, z0, z1)]
    k = 0
    z = z0 + 1.0
    while z + 1.6 < z1 - 1.2:
        ox = 0.3 if k % 2 else -0.3
        chim.append(box(cx + ox - 2.8, cx + ox + 2.8, cy - 2.8, cy + 2.8, z, z + 1.6))
        z += 2.4
        k += 1
    chim.append(box(cx - 3.3, cx + 3.3, cy - 3.3, cy + 3.3, z1 - 1.0, z1))
    chimney = U(chim) - cyl(cx, cy, z1 - 3.0, 1.4, 4.0, config.seg(24))
    hilltop = U([cap, top_tufts, plug, chimney]) ^ box(-hx, hx, -hx, hx, -1, 200)
    return {"base": base, "hilltop": hilltop}


forest_burrow_home.open_view = (("hilltop",),)   # renders an extra "interior" sheet with the hilltop removed
FOREST_BURROW = {
    "forest_burrow_home": ("Hillside Burrow Home", (2, 2), forest_burrow_home),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/forest_burrow.py",
#  "items": [
#   {"id": "village:forest_burrow_home", "name": "Hillside Burrow Home", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/forest_burrow_home.jpg", "function": "forest_burrow_home",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}}
#  ]}
# ///
