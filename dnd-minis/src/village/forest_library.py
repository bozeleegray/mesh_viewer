"""Forest Treetop Village (#314): Library Tree (#328, `forest_library_tree`, 2x2).

A giant hollow tree turned into a library. Base: moss plate and a flared bark trunk with a round-topped
front door in a raised living-wood frame under a carved plaque (an open-book relief), a hanging lantern
beside the door, a ground-floor bore lined with curved bookshelves full of books (every seventh book
leaning, gaps between runs), a reading nook with a window seat, cushion and a stack of books at the round
window, buttress roots, toadstools, rocks, and a crate with books; outside a spiral stair of ten treads on
45-degree fins climbs the trunk with a rope rail to a landing at the upper door. Upper: separate print,
the second floor with a plank floor and a stepped lip that seats on the base along a 45-degree joint, an
upper door with a woven mat, two nook windows with seats and cushions (an open book on one), more
shelves and books and a wall-hugging interior stair. Crown: separate print, a plug and a 45-degree seat
under a domed canopy shingled with rows of leaves, a rounded knot with a curled sprout on top and two leafy
branch stubs, one with a hanging lantern. Pieces seat on one another along 45-degree cones, so they print in
assembled orientation without supports under the joints.

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.forest_moonwell import _leaf, _moss_plate, _rock
from village.forest_small import PH, _bark_trunk, _chain, _leaf_spray, _roots, toadstool
from village.swamp_walks import _rope
from village.vkit import CLEAR, G, D, U, _ccw, box, cyl, cyl_y, rod

C = (0.0, 1.0)             # trunk axis
R_O = 17.5                 # trunk outer radius
R_I = 15.1                 # bore radius (wall 2.4)
Z_FL = PH + 1.0            # ground floor top
Z1 = 38.0                  # split between base and upper
FT = 2.0                   # upper floor thickness
Z_UF = Z1 + FT             # upper floor top
Z_SILL = Z_UF + 1.5        # upper door sill (the 45-degree seat cone clears 40.0 only at r > 16.9)
Z2 = 76.0                  # split between upper and crown
R_EAVE = 24.5              # canopy eave radius
Z_CAP = Z2 + 30.0          # canopy apex


def r_out(z):
    """Trunk outer radius with its root flare."""
    return R_O + 4.5 * math.exp(-(z - PH) / 4.0)


# ------------------------------------------------------------------ helpers
def _rev(prof, a0=0.0, a1=360.0):
    """Profile [(r, z), ...] revolved about the Z axis through the origin from angle a0 to a1 (degrees)."""
    span = a1 - a0
    m = Manifold.revolve(CrossSection([_ccw(prof)]), config.seg(96), span)
    return m.rotate((0, 0, a0)) if a0 else m


def _at(m, ang):
    """Part built with its radial axis along +X, turned to angle ang about the trunk axis."""
    return m.rotate((0, 0, ang)).translate((C[0], C[1], 0))


def _place(m, ang):
    """Part built on the front (-Y, 270 degrees) side, turned to angle ang about the trunk axis."""
    return m.rotate((0, 0, ang - 270.0)).translate((C[0], C[1], 0))


def _arch_cut(w, z0, h):
    """Round-topped opening cutter run out along -Y from the axis."""
    r = w / 2
    zt = z0 + h - r
    L = R_O + 8.0
    return U([box(-r, r, -L, 0, z0, zt), cyl_y(0, zt, r, -L, 0, config.seg(48))])


def _arch_frame(w, z0, h, z_b, closed, rho):
    """Raised living-wood frame (12 points) following an arch outline, standing 1.6 mm outside the opening on
    the wall surface (rho(z) = trunk radius). Front-side local frame."""
    hw = w / 2 + 1.6
    zc = z0 + h - w / 2
    loc = [(-hw, z_b), (-hw, (z_b + zc) / 2)]
    loc += [(hw * math.cos(math.radians(a)), zc + hw * math.sin(math.radians(a))) for a in np.linspace(180, 0, 8)]
    loc += [(hw, (z_b + zc) / 2), (hw, z_b)]
    if closed:
        loc.append(loc[0])
    pts = []
    for x, z in loc:
        rr = rho(z) + 0.4
        pts.append((x, -math.sqrt(rr * rr - x * x), z))
    return _chain(pts, config.r_haft(0.9), config.seg(12))


def _lantern(p0, d, lz, out=3.5):
    """Lantern hung from a bracket rod leaving p0 = (x, y) along the horizontal direction d (ranger_lookout's)."""
    lx, ly = p0[0] + out * d[0], p0[1] + out * d[1]
    lr = 1.0
    return U([rod((p0[0], p0[1], lz), (lx, ly, lz), config.r_haft(0.5)),
              rod((lx, ly, lz), (lx, ly, lz - 2.0), config.r_haft(0.4)),
              cyl(lx, ly, lz - 5.6, lr, 3.6, config.seg(16)),
              cyl(lx, ly, lz - 2.1, lr, 0.9, config.seg(16), r2=0.45),
              cyl(lx, ly, lz - 6.2, 0.45, 0.65, config.seg(16), r2=lr)])


def _shelf(z, a0, a1):
    """Curved shelf with a 45-degree underside, from angle a0 to a1."""
    return _rev([(R_I - 2.0, z), (R_I + 0.2, z - 2.2), (R_I + 0.2, z + 1.2), (R_I - 2.0, z + 1.2)], a0, a1)


def _books(z_top, a0, a1, rng, ceiling=None):
    """Books standing on a shelf top between angles a0 and a1: walk the arc, a 1.5 mm gap every 6-9 books,
    every 7th book leaning 12 degrees about its radial axis."""
    rr = R_I - 1.2
    wmin = fdm_pick(1.1, 1.2)
    out = []
    a = a0 + 0.6
    run = int(rng.integers(6, 10))
    cnt = idx = 0
    while True:
        w = float(rng.uniform(wmin, 1.7))
        da = math.degrees(w / rr)
        if a + da > a1 - 0.4:
            break
        h = float(rng.uniform(3.4, 4.6))
        if ceiling is not None:
            h = min(h, ceiling - z_top)
        if h >= 1.4:
            bk = box(-0.9, 0.9, -w / 2, w / 2, -0.2, h)
            if idx % 7 == 6:
                bk = bk.rotate((12.0, 0, 0))
            out.append(bk.translate((rr, 0, z_top)).rotate((0, 0, a + da / 2)))
        a += da
        idx += 1
        cnt += 1
        if cnt >= run:
            a += math.degrees(1.5 / rr)
            cnt = 0
            run = int(rng.integers(6, 10))
    return out


def _free(ranges, blocked, min_w=10.0):
    """Angle ranges minus blocked ones; pieces narrower than min_w degrees are dropped."""
    out = []
    for a, b in ranges:
        segs = [(a, b)]
        for c, d in blocked:
            nxt = []
            for s, e in segs:
                if d <= s or c >= e:
                    nxt.append((s, e))
                    continue
                if c > s:
                    nxt.append((s, c))
                if d < e:
                    nxt.append((d, e))
            segs = nxt
        out += [(s, e) for s, e in segs if e - s >= min_w]
    return out


def _shelving(zs, ranges, ceiling, rng, blocked_fn=None):
    """Shelves at heights zs over the angle ranges, with books on each; blocked_fn(z) -> blocked angle ranges."""
    parts = []
    for z in zs:
        rg = _free(ranges, blocked_fn(z) if blocked_fn else [], 10.0 if blocked_fn is None else 8.0)
        for a0, a1 in rg:
            parts.append(_shelf(z, a0, a1))
            parts += _books(z + 1.2, a0, a1, rng, ceiling)
    return parts


def _nook(ang, sill, rng, kind):
    """Window seat (45-degree underside) with a cushion and, per kind, a stack of three books on the seat
    end ('stack'), an open book on the cushion ('open') or nothing more ('plain')."""
    seat = _rev([(R_I - 3.6, sill - 2.0), (R_I + 0.2, sill - 5.8), (R_I + 0.2, sill), (R_I - 3.6, sill)],
                ang - 14.0, ang + 14.0)
    cush = Manifold.sphere(1.0, config.seg(24)).scale((1.6, 3.0, 0.8)).translate((R_I - 1.8, 0, sill + 0.2))
    parts = [seat]
    if kind == "stack":
        parts.append(cush.rotate((0, 0, ang - 3.0)))
        tb = fdm_pick(0.9, 1.0)
        for k, yaw in enumerate((0.0, 9.0, -7.0)):
            b = box(-1.2, 1.2, -1.4, 1.4, 0, tb + 0.1).rotate((0, 0, yaw)).translate((R_I - 2.2, 0, sill - 0.1 + k * tb))
            parts.append(b.rotate((0, 0, ang + 8.5)))
    elif kind == "plain":
        parts.append(cush.rotate((0, 0, ang)))
    else:
        parts.append(cush.rotate((0, 0, ang)))
        tp = fdm_pick(0.6, 1.0)
        zb = sill + 0.9
        pg = [box(-1.3, 1.3, 0, 2.4, 0, tp).rotate((-12.0, 0, 0)), box(-1.3, 1.3, -2.4, 0, 0, tp).rotate((12.0, 0, 0))]
        for p in pg:
            parts.append(p.translate((R_I - 1.8, 0, zb)).rotate((0, 0, ang)))
    return _at(U(parts), 0.0)


# ------------------------------------------------------------------ seats between pieces
def _lip_solid(zj, shift, plug_r, roof=None):
    """Seat solid at the joint zj: plug, then a 45-degree cone out to the bark (profile of the spec)."""
    zc = zj - 0.2 + (R_O + 0.4 - R_I + CLEAR) - shift
    prof = [(0.0, zj - 3.0 - shift), (plug_r, zj - 3.0 - shift), (plug_r, zj - 0.2 - shift), (R_O + 0.4, zc)]
    if roof is None:
        prof += [(R_O + 0.4, zj + 5.0 - shift), (0.0, zj + 5.0 - shift)]
    else:
        prof += roof
    return _rev(prof).translate((C[0], C[1], 0))


def _land_cut(z):
    """Flat land: the wall top beyond the last 1.2 mm of the 45-degree cone is cut level at z, so the outer
    crest is a right angle instead of a 45-degree knife edge."""
    return cyl(C[0], C[1], z, R_O + 0.8, 10.0, config.seg(96))


def _canopy_prof(plug_r, shift):
    """Canopy solid profile: plug, 45-degree cone out to the eave, quarter ellipse up to the apex."""
    zc = Z2 - 0.2 + (R_EAVE - R_I + CLEAR)
    prof = [(0.0, Z2 - 3.0 - shift), (plug_r, Z2 - 3.0 - shift), (plug_r, Z2 - 0.2 - shift), (R_EAVE, zc - shift)]
    B = Z_CAP - zc
    for k in range(1, 17):
        t = (math.pi / 2) * k / 16
        prof.append((R_EAVE * math.cos(t) if k < 16 else 0.0, zc - shift + B * math.sin(t)))
    return prof, zc, B


# ------------------------------------------------------------------ Base
def _stair():
    """Ten treads of an outside spiral stair on 45-degree-ish fins, a landing at the upper door and the rope
    rail. Returns (parts, tread centre points)."""
    parts, cents, posts = [], [], []
    for k in range(10):
        ac = (330.0 + 20.0 * k) % 360.0
        zt = 5.0 + 3.5 * k
        parts.append(_rev([(R_O - 0.3, zt - 2.0), (24.0, zt - 2.0), (24.0, zt), (R_O - 0.3, zt)], ac - 9.0, ac + 9.0))
        br = _rev([(R_O - 0.3, zt - 8.0), (24.0, zt - 2.0), (24.0, zt - 1.7), (R_O - 0.3, zt - 1.7)], ac - 2.5, ac + 2.5)
        if k == 0:
            br = br ^ box(-40, 40, -40, 40, PH - 0.3, 100)
        parts.append(br)
        rm = 0.5 * (R_O + 24.0)
        cents.append((C[0] + rm * math.cos(math.radians(ac)), C[1] + rm * math.sin(math.radians(ac))))
        if k % 2 == 0:
            posts.append((C[0] + 23.0 * math.cos(math.radians(ac)), C[1] + 23.0 * math.sin(math.radians(ac)), zt))
    # landing at the upper door (angle 170): top = upper floor, bottom 2.4 below
    parts.append(_rev([(R_O + 0.1, Z_UF - 2.4), (24.0, Z_UF - 2.4), (24.0, Z_UF), (R_O + 0.1, Z_UF)], 157.0, 183.0))
    for a in (170.0, 159.0, 181.0):
        parts.append(_rev([(R_O - 0.3, Z_UF - 2.4 - 7.0), (24.0, Z_UF - 2.4), (24.0, Z_UF - 2.1), (R_O - 0.3, Z_UF - 2.1)],
                          a - 2.5, a + 2.5))
    stair = [p.translate((C[0], C[1], 0)) for p in parts]
    cents.append((C[0] + 20.8 * math.cos(math.radians(170.0)), C[1] + 20.8 * math.sin(math.radians(170.0))))
    pr = config.r_haft(0.6)
    rail = []
    for (x, y, z) in posts:
        rail.append(cyl(x, y, z - 0.3, pr, 7.3, config.seg(16)))
        rail.append(Manifold.sphere(pr * 1.15, config.seg(16)).translate((x, y, z + 7.0)))
    for a, b in zip(posts[:-1], posts[1:]):
        rail.append(_rope((a[0], a[1], a[2] + 7.0), (b[0], b[1], b[2] + 7.0), 0.8, config.r_haft(0.45)))
    return stair + rail, cents


def _plaque():
    """Carved plaque over the door with an open-book relief."""
    yf = -(R_O + 1.2)
    body = box(-3.5, 3.5, yf, -(R_O - 1.0), 33.8, 37.4)
    t = fdm_pick(0.6, 1.0)
    pr = box(0, 2.6, -t, 0.4, -1.5, 1.5).rotate((0, 0, -15.0))
    pl = box(-2.6, 0, -t, 0.4, -1.5, 1.5).rotate((0, 0, 15.0))
    book = U([pr, pl]).translate((0, yf + 0.2, 35.6))
    return U([body, book])


def _base(rng):
    stair, cents = _stair()
    toads = [(-22.0, 22.5, 2.4, 1.5), (22.0, 22.5, 3.0, 1.8), (22.5, -14.5, 2.0, 1.4), (-23.3, -9.0, 2.6, 1.6)]
    rocks = [(21.5, -21.0, 3.2, 2.4, 2.6, 20.0), (-12.5, -23.0, 2.8, 2.0, 2.2, -15.0)]
    crate_xy = (-18.0, -19.0)
    keep = [(C[0], C[1], 23.0)] + [(x, y, 4.5) for x, y in cents] + [(x, y, 2.6) for x, y, _, _ in toads]
    keep += [(x, y, rx + 1.0) for x, y, rx, _, _, _ in rocks] + [(crate_xy[0], crate_xy[1], 5.0)]
    plate = _moss_plate(rng, keep)

    # trunk with the bore and the door and window openings
    trunk = _bark_trunk(C[0], C[1], PH - 0.3, Z1 + 3.0, r_out, rng, n_ridge=18)
    bore = cyl(C[0], C[1], Z_FL, R_I, Z1 + 1.0 - Z_FL, config.seg(96))
    door = _place(_arch_cut(13.0, Z_FL, 30.0), 270.0)
    win = _place(_arch_cut(9.0, 13.0, 12.0), 215.0)
    trunk = D(trunk, [bore, door, win, _land_cut(Z1 - 0.5 + 1.107 * 1.2)])

    # door frame, plaque, lantern
    frame = _place(_arch_frame(13.0, Z_FL, 30.0, Z_FL + 0.6, False, r_out), 270.0)
    plaque = _place(_plaque(), 270.0)
    d3 = (math.cos(math.radians(300.0)), math.sin(math.radians(300.0)))
    lant = _lantern((C[0] + (R_O - 0.5) * d3[0], C[1] + (R_O - 0.5) * d3[1]), d3, 30.0, out=4.0)

    # ground-floor shelving, nook and stair
    inside = _shelving((7.0, 15.0, 23.0, 31.0), [(298.0, 360.0), (0.0, 197.0), (233.0, 242.0)], Z1 - 3.4, rng)
    inside = [p.translate((C[0], C[1], 0)) for p in inside]
    nook = _nook(215.0, 13.0, rng, "stack")
    roots = _roots(C[0], C[1], 19.5, (60, 110, 150, 200, 240), rng, z_top=7.0, reach=4.0)

    # dressing
    shrooms = [toadstool(x, y, PH - 0.2, h, rc) for x, y, h, rc in toads]
    stones = [_rock(x, y, PH - 0.3, rx, ry, h, rng, yaw=yw) for x, y, rx, ry, h, yw in rocks]
    cx, cy = crate_xy
    crate = box(cx - 3, cx + 3, cy - 2.5, cy + 2.5, PH - 0.2, PH + 4.0)
    grooves = [box(gx - 0.2, gx + 0.2, sy - 0.1 if sy < 0 else sy - 0.3, sy + 0.3 if sy < 0 else sy + 0.1, PH + 0.6, PH + 3.6)
               for gx in (cx - 1.5, cx, cx + 1.5) for sy in (cy - 2.5, cy + 2.5)]
    crate = D(crate, grooves)
    tb = fdm_pick(0.9, 1.0)
    cbooks = [box(-2.0, 2.0, -1.4, 1.4, 0, tb + 0.1).rotate((0, 0, yw)).translate((cx, cy, PH + 3.9 + k * tb))
              for k, yw in enumerate((0.0, 12.0, -9.0))]
    base = U([plate, trunk, frame, plaque, lant, nook, roots, crate] + inside + stair + shrooms + stones + cbooks)
    seat = _lip_solid(Z1, CLEAR, R_I, roof=[(R_O + 0.8, Z1 + 3.04), (R_O + 0.8, Z1 + 6.0), (0.0, Z1 + 6.0)])
    return D(base, [seat])


# ------------------------------------------------------------------ Upper
def _upper(rng):
    trunk = _bark_trunk(C[0], C[1], Z1 - 0.5, Z2 + 3.0, lambda z: R_O, rng, n_ridge=18, z_ridge=(Z1 + 4.5, Z2 + 1.0))
    above = _rev([(0.0, Z1 - 0.2), (R_I - CLEAR, Z1 - 0.2), (R_O + 2.0, Z1 - 0.2 + (R_O + 2.0 - R_I + CLEAR)),
                  (R_O + 2.0, Z2 + 50.0), (0.0, Z2 + 50.0)]).translate((C[0], C[1], 0))
    wall = trunk ^ above
    bore = cyl(C[0], C[1], Z_UF, R_I, Z2 + 1.0 - Z_UF, config.seg(96))
    prof, _, _ = _canopy_prof(R_I, CLEAR)
    canopy_cut = _rev(prof).translate((C[0], C[1], 0))
    door = _place(_arch_cut(13.0, Z_SILL, 30.0), 170.0)
    wins = [_place(_arch_cut(9.0, 47.0, 12.0), a) for a in (300.0, 60.0)]
    # floorboard grooves (0.3 deep) along X inside the bore
    gw = fdm_pick(0.4, 0.6)
    gr = [box(-R_I, R_I, C[1] + y - gw / 2, C[1] + y + gw / 2, Z_UF - 0.3, Z_UF + 0.1)
          for y in np.arange(-R_I + 3.0, R_I - 1.5, 3.0)]
    gr = U(gr) ^ cyl(C[0], C[1], Z_UF - 1.0, R_I - 0.3, 2.0, config.seg(96))
    wall = D(wall, [bore, canopy_cut, _land_cut(Z2 - 0.5 + 1.0319 * 1.2), door] + wins + [gr])

    plug = cyl(C[0], C[1], Z1 - 3.0, R_I - CLEAR, 3.3, config.seg(96))
    rho = lambda z: R_O
    frames = [_place(_arch_frame(13.0, Z_SILL, 30.0, Z_SILL + 1.0, False, rho), 170.0)]
    frames += [_place(_arch_frame(9.0, 47.0, 12.0, 46.0, True, rho), a) for a in (300.0, 60.0)]

    # door mat just inside the door
    tm = fdm_pick(0.6, 1.0)
    mat = box(-3.0, 3.0, -(R_I - 1.0), -(R_I - 5.0), Z_UF - 0.1, Z_UF + tm)
    if not config.FDM:
        cuts = [box(x - 0.15, x + 0.15, -(R_I - 0.9), -(R_I - 5.1), Z_UF + tm - 0.25, Z_UF + tm + 0.1) for x in np.arange(-3.0 + 0.75, 3.0, 1.5)]
        cuts += [box(-3.1, 3.1, -y - 0.15, -y + 0.15, Z_UF + tm - 0.25, Z_UF + tm + 0.1) for y in (R_I - 3.0,)]
        mat = D(mat, cuts)
    mat = _place(mat, 170.0)

    # interior stair: eight small treads hugging the wall, 45-degree undersides
    treads = []
    tops = []
    for k in range(8):
        zt = Z_UF + 3.2 + 3.5 * k
        a = 200.0 + 10.0 * k
        tops.append((a, zt))
        treads.append(_rev([(R_I - 3.2, zt - 1.4), (R_I + 0.2, zt - 1.4 - 3.4), (R_I + 0.2, zt), (R_I - 3.2, zt)], a - 6.0, a + 6.0))
    g = math.degrees(1.0 / (R_I - 2.1))

    def blocked(z):
        return [(a - 6.0 - g, a + 6.0 + g) for a, zt in tops if z - 2.2 < zt + 1.0 and z + 5.8 > zt - 5.8]

    shelves = _shelving((46.0, 54.0, 62.0, 70.0), [(78.0, 144.0), (196.0, 282.0), (318.0, 402.0)], Z2 - 3.4, rng, blocked)
    inside = [p.translate((C[0], C[1], 0)) for p in shelves + treads]
    nooks = [_nook(300.0, 47.0, rng, "plain"), _nook(60.0, 47.0, rng, "open")]
    return U([wall, plug, mat] + frames + inside + nooks)


# ------------------------------------------------------------------ Crown
def _crown(rng):
    prof, zc, B = _canopy_prof(R_I - CLEAR, 0.0)
    canopy = _rev(prof).translate((C[0], C[1], 0))
    plug = cyl(C[0], C[1], Z2 - 3.0, R_I - CLEAR, 3.1, config.seg(96))
    parts = [canopy, plug]
    # leaf shingles: rows of leaves on the ellipse, tips pointing down-slope
    for j in range(6):
        t = 0.40 + 0.16 * j
        rr, zz = R_EAVE * math.cos(t), zc + B * math.sin(t)
        phi = math.degrees(math.atan2(B * math.cos(t), R_EAVE * math.sin(t)))
        nn = math.hypot(B * math.cos(t), R_EAVE * math.sin(t))
        nr, nz = B * math.cos(t) / nn, R_EAVE * math.sin(t) / nn
        pr, pz = rr - 0.4 * nr, zz - 0.4 * nz
        n = max(6, round(2 * math.pi * rr / 5.5))
        for i in range(n):
            az = 360.0 * (i + (0.5 if j % 2 else 0.0)) / n
            p = (C[0] + pr * math.cos(math.radians(az)), C[1] + pr * math.sin(math.radians(az)), pz)
            parts.append(_leaf(p, az, -phi + 8.0, float(rng.uniform(3.0, 3.6))))
    # top: knot and a curled sprout
    parts.append(Manifold.sphere(3.0, config.seg(24)).translate((C[0], C[1], Z_CAP - 1.0)))
    sp = [(C[0], C[1], Z_CAP + 0.5), (C[0] + 0.6, C[1] + 0.2, Z_CAP + 3.5), (C[0] + 2.0, C[1] + 0.6, Z_CAP + 5.5),
          (C[0] + 3.6, C[1] + 0.4, Z_CAP + 6.5)]
    parts.append(_chain(sp, config.r_haft(0.7), config.seg(12)))
    parts.append(_leaf_spray(sp[-1], 30.0, rng, n=6))
    # two leafy branch stubs, a lantern from the 30-degree one
    for a in (30.0, 210.0):
        ca, sa = math.cos(math.radians(a)), math.sin(math.radians(a))
        p0 = (C[0] + 16.5 * ca, C[1] + 16.5 * sa, zc + 13.2)
        p1 = (p0[0] + 6.55 * ca, p0[1] + 6.55 * sa, p0[2] + 4.59)
        parts.append(_chain([p0, p1], [1.6, 1.0], config.seg(16)))
        parts.append(_leaf_spray((p1[0], p1[1], p1[2] + 0.5), a, rng, n=5))
        if a == 30.0:
            f = 0.85
            ph = tuple(p0[i] + f * (p1[i] - p0[i]) for i in range(3))
            parts.append(_lantern((ph[0], ph[1]), (-sa, ca), ph[2], out=3.5))
    return U(parts)


# ------------------------------------------------------------------ Library Tree (#328)
def forest_library_tree(seed=328):
    """Library Tree (2x2). Pieces: base, upper, crown."""
    rng = np.random.default_rng(seed)
    fx = 2 * G / 2 - 0.05
    clip = box(-fx, fx, -fx, fx, -1, 300)
    return {"base": _base(rng) ^ clip, "upper": _upper(rng) ^ clip, "crown": _crown(rng) ^ clip}


forest_library_tree.open_view = (("crown",), ("crown", "upper"))
forest_library_tree.open_el = 60.0

FOREST_LIBRARY = {
    "forest_library_tree": ("Library Tree", (2, 2), forest_library_tree),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/forest_library.py",
#  "items": [
#   {"id": "village:forest_library_tree", "name": "Library Tree", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/forest_library_tree.jpg", "function": "forest_library_tree",
#    "tags": {
#     "environment": ["forest"],
#     "set": ["forest"]}}
#  ]}
# ///
