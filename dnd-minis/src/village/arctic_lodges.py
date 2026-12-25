"""Arctic Village (#188): three 2x2 pieces on snow plates, built on the shared kit
(village/arctic_kit.py).

  arctic_log_cabin     Log Cabin (#200): round-log walls with saddle-notched corners (alternate
                       courses cross at the corners and run 2.6 mm past them, end grain ringed on
                       resin), chinked seams, a framed plank door (leaf swung in) and three framed
                       windows with cross muntins and snow on the sills. Snow drifts bank against
                       the back, left and front-right walls up to the window sills. A coursed
                       stone chimney stands outside the right gable; inside, a stone fireplace with
                       a mantel and logs, a fur-covered bunk, a table with a stool, and a log
                       stack; outside, a snow-capped woodpile and a chopping block with an axe.
                       Pieces: base, roof (45-degree gable, plank eaves and gables, purlin ends,
                       snow blanket with rolled edges and lumps, notched round the chimney).
  arctic_watchtower    Ice and Stone Watchtower (#201): a coursed stone lower stage (battered
                       footing, quoins, stone door jambs and lintel with blunt icicles, arrow
                       slits, door leaf swung in; firewood and a barrel inside). Pieces: base;
                       stage (plank deck on the stone walls' locating lip, four round log posts
                       with lashings, X braces and ring beams, an inside pole ladder up to the
                       platform hatch); platform (38 mm square plank deck on the post pins with
                       a pole rail, a hatch with its lid laid open, a stone hearth slab carrying
                       an iron fire basket, spare logs and snow along the back).
  arctic_shaman_lodge  Shaman's Lodge (#202): a round sod-and-stone wall (stone footing, cut turf
                       courses on resin) with a framed door and a tied-back hide door flap; two
                       carved poles (original designs: one with stacked lozenges, a face disc and
                       a crescent; one with a spiral rib, rising wing boards and a rayed sun disc)
                       joined by a lashed cross bar hung with bone and feather charms. Inside, a
                       hearth ring, furs, a frame drum and beater, lamps and a pot, a painted hide
                       on a hoop, a spirit staff, herb bundles on pegs and a medicine chest. Pieces: base,
                       dome (hide dome with stitched seams, two binding ropes, a hem band, a smoke
                       hole with a collar and frame-pole ends, and a snow blanket on the crown
                       and windward back).

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, JoinType, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.arctic_halls import _hearth_ring, _icicle, _pot, _stone_lamp
from village.arctic_kit import SP, flat_rod, fur, snow_cap, snow_plate, stitch_seam
from village.arctic_stores import _drift
from village.desert_kit import lip, lip_gap, ring_lip, xprism
from village.mtn_beacon import fire_basket
from village.stilts import CLEAR, PIN_H, SOCKET_EXTRA, handrail, ladder, lashing, pin_r, round_pile
from village.vkit import D, U, box, cyl, cyl_x, cyl_y, prism, rod, stone_texture

G = 25.4


def _clip_plate(m):
    return m ^ box(-G, G, -G, G, 0, 200)


def _face(m, side, c):
    """Place a front-face (-Y outward, face at y = 0) local texture on a wall face.
    side: 'front' (y = c[1]), 'back', 'left' (x = c[0]), 'right'."""
    rot = {"front": 0, "back": 180, "left": -90, "right": 90}[side]
    return m.rotate((0, 0, rot)).translate((c[0], c[1], 0))


# ================================================================== #200 Log Cabin
LR = 1.6                   # log radius
LS = 2.8                   # course pitch on one wall
CX, CY = 15.0, 11.0        # log centrelines
IX, IY = CX - LR, CY - LR  # inner wall faces
ZW = SP + 34.0             # wall top (roof seat)
FZ = SP + 0.6              # floor top
DW, DH = 4.6, 31.0         # door half-width, height above the plate
WZ0, WZ1 = SP + 13.0, SP + 21.0   # window sill and head
EXT = 2.6                  # log ends past the corner crossing
CHX0, CHX1, CHY = CX + LR - 0.3, CX + LR + 6.6, 3.6   # chimney stack
ZCH = ZW + 21.0            # chimney top


def _log(p0, p1, axis, r, rng):
    """Round log along X or Y between scalar ends p0, p1; other coordinates in axis tuple
    ('x', y, zc) or ('y', x, zc). Resin: a ring of end grain cut into both ends."""
    kind, a, zc = axis
    s = config.seg(24)
    m = cyl_x(a, zc, r, p0, p1, s) if kind == "x" else cyl_y(a, zc, r, p0, p1, s)
    if config.FDM:
        return m
    cuts = []
    for e, sg in ((p0, -1), (p1, 1)):
        lo, hi = (e - 0.3, e + 0.1) if sg > 0 else (e - 0.1, e + 0.3)
        if kind == "x":
            cuts.append(cyl_x(a, zc, r * 0.5 + 0.15, lo, hi, s) - cyl_x(a, zc, r * 0.5 - 0.15, lo - 1, hi + 1, s))
        else:
            cuts.append(cyl_y(a, zc, r * 0.5 + 0.15, lo, hi, s) - cyl_y(a, zc, r * 0.5 - 0.15, lo - 1, hi + 1, s))
    return D(m, cuts)


def _cabin_walls(rng):
    parts = []
    zc = SP + LR - 0.4
    zy = zc - LS / 2
    while zy - LR < ZW:
        if zc - LR < ZW:
            for y in (-CY, CY):
                parts.append(_log(-CX - EXT, CX + EXT, ("x", y, zc), LR * rng.uniform(0.97, 1.03), rng))
        for x in (-CX, CX):
            parts.append(_log(-CY - EXT, CY + EXT, ("y", x, zy), LR * rng.uniform(0.97, 1.03), rng))
        zc += LS
        zy += LS
    # backing slabs (wall core from the log centreline to the inner face)
    parts += [box(-CX, CX, -CY, -IY, SP - 0.3, ZW), box(-CX, CX, IY, CY, SP - 0.3, ZW),
              box(-CX, -IX, -CY, CY, SP - 0.3, ZW), box(IX, CX, -CY, CY, SP - 0.3, ZW)]
    # chinking in the outer seams between courses
    zc = SP + LR - 0.4
    while zc < ZW:
        zs = zc + LS / 2
        for y, s in ((-CY, -1), (CY, 1)):
            y0, y1 = sorted((y, y + s * 0.9))
            parts.append(box(-CX + LR, CX - LR, y0, y1, zs - 0.5, zs + 0.5))
        zsy = zc
        for x, s in ((-CX, -1), (CX, 1)):
            x0, x1 = sorted((x, x + s * 0.9))
            parts.append(box(x0, x1, -CY + LR, CY - LR, zsy - 0.5, zsy + 0.5))
        zc += LS
    return U(parts) ^ box(-30, 30, -30, 30, SP - 0.5, ZW)


def _window(hw):
    """Window in front-face local coordinates (outer log face at y = 0, wall to y = 2 LR):
    returns (cut, dress)."""
    cut = box(-hw, hw, -3.0, 2 * LR + 0.6, WZ0, WZ1)
    fb = 1.2
    yo, yi = -0.6, LR
    dress = [box(-hw - fb, -hw, yo, yi, WZ0 - 1.2, WZ1 + fb), box(hw, hw + fb, yo, yi, WZ0 - 1.2, WZ1 + fb),
             box(-hw - fb, hw + fb, yo, yi, WZ1, WZ1 + fb),
             box(-hw - 1.8, hw + 1.8, -1.8, yi, WZ0 - 1.2, WZ0)]
    mw = fdm_min(0.8, 1.0)
    ym = LR
    dress += [box(-mw / 2, mw / 2, ym - mw / 2, ym + mw / 2, WZ0 - 0.1, WZ1 + 0.1),
              box(-hw - 0.1, hw + 0.1, ym - mw / 2, ym + mw / 2, (WZ0 + WZ1) / 2 - mw / 2, (WZ0 + WZ1) / 2 + mw / 2)]
    dress.append(snow_cap(0.0, -0.8, WZ0 - 0.05, hw + 1.4, 1.0, fdm_pick(0.6, 0.8)))
    return cut, U(dress)


CABIN_WINDOWS = (("front", (9.5, -CY - LR), 2.5), ("back", (-5.5, CY + LR), 3.0), ("left", (-CX - LR, 0.0), 3.0))


def _door_dress(rng):
    y0, y1 = -CY - LR - 0.4, -CY + LR
    parts = [box(-DW - 1.4, -DW, y0, y1, SP - 0.1, SP + DH + 1.6), box(DW, DW + 1.4, y0, y1, SP - 0.1, SP + DH + 1.6),
             box(-DW - 1.4, DW + 1.4, y0, y1, SP + DH, SP + DH + 1.6)]
    # leaf swung in against the left jamb
    lx0, lx1 = -DW - 0.3, -DW + 1.2
    ly0, ly1 = -IY - 0.5, -IY + 9.6
    leaf = box(lx0, lx1, ly0, ly1, FZ, SP + DH - 0.4)
    if not config.FDM:
        leaf = D(leaf, [box(lx1 - 0.3, lx1 + 0.1, y - 0.17, y + 0.17, FZ + 0.5, SP + DH - 0.9)
                        for y in np.arange(ly0 + 2.4, ly1 - 0.6, 2.4)])
    parts.append(leaf)
    for z in (FZ + 5.0, SP + DH - 7.0):
        parts.append(box(lx1 - 0.1, lx1 + fdm_min(0.6, 1.0), ly0 + 1.0, ly1 - 0.6, z, z + 1.4))
    parts.append(Manifold.sphere(fdm_pick(0.55, 0.7), config.seg(12)).translate((lx1 + 0.4, ly1 - 1.5, FZ + 14.0)))
    return U(parts)


def _chimney(rng):
    xc = (CHX0 + CHX1) / 2
    stack = box(CHX0, CHX1, -CHY, CHY, SP - 0.3, ZCH)
    tex = [_face(stone_texture(CHX1 - CHX0, SP, ZCH - 1.4, rng, quoins=False), "front", (xc, -CHY)),
           _face(stone_texture(CHX1 - CHX0, SP, ZCH - 1.4, rng, quoins=False), "back", (xc, CHY)),
           _face(stone_texture(2 * CHY, SP, ZCH - 1.4, rng, quoins=False), "right", (CHX1, 0.0))]
    if not config.FDM:      # the face above the roof; FDM leaves it plain so the roof notch keeps a 1 mm wall
        tex.append(_face(stone_texture(2 * CHY, ZW + 0.5, ZCH - 1.4, rng, quoins=False), "left", (CHX0, 0.0)))
    tex = [t ^ box(CHX0 - 0.45, CHX1 + 0.6, -CHY - 0.6, CHY + 0.6, SP, ZCH) for t in tex]
    cap = box(CHX0 - 0.1, CHX1 + 0.6, -CHY - 0.6, CHY + 0.6, ZCH - 1.4, ZCH)
    flue = box(CHX0 + 2.0, CHX1 - 2.0, -CHY + 1.6, CHY - 1.6, ZCH - 5.0, ZCH + 1)
    snow = [snow_cap(x, y, ZCH - 0.05, 1.3, 1.1, fdm_pick(0.6, 0.8)) for x, y in ((CHX0 + 0.9, -CHY + 0.4), (CHX1 - 0.6, CHY - 0.2))]
    return D(U([stack, cap] + tex + snow), [flue])


def _fireplace(rng):
    x0, x1 = IX - 4.2, IX + 0.2
    hy = CHY
    body = box(x0, x1, -hy, hy, SP - 0.1, SP + 10.0)
    tex = _face(stone_texture(2 * hy, FZ, SP + 9.0, rng, quoins=False), "left", (x0, 0.0)) ^ box(x0 - 0.6, x1, -hy, hy, SP, SP + 10)
    opening = box(x0 - 0.6, IX - 1.0, -2.2, 2.2, FZ, FZ + 4.8)
    fp = D(U([body, tex]), [opening])
    mantel = box(x0 - 0.9, x0 + 0.5, -hy - 0.6, hy + 0.6, SP + 9.2, SP + 10.2)
    hearth = box(x0 - 3.0, x0 + 0.1, -hy, hy, SP - 0.1, FZ + 0.4)
    lr = fdm_pick(0.55, 0.6)
    logs = [rod((x0 + 0.6, -1.4, FZ + lr - 0.15), (IX - 1.4, 1.2, FZ + lr - 0.15), lr, config.seg(12)),
            rod((x0 + 0.6, 1.4, FZ + lr - 0.15), (IX - 1.4, -1.2, FZ + lr - 0.15), lr, config.seg(12))]
    items = [_pot(x0 - 0.4, -2.6, SP + 10.2, r=0.9, h=1.4), _pot(x0 - 0.4, 2.4, SP + 10.2, r=0.9, h=1.4)] if not config.FDM else []
    return U([fp, mantel, hearth] + logs + items)


def _cabin_interior(rng):
    parts = []
    floor = box(-IX - 0.1, IX + 0.1, -IY - 0.1, IY + 0.1, SP - 0.1, FZ)
    if not config.FDM:
        floor = D(floor, [box(-IX, IX, y - 0.17, y + 0.17, FZ - 0.3, FZ + 1) for y in np.arange(-IY + 2.6, IY - 0.5, 2.6)])
    parts.append(floor)
    # bunk with a fur and a bolster, back-left corner
    bz = FZ + 4.5
    parts.append(box(-IX - 0.1, -2.0, IY - 5.6, IY + 0.1, FZ - 0.1, bz))
    parts.append(fur(-IX + 0.6, -2.8, IY - 5.2, IY - 0.4, bz, rng))
    parts.append(Manifold.sphere(1.0, config.seg(20)).scale((1.6, 2.0, 0.9)).translate((-IX + 2.4, IY - 2.8, bz + 0.9)))
    # table on a flared pedestal and a log-round stool
    parts.append(box(-9.0, -7.0, -4.0, -2.0, FZ - 0.1, FZ + 4.1))
    parts.append(Manifold.batch_hull([box(-9.0, -7.0, -4.0, -2.0, FZ + 4.0, FZ + 4.1),
                                      box(-11.0, -5.0, -5.5, -0.5, FZ + 6.8, FZ + 7.8)]))
    parts.append(_pot(-9.6, -3.4, FZ + 7.8, r=1.1, h=1.5))
    parts.append(cyl(-8.0, 1.6, FZ - 0.1, 1.6, 4.6, config.seg(24)))
    # log stack by the fireplace
    lr = 0.9
    for i, (y, z) in enumerate(((-7.8, FZ + lr - 0.2), (-6.2, FZ + lr - 0.2), (-7.0, FZ + lr + 1.2))):
        parts.append(rod((4.0, y, z), (8.4, y, z), lr, config.seg(16)))
    parts.append(_fireplace(rng))
    parts += _cabin_fittings(np.random.default_rng(1224))     # own generator: the rest keeps its sequence
    return U(parts)


def _woodpile(rng):
    x0, x1 = -13.4, -6.8
    y0, y1 = -CY - LR - 3.4, -CY - LR + 0.2
    parts = []
    r = 0.95
    for row in range(3):
        z = SP + r + row * 1.75
        off = 0.0 if row % 2 == 0 else 0.95
        for x in np.arange(x0 + r + off, x1 - r + 0.01, 1.9):
            parts.append(rod((x, y0, z), (x, y1, z), r * rng.uniform(0.9, 1.05), config.seg(12)))
    parts.append(box(x0 + 0.6, x1 - 0.6, y0 + 0.4, y1, SP - 0.1, SP + 2.0))
    parts.append(snow_cap((x0 + x1) / 2, (y0 + y1) / 2, SP + 2 * r + 2 * 1.75 - 0.4, (x1 - x0) / 2, 1.6, fdm_pick(0.8, 1.0)))
    # chopping block with an axe
    bx, by = -18.0, -18.5
    parts.append(cyl(bx, by, SP - 0.2, 2.2, 4.4, config.seg(32)))
    hr = config.r_haft(0.5)
    parts.append(rod((bx + 0.3, by, SP + 4.0), (bx + 4.2, by - 1.2, SP + 6.6), hr, config.seg(12)))
    parts.append(box(-0.9, 0.9, -0.3, 0.3, SP + 3.0, SP + 4.8).rotate((0, 0, -17)).translate((bx, by, 0)))
    parts.append(snow_cap(bx - 0.6, by + 0.6, SP + 4.35, 1.2, 1.0, 0.5))
    return U(parts)


def _cabin_drifts():
    h = WZ0 - SP - 0.6
    d = [_drift(0.0, CY + LR, SP - 0.2, CX + 5.0, 9.5, h, 0.0),
         _drift(-CX - LR, 0.0, SP - 0.2, CY + 6.0, 8.5, h, 90.0),
         _drift(CX + LR, 4.0, SP - 0.2, 11.0, 5.5, 8.0, 90.0),
         _drift(13.5, -CY - LR, SP - 0.2, 8.0, 7.5, h, 0.0),
         _drift(-CX - LR, -CY - LR, SP - 0.2, 4.0, 3.0, 4.5, 45.0)]
    return D(U(d), [box(-IX, IX, -IY, IY, 0, 100)]) ^ box(-G + 0.7, G - 0.7, -G + 0.7, G - 0.7, 0, 100)


def _snowshoe(y, zc, xw, lace=True):
    """Snowshoe hung flat on the right wall (inner face at x = xw): an oval frame plate with a
    turned-up toe, lacing grooves on resin, on a peg."""
    t = fdm_pick(0.8, 1.2)
    plate = Manifold.cylinder(t, 1.0, 1.0, config.seg(32)).scale((3.6, 1.6, 1.0)).rotate((0, -90, 0)).translate((xw + 0.1, y, zc))
    # after the rotation the plate spans x in [xw + 0.1 - t, xw + 0.1], y +-1.6, z zc +-3.6 (upright)
    if lace and not config.FDM:
        rim = Manifold.cylinder(1, 1.0, 1.0, config.seg(32)).scale((3.0, 1.0, 1.0)).rotate((0, -90, 0)).translate((xw - t + 0.35, y, zc))
        lace = [box(xw - t - 0.5, xw - t + 0.35, y - 1.2, y + 1.2, z - 0.15, z + 0.15) for z in (zc - 1.6, zc, zc + 1.6)]
        plate = D(plate, [rim - U(lace + [box(xw - t - 1, xw, y - 0.15, y + 0.15, zc - 3, zc + 3)])])
    peg = cyl_x(y, zc + 3.0, config.r_haft(0.4), xw - t - 1.0, IX + 0.3, 12)     # into the wall
    return U([plate, peg])


def _cabin_fittings(rng):
    """Detail pass (#1224): a lidded chest with a lantern on it and a shelf of pots over it on the back
    wall, two snowshoes on pegs on the right wall beside the fireplace, a pelt hung on the left wall
    and a hide rug on the floor. Clear of the door leaf, the bunk and the table."""
    parts = []
    # chest against the back wall, between the bunk and the fireplace side
    cx0, cx1, cy0, cy1 = 1.0, 6.0, IY - 3.2, IY + 0.1
    ch = 3.6
    parts.append(box(cx0, cx1, cy0, cy1, FZ - 0.4, FZ + ch))
    parts.append(Manifold.batch_hull([box(cx0, cx1, cy0, cy1, FZ + ch - 0.01, FZ + ch), box(cx0 + 0.5, cx1 - 0.5, cy0, cy1, FZ + ch + 0.8, FZ + ch + 0.81)]))
    band = fdm_pick(0.7, 1.0)
    parts += [box(x - band / 2, x + band / 2, cy0 - 0.3, cy1, FZ - 0.4, FZ + ch + 0.2) for x in (cx0 + 1.0, cx1 - 1.0)]
    # lantern on the lid: base, glass, cap and ring
    lx, ly, lz = cx0 + 2.5, cy0 + 1.6, FZ + ch + 0.75
    parts += [cyl(lx, ly, lz - 0.05, 0.9, 0.5, config.seg(16)), cyl(lx, ly, lz + 0.4, 0.7, 1.6, config.seg(12)),
              cyl(lx, ly, lz + 1.95, 0.95, 0.7, config.seg(16), r2=0.3), cyl(lx, ly, lz + 2.6, fdm_pick(0.35, 0.5), 0.6, config.seg(12))]
    # shelf on the back wall over the chest, on two 45-degree brackets, with pots
    st = fdm_pick(0.9, 1.2)
    zs = FZ + 12.0
    parts.append(box(0.5, 8.0, IY - 2.2, IY + 0.2, zs - st, zs))
    for x in (1.2, 7.3):
        parts.append(prism([(IY + 0.2, zs - st + 0.01), (IY - 1.8, zs - st + 0.01), (IY + 0.2, zs - st - 2.0)], x - 0.5, x + 0.5))
    parts += [U([cyl(x, IY - 1.1, zs - 0.1, r, h, config.seg(20)), cyl(x, IY - 1.1, zs + h - 0.15, r * 0.6, 0.6, config.seg(16))])
              for x, r, h in ((1.8, 0.8, 1.4), (4.2, 0.8, 1.4), (6.6, 0.7, 2.2))]          # solid jars with necks
    # snowshoes on the right wall north of the fireplace, hung as a pair on one peg each
    parts += [_snowshoe(6.4, FZ + 11.0, IX, lace=False), _snowshoe(7.2, FZ + 10.4, IX - fdm_pick(0.8, 1.2) + 0.4)]   # a pair, one over the other
    # pelt hung on two pegs on the left wall, south of the window
    pt = fdm_pick(0.8, 1.2)
    pelt = Manifold.batch_hull([box(-IX - 0.1, -IX + pt, -8.4, -4.0, FZ + 16.0, FZ + 16.01),
                                box(-IX - 0.1, -IX + pt, -7.6, -4.6, FZ + 9.0, FZ + 9.01),
                                box(-IX - 0.1, -IX + pt, -6.6, -5.8, FZ + 7.6, FZ + 7.61)])
    parts.append(pelt)
    parts += [cyl_x(y, FZ + 15.0, config.r_haft(0.4), -IX - 0.1, -IX + pt + 1.0, 12) for y in (-7.6, -4.8)]
    # hide rug in the middle of the floor, sunk below the plank grooves
    parts.append(fur(-2.4, 4.2, -4.8, 2.6, FZ - 0.4, rng))
    return parts


def _cabin_base(rng):
    keep = U([box(-CX - 9, CX + 9, -CY - 6, CY + 10, 0, 80), box(-21, -5, -22, -10, 0, 80)])
    plate = snow_plate(G, rng, keep, drifts=3, rocks=2)
    walls = _cabin_walls(rng)
    cuts = [box(-DW, DW, -CY - 3.0, -IY + 0.5, SP - 0.1, SP + DH)]
    dress = [_door_dress(rng)]
    for side, c, hw in CABIN_WINDOWS:
        wc, wd = _window(hw)
        cuts.append(_face(wc, side, c))
        dress.append(_face(wd, side, c))
    walls = D(walls, cuts)
    base = U([plate, walls, _cabin_drifts(), _chimney(rng), _cabin_interior(rng), _woodpile(rng),
              lip(-IX, IX, -IY, IY, ZW)] + dress)
    return _clip_plate(base)


def _cabin_roof(rng):
    Ye, Xe, e = CY + LR + 2.4, CX + LR + 2.4, 1.8
    ztop = lambda y: ZW + e + Ye - abs(y)
    roof = xprism(CrossSection([[(-Ye, ZW), (Ye, ZW), (Ye, ZW + e), (0.0, ZW + e + Ye), (-Ye, ZW + e)]]), -Xe, Xe)
    cuts = []
    if not config.FDM:
        for x in np.arange(-Xe + 2.4, Xe - 0.5, 2.4):            # plank ends on the eave fascias
            for yf in (-Ye, Ye):
                cuts.append(box(x - 0.17, x + 0.17, yf - 0.3, yf + 0.3, ZW - 0.1, ZW + e + 0.4))
        tri = xprism(CrossSection([[(-Ye + 0.8, ZW + e), (Ye - 0.8, ZW + e), (0.0, ZW + e + Ye - 0.8)]]), -Xe - 1, Xe + 1)
        for xf in (-Xe, Xe):                                     # gable boards
            for y in np.arange(-Ye + 2.4, Ye - 0.5, 2.4):
                cuts.append(box(xf - 0.3, xf + 0.3, y - 0.17, y + 0.17, ZW, ZW + e + Ye) ^ tri)
    roof = D(roof, cuts)
    parts = [roof]
    # purlin and ridge-pole ends standing out of both gables
    pr = fdm_pick(1.0, 1.1)
    for yo in (-7.0, 0.0, 7.0):
        zc = ztop(yo) - 2.2
        parts.append(cyl_x(yo, zc, pr, -Xe - 1.0, Xe + 1.0, config.seg(20)))
    # snow blanket
    s = fdm_min(1.0, 1.2)
    sy, sx = Ye - 1.0, Xe - 0.6
    parts.append(xprism(CrossSection([[(-sy, ztop(sy) - 0.4), (sy, ztop(sy) - 0.4), (sy, ztop(sy) + s),
                                       (0.0, ztop(0) + s), (-sy, ztop(sy) + s)]]), -sx, sx))
    rr = s * 0.8
    for yo in (-sy, sy):
        parts.append(rod((-sx, yo, ztop(sy) + s - rr), (sx, yo, ztop(sy) + s - rr), rr, config.seg(20)))
    for xo in (-sx, sx):
        for yo in (-sy, sy):
            parts.append(rod((xo, yo, ztop(sy) + s - rr), (xo, 0.0, ztop(0) + s - rr), rr, config.seg(20)))
        parts.append(Manifold.sphere(rr, config.seg(20)).translate((xo, 0.0, ztop(0) + s - rr)))
    beta = 45.0
    for x, yo, a, b in ((-12.0, -4.0, 3.2, 1.6), (-5.0, 5.5, 3.6, 1.5), (2.5, -8.5, 3.0, 1.4), (9.0, 3.0, 3.4, 1.6),
                        (-15.0, 9.5, 2.4, 1.3), (5.0, 10.5, 2.8, 1.3), (-7.5, -10.5, 2.6, 1.3), (13.5, -6.0, 2.2, 1.2)):
        zc = ztop(yo) + s - 0.2
        tilt = beta if yo > 0 else -beta
        parts.append(Manifold.sphere(1.0, config.seg(32)).scale((a, b, 0.7)).rotate((tilt, 0, 0)).translate((x, yo, zc)))
    cavity = xprism(CrossSection([[(-IY + 1.4, ZW - 1.0), (IY - 1.4, ZW - 1.0), (0.0, ZW + IY - 1.4)]]), -IX + 1.4, IX - 1.4)
    notch = box(CHX0 - fdm_pick(0.9, 0.4), 40, -CHY - 0.4, CHY + 0.4, ZW - 2, ZW + 40)
    return D(U(parts), [cavity, notch, lip(-IX, IX, -IY, IY, ZW, grow=lip_gap())])


def log_cabin(seed=200):
    rng = np.random.default_rng(seed)
    return {"base": _cabin_base(rng), "roof": _clip_plate(_cabin_roof(rng))}


# ================================================================== #201 Watchtower
WO, WT = 14.0, 2.4         # stone stage outer half-size, wall
WI = WO - WT
ZS = SP + 34.0             # stone stage top
DK = 3.0                   # stage deck thickness
DH2 = 15.0                 # stage deck half-size
SPOST, PRAD = 12.4, 1.5    # stage post centres (+/-) and radius
ZP = ZS + DK + 18.0        # platform underside (post tops)
PHS = 19.0                 # platform half-size
HATCH = (-10.0, -4.0, 5.5, 11.6)


def _pt():
    return fdm_pick(3.6, 4.0)


def _guardroom(rng):
    """Detail pass (#1230): a plank sleeping pallet with a fur along the right wall, a spear rack on
    the left wall (heads resin only), a signal horn hung on a peg over the firewood and a lantern
    on the barrel. Clear of the door leaf and the doorway."""
    parts = []
    # pallet: plank top on two cross bearers, fur and a rolled blanket
    px0, px1, py0, py1 = WI - 4.2, WI + 0.1, -10.4, 2.6
    pz = SP + 1.8
    parts.append(box(px0, px1, py0, py1, pz - fdm_pick(0.9, 1.1), pz))
    parts += [box(px0 + 0.2, px1, y - 0.7, y + 0.7, SP - 0.1, pz - 0.2) for y in (py0 + 1.2, py1 - 1.2)]
    parts.append(fur(px0 + 0.3, px1 - 0.3, py0 + 0.4, py1 - 3.2, pz, rng))
    parts.append(cyl_x(py1 - 1.5, pz + 1.0, 1.1, px0 + 0.4, px1 - 0.4, config.seg(20)))
    # spear rack: two rails on brackets on the left wall, three spears standing in it
    rr = config.r_haft(0.5)
    for z in (SP + 3.0, SP + 13.0):
        parts.append(box(-WI - 0.1, -WI + 1.6, -10.2, -2.6, z, z + fdm_pick(0.9, 1.2)))
    for k, y in enumerate((-9.0, -6.4, -3.8)):
        parts.append(rod((-WI + 1.0, y, SP - 0.1), (-WI + 0.9, y, SP + 22.0 + 0.6 * k), rr))
        if not config.FDM:
            zt = SP + 22.0 + 0.6 * k
            parts.append(Manifold.batch_hull([box(-WI + 0.9 - 0.3, -WI + 0.9 + 0.3, y - 0.5, y + 0.5, zt - 0.2, zt),
                                              box(-WI + 0.9 - 0.15, -WI + 0.9 + 0.15, y - 0.1, y + 0.1, zt + 2.4, zt + 2.41)]))
    # signal horn on a peg over the firewood: a curved, tapering horn of short cones, a strap to the peg
    hz, hy = SP + 18.0, WI - 0.9
    pts = [(-8.0 + 1.6 * i, hy, hz - 0.12 * i * i + 0.9 * i) for i in range(6)]
    rads = [fdm_pick(1.1, 1.2), 0.95, 0.85, 0.75, fdm_pick(0.6, 0.65), fdm_pick(0.5, 0.6)]
    for (a, b), r0, r1 in zip(zip(pts, pts[1:]), rads, rads[1:]):
        parts.append(Manifold.batch_hull([Manifold.sphere(r0, config.seg(16)).translate(a), Manifold.sphere(r1, config.seg(16)).translate(b)]))
    parts.append(box(-8.4 - 0.6, -8.4 + 0.6, hy - 0.4, WI + 0.3, hz - 0.6, hz + 0.6))                     # mouth rest on the wall
    parts.append(cyl_y(-4.0, hz + 3.0, config.r_haft(0.4), hy - 0.8, WI + 0.3, 12))                     # peg
    parts.append(rod((-6.4, hy, hz + 1.2), (-4.0, hy - 0.4, hz + 3.0), config.r_haft(0.3)))                # strap
    # lantern on the barrel (top at SP + 5.9)
    lx, ly, lz = 7.0, 7.0, SP + 5.85
    parts += [cyl(lx, ly, lz - 0.05, 0.9, 0.5, config.seg(16)), cyl(lx, ly, lz + 0.4, 0.7, 1.6, config.seg(12)),
              cyl(lx, ly, lz + 1.95, 0.95, 0.7, config.seg(16), r2=0.3), cyl(lx, ly, lz + 2.6, fdm_pick(0.35, 0.5), 0.6, config.seg(12))]
    return parts


def _tower_base(rng):
    keep = box(-WO - 5, WO + 5, -WO - 6, WO + 6, 0, 80)
    plate = snow_plate(G, rng, keep, drifts=3, rocks=2)
    walls = box(-WO, WO, -WO, WO, SP - 0.3, ZS)
    foot = Manifold.batch_hull([box(-WO - 0.9, WO + 0.9, -WO - 0.9, WO + 0.9, SP - 0.3, SP + 2.0),
                                box(-WO, WO, -WO, WO, SP + 2.9, SP + 3.0)])
    tex = [_face(stone_texture(2 * WO, SP + 3.0, ZS, rng, parity=k), side, c)
           for k, (side, c) in enumerate((("front", (0, -WO)), ("right", (WO, 0)), ("back", (0, WO)), ("left", (-WO, 0))))]
    shell = U([walls, foot] + tex)
    sw = fdm_pick(1.6, 2.0)
    cuts = [box(-WI, WI, -WI, WI, SP, ZS + 1),
            box(-5.0, 5.0, -WO - 2, -WI + 0.5, SP - 0.1, SP + 31.0),
            box(-WO - 2, -WI + 1, -sw / 2, sw / 2, SP + 16.0, SP + 26.0),
            box(WI - 1, WO + 2, -sw / 2, sw / 2, SP + 16.0, SP + 26.0),
            box(-sw / 2, sw / 2, WI - 1, WO + 2, SP + 16.0, SP + 26.0)]
    shell = D(shell, cuts)
    parts = [plate, shell, lip(-WI, WI, -WI, WI, ZS)]
    # door: stone jambs and lintel, icicles at the lintel ends, leaf swung in
    for i in range(9):
        z0 = SP + 0.2 + i * 3.4
        w = 2.8 if i % 2 == 0 else 1.8
        for s in (-1, 1):
            x0, x1 = sorted((s * 5.0, s * (5.0 + w)))
            parts.append(box(x0, x1, -WO - 0.6, -WO + 0.5, z0, min(z0 + 3.2, SP + 31.0)))
    parts.append(box(-6.6, 6.6, -WO - 0.7, -WO + 0.5, SP + 31.0, SP + 33.4))
    parts.append(snow_cap(0.0, -WO - 0.2, SP + 33.35, 6.2, 0.6, 0.4))
    for x, L in ((-6.3, 2.2), (-5.5, 1.6), (5.5, 2.6), (6.3, 1.8)):
        parts.append(_icicle(x, -WO - 0.1, SP + 31.1, L))
    lx0, lx1 = -5.3, -4.1
    leaf = box(lx0, lx1, -WI - 0.5, -WI + 8.8, SP, SP + 30.6)
    if not config.FDM:
        leaf = D(leaf, [box(lx1 - 0.3, lx1 + 0.1, y - 0.17, y + 0.17, SP + 0.5, SP + 30.1) for y in np.arange(-WI + 1.9, -WI + 8.5, 2.4)])
    parts.append(leaf)
    for z in (SP + 5.0, SP + 24.0):
        parts.append(box(lx1 - 0.1, lx1 + fdm_min(0.6, 1.0), -WI + 0.5, -WI + 8.2, z, z + 1.4))
    # interior: firewood stack and a hooped barrel
    lr = 0.95
    for y, z in ((WI - 1.0, SP + lr - 0.2), (WI - 2.7, SP + lr - 0.2), (WI - 1.85, SP + lr + 1.3)):
        parts.append(rod((-9.5, y, z), (-1.5, y, z), lr, config.seg(14)))
    bx, by = 7.0, 7.0
    parts.append(cyl(bx, by, SP - 0.1, 2.4, 6.0, config.seg(32)))
    for z in (SP + 1.0, SP + 4.4):
        parts.append(cyl(bx, by, z, 2.4 + 0.3, 0.7, config.seg(32)))
    parts += _guardroom(np.random.default_rng(1230))     # own generator: the rest keeps its sequence
    # drifts on the windward back and left walls, and at the foot corners
    dr = [_drift(0.0, WO + 0.9, SP - 0.2, 14.0, 4.5, 5.5, 0.0), _drift(-WO - 0.9, 3.0, SP - 0.2, 11.0, 4.0, 4.5, 90.0),
          _drift(WO + 0.9, -WO - 0.9, SP - 0.2, 3.0, 2.2, 2.2, 45.0)]
    parts.append(D(U(dr), [box(-WI, WI, -WI, WI, 0, 100)]) ^ box(-G + 0.7, G - 0.7, -G + 0.7, G - 0.7, 0, 100))
    return _clip_plate(U(parts))


def _stage(rng):
    z1 = ZS + DK
    deck = box(-DH2, DH2, -DH2, DH2, ZS, z1)
    cuts = [lip(-WI, WI, -WI, WI, ZS, grow=lip_gap())]
    if not config.FDM:
        cuts += [box(-DH2 - 0.1, DH2 + 0.1, y - 0.17, y + 0.17, z1 - 0.3, z1 + 1) for y in np.arange(-DH2 + 2.5, DH2 - 0.5, 2.5)]
        cuts += [box(xf - 0.3, xf + 0.3, y - 0.17, y + 0.17, ZS + 0.4, z1 + 1) for xf in (-DH2, DH2)
                 for y in np.arange(-DH2 + 2.5, DH2 - 0.5, 2.5)]
    parts = [D(deck, cuts)]
    posts = [(sx * SPOST, sy * SPOST) for sx in (-1, 1) for sy in (-1, 1)]
    br = config.r_haft(fdm_pick(0.75, 0.8))
    for x, y in posts:
        parts.append(round_pile(x, y, z1 - 0.3, ZP, PRAD, rng, pin=True))
        parts.append(lashing(x, y, z1 + 1.2, PRAD))
        parts.append(lashing(x, y, ZP - 3.6, PRAD))
        parts.append(snow_cap(x - math.copysign(1.4, x), y - math.copysign(1.4, y), z1 - 0.1, 1.8, 1.8, fdm_pick(0.7, 0.9)))
    za, zb = z1 + 1.6, ZP - 3.0
    for (xa, ya), (xb, yb) in (((-SPOST, -SPOST), (SPOST, -SPOST)), ((SPOST, -SPOST), (SPOST, SPOST)),
                               ((SPOST, SPOST), (-SPOST, SPOST)), ((-SPOST, SPOST), (-SPOST, -SPOST))):
        parts.append(rod((xa, ya, za), (xb, yb, zb), br, config.seg(12)))
        parts.append(rod((xa, ya, zb), (xb, yb, za), br, config.seg(12)))
        parts.append(rod((xa, ya, ZP - 1.3), (xb, yb, ZP - 1.3), fdm_pick(0.9, 1.0), config.seg(16)))
    hx = (HATCH[0] + HATCH[1]) / 2
    parts.append(ladder((hx, 3.0, z1), (hx, 10.8, ZP - 1.0), 4.0, rungs=6, extend=0.5))
    return U(parts)


def _platform(rng):
    pt = _pt()
    z1 = ZP + pt
    deck = box(-PHS, PHS, -PHS, PHS, ZP, z1)
    rs = pin_r() + CLEAR
    hs = PIN_H + SOCKET_EXTRA
    cuts = [box(HATCH[0], HATCH[1], HATCH[2], HATCH[3], ZP - 1, z1 + 1)]
    for sx in (-1, 1):
        for sy in (-1, 1):
            x, y = sx * SPOST, sy * SPOST
            cuts.append(cyl(x, y, ZP - 0.5, rs, hs + 0.5, config.seg(24)))
            cuts.append(cyl(x, y, ZP + hs - 0.01, rs, rs, config.seg(24), r2=0.05))
    if not config.FDM:
        cuts += [box(-PHS - 0.1, PHS + 0.1, y - 0.17, y + 0.17, z1 - 0.3, z1 + 1) for y in np.arange(-PHS + 2.5, PHS - 0.5, 2.5)]
        cuts += [box(xf - 0.3, xf + 0.3, y - 0.17, y + 0.17, ZP + 0.4, z1 + 1) for xf in (-PHS, PHS)
                 for y in np.arange(-PHS + 2.5, PHS - 0.5, 2.5)]
    parts = [D(deck, cuts)]
    R = PHS - 0.7
    parts.append(handrail([(-R, -R), (R, -R), (R, R), (-R, R), (-R, -R)], z1, h=8.0, spacing=6.2))
    # hatch rim and the lid laid open beside it
    x0, x1, y0, y1 = HATCH
    lid = box(x0 - 6.2, x0 - 0.2, y0, y1, z1 - 0.1, z1 + fdm_pick(0.9, 1.1))
    if not config.FDM:
        lid = D(lid, [box(x - 0.17, x + 0.17, y0 - 0.1, y1 + 0.1, z1 + 0.6, z1 + 2) for x in np.arange(x0 - 4.8, x0 - 0.5, 1.6)])
    parts.append(lid)
    parts.append(box(x0 - 0.6, x0 + 0.1, y0 + 1.0, y0 + 2.4, z1 - 0.1, z1 + 0.7))
    parts.append(box(x0 - 0.6, x0 + 0.1, y1 - 2.4, y1 - 1.0, z1 - 0.1, z1 + 0.7))
    # stone hearth slab and fire basket
    hs_ = box(7.0, 17.0, 7.0, 17.0, z1 - 0.1, z1 + 1.2)
    if not config.FDM:
        hs_ = D(hs_, [box(11.8, 12.2, 6.9, 17.1, z1 + 0.8, z1 + 2), box(6.9, 17.1, 11.8, 12.2, z1 + 0.8, z1 + 2)])
    parts.append(hs_)
    parts.append(fire_basket(12.0, 12.0, z1 + 1.2, rng))
    # spare logs and snow along the back rail
    for y, z in ((15.5, z1 + 0.7), (13.9, z1 + 0.7), (14.7, z1 + 2.0)):
        parts.append(rod((-1.0, y, z), (5.0, y, z), 0.9, config.seg(14)))
    parts.append(_drift(-4.0, R - 0.6, z1 - 0.1, 9.0, 1.6, fdm_pick(0.9, 1.1), 0.0))
    parts.append(_drift(-R + 0.6, -8.0, z1 - 0.1, 6.0, 1.5, fdm_pick(0.9, 1.1), 90.0))
    parts.append(snow_cap(16.0, 8.0, z1 + 1.15, 1.0, 1.4, 0.5))
    return U(parts)


def watchtower(seed=201):
    rng = np.random.default_rng(seed)
    return {"base": _tower_base(rng), "stage": _stage(rng), "platform": _platform(rng)}


# ================================================================== #202 Shaman's Lodge
L_RO, L_RI = 17.5, 15.1
L_ZW = SP + 33.0
L_FZ = SP + 0.4
L_RD, L_HD = 19.5, 15.0    # dome radius at the rim and rise
L_C = 12.5                 # cavity cone height (45-degree ceiling)
L_DW = 5.5                 # door half-width
L_PX, L_PY = 9.0, -(L_RO + 3.2)   # carved poles
L_ZB = SP + 36.5           # cross bar


def _l_wall(rng):
    s = config.seg(96)
    wall = cyl(0, 0, SP - 0.3, L_RO, L_ZW - SP + 0.3, s) - cyl(0, 0, SP, L_RI, 60, s)
    cuts = [box(-L_DW, L_DW, -L_RO - 3, -L_RI + 1.5, L_FZ - 0.5, SP + 31.0)]
    if not config.FDM:
        z = SP + 3.6
        k = 0
        while z < L_ZW - 1.5:
            cuts.append(cyl(0, 0, z - 0.17, L_RO + 1, 0.34, s) - cyl(0, 0, z - 1, L_RO - 0.3, 3, s))
            a = rng.uniform(0, 20)
            while a < 360:
                cuts.append(box(L_RO - 0.3, L_RO + 1, -0.17, 0.17, z + 0.17, min(z + 2.8, L_ZW - 0.6) - 0.17).rotate((0, 0, a)))
                a += rng.uniform(13, 19)
            z += 2.8
            k += 1
    wall = D(wall, cuts)
    parts = [wall]
    n = 30
    for i in range(n):                                            # stone footing course
        a = 2 * math.pi * (i + rng.uniform(-0.2, 0.2)) / n
        if abs(math.degrees(a) - 270) < 22:
            continue
        r = L_RO + 0.2
        parts.append(Manifold.sphere(1.0, config.seg(16)).scale((rng.uniform(1.5, 2.0), 1.4, rng.uniform(1.1, 1.5)))
                     .rotate((0, 0, math.degrees(a) + 90)).translate((r * math.cos(a), r * math.sin(a), SP + 0.6)))
    # door frame: two posts and a lintel, hide flap tied back on the left
    for s_ in (-1, 1):
        x0, x1 = sorted((s_ * L_DW, s_ * (L_DW + 1.4)))
        parts.append(box(x0, x1, -L_RO - 0.8, -L_RI + 0.6, SP - 0.1, SP + 32.6))
    parts.append(box(-L_DW - 1.4, L_DW + 1.4, -L_RO - 1.0, -L_RI + 0.6, SP + 31.0, SP + 32.6))
    flap = Manifold.sphere(1.0, config.seg(32)).scale((1.3, 1.0, 14.0)).translate((-L_DW + 0.9, -L_RO + 0.4, SP + 16.0))
    parts.append(flap ^ box(-30, 30, -30, 30, L_FZ, SP + 31.0))
    band = Manifold.sphere(1.0, config.seg(32)).scale((1.7, 1.4, 14.0)).translate((-L_DW + 0.9, -L_RO + 0.4, SP + 16.0))
    parts.append(band ^ box(-30, 30, -30, 30, SP + 17.0, SP + 17.0 + fdm_min(0.8, 1.1)))
    return U(parts)


def _l_interior(rng):
    parts = [cyl(0, 0, SP - 0.1, L_RI + 0.1, L_FZ - SP + 0.1, config.seg(96))]
    parts.append(_hearth_ring(0.0, 1.0, L_FZ, 3.4, 8, rng))
    parts.append(fur(-11.0, -3.0, 6.0, 11.5, L_FZ, rng))
    parts.append(fur(3.0, 10.5, 6.5, 11.5, L_FZ, rng))
    parts.append(fur(-12.0, -5.0, -6.5, -1.0, L_FZ, rng))
    # frame drum lying on the fur, beater beside it
    dx, dy, dz = -8.5, -3.8, L_FZ + fdm_pick(1.0, 1.3) - 0.1
    drum = cyl(dx, dy, dz, 3.0, 1.6, config.seg(48)) - cyl(dx, dy, dz + 0.9, 3.0 - fdm_min(0.6, 1.0), 2, config.seg(48))
    parts.append(drum)
    br = config.r_haft(0.45)
    parts.append(rod((-4.8, -6.0, L_FZ + br - 0.15), (-2.0, -8.4, L_FZ + br - 0.15), br, config.seg(12)))
    parts.append(Manifold.sphere(0.9, config.seg(16)).translate((-1.8, -8.6, L_FZ + 0.75)))
    parts += [_stone_lamp(9.0, 3.5, L_FZ), _stone_lamp(-2.0, 12.5, L_FZ), _pot(4.6, -2.0, L_FZ, r=1.6, h=2.0)]
    parts += _l_wall_fittings()
    return U(parts)


def _at(m, a):
    """Turn a part built against the back wall (polar angle 90 degrees) to polar angle a."""
    return m.rotate((0, 0, a - 90.0))


def _l_wall_fittings():
    """Painted hide on a hoop on the back wall, a spirit staff leaning on the wall, herb bundles on
    pegs and a lidded medicine chest. Flat wall pieces sit on a chord of the round wall, thick enough
    to stay let in at their centre."""
    out = []
    yw = L_RI
    # painted hide on a hoop (back wall, polar angle 90)
    zc = SP + 17.0
    hr = 4.2
    ht = fdm_pick(1.2, 1.4)
    hide = cyl_y(0.0, zc, hr, yw - ht - 0.4, yw + 0.3, config.seg(40))
    hoop = cyl_y(0.0, zc, hr + 0.5, yw - ht - 0.8, yw + 0.3, config.seg(40)) - cyl_y(0.0, zc, hr - fdm_pick(0.2, 0.7), yw - 5, yw + 1, config.seg(40))
    parts = [hide, hoop]
    if not config.FDM:                     # raised sun and crescent on the hide
        yf = yw - ht - 0.4
        parts.append(cyl_y(0.0, zc + 1.0, 1.3, yf - 0.4, yf + 0.01, config.seg(24)))
        parts += [box(-0.25, 0.25, yf - 0.4, yf + 0.01, 1.6, 2.6).rotate((0, a, 0)).translate((0, 0, zc + 1.0)) for a in range(0, 360, 45)]
        cres = cyl_y(0.0, zc - 2.0, 1.6, yf - 0.4, yf + 0.01, config.seg(24)) - cyl_y(0.5, zc - 1.6, 1.4, yf - 1, yf + 1, config.seg(24))
        parts.append(cres)
    out.append(U(parts))
    # spirit staff leaning on the wall at polar angle 200, a disc and three feathers at its head
    sr = config.r_haft(0.6)
    foot = (0.0, yw - 2.8, L_FZ - 0.1)
    head = (0.0, yw - 0.5, SP + 25.0)
    staff = [rod(foot, head, sr, config.seg(12)), cyl_y(0.0, SP + 26.2, 1.4, yw - 1.4, yw - 0.4, config.seg(24))]
    ft = 0.6
    for k, dx in enumerate((-1.0, 0.0, 1.0) if not config.FDM else ()):     # FDM: no feathers (audited fragile)
        staff.append(Manifold.batch_hull([box(dx * 0.5 - ft / 2, dx * 0.5 + ft / 2, yw - 1.2, yw - 0.6, SP + 24.0, SP + 24.1),
                                          box(dx * 1.6 - ft / 2, dx * 1.6 + ft / 2, yw - 1.4, yw - 0.8, SP + 20.4 + 0.3 * k, SP + 21.0 + 0.3 * k)]))
    out.append(_at(U(staff), 200.0))
    # herb bundles on pegs (polar angle 35)
    hb = []
    for dx in (-2.2, 0.0, 2.2):
        pw = fdm_pick(0.4, 0.6)
        hb.append(box(dx - pw, dx + pw, yw - 2.0, yw + 0.3, SP + 21.0, SP + 21.0 + 2 * pw))
        hb.append(Manifold.batch_hull([box(dx - pw, dx + pw, yw - 1.6 - fdm_pick(0, 0.3), yw - 0.8, SP + 21.0, SP + 21.1),
                                       box(dx - 0.9, dx + 0.9, yw - 2.0, yw + 0.3, SP + 15.6, SP + 16.4)]))
    out.append(_at(U(hb), 35.0))
    # lidded medicine chest by the wall (polar angle -15)
    ch = U([box(-2.2, 2.2, yw - 4.6, yw - 1.4, L_FZ - 0.1, L_FZ + 2.8),
            Manifold.batch_hull([box(-2.3, 2.3, yw - 4.7, yw - 1.3, L_FZ + 2.79, L_FZ + 2.8),
                                 box(-2.0, 2.0, yw - 4.2, yw - 1.8, L_FZ + 3.6, L_FZ + 3.61)])])
    out.append(_at(ch, -15.0))
    return out


def _crescent():
    o = CrossSection.circle(3.2, config.seg(48))
    i = CrossSection.circle(2.7, config.seg(48)).translate((0.0, 1.5))
    rr = fdm_pick(0.4, 0.55)
    return (o - i).offset(-rr, JoinType.Round, 2.0, config.seg(24)).offset(rr, JoinType.Round, 2.0, config.seg(24))


def _pole_shaft(x, y, top):
    return cyl(x, y, SP - 0.3, 1.9, top - SP + 0.3, config.seg(32), r2=1.6)


def _band(x, y, z, r):
    return Manifold.batch_hull([cyl(x, y, z, r, 0.01, config.seg(32)), cyl(x, y, z + 0.5, r + 0.5, 0.6, config.seg(32))])


def _pole_a(x, y):
    """Crescent pole: banded foot, three stacked lozenges, a face disc, a collar, a crescent top."""
    top = SP + 38.5
    parts = [_pole_shaft(x, y, top), _band(x, y, SP + 3.5, 1.85), _band(x, y, SP + 5.2, 1.85)]
    sp = Manifold.sphere(0.4, config.seg(12))
    for zc in (SP + 10.0, SP + 16.0, SP + 22.0):
        pts = [(0, 0, 2.6), (0, 0, -2.6), (2.6, 0, 0), (-2.6, 0, 0), (0, 2.6, 0), (0, -2.6, 0)]
        parts.append(Manifold.batch_hull([sp.translate((x + px, y + py, zc + pz)) for px, py, pz in pts]))
    zf = SP + 28.5
    t = fdm_pick(1.8, 2.0)
    disc = cyl_y(x, zf, 3.0, y - t / 2 - 0.4, y + t / 2, config.seg(40))
    cuts = [cyl_y(x + sx * 1.1, zf + 0.6, fdm_pick(0.55, 0.7), y - t / 2 - 0.6, y - t / 2 - 0.4 + 0.45, config.seg(16)) for sx in (-1, 1)]
    cuts.append(box(x - 1.1, x + 1.1, y - t / 2 - 0.6, y - t / 2 - 0.4 + 0.45, zf - 1.5, zf - 1.5 + fdm_pick(0.5, 0.7)))
    parts.append(D(disc, cuts))
    parts.append(_band(x, y, SP + 34.0, 1.65))
    c = Manifold.extrude(_crescent(), fdm_pick(1.6, 1.8)).translate((0, 0, -fdm_pick(1.6, 1.8) / 2)).rotate((90, 0, 0))
    parts.append(c.translate((x, y, top + 2.0)))
    return U(parts)


def _pole_b(x, y, rng):
    """Sun pole: spiral rib, two wing boards rising at 45 degrees, a rayed sun disc on top."""
    top = SP + 38.5
    parts = [_pole_shaft(x, y, top), _band(x, y, SP + 2.4, 1.85)]
    rr = fdm_pick(0.45, 0.55)
    pts = []
    n = 40
    for k in range(n + 1):
        f = k / n
        a = 2 * math.pi * 2.5 * f
        z = SP + 3.5 + 18.0 * f
        r = 1.9 - 0.3 * (z - SP) / 38.8
        pts.append((x + r * math.cos(a), y + r * math.sin(a), z))
    for p, q in zip(pts[:-1], pts[1:]):
        parts.append(rod(p, q, rr, config.seg(10)))
    t = fdm_pick(1.0, 1.3)
    wing = CrossSection([[(0.0, 0.0), (4.6, 4.6), (4.6, 6.2), (0.0, 2.4)]])
    for s in (-1, 1):
        w = Manifold.extrude(wing, t).translate((0, 0, -t / 2)).rotate((90, 0, 0))
        if s < 0:
            w = w.mirror((1, 0, 0))
        if not config.FDM:
            w = D(w, [box(u - 0.17, u + 0.17, -t / 2 - 0.1, -t / 2 + 0.3, u + 0.8, u + 3.0) for u in (1.6, 2.8, 4.0)]
                  if s > 0 else [box(-u - 0.17, -u + 0.17, -t / 2 - 0.1, -t / 2 + 0.3, u + 0.8, u + 3.0) for u in (1.6, 2.8, 4.0)])
        parts.append(w.translate((x, y, SP + 25.0)))
    parts.append(_band(x, y, SP + 33.0, 1.65))
    zs = top + 2.0
    td = fdm_pick(1.6, 1.8)
    disc = cyl_y(x, zs, 2.6, y - td / 2, y + td / 2, config.seg(48))
    if not config.FDM:
        disc = D(disc, [cyl_y(x, zs, 1.9, y - td / 2 - 0.1, y - td / 2 + 0.3, config.seg(40)) -
                        cyl_y(x, zs, 1.5, y - 1, y + 1, config.seg(40))])
    parts.append(disc)
    parts.append(cyl_y(x, zs, 1.0, y - td / 2 - 0.4, y + td / 2, config.seg(24)))
    tr = fdm_pick(0.7, 0.8)
    for k in range(5):
        a = math.radians(10 + 40 * k)
        cx_, cz_ = math.cos(a), math.sin(a)
        ray = CrossSection([[(-tr, 0.0), (tr, 0.0), (0.0, 2.0)]])
        r_ = Manifold.extrude(ray, td * 0.8).translate((0, 0, -td * 0.4)).rotate((90, 0, 0))
        r_ = r_.rotate((0, -(math.degrees(a) - 90), 0)).translate((x + 2.3 * cx_, y, zs + 2.3 * cz_))
        parts.append(r_)
    return U(parts)


def _bone(x, y, z):
    s = Manifold.sphere(fdm_pick(0.5, 0.6), config.seg(12))
    k = fdm_pick(0.35, 0.5)
    shaft = rod((x - 1.1, y, z), (x + 1.1, y, z), k, config.seg(10))
    knobs = [s.translate((x + sx * 1.2, y, z + sz * 0.3)) for sx in (-1, 1) for sz in (-1, 1)]
    return U([shaft] + knobs)


def _feather(x, y, z, L=3.4):
    t = fdm_pick(0.6, 1.0)
    vane = Manifold.sphere(1.0, config.seg(20)).scale((0.75, t / 2, L / 2)).translate((x, y, z - L / 2))
    quill = rod((x, y - t / 2, z + 0.2), (x, y - t / 2, z - L + 0.4), fdm_pick(0.3, 0.45), config.seg(10))
    return U([vane, quill])


def _charms():
    parts = []
    cr = fdm_pick(0.35, 0.5)
    sp = Manifold.sphere(fdm_pick(0.55, 0.65), config.seg(12))
    for i, x in enumerate((-5.6, -3.0, -0.4, 2.2, 4.8)):
        L = (3.0, 1.8, 2.6, 1.6, 2.8)[i]
        z1 = L_ZB - L
        parts.append(rod((x, L_PY, L_ZB), (x, L_PY, z1), cr, config.seg(10)))
        parts.append(sp.translate((x, L_PY, z1 + 0.9)))
        if i % 2 == 0:
            parts.append(_bone(x, L_PY, z1 - 0.3))
        else:
            parts.append(_feather(x, L_PY, z1 + 0.2))
    return U(parts)


def _l_poles(rng):
    parts = [_pole_a(-L_PX, L_PY), _pole_b(L_PX, L_PY, rng)]
    parts.append(rod((-L_PX, L_PY, L_ZB), (L_PX, L_PY, L_ZB), fdm_pick(0.8, 0.9), config.seg(16)))
    for x in (-L_PX, L_PX):
        parts.append(lashing(x, L_PY, L_ZB - 1.0, 1.65))
        for k in range(4):                                         # packing stones and snow at the foot
            a = math.radians(45 + 90 * k + rng.uniform(-15, 15))
            parts.append(Manifold.sphere(1.0, config.seg(14)).scale((1.2, 1.0, 0.8))
                         .translate((x + 2.2 * math.cos(a), L_PY + 2.2 * math.sin(a), SP + 0.3)))
        parts.append(snow_cap(x + 0.8, L_PY + 1.0, SP - 0.1, 2.6, 1.8, 1.3))
    parts.append(_charms())
    return U(parts)


def _l_base(rng):
    keep = U([cyl(0, 0, 0, L_RO + 5.0, 80, config.seg(64)), box(-14, 14, -G, -12, 0, 80)])
    plate = snow_plate(G, rng, keep, drifts=3, rocks=2)
    dr = []
    for ad, a, h in ((25.0, 9.0, 4.5), (70.0, 11.0, 7.0), (115.0, 11.0, 7.5), (160.0, 9.0, 5.5), (340.0, 6.0, 3.0)):
        t = math.radians(ad)
        dr.append(_drift((L_RO + 0.8) * math.cos(t), (L_RO + 0.8) * math.sin(t), SP - 0.2, a, 5.5, h, ad + 90))
    drifts = D(U(dr), [cyl(0, 0, 0, L_RI, 100, config.seg(64))]) ^ box(-G + 0.7, G - 0.7, -G + 0.7, G - 0.7, 0, 100)
    base = U([plate, _l_wall(rng), drifts, _l_interior(rng), _l_poles(rng), ring_lip(L_RI, L_ZW)])
    return _clip_plate(base)


def _ell_pt(t, phi, off=0.0):
    """Point and unit normal on the dome's outer ellipsoid at polar t (0 = rim) and azimuth phi."""
    r, z = L_RD * math.cos(t), L_HD * math.sin(t)
    n = np.array([math.cos(t) / L_RD, math.sin(t) / L_HD])
    n = n / np.linalg.norm(n)
    p = np.array([(r + n[0] * off) * math.cos(phi), (r + n[0] * off) * math.sin(phi), L_ZW + z + n[1] * off])
    nn = np.array([n[0] * math.cos(phi), n[0] * math.sin(phi), n[1]])
    return p, nn


def _l_dome(rng):
    s = config.seg(96)
    outer = Manifold.sphere(1.0, s).scale((L_RD, L_RD, L_HD)).translate((0, 0, L_ZW)) ^ box(-30, 30, -30, 30, L_ZW, L_ZW + 30)
    parts = [outer]
    hem = cyl(0, 0, L_ZW, L_RD + 0.5, 1.4, s) - cyl(0, 0, L_ZW - 1, L_RD - 1.5, 4, s)
    parts.append(hem)
    # stitched seams down eight meridians
    sr = fdm_pick(0.5, 0.6)
    ts = np.linspace(0.12, 1.3, 8)
    for k in range(8):
        phi = 2 * math.pi * (k + 0.5) / 8
        for ta, tb in zip(ts[:-1], ts[1:]):
            pa, na = _ell_pt(ta, phi, 0.15)
            pb, nb = _ell_pt(tb, phi, 0.15)
            parts.append(stitch_seam(pa, pb, sr, 2, normal=(na + nb) / 2))
    # two binding ropes
    rr = fdm_pick(0.45, 0.55)
    for tr in (0.35, 0.8):
        n = 48
        pts = [_ell_pt(tr, 2 * math.pi * i / n, 0.1)[0] for i in range(n + 1)]
        parts += [rod(p, q, rr, config.seg(10)) for p, q in zip(pts[:-1], pts[1:])]
    # smoke-hole collar and frame-pole ends
    ztop = L_ZW + L_HD
    hole_r = 2.2
    parts.append(cyl(0, 0, ztop - 1.2, 3.4, 1.8, config.seg(48)))
    pr = fdm_pick(0.6, 0.65)
    for k in range(4):
        a = math.radians(45 + 90 * k)
        parts.append(rod((2.0 * math.cos(a), 2.0 * math.sin(a), ztop - 3.5), (3.4 * math.cos(a), 3.4 * math.sin(a), ztop + 3.0), pr, config.seg(12)))
    # snow blanket on the crown and windward (back) side, with lumps on its edge
    snow = Manifold.sphere(1.0, s).scale((L_RD + 1.0, L_RD + 1.0, L_HD + 1.0)).translate((0, 0, L_ZW))
    # cut by vertical and horizontal planes, which meet the shell squarely (no feathered edge)
    half = box(-60, 60, -3.0, 60, L_ZW + 4.0, L_ZW + 60).rotate((0, 0, 12.0))
    parts.append(D(snow ^ half, [cyl(0, 0, L_ZW, 4.4, 40, config.seg(48))]))
    for phi_d, t in ((60.0, 0.55), (90.0, 0.3), (120.0, 0.55), (30.0, 0.95), (150.0, 0.95), (90.0, 0.75), (0.0, 1.2), (180.0, 1.2)):
        p, nrm = _ell_pt(t, math.radians(phi_d), 0.7)
        tang = np.array([-math.sin(math.radians(phi_d)), math.cos(math.radians(phi_d)), 0.0])
        parts.append(flat_rod(p - tang * 1.8, p + tang * 1.8, 1.4, fdm_pick(0.6, 0.7), nrm))
    cavity = cyl(0, 0, L_ZW - 1.0, L_C + 1.0, L_C + 1.0, s, r2=0.0)
    hole = cyl(0, 0, L_ZW + L_C - 3.0, hole_r, 30, config.seg(32))
    dome = D(U(parts), [cavity, hole, ring_lip(L_RI, L_ZW, grow=lip_gap())])
    return dome ^ box(-30, 30, -30, 30, L_ZW, 200)


def shaman_lodge(seed=202):
    rng = np.random.default_rng(seed)
    return {"base": _l_base(rng), "dome": _clip_plate(_l_dome(rng))}


ARCTIC_LODGES = {
    "arctic_log_cabin": ("Log Cabin", (2, 2), log_cabin),
    "arctic_watchtower": ("Ice and Stone Watchtower", (2, 2), watchtower),
    "arctic_shaman_lodge": ("Shaman's Lodge", (2, 2), shaman_lodge),
}

log_cabin.open_view = (("roof",),)
watchtower.open_view = (("platform",), ("platform", "stage"))
shaman_lodge.open_view = (("dome",),)


# /// mesh_viewer
# {"path": "dnd-minis/src/village/arctic_lodges.py",
#  "items": [
#   {"id": "village:arctic_log_cabin", "name": "Log Cabin", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/arctic_log_cabin.jpg", "function": "log_cabin",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_shaman_lodge", "name": "Shaman's Lodge", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/arctic_shaman_lodge.jpg", "function": "shaman_lodge",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}},
#   {"id": "village:arctic_watchtower", "name": "Ice and Stone Watchtower", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/arctic_watchtower.jpg", "function": "watchtower",
#    "tags": {
#     "environment": ["arctic"],
#     "set": ["arctic"]}}
#  ]}
# ///
