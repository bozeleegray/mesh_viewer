"""Japan-Inspired Village (#230): Three-Storey Pagoda (#236, `jp_pagoda`, 2x2).

A tiered timber-and-plaster pagoda on a dressed-stone platform in a raked-gravel square. Each storey
is a square plaster-and-timber shell, smaller than the one below, under a wide round-tile hip roof
with lifted corners (curved roof kit, vkit_hip.hip_roof, #136). The pieces stack: each tier piece is
one roof plus the storey that stands on it, with a railed balcony round the storey's foot, and drops
onto the storey below on the roof's locating lip. A central pillar runs up through every storey; the
pillar top carries a peg that seats in a sleeve hanging under the roof above, so the tiers line up on
the pillar axis. The top roof carries a spire: a square plinth, an inverted bowl, seven rings on a
mast, a flame ornament and a jewel. Ground storey: plank double doors standing open on the front,
lattice windows on the other faces, floorboards and an offering dais round the pillar. Upper storeys:
lattice openings on all four faces and floorboards. Two stone lanterns flank the platform steps.
Four pieces: ground (plate, platform and ground storey), tier1, tier2 and top.
Original design; not a copy of a specific building."""
import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.jp_teahouse import _lantern
from village.vkit import CLEAR, FLOOR, T, D, U, box, cyl, floorboards, on_face, opening_dress, rod, shell
from village.vkit_hip import hip_roof
from village.vkit_masonry import ashlar_texture, lattice_screen, plaster_timber_texture

CY = 2.0                               # pagoda axis y (steps to the front)
ZP = 4.0                               # top of the stone platform
SIZES = (28.0, 22.0, 16.0)             # storey shells (square)
HEIGHTS = (34.0, 18.0, 15.0)           # storey shell heights (floor slab included); 16 and 13 before #561
OE = 6.0                               # wide eaves on every tier
LIP = 3.0                              # hip_roof locating lip depth
RAIL = 2.8                             # balcony rail height (3.6 before #561)


def _peg_r():
    return fdm_pick(0.9, 1.1)


def _pillar(z0, z_top_wall):
    """Central pillar from the floor to just under the sleeve of the roof above, with the locating peg."""
    zt = z_top_wall - LIP - 0.3
    col = cyl(0, 0, z0 - 0.1, 1.8, zt - z0 + 0.1, config.seg(32))
    cap = cyl(0, 0, zt - fdm_min(0.8, 1.2), 2.2, fdm_min(0.8, 1.2), config.seg(32))
    peg = cyl(0, 0, zt - 0.05, _peg_r(), 2.45, config.seg(24))
    return U([col, cap, peg])


def _sleeve(z_wall, top):
    """Tube hanging under a roof on the pillar axis; its bore takes the peg of the pillar below."""
    z0 = z_wall - LIP
    tube = cyl(0, 0, z0, _peg_r() + CLEAR + fdm_pick(0.9, 1.3), top - z0, config.seg(32))
    bore = cyl(0, 0, z0 - 0.1, _peg_r() + CLEAR, 2.9, config.seg(24))
    return tube - bore


def _storey(s, h, rng, front_door=False):
    """Square plaster-and-timber storey shell (origin at its floor-slab bottom), openings on all faces."""
    body = shell(s, s, h, floor=FLOOR)
    adds = []
    for i, face in enumerate(("front", "right", "back", "left")):
        if front_door and face == "front":                       # #561: 19 mm (was 30) so it clears the pent skirt
            o = {"kind": "door", "u": 0.0, "z0": FLOOR, "w": 11.0, "h": 19.0, "leaf": "both"}
        elif front_door:
            o = {"kind": "window", "u": 0.0, "z0": 11.0, "w": 9.0, "h": 8.0}
        else:
            ww = min(9.0, s - 9.0)
            o = {"kind": "window", "u": 0.0, "z0": FLOOR + 3.0, "w": ww, "h": h - FLOOR - 6.5}
        cut = box(o["u"] - o["w"] / 2, o["u"] + o["w"] / 2, -0.1, T + 0.1, o["z0"], o["z0"] + o["h"])
        body = body - on_face(cut, face, s, s)
        tex = plaster_timber_texture(s, 0.0, h, cuts=[cut], post_pitch=s / 2.0 + 0.1, tie=0.35 if h < 20 else 0.62)
        adds.append(on_face(tex, face, s, s))
        if o["kind"] == "door":
            adds.append(on_face(opening_dress(o, "timber"), face, s, s))
        else:
            frame = box(-o["w"] / 2 - 1.0, o["w"] / 2 + 1.0, -fdm_min(0.8, 1.2), 0.05, o["z0"] - 1.0, o["z0"] + o["h"] + 1.0) - \
                box(-o["w"] / 2, o["w"] / 2, -2, 1, o["z0"], o["z0"] + o["h"])
            adds += [on_face(lattice_screen(0.0, o["z0"], o["w"], o["h"]), face, s, s), on_face(frame, face, s, s)]
        adds.append(on_face(_brackets(s, h), face, s, s))         # #561: bracket clusters and rafter ends under the eave
    if front_door:
        adds.append(_pent_skirt(s, 27.0))                         # 7 mm under the main eave, so it shows
    body = U([body] + adds)
    return D(body, [floorboards(s, s, FLOOR, pitch=2.8)])


def _brackets(L, hw):
    """#561: face-local bracket clusters on a wall head under the 45-degree roof soffit (after the
    temple hall's): three stacked blocks stepping out 1, 2 and 3 mm, each 0.3 mm clear of the soffit, a
    bearing block below, a projecting arm across the middle tier with a bearing block on each end, and
    rafter ends running down parallel to the soffit between the clusters (resin; FDM keeps the blocks
    and arms, whose rafters and end blocks measured thin)."""
    parts = []
    n = max(2, int(round(L / 7.0)))
    us = [-L / 2 + 2.0 + (L - 4.0) * k / n for k in range(n + 1)]
    ah = fdm_pick(0.8, 1.2)
    for u in us:
        for dd, ww in ((1.0, fdm_pick(1.4, 2.2)), (2.0, fdm_pick(2.2, 2.8)), (3.0, fdm_pick(3.0, 3.4))):
            z1 = hw - dd - 0.3
            parts.append(box(u - ww / 2, u + ww / 2, -dd, 0.05, z1 - fdm_pick(1.3, 2.4), z1))
        parts.append(box(u - 0.9, u + 0.9, -1.4, 0.05, hw - 6.6, hw - 4.6))
        aw = min(3.4, (L - 4.0) / n / 2 - 0.4)
        parts.append(box(u - aw, u + aw, -1.8, 0.05, hw - 2.3 - ah, hw - 2.3))
        if not config.FDM:
            for su in (-1, 1):
                parts.append(box(u + su * (aw - 0.4) - 0.7, u + su * (aw - 0.4) + 0.7, -1.0, 0.05, hw - 2.31, hw - 1.4))
    if not config.FDM:
        for u in np.arange(-L / 2 + 1.2, L / 2 - 1.0, 1.8):
            if min(abs(u - c) for c in us) < 4.4:
                continue
            parts.append(rod((u, 0.05, hw - 1.0), (u, -2.2, hw - 3.25), 0.5, 8))
    return U(parts)


def _pent_skirt(s, zt, out=3.0, drop=1.6):
    """#561: pent skirt roof round the ground storey (origin at the floor-slab bottom): a pyramidal ring
    sloping from the wall at zt down `drop` over `out`, with a 45-degree underside back to the wall,
    tile rolls down each slope and hip rolls at the corners."""
    a = s / 2
    th = fdm_min(0.9, 1.2)
    b = a + out
    ring = Manifold.batch_hull([box(-a, a, -a, a, zt - 0.01, zt), box(-b, b, -b, b, zt - drop - 0.01, zt - drop),
                                box(-b, b, -b, b, zt - drop - th, zt - drop - th + 0.01),
                                box(-a, a, -a, a, zt - drop - th - out, zt - drop - th - out + 0.01)])
    ring = ring - box(-a + 0.4, a - 0.4, -a + 0.4, a - 0.4, 0, zt + 1)
    rr = fdm_pick(0.35, 0.5)
    front = [rod((u, -a + 0.2, zt - 0.05), (u, -b + 0.3, zt - drop - 0.05), rr, 6) for u in np.arange(-b + 1.6, b - 1.0, 1.6)]
    # keep the front slope's rolls inside its own trapezoid (clipped at the hips), then turn to each side
    wedge = Manifold.batch_hull([box(-a, a, -a - 0.01, -a + 0.4, zt - drop - 1, zt + 1), box(-b, b, -b - 0.01, -b, zt - drop - 1, zt + 1)])
    slope = U(front) ^ wedge
    clipped = [slope.rotate((0, 0, 90 * f)) for f in range(4)]
    hips = [rod((sx * a, sy * a, zt), (sx * b, sy * b, zt - drop), fdm_pick(0.5, 0.6), 8) for sx in (-1, 1) for sy in (-1, 1)]
    return U([ring] + clipped + hips)


def _balcony(a, z_deck, out=2.6):
    """Railed balcony round a storey of half-size a, deck top at z_deck, 45-degree underside."""
    th = fdm_min(1.0, 1.2)
    b = a + out
    deck = Manifold.batch_hull([box(-b, b, -b, b, z_deck - th, z_deck), box(-a, a, -a, a, z_deck - th - out, z_deck - th)])
    g = fdm_pick(0.34, 0.6)
    grooves = []
    for k in np.arange(a + 0.9, b - 0.3, 0.9 if not config.FDM else 1.2):
        ring = box(-k - g / 2, k + g / 2, -k - g / 2, k + g / 2, z_deck - 0.3, z_deck + 1) - \
            box(-k + g / 2, k - g / 2, -k + g / 2, k - g / 2, z_deck - 1, z_deck + 2)
        grooves.append(ring)
    deck = D(deck, grooves) if not config.FDM else deck
    pw = fdm_min(0.8, 1.0)
    rr = b - 0.6
    posts = []
    n = max(2, int(round(2 * rr / 4.0)))
    for k in range(n + 1):
        u = -rr + 2 * rr * k / n
        for x, y in ((u, -rr), (u, rr), (-rr, u), (rr, u)):
            posts.append(box(x - pw / 2, x + pw / 2, y - pw / 2, y + pw / 2, z_deck - 0.1, z_deck + RAIL))
    rails = []
    for z, rh in ((z_deck + RAIL, fdm_min(0.8, 1.1)), (z_deck + RAIL / 2, fdm_min(0.6, 1.0))):
        rails.append(box(-rr - pw / 2, rr + pw / 2, -rr - pw / 2, rr + pw / 2, z - rh, z) -
                     box(-rr + pw / 2, rr - pw / 2, -rr + pw / 2, rr - pw / 2, z - 2, z + 1))
    caps = [Manifold.sphere(0.75 if not config.FDM else 0.9, config.seg(16)).translate((x, y, z_deck + RAIL + 0.3))
            for x in (-rr, rr) for y in (-rr, rr)]
    return U([deck] + posts + rails + caps)


def _roof(s, z_wall, seed):
    roof, info = hip_roof(s, s, z_wall, np.random.default_rng(seed), kind="tile", gable=None, oe=OE,
                          s0=0.7, s1=1.4, p=1.2, lift=2.2, ridge_rise=0.0, lip_depth=LIP)
    return roof, info


def _cavity(s, z_wall):
    """45-degree pyramid standing on the inner edge of the locating lip (kept hollow under a tier)."""
    h = s / 2 - T - CLEAR - 1.6
    z0 = z_wall - LIP - 0.01
    return Manifold.batch_hull([box(-h, h, -h, h, z0, z0 + 0.01), box(-0.01, 0.01, -0.01, 0.01, z0 + h, z0 + h + 0.01)]), z0 + h


def _tier(k, z_wall, rng, seed):
    """Roof over storey k plus storey k+1 standing on it. Returns (piece, top of the new storey)."""
    sl, su, hu = SIZES[k], SIZES[k + 1], HEIGHTS[k + 1]
    roof, info = _roof(sl, z_wall, seed)
    a = su / 2
    cav, apex = _cavity(sl, z_wall)
    H, B = info["H"], info["B"]
    z_roof_at_wall = float(H(B - a))
    z_f = max(apex + 2.4, z_roof_at_wall + 2.2)
    fill = box(-a, a, -a, a, z_wall - LIP, z_f - FLOOR + 0.1) - cav
    st = _storey(su, hu, rng).translate((0, 0, z_f - FLOOR))
    bal = _balcony(a, z_f)
    z_top = z_f - FLOOR + hu
    i = a - T
    base = U([roof, fill, _sleeve(z_wall, apex + 1.0)]) - box(-i, i, -i, i, z_f - 0.3, z_top + 60)  # roof clear of the room
    piece = U([base, st, bal, _pillar(z_f, z_top), _upper_room(k, a - T, z_f)])
    return piece, z_top


def _upper_room(k, i, zf):
    """#561: one feature per upper storey. Tier 1: a sutra chest (lid, iron corner plates, lock) on
    the back wall and a low lectern with an open scroll. Tier 2: a small altar shelf with a seated
    figure (stacked rounded forms), a halo disc and two candle stands."""
    parts = []
    if k == 0:
        x0, x1, y0, y1 = 1.0, i - 0.01, i - 3.6, i - 0.01
        parts.append(box(x0, x1, y0, y1, zf - 0.1, zf + 3.2))
        parts.append(box(x0 - 0.3, x1, y0 - 0.3, y1, zf + 3.1, zf + 3.9))                       # lid
        fo = fdm_pick(0.25, 0.4)
        parts += [box(x - 0.6, x + 0.6, y0 - fo, y0 + 0.5, zf + 0.2, zf + 3.0) for x in (x0 + 0.5, x1 - 0.8)]
        parts.append(box((x0 + x1) / 2 - 0.6, (x0 + x1) / 2 + 0.6, y0 - fo - 0.3, y0 + 0.5, zf + 1.8, zf + 3.0))
        lx, ly = -4.5, 2.0
        dt = fdm_pick(0.7, 1.2)
        parts += [box(lx - 0.5, lx + 0.5, ly - 0.5, ly + 0.5, zf - 0.1, zf + 3.0),
                  Manifold.batch_hull([box(lx - 1.8, lx + 1.8, ly - 1.0, ly - 0.9, zf + 3.3 - dt, zf + 3.3),   # slanted desk
                                       box(lx - 1.8, lx + 1.8, ly + 0.9, ly + 1.0, zf + 2.6 - dt, zf + 2.6)])]
        parts.append(box(lx - 2.6, lx + 2.6, ly - 1.6, ly + 1.6, zf - 0.1, zf + 0.5))            # base board
    else:
        sh = box(-3.6, 3.6, i - 2.6, i - 0.01, zf + 3.2 - fdm_pick(0.8, 1.2), zf + 3.2)
        bh = fdm_pick(0.4, 0.6)
        brk = [box(x - bh, x + bh, i - 2.6, i - 0.01, zf - 0.1, zf + 2.5) for x in (-3.0, 3.0)]
        fig = [Manifold.sphere(1.0, 16).scale((1.3, 1.0, 0.7)).translate((0, i - 1.4, zf + 3.7)),
               Manifold.sphere(1.0, 16).scale((0.8, 0.7, 1.0)).translate((0, i - 1.4, zf + 4.9)),
               Manifold.sphere(0.55, 16).translate((0, i - 1.4, zf + 6.3))]
        # halo on a back board standing on the shelf (the back wall has a window behind it)
        halo = U([Manifold.cylinder(fdm_pick(0.5, 1.0), 1.6, 1.6, config.seg(32)).rotate((-90, 0, 0)).translate((0, i - 0.9, zf + 6.0)),
                  box(-0.6, 0.6, i - 0.9, i - 0.9 + fdm_pick(0.5, 1.0), zf + 3.1, zf + 6.0)])
        stands = [cyl(x, i - 1.3, zf + 3.15, fdm_pick(0.35, 0.5), 1.6, 12) + cyl(x, i - 1.3, zf + 4.7, 0.6, fdm_min(0.4, 1.0), 16)
                  for x in (-2.6, 2.6)]
        parts += [sh, halo] + brk + fig + stands
    return U(parts)


def _spire(z0):
    """Spire on the top roof: plinth, inverted bowl, mast with seven rings, flame ornament and jewel."""
    sg = config.seg(40)
    plinth = box(-2.4, 2.4, -2.4, 2.4, z0 - 2.0, z0 + 1.6)
    plinth = plinth + Manifold.batch_hull([box(-2.4, 2.4, -2.4, 2.4, z0 + 1.6, z0 + 1.61), box(-2.9, 2.9, -2.9, 2.9, z0 + 2.1, z0 + 2.6)])
    bowl = Manifold.sphere(2.6, sg).scale((1, 1, 0.85)).translate((0, 0, z0 + 2.6)) ^ box(-3, 3, -3, 3, z0 + 2.6, z0 + 6)
    rm = fdm_pick(0.8, 1.0)
    z = z0 + 4.8
    mast = cyl(0, 0, z0 + 4.0, rm, 21.0, config.seg(24))
    base_ring = cyl(0, 0, z, rm, 1.0, sg, r2=2.2) + cyl(0, 0, z + 1.0, 2.2, 0.8, sg)
    rings = [base_ring]
    zr = z + 3.0
    for i in range(7):
        r = 2.1 - 0.08 * i
        th = fdm_min(0.6, 1.0)
        rings.append(cyl(0, 0, zr, rm, r - rm, sg, r2=r) + cyl(0, 0, zr + r - rm, r, th, sg))
        zr += 2.2
    zf = zr + 0.6
    flame = Manifold.sphere(1.0, sg).scale((1.9, 0.9, 2.0)).translate((0, 0, zf + 1.6)) + \
        cyl(0, 0, zf + 2.6, 1.7, 2.6, sg, r2=0.4).scale((1.0, 0.5, 1.0))
    flame = flame if config.FDM else flame - Manifold.sphere(1.0, sg).scale((0.9, 2.0, 1.2)).translate((0, 0, zf + 1.7))
    jewel = cyl(0, 0, zf + 4.8, rm, 0.8, sg) + Manifold.sphere(1.1, sg).translate((0, 0, zf + 6.3)) + \
        cyl(0, 0, zf + 7.0, 0.9, 1.2, sg, r2=0.2)
    return U([plinth, bowl, mast] + rings + [flame, jewel])


def _ground(rng):
    s, h = SIZES[0], HEIGHTS[0]
    za = fdm_pick(1.0, 1.6)
    plate = box(-25.3, 25.3, -25.3, 25.3, 0, za)
    rp, rw, rd = fdm_pick(1.6, 2.4), fdm_pick(0.6, 1.0), fdm_pick(0.4, 0.5)
    rakes = [box(-25.4, 25.4, y - rw / 2, y + rw / 2, za - rd, za + 1) for y in np.arange(-23.6, 23.8, rp)]
    P = 17.0                                                    # platform half-size
    keep = box(-P - 0.5, P + 0.5, CY - P - 6.0, CY + P + 0.5, -1, 5)
    plate = D(plate, [U(rakes) - keep])
    platform = box(-P, P, CY - P, CY + P, 0, ZP)
    texs = []
    for i, face in enumerate(("front", "right", "back", "left")):
        tex = ashlar_texture(2 * P, 0.0, ZP, rng, parity=i % 2, quoins=False, drafted=False, course=(1.9, 2.1))
        texs.append(on_face(tex, face, 2 * P, 2 * P).translate((0, CY, 0)))
    coping = box(-P - 0.4, P + 0.4, CY - P - 0.4, CY + P + 0.4, ZP - fdm_min(0.8, 1.4), ZP)
    yf = CY - P
    steps = [box(-6, 6, yf - 4.4, yf + 0.1, 0, 1.4), box(-6, 6, yf - 2.9, yf + 0.1, 0, 2.7), box(-6, 6, yf - 1.4, yf + 0.1, 0, ZP)]
    cheeks = [box(sx * 6 - 1.0, sx * 6 + 1.0, yf - 4.8, yf + 0.1, 0, ZP + 0.6) for sx in (-1, 1)]

    st = _storey(s, h, rng, front_door=True).translate((0, 0, ZP))
    zf = ZP + FLOOR
    ix = s / 2 - T
    # offering dais round the pillar: a low stepped block, two candle stands, two vases, a cushion
    dais = box(-5.0, 5.0, -5.0, 5.0, zf - 0.1, zf + 1.6) + box(-3.6, 3.6, -3.6, 3.6, zf + 1.5, zf + 3.2)
    stands = []
    for sx in (-1, 1):
        x, y = sx * 2.6, -2.6
        stands.append(cyl(x, y, zf + 3.1, 0.9, fdm_min(0.5, 1.0), config.seg(24)) + cyl(x, y, zf + 3.5, fdm_pick(0.35, 0.5), 2.2, 12) +
                      cyl(x, y, zf + 5.6, 0.7, fdm_min(0.5, 1.0), config.seg(24)) + cyl(x, y, zf + 6.0, fdm_pick(0.45, 0.55), 1.4, 12))
        stands.append(cyl(sx * 2.6, 2.6, zf + 3.1, 0.9, 2.4, config.seg(24), r2=0.6) + cyl(sx * 2.6, 2.6, zf + 5.4, 0.8, 0.6, config.seg(24)))
    tray = cyl(0, -3.0, zf + 3.1, 1.3, 0.6, config.seg(32)) + Manifold.sphere(0.9, config.seg(24)).translate((0, -3.0, zf + 4.0))
    cushion = box(-2.0, 2.0, -9.5, -6.5, zf - 0.1, zf + 0.9)
    bell = cyl(4.0, -7.0, zf - 0.1, 1.3, 1.5, config.seg(32), r2=1.6) - cyl(4.0, -7.0, zf + 0.6, fdm_pick(1.0, 0.5), 2, config.seg(24))
    chest = box(ix - 4.0, ix - 0.01, ix - 7.0, ix - 0.01, zf - 0.1, zf + 4.0)
    interior = U([dais, tray, cushion, bell, chest] + stands).translate((0, CY, 0))
    house = U([st.translate((0, CY, 0)), interior, _pillar(zf + 3.2, ZP + h).translate((0, CY, 0))])
    lanterns = [_lantern(sx * 11.5, CY - P - 4.5) for sx in (-1, 1)]
    return U([plate, platform, coping, house] + texs + steps + cheeks + lanterns)


def jp_pagoda(seed=236):
    rng = np.random.default_rng(seed)
    ground = _ground(rng)
    z1 = ZP + HEIGHTS[0]
    tier1, z2 = _tier(0, z1, rng, seed + 1)
    tier2, z3 = _tier(1, z2, rng, seed + 2)
    roof, info = _roof(SIZES[2], z3, seed + 3)
    _, apex = _cavity(SIZES[2], z3)
    top = U([roof, _sleeve(z3, z3 + SIZES[2] / 2 + 1.5), _spire(info["ridge_top"] - 0.6)])
    return {"ground": ground, "tier1": tier1.translate((0, CY, 0)), "tier2": tier2.translate((0, CY, 0)),
            "top": top.translate((0, CY, 0))}


jp_pagoda.open_view = (("top",), ("top", "tier2"), ("top", "tier2", "tier1"))

JP_PAGODA = {
    "jp_pagoda": ("Three-Storey Pagoda", (2, 2), jp_pagoda),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_pagoda.py",
#  "items": [
#   {"id": "village:jp_pagoda", "name": "Three-Storey Pagoda", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/jp_pagoda.jpg", "function": "jp_pagoda",
#    "tags": {
#     "environment": ["temple", "urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
