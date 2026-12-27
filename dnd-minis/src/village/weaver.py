"""Rustic Town Weaver's Cottage (#160, set #146). A half-timber cottage on a fieldstone plinth with a wide
mullioned workshop window in the front wall through which a floor loom (warp, heddle, reed, treadles, cloth
beam) can be seen, a rack of cloth bolts on the west wall and a worktable of wool skeins and shears at the
back. Outside by the door: stacked wool bales on the packed-earth yard and a spinning wheel with its stool.
Detail pass: a yarn swift and a peg rail of hanging hanks inside, two dye tubs and a drying line with cloth and
hanks on the yard. Two pieces: cottage and a removable shingle gable roof. Builder returns {piece_name: Manifold} in assembled
position and is registered in buildings.BUILDINGS."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.carpenter import _earth, _ell
from village.vkit import (FLOOR, T, D, U, box, cyl, cyl_x, cyl_y, door_leaf, floorboards, gable_roof, rod, walls)
from village.vkit_fit import make_room

BODY_DY = 6.5       # body shifted back so the yard lies in front of it


def _hull(*parts):
    return Manifold.batch_hull(list(parts))


def _rbox(x0, x1, y0, y1, z0, z1, r=1.0):
    """Rounded box: hull of eight small spheres at the corners (a bale)."""
    sp = Manifold.sphere(r, config.seg(16))
    return _hull(*[sp.translate((x, y, z)) for x in (x0 + r, x1 - r) for y in (y0 + r, y1 - r) for z in (z0 + r, z1 - r)])


def _bale(x0, x1, y0, y1, z0, z1, axis, rng):
    """Wool bale with two cord bands round its short axis (bands stand 0.3 mm proud) and, in resin,
    random tufts poking out of the top face. axis: 'x' or 'y' = the long direction."""
    b = _rbox(x0, x1, y0, y1, z0, z1)
    bw = fdm_min(0.7, 1.0)
    parts = [b]
    L = (x1 - x0) if axis == "x" else (y1 - y0)
    for f in (0.25, 0.75):
        c = f * L - bw / 2
        if axis == "x":
            parts.append(box(x0 + c, x0 + c + bw, y0 - 0.3, y1 + 0.3, z0 + 0.4, z1 + 0.3))
        else:
            parts.append(box(x0 - 0.3, x1 + 0.3, y0 + c, y0 + c + bw, z0 + 0.4, z1 + 0.3))
    if not config.FDM:
        for _ in range(5):
            parts.append(_ell(rng.uniform(x0 + 1.5, x1 - 1.5), rng.uniform(y0 + 1.5, y1 - 1.5), z1 - 0.1,
                              0.5, 0.5, 0.45, 12))
    return U(parts)


def _loom(rng):
    """Floor loom in world coordinates (frame x -16..2, y -4..6): four posts with side rails, breast
    beam, warp beam, cloth beam with wound cloth, the warp sheet with its woven part, heddle harness,
    reed in its swinging beater, two treadles and a shuttle on the cloth."""
    F = FLOOR
    rh = config.r_haft(0.45)
    parts = []
    for x in (-16.0, 2.0):
        for y in (-4.0, 6.0):
            parts.append(box(x - 0.7, x + 0.7, y - 0.7, y + 0.7, F - 0.1, F + 17.0))
        for z in (1.0, 16.0):
            parts.append(box(x - 0.6, x + 0.6, -4.0, 6.0, F + z - 0.6, F + z + 0.6))
    for y in (-4.0, 6.0):       # top ties so the frame is a box
        parts.append(box(-16.0, 2.0, y - 0.6, y + 0.6, F + 16.0 - 0.6, F + 16.0 + 0.6))
    parts.append(box(-16.0, 2.0, -4.7, -3.3, F + 8.0, F + 9.4))                  # breast beam
    warp = cyl_x(6.0, F + 10.0, 1.2, -16.0, 2.0)
    if not config.FDM:                                                          # wound warp bands
        for xb in (-12.0, -7.0, -2.0):
            warp = warp + (cyl_x(6.0, F + 10.0, 1.35, xb, xb + 0.6) - cyl_x(6.0, F + 10.0, 1.0, xb - 1, xb + 2))
    parts.append(warp)
    parts.append(cyl_x(-3.6, F + 5.0, 1.4, -16.0, 2.0))                          # cloth beam
    parts.append(cyl_x(-3.6, F + 5.0, 1.9, -14.0, 0.0))                          # wound cloth
    # warp sheet from the breast beam to the warp beam
    t = fdm_min(0.8, 1.1)
    za, zb = F + 9.4, F + 10.4
    sheet = _hull(box(-14.0, 0.0, -3.6, -3.0, za - t, za), box(-14.0, 0.0, 4.4, 5.0, zb - t, zb))
    zt = lambda y: za + (zb - za) * (y + 3.3) / 8.3
    if not config.FDM:
        cuts = []
        for x in np.arange(-13.0, -0.5, 1.0):        # warp threads along Y on the open part
            cuts.append(_hull(box(x - 0.15, x + 0.15, -0.3, -0.29, zt(-0.3) - 0.3, zt(-0.3) + 1),
                              box(x - 0.15, x + 0.15, 4.8, 4.81, zt(4.8) - 0.3, zt(4.8) + 1)))
        for y in np.arange(-3.0, -0.4, 1.0):         # woven part: cross grooves along X
            cuts.append(box(-13.7, -0.3, y - 0.15, y + 0.15, zt(y) - 0.3, zt(y) + 1))
        sheet = D(sheet, cuts)
    parts.append(sheet)
    # heddle harness hung from the top rails; reed in the beater on pivot rods to the bottom rails
    rb = fdm_pick(0.7, 0.8)
    for y, zs, hung in ((1.5, (12.0, 16.5), True), (-1.5, (10.2, 14.0), False)):
        for z in zs:
            parts.append(cyl_x(y, F + z, rb, -15.0, 1.0, config.seg(24)))
        for x in (-14.5, 0.5):
            parts.append(rod((x, y, F + zs[0]), (x, y, F + zs[1]), rb))
        for sx, xe in ((-1, -15.0), (1, 1.0)):
            xr = -16.0 if sx < 0 else 2.0
            if hung:
                parts.append(rod((xr, y, F + 16.0), (xe, y, F + zs[1]), rh))
            else:
                parts.append(rod((xr, y, F + 1.0), (xe, y, F + zs[0]), rh))
    for x in (-9.0, -5.0):                                                      # treadles
        parts.append(box(-0.6, 0.6, 0.0, 9.0, 0.0, fdm_min(0.8, 1.0)).rotate((6, 0, 0)).translate((x, 0.0, F - 0.1)))
        parts.append(rod((x, 4.0, F + 0.4), (x, 1.5, F + 10.2), rh))             # tie up to the harness
    parts.append(_ell(-7.0, -2.8, F + 9.5, 2.0, fdm_pick(0.6, 1.0), 0.5 if not config.FDM else 0.55, 16))  # shuttle
    return U(parts)


def _cloth_rack(rng):
    """Two upright ladders against the west wall (inner face x = -18.6) with three levels of cross arms;
    two bolts of cloth lie along Y on each level."""
    F = FLOOR
    parts = []
    for y in (9.5, 18.5):
        for x in (-18.4, -14.6):
            parts.append(box(x - 0.6, x + 0.6, y - 0.6, y + 0.6, F - 0.1, F + 20.0))
        for z in (6.0, 12.0, 18.0):
            parts.append(box(-18.4, -14.6, y - 0.6, y + 0.6, F + z - 0.6, F + z + 0.6))
    for k, z in enumerate((6.0, 12.0, 18.0)):
        for j, x in enumerate((-17.4, -15.4)):
            r = 1.9 if j == 0 else 1.5
            cz = F + z + 0.6 + r - 0.1
            b = cyl_y(x, cz, r, 9.0, 19.0, config.seg(32))
            if not config.FDM:
                cuts = []
                for y in (9.9, 18.1):               # spiral hints near each end
                    cuts.append(cyl_y(x, cz, r + 1, y, y + 0.3) - cyl_y(x, cz, r - 0.3, y - 1, y + 2))
                cuts.append(box(x - 0.15, x + 0.15, 9.8, 18.2, cz + r - 0.3, cz + r + 1))     # free edge
                b = D(b, cuts)
            parts.append(b)
    return U(parts)


def _worktable():
    """Worktable against the back wall: wool basket with skeins, shears and a folded cloth stack."""
    F = FLOOR
    tt = fdm_min(1.2, 1.4)
    zt = F + 9.0
    parts = [box(4.0, 17.6, 15.0, 19.3, zt - tt, zt)]
    for x in (4.0, 16.4):
        for y in (15.0, 18.1):
            parts.append(box(x, x + 1.2, y, y + 1.2, F - 0.1, zt - tt + 0.05))
    w = fdm_min(0.8, 1.1)
    basket = cyl(7.0, 17.0, zt - 0.05, 2.0, 1.65) - cyl(7.0, 17.0, zt + fdm_min(0.6, 0.8), 2.0 - w, 3)
    parts.append(basket)
    for dx, dy in ((-0.5, -0.3), (0.5, 0.2), (0.0, 0.6)):
        parts.append(_ell(7.0 + dx, 17.0 + dy, zt + 1.4, 0.8, 0.6 if not config.FDM else 0.7, 0.7, 14))
    st = fdm_min(0.6, 1.0)
    sw = fdm_min(0.8, 1.0)
    for a in (15, -15):
        parts.append(box(-2.0, 2.0, -sw / 2, sw / 2, 0, st).rotate((0, 0, a)).translate((10.2, 17.0, zt - 0.05)))
    ct = fdm_min(0.7, 1.0)
    for k, (dx, dy) in enumerate(((0.0, 0.0), (0.3, -0.2), (-0.2, 0.2))):
        parts.append(box(12.3 + dx, 17.3 + dx, 15.5 + dy, 18.5 + dy, zt + k * (ct - 0.05) - 0.05, zt + (k + 1) * ct - k * 0.05))
    return U(parts)


def _wheel(rng):
    """Spinning wheel on a slanted bench beside the door, with its treadle, a mother-of-all with bobbin, and a
    stool."""
    rh = config.r_haft(0.45)
    rl = config.r_haft(0.6)
    zb = 5.0
    parts = [box(3.5, 11.5, -18.5, -15.5, zb, zb + 1.2)]
    for (x0, y0), (x1, y1) in (((4.6, -18.0), (3.6, -19.4)), ((10.4, -18.0), (11.4, -19.4)), ((7.5, -16.0), (7.5, -14.4))):
        parts.append(rod((x0, y0, zb + 0.1), (x1, y1, FLOOR - 0.2), rl))
    uw = fdm_min(1.0, 1.2)
    xc, yc, zc, R = 7.5, -17.1, 11.6, 5.0
    for y in (-18.2, -16.0):
        parts.append(box(xc - uw / 2, xc + uw / 2, y - uw / 2, y + uw / 2, zb + 1.1, 13.0))
    th = fdm_min(0.8, 1.1)
    rimw = fdm_min(0.8, 1.1)
    parts.append(cyl_y(xc, zc, R, yc - th / 2, yc + th / 2, config.seg(64)) -
                 cyl_y(xc, zc, R - rimw, yc - th, yc + th, config.seg(64)))
    sp = fdm_min(0.6, 1.0)
    for k in range(8):
        parts.append(box(0.5, R - rimw + 0.2, -th / 2, th / 2, -sp / 2, sp / 2).rotate((0, 45.0 * k, 0)).translate((xc, yc, zc)))
    parts.append(cyl_y(xc, zc, 1.0, yc - th / 2, yc + th / 2, 24))
    parts.append(rod((xc, -18.5, zc), (xc, -15.7, zc), config.r_haft(0.5)))                 # axle
    # mother-of-all with bobbin on a post at the -x end of the bench
    parts.append(box(3.4, 4.6, yc - uw / 2, yc + uw / 2, zb + 1.1, 7.1))
    parts.append(box(2.9, 4.9, yc - 0.6 - fdm_pick(0, 0.1), yc + 0.6 + fdm_pick(0, 0.1), 7.0, 7.0 + fdm_min(1.2, 1.2)))
    parts.append(cyl_x(yc, 7.6, 0.8, 0.7, 3.0, 24))
    # treadle on the ground, linked to the crank
    parts.append(box(5.5, 9.5, -18.1, -16.1, FLOOR - 0.1, FLOOR + fdm_min(0.6, 1.0)))
    parts.append(rod((7.9, yc, FLOOR + 0.3), (7.9, yc, zc - 0.5), rh))
    # stool
    sx, sy = 5.0, -21.0
    parts.append(cyl(sx, sy, 6.0, 2.4, 1.0, 32))
    for a in (90, 210, 330):
        ar = math.radians(a)
        parts.append(rod((sx + 1.2 * math.cos(ar), sy + 1.2 * math.sin(ar), 6.1),
                         (sx + 2.9 * math.cos(ar), sy + 2.9 * math.sin(ar), FLOOR - 0.2), rl))
    return U(parts)


def _swift():
    """Umbrella yarn swift standing on the floor inside the door: a tripod foot, a turned post, two
    crossed arms with upright pegs at their ends and a skein of yarn stretched round the pegs."""
    F = FLOOR
    xc, yc = 11.5, 6.0
    rl = config.r_haft(0.6)
    rp = config.r_haft(0.55)
    zt = F + 12.0
    parts = [cyl(xc, yc, F + 1.2, 0.9, zt - F - 1.2, 24)]                       # post
    parts.append(cyl(xc, yc, F + 5.0, 1.15, 0.8, 24))                           # turned collar
    for a in (30, 150, 270):                                                    # tripod feet
        ar = math.radians(a)
        parts.append(rod((xc, yc, F + 1.8), (xc + 3.2 * math.cos(ar), yc + 3.2 * math.sin(ar), F - 0.1), rl))
    aw = fdm_min(0.8, 1.1)
    R = 3.4
    for a in (45, -45):                                                         # crossed arms
        parts.append(box(-R - 0.4, R + 0.4, -aw / 2, aw / 2, -aw / 2, aw / 2).rotate((0, 0, a)).translate((xc, yc, zt)))
    pegs = [(xc + R * math.cos(math.radians(a)), yc + R * math.sin(math.radians(a))) for a in (45, 135, 225, 315)]
    for x, y in pegs:
        parts.append(cyl(x, y, zt - 0.3, rp, 2.6, 16))
    parts.append(cyl(xc, yc, zt - 0.4, 1.2, 1.4, 24))                           # hub
    # skein: a band round the four pegs, 1.2 mm deep
    sw = fdm_min(0.7, 1.0)
    band = _hull(*[cyl(x, y, zt + 0.6, rp + sw, 1.3, 16) for x, y in pegs]) - \
        _hull(*[cyl(x, y, zt, rp, 3.0, 16) for x, y in pegs])
    parts.append(band)
    return U(parts)


def _hank_rail():
    """Peg rail on the east wall (inner face x = 18.6) with twisted hanks of yarn hanging from four pegs."""
    F = FLOOR
    zr = F + 20.0
    parts = [box(17.4, 18.8, -1.0, 13.0, zr - 0.8, zr + 0.8)]
    rp = config.r_haft(0.5)
    for k, y in enumerate((1.0, 4.5, 8.0, 11.5)):
        parts.append(rod((17.6, y, zr), (15.9, y, zr + 0.6), rp))
        L = 5.0 + 0.8 * (k % 2)
        hank = _ell(16.9, y, zr - L / 2, 0.85, 1.0, L / 2 + 0.3, 20)
        if not config.FDM:                                                      # twist grooves
            cuts = [box(15.5, 16.25, -0.15, 0.15, -0.8, 0.8).rotate((35, 0, 0)).translate((0, y, zr - L / 2 + dz))
                    for dz in (-1.6, -0.5, 0.6, 1.7)]
            hank = D(hank, cuts)
        parts.append(hank)
        parts.append(_ell(16.6, y, zr - 0.2, 0.9, 1.0, 0.9, 16))              # loop over the peg
    return U(parts)


def _dye_tub(x, y, r, h, stick):
    """Coopered dye tub on the yard: stave grooves (resin), two hoops, dye standing 0.9 mm under the rim
    and, if stick, a stirring stick leaning on the rim."""
    F = FLOOR
    w = fdm_min(0.8, 1.1)
    tub = cyl(x, y, F - 0.1, r * 0.9, h + 0.1, 48, r2=r)
    tub = tub - cyl(x, y, F + h - 0.9, r - w, 2.0, 48)
    if not config.FDM:
        tub = D(tub, [box(-0.12, 0.12, r - 0.25, r + 0.5, F + 0.3, F + h - 0.3).rotate((0, 0, a)).translate((x, y, 0))
                      for a in range(0, 360, 24)])
    parts = [tub]
    for f in (0.22, 0.75):
        z = F + f * h
        rr = r * (0.9 + 0.1 * f)
        parts.append(cyl(x, y, z - 0.4, rr + 0.3, 0.8, 48) - cyl(x, y, z - 1, rr - 0.4, 2, 48))
    if not config.FDM:                                                          # ripples on the dye
        parts.append(cyl(x + 0.6, y, F + h - 0.95, r * 0.35, 0.2, 32) - cyl(x + 0.6, y, F + h - 1.2, r * 0.35 - 0.35, 0.6, 32))
    if stick:
        rs = config.r_haft(0.5)
        parts.append(rod((x - r * 0.3, y + r * 0.2, F + h - 2.5), (x + r + 1.6, y - r * 0.4, F + h + 3.5), rs))
    return U(parts)


def _drying_line():
    """Drying line along the west edge of the yard: two posts with a line between them; three hanks of
    dyed yarn and a length of cloth hang over it."""
    F = FLOOR
    x = -22.0
    ya, yb = -22.6, -12.6
    zl = F + 15.0
    rl = config.r_haft(0.45)
    parts = []
    for y in (ya, yb):
        parts.append(box(x - 0.7, x + 0.7, y - 0.7, y + 0.7, F - 0.1, zl + 1.2))
        parts.append(box(x - 0.8, x + 0.8, y - 0.8, y + 0.8, F - 0.1, F + 1.0))   # trodden earth collar
    parts.append(rod((x, ya, zl), (x, yb, zl), rl))
    ct = fdm_min(0.8, 1.1)
    cloth = box(x - ct / 2, x + ct / 2, -21.4, -17.4, zl - 7.5, zl + 0.2)       # cloth hung flat
    cloth = cloth + _ell(x, -19.4, zl, ct / 2 + 0.25, 2.0, 0.6, 16)
    if not config.FDM:                                                          # hem and a fold line
        xg = x + ct / 2 - 0.3                                                   # grooves on the yard face only
        cloth = D(cloth, [box(xg, x + 1, -21.5, -17.3, zl - 6.6, zl - 6.4),
                          box(xg, x + 1, -19.55, -19.25, zl - 6.3, zl - 0.8)])
    parts.append(cloth)
    for y in (-15.9, -14.0):
        parts.append(_ell(x, y, zl - 2.6, 0.75, 0.75, 2.8, 16))
        parts.append(_ell(x, y, zl - 0.1, 0.8, 0.8, 0.7, 12))
    return U(parts)


@make_room(("cottage", "roof"))
def weaver(seed=160):
    """Weaver's cottage, 2x2. Half-timber walls on a fieldstone plinth, a door in the front wall right of a
    wide mullioned workshop window (stone sill with drip chamfer, timber lintel, transom) that shows a floor
    loom behind it; a cloth-bolt rack on the west wall and a worktable at the back. Outside by the door: three
    wool bales and a spinning wheel with stool. Two pieces: cottage and a removable 50-degree shingle roof."""
    rng = np.random.default_rng(seed)
    w, d, hw = 42.0, 30.0, 34.0
    faces = {"front": [{"kind": "door", "u": 13.5, "z0": FLOOR, "w": 11.0, "h": 31.0}],
             "left": [{"kind": "window", "u": 0.0, "z0": 14.0, "w": 7.0, "h": 9.0, "shutters": True}],
             "back": [{"kind": "window", "u": -8.0, "z0": 14.0, "w": 7.0, "h": 9.0, "shutters": False}]}
    body = walls(w, d, hw, faces, "timber", rng, plinth=5.0) - floorboards(w, d, FLOOR, pitch=3.0)
    body = body.translate((0, BODY_DY, 0))

    # ---- wide mullioned workshop window in the front wall
    body = body - box(-17.0, 5.0, -10.0, -6.0, 12.0, 24.0)
    mw = fdm_min(0.9, 1.1)
    sill = box(-18.0, 6.0, -10.0, -8.3, 10.8, 12.0)
    sill = sill + _hull(box(-18.0, 6.0, -10.0, -8.3, 10.8, 11.0), box(-18.0, 6.0, -8.5, -8.3, 10.0, 10.01))
    lintel = box(-18.0, 6.0, -9.1, -8.3, 24.0, 25.6)
    bars = [box(x - mw / 2, x + mw / 2, -7.9, -6.7, 11.8, 24.2) for x in (-12.6, -8.2, -3.8, 0.6)]
    bars.append(box(-17.2, 5.2, -7.9, -6.7, 20.0, 20.0 + mw))
    window = U([sill, lintel] + bars + [door_leaf(7.9, 19.1, FLOOR - 0.05, FLOOR + 31.0).translate((0, -BODY_DY + BODY_DY - 8.5 + 1.2, 0))])

    # ---- base slab with the packed-earth yard
    bales_hole = (16.0, 23.0, -22.5, -13.0)
    wheel_hole = (2.5, 12.5, -23.5, -14.0)
    tub_holes = [(-9.8, -2.2, -20.8, -13.2), (-15.0, -9.6, -23.0, -17.6), (-23.4, -20.6, -23.4, -11.5)]
    base = box(-24.4, 24.4, -24.4, 24.4, 0, FLOOR)
    cuts, adds = _earth(-23.4, 23.4, -23.4, -11.5, FLOOR, rng, holes=[bales_hole, wheel_hole] + tub_holes)
    parts = [D(base, cuts)] + adds + [body, window, _loom(rng), _cloth_rack(rng), _worktable(), _wheel(rng)]
    # ---- detail pass: yarn swift and hank rail inside, dye tubs and a drying line on the yard
    parts += [_swift(), _hank_rail(), _dye_tub(-6.0, -17.0, 3.4, 5.0, True), _dye_tub(-12.3, -20.3, 2.4, 3.6, False),
              _drying_line()]

    # ---- wool bales: two side by side, the third across both on top
    ba = _bale(16.0, 23.0, -22.5, -17.5, FLOOR - 0.1, FLOOR + 4.4, "x", rng)
    bb = _bale(16.3, 22.8, -17.6, -13.1, FLOOR - 0.1, FLOOR + 3.9, "x", rng)
    bc = _bale(17.5, 22.0, -20.3, -14.3, FLOOR + 4.3, FLOOR + 8.3, "y", rng)
    parts += [ba, bb, bc]

    cottage = U(parts)
    roof, _ = gable_roof(w, d, hw, np.random.default_rng(seed + 1), pitch=50, kind="shingle", gable="timber")
    return {"cottage": cottage, "roof": roof.translate((0, BODY_DY, 0))}


weaver.open_view = (("roof",),)
weaver.open_el = 75.0   # walls hide the floor from the default 55-degree interior camera


WEAVER = {"rustic_weaver": ("Weaver's Cottage", (2, 2), weaver)}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/weaver.py",
#  "items": [
#   {"id": "village:rustic_weaver", "name": "Weaver's Cottage", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/rustic_weaver.jpg", "function": "weaver",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
