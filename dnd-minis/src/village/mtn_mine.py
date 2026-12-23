"""Mountain Stone Town (#167): Mine Entrance (`mtn_mine_entrance`, #170).

A timber-propped adit driven into a rock face, 2x2 squares. Two prints:

    mine  - gravel yard plate and the craggy rock face across the back half (one SDF, with the
            spoil heap at the front-right corner); the adit cut into the rock with three timber
            sets (posts, caps and lagging boards) and a carved rune lintel stone over the mouth;
            a track of sleepers and flat-bottomed rails from the back of the adit to the front
            edge; a small winding headframe over a timber-collared shaft at the front-left, with
            a sheave wheel, rope, hanging kibble bucket and a hand windlass; a pick and an ore
            pile by the mouth
    cart  - a loose mine cart (tapered tub with iron bands, ore load, flanged wheels) that sits on
            the rails and can be pushed in and out of the adit

Frame: front = -Y, x across the face, z up. The rock face stands at about y = 0.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from detailkit.sdf import Box, Displace, Ellipsoid, Noise3, field_from_ops, rot_matrix
from village.mountain import rune_band
from village.vkit import G, D, U, box, rod, cyl, cyl_x, cyl_y

ZG = 3.0                      # yard (ground) top
XA = 8.0                      # adit / track centre line
GA = 8.0                      # track gauge (rail centres)
AW0, AW1 = 9.6, 8.6           # adit half-width at the floor and at the ceiling
AH = 35.0                     # adit ceiling above the ground
YM = -1.6                     # timber set at the mouth (front face of the post)
YB = 17.0                     # back of the adit
HX, HY = -14.5, -13.0         # shaft / headframe centre
SH = 4.2                      # shaft half-width (inside the collar)


def _crag(seed):
    """Stratified rock: horizontal beds, broad bulges, ridged cracks and fine grain, biased outward."""
    n1, n2, n3, n4 = Noise3(3.2, seed), Noise3(4.5, seed + 1), Noise3(0.9, seed + 2), Noise3(9.0, seed + 3)

    def f(X, Y, Z):
        beds = -0.95 * (n1(X * 0.3, Y * 0.3, Z * 1.2) + 1.0) / 2
        bulge = -0.95 * (n4(X, Y, Z * 0.7) + 1.0) / 2
        cracks = 0.5 * np.abs(n2(X, Y * 0.6, Z * 0.5))
        grain = 0.14 * n3(X, Y, Z)
        return beds + bulge + cracks + grain
    return f


def _gravel(seed):
    """Yard surface: coarse pebbly lumps with a fine grit."""
    n1, n2 = Noise3(1.1, seed), Noise3(0.45, seed + 1)
    return lambda X, Y, Z: 0.32 * n1(X, Y, Z) + fdm_pick(0.12, 0.05) * n2(X, Y, Z)


def _spoil(seed):
    """Spoil: tumbled angular rubble on a slumped heap."""
    n1, n2 = Noise3(1.6, seed), Noise3(0.7, seed + 1)
    return lambda X, Y, Z: 0.55 * n1(X, Y, Z) - 0.35 * np.abs(n2(X, Y, Z)) + 0.15


def ground_and_rock(seed):
    """Yard plate, rock face and spoil heap as one SDF mesh, clipped to the 2x2 footprint."""
    rng = np.random.default_rng(seed)
    crag, grav, spoil = _crag(seed), _gravel(seed + 10), _spoil(seed + 20)
    A = 2.1
    E = G - 0.6
    top = 50.0
    ops = [("add", Displace(Box((0, 0, (ZG - 0.3) / 2), (E + 1, E + 1, (ZG - 0.3) / 2)), grav, 0.5), 0.0),
           ("add", Box((0, 0, 0.6), (E + 1, E + 1, 0.6)), 0.0),
           # rock core, back half; solid backing behind the adit so its walls stay thick
           ("add", Displace(Box((0, 11.6, top / 2), (E - 2.6, 10.6, top / 2), r=2.0), crag, A), 1.5),
           ("add", Box((XA, 11.5, (AH + 6) / 2), (AW0 + 3.0, 10.0, (AH + 6) / 2)), 0.0)]
    for k in range(5):  # skyline crags
        x = -16.0 + k * 8.0 + rng.uniform(-2.0, 2.0)
        ops.append(("add", Displace(Ellipsoid((x, rng.uniform(9.0, 13.0), top - 1.0),
                                              (rng.uniform(5.0, 6.5), rng.uniform(5.5, 7.5), rng.uniform(5.0, 8.0)),
                                              rot_matrix(rng.uniform(-12, 12), rng.uniform(-15, 15), 0)), crag, A), 2.0))
    # buttress of rock left of the mouth, stepping down to the yard
    ops.append(("add", Displace(Ellipsoid((-12.0, 1.5, 14.0), (11.0, 5.0, 16.0)), crag, A), 2.5))
    ops.append(("add", Displace(Ellipsoid((20.0, 2.5, 18.0), (3.5, 4.5, 18.0)), crag, A), 2.0))
    # boulders at the foot of the face
    for c, r in (((-20.0, -1.5, 2.0), (3.0, 2.6, 3.4)), ((-3.5, -2.2, 2.0), (2.6, 2.0, 2.6)), ((19.5, -3.0, 2.2), (2.6, 2.4, 3.0))):
        ops.append(("add", Displace(Ellipsoid(c, r, rot_matrix(0, 0, rng.uniform(-30, 30))), crag, A), 1.0))
    # spoil heap at the front-right corner: a long slumped tip with a lobe running off the front
    ops.append(("add", Displace(Ellipsoid((19.8, -12.5, ZG - 1.0), (4.8, 8.0, 8.5), rot_matrix(0, 0, 12)), spoil, 0.8), 2.0))
    ops.append(("add", Displace(Ellipsoid((19.8, -19.5, ZG - 1.5), (4.4, 3.6, 5.0)), spoil, 0.8), 2.0))
    m = field_from_ops(ops, config.vox(0.3), pad=0.8).to_manifold()
    return m ^ box(-E, E, -E, E, 0.0, 200.0)


def adit_cut():
    """The adit: a trapezoid tunnel, slightly wider at the floor, from in front of the face to YB."""
    return Manifold.batch_hull([box(XA - AW0, XA + AW0, -12.0, YB, ZG + 0.1, ZG + 0.2),
                                box(XA - AW1, XA + AW1, -12.0, YB, ZG + AH - 0.1, ZG + AH)])


# ------------------------------------------------------------------ timbering
def _post(x0, x1, xt0, xt1, y0, y1, z0, z1):
    """Squared timber post, leaning in (bottom x0..x1, top xt0..xt1), with adze facets on resin."""
    p = Manifold.batch_hull([box(x0, x1, y0, y1, z0, z0 + 0.01), box(xt0, xt1, y0, y1, z1 - 0.01, z1)])
    if not config.FDM:
        xc = (x0 + x1 + xt0 + xt1) / 4
        p = p - U([box(xc - 3, xc + 3, y0 - 0.25, y0 + 0.12, z, z + 0.25).rotate((0, 0, 0)) for z in np.arange(z0 + 4.0, z1 - 3, 7.3)])
    return p


def timber_set(y0, rng, mouth=False):
    """Two leaning posts, a cap beam let into the rock, and wedges; mouth=True adds sill blocks."""
    t = 2.3 if mouth else 2.0
    y1 = y0 + t
    z1 = ZG + 31.0
    zc = z1 + (2.8 if mouth else 2.4)
    hw0, hw1 = AW0 - 0.6, AW1 - 0.5
    posts = [_post(XA - hw0, XA - hw0 + t, XA - hw1, XA - hw1 + t, y0, y1, ZG - 0.3, z1),
             _post(XA + hw0 - t, XA + hw0, XA + hw1 - t, XA + hw1, y0, y1, ZG - 0.3, z1)]
    cap = box(XA - AW1 - 2.0, XA + AW1 + 2.0, y0 - 0.1, y1 + 0.1, z1, zc)
    if not config.FDM:  # checks cut into the cap ends over the posts
        cap = cap - U([box(XA + s * (hw1 - t / 2) - 0.2, XA + s * (hw1 - t / 2) + 0.2, y0 - 0.5, y0 + 0.2, z1 - 1, zc - 1.0)
                       for s in (-1, 1)])
    wedges = [Manifold.batch_hull([box(XA + s * hw1 - 0.5, XA + s * hw1 + 0.5, y0 + 0.3, y1 - 0.3, zc, zc + 0.01),
                                   box(XA + s * hw1 - 0.3, XA + s * hw1 + 0.3, y0 + 0.3, y1 - 0.3, ZG + AH - 0.1, ZG + AH + 0.5)])
              for s in (-1, 1)]
    out = posts + [cap] + wedges
    if mouth:  # footing blocks under the posts
        out += [box(XA + s * (hw0 - t / 2) - 2.0, XA + s * (hw0 - t / 2) + 2.0, y0 - 0.8, y1 + 0.8, ZG - 0.5, ZG + 1.2)
                for s in (-1, 1)]
    return U(out), zc


def lagging(y0, y1, zc, rng):
    """Boards laid across the caps along the tunnel, packing the roof."""
    bw = 2.0
    out = []
    for x in np.arange(XA - AW1 + 0.2, XA + AW1 - bw, bw + 0.35):
        th = fdm_min(rng.uniform(0.9, 1.3), 1.25)
        ya, yb = y0 - rng.uniform(0, 0.8), y1 + rng.uniform(0, 0.8)
        out.append(box(x, x + bw, ya, yb, zc - 0.05, zc + th))
    return U(out) ^ adit_cut()


def lintel_stone():
    """Dressed stone set in the face over the mouth, with an incised chevron rune band."""
    zs = ZG + AH + 1.0
    x0, x1 = XA - 9.5, XA + 9.5
    s = Manifold.batch_hull([box(x0, x1, -1.0, 6.0, zs, zs + 5.0), box(x0 + 0.6, x1 - 0.6, -1.8, 6.0, zs + 0.6, zs + 4.4)])
    if config.FDM:
        return D(s, [box(x, x + 1.6, -2.5, -1.2, zs + 1.4, zs + 3.6) for x in np.arange(x0 + 1.6, x1 - 2.6, 3.0)])
    return D(s, [rune_band(x0 + 1.0, x1 - 1.0, zs + 0.6, zs + 4.4, -1.8, pitch=2.8)])


# ------------------------------------------------------------------ track
def rail(x, y0, y1, z0):
    """Flat-bottomed rail along Y: foot, web and head."""
    web = box(x - fdm_min(0.3, 0.5), x + fdm_min(0.3, 0.5), y0, y1, z0 - 0.3, z0 + 1.2)
    head = box(x - 0.5, x + 0.5, y0, y1, z0 + 1.0, z0 + 1.6)
    if config.FDM:
        return U([web, head])
    return U([box(x - 0.8, x + 0.8, y0, y1, z0 - 0.3, z0 + 0.4), web, head])


Z_SL = ZG + 0.9               # sleeper top
Z_RAIL = Z_SL + 1.6           # rail top


def track(rng):
    y0, y1 = -G + 0.7, YB - 0.6
    sleepers = []
    for y in np.arange(y0 + 1.2, y1 - 1.0, 3.6):
        dx, dy = rng.uniform(-0.4, 0.4), rng.uniform(-0.25, 0.25)
        sl = box(-6.2, 6.2, -0.95, 0.95, 1.5, Z_SL)
        if not config.FDM:
            sl = sl - box(-7, 7, -0.1, 0.1, Z_SL - 0.25, Z_SL + 1)
        sleepers.append(sl.rotate((0, 0, rng.uniform(-3, 3))).translate((XA + dx, y + dy, 0)))
    # ballast shoulder between the rails
    ballast = box(XA - 5.0, XA + 5.0, y0, y1, 1.5, ZG + 0.3)
    rails = [rail(XA + s * GA / 2, y0, y1, Z_SL - 0.05) for s in (-1, 1)]
    stop = [box(XA - 5.4, XA + 5.4, y1 - 2.0, y1, Z_SL - 0.05, Z_SL + 3.6),               # buffer beam at the face
            box(XA - 5.4, XA + 5.4, y0, y0 + 1.6, Z_SL - 0.05, Z_SL + 2.2)]                # end stop at the yard edge
    return U(sleepers + [ballast] + rails + stop)


# ------------------------------------------------------------------ cart (loose piece)
def mine_cart(y, rng):
    """Mine cart sitting on the rails at y: tapered plank tub with iron straps and a rim band,
    a heaped ore load, axle boxes and four flanged wheels."""
    rw = 2.3                                    # wheel radius
    zc = Z_RAIL + rw                            # axle height
    zb = zc + 1.2                               # tub bottom
    L0, L1, W0, W1, H = 5.0, 6.4, 4.6, 6.0, 7.0  # half-lengths / half-widths at bottom and top
    tub = Manifold.batch_hull([box(XA - W0, XA + W0, y - L0, y + L0, zb, zb + 0.01),
                               box(XA - W1, XA + W1, y - L1, y + L1, zb + H - 0.01, zb + H)])
    wt = fdm_min(1.1, 1.3)
    inner = Manifold.batch_hull([box(XA - W0 + wt, XA + W0 - wt, y - L0 + wt, y + L0 - wt, zb + 1.2, zb + 1.21),
                                 box(XA - W1 + wt, XA + W1 - wt, y - L1 + wt, y + L1 - wt, zb + H + 0.5, zb + H + 0.51)])
    tub = tub - inner
    # iron rim band and corner straps
    bp = fdm_pick(0.35, 0.4)
    band = box(XA - W1 - bp, XA + W1 + bp, y - L1 - bp, y + L1 + bp, zb + H - 1.2, zb + H) - \
        box(XA - W1 + wt, XA + W1 - wt, y - L1 + wt, y + L1 - wt, zb, zb + H + 1)
    sp = fdm_pick(0.45, 0.6)
    straps = []
    for sx in (-1, 1):
        for oy in (-L0 + 1.6, L0 - 1.6):
            ot = oy * L1 / L0
            xs = [(XA + sx * (W - 1.0), XA + sx * (W + sp)) for W in (W0, W1)]
            straps.append(Manifold.batch_hull([
                box(min(xs[0]), max(xs[0]), y + oy - 0.7, y + oy + 0.7, zb, zb + 0.01),
                box(min(xs[1]), max(xs[1]), y + ot - 0.7, y + ot + 0.7, zb + H - 0.01, zb + H)]) - inner)
    # heaped ore load
    lumpy = Noise3(1.3, 17)
    ore = lambda X, Y, Z: 0.45 * lumpy(X, Y, Z)
    ops = [("add", Displace(Box((XA, y, zb + H - 2.0), (W1 - 0.4, L1 - 0.4, 1.4)), ore, 0.5), 0.0)]
    for k in range(9):
        c = (XA + rng.uniform(-W1 + 2.2, W1 - 2.2), y + rng.uniform(-L1 + 2.4, L1 - 2.4), zb + H - 0.4 + rng.uniform(0, 1.0))
        ops.append(("add", Displace(Ellipsoid(c, (rng.uniform(1.4, 2.2), rng.uniform(1.4, 2.2), rng.uniform(1.0, 1.6)),
                                              rot_matrix(0, 0, rng.uniform(0, 90))), ore, 0.5), 0.8))
    heap = field_from_ops(ops, config.vox(0.18), pad=0.6).to_manifold()
    load = U([heap ^ (inner + box(XA - 20, XA + 20, y - 20, y + 20, zb + H - 0.2, zb + H + 6)),
              inner ^ box(XA - 20, XA + 20, y - 20, y + 20, zb, zb + H - 1.6)])
    load = load ^ box(XA - W1 + wt - 0.2, XA + W1 - wt + 0.2, y - L1 + wt - 0.2, y + L1 - wt + 0.2, zb, zb + H + 3.5)
    # underframe: two longitudinal sills, axle boxes, axles and flanged wheels
    under = [box(XA + s * 3.0 - 0.9, XA + s * 3.0 + 0.9, y - L0 - 0.8, y + L0 + 0.8, zc + 0.2, zb + 0.1) for s in (-1, 1)]
    wheels = []
    for ay in (y - 3.0, y + 3.0):
        under.append(cyl_x(ay, zc, fdm_pick(0.6, 0.7), XA - GA / 2 - 0.6, XA + GA / 2 + 0.6, config.seg(24)))
        for s in (-1, 1):
            xr = XA + s * GA / 2
            tread = cyl_x(ay, zc, rw, xr - 0.6, xr + 0.6, config.seg(40))
            fw = fdm_pick(0.8, 1.15)
            flange = cyl_x(ay, zc, rw + 0.6, min(xr - s * 0.6, xr - s * (0.6 + fw)), max(xr - s * 0.6, xr - s * (0.6 + fw)), config.seg(40))
            hub = cyl_x(ay, zc, 0.95, min(xr, xr + s * 1.2), max(xr, xr + s * 1.2), config.seg(24))
            wheels += [tread, flange, hub]
            under.append(box(XA + s * 3.0 - 0.9, XA + s * 3.0 + 0.9, ay - 1.0, ay + 1.0, zc - 0.6, zc + 0.4))  # axle box
    # end headstocks across the sills, with couplings
    cpl = [box(XA - 4.2, XA + 4.2, y + s * (L0 + 0.8) - 1.2 * (s > 0), y + s * (L0 + 0.8) + 1.2 * (s < 0), zc + 0.2, zb + 0.1)
           for s in (-1, 1)]
    cpl += [box(XA - 1.1, XA + 1.1, y + L0 + 0.4, y + L0 + 2.0, zc + 0.2, zc + 1.8),
            box(XA - 1.1, XA + 1.1, y - L0 - 2.0, y - L0 - 0.4, zc + 0.2, zc + 1.8)]
    return U([tub, band, load] + straps + under + wheels + cpl)


# ------------------------------------------------------------------ headframe, shaft and windlass
ZT = ZG + 30.0                # headframe top
DX, DZ = -3.0, ZG + 6.0       # windlass drum (axis along Y)


def shaft_collar(rng):
    """Two courses of squared timbers round the shaft, laid log-cabin style with crossed ends."""
    o = SH + 2.0
    out = []
    for c in range(2):
        z0 = ZG - 0.4 + c * 1.9
        if c % 2 == 0:
            out += [box(HX - o - 0.8, HX + o + 0.8, HY + s * (SH + 1.0) - 1.0, HY + s * (SH + 1.0) + 1.0, z0, z0 + 2.0) for s in (-1, 1)]
        else:
            out += [box(HX + s * (SH + 1.0) - 1.0, HX + s * (SH + 1.0) + 1.0, HY - o - 0.8, HY + o + 0.8, z0, z0 + 2.0) for s in (-1, 1)]
    return U(out)


def headframe(rng):
    """Four legs leaning in from the collar corners to a cap frame, girts and cross braces, back
    stays to the windlass side, a sheave wheel on top, the rope down the shaft to a kibble bucket
    and back over to the windlass drum."""
    rl = fdm_pick(0.85, 1.0)
    zb = ZG + 3.4
    b, t = SH + 1.0, 2.6
    legs = [rod((HX + sx * b, HY + sy * b, zb - 0.6), (HX + sx * t, HY + sy * t, ZT), rl, 16) for sx in (-1, 1) for sy in (-1, 1)]

    def at(sx, sy, z):  # leg position at height z
        f = (z - zb) / (ZT - zb)
        r = b + (t - b) * f
        return (HX + sx * r, HY + sy * r, z)
    rg = fdm_pick(0.7, 0.85)
    girts = []
    zg = ZG + 17.0
    for sx, sy, ex, ey in ((-1, -1, 1, -1), (-1, 1, 1, 1), (-1, -1, -1, 1), (1, -1, 1, 1)):
        girts.append(rod(at(sx, sy, zg), at(ex, ey, zg), rg, 12))
    # X-braces on the two sides facing along X (front and back faces left open for the bucket)
    for sy in (-1, 1):
        girts.append(rod(at(-1, sy, zb + 1.0), at(1, sy, zg), rg, 12))
        girts.append(rod(at(1, sy, zb + 1.0), at(-1, sy, zg), rg, 12))
    # cap frame: two beams along X carrying the sheave, two short cross beams
    cw = fdm_pick(1.4, 1.5)
    cap = [box(HX - t - 1.6, HX + 7.5, HY + s * t - cw / 2, HY + s * t + cw / 2, ZT - 0.3, ZT + 1.8) for s in (-1, 1)]
    cap += [box(HX + x - cw / 2, HX + x + cw / 2, HY - t - 1.0, HY + t + 1.0, ZT - 0.3, ZT + 1.8) for x in (-t, t)]
    # back stays from the cantilever end down toward the windlass
    stays = [rod((HX + 7.0, HY + s * t, ZT + 0.5), (DX - 3.6, HY + s * 4.4, ZG + 0.2), rl, 16) for s in (-1, 1)]
    stays += [box(DX - 5.2, DX - 2.0, HY + s * 4.4 - 1.2, HY + s * 4.4 + 1.2, ZG - 0.4, ZG + 1.2) for s in (-1, 1)]  # mudsills
    # sheave wheel (plane XZ, axle along Y) between the cap beams; the down-rope falls at x = HX
    R = 3.4
    sx_, sz_ = HX + R, ZT + 1.8 + R - 0.4
    rim_w = 1.0
    sheave = cyl_y(sx_, sz_, R, HY - rim_w / 2, HY + rim_w / 2, config.seg(48)) - cyl_y(sx_, sz_, R - 1.0, HY - 2, HY + 2, config.seg(48))
    groove = cyl_y(sx_, sz_, R + 0.01, HY - 0.2, HY + 0.2, config.seg(48)) - cyl_y(sx_, sz_, R - 0.35, HY - 1, HY + 1, config.seg(48))
    if not config.FDM:
        sheave = sheave - groove
    spokes = [rod((sx_, HY, sz_), (sx_ + (R - 0.6) * math.cos(a), HY, sz_ + (R - 0.6) * math.sin(a)), config.r_haft(0.45), 10)
              for a in np.radians(np.arange(0, 360, 60) + 15)]
    hub = cyl_y(sx_, sz_, 1.0, HY - 1.0, HY + 1.0, config.seg(24))
    axle = cyl_y(sx_, sz_, 0.6, HY - t - 0.6, HY + t + 0.6, config.seg(20))
    bearings = [box(sx_ - 1.1, sx_ + 1.1, HY + s * t - cw / 2, HY + s * t + cw / 2, ZT + 1.7, sz_ + 0.9) for s in (-1, 1)]
    rr = config.r_haft(0.45)
    # rope: down the shaft from the sheave's west side, over the top and down to the drum
    zk = ZG + 9.0
    rope = [rod((HX, HY, sz_), (HX, HY, zk + 6.8), rr, 10),
            rod((sx_, HY, sz_ + R - 0.3), (DX, HY, DZ + 2.4), rr, 10)]
    # kibble: an iron-banded bucket with a bail, hanging over the shaft
    kr = 2.2
    kib = cyl(HX, HY, zk, kr - 0.3, 4.5, config.seg(32), r2=kr)
    kib = kib - cyl(HX, HY, zk + 1.2, kr - 0.3 - fdm_min(0.6, 1.0), 4, config.seg(32), r2=kr - fdm_min(0.6, 1.0))
    kb = [cyl(HX, HY, z, kr + 0.15 - 0.3 * (z == zk + 0.3), fdm_min(0.6, 1.0), config.seg(32)) for z in (zk + 0.3, zk + 3.6)]
    bail = [rod((HX - kr + 0.1, HY, zk + 4.4), (HX, HY, zk + 7.0), rr, 10), rod((HX + kr - 0.1, HY, zk + 4.4), (HX, HY, zk + 7.0), rr, 10)]
    return U(legs + girts + cap + stays + bearings + spokes + rope + kb + bail + [sheave, hub, axle, kib])


def windlass():
    """Hand windlass: two A-frame trestles, a drum with a rope wrap and a crank on the front end."""
    out = []
    rl = fdm_pick(0.75, 0.9)
    for s in (-1, 1):
        y = HY + s * 4.6
        out.append(rod((DX - 2.6, y, ZG - 0.2), (DX, y, DZ + 0.4), rl, 12))
        out.append(rod((DX + 2.6, y, ZG - 0.2), (DX, y, DZ + 0.4), rl, 12))
        out.append(box(DX - 3.4, DX + 3.4, y - 0.9, y + 0.9, ZG - 0.4, ZG + 1.0))
        out.append(box(DX - 1.0, DX + 1.0, y - 0.8, y + 0.8, DZ - 1.0, DZ + 1.2))
    drum = cyl_y(DX, DZ, 1.9, HY - 3.6, HY + 3.6, config.seg(32))
    fh = fdm_pick(0.4, 0.55)
    flanges = [cyl_y(DX, DZ, 2.6, y - fh, y + fh, config.seg(32)) for y in (HY - 3.4, HY + 3.4)]
    wraps = [] if config.FDM else [cyl_y(DX, DZ, 2.15, y - 0.25, y + 0.25, config.seg(32)) for y in np.arange(HY - 2.6, HY + 2.8, 0.7)]
    shaft = cyl_y(DX, DZ, 0.6, HY - 6.8, HY + 5.6, config.seg(16))
    ra = fdm_pick(0.6, 0.6)
    crank = [box(DX - 0.6, DX + 0.6, HY - 6.8, HY - 6.0, DZ - 0.6, DZ + 4.0),
             cyl_y(DX, DZ + 3.6, ra, HY - 8.8, HY - 6.0, config.seg(16))]
    return U(out + [drum, shaft] + flanges + wraps + crank)


# ------------------------------------------------------------------ yard dressing
def pick(x, y):
    """A pick leaning against the rock face (haft from the ground up to the face, iron head)."""
    rh = config.r_haft(0.55)
    a, bt = np.array([x, y - 4.5, ZG + 0.2]), np.array([x + 1.0, y - 0.3, ZG + 13.0])
    haft = rod(a, bt, rh, 12)
    head = rod(bt + (-3.2, 0.1, -0.6), bt + (3.2, 0.1, -0.6), fdm_pick(0.6, 0.65), 10)
    eye = box(bt[0] - 0.8, bt[0] + 0.8, bt[1] - 0.6, bt[1] + 0.8, bt[2] - 1.5, bt[2] + 0.4)
    return U([haft, head, eye])


def ore_pile(cx, cy, rng, n=9, spread=2.6):
    """Small heap of ore lumps on the yard."""
    out = []
    for k in range(n):
        c = np.array([cx + rng.uniform(-spread, spread), cy + rng.uniform(-spread * 0.7, spread * 0.7), ZG + 0.4 + rng.uniform(0, 1.4)])
        pts = c + rng.normal(0, 1, (12, 3)) * np.array([1.1, 1.0, 0.8])
        pts[:, 2] = np.maximum(pts[:, 2], ZG - 0.3)
        out.append(Manifold.hull_points(pts))
    return U(out)


def lantern(x, y, z):
    """Lantern hanging on a hook from the mouth cap beam."""
    ra = config.r_haft(0.45)
    hook = rod((x, y, z), (x, y, z - 2.5), ra, 10)
    body = cyl(x, y, z - 6.0, 1.3, 3.0, config.seg(24))
    roof = cyl(x, y, z - 3.0, 1.6, 0.8, config.seg(24), r2=0.6)
    base = cyl(x, y, z - 6.5, 1.5, 0.6, config.seg(24))
    if not config.FDM:
        body = body - U([box(x - 2, x + 2, y - 0.35, y + 0.35, z - 5.6, z - 3.4), box(x - 0.35, x + 0.35, y - 2, y + 2, z - 5.6, z - 3.4)])
        body = body + cyl(x, y, z - 6.0, 0.8, 3.0, config.seg(16))
    return U([hook, body, roof, base])


# ------------------------------------------------------------------ builder
def mine_entrance(seed=170):
    """Mine Entrance (#170), 2x2. See the module docstring."""
    rng = np.random.default_rng(seed)
    base = ground_and_rock(seed)
    # adit cut and the shaft
    shaft = box(HX - SH, HX + SH, HY - SH, HY + SH, 0.9, ZG + 4)
    base = D(base, [adit_cut(), shaft, box(HX - SH - 3.2, HX + SH + 3.2, HY - SH - 3.2, HY + SH + 3.2, ZG + 0.3, 30)])
    # timbering: mouth set, two sets inside, lagging between them
    sets, caps = [], []
    for k, y in enumerate((YM, YM + 7.4, YM + 14.2)):
        s, zc = timber_set(y, rng, mouth=(k == 0))
        sets.append(s)
        caps.append((y, zc))
    lag = lagging(YM - 0.4, YB - 0.2, caps[1][1], rng)
    parts = [base] + sets + [lag, lintel_stone(), track(rng), shaft_collar(rng), headframe(rng), windlass(),
                             pick(XA - AW0 - 3.0, -0.5), ore_pile(XA + AW0 + 2.4, -5.0, np.random.default_rng(seed + 3)),
                             lantern(XA - 3.5, YM + 0.2, caps[0][1] - 0.2)]
    mine = U(parts)
    cart = mine_cart(-13.0, np.random.default_rng(seed + 7))
    return {"mine": mine, "cart": cart}


MINE = {
    "mtn_mine_entrance": ("Mine Entrance", (2, 2), mine_entrance),
}
