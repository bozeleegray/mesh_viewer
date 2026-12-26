"""Mountain Stone Town (#167): Rope Lift Station (#183), key `mtn_lift_station`.

A dry-stone winch house at the top of a cliff cable lift on a 2x2 plate. A flagged loading
platform runs out to a rough rock lip (the drop). A big spoked rope wheel on a timber A-frame
gantry stands in front of the house; the rope runs from a winding drum inside, through the front
window slot, over the wheel groove and down to an iron hook that carries a wicker basket. Inside,
a band brake with a lever and counterweight on the drum, a peg rail with spare sheave blocks and a
rope coil on the back wall, and sacks waiting by the front wall.
Three prints: `base` (plate, platform, house, drum, gantry, wheel, rope, props), `roof`
(removable slab roof) and `basket` (separate wicker basket hanging on the hook).

Builders return {piece_name: Manifold} in assembled position (vkit conventions: mm, Z up, front -Y).
"""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.mountain import drystone_walls, slate_roof
from village.mtn_beacon import _plate_boulder
from village.vkit import (FLOOR, D, U, bevel_plate, box, cyl, cyl_x, cyl_y, floor_flags, rod)
from village.vkit_fit import make_room

W, DP, HW = 30.0, 24.0, 36.0
XC, YC = -8.0, 11.0
XW, YW, ZW = -8.0, -10.0, 26.0       # rope wheel centre
RW = 11.0                            # rope wheel outer radius
XT = 7.0                             # trestle offset from the wheel plane (clear of the basket)
ZP = FLOOR + 0.4                     # loading platform top
BX, BY = XW, -19.5                   # basket / hook axis
BZT = 13.5                           # basket top
FACES = {"front": [{"kind": "window", "u": 4.0, "z0": 12.0, "w": 8.0, "h": 8.0}],
         "right": [{"kind": "door", "u": 0.0, "z0": FLOOR, "w": 12.0, "h": 30.0}],
         "left": [{"kind": "window", "u": 0.0, "z0": 16.0, "w": 6.0, "h": 8.0}],
         "back": []}


def torus(R, r, seg=32):
    """Torus about the Z axis at the origin."""
    return Manifold.revolve(CrossSection.circle(r, 12).translate((R, 0)), seg)


def post(a, b, s):
    """Square timber post between points a and b (hull of two small cubes)."""
    h = s / 2
    c = lambda p: box(p[0] - h, p[0] + h, p[1] - h, p[1] + h, p[2] - h, p[2] + h)
    return Manifold.batch_hull([c(a), c(b)])


# ------------------------------------------------------------------ ground and platform
def ground(rng):
    plate = bevel_plate(-25.4, 25.4, -25.4, 25.4, FLOOR, 0.6)
    parts = [plate]
    for _ in range(90):
        x, y = rng.uniform(-24.0, 24.0), rng.uniform(-24.0, 24.0)
        if (-24.0 < x < 8.0 and -2.0 < y < 24.0) or y < -0.5 or y > 24.3:
            if not (x > 8.0 and y > -0.5):
                continue
        r = rng.uniform(0.5, 0.9)
        parts.append(Manifold.sphere(r, 12).scale((1.2, 1.0, 0.6)).translate((x, y, FLOOR - 0.1)))
    # rough rock lip: a row of irregular boulders along the cliff edge
    rb = np.random.default_rng(7)
    x = -24.0
    while x < 24.0:
        r = rb.uniform(1.5, 2.5)
        parts.append(_plate_boulder(x, -23.6 + rb.uniform(-0.5, 0.4), r, FLOOR, rb))
        x += r * 1.5
    return U(parts)


def platform(rng):
    """Flagstone loading platform in front of the house with grooved joints."""
    x0, x1, y0, y1 = -23.0, 23.0, -23.0, -0.9
    slab = box(x0, x1, y0, y1, FLOOR - 0.3, ZP)
    g = []
    for y in np.arange(y1 - 4.6, y0 + 2.0, -4.6):
        g.append(box(x0 - 1, x1 + 1, y - 0.2, y + 0.2, ZP - 0.4, ZP + 0.1))
    ys = list(np.arange(y1, y0, -4.6)) + [y0]
    for ya, yb in zip(ys[1:], ys[:-1]):
        x = x0 + rng.uniform(2.0, 5.0)
        while x < x1 - 2.0:
            g.append(box(x - 0.2, x + 0.2, ya, yb, ZP - 0.4, ZP + 0.1))
            x += rng.uniform(4.0, 7.0)
    return D(slab, g)


# ------------------------------------------------------------------ winch drum
def drum():
    zc = FLOOR + 9.0
    xa, xb = XC - 7.0, XC + 7.0
    d = cyl_x(YC, zc, 3.5, xa, xb, config.seg(40))
    gw = fdm_pick(0.5, 0.8)
    gd = 0.3
    cuts = []
    for k in range(5):
        x = xa + 1.6 + k * (xb - xa - 3.2) / 4
        cuts.append(cyl_x(YC, zc, 4.0, x - gw / 2, x + gw / 2, config.seg(40)) -
                    cyl_x(YC, zc, 3.5 - gd, x - 1, x + 1, config.seg(40)))
    d = D(d, cuts)
    parts = [d, cyl_x(YC, zc, 1.0, xa - 3.0, xb + 3.0, 20)]
    for xe in (xa - 3.0, xb):                                   # bearing blocks 3 x 4 x 9
        parts.append(box(xe, xe + 3.0, YC - 2.0, YC + 2.0, FLOOR - 0.2, zc + 0.5))
    # crank on the right end
    xr = xb + 3.0
    rh = config.r_haft(0.6)
    parts.append(rod((xr, YC, zc), (xr, YC, zc + 4.0), rh, 16))
    parts.append(rod((xr, YC, zc + 4.0), (xr + 4.0, YC, zc + 4.0), rh, 16))
    return U(parts)


# ------------------------------------------------------------------ wheel, gantry, rope
def wheel():
    ri = fdm_pick(9.4, 9.0)
    seg = config.seg(96)
    ring = cyl_x(YW, ZW, RW, XW - 1.5, XW + 1.5, seg) - cyl_x(YW, ZW, ri, XW - 2, XW + 2, seg)
    gh = fdm_pick(0.5, 0.6)                                      # groove half width
    # plain square groove: the cone pair leaves a rim ridge joined by a zero-thickness line (#506, #511)
    cut = cyl_x(YW, ZW, RW + 1.0, XW - gh, XW + gh, seg) - cyl_x(YW, ZW, RW - 0.8, XW - gh - 1, XW + gh + 1, seg)
    ring = ring - cut
    rs = fdm_min(0.7, 1.0)
    parts = [ring, cyl_x(YW, ZW, 2.0, XW - 2.0, XW + 2.0, 32), cyl_x(YW, ZW, 1.0, XW - XT - 1.5, XW + XT + 1.5, 24)]
    for k in range(8):
        a = math.radians(45 * k + 22.5)
        parts.append(rod((XW, YW, ZW), (XW, YW + (ri + 0.4) * math.cos(a), ZW + (ri + 0.4) * math.sin(a)), rs, 12))
    return U(parts)


def gantry():
    s = fdm_pick(1.6, 1.8)
    parts = []
    zt = ZW - 1.0
    for sx in (-1, 1):
        x = XW + sx * XT
        top = (x, YW, ZW)
        for yy in (YW - 7.0, YW + 7.0):
            parts.append(post((x, yy, ZP + 0.1), top, s))
        zt_ = ZW - 12.0
        f = lambda yy: (YW - 7.0) + 7.0 * (yy - ZP) / (ZW - ZP) if False else None
        yl = YW - 7.0 + 7.0 * (zt_ - ZP) / (ZW - ZP)
        yr = YW + 7.0 - 7.0 * (zt_ - ZP) / (ZW - ZP)
        parts.append(box(x - s / 2, x + s / 2, yl, yr, zt_ - s / 2, zt_ + s / 2))
        # bearing block on the A-frame top
        parts.append(box(x - 1.2, x + 1.2, YW - 2.0, YW + 2.0, ZW - 1.8, ZW + 1.8))
        # back stays to the house front wall top
        parts.append(post((x, YW, ZW + 0.5), (x - 0.0, -0.4, ZW + 3.5), s))
        parts.append(post((x, YW, ZW - 1.0), (x, -0.4, ZW - 6.0), s))
    return U(parts)


def rope_and_hook():
    rr = fdm_min(0.6, 0.8)
    zd = FLOOR + 9.0
    pts = [(XW, YC - 3.4, zd + 1.0), (XW, YC - 12.0 + 0.5, zd + 4.0)]          # drum to front slot
    gr = RW - 0.4
    for ang in range(0, 181, 30):                                              # over the wheel groove
        a = math.radians(ang)
        pts.append((XW, YW + gr * math.cos(a), ZW + gr * math.sin(a)))
    pts.append((XW, YW - RW + 0.5, ZW - 4.0))
    pts.append((XW, BY, FLOOR + 19.0))
    parts = [rod(pts[i], pts[i + 1], rr, 14) for i in range(len(pts) - 1)]
    for p in pts[1:-1]:
        parts.append(Manifold.sphere(rr, 12).translate(p))
    # iron hook: arm, shank and a cross bar that passes through the basket ring
    hr = fdm_pick(0.37, 0.5)
    xs = XW + fdm_pick(1.5, 1.8)
    zb = FLOOR + 14.5
    parts.append(rod((XW, BY, FLOOR + 19.0), (xs, BY, FLOOR + 19.0), hr, 12))
    parts.append(rod((xs, BY, FLOOR + 19.0), (xs, BY, zb), hr, 12))
    parts.append(rod((xs, BY, zb), (XW - 0.6, BY, zb), hr, 12))
    parts.append(Manifold.sphere(hr, 12).translate((XW - 0.6, BY, zb)))
    return U(parts)


def props(rng):
    parts = []
    rt = fdm_min(0.6, 0.8)
    for (cx, cy) in ((4.5, -17.0), (9.0, -6.5)):                              # coiled ropes
        for k in range(3):
            parts.append(torus(3.0, rt, 32).translate((cx, cy, ZP + rt - 0.1 + k * (2 * rt - 0.2))))
    cx, cy = 15.0, -14.0                                                       # crate
    crate = box(cx - 2.5, cx + 2.5, cy - 2.5, cy + 2.5, ZP - 0.1, ZP + 5.0)
    gw = fdm_pick(0.3, 0.45)
    g = []
    for z in (ZP + 1.5, ZP + 3.1, ZP + 4.5):
        g.append(box(cx - 3, cx + 3, cy - 2.5 - 0.1, cy - 2.5 + 0.25, z - gw / 2, z + gw / 2))
        g.append(box(cx + 2.5 - 0.25, cx + 2.6, cy - 3, cy + 3, z - gw / 2, z + gw / 2))
    parts.append(D(crate, g))
    bx, by = 18.0, -20.0                                                       # mooring bollard
    parts.append(cyl(bx, by, ZP - 0.1, 1.6, 4.0, 24))
    parts.append(Manifold.sphere(1.6, 24).scale((1, 1, 0.55)).translate((bx, by, ZP + 3.9)))
    parts.append(cyl(bx, by, ZP - 0.1, 2.1, 0.8, 24))
    return U(parts)


# ------------------------------------------------------------------ winch-house fittings
YB_IN, XL_IN, YF_IN = YC + DP / 2 - 2.4, XC - W / 2 + 2.4, YC - DP / 2 + 2.4     # inner wall faces


def _sheave_block(x, yw, z_top):
    """Spare pulley block hung on a peg on the wall y = yw (toward -y): a rounded shell with a
    sheave showing at its mouth and a hook loop on top."""
    t = fdm_pick(1.6, 1.8)
    shell = Manifold.batch_hull([box(x - 1.2, x + 1.2, yw - t, yw + 0.01, z_top - 4.2, z_top - 3.6),
                                 box(x - 1.5, x + 1.5, yw - t, yw + 0.01, z_top - 2.8, z_top - 1.4),
                                 box(x - 0.9, x + 0.9, yw - t, yw + 0.01, z_top - 0.6, z_top - 0.59)])
    sheave = cyl_y(x, z_top - 2.2, 1.0, yw - t - 0.3, yw - 0.3, config.seg(24))
    hook = torus(0.8, fdm_min(0.4, 0.55), 16).rotate((90, 0, 0)).translate((x, yw - 0.6, z_top + 0.3))
    return U([shell, sheave, hook])


def fittings():
    """Band brake and lever on the winding drum, a peg rail on the back wall with two spare sheave
    blocks and a hung rope coil, and sacks waiting by the front wall."""
    zc = FLOOR + 9.0
    parts = []
    # band brake: a strap round the drum near its left end, a pivot block on the floor and a lever
    xb = XC - 5.6
    bt = fdm_min(0.55, 0.7)
    band = torus(3.5 + bt - 0.05, bt, 40).rotate((0, 90, 0)).translate((xb, YC, zc))
    piv = box(xb - 1.0, xb + 1.0, YC + 3.4, YC + 5.4, FLOOR - 0.2, FLOOR + 2.4)
    lr = config.r_haft(0.6)
    lever = [rod((xb, YC + 3.6, zc - 1.2), (xb, YC + 4.4, FLOOR + 1.6), lr, 12),                # band link to the pivot
             rod((xb, YC + 4.4, FLOOR + 1.6), (xb, YC + 7.6, FLOOR + 16.0), lr, 12)]            # lever, leaning back
    weight = box(xb - 1.1, xb + 1.1, YC + 6.8, YC + 8.6, FLOOR + 15.0, FLOOR + 17.4)            # counterweight block
    parts += [band, piv, weight] + lever
    # peg rail on the back wall with two sheave blocks and a coil of rope
    zr = FLOOR + 22.0
    parts.append(box(XC - 12.0, XC + 2.0, YB_IN - fdm_pick(0.9, 1.2), YB_IN + 0.01, zr, zr + 1.2))
    for x in (XC - 9.5, XC - 5.5, XC - 0.5):
        parts.append(box(x - 0.4, x + 0.4, YB_IN - 2.2, YB_IN, zr + 0.2, zr + 1.0))
    parts += [_sheave_block(XC - 9.5, YB_IN, zr - 0.6), _sheave_block(XC - 5.5, YB_IN, zr - 0.6)]
    rt = fdm_min(0.6, 0.8)
    parts.append(torus(2.6, rt, 32).rotate((90, 0, 0)).translate((XC - 0.5, YB_IN - rt + 0.1, zr - 1.6)))
    parts.append(torus(2.2, rt, 32).rotate((90, 0, 0)).translate((XC - 0.5, YB_IN - 3 * rt + 0.4, zr - 2.0)))
    # sacks waiting in the front-left corner
    for x, y, z, r in ((XL_IN + 2.6, YF_IN + 2.6, FLOOR - 0.1, 2.2), (XL_IN + 6.6, YF_IN + 2.3, FLOOR - 0.1, 2.0),
                       (XL_IN + 4.4, YF_IN + 2.6, FLOOR + 2.6, 1.9)):
        parts.append(Manifold.sphere(1.0, config.seg(24)).scale((r, r * 0.85, r * 0.7)).translate((x, y, z + r * 0.62)))
        parts.append(cyl(x, y, z + r * 1.1, r * 0.35, r * 0.5, config.seg(12)))
    return U(parts)


# ------------------------------------------------------------------ basket
def basket():
    ro, h = 5.5, 7.0
    wall = fdm_pick(1.2, 1.4)
    z0 = BZT - h
    seg = config.seg(48)
    body = cyl(BX, BY, z0, ro, h, seg) - cyl(BX, BY, z0 + 1.2, ro - wall, h, seg)
    dep = fdm_pick(0.3, 0.4)
    cuts = []
    n = fdm_pick(14, 10)
    rows = fdm_pick(6, 4)
    span = h - 2.0
    rh = span / rows
    dh = rh - fdm_pick(0.65, 1.05)                                             # keep ridges >= min feature
    dw = fdm_pick(1.3, 1.5)
    for row in range(rows):
        zc = z0 + 1.0 + rh * (row + 0.5)
        for i in range(n):
            a = 360.0 / n * (i + (0.5 if row % 2 else 0.0))
            c = box(ro - dep, ro + 1.0, -dw / 2, dw / 2, zc - dh / 2, zc + dh / 2)
            cuts.append(c.rotate((0, 0, a)).translate((BX, BY, 0)))
    body = D(body, cuts)
    rt = fdm_min(0.6, 0.8)
    parts = [body, torus(ro - rt + 0.3, rt, seg).translate((BX, BY, BZT - rt + 0.2))]
    rb = fdm_min(0.5, 0.7)
    rg, tg = fdm_pick(1.2, 1.5), fdm_pick(0.5, 0.6)
    zr = FLOOR + 14.5
    ring = Manifold.revolve(CrossSection.circle(tg, 12).translate((rg, 0)), 24).rotate((0, 90, 0)).translate((BX, BY, zr))
    parts.append(ring)
    for s in (-1, 1):                                                          # bail rods
        parts.append(rod((BX, BY + s * (ro - 0.3), BZT), (BX, BY + s * rg, zr), rb, 12))
    return U(parts)


# ------------------------------------------------------------------ builder
@make_room(("base", "roof"))
def lift_station(seed=183):
    """Rope Lift Station (#183), 2x2: dry-stone winch house with a drum and crank, a large spoked
    rope wheel on a timber A-frame gantry, rope and iron hook, flagged loading platform at a rock
    lip, coils, crate and bollard; removable slab roof; separate hanging wicker basket."""
    rng = np.random.default_rng(seed)
    body = drystone_walls(W, DP, HW, FACES, rng, qseed=seed + 11, win_style="drystone")
    house = body.translate((XC, YC, 0))
    house = house - floor_flags(W, DP, FLOOR, rng, size=5.0).translate((XC, YC, 0))
    base = U([ground(np.random.default_rng(seed + 2)), platform(np.random.default_rng(seed + 4)), house,
              drum(), wheel(), gantry(), rope_and_hook(), props(np.random.default_rng(seed + 5)), fittings()])
    base = base ^ box(-25.4, 25.4, -25.4, 25.4, 0, 200)
    roof = slate_roof(W, DP, HW, seed, kind="slab", row=4.6, oe=2.4, og=2.0).translate((XC, YC, 0))
    return {"base": base, "roof": roof, "basket": basket()}


lift_station.open_view = (("roof",),)

MTN_LIFT_STATION = {
    "mtn_lift_station": ("Rope Lift Station", (2, 2), lift_station),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_lift_station.py",
#  "items": [
#   {"id": "village:mtn_lift_station", "name": "Rope Lift Station", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/mtn_lift_station.jpg", "function": "lift_station",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
