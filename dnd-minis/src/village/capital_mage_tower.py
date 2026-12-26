"""Royal Capital (#209): Academy Mage Tower (`capital_mage_tower`, #223).

The tall tower of the mage academy, 2x2 squares, four prints:

    tower        - flagstone plate; a round ashlar tower (r 14 mm, 70 mm) on a battered plinth with
                   a 10 x 30 mm arched door, arrow-slit windows, and two balconies (z 38 and 54):
                   45-degree corbelled rings with a coping rail on round balusters, each reached by
                   an arched door. Inside, a 45-degree corbelled ledge at 38 mm carries the
                   removable floor; a locating ring on the wall top takes the observatory.
    floor        - removable upper floor resting on the ledge (flagstones, a trap door).
    observatory  - the top room: a ring wall with four tall arched windows, a floor, a brass
                   telescope on a tripod and a star-chart table; a locating ring for the spire.
    spire        - removable slender slate spire with a 45-degree cavity, topped by an
                   octahedral crystal finial on a collar.

Frame: centred on the plate, z up; everything inside 50.8 x 50.8 mm.
"""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.capital_trim import round_ashlar_cuts, slate_cone
from village.mtn_gatehouse import flag_joints
from village.vkit import CLEAR, D, U, box, cyl, cyl_y, prism, rod

G = 25.4
ZG = 2.0
R = 14.0
RI = R - 2.4
ZT = 70.0               # tower top
LIP = 1.2               # width of the locating ring on the tower top
ZF = 38.0               # upper floor top (the lower balcony door opens onto it)
ZO = ZT + 16.0          # observatory top
BAL = (38.0, 54.0)      # balcony floor levels (above the 30 mm front door)


def arched(ang, z0, w, h, r_in, r_out):
    """Radial arched opening cutter through a round wall between r_in and r_out, facing angle
    ang. The jambs follow radial lines (width scales with radius), so they meet both wall faces
    square instead of in a knife edge."""
    rm = (r_in + r_out) / 2
    sl = []
    for r in (r_in - 1.0, r_out + 2.0):
        k = r / rm
        ww = w * k
        zs = z0 + h - w / 2
        sl.append(box(-ww / 2, ww / 2, r - 0.005, r + 0.005, z0, zs) + cyl_y(0, zs, ww / 2, r - 0.005, r + 0.005, 48))
    return Manifold.batch_hull(sl).rotate((0, 0, ang - 90))


def balcony(z, seg, skip=()):
    """Corbelled balcony ring at floor level z: a 45-degree corbel, the slab, balusters and a rail."""
    ro = R + 3.6
    corb = Manifold.cylinder(3.6, R - 0.01, ro, seg).translate((0, 0, z - 3.6 - 1.2))
    slab = cyl(0, 0, z - 1.2, ro, 1.2, seg)
    br = fdm_pick(0.45, 0.6)
    n = 28
    posts = [cyl((ro - 0.8) * math.cos(a), (ro - 0.8) * math.sin(a), z - 0.01, br, 4.6, 12) for a in np.linspace(0, 2 * math.pi, n, endpoint=False)]
    rail = cyl(0, 0, z + 4.5, ro, fdm_pick(0.8, 1.1), seg) - cyl(0, 0, z + 3, ro - 1.6, 5, seg)
    # #1011: stepped brackets under the corbel ring every 30 degrees (clear of the doors and slits),
    # and crystal orbs on four newels of the rail
    brk = []
    prof = [(R - 0.5, z - 9.0), (R - 0.5, z - 4.0), (R + 3.2, z - 1.25), (R + 3.2, z - 3.8), (R + 1.2, z - 9.0)]
    for ang in range(0, 360, 30):
        if any(abs(((ang - a + 180) % 360) - 180) < 22 for a in skip):
            continue
        brk.append(prism(prof, -0.75, 0.75).rotate((0, 0, ang - 90)))
    orbs = []
    for a in np.radians((45, 135, 225, 315)):
        x, y = (ro - 0.8) * math.cos(a), (ro - 0.8) * math.sin(a)
        orbs += [cyl(x, y, z + 5.2, 0.8, 0.5, 16), Manifold.sphere(1.0, 16).translate((x, y, z + 6.5))]
    room = cyl(0, 0, z - 10, RI, 20, seg)                     # the rings are solid discs: keep the inside of the tower open (#1649)
    return D(U([corb, slab, rail] + posts + brk + orbs), [room])


def tower(rng):
    seg = config.seg(128)
    plate = Manifold.batch_hull([box(-G, G, -G, G, 0, ZG - 0.6), box(-G + 0.6, G - 0.6, -G + 0.6, G - 0.6, ZG - 0.01, ZG)])
    plate = D(plate, flag_joints(-G + 0.8, G - 0.8, -G + 0.8, G - 0.8, ZG, rng, size=5.6, skip=[cyl(0, 0, -1, R + 2.0, 10, seg)]))
    body = cyl(0, 0, 0, R, ZT, seg)
    plinth = Manifold.cylinder(5.0, R + 1.4, R, seg).translate((0, 0, ZG - 0.6))
    band = cyl(0, 0, ZT - 2.0, R + 0.8, 2.0, seg) + Manifold.cylinder(0.8, R, R + 0.8, seg).translate((0, 0, ZT - 2.8))
    m = U([body, plinth, band])
    skip = U([cyl(0, 0, z - 5.0, R + 5, 11.0, seg) for z in BAL] + [cyl(0, 0, ZT - 3.0, R + 5, 4, seg)])
    m = D(m, [round_ashlar_cuts(0, 0, R, ZG + 6.0, ZT - 2.8, rng, skip=skip), cyl(0, 0, ZG, RI, ZT + 5, seg)])
    m = U([m, balcony(BAL[0], seg, skip=(-90, 0, 180)), balcony(BAL[1], seg, skip=(-30, 90))])
    cuts = [arched(-90, ZG, 10.0, 30.0, RI, R + 4)]                       # front door
    # balcony doors: the cutter runs 2 mm past r_out, so r_out = R - 1.6 stops it 0.4 mm outside the wall
    # (#1011: with R + 0.5 it clipped the slab and the baluster bases beside each door into slivers)
    cuts += [arched(90, BAL[0], 8.0, 14.0, RI, R - 1.6), arched(-90, BAL[1], 8.0, 12.0, RI, R - 1.6)]
    w = fdm_pick(1.4, 1.6)
    for ang, z in ((0, 14.0), (180, 14.0), (0, 26.0), (180, 26.0), (90, 60.0), (-30, 46.0)):
        cuts.append(box(RI - 1, R + 2, -w / 2, w / 2, z, z + 7.0).rotate((0, 0, ang)))
    # locating ring for the observatory, on the wall top: inside the bore it would close the way in for the floor (#1653)
    m = U([D(m, cuts), cyl(0, 0, ZT - 0.01, RI + LIP, 2.01, seg) - cyl(0, 0, ZT - 1, RI, 5, seg)])
    # floor ledge with a 45-degree underside and a square nose
    lw = 1.8
    zl = ZF - 2.4
    ledge = cyl(0, 0, zl - lw - 0.8, RI + 0.5, lw + 0.8, seg) - cyl(0, 0, zl - 5, RI - lw, 10, seg) \
        - Manifold.cylinder(lw, RI, RI - lw, seg).translate((0, 0, zl - lw - 0.8 - 0.001))
    m = U([plate, m, ledge])
    if not config.FDM:
        m = D(m, flag_joints(-RI, RI, -RI, RI, ZG, rng, size=4.6))
    return U([m, door_surround(), door_leaf(), rune_band(seg), rune_circle(), stair()])


def door_surround():
    """#1011: dressed surround on the front door: nine voussoirs with a proud keystone round the arch
    head and alternating long and short jamb blocks; rooted 2.6 mm deep so they meet the curved wall."""
    zs = ZG + 30.0 - 5.0
    g = fdm_pick(0.3, 0.55)
    # (the front door cut runs to R + 4, so the surround is added after it and keeps the opening clear)
    y0, y1 = -R - 0.6, -R + 3.2                           # rooted well past the curved wall at the jamb ends
    ring = (cyl_y(0, zs, 6.6, y0, y1, 64) - cyl_y(0, zs, 5.0, y0 - 1, y1 + 1, 64)) ^ box(-8, 8, y0 - 1, y1 + 1, zs, zs + 8)
    cuts = []
    for k in range(1, 9):
        a = math.pi * k / 9
        cuts.append(box(-g / 2, g / 2, y0 - 1, y0 + 0.4, 4.6, 7.0).rotate((0, math.degrees(a) - 90, 0)).translate((0, 0, zs)))
    ring = D(ring, cuts)
    key = prism([(-0.9, zs + 4.9), (0.9, zs + 4.9), (1.3, zs + 7.0), (-1.3, zs + 7.0)], -(y1), -(y0 - 0.4),
                A=[[1, 0, 0], [0, 0, -1], [0, 1, 0]])
    jambs = []
    for j, z in enumerate(np.arange(ZG, zs - 0.5, 3.0)):
        wd = 7.2 if j % 2 else 6.4
        for sx in (-1, 1):
            x0_, x1_ = sorted((sx * 5.0, sx * wd))
            jambs.append(box(x0_, x1_, y0, y1, z + g / 2, min(z + 3.0 - g / 2, zs)))
    return U([ring, key] + jambs)


def door_leaf():
    """#1011: a studded plank door leaf standing open inward, hinged at the left jamb (clear of the stair)."""
    lt = fdm_pick(1.1, 1.3)
    leaf = box(0, 9.6, 0, lt, ZG + 0.1, ZG + 24.0)
    g = fdm_pick(0.3, 0.55)
    if not config.FDM:
        leaf = D(leaf, [box(x - g / 2, x + g / 2, -0.1, 0.25, ZG + 0.3, ZG + 23.8) for x in np.arange(1.9, 9.0, 1.9)])
        leaf = U([leaf] + [Manifold.sphere(0.3, 8).translate((x, -0.05, z)) for x in (1.0, 4.8, 8.6) for z in (ZG + 4.0, ZG + 12.0, ZG + 20.0)])
    strap = [box(0, 9.0, -0.3, 0.05, z, z + fdm_pick(0.7, 1.0)) for z in (ZG + 5.0, ZG + 19.0)]
    lf = U([leaf] + strap).rotate((0, 0, 90))                            # opened square into the room
    return lf.translate((-4.7 + lt, -RI - 0.6, 0))


def rune_band(seg):
    """#1011: a carved rune band round the tower above the plinth: a proud ring carrying glyph
    marks (strokes, ticks and lozenges in a repeating set; FDM: notches cut into the band)."""
    z0, z1 = ZG + 6.4, ZG + 8.8
    band = cyl(0, 0, z0, R + 0.6, z1 - z0, seg) - cyl(0, 0, z0 - 1, R - 0.5, 5, seg)
    marks = []
    for k in range(40):
        a = 360.0 * k / 40
        if abs(((a + 90 + 180) % 360) - 180) < 24:               # clear of the door surround
            continue
        kind = k % 4
        if kind == 0:
            mk = box(R + 0.5, R + 1.0, -0.3, 0.3, z0 + 0.4, z1 - 0.4)
        elif kind == 1:
            mk = box(R + 0.5, R + 1.0, -0.8, 0.8, (z0 + z1) / 2 - 0.3, (z0 + z1) / 2 + 0.3)
        elif kind == 2:
            mk = Manifold.batch_hull([box(R + 0.5, R + 1.0, -0.01, 0.01, z0 + 0.4, z1 - 0.4),
                                     box(R + 0.5, R + 1.0, -0.7, 0.7, (z0 + z1) / 2 - 0.01, (z0 + z1) / 2 + 0.01)])   # lozenge
        else:
            mk = box(R + 0.5, R + 1.0, -0.3, 0.3, z0 + 0.4, (z0 + z1) / 2 + 0.2)
        marks.append(mk.rotate((0, 0, a)))
    if config.FDM:                                       # FDM: notches cut into the band instead
        notches = [box(R + 0.2, R + 1.0, -0.5, 0.5, z0 + 0.5, z1 - 0.5).rotate((0, 0, 18.0 * k)) for k in range(20)
                   if abs(((18.0 * k + 90 + 180) % 360) - 180) >= 24]
        return D(band, notches)
    return U([band] + marks)


def rune_circle():
    """#1011: a summoning circle inlaid in the flagstones before the door: two rings, a hexagram and
    six dots (raised 0.25 mm; FDM 0.4 mm with wider lines)."""
    cx, cy = 0.0, -20.0
    lw, lh = fdm_pick((0.6, 0.4), (1.0, 0.5))
    parts = []
    for r in (4.6, 3.4):
        parts.append(cyl(cx, cy, ZG - 0.1, r + lw / 2, lh + 0.1, 64) - cyl(cx, cy, ZG - 0.5, r - lw / 2, 1, 64))
    pts = [(cx + 3.4 * math.cos(math.radians(90 + 60 * k)), cy + 3.4 * math.sin(math.radians(90 + 60 * k))) for k in range(6)]
    for i0 in (0, 1):
        tri = pts[i0::2]
        for (xa, ya), (xb, yb) in zip(tri, tri[1:] + tri[:1]):
            L = math.hypot(xb - xa, yb - ya)
            ang = math.degrees(math.atan2(yb - ya, xb - xa))
            parts.append(box(0, L, -lw / 2, lw / 2, ZG - 0.1, ZG + lh).rotate((0, 0, ang)).translate((xa, ya, 0)))
    for k in range(6):
        a = math.radians(60 * k)
        parts.append(cyl(cx + 4.0 * math.cos(a), cy + 4.0 * math.sin(a), ZG - 0.1, fdm_pick(0.35, 0.5), lh + 0.1, 12))
    return U(parts)


def stair():
    """#1011: a winding stone stair round the inside wall, from just right of the door (-60 degrees)
    counter-clockwise through 270 degrees to the floor's hatch at 210 degrees, 16 solid steps (each
    a sector standing on the floor, so nothing overhangs); it passes the door only above its head."""
    n = 16
    a0, sweep = -60.0, 270.0
    top = ZF - 2.6
    rise = (top - ZG) / n
    da = sweep / n
    ri = 5.4
    parts = []
    for k in range(n):
        aa = math.radians(a0 + k * da)
        ab = math.radians(a0 + (k + 1) * da + 0.5)
        poly = [(ri * math.cos(aa), ri * math.sin(aa))]
        for t in np.linspace(aa, ab, 6):
            poly.append(((RI + 0.2) * math.cos(t), (RI + 0.2) * math.sin(t)))
        poly.append((ri * math.cos(ab), ri * math.sin(ab)))
        parts.append(Manifold.extrude(CrossSection([poly]), ZG + (k + 1) * rise - (ZG - 0.01)).translate((0, 0, ZG - 0.01)))
    return U(parts)


def floor_piece(rng):
    seg = config.seg(512)
    f = cyl(0, 0, ZF - 2.4, RI - CLEAR, 2.0, seg) + Manifold.cylinder(0.4, RI - CLEAR, RI - CLEAR - 0.4, seg).translate((0, 0, ZF - 0.401))
    hx, hy = 6.4 * math.cos(math.radians(200)), 6.4 * math.sin(math.radians(200))   # #1011: over the stair head
    if not config.FDM:
        f = D(f, flag_joints(-RI, RI, -RI, RI, ZF, rng, size=4.6, skip=[box(hx - 3.4, hx + 3.4, hy - 3.4, hy + 3.4, 0, 200)]))
    hatch = box(hx - 3.0, hx + 3.0, hy - 3.0, hy + 3.0, ZF - 0.01, ZF + 0.45)
    # #1011: an alchemy bench with flasks and a bookcase against the wall on the far side
    tz = ZF
    bench = U([box(1.0, 7.0, 2.0, 5.0, tz + 5.8 - fdm_pick(0.8, 1.2), tz + 5.8)] + [box(x - 0.5, x + 0.5, 2.3, 4.7, tz - 0.01, tz + 5.01) for x in (1.6, 6.4)])
    flasks = [U([cyl(x, 3.5, tz + 5.79, 0.8, 1.0, 16), Manifold.sphere(0.9, 16).translate((x, 3.5, tz + 7.2)), cyl(x, 3.5, tz + 7.9, fdm_pick(0.45, 0.6), 1.0, 12)])
              for x in (2.4, 4.4)]
    book = box(-3.5, 3.5, RI - 3.0 - CLEAR, RI - 1.6 - CLEAR, tz - 0.01, tz + 12.0).rotate((0, 0, 120))
    shelves = [box(-3.5, 3.5, RI - 4.4 - CLEAR, RI - 3.0 - CLEAR, tz + z, tz + z + fdm_pick(0.9, 1.2)).rotate((0, 0, 120)) for z in (0.0, 4.0, 8.0, 10.8)]
    sides = [box(sx * 3.5 - 0.6, sx * 3.5 + 0.6, RI - 4.4 - CLEAR, RI - 1.6 - CLEAR, tz - 0.01, tz + 12.0).rotate((0, 0, 120)) for sx in (-1, 1)]
    return U([f, hatch, cyl(hx + 1.8, hy, ZF + 0.44, 0.7, 0.45, 16), bench, book] + flasks + shelves + sides)


def observatory(rng):
    seg = config.seg(128)
    zf = ZT + 3.4                                           # observatory floor top
    ring = cyl(0, 0, ZT, R + 0.4, ZO - ZT, seg) - cyl(0, 0, zf, RI, 30, seg)
    groove = cyl(0, 0, ZT - 1, RI + LIP + CLEAR, 1 + 2.3, seg) - cyl(0, 0, ZT - 2, RI - CLEAR, 6, seg)   # over the tower's ring
    m = ring - groove
    band = cyl(0, 0, ZO - 1.6, R + 1.0, 1.6, seg) + Manifold.cylinder(1.0, R + 0.4, R + 1.0, seg).translate((0, 0, ZO - 2.6))
    lip = cyl(0, 0, ZO - 0.01, RI, 2.0, seg) - cyl(0, 0, ZO - 1, RI - fdm_pick(1.6, 2.0), 5, seg)
    m = U([m, band, lip])
    m = D(m, [arched(a, zf + 0.6, 6.0, 10.5, RI, R + 2) for a in (45, 135, 225, 315)])
    # #1011: a mullion and a projecting sill in each window
    mw = fdm_pick(0.8, 1.3)
    for a in (45, 135, 225, 315):
        m = U([m, box(RI - 0.2, R + 0.6, -mw / 2, mw / 2, zf + 0.5, zf + 10.0).rotate((0, 0, a)),
               box(R + 0.2, R + 1.2, -3.6, 3.6, zf + 0.7 - fdm_pick(0.7, 1.2), zf + 0.7).rotate((0, 0, a)) + box(RI, R + 0.4, -3.6, 3.6, zf, zf + 0.61).rotate((0, 0, a))])
    # telescope on a tripod, aimed out through a window; star-chart table
    tz = zf
    th = (2.5, -2.5, tz + 7.0)
    legs = [rod((2.5 + 2.2 * math.cos(a), -2.5 + 2.2 * math.sin(a), tz), th, fdm_pick(0.35, 0.5), 12) for a in np.radians((0, 120, 240))]
    tube = rod((0.5, -0.5, tz + 5.8), (6.2, -6.2, tz + 9.6), fdm_pick(0.7, 0.8), 24)
    eye = rod((0.5, -0.5, tz + 5.8), (-0.4, 0.4, tz + 5.2), fdm_pick(0.45, 0.55), 16)
    table = U([box(-7.0, -2.0, 2.0, 6.0, tz + 5.0, tz + 5.8),
               Manifold.batch_hull([box(-6.4, -2.6, 2.6, 5.4, tz + 4.99, tz + 5.0), box(-5.4, -3.6, 3.4, 4.6, tz - 0.01, tz)])])
    return U([m, tube, eye, table, Manifold.sphere(0.8, 16).translate(th)] + legs)


def spire(rng):
    seg = config.seg(128)
    h = 34.0
    cone = slate_cone(0, 0, ZO, R + 1.6, h, rng, row=3.2, finial=False)
    cav = cyl(0, 0, ZO - 1, RI + CLEAR, 1 + 2.2, seg) + Manifold.cylinder(RI + CLEAR, RI + CLEAR, 0.0, seg).translate((0, 0, ZO + 2.2 - 0.01))
    m = cone - cav
    top = ZO + fdm_pick(0.9, 1.2) + h
    collar = cyl(0, 0, top - 2.5, 1.0, 2.0, 24) + Manifold.cylinder(0.5, 1.0, 1.5, 24).translate((0, 0, top - 0.6)) + \
        cyl(0, 0, top - 0.11, 1.5, 0.6, 24)               # square rim, not a knife edge (#1410)
    cr = 2.0
    crystal = Manifold.batch_hull([cyl(0, 0, top + 0.2, 0.7, 0.01, 6), cyl(0, 0, top + 0.2 + 2.6, cr, 0.01, 6),
                                   cyl(0, 0, top + 0.2 + 7.0, 0.6, 0.01, 6)])
    return U([m, collar, crystal])


def mage_tower(seed=223):
    rng = np.random.default_rng(seed)
    return {"tower": tower(rng), "floor": floor_piece(np.random.default_rng(seed + 1)),
            "observatory": observatory(np.random.default_rng(seed + 2)), "spire": spire(np.random.default_rng(seed + 3))}


mage_tower.open_view = (("spire",), ("spire", "observatory", "floor"))
mage_tower.open_el = 60.0

CAPITAL_MAGE_TOWER = {
    "capital_mage_tower": ("Academy Mage Tower", (2, 2), mage_tower),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_mage_tower.py",
#  "items": [
#   {"id": "village:capital_mage_tower", "name": "Academy Mage Tower", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/capital_mage_tower.jpg", "function": "mage_tower",
#    "tags": {
#     "environment": ["laboratory", "urban"],
#     "set": ["capital"]}}
#  ]}
# ///
