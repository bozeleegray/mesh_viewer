"""Rustic Town Healer's Cottage (#159, set #146). A half-timber herbalist's cottage on a fieldstone plinth under
a removable thatched gable roof. A three-sided stone-based bay window stands on the ground beside the door
with bottles on two shelves behind its glazing; herbs dry in bundles from poles under the front and end
eaves; raised herb beds with stepping stones line the front path. Inside: a worktable with mortar, bottles
and an open book, a cot and a hearth with a cauldron. Detail pass (#1755): a drawer chest with jars, a drying pole
with herb bundles, a back-wall shelf, a stool and washstand, a rug, an herb basket and billets inside, and a water
butt and a bee skep in the east yard. Builder returns {piece_name: Manifold} in assembled
position and is registered in buildings.BUILDINGS."""
import math

import numpy as np
from manifold3d import CrossSection, JoinType, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.carpenter import _earth, _ell
from village.vkit import (FLOOR, _ccw, D, U, box, cyl, floor_flags, gable_roof, prism, rod, walls)

BAY_POLY = [(2.5, -8.9), (16.5, -8.9), (14.0, -14.0), (5.0, -14.0)]   # bay plan (x, y), clockwise
DOOR_U = -6.0                                                           # door centre (keeps the open leaf in the footprint)


def _hull(*parts):
    return Manifold.batch_hull(list(parts))


def _plan(poly, z0, z1):
    """Extrude a plan polygon (x, y) from z0 to z1."""
    return Manifold.extrude(CrossSection([_ccw(poly)]), float(z1 - z0)).translate((0, 0, float(z0)))


def _inset(poly, d):
    """Plan polygon moved inwards by d (mitred corners)."""
    cs = CrossSection([_ccw(poly)]).offset(-d, JoinType.Miter, 4.0)
    return [tuple(p) for p in cs.to_polygons()[0]]


def _bottle(x, y, z, r, h, stopper=True):
    """Glass bottle standing on z: round body, narrow neck and a cork stopper."""
    rn = fdm_pick(0.45, 0.6)
    rs = fdm_pick(0.55, 0.7)
    parts = [cyl(x, y, z - 0.05, r, h + 0.05, config.seg(32)), cyl(x, y, z + h - 0.05, rn, 1.05, 24)]
    if stopper:
        parts.append(cyl(x, y, z + h + 0.95, rs, fdm_pick(0.5, 1.0), 24))
    return U(parts)


def _jar(x, y, z):
    """Square apothecary jar with a lid."""
    return U([box(x - 1.0, x + 1.0, y - 1.0, y + 1.0, z - 0.05, z + 2.6), box(x - 1.1, x + 1.1, y - 1.1, y + 1.1, z + 2.55, z + 3.0)])


def _face_xf(m, p, q):
    """Move a face-local part (x along the edge p->q, y outwards, z up; origin at the edge midpoint) to the plan."""
    ang = math.degrees(math.atan2(q[1] - p[1], q[0] - p[0]))
    return m.rotate((0, 0, ang)).translate(((p[0] + q[0]) / 2, (p[1] + q[1]) / 2, 0))


def _bay(rng):
    """Three-sided bay window on the ground: a stone base with joint grooves to z 13 (its top is the sill shelf),
    a glazed frame to z 25 with mullions and a transom, bottles on the sill and on a second shelf at the transom
    level, and a 45-degree lean-to roof up to the front wall. The glazed part is open to the room at the back."""
    zb, zt = 13.0, 25.0
    base = _plan(BAY_POLY, 0.0, zb + 0.05)
    if not config.FDM:    # resin-only horizontal joint grooves on the three outer faces
        skin = base - _plan(_inset(BAY_POLY, 0.3), -1.0, zb + 1.0)
        grooves = U([box(0, 20, -16, -6, z, z + 0.35) for z in np.arange(1.6, zb - 0.6, 3.2)])
        base = base - (grooves ^ skin)
    # glazed part: hollow frame, open at the back, ceiling under the roof
    th = fdm_pick(1.2, 1.4)
    outer = _plan(BAY_POLY, zb, zt)
    ip = sorted(_inset(BAY_POLY, th), key=lambda p: p[1])[:2]          # inner front corners
    fl, fr = sorted(ip)
    ext = lambda c, edge: (c[0] + edge[0] * (-7.5 - c[1]) / edge[1], -7.5)  # run the side line back to y = -7.5
    zc_ = zt - fdm_pick(1.0, 1.2)
    inner = _plan([fl, fr, ext(fr, (2.5, 5.1)), ext(fl, (-2.5, 5.1))], zb, zc_)
    frame = outer - inner
    fb = fdm_pick(1.0, 1.2)                      # frame border around each pane
    mw = fdm_min(0.8, 1.0)
    cuts, bars = [], []
    n = len(BAY_POLY)
    for i in (1, 2, 3):
        p, q = BAY_POLY[i], BAY_POLY[(i + 1) % n]
        L = math.hypot(q[0] - p[0], q[1] - p[1])
        hl = L / 2 - fb
        cuts.append(_face_xf(box(-hl, hl, -th - 0.5, 0.5, zb + fb, zt - fb), p, q))
        bars.append(_face_xf(box(-mw / 2, mw / 2, -th - 0.1, -0.3, zb + fb - 0.1, zt - fb + 0.1), p, q))
        bars.append(_face_xf(box(-hl - 0.1, hl + 0.1, -th - 0.1, -0.3, 19.0 - mw / 2, 19.0 + mw / 2), p, q))
    frame = D(frame, cuts) + U(bars)
    # second shelf at transom level (touches the glazing frame in front and the sides)
    sh = fdm_min(0.6, 1.0)
    shelf = box(4.0, 15.0, -12.9, -9.0, 19.0 - sh, 19.0)
    # bottles on the sill and on the second shelf
    items = []
    sill = [("b", 6.3, -11.4, 1.0, 2.9), ("b", 8.0, -12.0, 0.8, 2.5), ("j", 9.9, -11.0, 0, 0), ("b", 11.7, -12.0, 1.1, 2.9),
            ("b", 13.2, -11.0, 0.9, 2.7), ("b", 7.4, -9.9, 1.3, 2.9), ("j", 12.0, fdm_pick(-9.9, -9.8), 0, 0), ("b", 10.0, -9.8, 0.9, 2.4),
            ("b", 5.9, -9.9, 0.8, 2.6)]
    for k, x, y, r, h in sill:
        items.append(_jar(x, y, zb) if k == "j" else _bottle(x, y, zb, r, h))
    # FDM: the jar at y -9.8 and the 8.8 shelf bottle at y -11.5 clear what they only touched (bottle side / transom) (#507)
    for x, y, r, h in ((6.5, -11.0, 1.0, 3.0), (8.8, fdm_pick(-11.6, -11.5), 0.9, 2.6), (11.0, -11.0, 1.2, 3.2), (13.0, -11.4, 0.8, 2.8)):
        items.append(_bottle(x, y, 19.0, r, h))
    # lean-to roof: hull of the plan outline at the glazed top and a strip against the wall at z 30
    roof = _hull(_plan(BAY_POLY, zt - 0.1, zt), box(2.5, 16.5, -9.2, -8.9, 30.0, 30.01))
    return U([base, frame, shelf, roof] + items)


def _bundle(x, y, zt, rng):
    """Herb bundle hung from a pole at height zt: cord, tied band and an inverted bunch with stem grooves."""
    s = rng.uniform(0.9, 1.15)
    L = rng.uniform(3.5, 4.5)
    zc = zt - 1.2
    # FDM: 18 segments, so no cord edge runs along the line where the 1.0 mm cord meets the pole surface (#507)
    cord = rod((x, y, zt), (x, y, zt - 1.0), config.r_haft(0.45), fdm_pick(None, 18))
    band = cyl(x, y, zt - 1.5, 0.9, fdm_min(0.6, 1.0), 24)
    small = _ell(x, y, zc, 0.8, 0.8, 0.8, 16)
    rx, ry, rz = 1.6 * s, 1.2 * s, 1.0 * s
    big = _ell(x, y, zc - L, rx, ry, rz, 20)
    bunch = _hull(small, big)
    if not config.FDM:
        g = U([box(0.82, 2.0, -0.1, 0.1, -3.0, 3.0).rotate((0, 0, a)) for a in (0, 120, 240)]).scale((rx, ry, 1.0))
        bunch = bunch - g.translate((x, y, zc - L))
    return U([cord, band, bunch])


def _bracket(x, y_wall, y_pole, zp, rp):
    """Iron L bracket: an arm from the wall under the pole and an upstand beyond it, 0.8 mm thick (1.0 FDM)."""
    bt = fdm_min(0.8, 1.0)
    bw = fdm_min(1.0, 1.2)
    sgn = -1.0 if y_pole < y_wall else 1.0
    y_out = y_pole + sgn * (rp + bt - 0.1)
    arm = box(x - bw / 2, x + bw / 2, min(y_wall, y_out), max(y_wall, y_out), zp - rp - bt + 0.1, zp - rp + 0.1)
    up = box(x - bw / 2, x + bw / 2, min(y_pole + sgn * (rp - 0.1), y_out), max(y_pole + sgn * (rp - 0.1), y_out), zp - rp - bt + 0.1, zp + 0.3)
    return U([arm, up])


def _dryers(rng):
    """Drying poles under the eaves: a long pole along the front wall and a short one on the west end wall,
    each on iron brackets with hanging herb bundles."""
    rp = config.r_haft(0.6)
    zp = 32.6
    parts = []
    yp = -10.8
    parts.append(rod((-19.0, yp, zp), (19.0, yp, zp), rp, config.seg(24)))
    for x in (-17.0, 0.0, 17.0):
        parts.append(_bracket(x, -9.3, yp, zp, rp))
    door_lo, door_hi = DOOR_U - 5.5, DOOR_U + 5.5
    xs = [x for x in np.linspace(-18.5, 18.5, 13) if not (door_lo - 0.4 < x < door_hi + 0.4)]
    for x in xs[:9]:
        parts.append(_bundle(float(x), yp, zp - rp * 0.5, rng))
    # short pole on the west end wall (outer face x = -20), bundles over the clear stretch of wall
    xe = -21.8
    parts.append(rod((xe, 12.0, zp - 1.6), (xe, 20.0, zp - 1.6), rp))
    for y in (12.5, 19.5):
        parts.append(_bracket_end(y, -20.3, xe, zp - 1.6, rp))
    for y in (13.5, 16.0, 18.5):
        parts.append(_bundle(xe, y, zp - 1.6 - rp * 0.5, rng))
    return U(parts)


def _bracket_end(y, x_wall, x_pole, zp, rp):
    """Bracket for the west-end pole: the arm runs along -x from the wall to the pole."""
    bt = fdm_min(0.8, 1.0)
    bw = fdm_min(1.0, 1.6)
    x_out = x_pole - (rp + bt - 0.1)
    arm = box(x_out, x_wall, y - bw / 2, y + bw / 2, zp - rp - bt + 0.1, zp - rp + 0.1)
    up = box(x_out, x_pole - (rp - 0.1), y - bw / 2, y + bw / 2, zp - rp - bt + 0.1, zp + 0.3)
    return U([arm, up])


def _plant(kind, x, y, z, rng):
    """Herb plant rooted in soil at z: a mound of leaf blobs, an upright herb with leaf clusters, or a
    flowering herb (upright with a flower on each tip)."""
    parts = []
    if kind == 0:
        for _ in range(int(rng.integers(3, 6))):
            r = rng.uniform(0.9, 1.4)
            parts.append(_ell(x + rng.uniform(-0.8, 0.8), y + rng.uniform(-0.6, 0.6), z - 0.2, r, r, rng.uniform(1.0, 1.8), 16))
        return U(parts)
    n = int(rng.integers(3, 5))
    a0 = rng.uniform(0, 6.28)
    for k in range(n):
        a = a0 + 2 * math.pi * k / n
        sp = rng.uniform(0.5, 0.9)
        h = rng.uniform(3.0, 5.0)
        top = (x + sp * math.cos(a), y + sp * math.sin(a), z + h)
        parts.append(rod((x + 0.15 * math.cos(a), y + 0.15 * math.sin(a), z - 0.2), top, config.r_haft(0.5)))
        parts.append(_ell(top[0], top[1], top[2], 0.8, 0.8, 0.7, 14))
        if kind == 2:
            rf = fdm_pick(0.6, 0.8)
            parts.append(Manifold.sphere(rf, config.seg(16)).translate((top[0], top[1], top[2] + 0.6)))
    return U(parts)


def _bed(x0, x1, y0, y1, rows, per_row, rng):
    """Raised herb bed: plank sides with a seam groove, corner posts, soil and plants."""
    t = fdm_min(1.2, 1.4)
    z0, zt, zs = FLOOR, 6.5, 5.8
    planks = box(x0, x1, y0, y1, z0 - 0.1, zt) - box(x0 + t, x1 - t, y0 + t, y1 - t, z0 - 1.0, zt + 1.0)
    if not config.FDM:
        seam = box(x0 - 1, x1 + 1, y0 - 1, y1 + 1, 4.1, 4.4) - box(x0 + 0.3, x1 - 0.3, y0 + 0.3, y1 - 0.3, 3.0, 5.0)
        planks = planks - seam
    posts = [box(min(b0, b0 + 1.4 * s0), max(b0, b0 + 1.4 * s0), min(c0, c0 + 1.4 * s1), max(c0, c0 + 1.4 * s1), z0 - 0.1, 7.3)
             for b0, s0 in ((x0, 1), (x1, -1)) for c0, s1 in ((y0, 1), (y1, -1))]
    soil = box(x0 + t - 0.05, x1 - t + 0.05, y0 + t - 0.05, y1 - t + 0.05, z0 - 0.1, zs)
    cuts, adds = _earth(x0 + t, x1 - t, y0 + t, y1 - t, zs, rng)
    soil = D(soil, cuts)
    plants = []
    k = 0
    for r in range(rows):
        yy = y0 + t + (y1 - y0 - 2 * t) * (r + 0.5) / rows
        for c in range(per_row):
            xx = x0 + t + (x1 - x0 - 2 * t) * (c + 0.5) / per_row
            plants.append(_plant(k % 3, xx + rng.uniform(-0.2, 0.2), yy + rng.uniform(-0.2, 0.2), zs - 0.05, rng))
            k += 1
    return U([planks, soil] + adds + posts + plants)


def _worktable(rng):
    """Worktable against the west inner wall with mortar and pestle, bottles and an open book."""
    tt = fdm_min(1.2, 1.4)
    tz = FLOOR + 9.0
    x0, x1, y0, y1 = -17.7, -9.0, 3.0, 11.0
    parts = [box(x0, x1, y0, y1, tz - tt, tz)]
    for x in (x0 + 0.4, x1 - 1.6):
        for y in (y0 + 0.4, y1 - 1.6):
            parts.append(box(x, x + 1.2, y, y + 1.2, FLOOR - 0.2, tz - tt + 0.05))
    # mortar and pestle
    mx, my = -14.5, 9.2
    mr = fdm_pick(1.4, 1.8)
    mortar = cyl(mx, my, tz - 0.05, mr, 1.65, 32) - cyl(mx, my, tz + 0.65, 0.8, 1.5, 32)
    parts.append(mortar)
    parts.append(rod((mx - 0.2, my, tz + 0.8), (mx + 1.3, my + 0.6, tz + 4.0), fdm_min(0.45, 0.6)))
    for bx, by, r, h in ((-11.0, 9.0, 0.9, 3.0), (-12.5, 6.2, 1.1, 3.6), (-10.0, 6.0, 0.8, 2.6)):
        parts.append(_bottle(bx, by, tz, r, h))
    # open book: two thin pages tilted +-8 degrees about the spine
    bt = fdm_min(0.6, 1.0)
    bx, by = -15.3, 5.0
    for s in (-1, 1):
        page = box(0.0, 2.4, -1.6, 1.6, 0.0, bt) if s > 0 else box(-2.4, 0.0, -1.6, 1.6, 0.0, bt)
        parts.append(page.rotate((0, -8 * s, 0)).translate((bx, by, tz - 0.05)))
    return U(parts)


def _cot():
    """Cot against the back wall: frame, mattress, headboard and pillow."""
    f = fdm_min(0.2, 0.3)
    z = FLOOR
    frame = box(4.0, 17.6, 14.5, 18.7, z - 0.1, z + 4.0)
    mat = box(4.0 + f, 17.6 - f, 14.5 + f, 18.7 - f, z + 3.9, z + 5.2)
    head = box(fdm_pick(16.4, 16.0), 17.6, 14.5, 18.7, z + 3.9, z + 7.2)
    pillow = _ell(15.0, 16.6, z + 5.2, 1.8, 1.6, 0.9, 20) ^ box(10, 20, 10, 20, z + 5.1, z + 8)
    return U([frame, mat, head, pillow])


def _hearth():
    """Hearth ring with ash, and a cauldron on three stubby feet."""
    hx, hy = -13.0, 16.0
    ring = cyl(hx, hy, FLOOR - 0.2, fdm_pick(3.5, 3.7), 1.2, config.seg(48)) - cyl(hx, hy, FLOOR + 0.3, 2.6, 2.0, config.seg(48))
    ash = cyl(hx, hy, FLOOR - 0.2, 2.7, 0.5, config.seg(32))
    wall = fdm_pick(0.7, 1.2)
    zc = FLOOR + 3.4
    R = 2.2
    pot = Manifold.sphere(R, config.seg(40)).translate((hx, hy, zc)) ^ box(hx - 5, hx + 5, hy - 5, hy + 5, zc - 3, zc + 0.9)
    ri = R - wall
    hollow = Manifold.sphere(ri, config.seg(40)).translate((hx, hy, zc)) + cyl(hx, hy, zc, ri * 0.9, 3.0, config.seg(32))
    pot = pot - hollow
    feet = [rod((hx + 1.3 * math.cos(a), hy + 1.3 * math.sin(a), zc - 1.6), (hx + 1.5 * math.cos(a), hy + 1.5 * math.sin(a), FLOOR + 0.3),
                config.r_haft(0.5)) for a in (0.5, 2.6, 4.7)]
    return U([ring, ash, pot] + feet)


# ---- detail pass (#1755) --------------------------------------------------------------------------------------
def _billet(x0, x1, y, zc, r, rng):
    """Split firewood billet along X: a faceted (heptagonal) bar, turned at random about its axis."""
    return Manifold.cylinder(x1 - x0, r, r, 7).rotate((0, 0, rng.uniform(0, 51))).rotate((0, 90, 0)).translate((x0, y, zc))


def _lidded_jar(x, y, z):
    """Square apothecary jar for the detail-pass shelves: as _jar, with a 1.0 mm lid on FDM (the 0.45 mm lid
    overhang reads as a thin feature there)."""
    lh = fdm_pick(0.45, 1.0)
    return U([box(x - 1.0, x + 1.0, y - 1.0, y + 1.0, z - 0.05, z + 2.6), box(x - 1.1, x + 1.1, y - 1.1, y + 1.1, z + 2.55, z + 2.55 + lh)])


def _drawer_chest(x0, x1, y0, y1, h, rng):
    """Apothecary chest of small drawers against the east wall (front at x = x0, facing -x): a carcass, an
    overhanging top, a 3 x 3 grid of drawer fronts (joints cut on resin) with knobs, and jars on top."""
    tt = fdm_min(0.8, 1.5)
    ov = fdm_pick(0.4, 0.0)        # FDM: flush top, an overhanging lip reads thin at its corners
    parts = [box(x0, x1, y0, y1, FLOOR - 0.2, FLOOR + h), box(x0 - ov, x1, y0 - ov, y1 + ov, FLOOR + h - 0.05, FLOOR + h + tt)]
    cuts = []
    ny, nz = 3, 3
    zb = FLOOR + 0.8
    dy_, dz_ = (y1 - y0 - 0.8) / ny, (h - 1.4) / nz
    if not config.FDM:
        for i in range(1, ny):
            yy = y0 + 0.4 + i * dy_
            cuts.append(box(x0 - 0.3, x0 + 0.3, yy - 0.175, yy + 0.175, zb, zb + nz * dz_))
        for k in range(nz + 1):
            zz = zb + k * dz_
            cuts.append(box(x0 - 0.3, x0 + 0.3, y0 + 0.4, y1 - 0.4, zz - 0.175, zz + 0.175))
    kr = fdm_pick(0.45, 0.6)
    knobs = [_ell(x0 - 0.2, y0 + 0.4 + (i + 0.5) * dy_, zb + (k + 0.5) * dz_, kr, kr, kr, 12) for i in range(ny) for k in range(nz)]
    zt = FLOOR + h + tt
    xm = (x0 + x1) / 2 - 0.2
    goods = [_lidded_jar(xm, y0 + 1.8, zt), _bottle(xm, (y0 + y1) / 2, zt, 0.8, 2.4), _lidded_jar(xm, y1 - 1.8, zt),
             _bottle(xm - 0.4, (y0 + y1) / 2 + 2.1, zt, 0.6, 1.8, stopper=False)]
    return U([D(U(parts), cuts)] + knobs + goods)


def _wall_shelf(x0, x1, y_wall, z):
    """Plank shelf on the back wall (inner face y_wall, room at -y) on two brackets, with two jars and two
    bottles."""
    st = fdm_min(0.9, 1.4)
    dp = 2.4
    parts = [box(x0, x1, y_wall - dp, y_wall + 0.1, z - st, z)]
    parts += [prism([(y_wall + 0.05, z - st + 0.05), (y_wall - dp + 0.4, z - st + 0.05), (y_wall + 0.05, z - 3.0)],
                    x - fdm_min(0.4, 0.5), x + fdm_min(0.4, 0.5))
              for x in (x0 + 0.9, x1 - 0.9)]
    ym = y_wall - dp / 2
    parts += [_lidded_jar(x0 + 1.4, ym, z), _bottle(x0 + 3.6, ym, z, 0.8, 2.6), _lidded_jar(x1 - 3.4, ym, z), _bottle(x1 - 1.3, ym, z, 0.7, 2.0)]
    return U(parts)


def _stool(x, y, r=1.5, h=4.5):
    """Three-legged stool: a round seat on splayed legs."""
    st = fdm_min(0.9, 1.2)
    seat = cyl(x, y, FLOOR + h - st, r, st, 24)
    legs = [rod((x + 0.8 * r * math.cos(a), y + 0.8 * r * math.sin(a), FLOOR + h - st + 0.2),
                (x + 1.1 * r * math.cos(a), y + 1.1 * r * math.sin(a), FLOOR - 0.2), config.r_haft(0.5)) for a in (0.3, 2.4, 4.5)]
    return U([seat] + legs)


def _washstand(x, y):
    """Square washstand: a top on four legs with a low shelf, a basin (hollow on resin) and an ewer."""
    h = 7.0
    tt = fdm_min(0.9, 1.2)
    a = 1.6
    parts = [box(x - a, x + a, y - a, y + a, FLOOR + h - tt, FLOOR + h),
             box(x - a + 0.4, x + a - 0.4, y - a + 0.4, y + a - 0.4, FLOOR + 1.6, FLOOR + 1.6 + tt)]
    parts += [box(x + sx * (a - 0.5) - 0.5, x + sx * (a - 0.5) + 0.5, y + sy * (a - 0.5) - 0.5, y + sy * (a - 0.5) + 0.5,
                  FLOOR - 0.2, FLOOR + h - tt + 0.05) for sx in (-1, 1) for sy in (-1, 1)]
    zt = FLOOR + h
    bx, by = x - 0.2, y - 0.2                       # basin rim stays inside the top (half-width a = 1.6)
    basin = cyl(bx, by, zt - 0.05, fdm_pick(1.2, 1.35), fdm_pick(0.9, 1.1), 32, r2=fdm_pick(1.35, 1.35))
    if not config.FDM:
        basin = basin - cyl(bx, by, zt + 0.35, 0.7, 1.0, 32, r2=0.75)
    prof = [(0.0, 0.0), (0.6, 0.0), (0.75, 0.9), (0.45, 1.8), (0.55, 2.4), (0.0, 2.4)]
    ewer = Manifold.revolve(CrossSection([prof]), config.seg(24)).translate((x + 0.9, y + 0.9, zt - 0.05))
    return U(parts + [basin, ewer])


def _rug(x0, x1, y0, y1):
    """Woven rug on the floor: a slab sunk into the flag joints under it, with a border groove on resin."""
    rug = box(x0, x1, y0, y1, FLOOR - 0.5, FLOOR + fdm_pick(0.45, 0.8))
    if not config.FDM:
        g = box(x0 + 0.9, x1 - 0.9, y0 + 0.9, y1 - 0.9, FLOOR + 0.25, FLOOR + 1) - \
            box(x0 + 1.25, x1 - 1.25, y0 + 1.25, y1 - 1.25, FLOOR, FLOOR + 2)
        rug = rug - g
    return rug


def _herb_basket(x, y, rng):
    """Low round basket heaped with cut herbs: a flared body with a rolled rim and a cluster of leafy lumps."""
    r, h = 1.8, 2.4
    body = cyl(x, y, FLOOR - 0.2, r - 0.2, h + 0.2, 28, r2=r)
    rim = cyl(x, y, FLOOR + h - fdm_pick(0.8, 1.2), r + 0.35, fdm_pick(0.8, 1.2), 28)
    heap = [_ell(x + rng.uniform(-0.7, 0.7), y + rng.uniform(-0.7, 0.7), FLOOR + h + rng.uniform(-0.1, 0.4), 0.9, 0.8, 0.7, 12)
            for _ in range(6)]
    return U([body, rim] + heap)


def _water_butt(x, y, r=2.2, h=6.5, rng=None):
    """Water butt against a wall: a tapered coopered body with two hoops, stave joints that run out at the
    rim (resin), and the water standing 0.6 mm below a 1.0 mm rim."""
    body = cyl(x, y, 1.8, r - 0.2, h, config.seg(40), r2=r)
    zt = 1.8 + h
    wall = fdm_pick(1.0, 1.3)
    body = body - cyl(x, y, zt - 0.6, r - wall, 1.0, config.seg(40))
    if not config.FDM:
        body = D(body, [box(-0.12, 0.12, -r - 1, 0, 0.5, h + 1).rotate((0, 0, 360.0 * k / 14 + rng.uniform(-4, 4))).translate((x, y, 1.8))
                        ^ (cyl(x, y, 1.0, r + 1, h + 2, 40) - cyl(x, y, 0.0, r - 0.5, h + 4, 40)) for k in range(14)])
    hb = fdm_min(0.7, 1.0)
    hoops = [cyl(x, y, 1.8 + zc, r - 0.2 + 0.2 * zc / h + 0.3, hb, config.seg(40)) for zc in (1.0, h - 1.8)]
    return U([body] + hoops)


def _skep(x, y, rng):
    """Straw bee skep on a plank stand: a dome of stacked coil rolls, a knob on top and an entrance notch
    facing +x."""
    st = fdm_min(1.0, 1.2)
    zs = 2.0 + 3.6
    stand = [box(x - 1.9, x + 1.9, y - 1.9, y + 1.9, zs - st, zs)]
    stand += [box(x + sx * 1.3 - 0.5, x + sx * 1.3 + 0.5, y + sy * 1.3 - 0.5, y + sy * 1.3 + 0.5, 1.8, zs - st + 0.05)
              for sx in (-1, 1) for sy in (-1, 1)]
    coils = []
    z = zs + 0.45
    for k, rk in enumerate((1.75, 1.7, 1.55, 1.3, 0.95, 0.55)):
        coils.append(_ell(x, y, z, rk, rk, 0.55, 28))
        z += 0.75
    coils.append(cyl(x, y, zs - 0.05, 1.65, 0.5, 28))
    knob = _ell(x, y, z - 0.2, 0.45, 0.45, 0.45, 12)
    skep = U(coils + [knob]) - box(x + 0.8, x + 2.5, y - 0.6, y + 0.6, zs - 0.1, zs + 0.9)
    return U(stand + [skep])


def healer(seed=159):
    """Healer's cottage, 2x2. Half-timber walls on a fieldstone plinth with a front door, shuttered side
    windows and a stone-based three-sided bay window (bottles on two shelves) at the front; herb bundles dry on
    poles under the front and west eaves; raised herb beds, stepping stones and a path in front; worktable,
    cot and hearth with cauldron inside. Two pieces: cottage and a removable thatched roof."""
    rng = np.random.default_rng(seed)
    w, d, hw = 40.0, 30.0, 36.0
    dy = 6.0

    # ---- earth base slab, textured in front of the house; herb beds and path left clear
    slab = box(-24.4, 24.4, -24.4, 24.4, 0, 2.0)
    bed_l = (-23.0, -14.5, -23.5, -16.0)
    bed_r = (-3.5, 23.0, -23.5, -16.0)
    path = (-14.5, -3.5, -23.4, -9.0)
    cuts, adds = _earth(-23.4, 23.4, -23.4, -12.0, 2.0, rng, holes=(bed_l, bed_r, path))
    slab = D(slab, cuts) + U(adds)

    # ---- walls: door and bay on the front (bay opening cut below), shuttered side windows
    faces = {"front": [{"kind": "door", "u": DOOR_U, "z0": FLOOR, "w": 11.0, "h": 31.0, "leaf": "left"}],
             "left": [{"kind": "window", "u": 0.0, "z0": 15.0, "w": 7.0, "h": 9.0, "shutters": True}],
             "right": [{"kind": "window", "u": 0.0, "z0": 15.0, "w": 7.0, "h": 9.0, "shutters": True}],
             "back": [{"kind": "window", "u": 8.0, "z0": 15.0, "w": 7.0, "h": 9.0, "shutters": False}]}
    body = walls(w, d, hw, faces, "timber", rng, plinth=6.0).translate((0, dy, 0))
    body = body - box(3.0, 16.0, -10.0, -6.5, 13.0, 25.0)               # bay opening through the front wall
    shell = U([slab, body]) - floor_flags(w, d, FLOOR, rng, size=4.6).translate((0, dy, 0))
    parts = [shell, _bay(rng), _dryers(rng)]

    # ---- front garden: raised beds and stepping stones along the path
    parts.append(_bed(*bed_l[:2], *bed_l[2:], 3, 3, rng))
    parts.append(_bed(*bed_r[:2], *bed_r[2:], 2, 6, rng))
    rz = fdm_pick(0.5, 1.0)
    for sx, sy in ((-9.4, -21.3), (-8.6, -18.4), (-7.9, -15.6), (-7.2, -12.8), (-6.6, -10.4)):
        parts.append(_ell(sx, sy, 2.0, 2.0, 1.6, rz, 20))

    # ---- interior
    parts += [_worktable(rng), _cot(), _hearth()]
    # detail pass (#1755): a separate random stream, so the walls' textures keep their sequence
    drng = np.random.default_rng(seed + 7)
    parts += [_drawer_chest(14.4, 17.7, 0.5, 11.5, 8.6, drng), _wall_shelf(-3.6, 3.6, 18.6, FLOOR + 13.0),
              _stool(5.6, 11.6), _washstand(10.2, 12.0), _rug(-6.5, 5.5, -2.0, 8.0), _herb_basket(-7.2, 9.8, drng)]
    rp = config.r_haft(0.6)
    parts.append(rod((-17.8, 4.0, 30.0), (17.8, 4.0, 30.0), rp))            # drying pole across the room, ends in the walls
    parts += [_bundle(float(x), 4.0, 30.0 - rp * 0.5, drng) for x in (-12.5, -7.5, -2.5, 2.5, 7.5)]
    parts += [_billet(-8.6, -4.2, 17.4, FLOOR + 0.9, 1.0, drng), _billet(-8.4, -4.0, 15.6, FLOOR + 0.9, 1.0, drng),
              _billet(-8.2, -4.4, 16.5, FLOOR + 2.4, 1.0, drng)]
    parts += [_water_butt(22.1, -4.0, rng=drng), _skep(22.1, 15.8, drng)]
    cottage = U(parts)

    # ---- removable thatch roof
    roof, _ = gable_roof(w, d, hw, np.random.default_rng(seed + 1), pitch=52, kind="thatch", gable="timber")
    return {"cottage": cottage, "roof": roof.translate((0, dy, 0))}


healer.open_view = (("roof",),)
healer.open_el = 75.0   # walls hide the floor from the default 55-degree interior camera


HEALER = {
    "rustic_apothecary": ("Healer's Cottage", (2, 2), healer),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/healer.py",
#  "items": [
#   {"id": "village:rustic_apothecary", "name": "Healer's Cottage", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/rustic_apothecary.jpg", "function": "healer",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
