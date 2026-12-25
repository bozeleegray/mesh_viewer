"""Rustic Town Village Hall (#158, set #146). A half-timber meeting hall on a fieldstone plinth with a gabled
entrance porch (stone step, two posts with knee braces, a shingled 45-degree porch roof) and a notice board
with pinned papers beside the door. Inside: a long trestle table with two benches and a head chair, tankards,
a candlestick, scrolls and a ledger on the table, and a stone fireplace breast with logs on the east wall,
under a removable 50-degree shingle roof. Detail pass (#1740): banners, a mantel shelf with candlesticks and a
jug, a log basket and fire irons, a record chest, a back-wall bench under a framed charter and a sconce, a peg rail
with cloaks and a satchel, and outside a bench and a summons bell. Builder returns {piece_name: Manifold} in assembled position and is
registered in buildings.BUILDINGS."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import (FLOOR, T, D, U, box, cyl, cyl_x, cyl_y, floorboards, gable_roof, on_face, prism, rod,
                          stone_texture, walls)

W, DP, HW = 66.0, 32.0, 50.0        # hall body: width, depth, wall height
YS = 4.0                            # body shift: front wall outer face at y = -12
XZ_Y = np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float)     # profile (x, z) extruded along y


def _hull(*parts):
    return Manifold.batch_hull(list(parts))


def _porch_roof(hs, rng_unused=None):
    """Gabled porch roof, ridge along Y, exactly 45 degrees: a 2 mm (vertical) slab on a half-span hs with
    shingle grooves (resin only) and the timber gable triangle under it at the front."""
    ze = 34.6
    za = ze + hs
    slab = prism([(-hs, ze), (0, za), (hs, ze), (hs, ze + 2.0), (0, za + 2.0), (-hs, ze + 2.0)], -22.5, -11.7, A=XZ_Y)
    if not config.FDM:
        r2 = math.sqrt(0.5)
        cuts = []
        slope = hs * math.sqrt(2.0)
        for s in np.arange(2.6, slope - 1.0, 2.6):
            for sx in (1, -1):
                p = np.array([sx * (hs - s * r2), ze + 2.0 + s * r2])
                dv = np.array([-sx * r2, r2])
                nv = np.array([sx * r2, r2])
                pts = [p + 0.2 * nv, p + 0.35 * dv + 0.2 * nv, p + 0.35 * dv - 0.3 * nv, p - 0.3 * nv]
                cuts.append(prism([tuple(q) for q in pts], -23.0, -11.7, A=XZ_Y))
        slab = D(slab, cuts)
    gable = prism([(-(hs - 1.0), 36.35), (0, za + 0.1), (hs - 1.0, 36.35)], -21.0, -19.0, A=XZ_Y)
    if not config.FDM:
        gable = gable - box(-0.175, 0.175, -21.1, -20.7, 36.5, za - 1.0)     # king post groove
    return U([slab, gable])


def _porch(hs):
    """Entrance porch in front of the door (y from -21.5 to -11.7): a fieldstone step, two posts on stone pads,
    side plates, a front tie beam, 45-degree knee braces and the gabled roof."""
    px = hs - 2.2
    step = box(-9.7, 9.7, -21.5, -11.7, 0, FLOOR)
    if not config.FDM:
        g = 0.175
        step = D(step, [box(-9.8, 9.8, y - g, y + g, FLOOR - 0.3, FLOOR + 0.1) for y in (-19.4, -17.2, -15.0)] +
                 [box(0.5 - g, 0.5 + g, -21.6, -11.8, FLOOR - 0.3, FLOOR + 0.1)])
    parts = [step]
    bl, bh = 5.0, 0.8
    yf = -18.6
    zb = 34.0
    for s in (-1, 1):
        x = s * px
        parts.append(box(x - 1.2, x + 1.2, -21.0, -18.6, 0, 36.4))                    # post
        parts.append(box(x - 2.0, x + 2.0, -21.8, -17.8, FLOOR - 0.05, FLOOR + 1.2))  # stone pad
        parts.append(box(x - 1.2, x + 1.2, -21.0, -11.7, zb, 38.05))                  # side plate (runs into the roof)
        parts.append(_hull(box(x - 0.6, x + 0.6, yf - 0.1, yf + bh, zb - bl - bh, zb - bl + bh),
                           box(x - 0.6, x + 0.6, yf + bl - bh, yf + bl + bh, zb - bh, zb + 0.05)))
    parts.append(box(-(hs - 1.0), hs - 1.0, -21.0, -18.6, zb, 36.4))                  # front tie beam
    parts.append(_porch_roof(hs))
    return U(parts)


def _notice_board(u, rng):
    """Notice board on the front wall (face-local, outer face at y = 0, outside at -y): a backing board in a
    frame, four pinned papers at slight angles and a small gabled hood."""
    z0, z1 = 18.0, 27.0
    bw = 3.25
    rw = fdm_min(0.6, 1.0)
    pt = fdm_pick(0.6, 1.0)
    yr = -(1.0 + pt + 0.3) if config.FDM else -1.6
    board = box(u - bw, u + bw, -1.0, 0.05, z0, z1)
    rim = box(u - bw - rw, u + bw + rw, yr, 0.05, z0 - rw, z1 + rw) - box(u - bw, u + bw, yr - 1, -0.99, z0, z1)
    parts = [board, rim]
    cells = [(u - 1.6, 24.75, (2.2, 2.8)), (u + 1.6, 24.75, (2.0, 2.4)), (u - 1.6, 20.25, (2.6, 2.0)),
             (u + 1.6, 20.25, (1.8, 2.6))]
    pr = fdm_pick(0.35, 0.5)
    for cu, cz, (pw, ph) in cells:
        ang = rng.uniform(-8, 8)
        paper = box(-pw / 2, pw / 2, -pt, 0.05, -ph / 2, ph / 2).rotate((0, ang, 0)).translate((cu, -1.0, cz))
        pin = cyl_y(cu, cz + ph / 2 - 0.7, pr, -1.0 - pt - 0.4, -1.0 - pt + 0.05, 16)
        parts += [paper, pin]
    zh = z1 + rw - 0.05
    parts.append(prism([(u - 3.75, zh), (u + 3.75, zh), (u, zh + 2.5)], -2.0, 0.05, A=XZ_Y))
    return U(parts)


def _table(rng):
    """Long trestle table along X, centred at y = 4: planked top on three splayed trestles joined by two
    stretchers, with tankards, a candlestick, two rolled scrolls and a ledger on it."""
    zt = FLOOR + 9.0
    tt = 1.2
    top = box(-20, 20, 1.6, 6.4, zt - tt, zt)
    if not config.FDM:
        top = D(top, [box(-21, 21, y - 0.175, y + 0.175, zt - 0.3, zt + 0.1) for y in (3.2, 4.8)])
    rl = config.r_haft(0.6)
    parts = [top]
    zt0 = zt - tt + 0.7
    zb0 = FLOOR - 0.2
    for x in (-16.0, 0.0, 16.0):
        for yt, yb in ((3.2, 1.0), (4.8, 7.0)):
            parts.append(rod((x, yt, zt0), (x, yb, zb0), rl))
    f = (zt0 - (FLOOR + 3.0)) / (zt0 - zb0)
    rs = config.r_haft(0.5)
    for yt, yb in ((3.2, 1.0), (4.8, 7.0)):
        ys = yt + (yb - yt) * f
        parts.append(rod((-16.0, ys, FLOOR + 3.0), (16.0, ys, FLOOR + 3.0), rs))
    # tankards with handles
    rh = config.r_haft(0.45)
    for x, y in ((-12.0, 3.0), (-7.5, 5.3), (9.0, 3.4)):
        parts.append(cyl(x, y, zt - 0.05, 0.9, 1.65, 24))
        parts.append(rod((x + 0.6, y, zt + 0.4), (x + 1.7, y, zt + 0.4), rh))
        parts.append(rod((x + 1.7, y, zt + 0.4), (x + 1.7, y, zt + 1.3), rh))
        parts.append(rod((x + 1.7, y, zt + 1.3), (x + 0.6, y, zt + 1.3), rh))
    # candlestick
    cx, cy = -1.5, 4.0
    parts += [cyl(cx, cy, zt - 0.05, fdm_pick(0.9, 1.0), 0.65, 24),
              cyl(cx, cy, zt + 0.5, fdm_min(0.6, 0.8), 2.5, 16),
              cyl(cx, cy, zt + 3.0, 0.6, 1.5, 16)]
    # scrolls and ledger
    parts.append(cyl_x(2.8, zt + 0.55, 0.6, 3.5, 7.0, 16))
    parts.append(cyl_x(5.4, zt + 0.55, 0.6, 4.0, 7.5, 16))
    parts.append(box(11.5, 14.5, 2.9, 5.1, zt - 0.05, zt + 0.8))
    return U(parts)


def _bench(yc):
    """Bench along X: a plank seat on three plank-leg pairs."""
    zs = FLOOR + 5.0
    parts = [box(-18, 18, yc - 1.2, yc + 1.2, zs - 1.2, zs)]
    parts += [box(x - 0.6, x + 0.6, yc - 1.2, yc + 1.2, FLOOR - 0.2, zs - 1.2 + 0.05) for x in (-16.0, 0.0, 16.0)]
    return U(parts)


def _chair():
    """Head chair at the -X end of the table: a seat on four legs and a tall back."""
    x, y = -24.0, 4.0
    zs = FLOOR + 5.0
    parts = [box(x - 2, x + 2, y - 2, y + 2, zs - 1.2, zs),
             box(x - 2, x - 0.8, y - 2, y + 2, zs - 1.2, FLOOR + 13.0)]
    parts += [box(*((x - 2, x - 0.8) if sx < 0 else (x + 0.8, x + 2)), *((y - 2, y - 0.8) if sy < 0 else (y + 0.8, y + 2)),
                  FLOOR - 0.2, zs - 1.2 + 0.05) for sx in (-1, 1) for sy in (-1, 1)]
    return U(parts)


def _hearth(rng):
    """Fireplace breast of fieldstone against the inside of the east wall, with a firebox (cut only into the
    breast) holding three logs, and a hearthstone in front."""
    breast = box(27.6, 30.6, -2.0, 10.0, 0, 40.0)
    breast = breast - box(28.6, 30.7, 0.5, 7.5, FLOOR, 12.0)
    if not config.FDM:
        for z in np.arange(5.0, 39.0, 3.4):
            breast = breast - box(27.5, 27.9, -2.1, 10.1, z - 0.175, z + 0.175)
    stone = box(26.8, 28.7, -2.4, 10.4, FLOOR - 0.3, FLOOR + 0.6)
    rl = 0.9
    logs = [rod((29.6 + dx, y0, z), (29.6 + dx, y1, z), rl)
            for dx, y0, y1, z in ((0.0, 1.0, 6.8, FLOOR + 0.85), (0.1, 1.4, 6.4, FLOOR + 2.5), (-0.1, 1.8, 6.0, FLOOR + 4.15))]
    return U([breast, stone] + logs)


# ---- detail pass (#1740) -------------------------------------------------------------------------------------
XI = W / 2 - T                      # inner face of the end walls: x = +-30.6
YF, YB = YS - DP / 2 + T, YS + DP / 2 - T     # inner faces of the front and back walls: y = -9.6, 17.6


def _ell(x, y, z, rx, ry, rz, seg=20):
    return Manifold.sphere(1.0, config.seg(seg)).scale((rx, ry, rz)).translate((x, y, z))


def _banner(yc):
    """Banner hung on the west wall (inner face x = -XI, room at +x): a pole on two pegs with ball finials, a
    cloth with a swallowtail foot, a lozenge emblem and a band in relief."""
    ct = fdm_pick(0.9, 1.1)
    rp = fdm_pick(0.6, 0.7)
    rel = fdm_pick(0.45, 0.6)
    x0 = -XI - 0.1
    zt, zb = FLOOR + 31.5, FLOOR + 17.5
    hw = 2.3
    cloth = box(x0, -XI + ct, yc - hw, yc + hw, zb, zt)
    cloth = cloth - prism([(yc - 1.4, zb - 0.1), (yc + 1.4, zb - 0.1), (yc, zb + 2.6)], x0 - 1, -XI + ct + 1)
    xr = -XI + ct
    emblem = box(-1.25, 1.25, -1.25, 1.25, 0, rel).rotate((0, 0, 45)).rotate((0, 90, 0)).translate((xr - 0.05, yc, zb + 8.5))
    band = box(xr - 0.05, xr + rel, yc - hw, yc + hw, zb + 4.2, zb + 5.2)
    zp = zt + 0.6
    pole = cyl_y(xr + 0.3, zp, rp, yc - hw - 0.8, yc + hw + 0.8, 16)
    fin = [_ell(xr + 0.3, yc + s * (hw + 1.2), zp, 0.8, 0.8, 0.8, 16) for s in (-1, 1)]
    pegs = [box(x0, xr + 0.6, y - 0.5, y + 0.5, zp - 1.4, zp - 0.2) for y in (yc - hw + 0.6, yc + hw - 0.6)]
    return U([cloth, emblem, band, pole] + fin + pegs)


def _candlestick(x, y, z):
    """Pricket candlestick: a round foot, a stem, a drip pan and a candle."""
    return U([cyl(x, y, z - 0.05, fdm_pick(0.9, 1.0), 0.6, 20), cyl(x, y, z + 0.5, fdm_min(0.45, 0.55), 1.8, 12),
              cyl(x, y, z + 2.2, fdm_pick(0.75, 0.85), fdm_min(0.45, 0.6), 16), cyl(x, y, z + 2.5, 0.5, 1.8, 12)])


def _jug(x, y, z, r=1.1, h=2.8):
    """Earthenware jug with a strap handle toward -x."""
    from manifold3d import CrossSection
    prof = [(0.0, 0.0), (r * 0.75, 0.0), (r, h * 0.3), (r * 0.9, h * 0.6), (r * 0.5, h * 0.8), (r * 0.5, h - 0.4),
            (r * 0.62, h - 0.2), (r * 0.62, h), (0.0, h)]
    body = Manifold.revolve(CrossSection([prof]), config.seg(32)).translate((x, y, z - 0.05))
    strap = box(x - r - 0.9, x - r * 0.5, y - 0.45, y + 0.45, z + h * 0.35, z + h - 0.2)
    if not config.FDM:
        strap = strap - box(x - r - 0.1, x - r * 0.9, y - 1, y + 1, z + h * 0.35 + 0.8, z + h - 1.0)
    return U([body, strap])


def _mantel():
    """Oak mantel shelf across the hearth breast (front face x = 27.6) on two corbels, with two candlesticks
    and a jug on it."""
    st = fdm_min(1.0, 1.2)
    zs = FLOOR + 14.0
    parts = [box(25.9, 27.8, -2.6, 10.6, zs - st, zs)]
    parts += [prism([(27.7, zs - st + 0.05), (26.2, zs - st + 0.05), (27.7, zs - 3.2)], y - 0.5, y + 0.5, A=XZ_Y)
              for y in (-1.6, 9.6)]
    parts += [_candlestick(26.8, -1.3, zs), _candlestick(26.8, 9.3, zs), _jug(26.9, 4.0, zs)]
    return U(parts)


def _log_basket(x, y, rng):
    """Wicker log basket by the hearth: a tapered body with weave grooves (resin only), a rolled rim and three
    split logs standing in it at a slant."""
    r, h = 2.3, 3.6
    body = cyl(x, y, FLOOR - 0.3, r - 0.3, h + 0.3, config.seg(32), r2=r)
    if not config.FDM:
        body = D(body, [cyl(x, y, z, r + 1.0, 0.35, config.seg(32)) - cyl(x, y, z - 0.5, r - 0.62 + 0.3 * (z - FLOOR) / h, 1.4, config.seg(32))
                        for z in np.arange(FLOOR + 0.8, FLOOR + h - 0.8, 0.9)])
    rim = cyl(x, y, FLOOR + h - fdm_pick(0.9, 1.3), r + 0.4, fdm_pick(0.9, 1.3), config.seg(32))
    logs = []
    for k, (dx, dy) in enumerate(((-0.8, -0.6), (0.7, -0.4), (0.0, 0.8))):
        a = rng.uniform(0, 360)
        lg = Manifold.cylinder(6.0, 0.85, 0.85, 7).rotate((0, 0, a)).rotate((12 * (1 if k % 2 else -1), 8, 0))
        logs.append(lg.translate((x + dx, y + dy, FLOOR + 0.6)))
    return U([body, rim] + logs)


def _fire_irons(y):
    """Poker and shovel leaning on the south end of the hearth breast."""
    rh = config.r_haft(0.45)
    poker = rod((26.0, y, FLOOR - 0.2), (27.2, y + 0.4, FLOOR + 11.0), rh)
    hook = rod((26.0, y, FLOOR + 0.2), (26.0, y - 1.0, FLOOR + 1.0), rh)
    sh = rod((25.8, y - 1.6, FLOOR + 1.6), (27.2, y - 1.2, FLOOR + 10.5), rh)
    blade = box(25.2, 26.6, y - 2.6, y - 0.6, FLOOR - 0.2, FLOOR + 1.8).rotate((0, 0, 0))
    blade = blade - box(25.2 + fdm_pick(0.6, 1.0), 27, y - 2.6 + fdm_pick(0.6, 1.0), y - 0.6 - fdm_pick(0.6, 1.0), FLOOR + 0.6, FLOOR + 3)
    knob = [_ell(27.25, y + 0.42, FLOOR + 11.2, 0.6, 0.6, 0.6, 12), _ell(27.25, y - 1.18, FLOOR + 10.7, 0.6, 0.6, 0.6, 12)]
    return U([poker, hook, sh, blade] + knob)


def _record_chest(x0, x1, y0, y1):
    """Iron-banded record chest: a plank box with a slightly overhanging lid, the lid seam and board joints cut
    (resin only), two iron straps over the lid and front, a hasp and end handles."""
    h = 3.6
    body = box(x0, x1, y0, y1, FLOOR - 0.2, FLOOR + h - 0.9)
    lid = _hull(box(x0 - 0.3, x1 + 0.3, y0 - 0.3, y1 + 0.3, FLOOR + h - fdm_pick(0.9, 1.4), FLOOR + h - 0.4),
                box(x0, x1, y0 + 0.4, y1 - 0.4, FLOOR + h - 0.4, FLOOR + h + 0.3))
    cuts = []
    if not config.FDM:
        cuts = [box(x0 - 1, x1 + 1, y0 - 1, y1 + 1, FLOOR + 1.4, FLOOR + 1.75) - box(x0 + 0.35, x1 - 0.35, y0 + 0.35, y1 - 0.35, 0, 20)]
    sp = fdm_pick(0.35, 0.5)
    straps = []
    lb = FLOOR + h - fdm_pick(0.9, 1.4)
    for y in (y0 + 1.1, y1 - 1.1):   # straps follow the lid's sloped top, so no strap edge stands clear of it
        straps.append(_hull(box(x0 - 0.3 - sp, x1 + 0.3 + sp, y - 0.45, y + 0.45, lb - 0.1, FLOOR + h - 0.4 + sp * 0.4),
                            box(x0 - sp, x1 + sp, y - 0.45, y + 0.45, FLOOR + h - 0.4, FLOOR + h + 0.3 + sp)))
        straps.append(box(x1 - 0.1, x1 + sp, y - 0.45, y + 0.45, FLOOR + 0.2, FLOOR + h))
    xm = (x0 + x1) / 2
    ym = (y0 + y1) / 2
    hasp = box(x1 + 0.2, x1 + 0.3 + fdm_pick(0.5, 0.7), ym - 0.6, ym + 0.6, FLOOR + h - 2.0, FLOOR + h - 0.2)
    handles = [box(xm - 0.9, xm + 0.9, yy - 0.7 * s, yy + 0.05 * s, FLOOR + 1.8, FLOOR + 2.4) if s > 0 else
               box(xm - 0.9, xm + 0.9, yy - 0.05, yy + 0.7, FLOOR + 1.8, FLOOR + 2.4) for yy, s in ((y0, 1), (y1, -1))]
    return U([D(U([body, lid]), cuts), hasp] + straps + handles)


def _wall_bench(x0, x1):
    """Plank bench against the back wall (inner face YB, room at -y) on plank legs."""
    zs = FLOOR + 5.0
    st = fdm_min(1.0, 1.2)
    parts = [box(x0, x1, YB - 2.4, YB + 0.1, zs - st, zs)]
    parts += [box(x - 0.6, x + 0.6, YB - 2.2, YB + 0.05, FLOOR - 0.2, zs - st + 0.05) for x in np.linspace(x0 + 1.0, x1 - 1.0, 5)]
    return U(parts)


def _cloak(x, zpeg):
    """Cloak hung by its hood from a peg on the front wall (inner face YF, room at +y): a hull of a gathered
    neck and a broad hem, flattened against the wall, with the hood bunched over the peg."""
    body = _hull(_ell(x, YF + 0.7, zpeg - 1.4, 1.0, 0.7, 0.8), _ell(x, YF + 1.0, zpeg - 7.5, 2.4, 1.0, 1.2),
                 _ell(x + 0.3, YF + 0.9, zpeg - 9.5, 2.2, 0.9, 0.6))
    hood = _ell(x, YF + 1.2, zpeg - 0.6, 1.3, 1.1, 1.3)
    if not config.FDM:   # two folds down the front
        body = D(body, [box(x + dx - 0.2, x + dx + 0.2, YF + 1.5, YF + 3, zpeg - 9.0, zpeg - 3.5) for dx in (-0.9, 0.9)])
    return U([body, hood])


def _peg_rail(x0, x1, z):
    """Peg rail on the front wall east of the door with two cloaks and a satchel."""
    rh = config.r_haft(0.45)
    rail = box(x0, x1, YF - 0.1, YF + 0.9, z - 0.6, z + 0.6)
    pegs = [rod((x, YF + 0.8, z), (x, YF + 2.0, z + 0.5), rh) for x in (x0 + 1.5, x0 + 5.5, x1 - 1.5)]
    bag = box(x1 - 3.0, x1, YF + 0.8, YF + 2.0, z - 6.5, z - 3.5)
    flap = box(x1 - 3.1, x1 + 0.1, YF + 1.8, YF + 2.3, z - 4.8, z - 3.4)
    strap = [rod((x1 - 2.6, YF + 1.6, z - 3.6), (x1 - 1.5, YF + 1.8, z + 0.4), rh),
             rod((x1 - 0.4, YF + 1.6, z - 3.6), (x1 - 1.5, YF + 1.8, z + 0.4), rh)]
    return U([rail, bag, flap, _cloak(x0 + 1.5, z + 0.3), _cloak(x0 + 5.5, z + 0.3)] + pegs + strap)


def _charter(xc, z0, z1):
    """Framed charter on the back wall: a moulded frame, a recessed board with ruled lines (resin only) and a
    hanging wax seal on a ribbon."""
    fw = fdm_pick(0.8, 1.0)
    hw = 3.2
    fr = box(xc - hw - fw, xc + hw + fw, YB - 1.1, YB + 0.1, z0 - fw, z1 + fw)
    fr = fr - box(xc - hw, xc + hw, YB - 2, YB - 0.5, z0, z1)
    parts = [fr]
    if not config.FDM:
        fr = D(fr, [box(xc - hw + 0.8, xc + hw - 0.8, YB - 0.7, YB - 0.3, z, z + 0.3) for z in np.arange(z0 + 3.0, z1 - 0.8, 1.2)])
        parts = [fr]
    parts.append(box(xc - 0.4, xc + 0.4, YB - 1.0, YB - 0.4, z0 - 2.0, z0 + 0.5))
    parts.append(cyl_y(xc, z0 - 2.4, 1.0, YB - 1.6, YB - 0.4, 20))
    return U(parts)


def _sconce(xc, z):
    """Wall sconce on the back wall: a backplate, an arm, a drip cup and a candle."""
    rh = config.r_haft(0.45)
    plate = box(xc - 0.9, xc + 0.9, YB - 0.6, YB + 0.1, z - 2.5, z + 1.0)
    arm = rod((xc, YB - 0.4, z - 1.8), (xc, YB - 2.4, z - 0.4), rh)
    cup = cyl(xc, YB - 2.4, z - 0.6, fdm_pick(0.8, 0.9), fdm_min(0.5, 0.6), 16)
    candle = cyl(xc, YB - 2.4, z - 0.2, 0.5, 2.0, 12)
    return U([plate, arm, cup, candle])


def _porch_bench(x0, x1):
    """Bench against the outside of the front wall (outer face y = YS - DP / 2) under the west window, on plank
    legs."""
    yw = YS - DP / 2
    zs = 5.2
    st = fdm_min(1.0, 1.4)
    parts = [box(x0, x1, yw - 2.6, yw + 0.1, zs - st, zs)]
    lw = fdm_pick(0.6, 0.8)
    parts += [box(x - lw, x + lw, yw - 2.4, yw + 0.05, -0.0, zs - st + 0.05) for x in (x0 + 1.0, x1 - 1.0)]
    return U(parts)


def _bell(x, zb):
    """Summons bell on a wall bracket above the open door leaf: a bracket arm with a brace from the front wall, a bell of
    revolution (mouth hollowed on resin) with its clapper ball, and a pull rope."""
    from manifold3d import CrossSection
    yw = YS - DP / 2
    yb = yw - 4.0
    arm = box(x - 0.6, x + 0.6, yb - 0.8, yw + 0.1, zb, zb + 1.2)
    brace = rod((x, yw + 0.05, zb - 2.2), (x, yw - 2.6, zb + 0.2), config.r_haft(0.5))
    prof = [(0.0, 0.0), (1.5, 0.0), (1.7, 0.25), (1.6, fdm_pick(0.6, 1.0)), (1.15, 1.6), (1.0, 2.4), (0.75, 2.9), (0.0, 3.0)]
    bell = Manifold.revolve(CrossSection([prof]), config.seg(32))
    if not config.FDM:
        bell = bell - Manifold.revolve(CrossSection([[(0.0, -0.1), (0.85, -0.1), (0.7, 1.3), (0.0, 1.5)]]), config.seg(32))
    bell = bell.translate((x, yb, zb - 3.1))
    clapper = _ell(x, yb, zb - 3.4, 0.55, 0.55, 0.55, 12) + rod((x, yb, zb - 1.2), (x, yb, zb - 3.4), config.r_haft(0.4))
    yoke = box(x - 0.5, x + 0.5, yb - 0.6, yb + 0.6, zb - 0.2, zb + 0.1)
    rope = rod((x, yb, zb - 3.2), (x, yb, zb - 9.0), config.r_haft(0.45))
    tassel = _ell(x, yb, zb - 9.3, 0.6, 0.6, 0.8, 12)
    return U([arm, brace, bell, clapper, yoke, rope, tassel])


def village_hall(seed=158):
    """Village hall, 3x2. Half-timber body (66 x 32) with a gabled entrance porch and a notice board on the
    front, a long table with benches and a stone hearth inside, and a removable 50-degree shingle roof.
    Two pieces: hall and roof."""
    rng = np.random.default_rng(seed)
    win = lambda u, sh: {"kind": "window", "u": u, "z0": 16.0, "w": 8.0, "h": 11.0, "shutters": sh}
    faces = {"front": [{"kind": "door", "u": 0.0, "z0": FLOOR, "w": 11.0, "h": 31.0, "leaf": "left"},
                       win(-24.0, True), win(24.0, True)],
             "back": [win(-21.0, False), win(0.0, False), win(21.0, False)],
             "left": [win(0.0, True)],
             "right": []}
    body = walls(W, DP, HW, faces, "timber", rng, plinth=6.0)
    body = body - floorboards(W, DP, FLOOR, pitch=3.2)
    body = body + on_face(_notice_board(11.0, rng), "front", W, DP)
    body = body.translate((0, YS, 0))

    inside = U([_table(rng), _bench(-1.0), _bench(9.0), _chair(), _hearth(rng)])
    # detail pass (#1740): a separate random stream, so the walls' textures keep their sequence
    drng = np.random.default_rng(seed + 7)
    inside = U([inside, _banner(-4.6), _banner(12.6), _mantel(), _log_basket(25.0, 13.6, drng), _fire_irons(-3.6),
                _record_chest(-30.7, -27.2, -8.6, -3.4), _wall_bench(-27.0, 20.0), _peg_rail(9.0, 18.5, FLOOR + 21.0),
                _charter(-10.5, FLOOR + 17.0, FLOOR + 26.0), _sconce(10.5, FLOOR + 22.0)])
    outside = U([_porch_bench(-30.2, -19.2), _bell(-11.2, 35.6)])   # clear of the open door leaf (x -18.4 .. -7.4, to z 33)

    roof, _ = gable_roof(W, DP, HW, np.random.default_rng(seed + 1), pitch=50, kind="shingle", gable="timber")
    roof = roof.translate((0, YS, 0))

    # porch roof must clear the main roof's front eave by 0.5 mm; shrink the half-span (45 degrees kept) if not
    zmin_roof = (roof ^ box(-10.5, 10.5, -25, -11.0, 0, 200)).bounding_box()[2]
    hs = 9.8
    porch = _porch(hs)
    while porch.bounding_box()[5] > zmin_roof - 0.5 and hs > 7.0:
        hs -= 0.2
        porch = _porch(hs)
    assert porch.bounding_box()[5] <= zmin_roof - 0.5, "porch roof does not clear the main roof"

    hall = U([body, inside, porch, outside])
    return {"hall": hall, "roof": roof}


village_hall.open_view = (("roof",),)
village_hall.open_el = 78.0   # the 50 mm walls hide the floor from the default 55-degree interior camera

VILLAGE_HALL = {"rustic_village_hall": ("Village Hall", (3, 2), village_hall)}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/village_hall.py",
#  "items": [
#   {"id": "village:rustic_village_hall", "name": "Village Hall", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/rustic_village_hall.jpg", "function": "village_hall",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
