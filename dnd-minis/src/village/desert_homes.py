"""Desert Oasis Town homes (set #272): Adobe Dwelling (#273, `desert_adobe_house`, 2x2), Courtyard House
(#274, `desert_courtyard_house`, 3x3) and Wind-Catcher House (#278, `desert_windcatcher`, 2x2).
Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.

Shared desert kit (village/desert_kit.py, #466):
- Plans are 2D CrossSections (rounded outer walls, rooms, courtyards) extruded to height, so every
  wall corner is the soft rounded adobe corner of the set style.
- Flat roofs are removable decks that drop inside the parapet and rest on 45-degree ledges round
  the inside of each roofed room; each deck has a raised hatch frame to lift it by.
- Faces: smooth render with patches fallen away to show the mud bricks, protruding palm-trunk
  beam ends (vigas) under the roof line, palm-log lintels, pointed arches.
- Base: a 2 mm plate of wind-rippled sand; courtyards are packed earth with flagstone paths.
"""
import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.desert_kit import (adobe_door, bench, canale, cs_rect, cs_rrect, cushion, date_palm,
                                dates_mat, DECK, deck, deck_hatch, ext, face_dress, flagstones, fu,
                                hearth, jar, lattice_window, LEDGE, ledge, low_table, patches, pebbles,
                                place, plan_walls, pointed_arch, pointed_window, potted_palm, PZ, quern,
                                rug, sand_base, viga)
from village.mtn_terrace import basket, sack
from village.stilts import ladder
from village.vkit import FLOOR, G, T, D, U, box, cyl, opening_cut
from village.vkit_terrain import engrave_key

PAR = 4.5         # parapet height above the deck top


# ================================================================== #273 Adobe Dwelling
AD_W, AD_D, AD_R = 36.0, 34.0, 5.0     # house outer size and corner radius
AD_X, AD_Y = -6.4, 4.8                 # house centre (leaves a front yard and room for the ladder)
AD_TOP = PZ + FLOOR + 38.0             # deck top
AD_PAR = AD_TOP + PAR                  # parapet top


def adobe_house(seed=273):
    """Adobe Dwelling: a small flat-roofed mud-brick house with rounded corners and walls rendered
    smooth (patches fallen away show the bricks). Palm-trunk beam ends stand out under the roof line
    front and back; a palm-log lintel and a rolled reed mat over the doorway; pointed windows.
    A pole ladder leans on the east wall up to the roof parapet. Inside: hearth with a pot, quern,
    a mud-brick bench along the back wall with a sleeping mat, jars and a basket. The removable roof
    deck drops inside the parapet onto a 45-degree ledge; on it a hatch (the lifting grip), a mat of
    drying dates and a water jar. Two pieces: house (with the sand base) and roof."""
    rng = np.random.default_rng(seed)
    w, d, r = AD_W, AD_D, AD_R
    outer = cs_rrect(-w / 2, w / 2, -d / 2, d / 2, r)
    inner = outer.offset(-T)
    body = plan_walls(outer, [inner], AD_PAR)
    body = body + ledge(inner, AD_TOP - DECK)
    zf = PZ + FLOOR
    Lw, Ld = w - 2 * r, d - 2 * r
    cuts, adds = [], []
    # front: door left of centre, window right; vigas under the roof line
    dc, dd = adobe_door(-5.0, 13.0, 30.0, rng)
    wc, wd = pointed_window(8.5, zf + 15.0, 6.0, 11.0)
    items = [("cut", dc), ("add", dd), ("cut", wc), ("add", wd)]
    items += [("add", viga(u, AD_TOP - DECK - 1.6, rng)) for u in np.arange(-Lw / 2 + 1.5, Lw / 2 - 1.0, 5.2)
              if not -15.0 < u < 5.0]
    items += patches(Lw, zf + 3, AD_TOP - 6, rng, 2, avoid=[(-13, 3), (4.5, 12.5)])
    c_, a_ = face_dress("-y", -d / 2, items, rng)
    cuts += c_
    adds += a_
    # back: window, vigas, drain spout
    wc, wd = pointed_window(-4.0, zf + 15.0, 6.0, 11.0)
    items = [("cut", wc), ("add", wd), ("add", canale(6.0, AD_TOP + 0.6))]
    items += [("add", viga(u, AD_TOP - DECK - 1.6, rng)) for u in np.arange(-Lw / 2 + 1.5, Lw / 2 - 1.0, 5.2)]
    items += patches(Lw, zf + 3, AD_TOP - 6, rng, 2, avoid=[(-8, 0)])
    c_, a_ = face_dress("+y", d / 2, items, rng)
    cuts += c_
    adds += a_
    # west: small window; east: ladder side, one patch
    wc, wd = pointed_window(2.0, zf + 17.0, 5.0, 9.0)
    c_, a_ = face_dress("-x", -w / 2, [("cut", wc), ("add", wd)] + patches(Ld, zf + 3, AD_TOP - 4, rng, 1, avoid=[(-2, 6)]), rng)
    cuts += c_
    adds += a_
    c_, a_ = face_dress("+x", w / 2, patches(Ld, zf + 3, AD_TOP - 4, rng, 1, avoid=[(-6, 6)]), rng)
    cuts += c_
    adds += a_
    body = U([D(body, cuts)] + adds)
    # interior (house-local)
    ix, iy = w / 2 - T, d / 2 - T
    rng_i = np.random.default_rng(seed + 1)
    inner_p = [bench(-ix, ix - 9.0, iy - 6.0, iy, zf), rug(-ix + 1.0, ix - 11.0, iy - 5.4, iy - 0.6, zf + 4.0),
               cushion(-ix + 4.5, iy - 3.0, zf + 4.0 + fdm_pick(0.6, 1.0), rot=0),
               hearth(5.0, -1.0, zf, rng_i), quern(-ix + 3.6, -2.0, zf),
               jar(ix - 2.4, iy - 2.4, zf - 0.2, 2.0, 6.0), jar(ix - 2.4, iy - 6.8, zf - 0.2, 1.6, 4.8),
               jar(ix - 6.4, iy - 2.2, zf - 0.2, 1.5, 4.4), basket(-ix + 3.4, -iy + 8.0, zf - 0.1, rng_i, r=2.4)]
    body = U([body] + inner_p)
    roof_x = [deck_hatch(4.0, 3.0, AD_TOP), dates_mat(-7.0, -2.0, AD_TOP, rng_i), jar(-9.0, 8.0, AD_TOP - 0.2, 1.8, 5.0),
              basket(9.5, -8.0, AD_TOP - 0.1, rng_i, r=2.2)]
    roof = deck(inner, AD_TOP, roof_x).translate((AD_X, AD_Y, 0))
    body = body.translate((AD_X, AD_Y, 0))
    # site: sand base, yard props, ladder against the east wall
    half = G - 0.8
    base = sand_base(half, np.random.default_rng(seed + 2))
    ex = AD_X + w / 2
    lad = ladder((ex + 11.0, AD_Y - 2.0, PZ), (ex + 0.4, AD_Y - 2.0, AD_PAR - 0.6), 6.0, rungs=9, extend=2.6)
    yard = [jar(-17.0, -20.5, PZ - 0.2, 2.2, 6.4), jar(-12.6, -21.2, PZ - 0.2, 1.6, 4.6),
            sack(15.0, -19.5, PZ - 0.1, rng_i, sx=4.2, sy=3.6, h=5.4), bench(AD_X + 6.0, AD_X + 16.0, AD_Y - d / 2 - 4.2, AD_Y - d / 2 + 0.5, PZ, h=3.6)]
    grit = pebbles([(-half + 2, half - 2, -half + 2, AD_Y - d / 2 - 5, PZ), (ex + 2, half - 2, AD_Y - d / 2, half - 2, PZ)],
                   np.random.default_rng(seed + 3), 40 if config.QUALITY == "print" else 15)
    keep = box(-half, half, -half, half, 0, 200)
    house = U([base, body, lad, grit] + yard) ^ keep
    return {"house": engrave_key(house, "desert_adobe_house", 2 * half, 2 * half), "roof": roof}


adobe_house.open_view = (("roof",),)


# ------------------------------------------------------------------ shared builder helpers
def dress_faces(spec, rng):
    """spec: list of (side, c, items). Returns (cuts, adds) in world coordinates."""
    cuts, adds = [], []
    for side, c, items in spec:
        c_, a_ = face_dress(side, c, items, rng)
        cuts += c_
        adds += a_
    return cuts, adds


def viga_row(u0, u1, z, rng, pitch=5.2, skip=()):
    return [("add", viga(u, z, rng)) for u in np.arange(u0, u1 + 0.01, pitch)
            if not any(a < u < b for a, b in skip)]


# ================================================================== #278 Wind-Catcher House
WC_X0, WC_X1, WC_Y0, WC_Y1, WC_R = -21.4, 21.4, -15.4, 21.4, 5.0
TW_X0, TW_X1, TW_Y0, TW_Y1, TW_R = -21.4, -8.4, 8.4, 21.4, 3.0   # tower plan (back-left corner)
WC_TOP = PZ + FLOOR + 38.0
WC_PAR = WC_TOP + PAR
TW_TOP = WC_PAR + 20.0


def windcatcher_tower(tower, rng):
    """Tower above the house walls: shaft walls, two pointed vent slots per face, crossed vanes in
    the shaft head, a stepped cornice and a low pyramidal cap."""
    shaft = tower.offset(-T)
    band = tower - shaft
    parts = [ext(band, WC_PAR - 1.0, TW_TOP)]
    parts.append(ext(tower.offset(0.6) - shaft, TW_TOP - 1.2, TW_TOP - 0.6))
    parts.append(ext(tower.offset(1.2) - shaft, TW_TOP - 0.6, TW_TOP))
    parts.append(Manifold.batch_hull([ext(tower.offset(1.2), TW_TOP - 0.01, TW_TOP + 1.0),
                                   ext(tower.offset(-3.0), TW_TOP + 3.0, TW_TOP + 3.01)]))
    cx, cy = (TW_X0 + TW_X1) / 2, (TW_Y0 + TW_Y1) / 2
    vt = fdm_pick(1.0, 1.2)
    vanes = U([box(-9, 9, -vt / 2, vt / 2, TW_TOP - 16.0, TW_TOP).rotate((0, 0, a)).translate((cx, cy, 0)) for a in (45, -45)])
    parts.append(vanes ^ ext(shaft.offset(0.2), TW_TOP - 16.0, TW_TOP))
    cuts = []
    z0, h = TW_TOP - 15.0, 11.0
    slot = lambda u: opening_cut({"kind": "pointed", "u": u, "z0": z0, "w": 2.4, "h": h})
    for side, c, mid in (("-y", TW_Y0, fu("-y", cx)), ("+y", TW_Y1, fu("+y", cx)),
                         ("-x", TW_X0, fu("-x", cy)), ("+x", TW_X1, fu("+x", cy))):
        cuts += [place(slot(mid + s * 2.0), side, c) for s in (-1, 1)]
    # the vanes stay whole behind the slots; only the walls are cut
    walls_ = D(U([p for p in parts if p is not parts[-1]]), cuts)
    return U([walls_, parts[-1]])


def water_basin(x, y, z, r=3.4):
    """Low plastered basin under the wind-catcher outlet, with a still water surface."""
    seg = config.seg(32)
    rim = cyl(x, y, z - 0.1, r, 2.4, seg) - cyl(x, y, z + 0.8, r - fdm_pick(1.0, 1.3), 3, seg)
    water = cyl(x, y, z + 0.6, r - 0.9, 0.9, seg)
    return U([rim, water])


def windcatcher_house(seed=278):
    """Wind-Catcher House: a flat-roofed adobe house with a tall wind-catcher tower on its back-left
    corner. The tower rises 20 mm above the parapet; each face has two pointed vent slots with
    crossed vanes in the shaft head behind them, under a stepped cornice and a low cap. At the foot
    of the shaft two pointed outlets open into the room over a water basin. The front has a wooden
    lattice window in a projecting oriel on a 45-degree corbel; the east wall a flush lattice
    window. Palm-trunk beam ends, a palm-log lintel and mat roll over the door, render patches
    showing mud brick. Inside: rug, cushions, low table, basin, jars, bench. The removable roof
    deck fits round the tower; on it a hatch (the lifting grip), sleeping rug and cushions, a jar.
    Two pieces: house (with sand base and tower) and roof."""
    rng = np.random.default_rng(seed)
    zf = PZ + FLOOR
    house = cs_rrect(WC_X0, WC_X1, WC_Y0, WC_Y1, WC_R)
    tower = cs_rrect(TW_X0, TW_X1, TW_Y0, TW_Y1, TW_R)
    outer = house + tower
    inner = house.offset(-T)
    room = inner - tower
    shaft = tower.offset(-T)
    body = plan_walls(outer, [room, shaft], WC_PAR)
    body = body + ledge(inner, WC_TOP - DECK)
    body = D(body, [ext(shaft, PZ + FLOOR, TW_TOP), ext(inner.offset(-LEDGE - 0.01) - tower, WC_TOP - DECK - LEDGE - 1, WC_TOP + 10)])
    body = body + windcatcher_tower(tower, rng)
    sl = 0.5 * (WC_X1 - WC_X0) - WC_R
    zv = WC_TOP - DECK - 1.6
    dc, dd = adobe_door(-4.0, 13.0, 30.0, rng)
    lc, ld = lattice_window(11.0, zf + 15.0, 9.0, 11.0, oriel=True)
    lc2, ld2 = lattice_window(fu("+x", 2.0), zf + 16.0, 7.0, 9.0, oriel=False)
    wc, wd = pointed_window(fu("+y", 6.0), zf + 15.0, 6.0, 11.0)
    wl, wld = pointed_window(fu("-x", -4.0), zf + 16.0, 5.0, 9.0)
    oc = {"kind": "pointed_door", "z0": zf + 3.0, "w": 6.0, "h": 13.0}
    out1 = opening_cut(dict(oc, u=fu("+x", (TW_Y0 + TW_Y1) / 2)))
    out2 = opening_cut(dict(oc, u=fu("-y", (TW_X0 + TW_X1) / 2)))
    spec = [
        ("-y", WC_Y0, [("cut", dc), ("add", dd), ("cut", lc), ("add", ld)] +
         viga_row(-sl + 1.5, sl - 1.0, zv, rng, skip=[(-13.0, 6.0)]) + patches(2 * sl, zf + 3, WC_TOP - 6, rng, 1, avoid=[(-12, 18)])),
        ("+y", WC_Y1, [("cut", wc), ("add", wd), ("add", canale(fu("+y", 14.0), WC_TOP + 0.6))] +
         viga_row(fu("+y", 15.0), fu("+y", -6.0), zv, rng) + patches(2 * sl, zf + 3, WC_TOP - 6, rng, 1, avoid=[(-11, 0), (6, 20)])),
        ("-x", WC_X0, [("cut", wl), ("add", wld)] + patches(WC_Y1 - WC_Y0 - 2 * WC_R, zf + 3, WC_TOP - 4, rng, 1, avoid=[(3, 11), (-20, -5)], du=fu("-x", 3.0))),
        ("+x", WC_X1, [("cut", lc2), ("add", ld2)] + patches(WC_Y1 - WC_Y0 - 2 * WC_R, zf + 3, WC_TOP - 4, rng, 1, avoid=[(-6, 4)], du=fu("+x", 3.0))),
        ("+x", TW_X1, [("cut", out1)]), ("-y", TW_Y0, [("cut", out2)]),
    ]
    cuts, adds = dress_faces(spec, rng)
    # tower faces above the roof: render patches
    tw_spec = [("-y", TW_Y0, patches(TW_X1 - TW_X0 - 2 * TW_R, WC_PAR + 1, TW_TOP - 17, rng, 1)),
               ("-x", TW_X0, patches(TW_Y1 - TW_Y0 - 2 * TW_R, WC_PAR + 1, TW_TOP - 17, rng, 1))]
    tw_spec = [(sd, c, [(k, m.translate((fu(sd, (TW_X0 + TW_X1) / 2 if sd in ("-y", "+y") else (TW_Y0 + TW_Y1) / 2), 0, 0)))
                        for k, m in it]) for sd, c, it in tw_spec]
    c2, a2 = dress_faces(tw_spec, rng)
    body = U([D(body, cuts + c2)] + adds + a2)
    rng_i = np.random.default_rng(seed + 1)
    th = fdm_pick(0.6, 1.0)
    inner_p = [rug(-4.0, 12.0, -8.0, 4.0, zf), cushion(-1.5, -6.0, zf + th, sx=5.5), cushion(9.5, -5.5, zf + th, sx=4.5, rot=90),
               low_table(4.0, -2.0, zf + th), water_basin(-4.6, 5.0, zf), bench(11.0, WC_X1 - T, 8.0, WC_Y1 - T, zf),
               cushion(15.0, 14.0, zf + 4.0, sx=6.0, sy=3.6), jar(WC_X0 + T + 2.4, WC_Y0 + T + 2.4, zf - 0.2, 2.0, 6.0),
               jar(WC_X0 + T + 6.6, WC_Y0 + T + 2.0, zf - 0.2, 1.5, 4.4), basket(WC_X0 + T + 3.0, 0.0, zf - 0.1, rng_i, r=2.3)]
    body = U([body] + inner_p)
    roof_x = [deck_hatch(12.0, -6.0, WC_TOP), rug(-4.0, 6.0, -10.0, 0.0, WC_TOP), cushion(-1.0, 2.6, WC_TOP, sx=6.0, sy=3.0),
              jar(14.0, 14.0, WC_TOP - 0.2, 1.8, 5.0), basket(-15.0, -9.0, WC_TOP - 0.1, rng_i, r=2.2)]
    roof = deck(room, WC_TOP, roof_x)
    half = G - 0.8
    base = sand_base(half, np.random.default_rng(seed + 2))
    yard = [potted_palm(-16.5, -20.5, PZ, rng_i), jar(16.5, -20.8, PZ - 0.2, 2.2, 6.2), jar(20.6, -21.6, PZ - 0.2, 1.5, 4.4),
            sack(-10.5, -21.5, PZ - 0.1, rng_i, sx=4.0, sy=3.4, h=5.2)]
    grit = pebbles([(-half + 2, half - 2, -half + 2, WC_Y0 - 1.5, PZ)], np.random.default_rng(seed + 3),
                   30 if config.QUALITY == "print" else 12)
    keep = box(-half, half, -half, half, 0, 200)
    return {"house": U([base, body, grit] + yard) ^ keep, "roof": roof}


windcatcher_house.open_view = (("roof",),)


# ================================================================== #274 Courtyard House
CY_X, CY_Y0, CY_Y1, CY_R = 35.0, -27.0, 35.0, 5.0
CY_TOP = PZ + FLOOR + 36.0
CY_PAR = CY_TOP + PAR
YB = 10.6            # back wing front wall: y in [YB, YB + T]
XL = -11.4           # left wing inner wall: x in [XL, XL + T]
XA = 16.6            # arcade wall: x in [XA, XA + T]
XP = 6.8             # back wing partition: x in [XP, XP + T], up to the deck underside


def planter_palm(x, y, z, rng):
    """Round mud-brick planter with a date palm growing from it."""
    seg = config.seg(40)
    ring = cyl(x, y, z - 0.1, 4.6, 3.2, seg) - cyl(x, y, z + 1.0, 3.4, 5, seg)
    soil = cyl(x, y, z + 0.5, 3.6, 1.9, seg)
    return U([ring, soil, date_palm(x, y, z + 2.2, 32.0, rng, n=9, L=10.0)])


def courtyard_house(seed=274):
    """Courtyard House: rooms round an open courtyard inside a rounded adobe outer wall. A pointed
    gateway in the front wall opens into the courtyard, where a date palm grows from a round
    planter beside a flagstone path. West: a kitchen wing (hearth, quern, jars, sacks) with a
    door and a projecting lattice window onto the courtyard. East: a gallery open to the courtyard
    through an arcade of three pointed arches, with a bench and water jars. Back: a living room
    (rug, cushions, low table, bench) and a store room (sacks, jars), entered from the courtyard and
    the gallery. Three removable roof sections drop inside the parapets onto 45-degree ledges:
    the back one is the rooftop terrace (rug, cushions, low table, potted palm), the west one has
    dates drying on a mat, the east one jars; each has a hatch to lift it by. Four pieces."""
    rng = np.random.default_rng(seed)
    zf = PZ + FLOOR
    outer = cs_rrect(-CY_X, CY_X, CY_Y0, CY_Y1, CY_R)
    inner = outer.offset(-T)
    big = 60.0
    back = cs_rect(-big, big, YB + T, big) ^ inner
    left = cs_rect(-big, XL, -big, YB) ^ inner
    court = cs_rect(XL + T, XA, -big, YB) ^ inner
    gall = cs_rect(XA + T, big, -big, YB) ^ inner
    part = cs_rect(XP, XP + T, YB, big) ^ inner
    zu = CY_TOP - DECK
    body = plan_walls(outer, [back, left, court, gall], CY_PAR, low=[part], z_low=zu)
    body = body + U([ledge(r_, zu) for r_ in (back, left, gall)])
    sx, sy = CY_X - CY_R, 0.5 * (CY_Y1 - CY_Y0) - CY_R
    ymid = 0.5 * (CY_Y0 + CY_Y1)
    zv = zu - 1.6
    gate = pointed_arch(3.8, zf, 13.0, 31.0)
    d_left = pointed_arch(fu("+x", -8.0), zf, 12.0, 30.0)
    d_back = pointed_arch(-1.0, zf, 12.0, 30.0)
    d_store = pointed_arch(26.0, zf, 11.0, 30.0)
    orl = lattice_window(fu("+x", 4.0), zf + 14.0, 7.0, 10.0, oriel=True)
    arches = [pointed_arch(fu("-x", y), zf, 7.0, 26.0) for y in (-16.0, -6.6, 2.8)]
    wf = pointed_window(-22.0, zf + 15.0, 6.0, 11.0)
    wl = [pointed_window(fu("-x", y), zf + 15.0, 6.0, 11.0) for y in (-8.0, 24.0)]
    wb = [pointed_window(fu("+y", x), zf + 15.0, 6.0, 11.0) for x in (-20.0, 20.0)]
    wr = [lattice_window(fu("+x", y), zf + 15.0, 7.0, 9.0, oriel=False) for y in (-8.0, 24.0)]
    pair = lambda cd: [("cut", cd[0]), ("add", cd[1])]
    spec = [
        ("-y", CY_Y0, pair(gate) + pair(wf) + patches(2 * sx, zf + 3, CY_TOP - 4, rng, 2, avoid=[(-26, -18), (-5, 12)])),
        ("-x", -CY_X, sum((pair(w) for w in wl), []) + viga_row(fu("-x", 8.0), fu("-x", -22.0), zv, rng)
         + patches(2 * sy, zf + 3, zv - 3, rng, 2, avoid=[(8, 16), (-24, -16)], du=fu("-x", ymid))),
        ("+y", CY_Y1, sum((pair(w) for w in wb), []) + [("add", canale(0.0, CY_TOP + 0.6))]
         + viga_row(-30.0, 30.0, zv, rng, pitch=5.6, skip=[(-2.0, 2.0)]) + patches(2 * sx, zf + 3, zv - 3, rng, 2, avoid=[(-24, -16), (16, 24)])),
        ("+x", CY_X, sum((pair(w) for w in wr), []) + viga_row(-22.0, 8.0, zv, rng)
         + patches(2 * sy, zf + 3, zv - 3, rng, 1, avoid=[(-16, -8), (16, 24)], du=fu("+x", ymid))),
        ("+x", XL + T, pair(d_left) + pair(orl) + viga_row(-22.0, 8.0, zv, rng) + patches(YB - CY_Y0 - 2 * T - 2.0, zf + 3, zv - 3, rng, 1, avoid=[(-8, 15)], du=fu("+x", -7.0))),
        ("-x", XA, sum((pair(a) for a in arches), []) + viga_row(fu("-x", 8.0), fu("-x", -22.0), zv, rng)),
        ("-y", YB, pair(d_back) + pair(d_store) + viga_row(-8.0, 30.0, zv, rng, skip=[(15.0, 20.0)])),
    ]
    cuts, adds = dress_faces(spec, rng)
    body = U([D(body, cuts)] + adds)
    # courtyard: flagstone path, planter with palm; interiors
    rng_i = np.random.default_rng(seed + 1)
    th = fdm_pick(0.6, 1.0)
    court_p = [flagstones(-0.5, 8.1, CY_Y0 + T, -13.0, zf, rng_i), flagstones(-5.0, 3.0, 1.5, YB, zf, rng_i),
               planter_palm(4.0, -5.0, zf, rng_i), bench(XL + T, XL + T + 4.0, -24.0, -16.0, zf, h=3.6),
               jar(14.0, -22.0, zf - 0.2, 2.0, 5.6)]
    lw = [hearth(-22.0, -12.0, zf, rng_i), quern(-29.0, -20.5, zf), jar(-30.0, 4.0, zf - 0.2, 2.0, 6.0),
          jar(-30.2, 8.2, zf - 0.2, 1.6, 4.6), jar(-26.0, 8.2, zf - 0.2, 1.5, 4.2),
          sack(-15.0, 7.0, zf - 0.1, rng_i), basket(-15.5, -21.0, zf - 0.1, rng_i, r=2.4)]
    br = [rug(-22.0, 2.0, 17.0, 28.0, zf), cushion(-18.0, 30.0, zf - 0.1, sx=6.0), cushion(-6.0, 30.0, zf - 0.1, sx=6.0),
          low_table(-10.0, 22.5, zf + th), bench(-32.6, -26.0, 13.0, 32.6, zf), cushion(-29.3, 22.0, zf + 4.0, sx=3.6, sy=6.0)]
    st = [sack(12.5, 29.5, zf - 0.1, rng_i), sack(17.0, 30.0, zf - 0.1, rng_i, h=6.0), sack(12.5, 25.0, zf - 0.1, rng_i, h=5.6),
          jar(30.0, 30.0, zf - 0.2, 2.0, 6.0), jar(30.0, 25.6, zf - 0.2, 1.6, 4.8), basket(21.0, 29.5, zf - 0.1, rng_i, r=2.4)]
    gl = [bench(28.6, 32.6, -20.0, 2.0, zf, h=3.6), jar(22.0, -22.0, zf - 0.2, 2.0, 6.0), jar(25.8, -22.4, zf - 0.2, 1.6, 4.6)]
    body = U([body] + court_p + lw + br + st + gl)
    # roof sections
    roof_b = deck(back, CY_TOP, [deck_hatch(26.0, 22.0, CY_TOP), rug(-24.0, -4.0, 17.0, 29.0, CY_TOP),
                                 cushion(-20.0, 30.6, CY_TOP, sx=6.0, sy=3.0), cushion(-8.0, 30.6, CY_TOP, sx=6.0, sy=3.0),
                                 low_table(-14.0, 23.0, CY_TOP + th), potted_palm(4.0, 28.0, CY_TOP, rng_i),
                                 jar(12.0, 28.5, CY_TOP - 0.2, 1.8, 5.0)])
    roof_l = deck(left, CY_TOP, [deck_hatch(-22.0, 2.0, CY_TOP), dates_mat(-22.0, -12.0, CY_TOP, rng_i, w=10.0, d=8.0)])
    roof_g = deck(gall, CY_TOP, [deck_hatch(26.0, -2.0, CY_TOP, w=6.0, d=6.0), jar(26.0, -16.0, CY_TOP - 0.2, 1.8, 5.0),
                                 basket(26.0, -21.0, CY_TOP - 0.1, rng_i, r=2.0),
                                 sack(25.5, -9.5, CY_TOP - 0.1, rng_i, sx=4.0, sy=3.4, h=5.0)])
    half = 1.5 * G - 0.8
    base = sand_base(half, np.random.default_rng(seed + 2))
    yard = [jar(-28.0, -32.5, PZ - 0.2, 2.2, 6.2), jar(-23.6, -33.4, PZ - 0.2, 1.5, 4.4),
            potted_palm(14.0, -32.0, PZ, rng_i), sack(26.0, -32.6, PZ - 0.1, rng_i, sx=4.0, sy=3.4, h=5.2)]
    grit = pebbles([(-half + 2, half - 2, -half + 2, CY_Y0 - 1.5, PZ)], np.random.default_rng(seed + 3),
                   40 if config.QUALITY == "print" else 15)
    keep = box(-half, half, -half, half, 0, 200)
    return {"house": U([base, body, grit] + yard) ^ keep, "roof_back": roof_b, "roof_west": roof_l, "roof_east": roof_g}


courtyard_house.open_view = (("roof_back", "roof_west", "roof_east"),)


DESERT_HOMES = {
    "desert_adobe_house": ("Adobe Dwelling", (2, 2), adobe_house),
    "desert_courtyard_house": ("Courtyard House", (3, 3), courtyard_house),
    "desert_windcatcher": ("Wind-Catcher House", (2, 2), windcatcher_house),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/desert_homes.py",
#  "items": [
#   {"id": "village:desert_adobe_house", "name": "Adobe Dwelling", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/desert_adobe_house.jpg", "function": "adobe_house",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}},
#   {"id": "village:desert_courtyard_house", "name": "Courtyard House", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/desert_courtyard_house.jpg", "function": "courtyard_house",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}},
#   {"id": "village:desert_windcatcher", "name": "Wind-Catcher House", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/desert_windcatcher.jpg", "function": "windcatcher_house",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}}
#  ]}
# ///
