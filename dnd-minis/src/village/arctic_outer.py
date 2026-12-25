"""Arctic Village (#188): three outlying pieces on snow and ice plates, built on the shared kit
(village/arctic_kit.py).

  arctic_storehouse     Half-Buried Storehouse (#206, 2x2): the tile is a raised block of frozen ground
                        with the store room dug into it. An earth berm with turf courses, stones and
                        snow patches rises from the ground to the eaves round the room; a stake-lined
                        trench cuts through the front of the berm with three steps down to a landing
                        and a 31 mm door under a log lintel with blunt icicles. Inside: a plank floor,
                        corner posts, a plank door leaf standing open, a corbelled shelf with pots,
                        barrels, sacks, hide bundles and a crate. The low sod roof (sod strips,
                        tussocks, eave retaining logs, snow patches and a ridge drift) lifts off a
                        locating lip. Pieces: base, roof.
  arctic_cairn_shrine   Cairn Shrine (#207, 2x2): a snow plate with a ring of seven snow-capped standing
                        stones open to the front, a stacked-stone figure cairn (legs, hip slab, torso,
                        arm slab and head) at the centre back, two small stacked cairns, and a flat
                        offering stone carrying a fish, a pot and a stone lamp. One piece (solid scenery).
  arctic_jetty          Frozen Harbor Jetty (#208, 3x1): an ice plate with cracks, snow patches and heave
                        collars round the piles; a plank jetty on two rows of log piles (cross braced,
                        stringers under the deck) runs to the -X edge and ends at a log crib carrying a
                        plank fishing shack (30.2 mm door with a rolled hide curtain, window, hung fish,
                        a fishing hole through the floor, a stool, a net pile and a basket). A punt lies
                        frozen into the ice in front among ice chunks; a ladder, a bollard and a rope
                        coil on the deck. The snow-covered shingle roof lifts off. Pieces: base, roof.
  arctic_jetty_segment  Jetty Segment (#208, 1x1): a modular jetty extension (ice plate, two pile pairs,
                        braces, stringers and deck). The deck runs to 0.15 mm short of both short edges
                        and the piles stand on the same 12.7 mm pitch offset a quarter square as on
                        arctic_jetty, so segments butt onto the jetty's -X end and onto each other. One piece.

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.arctic_halls import _icicle, _pot, _stone_lamp
from village.arctic_kit import SP, snow_cap, snow_plate
from village.arctic_logs import log_walls, snow_roof
from village.arctic_stores import _bundle, _drift, lying_fish
from village.desert_kit import basket, lip, lip_gap, xprism
from village.mtn_cliff import barrel
from village.mtn_terrace import sack
from village.stilts import ladder, round_pile
from village.swamp import _fish
from village.swamp_dock import _bollard, dock_punt
from village.swamp_trade import crate
from village.vkit import T, D, U, bevel_plate, box, cyl, cyl_x, cyl_y, door_leaf, rod

G = 25.4
H = G / 2


def _ground_drifts(hx, hy, z, rng, keep, n):
    """n low snow drifts lying on a surface at z inside +/-hx, +/-hy, kept off keep."""
    parts = []
    for _ in range(n):
        a, b, c = rng.uniform(3.5, 6.0), rng.uniform(2.0, 3.2), rng.uniform(0.8, 1.3)
        for _t in range(100):
            x = rng.uniform(-hx + 1.0 + a, hx - 1.0 - a)
            y = rng.uniform(-hy + 1.0 + a, hy - 1.0 - a)
            m = _drift(x, y, z - 0.1, a, b, c, float(rng.uniform(0, 180)))
            if (m ^ keep).is_empty():
                parts.append(m)
                break
    return parts


# ================================================================== #206 Half-Buried Storehouse
ZF = SP                    # room floor
ZG = SP + 6.0              # frozen ground top
ZE = ZF + 34.0             # eaves = berm crest
IX = 13.0                  # room interior half-width
IY0, IY1 = -6.0, 13.0      # room interior y range
TX = 5.6                   # trench half-width
DX, DZ = 4.2, 31.0         # door half-width and height
YW = IY0 - T               # front wall outer face (end of the trench)
BX0, BY0, BY1 = 24.4, -20.0, 24.2           # berm foot (half-width, front, back)
KX, KY0, KY1 = IX + T, IY0 - T, IY1 + T     # berm crest (half-width, front, back)


def _berm():
    return Manifold.batch_hull([box(-BX0, BX0, BY0, BY1, ZG - 0.3, ZG), box(-KX, KX, KY0, KY1, ZE - 0.01, ZE)])


def _slope_point(side, f, u):
    """Point on the berm surface: side 'l', 'r' or 'b', f in 0..1 from foot to crest, u in 0..1 along
    the side. Returns (point, outward unit normal)."""
    z = ZG + (ZE - ZG) * f
    if side in ("l", "r"):
        s = -1 if side == "l" else 1
        x = s * (BX0 + (KX - BX0) * f)
        y0, y1 = BY0 + (KY0 - BY0) * f, BY1 + (KY1 - BY1) * f
        n = np.array([s * (ZE - ZG), 0.0, BX0 - KX])
        return np.array([x, y0 + (y1 - y0) * u, z]), n / np.linalg.norm(n)
    x0 = BX0 + (KX - BX0) * f
    y = BY1 + (KY1 - BY1) * f
    n = np.array([0.0, ZE - ZG, BY1 - KY1])
    return np.array([-x0 + 2 * x0 * u, y, z]), n / np.linalg.norm(n)


def _tilted(p, n, a, b, c):
    """Flattened ellipsoid (a, b in the surface, c along the normal n) centred at p."""
    e = Manifold.sphere(1.0, config.seg(20)).scale((a, b, c))
    tilt = math.degrees(math.atan2(math.hypot(n[0], n[1]), n[2]))
    yaw = math.degrees(math.atan2(n[1], n[0]))
    return e.rotate((0, tilt, 0)).rotate((0, 0, yaw)).translate(tuple(p))


def _store_base(rng):
    ground = bevel_plate(-G, G, -G, G, ZG, 0.6)
    berm = _berm()
    solid = U([ground, berm])
    adds, cuts = [], []
    # stones and snow patches on the slopes
    for side, n_st, n_sn in (("l", 4, 3), ("r", 4, 3), ("b", 5, 3)):
        for _ in range(n_st + 3):                                # turf tussocks
            p, nn = _slope_point(side, rng.uniform(0.05, 0.9), rng.uniform(0.1, 0.9))
            r = rng.uniform(0.9, 1.4)
            adds.append(_tilted(p - nn * 0.15, nn, r, r, 0.55 * r))
        for _ in range(n_st):
            p, nn = _slope_point(side, rng.uniform(0.1, 0.8), rng.uniform(0.15, 0.85))
            r = rng.uniform(1.0, 1.6)
            adds.append(_tilted(p, nn, r, r * 0.8, 0.7 * r))
        for _ in range(n_sn):
            p, nn = _slope_point(side, rng.uniform(0.25, 0.9), rng.uniform(0.15, 0.85))
            adds.append(_tilted(p - nn * 0.2, nn, rng.uniform(1.6, 2.6), rng.uniform(2.6, 4.2), fdm_pick(0.7, 1.0)))
    # the room, dug in to the floor
    cuts.append(box(-IX, IX, IY0, IY1, ZF, ZE + 10))
    # the trench through the front of the berm and the door
    cuts.append(box(-TX, TX, BY0 - 0.5, YW, ZF, ZE + 10))
    cuts.append(box(-DX, DX, YW - 1, IY0 + 0.1, ZF, ZF + DZ))
    m = D(solid, cuts)
    # floor (resin: floorboard grooves)
    if not config.FDM:
        m = D(m, [box(x - 0.17, x + 0.17, IY0 - 0.1, IY1 + 0.1, ZF - 0.3, ZF + 0.1) for x in np.arange(-IX + 3.0, IX - 0.5, 3.0)])
    # steps down to the landing in front of the door
    for k, (y0, y1) in enumerate(((BY0 - 0.5, BY0 + 2.5), (BY0 + 2.5, BY0 + 5.5))):
        zt = ZG - 2.0 * (k + 1)
        adds.append(box(-TX - 0.1, TX + 0.1, y0, y1, ZF - 0.3, zt))
    adds.append(snow_cap(-TX + 1.6, BY0 + 1.0, ZG - 2.0, 1.4, 1.1, 0.6))
    adds.append(snow_cap(TX - 1.8, BY0 + 4.2, ZG - 4.0, 1.5, 1.0, 0.6))
    # stake revetment along both trench walls, each standing 1.0 mm above the berm front face
    sr = 0.9
    stakes = []
    for sx in (-1, 1):
        for y in np.arange(BY0 + 1.3, YW - 0.6, 2.0):
            zs = ZG + (ZE - ZG) * min(1.0, (y - BY0) / (KY0 - BY0))
            stakes.append(cyl(sx * (TX + 0.3), float(y), ZF - 0.3, sr, zs + 1.0 - ZF, config.seg(16)))
    adds.append(U(stakes))
    # door: jamb posts, log lintel with blunt icicles, plank leaf standing open inside
    for s in (-1, 1):
        adds.append(box(s * (DX + 0.2) - 0.8, s * (DX + 0.2) + 0.8, YW - 1.0, YW + 0.4, ZF - 0.1, ZF + DZ + 0.2))
    zl = ZF + DZ + 1.1
    adds.append(cyl_x(YW - 0.9, zl, 1.1, -TX - 0.3, TX + 0.3, config.seg(24)))
    for x, L in ((-DX - 0.2, 2.0), (0.6, 1.4), (DX + 0.2, 1.8)):
        adds.append(_icicle(x, YW - 0.9, zl - 0.8, L))
    leaf = door_leaf(-(DX + 0.3 + 8.4), -(DX + 0.3), ZF, ZF + DZ - 0.4).rotate((0, 0, 180)).translate((0, IY0, 0))
    adds.append(leaf)
    # corner posts
    ps = 1.8
    for sx in (-1, 1):
        for y in (IY0, IY1):
            adds.append(box(sx * IX - ps * (sx > 0), sx * IX + ps * (sx < 0), y - ps * (y > 0), y + ps * (y < 0), ZF - 0.1, ZE))
    # shelf on the back wall, corbelled at 45 degrees, with pots
    sz = ZF + 14.0
    sd = 3.4
    adds.append(Manifold.batch_hull([box(-IX + 2.0, IX - 2.0, IY1 - 0.1, IY1 + 0.1, sz - sd - 0.01, sz - sd),
                                     box(-IX + 2.0, IX - 2.0, IY1 - sd, IY1 + 0.1, sz - 1.2, sz)]))
    for x in (-8.0, -4.2, 3.0, 7.0):
        adds.append(_pot(x, IY1 - 1.8, sz, r=1.4, h=2.4))
    # stores on the floor
    adds += [barrel(-9.6, 9.6, ZF - 0.1), barrel(-9.6, 4.4, ZF - 0.1), barrel(-4.6, 10.0, ZF - 0.1)]
    adds += [sack(9.2, 9.8, ZF - 0.1, rng), sack(9.6, 4.6, ZF - 0.1, rng, sx=4.2, sy=3.6, h=5.8)]
    adds += [_bundle(1.0, 9.6, ZF, 3.6, 1.8, 1.6, 8.0, (-0.5, 0.0, 0.5)), _bundle(9.0, -1.0, ZF, 3.0, 1.6, 1.5, 85.0, (-0.4, 0.4))]
    adds.append(crate(-9.0, -2.4, ZF - 0.1, 5.0, 4.6, 4.6))
    # locating lip for the roof
    adds.append(lip(-IX, IX, IY0, IY1, ZE))
    # drifts at the berm foot and on the ground
    keep = U([_berm().translate((0, 0, -0.2)), box(-TX - 1.5, TX + 1.5, -G, YW, 0, 60)])
    adds += [_drift(-BX0 + 1.0, 4.0, ZG - 0.1, 2.0, 6.0, 1.4, 0.0),
             _drift(BX0 - 1.0, -6.0, ZG - 0.1, 2.0, 5.0, 1.3, 0.0),
             _drift(-12.0, BY1 - 0.4, ZG - 0.1, 6.0, 1.2, 1.2, 0.0)]
    adds += _ground_drifts(G - 1.0, G - 1.0, ZG, rng, keep, 2)
    return U([m] + adds) ^ box(-G, G, -G, G, 0, 200)


def _sod_top(y):
    yc = (KY0 + KY1) / 2
    hy = (KY1 - KY0) / 2 + 1.6
    return ZE + 2.4 + 6.0 * (1 - abs(y - yc) / hy)


def _store_roof(rng):
    yc = (KY0 + KY1) / 2
    y0, y1 = KY0 - 1.6, KY1 + 1.6
    x0, x1 = -KX - 1.4, KX + 1.4
    e, rise = 2.4, 6.0
    roof = xprism(CrossSection([[(y0, ZE), (y1, ZE), (y1, ZE + e), (yc, ZE + e + rise), (y0, ZE + e)]]), x0, x1)
    beta = math.degrees(math.atan2(rise, yc - y0))
    cuts = [lip(-IX, IX, IY0, IY1, ZE, grow=lip_gap())]
    if not config.FDM:                                          # sod strips along both slopes
        for y in np.arange(y0 + 2.6, y1 - 1.0, 2.6):
            if abs(y - yc) < 1.2:
                continue
            cuts.append(cyl_x(y, _sod_top(y), 0.25, x0 - 1, x1 + 1, config.seg(8)))
    roof = D(roof, cuts)
    parts = [roof]
    # eave retaining logs
    lr = 1.0
    for ye in (y0 + 0.9, y1 - 0.9):
        parts.append(cyl_x(ye, _sod_top(ye) + 0.3, lr, x0 + 0.2, x1 - 0.2, config.seg(20)))
    # tussocks and snow patches on the slopes, tilted to the slope
    sph = Manifold.sphere(1.0, config.seg(20))
    for _ in range(14):
        y = float(rng.uniform(y0 + 2.4, y1 - 2.4))
        x = float(rng.uniform(x0 + 1.5, x1 - 1.5))
        r = float(rng.uniform(0.8, 1.3))
        tilt = -beta if y < yc else beta
        parts.append(sph.scale((r, r, 0.6 * r)).rotate((tilt, 0, 0)).translate((x, y, _sod_top(y) - 0.1)))
    for x, y, a, b in ((-10.0, yc - 4.0, 3.4, 2.0), (-2.0, yc + 5.0, 4.0, 2.2), (7.0, yc - 6.5, 3.0, 1.8), (11.0, yc + 3.0, 3.2, 2.0),
                       (2.5, yc - 2.0, 2.6, 1.6), (-11.5, yc + 6.5, 2.8, 1.6)):
        tilt = -beta if y < yc else beta
        parts.append(sph.scale((a, b, fdm_pick(0.8, 1.0))).rotate((tilt, 0, 0)).translate((x, y, _sod_top(y) - 0.1)))
    parts.append(cyl_x(yc, ZE + e + rise - 0.4, 1.6, x0 + 0.6, x1 - 0.6, config.seg(24)))   # ridge drift
    return U(parts)


def storehouse(seed=206):
    rng = np.random.default_rng(seed)
    return {"base": _store_base(rng), "roof": _store_roof(np.random.default_rng(seed + 1))}


# ================================================================== #207 Cairn Shrine
def _rough(cx, cy, z0, hx, hy, hz, rng, j=0.3):
    """Rough block from z0: hull of eight jittered corner spheres inside +/-hx, +/-hy, 0..2hz."""
    r = min(hx, hy, hz) * 0.55
    s = Manifold.sphere(r, config.seg(16))
    pts = []
    for sx in (-1, 1):
        for sy in (-1, 1):
            for sz in (0, 1):
                o = rng.uniform(-j, j, 3)
                pts.append(s.translate((cx + sx * (hx - r) + o[0], cy + sy * (hy - r) + o[1], z0 + r + sz * (2 * hz - 2 * r) + o[2] * 0.5)))
    return Manifold.batch_hull(pts)


def _standing_stone(x, y, h, yaw, rng):
    """Tall rough stone h mm high with a slight lean; returns (stone, top point)."""
    s = Manifold.sphere(1.0, config.seg(20))
    lean = rng.uniform(-0.8, 0.8, 2)
    a, b = rng.uniform(2.0, 2.6), rng.uniform(1.4, 1.8)
    secs = []
    for f, k in ((0.0, 1.0), (0.45, 0.92), (0.85, 0.75)):
        secs.append(s.scale((a * k, b * k, 1.4)).translate((lean[0] * f, lean[1] * f, SP - 0.5 + 1.4 + f * (h - 2.8))))
    secs.append(s.scale((a * 0.5, b * 0.55, 1.0)).translate((lean[0], lean[1], SP + h - 1.5)))
    m = Manifold.batch_hull(secs).rotate((0, 0, yaw)).translate((x, y, 0))
    return m, (x + lean[0], y + lean[1], SP + h - 0.9)


def _stack_cairn(x, y, rng, n=4):
    parts = []
    z = SP - 0.3
    for k in range(n):
        r = 3.0 - 0.6 * k
        hz = 0.8
        parts.append(_rough(x + rng.uniform(-0.3, 0.3), y + rng.uniform(-0.3, 0.3), z, r, r * 0.85, hz, rng, j=0.2))
        z += 2 * hz - 0.35
    parts.append(snow_cap(x, y, z - 0.2, 1.1, 1.0, 0.7))
    return U(parts)


def _figure(x, y, rng):
    """Stacked-stone figure: two-stone legs, a hip slab, a torso stone, an arm slab and a head."""
    z = SP - 0.3
    parts = []
    for sx in (-1, 1):
        parts.append(_rough(x + sx * 2.5, y, z, 1.4, 1.5, 2.6, rng))
        parts.append(_rough(x + sx * 2.5, y, z + 4.9, 1.3, 1.4, 2.5, rng))
    zh = z + 9.6
    parts.append(_rough(x, y, zh, 4.6, 1.9, 1.2, rng, j=0.2))
    zt = zh + 2.1
    parts.append(_rough(x, y, zt, 2.0, 1.6, 2.6, rng))
    za = zt + 4.8
    parts.append(_rough(x, y, za, 7.2, 1.5, 1.1, rng, j=0.2))
    zk = za + 1.9
    parts.append(_rough(x, y, zk, 1.6, 1.4, 1.8, rng))
    parts += [snow_cap(x, y, zk + 3.3, 1.3, 1.1, 0.8), snow_cap(x - 5.6, y, za + 2.0, 1.4, 1.0, 0.6),
              snow_cap(x + 5.4, y, za + 2.0, 1.3, 1.0, 0.6), snow_cap(x + 3.6, y, zh + 2.2, 1.0, 1.0, 0.5)]
    return U(parts)


def _rib_arch(y, half, h, rng):
    """Whalebone arch over the approach: two great curved ribs set in the snow either side of the path,
    leaning together to cross at the top, lashed there, each tapering toward its tip."""
    parts = []
    n = 9
    for s_ in (-1, 1):
        pts, rs = [], []
        for k in range(n + 1):
            t = k / n
            x = s_ * (half - (half + 0.9) * (1 - math.cos(t * math.pi / 2)))
            z = SP - 0.4 + h * math.sin(t * math.pi / 2)
            pts.append((x, y + 0.3 * s_ * t, z))
            rs.append(fdm_pick(1.2, 1.3) - fdm_pick(0.5, 0.35) * t)
        for (a, ra), (b, rb) in zip(zip(pts[:-1], rs[:-1]), zip(pts[1:], rs[1:])):
            parts.append(Manifold.batch_hull([Manifold.sphere(ra, 12).translate(a), Manifold.sphere(rb, 12).translate(b)]))
        parts.append(snow_cap(s_ * half, y, SP - 0.1, 2.0, 1.6, 1.0))
    parts.append(cyl_x(y, SP - 0.4 + h - 0.6, 1.1, -1.4, 1.4, 16))                # lashing where they cross
    return U(parts)


def _antler_offering(x, y, rot=0.0):
    """A pair of antlers on their skull plate laid on the snow as an offering: two curving beams lying
    flat, each with three tines rising from it."""
    r0 = fdm_pick(0.5, 0.6)
    parts = [Manifold.sphere(1.0, 14).scale((1.2, 0.9, 0.6)).translate((0, 0, SP + 0.4))]
    for s_ in (-1, 1):
        pts = [(s_ * 0.6, 0.3, SP + 0.6), (s_ * 2.4, 1.2, SP + 0.6), (s_ * 3.6, 2.8, SP + 0.6), (s_ * 4.0, 4.6, SP + 0.6)]
        for a, b in zip(pts[:-1], pts[1:]):
            parts.append(Manifold.batch_hull([Manifold.sphere(r0, 10).translate(a), Manifold.sphere(r0 * 0.9, 10).translate(b)]))
        for p in pts[1:]:
            parts.append(rod(p, (p[0] + s_ * 0.3, p[1] - 0.6, p[2] + 2.2), fdm_pick(0.4, 0.5), 8))
    return U(parts).rotate((0, 0, rot)).translate((x, y, 0))


def cairn_shrine(seed=207):
    rng = np.random.default_rng(seed)
    R = 19.6
    stones, tops = [], []
    for k in range(7):
        a = math.radians(-58.0 + k * 296.0 / 6)
        st, tp = _standing_stone(R * math.cos(a), R * math.sin(a), float(rng.uniform(11.0, 17.0)),
                                 math.degrees(a) + 90.0, rng)
        stones.append(st)
        tops.append(tp)
    parts = stones
    parts += [snow_cap(tx, ty, tz, 1.4, 1.1, 0.8) for tx, ty, tz in tops]
    for st, (tx, ty, _tz) in zip(stones, tops):                  # windward (+Y) drift at each foot
        parts.append(_drift(tx, ty + 1.6, SP - 0.1, 2.6, 1.6, fdm_pick(1.1, 1.3), 0.0))
    fx, fy = 0.0, 5.0
    parts.append(_figure(fx, fy, rng))
    parts += [_stack_cairn(-10.5, 9.5, rng), _stack_cairn(10.5, 9.0, rng, n=3)]
    # offering stone with a fish, a pot and a stone lamp
    ox, oy = 0.0, -7.0
    slab = _rough(ox, oy, SP - 0.4, 5.4, 3.8, 1.5, rng, j=0.15)
    zt = SP + 2.4
    parts.append(slab)
    parts.append(box(ox - 4.4, ox + 4.4, oy - 2.8, oy + 2.8, SP, zt))             # flat top of the slab
    parts += [lying_fish(ox - 1.8, oy + 0.9, zt - 0.05, 15.0, L=4.2), _pot(ox + 2.6, oy + 0.9, zt, r=1.4, h=2.0),
              _stone_lamp(ox + 0.4, oy - 1.4, zt)]
    # detail pass: a whalebone rib arch across the open front of the circle, antlers laid before the figure
    parts += [_rib_arch(-R - 0.6, 5.2, 16.0, rng), _antler_offering(0.0, 0.6, rot=180.0)]
    keep = U([cyl(0, 0, 0, R + 4.0, 40, config.seg(48)) - cyl(0, 0, -1, R - 4.0, 42, config.seg(48)),
              box(-9.0, 9.0, -12.0, 9.0, 0, 40), cyl(-10.5, 9.5, 0, 4.2, 40), cyl(10.5, 9.0, 0, 4.2, 40)])
    parts.insert(0, snow_plate(G, rng, keep, drifts=4, rocks=2))
    return {"base": U(parts) ^ box(-G, G, -G, G, 0, 200)}


# ================================================================== #208 Frozen Harbor Jetty
L3 = 1.5 * G
JY0, JY1 = -2.6, 7.4             # deck y range
PYS = (-1.3, 6.1)                # pile rows
ZS = SP + 8.0                    # deck underside (stringer tops)
ZT = ZS + 1.8                    # deck top
PR = 1.3                         # pile radius
JPX = (-31.75, -19.05, -6.35, 6.35)   # pile x on the 12.7 mm pitch (quarter-square offset)
CX0, CX1, CY0, CY1 = 16.5, 36.0, -6.0, 10.5    # log crib under the shack
SW, SD, SHW = 19.0, 14.0, 33.5  # shack shell
SCX, SCY = 26.5, 2.5
SDW, SDZ = 8.0, 30.2             # shack door width and height
HOLE = (29.5, 4.4, 2.2)          # fishing hole in the shack floor (x, y, half-size)


def _ice(hx, rng, keep):
    plate = bevel_plate(-hx, hx, -H, H, SP, 0.6)
    if config.FDM:
        return plate
    cuts = []
    cr = 0.25
    for _ in range(int(hx / 4)):
        p = np.array([rng.uniform(-hx + 2, hx - 2), rng.uniform(-H + 1.5, H - 1.5)])
        a = rng.uniform(0, 360)
        for _s in range(3):
            a += rng.uniform(-35, 35)
            q = p + rng.uniform(2.0, 3.5) * np.array([math.cos(math.radians(a)), math.sin(math.radians(a))])
            seg_ = rod((p[0], p[1], SP), (q[0], q[1], SP), cr, config.seg(8))
            if abs(q[0]) > hx - 1.2 or abs(q[1]) > H - 1.2 or not (seg_ ^ keep).is_empty():
                break
            cuts += [seg_, Manifold.sphere(cr, config.seg(8)).translate((q[0], q[1], SP))]
            p = q
    return D(plate, cuts)


def _bent(x, rng):
    """Pile pair at x: two log piles with heave collars and snow caps in the ice and a cross brace."""
    parts = []
    for py in PYS:
        parts.append(round_pile(x, py, SP - 0.4, ZS - 1.8, PR, rng, pin=False))
        parts.append(cyl(x, py, SP - 0.2, PR + 0.9, fdm_pick(0.8, 0.9), config.seg(28)))
        parts.append(snow_cap(x, py, SP + 0.5, PR + 0.8, PR + 0.8, 0.6))
    br = config.r_haft(0.5)
    parts.append(rod((x, PYS[0], SP + 1.2), (x, PYS[1], ZS - 2.2), br, config.seg(12)))
    return U(parts)


def _deck(x0, x1, rng):
    """Stringers on the pile rows and a cross-planked deck from x0 to x1."""
    parts = [box(x0, x1, py - 1.0, py + 1.0, ZS - 2.0, ZS + 0.1) for py in PYS]
    deck = box(x0, x1, JY0, JY1, ZS, ZT)
    if not config.FDM:
        cuts = [box(x - 0.17, x + 0.17, JY0 - 1, JY1 + 1, ZT - 0.3, ZT + 1) for x in np.arange(x0 + 2.8, x1 - 0.5, 2.8)]
        # ragged plank ends along both deck edges
        edges = [x0] + list(np.arange(x0 + 2.8, x1 - 0.5, 2.8)) + [x1]
        for xa, xb in zip(edges[:-1], edges[1:]):
            for ye, sg in ((JY0, 1), (JY1, -1)):
                d = rng.uniform(0.0, 0.5)
                if d > 0.15:
                    cuts.append(box(xa + 0.17, xb - 0.17, min(ye, ye + sg * d) - 0.01, max(ye, ye + sg * d) + 0.01, ZT - 0.6, ZT + 1))
        deck = D(deck, cuts)
    return U(parts + [deck])


def _coil(x, y, z):
    rr = fdm_pick(0.55, 0.6)
    parts = []
    for k, R in enumerate((2.2, 1.6)):
        parts.append(cyl(x, y, z - 0.1 + k * (2 * rr - 0.2), R + rr, 2 * rr, config.seg(32)) -
                     cyl(x, y, z - 1, R - rr, 5, config.seg(32)))
    return U(parts)


def _shack(rng):
    x0, x1, y0, y1 = SCX - SW / 2, SCX + SW / 2, SCY - SD / 2, SCY + SD / 2
    zt = ZT + SHW
    shell = box(x0, x1, y0, y1, ZT - 0.1, zt) - box(x0 + T, x1 - T, y0 + T, y1 - T, ZT, zt + 1)
    cuts = [box(x0 - 1, x0 + T + 1, SCY - SDW / 2, SCY + SDW / 2, ZT, ZT + SDZ),
            box(SCX - 2.4, SCX + 2.4, y0 - 1, y0 + T + 1, ZT + 16.0, ZT + 21.0)]      # window
    if not config.FDM:                                           # vertical plank seams on the outer faces
        g = 0.34
        for x in np.arange(x0 + 2.6, x1 - 0.5, 2.6):
            for yf in (y0, y1):
                cuts.append(box(x - g / 2, x + g / 2, yf - 0.3, yf + 0.3, ZT, zt + 0.1))
        for y in np.arange(y0 + 2.6, y1 - 0.5, 2.6):
            for xf in (x0, x1):
                cuts.append(box(xf - 0.3, xf + 0.3, y - g / 2, y + g / 2, ZT, zt + 0.1))
    shell = D(shell, cuts)
    adds = []
    cb = fdm_min(1.2, 1.2)
    for sx, xc in ((-1, x0), (1, x1)):                           # corner battens
        for sy, yc in ((-1, y0), (1, y1)):
            adds.append(box(min(xc - sx * 0.4, xc + sx * (cb - 0.4)), max(xc - sx * 0.4, xc + sx * (cb - 0.4)),
                            min(yc - sy * 0.4, yc + sy * (cb - 0.4)), max(yc - sy * 0.4, yc + sy * (cb - 0.4)), ZT - 0.1, zt))
    # door frame and rolled hide curtain under the lintel
    for s in (-1, 1):
        yj = SCY + s * (SDW / 2 + 0.5)
        adds.append(box(x0 - 0.9, x0 + 0.1, yj - 0.6, yj + 0.6, ZT - 0.1, ZT + SDZ + 1.4))
    adds.append(cyl_y(x0 - 0.9, ZT + SDZ + 0.5, 1.0, SCY - SDW / 2 - 0.4, SCY + SDW / 2 + 0.4, config.seg(20)))
    # window sill with a snow cap
    adds.append(box(SCX - 3.2, SCX + 3.2, y0 - 1.0, y0 + 0.1, ZT + 15.0, ZT + 16.0))
    adds.append(snow_cap(SCX, y0 - 0.5, ZT + 15.9, 3.0, 0.6, 0.5))
    # fish hung on pegs on the front wall
    pr = config.r_haft(0.45)
    th = fdm_pick(0.5, 0.6)
    for x in (x0 + 2.6, x0 + 5.0, x1 - 5.0, x1 - 2.6):
        zp = ZT + 26.0
        adds.append(rod((x, y0 + 0.3, zp), (x, y0 - 2.0, zp + 0.3), pr, config.seg(12)))
        adds.append(_fish(x, y0 - th + 0.05, zp, L=3.6))
    # interior: stool, net pile, basket of fish, jigging stick into the hole
    hx, hy, hs = HOLE
    adds.append(cyl(hx - 4.6, hy - 1.0, ZT - 0.1, 1.8, 4.0, config.seg(24)))
    s = Manifold.sphere(1.0, config.seg(16))
    adds.append(Manifold.batch_hull([s.scale((2.6, 1.8, 1.0)).translate((x0 + T + 3.0, y1 - T - 2.2, ZT + 0.6)),
                                     s.scale((1.6, 1.4, 1.0)).translate((x0 + T + 3.6, y1 - T - 2.0, ZT + 1.8))]))
    adds.append(basket(x1 - T - 2.6, y0 + T + 2.6, ZT - 0.1, r=2.2, h=2.2, fill=False))
    adds.append(cyl(x1 - T - 2.6, y0 + T + 2.6, ZT, 2.2 - fdm_pick(0.6, 1.0) + 0.05, 1.2, config.seg(24)))
    adds.append(lying_fish(x1 - T - 2.6, y0 + T + 2.6, ZT + 1.1, 30.0, L=3.6))
    sr = config.r_haft(0.5)
    butt = np.array([hx - 4.4, hy - 0.8, ZT + 4.0])
    tip = np.array([hx, hy, ZT + 7.0])
    adds.append(rod(butt, tip, sr, config.seg(12)))
    adds.append(rod(tip, (hx, hy, SP - 0.4), fdm_pick(0.35, 0.5), config.seg(10)))
    return U([shell] + adds)


def _crib(rng):
    w, d = CX1 - CX0, CY1 - CY0
    hw = ZS - (SP - 0.4)
    crib = U([log_walls(w, d, hw, ext=0.8), box(-w / 2 + 0.5, w / 2 - 0.5, -d / 2 + 0.5, d / 2 - 0.5, 0, hw)])
    crib = crib.translate(((CX0 + CX1) / 2, (CY0 + CY1) / 2, SP - 0.4))
    plat = box(CX0, CX1, CY0, CY1, ZS - 0.2, ZT)
    if not config.FDM:
        plat = D(plat, [box(x - 0.17, x + 0.17, CY0 - 1, CY1 + 1, ZT - 0.3, ZT + 1) for x in np.arange(CX0 + 2.8, CX1 - 0.5, 2.8)])
    return U([crib, plat])


def _frozen_boat(rng):
    boat = dock_punt(0, 0, 0, L=20.0, W=6.4).rotate((6.0, 0, 4.0)).translate((-21.0, -8.3, SP - 1.3))
    parts = [boat, _drift(-24.0, -8.4, SP - 0.1, 3.0, 1.6, 1.2, 4.0), _drift(-15.0, -7.9, SP - 0.1, 2.2, 1.4, 1.0, 4.0)]
    for k in range(9):                                           # broken ice chunks round the hull
        a = 2 * math.pi * (k + rng.uniform(-0.3, 0.3)) / 9
        x, y = -21.0 + 12.0 * math.cos(a), -8.3 + 4.2 * math.sin(a)
        if y > -4.6 or y < -11.6:
            continue
        sz = rng.uniform(0.8, 1.2)
        ch = box(-sz, sz, -sz * 0.8, sz * 0.8, 0, sz * 1.1).rotate((float(rng.uniform(-14, 14)), 0, float(rng.uniform(0, 90))))
        parts.append(ch.translate((x, y, SP - 0.4)))
    return U(parts)


def jetty(seed=208):
    rng = np.random.default_rng(seed)
    keep = U([box(-L3, L3, JY0 - 1.5, JY1 + 1.5, 0, 40), box(CX0 - 2, L3, -H, H, 0, 40), box(-33.0, -9.0, -H, -3.5, 0, 40)])
    parts = [_ice(L3, rng, keep)]
    parts += [_bent(x, rng) for x in JPX]
    parts.append(_deck(-L3 + 0.15, CX0 + 0.6, rng))
    parts += [_crib(rng), _shack(rng), _frozen_boat(rng)]
    parts.append(ladder((1.0, JY0 - 3.2, SP + 0.1), (1.0, JY0 - 0.3, ZT - 0.4), 3.6, rungs=3, extend=1.2))
    parts.append(_bollard(-35.2, JY0 + 1.6, ZT - 0.1, r=1.3, h=3.6))
    parts.append(_coil(-27.0, JY1 - 2.4, ZT))
    parts += [_drift(-12.0, JY1 - 1.0, ZT - 0.1, 3.4, 1.0, 0.8, 0.0), _drift(CX0 + 1.2, CY1 - 1.4, ZT - 0.1, 1.0, 1.2, 0.7, 0.0)]
    for x, y, a, b, yaw in ((-6.0, -9.0, 3.6, 1.6, 10.0), (8.0, -9.5, 3.0, 1.4, -15.0), (-30.0, 10.2, 3.0, 1.2, 0.0), (-4.0, 10.0, 3.6, 1.3, 0.0)):
        parts.append(_drift(x, y, SP - 0.1, a, b, fdm_pick(0.8, 1.1), yaw))
    base = U(parts)
    hx, hy, hs = HOLE
    base = D(base, [box(hx - hs, hx + hs, hy - hs, hy + hs, SP - 0.8, ZT + 1)])
    base = U([base, rod((hx, hy, ZT + 7.0), (hx, hy, SP - 0.85), fdm_pick(0.35, 0.5), config.seg(10))])
    base = base ^ box(-L3, L3, -H, H, 0, 200)
    roof, info = snow_roof(SW, SD, SHW, np.random.default_rng(seed + 1), pitch=40.0, oe=1.8, og=1.4, cover=0.55)
    # stovepipe through the back slope: starts inside the slab, banded cap and a snow cap on top
    px, py, pr = 4.0, 3.2, 1.3
    zu = SHW + (SD / 2 - py) * math.tan(math.radians(40.0))
    ztop = info["ridge_top"] + 3.5
    pipe = [cyl(px, py, zu + 0.4, pr, ztop - zu - 0.4, config.seg(32)),
            cyl(px, py, ztop - 0.8, pr + 0.5, 0.8, config.seg(32)),
            cyl(px, py, ztop - 3.2, pr + 0.35, fdm_min(0.6, 1.0), config.seg(32)),
            snow_cap(px, py, ztop - 0.1, pr + 0.4, pr + 0.4, 0.9)]
    roof = U([roof] + pipe)
    return {"base": base, "roof": roof.translate((SCX, SCY, ZT))}


def jetty_segment(seed=209):
    rng = np.random.default_rng(seed)
    keep = box(-H, H, JY0 - 1.5, JY1 + 1.5, 0, 40)
    parts = [_ice(H, rng, keep), _bent(-6.35, rng), _bent(6.35, rng), _deck(-H + 0.15, H - 0.15, rng)]
    parts += [_drift(-4.0, -8.4, SP - 0.1, 3.4, 1.5, fdm_pick(0.9, 1.1), 15.0), _drift(5.0, 10.0, SP - 0.1, 3.0, 1.2, 0.9, 0.0),
              _drift(3.0, JY0 + 1.2, ZT - 0.1, 2.6, 0.9, 0.7, 0.0)]
    return {"base": U(parts) ^ box(-H, H, -H, H, 0, 200)}


ARCTIC_OUTER = {
    "arctic_storehouse": ("Half-Buried Storehouse", (2, 2), storehouse),
    "arctic_cairn_shrine": ("Cairn Shrine", (2, 2), cairn_shrine),
    "arctic_jetty": ("Frozen Harbor Jetty", (3, 1), jetty),
    "arctic_jetty_segment": ("Jetty Segment", (1, 1), jetty_segment),
}

storehouse.open_view = (("roof",),)
jetty.open_view = (("roof",),)


# /// mesh_viewer
# {"path": "dnd-minis/src/village/arctic_outer.py",
#  "items": [
#   {"id": "village:arctic_cairn_shrine", "name": "Cairn Shrine", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/arctic_cairn_shrine.jpg", "function": "cairn_shrine",
#    "tags": {
#     "environment": ["arctic", "temple"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_jetty", "name": "Frozen Harbor Jetty", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/arctic_jetty.jpg", "function": "jetty",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_jetty_segment", "name": "Jetty Segment", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/arctic_jetty_segment.jpg", "function": "jetty_segment",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_storehouse", "name": "Half-Buried Storehouse", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/arctic_storehouse.jpg", "function": "storehouse",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}}
#  ]}
# ///
