"""Royal Capital (#209): Cathedral (`capital_cathedral`, #213).

A Gothic cathedral built in modules, 4x6 squares (101.6 x 152.4 mm). Front (west) = -Y. Five prints:

    west_front - the west module (plate y -76.2..-47): two 26 mm square ashlar towers 112 mm tall
                 (hollow, open at the top for the spires) with string courses, lancets with
                 tracery mullions, paired louvred belfry openings, a corbelled top cornice and four
                 corner pinnacles each; between them the facade screen (8 mm thick) with the
                 central portal (a 12 x 31 mm doorway through the screen into the nave under a
                 three-order pointed arch with colonnettes, a lintel and a carved tympanum: a
                 mandorla with a cross between two roundels, all under a steep gablet), a blind
                 arcade gallery, a 18 mm rose window (twelve spokes, an inner ring and a hub,
                 pierced through), and the west gable with an oculus and a cross finial. Each tower
                 has a blind side portal of the same design with a closed plank door. Behind the
                 screen, the first bay of the nave (flagstone floor) between the tower walls.
    nave       - the nave module (plate y -47..76.2): a six-bay nave 40 mm wide, 72 mm tall, with
                 pointed arcades into two lean-to aisles (lead roofs with roll seams at 45 degrees),
                 clerestory lancets, ashlar faces and vaulting shafts inside; five stepped buttress
                 piers with pinnacles on each side, each carrying a flying buttress (a 45-degree
                 strut) over the aisle roof to the clerestory wall; a round apse with five tall
                 lancets and four radial buttresses. Inside: flagstones, 26 pews either side of a
                 central aisle, a pulpit on a column, and a three-step sanctuary with the altar
                 (mensa, cross, two candlesticks).
    nave_roof  - the removable steep (50-degree) slate roof over the nave and the first bay, a
                 half-cone apse roof with stepped slate courses, and a small octagonal fleche on the
                 ridge; a locating lip and a half-ring plug drop inside the walls. The roof spans
                 both modules, so it also locks them in line.
    spire_l,   - removable octagonal spires (stepped slate courses, 45-degree base chamfer, a ball
    spire_r      and a cross) with square plugs into the tower tops.

Frame: x across, y along the nave (west -Y), z up, mm; everything stays inside 101.6 x 152.4 mm."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.capital_kit import ZG, ashlar_face, round_ashlar
from village.capital_houses import cove, drop, xz_prism
from village.mtn_gatehouse import face_xf, flag_joints
from village.vkit import (CLEAR, T, D, U, box, cyl, cyl_y, gable_roof, opening_cut, opening_dress, pointed_shape,
                          rod, _planks)
from village.vkit_fit import make_room

HX, HY = 50.8, 76.2
YS = -47.0                 # module seam (west front / nave)
YW0, YW1 = -73.0, -65.0    # facade screen
NX, NI = 20.0, 20.0 - T    # nave outer / inner half width
AX = 33.0                  # aisle outer face
YE = 50.0                  # east end of the nave, centre of the apse
ZN, ZA = 72.0, 34.0        # nave and aisle wall tops
ZT = 112.0                 # tower top
TX0, TX1 = 20.0, 46.0      # right tower x range (the left one is mirrored)
PITCH = 50.0
NB = 6                     # nave bays
LB = (YE - YS) / NB


def _plate(y0, y1, rng):
    p = Manifold.batch_hull([box(-HX, HX, y0, y1, 0, ZG - 0.6),
                             box(-HX + 0.6, HX - 0.6, y0 + 0.6, y1 - 0.6, ZG - 0.01, ZG)])
    return D(p, flag_joints(-HX + 1.0, HX - 1.0, y0 + 1.0, y1 - 1.0, ZG, rng, size=5.0))


def lancet(u, z0, w, h):
    return {"kind": "pointed", "u": u, "z0": z0, "w": w, "h": h}


# ------------------------------------------------------------------ portal (face-local)
def portal(u, w, zl, H, fr=2.0, through=None):
    """Pointed portal, face-local (u along the face, y = depth, proud toward -y). A frame block
    `fr` proud with a 60-degree gablet; three stepped orders (1.0 mm deep each) with colonnettes;
    a lintel at zl and a carved tympanum (mandorla, cross, roundels). through = wall depth to cut a
    doorway through, else a closed plank door. Returns (body, cuts, adds, clear)."""
    z0 = ZG
    zs = z0 + H - w * math.sqrt(3) / 2
    hwf = w / 2 + 5.2
    za = zs + hwf * 1.75
    frame = U([box(u - hwf, u + hwf, -fr, 0.3, z0 - 0.4, zs),
               xz_prism([(u - hwf, zs - 0.01), (u + hwf, zs - 0.01), (u, za)], -fr, 0.3)])
    cuts = [pointed_shape(u, z0, w, H, -fr - 1, -fr + 1.0, grow=3.2),
            pointed_shape(u, z0, w, H, -fr - 1, -fr + 2.0, grow=1.6),
            pointed_shape(u, z0, w, H, -fr - 1, -fr + 3.0)]
    if through is not None:
        cuts.append(box(u - w / 2, u + w / 2, -fr - 1, through + 1, z0, zl))
    adds = []
    cr = 0.7
    for g, d in ((1.6, -fr + 1.0), (0.0, -fr + 2.0)):
        for s in (-1, 1):
            x = u + s * (w / 2 + g)
            adds.append(cyl(x, d, z0 - 0.01, cr, zs - z0, config.seg(16)))
            adds.append(box(x - 1.0, x + 1.0, d - 1.0, d + 0.3, zs - 1.0, zs))
    db = -fr + 3.0                                                   # tympanum back plane
    adds.append(box(u - w / 2, u + w / 2, db - 1.0, db + 0.01, zl, zl + 1.6))
    zt0, zt1 = zl + 1.6, z0 + H
    zc = (zt0 + zt1) / 2
    hm = (zt1 - zt0) / 2 - 1.0
    a = 2.4
    R = (hm * hm + a * a) / (2 * a)
    mand = cyl_y(u + (R - a), zc, R, db - 0.7, db + 0.01, config.seg(64)) ^ \
        cyl_y(u - (R - a), zc, R, db - 0.7, db + 0.01, config.seg(64))
    bw = fdm_pick(0.9, 1.0)
    cross = [box(u - bw / 2, u + bw / 2, db - 1.2, db - 0.6, zc - hm * 0.6, zc + hm * 0.6),
             box(u - 1.5, u + 1.5, db - 1.2, db - 0.6, zc + hm * 0.15 - bw / 2, zc + hm * 0.15 + bw / 2)]
    adds += [mand] + cross
    for s in (-1, 1):
        adds.append(cyl_y(u + s * (w / 2 - 1.6), zt0 + 1.6, 1.0, db - 0.5, db + 0.01, config.seg(24)))
    if through is None:
        leaf = _planks(u - w / 2 + 0.01, u + w / 2 - 0.01, z0, zl, db - 0.6, db + 0.01)
        sw = fdm_pick(0.8, 1.0)
        straps = [box(u - w / 2 + 0.3, u + w / 2 - 0.3, db - 1.0, db - 0.5, z, z + sw) for z in (z0 + 4.0, zl - 5.0)]
        adds += [leaf] + straps
    clear = box(u - hwf - 0.6, u + hwf + 0.6, -2, 1, z0 - 1, za + 1)
    return frame, cuts, adds, clear


def belfry(u, z0, w=4.5, h=17.0):
    """Louvred belfry opening, face-local: (cut, adds, clear)."""
    cut = pointed_shape(u, z0, w, h, -3, T + 3)
    lt = fdm_pick(0.8, 1.0)
    louv = U([box(u - w / 2 - 0.1, u + w / 2 + 0.1, 0.5, 1.9, z, z + lt) for z in np.arange(z0 + 1.6, z0 + h - 3.0, 2.4)])
    louv = louv ^ pointed_shape(u, z0, w, h, 0, 3)
    ring = pointed_shape(u, z0, w, h, -0.6, 0.3, grow=1.6) - pointed_shape(u, z0 - 1, w, h + 1, -1, 1)
    return cut, [louv, ring], pointed_shape(u, z0 - 1.6, w, h + 1.6, -2, 1, grow=2.4)


def band_ring(x0, x1, y0, y1, z, out=0.8, hollow=True):
    """String course round a box x0..x1, y0..y1: a band `out` proud from z - 1.2 to z over a
    45-degree cove."""
    r = U([Manifold.batch_hull([box(x0, x1, y0, y1, z - 1.2 - out, z - 1.2 - out + 0.01),
                                box(x0 - out, x1 + out, y0 - out, y1 + out, z - 1.21, z - 1.2)]),
           box(x0 - out, x1 + out, y0 - out, y1 + out, z - 1.2, z)])
    return r - box(x0 + T, x1 - T, y0 + T, y1 - T, -1, 400) if hollow else r


# ------------------------------------------------------------------ west front
def tower(rng):
    """Right-hand tower (x 20..46, y -73..YS)."""
    x0, x1, y0, y1 = TX0, TX1, YW0, YS
    cx, cy = (x0 + x1) / 2, (y0 + y1) / 2
    body = box(x0, x1, y0, y1, ZG - 0.4, ZT) - box(x0 + T, x1 - T, y0 + T, y1 - T, ZG, ZT + 1)
    fr, fc, fa, fcl = portal(0.0, 8.0, ZG + 22.0, 30.0)
    bel = [belfry(-4.5, 82.0), belfry(4.5, 82.0)]
    ops = {"front": [lancet(0.0, 47.0, 4.0, 16.0)], "right": [lancet(0.0, 48.0, 4.0, 16.0)],
           "back": [lancet(0.0, 56.0, 4.0, 16.0)], "left": []}
    texs, cuts, adds = [], [], []
    for i, f in enumerate(("front", "right", "back", "left")):
        L = 26.0
        t = ashlar_face(L, ZG, ZT - 3.0, rng, parity=i % 2, quoins=True)
        clears = [b[2] for b in bel]
        for o in ops[f]:
            clears.append(pointed_shape(o["u"], o["z0"] - 1.6, o["w"], o["h"] + 1.6, -2, 1, grow=2.6))
            cuts.append(face_xf(opening_cut(o), f, x0, x1, y0, y1))
            adds.append(face_xf(opening_dress(o, "stone"), f, x0, x1, y0, y1))
        if f == "front":
            clears.append(fcl)
        texs.append(face_xf(drop(t, clears), f, x0, x1, y0, y1))
        for c, a, _ in bel:
            cuts.append(face_xf(c, f, x0, x1, y0, y1))
            adds += [face_xf(m, f, x0, x1, y0, y1) for m in a]
    m = U([body] + texs + [face_xf(fr, "front", x0, x1, y0, y1)])
    m = D(m, cuts + [face_xf(c, "front", x0, x1, y0, y1) for c in fc])
    parts = [m] + adds + [face_xf(a, "front", x0, x1, y0, y1) for a in fa]
    for z in (43.5, 76.0, 104.0):
        parts.append(band_ring(x0, x1, y0, y1, z))
    corn = U([Manifold.batch_hull([box(x0, x1, y0, y1, ZT - 3.2, ZT - 3.19), box(x0 - 1, x1 + 1, y0 - 1, y1 + 1, ZT - 2.21, ZT - 2.2)]),
              box(x0 - 1, x1 + 1, y0 - 1, y1 + 1, ZT - 2.2, ZT)]) - box(x0 + T, x1 - T, y0 + T, y1 - T, -1, 400)
    parts.append(corn)
    tip = fdm_pick(0.45, 0.55)
    for sx in (-1, 1):
        for sy in (-1, 1):
            px, py = cx + sx * 11.8, cy + sy * 11.8
            parts.append(box(px - 1.6, px + 1.6, py - 1.6, py + 1.6, ZT - 0.01, ZT + 6.0))
            parts.append(Manifold.batch_hull([box(px - 1.6, px + 1.6, py - 1.6, py + 1.6, ZT + 6.0, ZT + 6.01),
                                              cyl(px, py, ZT + 12.0, tip, 0.5, config.seg(12))]))
            parts.append(box(px - 2.0, px + 2.0, py - 2.0, py + 2.0, ZT + 5.2, ZT + 6.0))
    return U(parts)


def screen(rng):
    """Facade screen x -20..20, y YW0..YW1 with portal, arcade gallery, rose window and gable."""
    x0, x1, y0, y1 = -NX, NX, YW0, YW1
    th = y1 - y0
    tp = math.tan(math.radians(PITCH))
    zg = ZN + 6.0
    apex = zg + NX * tp
    outline = [(-NX, ZG - 0.4), (NX, ZG - 0.4), (NX, zg), (0.0, apex), (-NX, zg)]
    body = xz_prism(outline, y0, y1)
    fr, fc, fa, fcl = portal(0.0, 12.0, ZG + 31.0, 42.0, through=th)
    zr, R = 68.0, 9.0
    gal0, gal1 = 55.0, 60.5
    zo = apex - 13.0
    clears = [fcl, box(-NX - 1, NX + 1, -2, 1, gal0 - 1.6, gal1 + 0.5), cyl_y(0, zr, R + 2.4, -2, 1),
              cyl_y(0, zo, 4.4, -2, 1)]
    tex = ashlar_face(2 * NX, ZG, apex, rng, quoins=False) ^ xz_prism(outline, -2, 1)
    tex = drop(tex, clears)
    f = lambda m: face_xf(m, "front", x0, x1, y0, y1)
    cuts = [f(c) for c in fc] + [f(cyl_y(0, zr, R, -3, th + 3, config.seg(96)))]
    # blind arcade gallery
    gal = U([box(-NX, NX, -0.8, 0.3, gal0, gal1), cove(-NX, NX, gal0, 0.8)])
    gal = D(gal, [pointed_shape(u, gal0 + 0.8, 2.4, 4.2, -1.0, -0.2) for u in np.arange(-17.1, 17.2, 3.8)])
    m = U([body, f(tex), f(fr), f(gal)])
    m = D(m, cuts + [f(cyl_y(0, zo, 2.6, -1, 1.0, config.seg(48)))])
    # rose window: ring, tracery
    sw = fdm_pick(0.8, 1.0)
    ring = cyl_y(0, zr, R + 1.8, -0.8, 0.3, config.seg(96)) - cyl_y(0, zr, R, -1, 1, config.seg(96))
    trac = [cyl_y(0, zr, 2.2, 2.0, 4.0, config.seg(32)),
            cyl_y(0, zr, 6.3, 2.0, 4.0, config.seg(64)) - cyl_y(0, zr, 6.3 - fdm_pick(0.9, 1.1), 1, 5, config.seg(64))]
    for k in range(12):
        a = 360.0 * k / 12
        trac.append(box(0, R + 0.6, 2.0, 4.0, -sw / 2, sw / 2).rotate((0, -a, 0)).translate((0, 0, zr)))
    trac = U(trac) ^ cyl_y(0, zr, R + 0.4, 1.0, 5.0, config.seg(96))
    oring = cyl_y(0, zo, 4.0, -0.6, 0.3, config.seg(48)) - cyl_y(0, zo, 2.6, -1, 1, config.seg(48))
    # gable coping and cross finial
    cop = [xz_prism([(0, apex - 0.4), (s * NX, zg - 0.4), (s * NX, zg + 1.0), (0, apex + 1.0)], -0.7, th) for s in (-1, 1)]
    cw = fdm_pick(1.2, 1.2)
    cross = [box(-cw / 2, cw / 2, th / 2 - cw / 2, th / 2 + cw / 2, apex, apex + 8.0),
             box(-2.4, 2.4, th / 2 - cw / 2, th / 2 + cw / 2, apex + 4.6, apex + 4.6 + cw)]
    adds = [ring, trac, oring] + cop + cross + fa
    return U([m] + [f(a) for a in adds])


def west_front(rng):
    t = tower(rng)
    parts = [_plate(-HY, YS, rng), screen(rng), t, t.mirror((1, 0, 0))]
    for s in (-1, 1):
        a, b = sorted((s * NI, s * NX))
        parts.append(box(a, b, YW1 - 0.01, YS, ZG - 0.4, ZN))
    # the towers' ashlar stands proud of the seam: flush where the nave butts against it (#1649)
    top = T / math.cos(math.radians(45.0)) + 1.2                         # aisle roof and its rolls
    nave_end = [(-NX - 1.0, -1), (NX + 1.0, -1), (NX + 1.0, ZN + 0.01), (-NX - 1.0, ZN + 0.01)]
    aisle_end = [(0, -1), (AX + 2.0, -1), (AX + 2.0, ZA - 2.0 + top), (NX - 0.01, ZA + 13.0 + top), (0, ZA + 13.0 + top)]
    butt = [xz_prism(q, YS, YS + 3.0) for q in (nave_end, aisle_end)]
    return D(U(parts), butt + [butt[1].mirror((1, 0, 0))])


# ------------------------------------------------------------------ nave
def _buttress(y):
    """Stepped buttress pier with pinnacle on the right aisle wall at y, plus its flying buttress."""
    w = 2.5
    yl = lambda a, b, z0, z1, x0=AX - 0.5: box(x0, a, y - w, y + w, z0, z1)
    parts = [yl(41.0, 0, ZG - 0.4, 20.0),
             Manifold.batch_hull([yl(41.0, 0, 20.0, 20.01), yl(39.0, 0, 22.0, 22.01)]),
             yl(39.0, 0, 22.0, 40.0),
             Manifold.batch_hull([yl(39.0, 0, 40.0, 40.01), yl(37.0, 0, 42.0, 42.01)]),
             yl(37.0, 0, 42.0, 54.0)]
    parts.append(Manifold.batch_hull([box(AX - 0.5, 37.0, y - w, y + w, 54.0, 54.01),
                                      cyl((AX - 0.5 + 37.0) / 2, y, 63.5, fdm_pick(0.45, 0.55), 0.5, config.seg(12))]))
    fw = 1.2
    parts.append(prism_flyer(y - fw, y + fw))
    return U(parts)


def prism_flyer(y0, y1):
    """Flying buttress strut: 45-degree underside from the pier (x 37, z 41.5) to the nave wall."""
    return xz_prism([(37.0, 41.5), (37.0, 47.0), (NX - 1.0, 65.0), (NX - 1.0, 59.5)], y0, y1)


def nave_half(rng):
    """Right half of the nave module (aisle, buttresses, flyers, nave wall); mirrored for the left."""
    yc = (YS + YE) / 2
    bays = [YS + (i + 0.5) * LB for i in range(NB)]
    piers = [YS + i * LB for i in range(1, NB)]
    # nave wall: arcades below, clerestory above the aisle roof
    nw = box(NI, NX, YS, YE, ZG - 0.4, ZN)
    fo = lambda m: face_xf(m, "right", -NX, NX, YS, YE)
    fi = lambda m: face_xf(m, "left", NI, NX, YS, YE)
    clere = [lancet(y - yc, ZA + 19.0, 6.0, 15.0) for y in bays]
    tex = ashlar_face(YE - YS, ZA + 15.5, ZN, rng, quoins=False)
    tex = drop(tex, [pointed_shape(o["u"], o["z0"] - 1.6, o["w"], o["h"] + 1.6, -2, 1, grow=2.6) for o in clere])
    arc = [pointed_shape(y - yc, ZG, 10.0, 28.0, -3, T + 3) for y in bays]
    nw = D(U([nw, fo(tex)]), [fo(opening_cut(o)) for o in clere] + [fo(a) for a in arc])
    parts = [nw] + [fo(opening_dress(o, "stone")) for o in clere]
    for y in bays:
        u = -(y - yc)
        hood = pointed_shape(u, ZG, 10.0, 28.0, -0.5, 0.3, grow=1.4) - pointed_shape(u, ZG - 1, 10.0, 29.0, -1, 1)
        parts.append(fi(hood))
    for y in piers:
        parts.append(cyl(NI - 0.5, y, ZG - 0.4, 1.2, ZN - 4.0 - ZG, config.seg(24)))
        parts.append(box(NI - 2.0, NI + 0.01, y - 1.6, y + 1.6, ZG - 0.4, ZG + 1.4))
        parts.append(Manifold.batch_hull([box(NI - 1.7, NI, y - 1.2, y + 1.2, ZN - 5.6, ZN - 5.59),
                                          box(NI - 2.2, NI, y - 1.8, y + 1.8, ZN - 4.01, ZN - 4.0)]))
    # aisle: outer wall with lancets, sloped end walls, lean-to lead roof
    aw = box(AX - T, AX, YS, YE, ZG - 0.4, ZA + 3.0)
    fa = lambda m: face_xf(m, "right", -AX, AX, YS, YE)
    lan = [lancet(y - yc, ZG + 8.0, 5.5, 18.0) for y in bays]
    atex = ashlar_face(YE - YS, ZG, ZA, rng, quoins=False)
    atex = drop(atex, [pointed_shape(o["u"], o["z0"] - 1.6, o["w"], o["h"] + 1.6, -2, 1, grow=2.6) for o in lan])
    aw = D(U([aw, fa(atex)]), [fa(opening_cut(o)) for o in lan])
    parts += [aw] + [fa(opening_dress(o, "stone")) for o in lan]
    endp = [(NX - 0.01, ZG - 0.4), (AX, ZG - 0.4), (AX, ZA + 0.5), (NX - 0.01, ZA + 13.5)]
    parts += [xz_prism(endp, YS, YS + T), xz_prism(endp, YE - T, YE)]
    tv = T / math.cos(math.radians(45.0))
    roof = xz_prism([(NX - 0.01, ZA + 13.0), (AX + 1.0, ZA - 1.0), (AX + 1.0, ZA - 1.0 + tv), (NX - 0.01, ZA + 13.0 + tv)], YS, YE)
    rr = fdm_pick(0.45, 0.55)
    rolls = [rod((AX + 1.0, y, ZA - 1.0 + tv), (NX + 0.1, y, ZA + 13.0 + tv), rr, config.seg(12))
             for y in np.arange(YS + 2.6, YE - 1.5, 4.0)]
    parts += [roof] + rolls
    parts += [_buttress(y) for y in piers]
    return U(parts)


def apse(rng):
    seg = config.seg(128)
    half = box(-30, 30, YE, YE + 40, -1, 200)
    ring = (cyl(0, YE, ZG - 0.4, NX, ZN - ZG + 0.4, seg) - cyl(0, YE, ZG, NI, ZN, seg)) ^ half
    ring = D(ring, [U(round_ashlar(0, YE, NX, ZG, ZN, rng, course=3.6, block=7.5)) ^ box(-30, 30, YE + 0.4, YE + 40, -1, 200)])
    cuts, adds = [], []
    w, h, z0 = 4.4, 36.0, ZG + 24.0
    for a in (18, 54, 90, 126, 162):
        xf = lambda m: m.rotate((0, 0, a + 90)).translate((NX * math.cos(math.radians(a)), YE + NX * math.sin(math.radians(a)), 0))
        cuts.append(xf(pointed_shape(0, z0, w, h, -3, T + 3)))
        rg = pointed_shape(0, z0, w, h, -0.6, 1.2, grow=1.8) - pointed_shape(0, z0 - 1, w, h + 1, -1, 2)
        mull = box(-0.5, 0.5, 0.7, 1.7, z0, z0 + h) ^ pointed_shape(0, z0, w, h, 0, 3)
        sill = box(-w / 2 - 1.0, w / 2 + 1.0, -1.2, 1.2, z0 - 1.0, z0)
        adds += [xf(rg), xf(mull), xf(sill)]
    ring = D(ring, cuts)
    for a in (36, 72, 108, 144):
        b = U([box(NX - 0.6, 25.0, -2.0, 2.0, ZG - 0.4, 44.0),
               Manifold.batch_hull([box(NX - 0.6, 25.0, -2.0, 2.0, 44.0, 44.01), box(NX - 0.6, 23.0, -2.0, 2.0, 46.0, 46.01)]),
               box(NX - 0.6, 23.0, -2.0, 2.0, 46.0, 58.0),
               Manifold.batch_hull([box(NX - 0.6, 23.0, -2.0, 2.0, 58.0, 58.01),
                                    cyl(21.6, 0, 65.0, fdm_pick(0.45, 0.55), 0.5, config.seg(12))])])
        adds.append(b.rotate((0, 0, a)).translate((0, YE, 0)))
    return U([ring] + adds)


def interior():
    parts = []
    for y in np.arange(YS + 5.0, YE - 15.0, 5.6):
        for s in (-1, 1):
            xa, xb = sorted((s * 3.6, s * 15.8))
            parts += [box(xa, xb, y, y + 2.4, ZG + 5.0, ZG + 6.0), box(xa, xb, y + 2.4, y + 3.4, ZG + 5.0, ZG + 10.0)]
            parts += [box(xa, xa + 1.0, y - 0.2, y + 3.4, ZG - 0.4, ZG + 8.0), box(xb - 1.0, xb, y - 0.2, y + 3.4, ZG - 0.4, ZG + 8.0)]
    # sanctuary steps, altar, cross, candlesticks
    seg = config.seg(96)
    clipc = cyl(0, YE, -1, NI - 0.1, 100, seg) + box(-NI + 0.1, NI - 0.1, YE - 8, YE, -1, 100)
    for k, (hw, yy) in enumerate(((13.0, YE - 7.0), (11.0, YE - 5.0), (9.0, YE - 3.0))):
        parts.append(box(-hw, hw, yy, YE + 18.0, ZG - 0.4, ZG + 1.0 + k) ^ clipc)
    za = ZG + 3.0
    parts.append(box(-6, 6, YE + 3, YE + 8, za - 0.01, za + 8.0))
    parts.append(Manifold.batch_hull([box(-6, 6, YE + 3, YE + 8, za + 8.0, za + 8.01),
                                      box(-6.6, 6.6, YE + 2.4, YE + 8.6, za + 8.59, za + 8.6)]) +
                 box(-6.6, 6.6, YE + 2.4, YE + 8.6, za + 8.6, za + 9.2))
    cw = fdm_pick(1.0, 1.2)
    zt = za + 9.2
    parts += [box(-cw / 2, cw / 2, YE + 6.0, YE + 6.0 + cw, zt - 0.01, zt + 7.0),
              box(-2.4, 2.4, YE + 6.0, YE + 6.0 + cw, zt + 4.0, zt + 4.0 + cw)]
    cr = fdm_pick(0.6, 0.6)
    for x in (-4.2, 4.2):
        parts += [cyl(x, YE + 5.0, zt - 0.01, 1.1, 0.6, config.seg(24)), cyl(x, YE + 5.0, zt + 0.5, cr, 3.6, config.seg(16)),
                  cyl(x, YE + 5.0, zt + 4.0, 0.8, 0.5, config.seg(16))]
    # pulpit on a column
    px, py = 12.5, YE - 12.0
    parts += [cyl(px, py, ZG - 0.4, 2.0, 1.4, config.seg(24)), cyl(px, py, ZG - 0.4, 1.2, 9.4, config.seg(24)),
              Manifold.cylinder(3.0, 1.2, 3.0, 6).translate((px, py, ZG + 6.0)),
              Manifold.cylinder(4.0, 3.0, 3.0, 6).translate((px, py, ZG + 9.0)) - Manifold.cylinder(5.0, 2.0, 2.0, 6).translate((px, py, ZG + 10.0))]
    return U(parts)


def nave(rng):
    h = nave_half(rng)
    return U([_plate(YS, HY, rng), h, h.mirror((1, 0, 0)), apse(rng), interior()])


# ------------------------------------------------------------------ roofs and spires
def apse_roof():
    tp = math.tan(math.radians(PITCH))
    tv = T / math.cos(math.radians(PITCH))
    oe = 1.6
    R = NX + oe
    ze = ZN - oe * tp + tv
    zap = ZN + NX * tp + tv
    rT = 1.2
    rs = lambda z: R - (z - ze) / tp
    dz = fdm_pick(2.6, 4.0)
    step = fdm_pick(0.4, 0.5)
    prof = [(0.0, ZN + NX * tp), (NX, ZN), (R, ZN - oe * tp), (R, ze)]
    z = ze + dz
    while rs(z + dz) > rT + 2.0:
        prof += [(rs(z), z), (rs(z) + step, z + step)]
        z += dz
    prof += [(rT, zap - rT * tp), (0.0, zap - rT * tp)]
    cone = Manifold.revolve(CrossSection([prof]), config.seg(128)).translate((0, YE, 0))
    cone = cone ^ box(-40, 40, YE - 0.5, YE + 40, 0, 300)
    lip = (cyl(0, YE, ZN - 3.0, NI - CLEAR, 3.01) - cyl(0, YE, ZN - 4, NI - CLEAR - 1.6, 5)) ^ box(-40, 40, YE, YE + 40, 0, 300)
    return U([cone, lip])


def nave_roof(rng):
    L = YE - YW1
    r, info = gable_roof(L, 2 * NX, ZN, rng, pitch=PITCH, kind="slate", oe=1.6, og=0.0, gable="none")
    yc = (YW1 + YE) / 2
    r = r.rotate((0, 0, 90)).translate((0, yc, 0))
    rt = info["ridge_top"]
    fl = [box(-2.6, 2.6, -2.6, 2.6, rt - 3.6, rt + 4.0),
          box(-3.0, 3.0, -3.0, 3.0, rt + 3.2, rt + 4.0),
          Manifold.cylinder(13.0, 3.0, 0.5, 8).rotate((0, 0, 22.5)).translate((0, 0, rt + 4.0)),
          Manifold.sphere(0.9, config.seg(16)).translate((0, 0, rt + 17.3))]
    fl = U(fl).translate((0, 4.0, 0))
    r = U([r, apse_roof(), fl])
    return D(r, [box(NI - 0.2, 60, -80, YS + 0.3, 0, 300), box(-60, -NI + 0.2, -80, YS + 0.3, 0, 300)])


def spire(cx, cy):
    c8 = math.cos(math.radians(22.5))
    rv = lambda a: a / c8
    H = 44.0
    z0 = ZT + 3.0
    R = rv(11.6)
    rT = 0.9
    rs = lambda z: R * (1.0 - (z - z0) / H)
    dz = 3.0
    step = fdm_pick(0.4, 0.5)
    prof = [(0.0, ZT), (rv(10.3), ZT), (R, ZT + 1.3), (R, z0)]
    z = z0 + dz
    while rs(z + dz) > rT + 1.5:
        prof += [(rs(z), z), (rs(z) + step, z + step)]
        z += dz
    zc = z0 + H * (1 - rT / R)
    prof += [(rT, zc), (0.0, zc)]
    sp = Manifold.revolve(CrossSection([prof]), 8).rotate((0, 0, 22.5)).translate((cx, cy, 0))
    plug = box(cx - 10.6 + CLEAR, cx + 10.6 - CLEAR, cy - 10.6 + CLEAR, cy + 10.6 - CLEAR, ZT - 3.0, ZT + 0.01)
    cw = fdm_pick(0.9, 1.0)
    fin = [Manifold.sphere(1.3, config.seg(24)).translate((cx, cy, zc + 0.9)),
           box(cx - cw / 2, cx + cw / 2, cy - cw / 2, cy + cw / 2, zc + 1.8, zc + 7.5),
           box(cx - 1.9, cx + 1.9, cy - cw / 2, cy + cw / 2, zc + 4.6, zc + 4.6 + cw)]
    # four gabled lucarnes on the cardinal faces (45-degree underside), crockets up the eight edges
    luc = []
    m = fdm_pick(0.45, 0.5)
    for k in range(4):
        body = Manifold.batch_hull([box(-2.2, 2.2, 7.0, 11.4, z0 + 3.0, z0 + 9.0), box(-2.2, 2.2, 7.0, 8.4, z0, z0 + 0.01)])
        gab = xz_prism([(-2.6, z0 + 8.99), (2.6, z0 + 8.99), (0.0, z0 + 11.6)], 7.0, 11.8)
        rec = box(-1.1, 1.1, 10.7, 12.5, z0 + 4.2, z0 + 8.0)
        bar = box(-m, m, 10.6, 11.2, z0 + 4.2, z0 + 8.0)
        luc.append(U([D(U([body, gab]), [rec]), bar]).rotate((0, 0, 90 * k)).translate((cx, cy, 0)))
    for k in range(8):
        ph = math.radians(22.5 + 45 * k)
        for z in np.arange(z0 + 14.0, zc - 4.0, 5.0):
            re = rs(z) - 0.3
            a = (cx + re * math.cos(ph), cy + re * math.sin(ph), z)
            b = (cx + (re + 1.0) * math.cos(ph), cy + (re + 1.0) * math.sin(ph), z + 1.4)
            luc.append(Manifold.batch_hull([Manifold.sphere(0.6, config.seg(12)).translate(a),
                                            Manifold.sphere(0.55, config.seg(12)).translate(b)]))
    return U([sp, plug] + fin + luc)


@make_room(("nave_roof", "west_front"))
def cathedral(seed=213):
    """Cathedral (#213), 4x6. See the module docstring."""
    rng = np.random.default_rng(seed)
    cx, cy = (TX0 + TX1) / 2, (YW0 + YS) / 2
    return {"west_front": west_front(rng), "nave": nave(rng), "nave_roof": nave_roof(rng),
            "spire_l": spire(-cx, cy), "spire_r": spire(cx, cy)}


cathedral.open_view = (("nave_roof", "spire_l", "spire_r"), ("west_front", "nave_roof", "spire_l", "spire_r"))
cathedral.open_el = 60.0

CAPITAL_CATHEDRAL = {"capital_cathedral": ("Cathedral", (4, 6), cathedral)}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/capital_cathedral.py",
#  "items": [
#   {"id": "village:capital_cathedral", "name": "Cathedral", "kind": "building", "grid_w": 4, "grid_h": 6, "preview": "dnd-minis/previews/village/capital_cathedral.jpg", "function": "cathedral",
#    "tags": {
#     "environment": ["temple", "urban"],
#     "set": ["capital"]}}
#  ]}
# ///
