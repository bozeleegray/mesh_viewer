"""Swamp Stilt Village (#293): Swamp Watchtower (#305, `swamp_watchtower`, 1x1).

A tall lookout on four braced log piles. The base print carries the water plate, the piles (two tiers of
lashed X braces on every side) and a pole ladder up the front; the lookout deck is a separate print that
seats on the pile-top pins; the square reed-thatch roof is a third print that seats on pins on the four
corner posts. The deck fills the whole square (25.0 mm), so one 25 mm base stands on it: the corner posts
and rail stubs stand in the corners, outside the 25 mm circle. Detail pass: a spear bundle and a hanging lantern in
the front deck corners; a moored dugout canoe and a wicker fish trap on the water. Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.vkit import CLEAR, G, D, U, box, cyl, rod
from village.stilts import PIN_H, SOCKET_EXTRA, _pin, cross_brace, footing, ladder, lashing, pin_r, round_pile
from village.swamp import WATER, lily_pad, reeds, water_plate, wattle_texture
from village.swamp_walks import _deck


def socket(x, y, z):
    """Pin socket opening downward from height z: bore plus a 45-degree conical top (prints without
    supports). Depth PIN_H + SOCKET_EXTRA, then the cone."""
    rs = pin_r() + CLEAR
    hs = PIN_H + SOCKET_EXTRA
    return U([cyl(x, y, z - 0.5, rs, hs + 0.5, config.seg(24)),
              cyl(x, y, z + hs - 0.01, rs, rs, config.seg(24), r2=0.05)])


def thatch_pyramid(a_e, z_e, pitch, hc, drip=0.45, a_top=0.9):
    """Square reed-thatch pyramid: half-width a_e at z_e, faces at `pitch` degrees, built as courses hc mm
    tall; each course's foot flares `drip` mm beyond the course below it (the first course does not), so
    the courses read as overlapping thatch layers. The bottom is flat. Returns (pyramid, apex_z)."""
    tp = math.tan(math.radians(pitch))
    a = lambda z: a_e - (z - z_e) / tp
    z_ap = z_e + (a_e - a_top) * tp
    parts = []
    z = z_e
    k = 0
    while z < z_ap - 1e-6:
        z1 = z_ap if z + 1.6 * hc > z_ap else z + hc   # no sliver course at the apex
        lo = a(z) + (drip if k else 0.0)
        hi = a(z1)
        lip = min(fdm_pick(0.8, 1.2), (z1 - z) * 0.5)
        parts.append(Manifold.batch_hull([box(-lo, lo, -lo, lo, z, z + lip), box(-hi, hi, -hi, hi, z1 - 0.01, z1)]))
        z = z1
        k += 1
    return U(parts), z_ap


def _hull(*parts):
    return Manifold.batch_hull(list(parts))


def _canoe(cx, cy, L, rng):
    """Dugout canoe moored along X, floating with its gunwale 1.2 mm above the water: an ellipsoid hull
    cut flat at the gunwale and hollowed (walls >= 0.7 mm resin, 1.1 mm FDM), two thwarts, a paddle laid
    along it and, on resin, adze facets along the outside."""
    rx, ry, rz = L / 2, fdm_pick(1.6, 1.8), 1.7
    zc = WATER + 0.3
    zg = WATER + 1.2
    w = fdm_pick(0.7, 1.1)
    sp = Manifold.sphere(1.0, config.seg(40))
    hull = sp.scale((rx, ry, rz)).translate((cx, cy, zc)) ^ box(cx - rx, cx + rx, cy - ry, cy + ry, WATER - 0.6, zg)
    hull = hull - sp.scale((rx - 1.2, ry - w, rz - w)).translate((cx, cy, zc + 0.2))
    if not config.FDM:
        hull = D(hull, [box(x - 0.12, x + 0.12, cy - ry - 1, cy + ry + 1, WATER + 0.2, zg - 0.3)
                        for x in np.arange(cx - rx + 1.5, cx + rx - 1.2, 1.6)
                        if abs(x - cx) > 0.3])
    parts = [hull]
    tw = fdm_pick(0.8, 1.1)
    for dx in (-0.3 * L, 0.3 * L):                                             # thwarts
        parts.append(box(cx + dx - tw / 2, cx + dx + tw / 2, cy - ry + 0.2, cy + ry - 0.2, zg - 0.9, zg - 0.1))
    bt = fdm_pick(0.6, 1.0)
    rp = config.r_haft(0.45)
    parts.append(rod((cx - 0.3 * L - 0.6, cy + 0.3, zg - 0.05), (cx + 0.12 * L, cy + 0.3, zg - 0.05), rp))
    parts.append(_hull(box(cx + 0.12 * L, cx + 0.14 * L, cy + 0.3 - 0.4, cy + 0.3 + 0.4, zg - 0.3, zg - 0.3 + bt),
                       Manifold.sphere(1.0, 16).scale((1.4, 0.75, bt / 2)).translate((cx + 0.3 * L, cy + 0.3, zg - 0.3 + bt / 2))))
    return U(parts)


def _fish_trap(cx, cy0, cy1, rng):
    """Wicker fish trap lying half sunk in the water along Y: a cone from a 1.4 mm mouth ring at cy0 to a
    tied tail at cy1, hoop rings standing proud, and a stake through its tail."""
    r0, r1 = 1.5, 0.75
    zc = WATER + 0.3
    L = abs(cy1 - cy0)
    sgn = 1 if cy1 > cy0 else -1
    cone = Manifold.cylinder(L, r0, r1, config.seg(28)).rotate((-90 * sgn, 0, 0)).translate((cx, cy0, zc))
    parts = [cone]
    for t in (0.0, 0.35, 0.7):
        r = r0 + (r1 - r0) * t + 0.25
        y = cy0 + sgn * t * L
        parts.append(Manifold.cylinder(0.7, r, r, config.seg(28)).rotate((-90 * sgn, 0, 0)).translate((cx, y - sgn * 0.35, zc)))
    mouth = Manifold.cylinder(0.8, r0 - fdm_pick(0.6, 1.0), r0 - fdm_pick(0.6, 1.0), config.seg(28)) \
        .rotate((-90 * sgn, 0, 0)).translate((cx, cy0 - sgn * 0.1, zc))
    trap = U(parts) - mouth
    stake = rod((cx, cy1 + sgn * 0.6, WATER - 0.4), (cx + 0.3, cy1 + sgn * 0.8, WATER + 3.6), config.r_haft(0.5))
    return U([trap, stake])


def _spear_bundle(px, py, zt, sx, sy):
    """Three spears leaning in a deck corner against the corner post at (px, py): hafts from the deck to
    the post, a cord binding where they cross it and leaf blades above."""
    rh = config.r_haft(0.45)
    parts = []
    top_z = zt + 15.5
    for k, (dx, dy) in enumerate(((0.0, 0.0), (0.9, -0.3), (-0.3, 0.9))):
        foot = (px + sx * (1.6 + dx * 0.4), py + sy * (1.6 + dy * 0.4), zt - 0.1)
        mid = (px + sx * (0.95 + 0.15 * k), py + sy * (0.95 + 0.15 * (2 - k)), zt + 10.5)
        d = np.array(mid) - np.array(foot)
        d /= np.linalg.norm(d)
        top = np.array(foot) + d * (top_z - foot[2] + k * 0.8) / d[2]
        parts.append(rod(foot, tuple(top), rh))
        blade = Manifold.sphere(1.0, 16).scale((fdm_pick(0.55, 0.6), fdm_pick(0.55, 0.6), 1.6))
        tilt = math.degrees(math.atan2(math.hypot(d[0], d[1]), d[2]))
        az = math.degrees(math.atan2(d[1], d[0]))
        parts.append(blade.rotate((0, tilt, 0)).rotate((0, 0, az)).translate(tuple(top + d * 1.3)))
    parts.append(lashing(px, py, zt + 10.0, fdm_pick(0.95, 1.0), turns=1))
    return U(parts)


def _lantern(px, py, zt, sx, sy):
    """Lantern hung from a bracket on the corner post at (px, py), outside the 25 mm circle: a bent iron
    arm, a hanger, a cage of four bars between a base and a cone cap with a ring."""
    rr = config.r_haft(0.4)
    lx, ly = px + sx * 1.6, py + sy * 1.6
    zt0 = zt + 16.0
    parts = [rod((px, py, zt0), (lx, ly, zt0 + 0.6), rr), rod((lx, ly, zt0 + 0.6), (lx, ly, zt0 - 1.0), rr)]
    zb, zc = zt0 - 4.4, zt0 - 1.8
    parts.append(cyl(lx, ly, zb, 0.95, 0.6, config.seg(20)))
    parts.append(cyl(lx, ly, zc, 1.05, 0.9, config.seg(20), r2=0.35))
    cb = fdm_pick(0.3, 0.5)
    for a in (45, 135, 225, 315):
        ar = math.radians(a)
        parts.append(cyl(lx + 0.7 * math.cos(ar), ly + 0.7 * math.sin(ar), zb + 0.5, cb, zc - zb - 0.4, 10))
    parts.append(cyl(lx, ly, zb + 0.55, 0.45, 1.4, config.seg(16)))                    # candle
    return U(parts)


def watchtower(seed=305):
    """Swamp Watchtower (1x1). Pieces: base, lookout, roof."""
    rng = np.random.default_rng(seed)
    z_p = 40.0                     # pile tops = deck underside
    pr = 1.6
    q = 8.5
    pile_xy = [(x, y) for y in (-q, q) for x in (-q, q)]
    A = 12.5                       # deck half-width

    # ---- base: water, piles, two tiers of braces on every side, ladder
    plate = water_plate(1, 1, rng, piles=[(x, y, pr) for x, y in pile_xy])
    piles = [round_pile(x, y, 0.6, z_p, pr, rng) for x, y in pile_xy]
    feet = [footing(x, y, WATER, pr, rng) for x, y in pile_xy]
    corners = [(-q, -q), (q, -q), (q, q), (-q, q)]
    braces = []
    for (za, zb) in ((4.5, 21.0), (21.0, z_p - 3.0)):
        for k in range(4):
            p, r_ = corners[k], corners[(k + 1) % 4]
            braces.append(cross_brace(p, r_, za, zb, pr, lash=(k % 2 == 0)))
    lad = ladder((0.0, -11.9, WATER - 0.5), (0.0, -11.5, z_p - 0.5), 5.5, rungs=12, r_rail=0.6, r_rung=0.45,
                 extend=0.0)
    deco = [reeds(-9.5, 1.0, 6, rng, spread=1.5, h=(6.0, 10.0)), reeds(9.5, -2.0, 5, rng, spread=1.5, h=(5.0, 9.0)),
            reeds(1.0, 1.0, 4, rng, spread=1.0, h=(5.0, 8.0)),
            lily_pad(6.0, -9.5, 1.7, rng), lily_pad(-6.5, -9.0, 1.5, rng), lily_pad(-3.0, -2.5, 1.6, rng)]
    deco += [_canoe(0.0, 10.9, 12.0, rng), _fish_trap(-11.0, -2.6, -7.0, rng)]
    hx = G / 2 - 0.05
    base = U([plate] + piles + feet + braces + [lad] + deco) ^ box(-hx, hx, -hx, hx, -1, 100)

    # ---- lookout: deck, corner posts, rail stubs with reed screens, a signal horn
    deck, zt = _deck([(-A, A, -A, A, "y", {"x0", "x1", "y0", "y1"})], rng, z=z_p, sockets=pile_xy)
    c = 10.0                       # corner post centres (roof sockets need 1 mm of wall outside them)
    cp = fdm_pick(0.95, 1.0)
    h_post = 22.0
    posts = [U([cyl(sx * c, sy * c, zt - 0.3, cp, h_post + 0.3, config.seg(20)), _pin(sx * c, sy * c, zt + h_post)])
             for sx in (-1, 1) for sy in (-1, 1)]
    # Rails run from each corner post out to two stub posts near the deck edges, splayed so that every
    # rail stays outside the 25 mm circle: a base drops straight onto the deck.
    e, s_end = 11.6, 7.4           # stub posts at (s_end, e) and (e, s_end) in each corner
    rr = config.r_haft(0.55)
    sr = config.r_haft(0.75)
    rail, screens = [], []
    for sx in (-1, 1):
        for sy in (-1, 1):
            pc = (sx * c, sy * c)
            for (x, y) in ((sx * s_end, sy * e), (sx * e, sy * s_end)):
                rail.append(cyl(x, y, zt - 0.3, sr, 9.8, config.seg(16)))
                rail.append(Manifold.sphere(sr * 1.15, config.seg(16)).translate((x, y, zt + 9.6)))
                for zr in (zt + 4.6, zt + 9.0):
                    rail.append(rod((pc[0], pc[1], zr), (x, y, zr), rr))
                if sy > 0:         # woven reed screen between the rails in the two back corners
                    L = math.hypot(x - pc[0], y - pc[1]) - 0.4
                    ang = math.degrees(math.atan2(y - pc[1], x - pc[0]))
                    pan = wattle_texture(L, 0.0, 8.8, rng, stake=1.8)
                    flip = 180.0 if (x - pc[0]) * sy * sx < 0 or (y - pc[1]) < 0 else 0.0
                    screens.append(pan.rotate((0, 0, ang + flip)).translate(((pc[0] + x) / 2, (pc[1] + y) / 2, zt)))
            for zr in (zt + 4.6, zt + 9.0):
                rail.append(lashing(pc[0], pc[1], zr - 0.5, cp, turns=1))
    # signal horn hung on the back-right post by a cord
    hz = zt + 12.5
    hx_, hy_ = c + 0.9, c + 0.9
    horn = U([rod((c + 0.5, c + 0.5, hz + 3.2), (hx_, hy_, hz + 1.2), config.r_haft(0.35)),
              cyl(hx_, hy_, hz - 3.6, 1.15, 4.8, config.seg(20), r2=fdm_pick(0.55, 0.6)),
              Manifold.sphere(fdm_pick(0.6, 0.65), config.seg(16)).translate((hx_, hy_, hz + 1.2))])
    gear = [_spear_bundle(-c, -c, zt, -1, -1), _lantern(c, -c, zt, 1, -1)]
    lookout = U([deck] + posts + rail + screens + [horn] + gear)

    # ---- roof: log eave frame and slab, square thatch pyramid, pennant pole
    z_r = zt + h_post
    fh = 2.8
    ar = 12.55
    # squared eave beams round a flat slab, with a seam line and a chamfered lower edge
    frame = box(-ar, ar, -ar, ar, z_r, z_r + fh)
    ch = fdm_pick(0.6, 0.3)
    frame = frame ^ Manifold.batch_hull([box(-ar + ch, ar - ch, -ar + ch, ar - ch, z_r, z_r + 0.01),
                                         box(-ar, ar, -ar, ar, z_r + ch, z_r + fh)])
    seams = [box(-ar - 1, ar + 1, -ar - 1, ar + 1, z_r + fh * 0.5 - 0.17, z_r + fh * 0.5 + 0.17) -
             box(-ar + 0.3, ar - 0.3, -ar + 0.3, ar - 0.3, z_r, z_r + fh)] if not config.FDM else []
    slab = D(frame, seams)
    pyr, z_ap = thatch_pyramid(ar - 0.05, z_r + fh, 50.0, 2.2, a_top=2.2)
    finial = U([cyl(0, 0, z_ap - 4.0, 2.6, 4.8, config.seg(24), r2=1.0),
                cyl(0, 0, z_ap, config.r_haft(0.5), 9.0, config.seg(16))])
    ft = fdm_pick(0.8, 1.1)
    flag = box(0.3, 5.5, -ft / 2, ft / 2, z_ap + 5.0, z_ap + 8.4) - \
        Manifold.batch_hull([box(4.0, 6.0, -1, 1, z_ap + 6.7, z_ap + 6.71), box(5.6, 6.0, -1, 1, z_ap + 5.6, z_ap + 7.8)])
    # bound reed rolls capping the four hips, in short lengths with a binding at each joint
    tp = math.tan(math.radians(50.0))
    hr = fdm_pick(0.9, 1.1)
    hips = []
    for k in range(4):
        sx, sy = ((1, 1), (-1, 1), (-1, -1), (1, -1))[k]
        pts = []
        for z in np.linspace(z_r + fh + 1.6, z_ap - 0.6, 7):
            a = (ar - 0.05) - (z - z_r - fh) / tp - 0.6
            pts.append((sx * a, sy * a, z + 0.25))
        hips += [rod(p, q, hr, config.seg(20)) for p, q in zip(pts[:-1], pts[1:])]
        hips += [Manifold.sphere(hr + 0.35, config.seg(20)).translate(p) for p in pts[:-1]]
    pyr = U([pyr] + hips)
    roof = U([slab, pyr, finial, flag])
    roof = D(roof, [socket(sx * c, sy * c, z_r) for sx in (-1, 1) for sy in (-1, 1)])
    return {"base": base, "lookout": lookout, "roof": roof}


TOWER = {
    "swamp_watchtower": ("Swamp Watchtower", (1, 1), watchtower),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/swamp_tower.py",
#  "items": [
#   {"id": "village:swamp_watchtower", "name": "Swamp Watchtower", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/swamp_watchtower.jpg", "function": "watchtower",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}}
#  ]}
# ///
