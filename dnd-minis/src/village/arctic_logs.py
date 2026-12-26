"""Arctic Village (#188): three log-built pieces on snow plates, built on the shared kit
(village/arctic_kit.py).

  arctic_kennel        Sled Kennel and Shed (#197, 2x2): a row of four plank dog kennels under one
                       snow-covered gable roof (arched doors, divider battens, bowls in front) and an
                       open plank shed (back and right walls, three posts) holding a dog sled with a
                       lashed bundle; harness pegs on the shed's back wall carry harness loops and
                       traces. The shed roof is a flat-bottomed lean-to slab under a snow blanket that
                       lifts off locating pins on the posts and wall corners. Pieces: base, shed_roof.
  arctic_smokehouse    Smokehouse (#198, 2x1): a small round-log hut (courses interleaved at the
                       corners) with a low door and an open plank door leaf; inside a hearth under two
                       smoking poles hung with split fish and meat haunches. A stacked firewood pile
                       with a snow cap stands against the plate beside it. The removable shingle gable
                       roof is covered by the snow-cover pass (`detailkit.snow`, #139): rounded drifts over
                       both slopes and the ridge, a cap on the smoke-hole curb, icicles under both eaves,
                       and a framed smoke hole through the ridge above the hearth. Pieces: base, roof.
  arctic_trading_post  Trading Post (#199, 3x2): a log cabin with saddle-notched corners (round logs
                       running 3 mm past every corner, courses interleaved), a 30 mm door with an open
                       leaf, side windows, pelts nailed to the front wall and inside a counter with
                       furs and a balance scale, barrels, shelves of trade goods, antlers and
                       snowshoes. A plank porch on four log posts carries two display poles
                       hung with furs, a crate of folded furs and a hanging sign (coin and fish) on a
                       bracket. The cabin roof (shingle gable under snow) and the porch roof
                       (flat-bottomed lean-to slab on post pins and a wall ledger) lift off.
                       Pieces: base, porch_roof, roof (in this order).

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from village.vkit_masonry import log_walls
from detailkit.config import fdm_min, fdm_pick
from detailkit.snow import icicles, snow_pass
from village.arctic_kit import SP, flat_rod, fur, snow_cap, snow_plate
from village.arctic_stores import _bundle, _drift, lying_fish
from village.desert_kit import basket
from village.mountain import log_stack_x
from village.stilts import CLEAR, PIN_H, SOCKET_EXTRA, _pin, pin_r, round_pile
from village.swamp import _fish, _hearth
from village.swamp_trade import hanging_sign
from village.vkit import T, D, U, _planks, _slope_xf, box, cyl, cyl_x, cyl_y, door_leaf, floorboards, gable_roof, on_face, prism, rod
from village.vkit_fit import make_room

G = 25.4
H = G / 2


# ================================================================== shared log-building helpers
def plank_floor(w, d, z1):
    """Floor slab inside a w x d shell from 0 to z1, with (resin) floorboard grooves."""
    f = box(-w / 2 + T - 0.05, w / 2 - T + 0.05, -d / 2 + T - 0.05, d / 2 - T + 0.05, 0, z1)
    return f if config.FDM else D(f, [floorboards(w, d, z1)])


def snow_roof(w, d, hw, rng, pitch=45.0, oe=2.4, og=1.8, cover=0.55):
    """vkit shingle gable roof (removable, lip rails) for a w x d shell of height hw, with a snow
    blanket over the upper `cover` of both slopes (lobed lower edge) and a rounded ridge drift.
    Returns (roof, info) with info from gable_roof."""
    roof, info = gable_roof(w, d, hw, rng, pitch=pitch, kind="shingle", gable="plank", oe=oe, og=og)
    P = math.radians(pitch)
    tv = T / math.cos(P)
    Ye, Xe = d / 2 + oe, w / 2 + og
    zE = hw - oe * math.tan(P) + tv
    r_top = info["ridge_top"]
    sl = Ye / math.cos(P)
    s = fdm_pick(1.6, 1.8)
    sph = Manifold.sphere(1.0, config.seg(16))
    parts = [roof]
    for sg in (-1, 1):
        Dir = np.array([0, -sg * math.cos(P), math.sin(P)])
        N = np.array([0, sg * math.sin(P), math.cos(P)])
        X = np.cross(Dir, N)
        O = np.array([0, sg * Ye, zE])
        aS = sl * (1 - cover) + float(rng.uniform(-0.3, 0.3))
        loc = [box(aS, sl + 3.0, -0.4, s, -Xe + 0.3, Xe - 0.3)]
        for e in np.arange(-Xe + 1.8, Xe - 1.0, 3.4):
            ra = float(rng.uniform(0.9, 2.0))
            loc.append(sph.scale((ra, s, float(rng.uniform(1.6, 2.3)))).translate((aS, 0.0, float(e))))
        m = _slope_xf(U(loc) ^ box(-5, sl + 5, -0.4, s + 0.05, -Xe + 0.3, Xe - 0.3), O, X, Dir, N)
        half = box(-500, 500, 0, 500, -500, 500) if sg > 0 else box(-500, 500, -500, 0, -500, 500)
        parts.append(m ^ half)
    parts.append(cyl_x(0, r_top - 0.2, 2.3, -Xe + 0.3, Xe - 0.3, config.seg(32)))
    return U(parts), info


def wedge_roof(x0, x1, y0, y1, zb, tf, slope, pins, rng, cover=0.7):
    """Lean-to roof slab with a flat underside at zb (prints flat on it) over x0..x1, y0..y1: tf thick
    at the front (-Y) edge, the top rising at `slope` degrees toward the back. Plank seams run down
    the slope (resin); pin sockets with 45-degree cone tops sit at pins (x, y); a snow blanket covers
    the back `cover` of the depth with a lobed lower edge."""
    ts = math.tan(math.radians(slope))

    def ztop(y):
        return zb + tf + (y - y0) * ts
    W = prism([(y0, zb), (y1, zb), (y1, ztop(y1)), (y0, ztop(y0))], x0, x1)
    cuts = []
    if not config.FDM:
        top = W - W.translate((0, 0, -0.3))
        for x in np.arange(x0 + 2.6, x1 - 0.5, 2.6):
            cuts.append(box(x - 0.17, x + 0.17, y0 - 1, y1 + 1, zb - 1, ztop(y1) + 1) ^ top)
    rs, hs = pin_r() + CLEAR, PIN_H + SOCKET_EXTRA
    for px, py in pins:
        cuts.append(cyl(px, py, zb - 0.5, rs, hs + 0.5, config.seg(24)))
        cuts.append(cyl(px, py, zb + hs - 0.01, rs, rs, config.seg(24), r2=0.05))
    s = fdm_pick(1.4, 1.6)
    ys = y1 - (y1 - y0) * cover
    zmax = ztop(y1) + s + 2
    snow = (W.translate((0, 0, s)) - W) ^ box(x0 + 0.4, x1 - 0.4, ys, y1 - 0.3, zb, zmax)
    sph = Manifold.sphere(1.0, config.seg(24))
    # lobes tilted to the slope, so each meets the roof surface square (no feathered edge)
    lobes = [sph.scale((float(rng.uniform(1.6, 2.4)), float(rng.uniform(0.9, 2.0)), s)).rotate((slope, 0, 0))
             .translate((float(x), ys, ztop(ys))) for x in np.arange(x0 + 2.0, x1 - 1.5, 3.4)]
    # rounded drift along the back edge
    yr = y1 - 1.6
    lobes.append(cyl_x(yr, ztop(yr) + s - 1.2, 1.4, x0 + 0.4, x1 - 0.4, config.seg(32)))
    lobes = (U(lobes) - W) ^ box(x0 + 0.4, x1 - 0.4, y0 + 0.3, y1 - 0.3, zb, zmax)
    return U([D(W, cuts), snow, lobes])


def _meat(x, y, z_top, L=4.4):
    """Meat haunch hanging by a cord from z_top: bone knuckle and shank over a tapering joint."""
    s = Manifold.sphere(1.0, config.seg(20))
    zk = z_top - 1.2
    return U([rod((x, y, z_top), (x, y, zk), config.r_haft(0.35)),
              s.scale(0.7).translate((x, y, zk - 0.4)),
              rod((x, y, zk - 0.4), (x, y, zk - 1.8), fdm_pick(0.5, 0.6)),
              Manifold.batch_hull([s.scale((0.9, 0.8, 0.9)).translate((x, y, zk - 1.9)),
                                   s.scale((1.6, 1.3, 1.5)).translate((x, y, zk - L + 0.2))])])


def _pelt_v(xc, y_back, zc, a, b, rng):
    """Pelt hung flat on a wall whose face is at y_back (pelt in the XZ plane, standing out toward -Y):
    half-width a, half-height b."""
    return fur(-a, a, -b, b, 0.0, rng).rotate((90, 0, 0)).translate((xc, y_back, zc))


def _pelt_x(xc, yc, zc, a, b, rng):
    """Pelt hanging in the YZ plane centred on x = xc: half-width a along Y, half-height b."""
    t = fdm_pick(1.0, 1.3)
    return fur(-a, a, -b, b, 0.0, rng).rotate((90, 0, 0)).rotate((0, 0, 90)).translate((xc - t / 2, yc, zc))


def _ring(x, y, z, R, r):
    """Torus of radius R (tube r) standing in the XZ plane, centred at (x, y, z)."""
    t = Manifold.revolve(CrossSection.circle(r, config.seg(12)).translate((R, 0)), config.seg(32))
    return t.rotate((90, 0, 0)).translate((x, y, z))


# ================================================================== #198 Smokehouse
S_W, S_D, S_HW = 28.0, 16.0, 15.0
S_CX, S_CY = -7.0, 1.0
S_HX = 2.0               # hearth and smoke hole x (cabin-local)


# ------------------------------------------------------------------ detail pass (smokehouse yard)
def _s_block(x, y):
    """Chopping block by the woodpile with a hatchet stuck in its top and two split billets beside it."""
    zt = SP + 2.8
    parts = [cyl(x, y, SP - 0.3, 1.7, 3.1, config.seg(20))]
    parts.append(rod((x + 0.2, y, zt + 0.5), (x - 1.8, y - 0.6, zt + 3.4), config.r_haft(0.45), config.seg(10)))
    hb = fdm_pick(0.6, 1.0)
    parts.append(Manifold.batch_hull([box(x - 0.4, x + 0.8, y - hb / 2, y + hb / 2, zt - 0.4, zt + 0.9),
                                      box(x + 1.4, x + 1.6, y - hb / 2, y + hb / 2, zt - 0.8, zt + 1.3)]))
    for k, (dx, a) in enumerate(((2.6, 20.0), (3.4, -35.0))):
        bil = cyl_x(0, 0.8, 0.9, -1.6, 1.6, 12) ^ box(-2, 2, -1, 1, 0.1, 2)
        parts.append(bil.rotate((0, 0, a)).translate((x + dx, y - 0.6 - k * 0.6, SP - 0.4)))
    return U(parts)


def _snowshoes(x, y_wall):
    """A pair of snowshoes leaning on a wall (face at y = y_wall, shoes on its +y side): oval frames with
    a cross bar and a solid webbing panel."""
    parts = []
    t = fdm_pick(0.7, 1.0)
    for k, dx in enumerate((-1.9, 1.9)):
        fr = Manifold.sphere(1.0, config.seg(24)).scale((1.7, t / 2 + 0.2, 4.2))
        web = fr.scale((0.85, 1.0, 0.9))
        shoe = U([fr - web.scale((1, 3, 1)), web.scale((1, 0.7, 1))])
        shoe = shoe ^ box(-3, 3, -2, 2, -4.4, 4.4)
        shoe = shoe.rotate((-12.0, 0, 0)).translate((x + dx, y_wall + 1.3 + 0.2 * k, SP + 3.9))
        parts.append(shoe)
        parts.append(box(x + dx - 1.4, x + dx + 1.4, y_wall + 0.6, y_wall + 1.9, SP + 2.0, SP + 2.6))   # toe bar
    return U(parts)


def _smoke_base(rng):
    w, d, hw = S_W, S_D, S_HW
    fz = 0.8
    walls = log_walls(w, d, hw)
    du, dw, dh = -6.0, 6.0, 12.0
    cut = on_face(box(du - dw / 2, du + dw / 2, -4, T + 3, fz, dh), "front", w, d)
    lintel = on_face(cyl_x(-0.4, dh + 0.9, 1.1, du - dw / 2 - 1.5, du + dw / 2 + 1.5, config.seg(20)), "front", w, d)
    jambs = [on_face(box(du + s * (dw / 2 + 0.5) - 0.6, du + s * (dw / 2 + 0.5) + 0.6, -1.3, 0.5, 0, dh), "front", w, d)
             for s in (-1, 1)]
    leaf = on_face(door_leaf(du + dw / 2 + 1.2, du + dw / 2 + 1.2 + dw, fz, dh - 0.3).translate((0, -0.8, 0)), "front", w, d)
    walls = D(U([walls, lintel] + jambs), [cut])
    inner = [plank_floor(w, d, fz), _hearth(S_HX, 0.0, 2.6, 7, pot=False).translate((0, 0, fz))]
    zp = hw - 4.5
    pr = config.r_haft(0.5)
    for py in (-3.0, 3.0):
        inner.append(cyl_x(py, zp, pr, -w / 2 + 0.8, w / 2 - 0.8, config.seg(16)))
    ix = w / 2 - T
    for k, x in enumerate(np.arange(-ix + 1.6, ix - 1.0, 2.4)):
        for j, py in enumerate((-3.0, 3.0)):
            if (k + j) % 3 == 1:
                inner.append(_meat(float(x), py, zp, L=4.4))
            else:
                inner.append(_fish(float(x), py, zp, L=3.6, rot=0.0))
    hut = U([walls, leaf] + inner).translate((S_CX, S_CY, SP - 0.3))
    # firewood stack beside the hut, snow on top
    stack = log_stack_x(10.5, 23.5, -9.5, rng, r=1.5, rows=((0, 5), (1, 4), (2, 3))).translate((0, 0, SP - 0.4))
    zs = SP - 0.4 + 1.5 + 2 * 2.2 + 1.5
    caps = [snow_cap(17.0, -3.0, zs - 0.9, 5.6, 3.6, 1.1), _drift(17.0, 6.0, SP - 0.1, 4.5, 1.6, 1.4, 0.0)]
    drifts = [_drift(S_CX + 4.0, S_CY + S_D / 2 + 1.8, SP - 0.1, 6.0, 1.8, 2.0, 0.0),
              _drift(S_CX - S_W / 2 - 1.2, S_CY + 3.0, SP - 0.1, 3.5, 1.4, 1.6, 90.0)]
    keep = U([box(S_CX - S_W / 2 - 2.5, S_CX + S_W / 2 + 2.5, S_CY - S_D / 2 - 6.0, S_CY + S_D / 2 + 3.0, 0, 60),
              box(9.0, 25.0, -11.0, 9.0, 0, 60)])
    plate = snow_plate(G, rng, keep, drifts=2, rocks=1, hy=H)
    # detail pass: a basket of fish by the door, a chopping block with a hatchet by the woodpile, snowshoes
    # leaning on the back wall
    yard = [basket(S_CX - 11.6, S_CY - S_D / 2 - 3.0, SP - 0.2, r=2.0, h=2.0, fill=False),
            lying_fish(S_CX - 12.0, S_CY - S_D / 2 - 3.0, SP + 1.6, 40.0, L=3.4),
            lying_fish(S_CX - 11.2, S_CY - S_D / 2 - 2.7, SP + 1.9, -60.0, L=3.2),
            _s_block(3.0, -10.6)]
    if not config.FDM:        # resin only: the frames and webbing are below the FDM minimum
        yard.append(_snowshoes(-12.0, S_CY + S_D / 2))
    return U([plate, hut, stack] + caps + drifts + yard) ^ box(-G, G, -H, H, 0, 200)


def _smoke_roof(rng):
    w, d, hw = S_W, S_D, S_HW
    roof, info = gable_roof(w, d, hw, rng, pitch=45.0, kind="shingle", gable="plank", oe=2.2, og=1.6)
    r_top = info["ridge_top"]
    tp = 1.0
    tv = T / math.cos(math.radians(45.0))
    hx, hy, c = 2.4, 2.4, 1.2
    z_in = r_top - (hy + c) * tp - 0.5
    hole = box(S_HX - hx, S_HX + hx, -hy, hy, hw - 6, r_top + 12)
    curb = box(S_HX - hx - c, S_HX + hx + c, -hy - c, hy + c, z_in, r_top + 3.2) - \
        box(S_HX - hx, S_HX + hx, -hy, hy, z_in - 1, r_top + 13)
    assert z_in > r_top - tv - (hy + c) * tp
    roof = U([D(roof, [hole]), curb])
    roof = snow_pass(roof, rng)                       # snow-cover pass (#139): slopes, ridge and curb top
    sf = fdm_pick(0.9, 1.4)                           # gable_roof eave soffit height
    zs = hw - 2.2 + sf                                # soffit underside (oe = 2.2 at 45 degrees)
    ye, xe = d / 2 + 2.2 - 0.45, w / 2 + 1.6 - 1.0
    for sg in (-1, 1):
        roof = U([roof, icicles((-xe, sg * ye, zs), (xe, sg * ye, zs), rng, z_min=hw - 3.0 + 0.3)])
    return roof.translate((S_CX, S_CY, SP - 0.3))


@make_room(("base", "roof"))
def smokehouse(seed=198):
    rng = np.random.default_rng(seed)
    return {"base": _smoke_base(rng), "roof": _smoke_roof(np.random.default_rng(seed + 1))}


# ================================================================== #199 Trading Post
P_W, P_D, P_HW = 48.0, 24.0, 46.0
P_CY = 8.5                       # cabin centre y: walls y -3.5 .. 20.5
P_Z0 = SP - 0.3                  # wall foot
P_FZ = 2.5                       # floor / porch deck top above the wall foot
P_YF = P_CY - P_D / 2            # front wall outer face
P_SLOPE, P_TF = 10.0, 4.6         # front edge thick enough over the FDM pin-socket cones
P_RY0, P_RY1 = -24.6, P_YF - 1.2    # porch roof front / back edges
P_PX = (-21.5, -9.0, 9.0, 21.5)  # porch post x
P_PY = -21.5                     # posts 3.1 mm in from the porch-roof front edge (socket wall >= 1.6 mm)


def _p_zb():
    """Porch-roof underside (world z): its back top edge sits 1.6 mm under the cabin eave."""
    top = P_Z0 + P_HW - 1.6
    return top - P_TF - (P_RY1 - P_RY0) * math.tan(math.radians(P_SLOPE))


def _tp_base(rng):
    w, d, hw = P_W, P_D, P_HW
    walls = log_walls(w, d, hw, r=1.5, pitch=2.9, ext=3.2)
    dw, dh = 12.0, P_FZ + 30.0
    cuts = [on_face(box(-dw / 2, dw / 2, -4, T + 3, P_FZ, dh), "front", w, d)]
    for face in ("left", "right"):
        cuts.append(on_face(box(-3.5, 3.5, -4, T + 3, 17.0, 24.0), face, w, d))
    adds = [on_face(cyl_x(-0.6, dh + 1.1, 1.3, -dw / 2 - 2.0, dw / 2 + 2.0, config.seg(20)), "front", w, d)]
    adds += [on_face(box(s * (dw / 2 + 0.6) - 0.7, s * (dw / 2 + 0.6) + 0.7, -1.6, 0.5, 0, dh), "front", w, d) for s in (-1, 1)]
    for face in ("left", "right"):
        adds.append(on_face(box(-4.6, 4.6, -1.8, 0.5, 15.8, 17.0), face, w, d))         # sills
        adds.append(on_face(box(-4.6, 4.6, -1.6, 0.5, 24.0, 25.2), face, w, d))         # heads
    walls = D(U([walls] + adds), cuts)
    leaf = on_face(door_leaf(dw / 2 + 1.4, dw / 2 + 1.4 + dw, P_FZ, dh - 0.4).translate((0, -1.0, 0)), "front", w, d)
    inner = [plank_floor(w, d, P_FZ)]
    zf = P_FZ
    counter = box(-16.0, 6.0, 1.5, 4.0, zf - 0.1, zf + 9.0)
    if not config.FDM:
        counter = D(counter, [box(x - 0.17, x + 0.17, 1.2, 1.8, zf, zf + 8.4) for x in np.arange(-13.4, 6.0, 2.6)])
    inner += [counter, box(-16.6, 6.6, 1.0, 4.6, zf + 9.0, zf + 10.0)]
    inner.append(fur(-13.0, -5.0, 1.4, 4.2, zf + 9.9, rng))
    inner.append(fur(-12.0, -6.0, 1.6, 4.0, zf + 9.9 + fdm_pick(1.0, 1.3), rng))
    for bx, by in ((-19.0, 7.5), (-18.5, 2.6)):
        inner.append(cyl(bx, by, zf - 0.1, 2.2, 6.0, config.seg(32)))
        inner.append(cyl(bx, by, zf + 1.2, 2.45, fdm_min(0.8, 1.0), config.seg(32)))
        inner.append(cyl(bx, by, zf + 4.0, 2.45, fdm_min(0.8, 1.0), config.seg(32)))
    inner.append(_bundle(15.0, 6.0, zf, 3.6, 2.0, 1.8, 20.0, (-0.45, 0.0, 0.45)))
    inner += _tp_fittings(zf, rng)
    cabin = U([walls, leaf] + inner).translate((0, P_CY, P_Z0))
    # pelts nailed to the front wall
    yb = P_YF - 0.9
    pelts = [_pelt_v(-15.0, yb, P_Z0 + 20.0, 3.5, 4.8, rng), _pelt_v(17.5, yb, P_Z0 + 19.0, 3.2, 4.4, rng)]
    # porch deck, step and posts
    zd = P_Z0 + P_FZ
    deck = box(-24.0, 24.0, P_RY0, P_YF + 0.5, P_Z0, zd)
    if not config.FDM:
        deck = D(deck, [box(-24.5, 24.5, y - 0.17, y + 0.17, zd - 0.3, zd + 0.1) for y in np.arange(P_RY0 + 2.6, P_YF - 0.5, 2.6)])
    step = box(-6.0, 6.0, -25.3, P_RY0 + 0.2, P_Z0, P_Z0 + 1.3)
    zb = _p_zb()
    posts = [round_pile(x, P_PY, zd - 0.5, zb, 1.4, rng, pin=True) for x in P_PX]
    ledger = cyl_x(P_YF - 1.8, zb - 1.1, 1.1, -22.5, 22.5, config.seg(20))
    # fur display poles from the outer posts back to the wall, hung with pelts
    zr = zd + 23.0
    show = []
    pr = config.r_haft(0.6)
    for sx in (-1, 1):
        x = sx * P_PX[-1]
        show.append(rod((x, P_PY, zr), (x, P_YF - 0.6, zr), pr, config.seg(16)))
        for yc, b in ((-18.6, 4.8), (-13.4, 4.2), (-8.2, 4.6)):
            show.append(_pelt_x(x, yc, zr - b + 0.6, 2.2, b, rng))
    # crate of folded furs at the front right
    crate = box(12.5, 18.5, -17.0, -12.0, zd - 0.1, zd + 4.0)
    if not config.FDM:
        crate = D(crate, [box(12.4, 18.6, -17.1, -11.9, z - 0.17, z + 0.17) - box(12.8, 18.2, -16.7, -12.3, z - 1, z + 1)
                          for z in (zd + 1.4, zd + 2.7)])
    show += [crate, fur(12.8, 18.2, -16.7, -12.3, zd + 3.9, rng), fur(13.2, 17.8, -16.4, -12.6, zd + 3.9 + fdm_pick(1.0, 1.3), rng)]
    # hanging sign on a bracket from the post at x = 9
    za = zb - 3.0
    sign = [rod((9.0, P_PY, za), (17.5, P_PY, za), 0.6, config.seg(16)),
            rod((9.6, P_PY, za - 5.0), (13.5, P_PY, za - 0.3), config.r_haft(0.5), config.seg(12)),
            hanging_sign(11.0, 16.5, P_PY, za - 10.5, za - 4.5)]
    for x in (12.0, 15.5):
        sign.append(rod((x, P_PY, za - 4.8), (x, P_PY, za), fdm_pick(0.45, 0.55), config.seg(10)))
    # snow
    snow = [snow_cap(sx * 23.0, P_RY0 + 1.6, zd - 0.1, 2.0, 1.6, 0.8) for sx in (-1, 1)]
    snow += [_drift(-26.5, P_CY + 4.0, SP - 0.1, 5.0, 1.8, 2.4, 90.0), _drift(27.0, P_CY - 2.0, SP - 0.1, 5.5, 1.6, 2.2, 90.0),
             _drift(6.0, P_CY + P_D / 2 + 3.0, SP - 0.1, 9.0, 1.6, 2.6, 0.0)]
    keep = U([box(-29.0, 29.0, P_RY0 - 1.5, P_CY + P_D / 2 + 5.0, 0, 80)])
    plate = snow_plate(1.5 * G, rng, keep, drifts=3, rocks=3, hy=G)
    base = U([plate, cabin, deck, step, ledger] + pelts + posts + show + sign + snow)
    return base ^ box(-1.5 * G, 1.5 * G, -G, G, 0, 200)


TP_YB, TP_XR = 9.6, 21.6        # cabin-local inner faces of the back and east log walls (round logs)


def _tp_fittings(zf, rng):
    """Cabin-local fittings: two shelves of trade goods on the back wall, a balance scale on the
    counter, a mounted pair of antlers over the shelves and a pair of snowshoes on the east wall.
    Wall-mounted parts reach 0.5 mm into the round logs."""
    out = []
    yw = TP_YB + 0.5
    bt = fdm_pick(0.9, 1.2)
    for z in (zf + 14.0, zf + 20.0):
        out.append(box(-14.0, 2.0, yw - 3.0, yw, z, z + bt))
        out.append(Manifold.batch_hull([box(-13.5, 1.5, yw - 0.01, yw, z - 2.0, z + 0.01),
                                        box(-13.5, 1.5, yw - 2.0, yw, z - 0.01, z + 0.01)]))   # 45-degree cleat
    zs = zf + 14.0 + bt
    for x in (-12.6, -10.6, -8.6):                                             # jars
        out += [cyl(x, yw - 1.5, zs - 0.05, 0.8, 1.8, config.seg(16)), cyl(x, yw - 1.5, zs + 1.7, 0.5, 0.5, config.seg(12))]
    out += [box(-6.6, -2.6, yw - 2.8, yw - 0.4, zs - 0.01, zs + 1.0 + 0.9 * k) for k in range(1)]  # folded blankets
    out.append(box(-6.3, -2.9, yw - 2.6, yw - 0.6, zs + 0.99, zs + 1.9))
    zs2 = zf + 20.0 + bt
    nr = fdm_pick(0.3, 0.45)
    for x in np.arange(-12.8, 1.0, 1.9):                                       # bottles
        out += [cyl(x, yw - 1.4, zs2 - 0.05, 0.65, 1.9, config.seg(14)), cyl(x, yw - 1.4, zs2 + 1.8, nr, 0.9, config.seg(10))]
    # balance scale on the counter (top at zf + 10)
    zc = zf + 10.0
    sp = fdm_pick(0.5, 0.65)
    out += [cyl(2.6, 2.8, zc - 0.01, 1.0, fdm_pick(0.4, 0.8), config.seg(20)), cyl(2.6, 2.8, zc + 0.3, sp, 3.6, config.seg(12)),
            box(0.2, 5.0, 2.8 - 0.4 - fdm_pick(0, 0.15), 2.8 + 0.4 + fdm_pick(0, 0.15), zc + 3.8, zc + 3.8 + fdm_pick(0.6, 1.0)),
            cyl(0.6, 2.8, zc - 0.01, 1.1, fdm_pick(0.6, 0.9), config.seg(20)), cyl(4.6, 2.8, zc - 0.01, 1.1, fdm_pick(0.6, 0.9), config.seg(20))]
    # antlers over the shelves: a skull plate and two branching beams
    za = zf + 28.0
    ar = config.r_haft(0.55)
    out.append(Manifold.batch_hull([box(-7.2, -4.8, yw - 1.4, yw, za - 1.6, za + 1.0), box(-6.6, -5.4, yw - 1.0, yw, za - 3.2, za - 3.1)]))
    for s_ in (-1, 1):
        x0 = -6.0 + s_ * 1.0
        p1 = (-6.0 + s_ * 4.2, yw - 1.6, za + 2.8)
        p2 = (-6.0 + s_ * 6.0, yw - 1.2, za + 6.4)
        out += [rod((x0, yw - 0.8, za + 0.6), p1, ar, config.seg(10)), rod(p1, p2, ar, config.seg(10)),
                rod(p1, (-6.0 + s_ * 3.4, yw - 2.6, za + 5.2), ar, config.seg(10)),
                rod(((p1[0] + p2[0]) / 2, yw - 1.4, (p1[2] + p2[2]) / 2), (-6.0 + s_ * 7.4, yw - 1.0, za + 4.6), ar, config.seg(10))]
    # snowshoes hung on the east wall: flat ovals with a cross bar each, on a peg
    xw = TP_XR + 0.5
    st = fdm_pick(0.9, 1.2)
    for y in (5.0, 7.6):
        shoe = Manifold.cylinder(st, 1.0, 1.0, config.seg(24)).scale((1.0, 1.1, 1.0)).rotate((0, 90, 0))
        shoe = shoe.scale((1.0, 1.0, 3.6)).translate((xw - st, y, zf + 17.0))
        out.append(shoe)
    out.append(box(xw - 2.4, xw, 5.8, 6.8, zf + 20.4, zf + 21.2))                 # peg
    return out


@make_room(("base", "porch_roof"), ("porch_roof", "roof"))
def trading_post(seed=199):
    rng = np.random.default_rng(seed)
    base = _tp_base(rng)
    roof, _ = snow_roof(P_W, P_D, P_HW, np.random.default_rng(seed + 1), pitch=40.0, oe=2.4, og=2.0, cover=0.6)
    roof = roof.translate((0, P_CY, P_Z0))
    porch = wedge_roof(-24.5, 24.5, P_RY0, P_RY1, _p_zb(), P_TF, P_SLOPE, [(x, P_PY) for x in P_PX],
                       np.random.default_rng(seed + 2), cover=0.65)
    return {"base": base, "porch_roof": porch, "roof": roof}          # in the order they go on: make_room needs it


# ================================================================== #197 Sled Kennel and Shed
K_X0, K_X1, K_Y0, K_Y1 = -23.4, 14.6, 11.0, 23.4     # kennel row block
K_H = 9.0                                            # kennel wall height above the foot
K_DOORS = (-18.65, -9.15, 0.35, 9.85)
S_X0, S_X1, S_Y0, S_Y1 = -1.5, 23.4, -23.4, 4.5      # shed
S_ZT = SP + 26.0                                     # shed post and wall tops
S_SLOPE, S_TF = 8.0, 4.0


def _kennels(rng):
    z0 = SP - 0.3
    zt = z0 + K_H
    blk = box(K_X0, K_X1, K_Y0, K_Y1, z0, zt)
    cuts = []
    for x in K_DOORS:
        hw_, hr = 2.5, 4.0
        cuts.append(box(x - hw_, x + hw_, K_Y0 - 1, K_Y0 + 7.0, SP + 0.2, SP + hr))
        cuts.append(cyl_y(x, SP + hr, hw_, K_Y0 - 1, K_Y0 + 7.0, config.seg(32)))
    if not config.FDM:
        for x in np.arange(K_X0 + 2.4, K_X1 - 0.5, 2.4):
            cuts.append(box(x - 0.17, x + 0.17, K_Y0 - 0.1, K_Y0 + 0.3, z0, zt + 0.1))
            cuts.append(box(x - 0.17, x + 0.17, K_Y1 - 0.3, K_Y1 + 0.1, z0, zt + 0.1))
    blk = D(blk, cuts)
    adds = []
    for x in K_DOORS[:-1]:
        xm = x + 4.75
        adds.append(box(xm - 0.6, xm + 0.6, K_Y0 - 0.6, K_Y0 + 0.1, z0, zt))           # divider battens
    for xm in (K_X0 + 0.6, K_X1 - 0.6):
        adds.append(box(xm - 0.6, xm + 0.6, K_Y0 - 0.6, K_Y0 + 0.1, z0, zt))
    # gable roof (45 degrees, 45-degree eave undersides) with snow
    ym = (K_Y0 + K_Y1) / 2
    o = 1.2
    e = 1.1
    rise = (K_Y1 - K_Y0) / 2 + o
    prof = [(K_Y0 - o, zt - 0.2), (K_Y0 - o, zt + e), (ym, zt + e + rise), (K_Y1 + o, zt + e), (K_Y1 + o, zt - 0.2),
            (K_Y1, zt - 0.2 - o), (K_Y1, zt - 0.3), (K_Y0, zt - 0.3), (K_Y0, zt - 0.2 - o)]
    R = prism(prof, K_X0 - 0.8, K_X1 + 0.8)
    s = fdm_pick(2.0, 2.3)
    zS = zt + e + 2.2
    snow = (R.translate((0, 0, s)) - R) ^ box(K_X0 - 0.6, K_X1 + 0.6, K_Y0 - 2, K_Y1 + 2, zS, zt + 30)
    sph = Manifold.sphere(1.0, config.seg(16))
    lobes = []
    for sg in (-1, 1):
        ye = ym + sg * (zt + e + rise - zS + s / 2)
        for x in np.arange(K_X0 + 1.5, K_X1 - 1.0, 3.2):
            lobes.append(sph.scale((float(rng.uniform(1.5, 2.2)), 1.2, 1.2)).translate((float(x), ye, zS)))
    lobes = (U(lobes) - R) ^ box(K_X0 - 0.6, K_X1 + 0.6, K_Y0 - o, K_Y1 + o, zt, zt + 30)
    ridge = cyl_x(ym, zt + e + rise + 0.2, 1.8, K_X0 - 0.6, K_X1 + 0.6, config.seg(24))
    bowls = []
    for x, y in ((-18.65, 7.6), (-9.15, 7.9)):
        b = cyl(x, y, SP - 0.2, 1.7, 1.4, config.seg(24), r2=2.0)
        bowls.append(b - cyl(x, y, SP + 0.5, 2.0 - fdm_pick(0.7, 1.0), 2, config.seg(24)))
    return U([blk, R, snow, lobes, ridge] + adds + bowls)


def _sled(rng):
    """Dog sled along X centred on the origin, runners on z = 0: two runners curling up at the front
    (+X), stanchions, a slatted deck, side rails, a back handlebar and a lashed bundle."""
    rr = config.r_haft(0.5)
    parts = []
    zr = rr
    for sy in (-3.0, 3.0):
        pts = [(-8.6, sy, zr), (5.4, sy, zr), (7.3, sy, zr + 0.8), (8.4, sy, zr + 2.6), (8.2, sy, zr + 4.6)]
        for a, b in zip(pts[:-1], pts[1:]):
            parts.append(rod(a, b, rr, config.seg(12)))
            parts.append(Manifold.sphere(rr, config.seg(12)).translate(b))
        for x in (-7.2, -2.6, 2.0, 5.6):
            parts.append(rod((x, sy, zr), (x, sy, 4.9), fdm_pick(0.45, 0.5), config.seg(10)))
        parts.append(rod((-7.8, sy, 4.9), (7.0, sy, 4.9), rr, config.seg(12)))       # side rail
        parts.append(rod((7.0, sy, 4.9), (8.2, sy, zr + 4.6), rr, config.seg(12)))  # rail to runner tip
        parts.append(rod((-7.2, sy, 3.6), (-9.0, sy, 10.0), rr, config.seg(12)))    # handlebar upright
    parts.append(rod((-9.0, -3.6, 10.0), (-9.0, 3.6, 10.0), rr, config.seg(12)))
    st = fdm_min(0.8, 1.1)
    for sy in (-1, 1):                                                      # deck stringers on the stanchions
        parts.append(box(-7.8, 6.0, min(sy * 2.0, sy * 3.0), max(sy * 2.0, sy * 3.0), 2.8, 3.5))
    for x in np.arange(-7.4, 6.2, 1.8):
        parts.append(box(x - 0.6, x + 0.6, -3.4, 3.4, 3.4, 3.4 + st))
    parts.append(_bundle(-0.8, 0.0, 3.4 + st, 4.6, 2.2, 1.8, 0.0, (-0.5, 0.0, 0.5)))
    return U(parts)


def _shed(rng):
    z0 = SP - 0.3
    t = T
    back = _planks(S_X0, S_X1, z0, S_ZT, S_Y1 - t, S_Y1, vertical=True)
    walls = U([back, box(S_X1 - t, S_X1, S_Y0, S_Y1, z0, S_ZT)])
    if not config.FDM:
        walls = D(walls, [box(S_X1 - 0.3, S_X1 + 0.1, y - 0.17, y + 0.17, z0, S_ZT + 0.1) for y in np.arange(S_Y0 + 2.6, S_Y1 - 0.5, 2.6)])
    walls = U([walls, back])
    pins = [(S_X1 - 1.2, S_Y0 + 1.4), (S_X1 - 1.2, S_Y1 - 1.2), (S_X0 + 1.4, S_Y1 - 1.2)]
    adds = [_pin(x, y, S_ZT) for x, y in pins]
    posts = [round_pile(S_X0 + 1.4, S_Y0 + 1.4, SP - 0.4, S_ZT, 1.4, rng, pin=True),
             round_pile((S_X0 + S_X1) / 2, S_Y0 + 1.4, SP - 0.4, S_ZT, 1.4, rng, pin=True),
             round_pile(S_X0 + 1.4, (S_Y0 + S_Y1) / 2, SP - 0.4, S_ZT, 1.4, rng, pin=False)]
    # front beam joining the front posts to the right wall, just under the roof
    beam = box(S_X0 + 0.4, S_X1 - 0.5, S_Y0 + 0.6, S_Y0 + 2.2, S_ZT - 2.0, S_ZT)
    # harness pegs on the inside of the back wall, with harness loops and traces
    yf = S_Y1 - t
    zp = SP + 15.0
    pr = config.r_haft(0.5)
    har = []
    for k, x in enumerate((2.0, 6.5, 11.0, 15.5, 20.0)):
        har.append(rod((x, yf + 0.3, zp), (x, yf - 2.4, zp + 0.5), pr, config.seg(12)))
        har.append(Manifold.sphere(pr * 1.4, config.seg(12)).translate((x, yf - 2.4, zp + 0.5)))
        if k % 2 == 0:
            rt = fdm_pick(0.45, 0.6)
            R = 1.9
            har.append(_ring(x, yf - 1.6, zp - R + 0.2, R, rt))
            hh = fdm_pick(0.35, 0.55)
            har.append(flat_rod((x + 0.8, yf - hh + 0.05, zp - 2.4), (x + 1.4, yf - hh + 0.05, zp - 9.5), 0.6, hh, (0, -1, 0)))
    sled = _sled(rng).translate((11.0, -9.0, SP - 0.1))
    snow = [_drift(S_X0 + 1.4, S_Y0 - 0.6, SP - 0.1, 2.0, 1.4, 1.2, 0.0), _drift((S_X0 + S_X1) / 2, S_Y0 - 0.6, SP - 0.1, 2.0, 1.4, 1.2, 0.0)]
    return U([walls] + adds + posts + [beam] + har + [sled] + snow)


def kennel(seed=197):
    rng = np.random.default_rng(seed)
    keep = U([box(K_X0 - 2.0, K_X1 + 2.0, K_Y0 - 4.5, G, 0, 60), box(S_X0 - 2.0, G, -G, S_Y1 + 1.0, 0, 60),
              box(-19.0, -8.0, -4.0, 4.0, 0, 60)])
    plate = snow_plate(G, rng, keep, drifts=3, rocks=2)
    fish = [lying_fish(-14.5 + dx, dy, SP - 0.05, yaw, 4.6) for dx, dy, yaw in ((-1.5, -0.8, 20.0), (1.4, 0.9, 200.0), (0.2, 2.6, 110.0))]
    base = U([plate, _kennels(rng), _shed(rng)] + fish) ^ box(-G, G, -G, G, 0, 200)
    roof = wedge_roof(S_X0 - 1.4, G - 0.4, S_Y0 - 1.2, S_Y1 + 1.6, S_ZT, S_TF, S_SLOPE,
                      [(S_X0 + 1.4, S_Y0 + 1.4), ((S_X0 + S_X1) / 2, S_Y0 + 1.4), (S_X1 - 1.2, S_Y0 + 1.4),
                       (S_X1 - 1.2, S_Y1 - 1.2), (S_X0 + 1.4, S_Y1 - 1.2)], np.random.default_rng(seed + 1), cover=0.7)
    return {"base": base, "shed_roof": roof}


ARCTIC_LOGS = {
    "arctic_kennel": ("Sled Kennel and Shed", (2, 2), kennel),
    "arctic_smokehouse": ("Smokehouse", (2, 1), smokehouse),
    "arctic_trading_post": ("Trading Post", (3, 2), trading_post),
}

kennel.open_view = (("shed_roof",),)
smokehouse.open_view = (("roof",),)
trading_post.open_view = (("roof", "porch_roof"),)


# /// mesh_viewer
# {"path": "dnd-minis/src/village/arctic_logs.py",
#  "items": [
#   {"id": "village:arctic_kennel", "name": "Sled Kennel and Shed", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/arctic_kennel.jpg", "function": "kennel",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_smokehouse", "name": "Smokehouse", "kind": "building", "grid_w": 2, "grid_h": 1, "preview": "dnd-minis/previews/village/arctic_smokehouse.jpg", "function": "smokehouse",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_trading_post", "name": "Trading Post", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/arctic_trading_post.jpg", "function": "trading_post",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}}
#  ]}
# ///
