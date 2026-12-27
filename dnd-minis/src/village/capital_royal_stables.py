"""Royal Capital (#209): Royal Stables (`capital_royal_stables`, #227).

The palace stables and carriage house, 3x2 squares (76.2 x 50.8 mm), two prints:

    stables - flagstone plate with a cobbled apron and a dressed-ashlar stable block (72 x 38 mm,
              34 mm to the wall top, quoins). On the right, arched carriage doors (16 x 30 mm, both
              plank leaves standing open) on a carriage bay holding a closed coach: a panelled body
              on a rounded belly with glazed-window recesses, a door panel and a roof rail, a
              raised driver's box with a footboard, coach lamps, four spoked wheels on axles and a
              draught pole resting on the floor. On the left, the stalls along the back wall: three
              loose boxes behind half-height plank partitions with round-topped posts, each with a
              manger on a 45-degree cove and a heap of hay, a saddle on a wall rack and feed sacks.
              A stable door and two barred windows on the left half of the front, windows on the
              sides and back. Outside on the apron: a stone water trough and a hitching post with
              a ring.
    roof    - removable 45-degree slate gable roof with stone gables and, astride the ridge, a
              louvred cupola under a lead pyramid cap carrying a weathervane (an arrow over the
              four compass arms on a ball).

Frame: front = -Y, z up; everything inside 76.2 x 50.8 mm.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.capital_houses import faced_shell, plate
from village.capital_kit import ZG, ashlar_face
from village.vkit import T, D, U, box, cyl, cyl_x, cyl_y, gable_roof, prism, rod
from village.vkit_fit import make_room

G = 25.4
HX, HY = 1.5 * G, G
W = 72.0
X0, X1 = -W / 2, W / 2
YF, YB = -15.0, 23.0
DP = YB - YF
YC = (YF + YB) / 2
XI0, XI1, YI0, YI1 = X0 + T, X1 - T, YF + T, YB - T
HW = 34.0
CX = 16.0                              # carriage door / coach centre
XS = -3.0                              # right end of the stall row


def win(kind, u, z0, w, h, **kw):
    o = {"kind": kind, "u": u, "z0": z0, "w": w, "h": h}
    o.update(kw)
    return o


OPS = {
    "front": [win("arch_door", CX, ZG, 16.0, 30.0, leaf="both"), win("door", -20.0, ZG, 8.0, 30.0),
              win("window", -30.0, ZG + 16.0, 5.0, 7.0), win("window", -9.0, ZG + 16.0, 5.0, 7.0)],
    "back": [win("window", u, ZG + 18.0, 5.0, 7.0) for u in (-26.0, -14.0, 2.0, 22.0)],
    "left": [win("window", 0.0, ZG + 16.0, 5.0, 7.0)],
    "right": [win("window", 2.0, ZG + 16.0, 5.0, 7.0)],
}


# ------------------------------------------------------------------ coach
def wheel(x, y, r, th):
    """Spoked wheel in the YZ plane (axle along x) resting on the floor: tyre ring, hub and
    eight spokes."""
    zc = ZG + r - 0.3                         # sunk 0.3 mm into the floor
    seg = config.seg(48)
    rim_w = fdm_pick(0.8, 1.1)
    ring = cyl_x(y, zc, r, x - th / 2, x + th / 2, seg) - cyl_x(y, zc, r - rim_w, x - th, x + th, seg)
    hub = cyl_x(y, zc, 1.0, x - th / 2 - 0.4, x + th / 2 + 0.4, config.seg(24))
    sw = fdm_pick(0.6, 1.0)
    spokes = []
    for k in range(8):
        a = math.radians(22.5 * k)
        # #602: spokes taper from the hub (1.6x) to the rim
        sp = Manifold.batch_hull([box(x - th / 2 + 0.1, x + th / 2 - 0.1, -sw * 0.8, sw * 0.8, 0.0, 0.01),
                                  box(x - th / 2 + 0.1, x + th / 2 - 0.1, -sw / 2, sw / 2, r - rim_w + 0.09, r - rim_w + 0.1)])
        spokes.append(sp.rotate((math.degrees(a), 0, 0)).translate((0, y, zc)))
    return U([ring, hub] + spokes)


def coach():
    """Closed coach facing out of the carriage doors (front toward -y)."""
    xc = CX
    hw = 4.8                                  # body half width
    yb0, yb1 = -3.0, 9.0                      # body length
    rr, rf = 5.0, 4.0                         # rear and front wheel radii
    yr, yfw = 10.5, -6.0                      # axle positions
    th = fdm_pick(1.0, 1.2)
    xw = hw + 1.6                             # wheel offset from the centre line
    zb0, zb1 = ZG + 6.5, ZG + 17.0
    # body on a rounded belly: hull of a top box and a narrower bottom bar
    body = Manifold.batch_hull([box(xc - hw, xc + hw, yb0, yb1, zb0 + 3.5, zb1),
                                box(xc - hw + 1.6, xc + hw - 1.6, yb0 + 1.2, yb1 - 1.2, zb0, zb0 + 0.01)])
    # window recesses and door panel on both sides, a front window
    cuts = []
    for s in (-1, 1):
        xs = xc + s * hw
        cuts.append(box(xs - 0.5, xs + 0.5, 0.4, 5.6, zb1 - 6.0, zb1 - 1.6))
        cuts.append(box(xs - 0.4, xs + 0.4, yb0 + 0.6, yb0 + 2.2, zb1 - 6.0, zb1 - 1.6))
    cuts.append(box(xc - 3.2, xc + 3.2, yb0 - 0.5, yb0 + 0.5, zb1 - 6.0, zb1 - 1.6))
    body = D(body, cuts)
    panel = []                                                     # door crest: see the shield below (#602)
    roof = box(xc - hw - 0.6, xc + hw + 0.6, yb0 - 0.6, yb1 + 0.6, zb1, zb1 + 0.9)
    rail = box(xc - hw + 0.2, xc + hw - 0.2, yb0 + 0.4, yb1 - 0.4, zb1 + 0.9, zb1 + 2.0) - \
        box(xc - hw + 0.2 + fdm_pick(0.6, 1.0), xc + hw - 0.2 - fdm_pick(0.6, 1.0), yb0 + 1.4, yb1 - 1.4, zb1 + 1.2, zb1 + 3)
    # driver's box in front of the body: a seat on a sloping riser and a footboard
    seat = Manifold.batch_hull([box(xc - hw + 0.6, xc + hw - 0.6, yb0 - 3.4, yb0 + 0.01, zb1 - 4.0, zb1 - 2.8),
                                box(xc - hw + 0.6, xc + hw - 0.6, yb0 - 0.8, yb0 + 0.01, zb0 + 2.0, zb0 + 2.01)])
    foot = Manifold.batch_hull([box(xc - hw + 0.6, xc + hw - 0.6, yb0 - 6.0, yb0 - 5.0, zb0 + 1.6, zb0 + 2.6),
                                box(xc - hw + 0.6, xc + hw - 0.6, yb0 - 1.4, yb0 + 0.01, zb0 + 2.0, zb0 + 3.0)])
    lamps = []
    for s in (-1, 1):
        lx = xc + s * (hw + 0.4)
        lamps.append(cyl(lx, yb0 - 0.4, zb1 - 5.2, 0.8, 2.2, config.seg(16)))
        lamps.append(cyl(lx, yb0 - 0.4, zb1 - 3.0, 1.0, 0.6, config.seg(16), r2=0.4))
        lamps.append(box(lx - 0.4 * s - 0.4, lx - 0.4 * s + 0.4, yb0 - 0.8, yb0 + 0.01, zb1 - 5.0, zb1 - 3.4))
    # running gear: axles, wheels, perch and springs
    ar = fdm_pick(0.7, 0.8)
    gear = [cyl_x(yr, ZG + rr, ar, xc - xw - 0.6, xc + xw + 0.6, config.seg(16)),
            cyl_x(yfw, ZG + rf, ar, xc - xw - 0.6, xc + xw + 0.6, config.seg(16)),
            box(xc - 0.8, xc + 0.8, yfw, yr, ZG + rf - 0.8, ZG + rf + 0.8),
            rod((xc, yfw, ZG + rf), (xc, yr, ZG + rr), 0.8, config.seg(16))]
    # #602: curved C-springs (a half ring opening away from the body end) from the perch up to the belly
    cw = fdm_pick(0.9, 1.3)
    for yy, sg in ((yb0 + 2.0, -1), (yb1 - 2.0, 1)):
        rc = (zb0 + 1.0 - (ZG + rf)) / 2
        zc_ = ZG + rf + rc
        for s in (-1, 1):
            xs_ = xc + s * 1.4
            ring = cyl_x(yy, zc_, rc + cw / 2, xs_ - fdm_pick(0.6, 0.7), xs_ + fdm_pick(0.6, 0.7), config.seg(24)) - cyl_x(yy, zc_, rc - cw / 2, xs_ - 1, xs_ + 1, config.seg(24))
            half = ring ^ box(xs_ - 1, xs_ + 1, *sorted((yy, yy + sg * 10)), zc_ - 10, zc_ + 10)
            gear.append(half)
        gear.append(box(xc - 2.2, xc + 2.2, yy - 0.8, yy + 0.8, ZG + rf - 0.5, ZG + rf + 1.0))
        gear.append(box(xc - 2.2, xc + 2.2, yy - 0.8, yy + 0.8, zb0 - 0.2, zb0 + 1.2))
    # #602: crest panel on each door (raised shield with a crown of three points), footman's steps
    # under the doors, and a luggage rack at the back carrying a strapped trunk
    crest_ = []
    for s in (-1, 1):
        xo = xc + s * hw
        x0_, x1_ = sorted((xo, xo + s * fdm_pick(0.5, 0.7)))
        shield = prism([(1.6, zb0 + 6.4), (4.4, zb0 + 6.4), (4.4, zb0 + 4.6), (3.0, zb0 + 3.2), (1.6, zb0 + 4.6)], x0_, x1_)
        x2_, x3_ = sorted((xo, xo + s * fdm_pick(0.8, 1.1)))
        crown = prism([(1.8, zb0 + 6.39), (4.2, zb0 + 6.39), (4.2, zb0 + 7.6), (3.6, zb0 + 6.9), (3.0, zb0 + 7.8), (2.4, zb0 + 6.9),
                       (1.8, zb0 + 7.6)], x2_, x3_)
        if config.FDM:                                          # FDM: a round boss (the shield's edges read thin)
            crest_.append(cyl_x(3.0, zb0 + 5.0, 1.3, *sorted((xo - s * 0.3, xo + s * 0.5)), config.seg(24)))
        else:
            crest_ += [shield, crown]
        xs0, xs1 = sorted((xo, xo + s * 2.2))
        crest_.append(box(xs0, xs1, 1.6, 4.4, zb0 - 2.6, zb0 - 2.6 + fdm_pick(0.8, 1.2)))         # step tread
        hh = fdm_pick(0.4, 0.6)
        crest_.append(box(*sorted((xo - s * 2.0, xo + s * 0.8)), 3.0 - hh, 3.0 + hh, zb0 - 2.6, zb0 + 3.8))   # hanger into the body
    rack = [box(xc - hw + 0.4, xc + hw - 0.4, yb1 - 0.01, yb1 + 3.0, zb0 + 4.0, zb0 + 4.8)]
    rk = fdm_pick(0.4, 0.6)
    rack += [Manifold.batch_hull([box(xc + s * (hw - 1.0) - rk, xc + s * (hw - 1.0) + rk, yb1 - 0.01, yb1, zb0 + 1.6, zb0 + 2.4),
                                  box(xc + s * (hw - 1.0) - rk, xc + s * (hw - 1.0) + rk, yb1 + 2.6, yb1 + 3.0, zb0 + 4.0, zb0 + 4.8)])
             for s in (-1, 1)]
    trunk = box(xc - hw + 1.0, xc + hw - 1.0, yb1 + 0.3, yb1 + 2.8, zb0 + 4.79, zb0 + 7.6)
    straps = [box(x - 0.4, x + 0.4, yb1 + 0.1, yb1 + 3.0, zb0 + 4.79, zb0 + 7.8) for x in (xc - 2.0, xc + 2.0)]
    gear += crest_ + rack + [trunk] + ([] if config.FDM else straps)
    wheels = [wheel(xc + s * xw, yr, rr, th) for s in (-1, 1)] + [wheel(xc + s * xw, yfw, rf, th) for s in (-1, 1)]
    # draught pole from the front axle down to the floor, with a swingletree
    pole = rod((xc, yfw, ZG + rf), (xc, yfw - 12.0, ZG + 0.8), 0.8, config.seg(16))
    foot_ = box(xc - 1.0, xc + 1.0, yfw - 13.0, yfw - 11.0, ZG - 0.01, ZG + 1.2)
    swing = box(xc - 3.0, xc + 3.0, yfw - 4.0, yfw - 3.0, ZG + 2.8 - 0.5, ZG + 2.8 + 0.5)
    return U([body, roof, rail, seat, foot, pole, foot_, swing] + panel + lamps + gear + wheels)


# ------------------------------------------------------------------ stalls
def hay(x, y, z, rng, r=2.6):
    """Heap of hay: a flattened dome with a few loose tufts."""
    parts = [Manifold.sphere(r, config.seg(24)).scale((1.0, 0.8, 0.55)).translate((x, y, z))]
    for _ in range(4):
        a = rng.uniform(0, 2 * np.pi)
        parts.append(Manifold.sphere(r * 0.45, config.seg(16)).scale((1, 1, 0.7))
                     .translate((x + math.cos(a) * r * 0.6, y + math.sin(a) * r * 0.5, z + 0.6)))
    return U(parts) ^ box(x - 2 * r, x + 2 * r, y - 2 * r, y + 2 * r, z - 0.01, z + 5)


def stalls(rng):
    """Three loose boxes along the back wall (x from XI0 to XS) behind plank partitions."""
    y0 = 6.0                                  # front of the partitions
    zp = ZG + 13.0
    pw = fdm_pick(1.0, 1.2)
    xs = np.linspace(XI0, XS, 4)
    parts = []
    for k, x in enumerate(xs):
        if k > 0:                             # partition (the first box uses the end wall)
            part_ = box(x - pw / 2, x + pw / 2, y0, YI1 + 0.01, ZG - 0.01, zp)
            gr = [box(x - pw, x + pw, y0 - 0.1, YI1 - 0.2, z - 0.15, z + 0.15)
                  for z in np.arange(ZG + 3.0, zp - 1.0, 3.0)]
            part_ = D(part_, [g - box(x - pw / 2 + 0.3, x + pw / 2 - 0.3, -100, 100, -100, 100) for g in gr])
            post = box(x - 0.9, x + 0.9, y0 - 1.8, y0 + 0.01, ZG - 0.01, zp + 2.0)
            ball = Manifold.sphere(1.1, config.seg(24)).translate((x, y0 - 0.9, zp + 2.8))
            parts += [part_, post, ball]
    # #602: half-doors with iron grilles across each box front (the middle one stands ajar), and a
    # horse blanket draped over each partition
    dt = fdm_pick(1.0, 1.2)
    gb = fdm_pick(0.5, 1.0)
    yd = y0 - 0.9
    for k in range(3):
        xa, xb = xs[k] + (0.9 if k else 0.0), xs[k + 1] - 0.9
        if k == 1:                                              # hinge on the left post, swung 70 degrees out
            Ld = xb - xa
            door = U([box(0, Ld, -dt / 2, dt / 2, ZG + 0.4, ZG + 8.0)] +
                     [box(x - 0.15, x + 0.15, -dt / 2 - 0.2, -dt / 2 + 0.05, ZG + 0.6, ZG + 7.8) for x in np.arange(1.6, Ld - 0.5, 1.6)
                      if not config.FDM])
            parts.append(door.rotate((0, 0, -70)).translate((xa + 0.3, yd, 0)))
            continue
        door = box(xa, xb, yd - dt / 2, yd + dt / 2, ZG + 0.4, ZG + 8.0)
        if not config.FDM:                                       # plank joints (resin)
            door = D(door, [box(x - 0.15, x + 0.15, yd - dt / 2 - 1, yd - dt / 2 + 0.2, ZG + 0.6, ZG + 7.8) for x in np.arange(xa + 1.6, xb - 0.5, 1.6)])
        top = box(xa, xb, yd - dt / 2, yd + dt / 2, zp - 0.9, zp + 0.2)
        bars = [box(x - gb / 2, x + gb / 2, yd - gb / 2, yd + gb / 2, ZG + 7.9, zp - 0.8) for x in np.arange(xa + 1.2, xb - 0.6, 1.5)]
        parts += [door, top] + bars
    bt = fdm_pick(0.6, 1.3)
    for k, x in ((1, xs[1]), (2, xs[2])):
        yb_0, yb_1 = 9.0 + 2.0 * k, 16.0 + 1.5 * k
        drape = [box(x - pw / 2 - bt, x - pw / 2 + 0.01, yb_0, yb_1, zp - 6.0, zp + 0.3),
                 box(x + pw / 2 - 0.01, x + pw / 2 + bt, yb_0, yb_1, zp - 6.0, zp + 0.3),
                 box(x - pw / 2 - bt, x + pw / 2 + bt, yb_0, yb_1, zp - 0.01, zp + bt)]
        hem = [box(x + sx * (pw / 2 + bt) - 0.4, x + sx * (pw / 2 + bt) + 0.4, yb_0, yb_1, zp - 6.0, zp - 5.2) for sx in (-1, 1)]
        parts += drape + ([] if config.FDM else hem)               # FDM: no hem bands
    # a front rail with a gap per box, closing the row toward the carriage bay
    parts.append(box(XS - 0.6, XS + 0.6, y0 - 1.8, YI1 + 0.01, ZG - 0.01, zp))
    for k in range(3):
        xa, xb = xs[k], xs[k + 1]
        xm = (xa + xb) / 2
        # manger on the back wall: a trough on a 45-degree cove
        zm = ZG + 8.0
        mg = box(xm - 3.0, xm + 3.0, YI1 - 3.0, YI1 + 0.01, zm - 2.0, zm)
        mg = D(mg, [box(xm - 2.3, xm + 2.3, YI1 - 2.3, YI1 - 0.6, zm - 1.4, zm + 1)])
        cove = prism([(YI1 + 0.01, zm - 2.0 - 3.0), (YI1 + 0.01, zm - 1.99), (YI1 - 3.0, zm - 1.99)], xm - 3.0, xm + 3.0)
        parts += [mg, cove, hay(xm, YI1 - 1.4, zm - 1.4, rng, r=1.8)]
        parts.append(hay(xm + 1.0, 11.0, ZG - 0.3, rng))               # bedding on the floor
    # saddle on a wall rack and feed sacks by the stable door
    sx, sy = -20.0, YI0
    rack = prism([(sy - 0.01, ZG + 16.0 - 3.0), (sy - 0.01, ZG + 16.01), (sy + 3.6, ZG + 16.01)], sx - 0.8 + 6, sx + 0.8 + 6)
    saddle = Manifold.batch_hull([box(sx + 3.6, sx + 8.4, sy + 0.4, sy + 3.6, ZG + 16.0, ZG + 17.4),
                                  box(sx + 4.6, sx + 7.4, sy + 1.0, sy + 3.0, ZG + 18.4, ZG + 18.41)])
    flaps = [box(sx + s, sx + s + 1.0, sy + 0.6, sy + 3.4, ZG + 12.5, ZG + 16.2) for s in (3.8, 7.2)]
    parts += [rack, saddle] + flaps
    for x, y in ((-30.0, -9.0), (-27.0, -10.0)):
        parts.append(Manifold.batch_hull([box(x - 1.6, x + 1.6, y - 1.2, y + 1.2, ZG - 0.01, ZG + 0.5),
                                          box(x - 1.2, x + 1.2, y - 0.9, y + 0.9, ZG + 4.8, ZG + 5.0)]))
        parts.append(cyl(x, y, ZG + 4.9, 0.6, 0.9, config.seg(12)))
    parts.append(tack_bay(rng))
    return U(parts)


def tack_bay(rng):
    """#602: the floor between the stalls and the carriage bay: a tack wall on the back wall (a peg
    board with two bridles and a coiled lead rein, a horse collar on a peg), a harness rack, two
    hooped buckets on the floor, and a ladder up the back wall to a hay hatch."""
    parts = []
    x0, x1 = XS + 1.0, 8.0
    yb = YI1
    st = fdm_pick(0.8, 1.0)
    parts.append(box(x0, x1, yb - st, yb + 0.01, ZG + 14.0, ZG + 15.2))                         # peg board
    rw = fdm_pick(0.5, 1.0)
    for xp in (x0 + 1.6, x0 + 4.6):
        parts.append(cyl_y(xp, ZG + 14.6, config.r_haft(0.45), yb - st - 1.4, yb - st + 0.1, 10))
        loop = (cyl_y(xp, ZG + 12.2, 1.6, yb - rw, yb + 0.01, config.seg(24))
                - cyl_y(xp, ZG + 12.2, 1.6 - rw, yb - 5, yb + 1, config.seg(24)))                  # headstall, flat on the wall
        parts += [loop, box(xp - rw / 2, xp + rw / 2, yb - rw, yb + 0.01, ZG + 6.0, ZG + 10.8)]  # reins
    xcol = x0 + 8.0
    parts.append(cyl_y(xcol, ZG + 14.6, config.r_haft(0.5), yb - st - 1.6, yb - st + 0.1, 10))
    collar = (cyl_y(xcol, ZG + 11.6, 2.6, yb - fdm_pick(1.0, 1.2), yb + 0.01, config.seg(32))
              - cyl_y(xcol, ZG + 11.6, 1.4, yb - 6, yb + 1, config.seg(32)))
    parts.append(Manifold.sphere(1.0, 10).scale((1, 0.6, 1)).translate((xcol, yb - 0.9, ZG + 14.2)))    # hame knob
    parts.append(collar)
    # harness rack: a saddle-horse trestle with folded harness
    hx, hy = x0 + 3.0, 2.0
    legs = [rod((hx + sx * 2.4, hy + sy * 1.4, ZG - 0.01), (hx + sx * 2.2, hy, ZG + 6.0), config.r_haft(0.5), 10)
            for sx in (-1, 1) for sy in (-1, 1)]
    beam = box(hx - 3.0, hx + 3.0, hy - 0.6, hy + 0.6, ZG + 5.6, ZG + 6.6)
    harness = Manifold.batch_hull([box(hx - 2.4, hx + 2.4, hy - 1.8, hy + 1.8, ZG + 6.5, ZG + 7.2),
                                   box(hx - 2.0, hx + 2.0, hy - 0.8, hy + 0.8, ZG + 7.6, ZG + 7.7)])
    if config.FDM:                                              # FDM: a plain folded pad (the wedge's rim read thin)
        harness = box(hx - 2.4, hx + 2.4, hy - 1.8, hy + 1.8, ZG + 6.5, ZG + 7.8)
    parts += legs + [beam, harness]
    # buckets
    for bx, by in ((x0 + 1.4, -6.0), (x0 + 4.0, -7.4)):
        bi = fdm_pick((0.5, 0.75), (0.2, 0.35))                     # walls 0.6-0.65 mm (FDM 0.9-1.05 mm)
        b = cyl(bx, by, ZG - 0.01, 1.1, 2.8, config.seg(24), r2=1.4) - cyl(bx, by, ZG + 0.8, bi[0], 3, config.seg(24), r2=bi[1])
        hoops = [cyl(bx, by, ZG + z, 1.2 + 0.1 * z + fdm_pick(0.2, 0.35), fdm_pick(0.5, 0.8), config.seg(24)) for z in (0.6, 2.0)]
        parts += [b] + ([] if config.FDM else hoops)
    # ladder up the back wall to a hay hatch
    lx = x1 - 1.6
    ry = fdm_pick(0.5, 0.6)
    for sx in (-1, 1):
        parts.append(rod((lx + sx * 1.5, yb - 4.2, ZG - 0.01), (lx + sx * 1.5, yb - 0.6, ZG + 27.0), ry, 10))
    for k in range(1, 9):
        z = ZG + 3.0 * k
        yy = yb - 4.2 + 3.6 * (z - ZG) / 27.0
        parts.append(cyl_x(yy, z, ry, lx - 1.6, lx + 1.6, 10))
    hf = fdm_pick(0.8, 1.0)
    fw_ = fdm_pick(0.8, 1.2)
    parts.append(box(lx - 2.2 - fw_, lx + 2.2 + fw_, yb - hf, yb + 0.01, ZG + 25.8 - fw_, ZG + 30.2 + fw_) - box(lx - 2.2, lx + 2.2, yb - 2, yb + 1, ZG + 25.8, ZG + 30.2))
    parts.append(box(lx - 2.2, lx + 2.2, yb - 0.4, yb + 0.01, ZG + 25.8, ZG + 30.2))         # hatch boards
    return U(parts)


# ------------------------------------------------------------------ apron
def trough(x, y):
    """Stone water trough on the apron, with a water surface below the rim."""
    t = box(x - 6.0, x + 6.0, y - 2.2, y + 2.2, ZG - 0.4, ZG + 4.2)
    t = D(t, [box(x - 5.0, x + 5.0, y - 1.2, y + 1.2, ZG + 3.2, ZG + 5)])
    return U([t, box(x - 6.3, x + 6.3, y - 2.5, y + 2.5, ZG - 0.4, ZG + 0.6)])


def hitching_post(x, y):
    pr = 0.9
    post = cyl(x, y, ZG - 0.4, pr, 10.0, config.seg(24))
    cap = Manifold.sphere(1.3, config.seg(24)).translate((x, y, ZG + 9.8))
    rw = fdm_pick(0.5, 0.6)
    ring = (cyl_y(x, ZG + 7.0, 1.6, y - pr - 0.2 - rw, y - pr - 0.2 + rw, config.seg(32))
            - cyl_y(x, ZG + 7.0, 1.6 - 2 * rw, y - 3, y + 1, config.seg(32)))
    staple = box(x - 0.5, x + 0.5, y - pr - 0.4, y, ZG + 8.3, ZG + 9.0)
    return U([post, cap, ring, staple])


def stables(rng):
    tex = lambda f, L, i: ashlar_face(L, ZG, HW - 0.2, rng, parity=i % 2, quoins=True)
    shell = faced_shell(X0, X1, YF, YB, ZG - 0.4, HW, ZG, OPS, tex)
    floor = box(XI0, XI1, YI0, YI1, ZG - 0.4, ZG)
    parts = [plate(HX, HY, rng, size=3.2), shell, floor, coach(), stalls(rng),
             trough(-26.0, YF - 5.6), hitching_post(-9.0, YF - 5.0)]
    # string course over the doors
    parts.append(box(X0, X1, YF - 0.8, YF + 0.01, HW - 2.6, HW - 1.4))
    # #602: carved keystone at the carriage arch's crown, a horse-head roundel between the stable door
    # and the right window, and a three-step mounting block on the apron
    ka = ZG + 30.0
    parts.append(prism([(CX - 1.2, ka - 3.4), (CX + 1.2, ka - 3.4), (CX + 1.8, HW - 1.4), (CX - 1.8, HW - 1.4)],
                       -(YF + 0.01), -(YF - 1.2), A=[[1, 0, 0], [0, 0, -1], [0, 1, 0]]))
    parts.append(prism([(CX - 0.4, ka - 2.6), (CX + 0.4, ka - 2.6), (CX + 0.6, ka - 0.4), (CX - 0.6, ka - 0.4)],
                       -(YF - 1.1), -(YF - 1.2 - fdm_pick(0.4, 0.6)), A=[[1, 0, 0], [0, 0, -1], [0, 1, 0]]))
    rx, rz = -13.5, ZG + 22.0
    parts.append(cyl_y(rx, rz, 3.0, YF - 0.8, YF + 0.01, config.seg(40)) - cyl_y(rx, rz, fdm_pick(2.3, 1.9), YF - 1, YF - 0.4, config.seg(40)))
    head = [(-1.6, -2.0), (-0.4, -2.0), (-0.2, -0.6), (1.4, 0.2), (1.8, 0.8), (1.2, 1.2), (0.2, 1.0), (-0.4, 2.0), (-0.9, 1.3),
            (-1.4, 0.4)]
    parts.append(prism([(rx + u, rz + v) for u, v in head], -(YF - 0.4), -(YF - 0.4 - fdm_pick(0.6, 0.8)),
                       A=[[1, 0, 0], [0, 0, -1], [0, 1, 0]]))
    mx, my = -13.0, YF - 3.0
    for k in range(3):
        parts.append(box(mx - 2.4, mx + 2.4, my - 1.8 + 1.2 * k, my + 1.8, ZG - 0.4, ZG + 1.4 * (k + 1)))
    return U(parts)


# ------------------------------------------------------------------ roof
def cupola(rng, hw, d):
    """Louvred cupola astride the ridge: a base clipped to the slopes, louvred sides, a cornice,
    a 45-degree lead pyramid and a weathervane."""
    tp = 1.0                                       # 45-degree roof
    zU = lambda y: hw + (d / 2 - abs(y)) * tp
    r_und = zU(0)
    a = 5.0                                        # half width
    zb = r_und + 4.0                               # top of the base (above the ridge roll)
    Ye = d / 2 + 2
    keep = prism([(-Ye, zU(Ye) + 0.6), (0, r_und + 0.6), (Ye, zU(Ye) + 0.6), (Ye, 500), (-Ye, 500)], -60, 60)
    base = box(-a, a, -a, a, zU(a) - 1.0, zb) ^ keep
    zl0, zl1 = zb, zb + 7.0
    body = box(-a + 0.6, a - 0.6, -a + 0.6, a - 0.6, zl0 - 0.01, zl1)
    louv = []
    sl = fdm_pick(0.5, 0.8)
    for z in np.arange(zl0 + 1.2, zl1 - 1.0, 1.4):
        for f in range(4):
            c = box(-a + 2.0, a - 2.0, -a - 1, -a + 0.6 + 0.6, z, z + sl).rotate((0, 0, 90 * f))
            louv.append(c)
    body = D(body, louv)
    corner = [box(sx * (a - 0.6) - 0.8, sx * (a - 0.6) + 0.8, sy * (a - 0.6) - 0.8, sy * (a - 0.6) + 0.8, zl0 - 0.01, zl1)
              for sx in (-1, 1) for sy in (-1, 1)]
    cornice = Manifold.batch_hull([box(-a + 0.6, a - 0.6, -a + 0.6, a - 0.6, zl1 - 0.01, zl1),
                                   box(-a - 0.4, a + 0.4, -a - 0.4, a + 0.4, zl1 + 1.0, zl1 + 1.01)])
    band = box(-a - 0.4, a + 0.4, -a - 0.4, a + 0.4, zl1 + 1.0, zl1 + 1.8)
    cap = Manifold.batch_hull([box(-a - 0.4, a + 0.4, -a - 0.4, a + 0.4, zl1 + 1.79, zl1 + 1.8),
                               box(-0.4, 0.4, -0.4, 0.4, zl1 + 1.8 + a, zl1 + 1.8 + a + 0.01)])
    zt = zl1 + 1.8 + a
    # weathervane: spindle, ball, compass arms with ball ends, arrow
    vr = fdm_pick(0.5, 0.6)
    vt = fdm_pick(0.7, 1.0)
    vane = [cyl(0, 0, zt - 1.0, vr, 10.0, config.seg(16)),
            Manifold.sphere(1.1, config.seg(24)).translate((0, 0, zt + 0.6))]
    za = zt + 3.6
    vane.append(box(-3.0, 3.0, -vr, vr, za - vr, za + vr))
    vane.append(box(-vr, vr, -3.0, 3.0, za - vr, za + vr))
    vane += [Manifold.sphere(0.7, config.seg(12)).translate((x, y, za)) for x, y in ((3, 0), (-3, 0), (0, 3), (0, -3))]
    zv = zt + 7.4
    arrow = U([box(-4.0, 3.0, -vt / 2, vt / 2, zv - 0.45, zv + 0.45),
               Manifold.batch_hull([box(3.0, 3.01, -vt / 2, vt / 2, zv - 1.6, zv + 1.6), box(5.6, 5.61, -vt / 2, vt / 2, zv - 0.2, zv + 0.2)]),
               Manifold.batch_hull([box(-4.0, -3.99, -vt / 2, vt / 2, zv - 0.4, zv + 0.4),
                                    box(-6.0, -5.99, -vt / 2, vt / 2, zv - 2.2, zv + 2.2)]) -
               Manifold.batch_hull([box(-6.5, -6.49, -1, 1, zv - 1.0, zv + 1.0), box(-5.0, -4.99, -1, 1, zv - 0.01, zv + 0.01)])])
    vane.append(arrow)
    return U([base, body, cornice, band, cap] + corner + vane)


def roof(rng):
    r, _ = gable_roof(W, DP, HW, rng, pitch=45.0, kind="slate", oe=1.8, gable="stone")
    return U([r, cupola(rng, HW, DP)]).translate((0, YC, 0))


@make_room(("stables", "roof"))
def royal_stables(seed=227):
    rng = np.random.default_rng(seed)
    return {"stables": stables(rng), "roof": roof(rng)}


royal_stables.open_view = (("roof",),)
royal_stables.open_el = 60.0

CAPITAL_ROYAL_STABLES = {
    "capital_royal_stables": ("Royal Stables", (3, 2), royal_stables),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_royal_stables.py",
#  "items": [
#   {"id": "village:capital_royal_stables", "name": "Royal Stables", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_royal_stables.jpg", "function": "royal_stables",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["capital"]}}
#  ]}
# ///
