"""Swamp Stilt Village (#293): modular boardwalk (#296), rope bridge (#297) and fishing platform (#299).

Boardwalk modules share one deck height so they join edge to edge on the grid: the piles stop at
Z_P and the walking surface is Z_P + deck_h(). Every module's walkway is WALK_W wide and centred on the
middle of its grid row or column, and a walkway that leaves a tile runs to 0.15 mm short of the tile
edge. Rope-rail posts stand on a 12.7 mm (half-square) pitch offset by a quarter square from the tile
edges, so the post rhythm continues across joins. The rope bridge's end landings meet that same deck
height at the tile edges, so a bridge joins boardwalk segments directly.

Builders return {piece_name: Manifold} in assembled position and are registered in
buildings.BUILDINGS through swamp.SWAMP. Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import CLEAR, G, D, U, box, cyl, cyl_x, prism, rod
from village.vkit_fit import make_room
from village.vkit_terrain import channel_outline, engrave_key
from village.stilts import PIN_H, SOCKET_EXTRA, cross_brace, footing, handrail, ladder, lashing, pin_r, plank_platform, round_pile
from village.swamp import WATER, _jar, lily_pad, punt, reeds, water_plate

Z_P = 8.0               # boardwalk pile tops (deck underside)
WALK_W = 19.0           # walkway width
PR = 1.7                # boardwalk pile radius
EDGE = G / 2 - 0.15     # walkway end, measured from the tile centre line, on a 1-square tile
PLANK = 2.8             # plank pitch


def deck_h():
    """Deck thickness (stringer band + planks): 4.2 mm resin, 4.6 mm FDM, as in stilts.plank_platform.
    The pin sockets need it: socket plus 45-degree cone tops out 1.0 mm below the deck surface."""
    return fdm_pick(4.2, 4.6)


# ------------------------------------------------------------------ rope and rails
def _rope(a, b, sag, r, step=2.5):
    """Rope from a to b (3D points) hanging in a parabola `sag` mm below the chord at mid-span."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    n = max(4, int(math.ceil(np.linalg.norm(b - a) / step)))
    pts = [a + (b - a) * t - np.array([0.0, 0.0, sag * 4 * t * (1 - t)]) for t in np.linspace(0, 1, n + 1)]
    s = config.seg(12)
    parts = [rod(p, q, r, s) for p, q in zip(pts[:-1], pts[1:])]
    parts += [Manifold.sphere(r, s).translate(tuple(p)) for p in pts[1:-1]]
    return U(parts)


def _rope_rail(posts, h=7.5, sag=1.0):
    """Rope handrail: round posts at the 3D deck points `posts` [(x, y, z), ...], a top rope at
    z + h and a lower rope at z + h / 2 strung between consecutive posts, sagging between them, with
    a lashing collar where each rope meets a post."""
    pr = config.r_haft(0.75)
    rr = config.r_haft(0.45)
    bh = fdm_min(0.8, 1.1)
    parts = []
    for (x, y, z) in posts:
        parts.append(cyl(x, y, z - 0.3, pr, h + 1.4, config.seg(16)))
        parts.append(Manifold.sphere(pr * 1.15, config.seg(16)).translate((x, y, z + h + 1.1)))
        for zr in (z + h, z + h * 0.5):
            parts.append(cyl(x, y, zr - bh / 2, pr + 0.35, bh, config.seg(16)))
    for (xa, ya, za), (xb, yb, zb) in zip(posts[:-1], posts[1:]):
        parts.append(_rope((xa, ya, za + h), (xb, yb, zb + h), sag, rr))
        parts.append(_rope((xa, ya, za + h * 0.5), (xb, yb, zb + h * 0.5), sag * 0.6, rr))
    return U(parts)


# ------------------------------------------------------------------ boardwalk deck
def _deck(rects, rng, z=Z_P, sockets=()):
    """Plank deck made of rectangles [(x0, x1, y0, y1, travel, open_sides), ...] from z to z + deck_h().
    travel ('x' or 'y') is the walking direction; planks run across it, with seams 0.34 mm wide and
    0.3 mm deep on a PLANK pitch. open_sides ({'x0', 'x1', 'y0', 'y1'}) are the rectangle sides on the
    deck's outer edge: seams run out through them, and (resin) plank ends there fall short of the edge
    by up to 0.6 mm. A side not listed joins another rectangle; a seam marks the join. sockets: pile
    positions (x, y) whose locating pins the deck receives. The underside is flat, so the deck prints in
    its assembled orientation without supports. Returns (deck, top_z)."""
    top = z + deck_h()
    gw = 0.34
    slab = U([box(x0, x1, y0, y1, z, top) for (x0, x1, y0, y1, _, _) in rects])
    cuts = []
    for (x0, x1, y0, y1, tr, op) in rects:
        ex = (x0 - (1 if "x0" in op else 0), x1 + (1 if "x1" in op else 0))
        ey = (y0 - (1 if "y0" in op else 0), y1 + (1 if "y1" in op else 0))
        if tr == "y":       # planks along X, seams at y steps
            lo, hi = y0, y1
            seams = list(np.arange(lo + PLANK, hi - 0.5 * PLANK, PLANK))
            joins = [v for v, s in ((y0, "y0"), (y1, "y1")) if s not in op]
            for v in seams + joins:
                cuts.append(box(ex[0], ex[1], v - gw / 2, v + gw / 2, top - 0.3, top + 1))
            ends = [(s, v) for s, v in (("x0", x0), ("x1", x1)) if s in op]
        else:               # planks along Y, seams at x steps
            lo, hi = x0, x1
            seams = list(np.arange(lo + PLANK, hi - 0.5 * PLANK, PLANK))
            joins = [v for v, s in ((x0, "x0"), (x1, "x1")) if s not in op]
            for v in seams + joins:
                cuts.append(box(v - gw / 2, v + gw / 2, ey[0], ey[1], top - 0.3, top + 1))
            ends = [(s, v) for s, v in (("y0", y0), ("y1", y1)) if s in op]
        if config.FDM:
            continue
        edges = [lo] + seams + [hi]
        for a, b in zip(edges[:-1], edges[1:]):     # ragged plank ends on the outer sides
            for s, v in ends:
                dd = float(rng.uniform(0.0, 0.6))
                if dd < 0.15:
                    continue
                sgn = -1 if s.endswith("0") else 1
                c0, c1 = sorted((v - sgn * dd, v + sgn * 1.0))
                if tr == "y":
                    cuts.append(box(c0, c1, a, b, top - 1.2, top + 1))
                else:
                    cuts.append(box(a, b, c0, c1, top - 1.2, top + 1))
    for sx, sy in sockets:
        rs = pin_r() + CLEAR
        hs = PIN_H + SOCKET_EXTRA
        cuts.append(cyl(sx, sy, z - 0.5, rs, hs + 0.5, config.seg(24)))
        cuts.append(cyl(sx, sy, z + hs - 0.01, rs, rs, config.seg(24), r2=0.05))
    return D(slab, cuts), top


def _walk_base(nx, ny, pile_xy, rng, braces=(), deco=(), bank=None):
    """Water base for a boardwalk module: plate, log piles to Z_P with pins and mud footings, transverse
    X braces between the pile pairs in `braces` [((x, y), (x, y)), ...] and decoration."""
    plate = water_plate(nx, ny, rng, piles=[(x, y, PR) for x, y in pile_xy], bank=bank)
    piles = [round_pile(x, y, 0.6, Z_P, PR, rng) for x, y in pile_xy]
    feet = [footing(x, y, WATER, PR, rng) for x, y in pile_xy]
    br = [cross_brace(p, q, 3.6, Z_P - 1.2, PR) for p, q in braces]        # FDM: the lashings stand 0.4 mm into the deck
    hx, hy = nx * G / 2 - 0.05, ny * G / 2 - 0.05
    return U([plate] + piles + feet + br + list(deco)) ^ box(-hx, hx, -hy, hy, -1, 100)


@make_room(("deck", "base"), reach=1.0)
def boardwalk_straight(seed=296):
    """Boardwalk, straight (1x3): a plank walkway running along Y on six log piles in a water base. The
    deck (separate print) seats on locating pins on the pile tops; rope handrails on both sides. Pieces:
    base, deck."""
    rng = np.random.default_rng(seed)
    L = 3 * G / 2 - 0.15
    hw = WALK_W / 2
    pile_xy = [(x, y) for y in (-G, 0.0, G) for x in (-7.0, 7.0)]
    deco = [reeds(-8.5, -14.0, 5, rng, spread=1.2, h=(5.0, 8.0)), reeds(8.0, 13.0, 4, rng, spread=1.2, h=(5.0, 8.0)),
            lily_pad(-9.5, 5.5, 1.8, rng), lily_pad(9.6, -30.0, 1.6, rng), lily_pad(-9.8, 30.5, 1.6, rng)]
    base = _walk_base(1, 3, pile_xy, rng, braces=[((-7.0, y), (7.0, y)) for y in (-G, 0.0, G)], deco=deco)
    deck, top = _deck([(-hw, hw, -L, L, "y", {"x0", "x1", "y0", "y1"})], rng, sockets=pile_xy)
    ys = [-1.25 * G + k * G / 2 for k in range(6)]          # -31.75 ... 31.75
    rails = [_rope_rail([(s * (hw - 1.2), y, top) for y in ys]) for s in (-1, 1)]
    return {"base": base, "deck": U([deck] + rails)}


@make_room(("deck", "base"), reach=1.0)
def boardwalk_corner(seed=2961):
    """Boardwalk, corner (1x1): a square landing on four piles with exits to the south (-Y) and east
    (+X); rope handrail round the two closed sides. Pieces: base, deck."""
    rng = np.random.default_rng(seed)
    hw = WALK_W / 2
    pile_xy = [(x, y) for y in (-6.5, 6.5) for x in (-6.5, 6.5)]
    deco = [lily_pad(9.8, -9.8, 1.6, rng), reeds(-9.0, 9.5, 4, rng, spread=1.0, h=(5.0, 7.5))]
    base = _walk_base(1, 1, pile_xy, rng, braces=[((-6.5, y), (6.5, y)) for y in (-6.5, 6.5)], deco=deco)
    rects = [(-hw, hw, -hw, hw, "y", {"x0", "y1"}),
             (-hw, hw, -EDGE, -hw, "y", {"x0", "x1", "y0"}),
             (hw, EDGE, -hw, hw, "x", {"x1", "y0", "y1"})]
    deck, top = _deck(rects, rng, sockets=pile_xy)
    c = hw - 1.2
    rail = _rope_rail([(-c, -G / 4, top), (-c, c, top), (G / 4, c, top)])
    return {"base": base, "deck": U([deck, rail])}


@make_room(("deck", "base"), reach=1.0)
def boardwalk_t(seed=2962):
    """Boardwalk, T junction (1x1): a square landing on four piles with exits to the west, east and
    south; rope handrail along the closed north side. Pieces: base, deck."""
    rng = np.random.default_rng(seed)
    hw = WALK_W / 2
    pile_xy = [(x, y) for y in (-6.5, 6.5) for x in (-6.5, 6.5)]
    deco = [lily_pad(-9.8, -9.8, 1.6, rng)]
    base = _walk_base(1, 1, pile_xy, rng, braces=[((-6.5, y), (6.5, y)) for y in (-6.5, 6.5)], deco=deco)
    rects = [(-EDGE, -hw, -hw, hw, "x", {"x0", "y0", "y1"}),
             (-hw, hw, -hw, hw, "x", {"y1"}),
             (hw, EDGE, -hw, hw, "x", {"x1", "y0", "y1"}),
             (-hw, hw, -EDGE, -hw, "y", {"x0", "x1", "y0"})]
    deck, top = _deck(rects, rng, sockets=pile_xy)
    c = hw - 1.2
    rail = _rope_rail([(-G / 4, c, top), (G / 4, c, top)])
    return {"base": base, "deck": U([deck, rail])}


def boardwalk_ramp(seed=2963):
    """Boardwalk, ramp (1x2): a plank ramp climbing along +Y from a mud bank at the water's edge to the
    boardwalk deck height at the north tile edge. The planks lie on a packed-earth embankment that ends
    in a crib of stacked logs, so the whole module is one print with no overhangs under the deck.
    The planks rise in shallow steps that give footing; rope handrails on both sides. Pieces: ramp."""
    rng = np.random.default_rng(seed)
    hw = WALK_W / 2
    z_hi = Z_P + deck_h()
    ya, yb = -20.5, G - 0.15
    za = WATER + 1.4
    k = (z_hi - za) / (yb - ya)

    def zs(y):
        return za + (y - ya) * k

    tk = 1.6                                    # plank thickness on the embankment
    plate = water_plate(1, 2, rng)
    # mud bank at the low end (water_plate's bank adds footprint pocks that would sit under the
    # embankment's skin here, so the bank is built from plain lumps)
    bank = [Manifold.sphere(1.0, config.seg(32)).scale((rx, ry, rz)).translate((bx, by, WATER - 0.4))
            for bx, by, rx, ry, rz in ((0.0, -23.0, 12.0, 3.6, 2.4), (-7.0, -21.5, 5.0, 3.0, 2.0), (7.5, -22.0, 4.5, 3.0, 1.9))]
    emb = Manifold.batch_hull([box(-12.4, 12.4, -21.5, 23.2, 0.5, WATER + 0.2),
                               box(-hw - 0.7, hw + 0.7, 22.9, 23.2, 0.5, z_hi - tk + 0.2),
                               box(-hw - 0.7, hw + 0.7, -21.5, -21.2, 0.5, zs(-21.5) - tk + 0.2)])
    lumps = []
    for _ in range(9):
        s = float(rng.choice((-1, 1)))
        y = float(rng.uniform(-17.0, 19.0))
        zt = WATER + (zs(y) - WATER) * 0.45
        lumps.append(Manifold.sphere(1.0, config.seg(24)).scale((rng.uniform(1.6, 2.4), rng.uniform(2.4, 3.6), zt - 0.8))
                     .translate((s * 11.0, y, 0.8)))
    crib = [cyl_x(24.0, zc, 1.2, -11.6, 11.6, config.seg(20)) for zc in np.arange(z_hi - tk - 0.9, WATER, -2.2)]
    crib += [cyl(sx * 11.0, 24.0, 0.6, 1.3, z_hi - tk - 0.6, config.seg(20)) for sx in (-1, 1)]   # crib end posts
    # planks laid in shallow steps (each plank level, 0.5 mm above the one below it): the step risers
    # mark the planks and give footing; sawn seams would leave thin lips on the slope
    edges = list(np.arange(ya, yb - 0.5 * PLANK, PLANK)) + [yb]
    slab = U([box(-hw, hw, y0, y1, zs(y0) - tk, zs(y1)) for y0, y1 in zip(edges[:-1], edges[1:])])
    cleats = []
    ys = [-0.75 * G + j * G / 2 for j in range(4)]   # -19.05 ... 19.05
    rails = [_rope_rail([(s * (hw - 1.2), y, zs(y)) for y in ys]) for s in (-1, 1)]
    deco = [reeds(-8.0, -22.0, 5, rng, z=WATER + 1.2, spread=1.2, h=(5.0, 8.0)),
            reeds(8.5, -21.5, 4, rng, z=WATER + 1.2, spread=1.2, h=(5.0, 8.0))]
    hx, hy = G / 2 - 0.05, G - 0.05
    ramp = U([plate, emb, slab] + bank + lumps + crib + cleats + rails + deco) ^ box(-hx, hx, -hy, hy, 0, 100)
    return {"ramp": ramp}


# ------------------------------------------------------------------ Rope Bridge (#297)
def rope_bridge(seed=297):
    """Rope Bridge (3x1): a sagging plank span between two pile-borne landings, running along X. Each
    landing stands on two braced piles and carries a pair of tall anchor posts; two foot ropes hang
    between the landings and carry the loose planks, and two hand ropes hang from the anchor-post tops,
    tied down to the foot ropes by suspender cords. The landings stop 0.15 mm short of the tile ends at
    boardwalk deck height, so boardwalk segments butt straight onto them. One print. Pieces: bridge."""
    rng = np.random.default_rng(seed)
    hw = WALK_W / 2
    xe = 1.5 * G - 0.15                    # landing outer end
    xl = 29.0                              # landing inner end
    dh = deck_h()
    z_deck = Z_P + dh
    land_piles = [(sx * 34.0, sy * 6.5) for sx in (-1, 1) for sy in (-1, 1)]
    anchors = [(sx * 30.2, sy * 8.6) for sx in (-1, 1) for sy in (-1, 1)]
    ar = 1.4
    z_hand = z_deck + 9.5

    plate = water_plate(3, 1, rng, piles=[(x, y, PR) for x, y in land_piles] + [(x, y, ar) for x, y in anchors],
                        deep=[channel_outline(0.5, 17.0, -G, G, bend=2.5)])      # a channel 1 mm lower under the span
    piles = [round_pile(x, y, 0.6, Z_P + 0.5, PR, rng, pin=False) for x, y in land_piles]
    posts = [round_pile(x, y, 0.6, z_hand + 1.6, ar, rng, pin=False) for x, y in anchors]
    feet = [footing(x, y, WATER, PR, rng) for x, y in land_piles] + [footing(x, y, WATER, ar, rng) for x, y in anchors]
    braces = [cross_brace((sx * 34.0, -6.5), (sx * 34.0, 6.5), 3.6, Z_P - fdm_pick(1.2, 1.6), PR) for sx in (-1, 1)]
    caps = [Manifold.sphere(ar, config.seg(20)).scale((1, 1, 0.6)).translate((x, y, z_hand + 1.6)) for x, y in anchors]
    land_rects = [(sx0, sx1, -hw, hw, "x", {"x0", "x1", "y0", "y1"}) for sx0, sx1 in ((-xe, -xl), (xl, xe))]
    landings, _ = _deck(land_rects, rng)

    # span: loose planks on two sagging foot ropes
    tp = fdm_pick(1.0, 1.2)
    s_deck = 2.6
    xs_end = 29.5

    def zt(x):        # plank top along the span
        return z_deck - s_deck * (1 - (x / xs_end) ** 2)

    rf = config.r_haft(0.55)
    yf = 7.0
    planks = []
    for x in np.arange(-27.55, 27.6, 2.9):
        x = float(x)
        slope = 2 * s_deck * x / xs_end ** 2
        hl = 8.0 + rng.uniform(-0.4, 0.3)
        dy = rng.uniform(-0.3, 0.3)
        pl = box(-1.15, 1.15, -hl + dy, hl + dy, -tp, 0).rotate((0, -math.degrees(math.atan(slope)), float(rng.uniform(-2.5, 2.5))))
        planks.append(pl.translate((x, 0, zt(x))))

    def zf(x):
        return zt(x) - tp - rf + 0.3

    xs = np.linspace(-xs_end, xs_end, 25)
    foot = []
    for sy in (-1, 1):
        pts = [(float(x), sy * yf, zf(float(x))) for x in xs]
        foot += [rod(p, q, rf, config.seg(12)) for p, q in zip(pts[:-1], pts[1:])]
        foot += [Manifold.sphere(rf, config.seg(12)).translate(p) for p in pts[1:-1]]
    # hand ropes from post top to post top, suspender cords down to the foot ropes
    s_hand = 3.2

    def zh(x):
        return z_hand - s_hand * (1 - (x / 30.2) ** 2)

    rh = config.r_haft(0.55)
    hands = [_rope((-30.2, sy * 8.6, z_hand), (30.2, sy * 8.6, z_hand), s_hand, rh) for sy in (-1, 1)]
    rs = config.r_haft(0.4)
    susp = [rod((float(x), sy * 8.6, zh(float(x))), (float(x), sy * yf, zf(float(x))), rs, config.seg(12))
            for x in np.arange(-24.0, 24.1, 6.0) for sy in (-1, 1)]
    ties = []
    for x, y in anchors:
        ties.append(lashing(x, y, z_hand - 0.8, ar))
        ties.append(lashing(x, y, z_deck + 0.3, ar, turns=1))
    deco = [reeds(-12.0, 9.0, 4, rng, spread=1.0, h=(4.0, 6.0)), reeds(15.0, -9.5, 4, rng, spread=1.0, h=(4.0, 6.0)),
            lily_pad(-15.5, -6.0, 2.0, rng), lily_pad(16.0, 6.0, 1.8, rng), lily_pad(-20.0, 3.0, 1.6, rng)]
    hx, hy = 1.5 * G - 0.05, G / 2 - 0.05
    bridge = U([plate, landings] + piles + posts + feet + braces + caps + planks + foot + hands + susp + ties + deco) \
        ^ box(-hx, hx, -hy, hy, -1, 100)
    return {"bridge": engrave_key(bridge, "swamp_rope_bridge", 3 * G, G)}


# ------------------------------------------------------------------ Fishing Platform (#299)
def _trap(x, y, z, L, r_mouth, r_tail, heading=None):
    """Wicker fish trap: a long cone with wicker hoops and lengthwise ribs, tied off at the narrow end.
    heading=None: standing on its mouth with its base at z (solid). heading (degrees): lying with its
    axis along that plan direction at height z, mouth at (x, y), with the entrance funnel open."""
    s = config.seg(24)
    body = cyl(0, 0, 0, r_mouth, L, s, r2=r_tail)
    tie = cyl(0, 0, L - 0.1, r_tail * 0.55, 1.3, config.seg(12))
    bh = fdm_min(0.6, 1.6)
    rings = []
    for zz in np.linspace(0.5, L - 1.6, 4):
        rr = r_mouth + (r_tail - r_mouth) * zz / L
        rings.append(cyl(0, 0, zz, rr + 0.3, bh, s, r2=rr + 0.3 + (r_tail - r_mouth) * bh / L))
    ribs = []
    for k in range(0 if config.FDM else 8):   # FDM: hoops only (ribs this fine leave thin lips)
        a = 2 * math.pi * (k + 0.5) / 8
        c, sn = math.cos(a), math.sin(a)
        ribs.append(rod((r_mouth * c, r_mouth * sn, 0.0), ((r_tail + 0.05) * c, (r_tail + 0.05) * sn, L - 0.3),
                        config.r_haft(0.3), config.seg(8)))
    m = U([body, tie] + rings + ribs)
    if heading is None:
        return m.translate((x, y, z))
    wall = fdm_pick(0.8, 1.2)
    m = D(m, [cyl(0, 0, -0.5, r_mouth - wall, L * 0.45 + 0.5, s, r2=0.7)])
    return m.rotate((0, 90, 0)).rotate((0, 0, heading)).translate((x, y, z))


def _net(x0, x1, y, z0, z1):
    """Fishing net hanging flat in the XZ plane at y: a cord panel with square meshes."""
    t = fdm_min(0.8, 1.1)
    cord = fdm_pick(0.7, 1.1)
    hole = fdm_pick(1.3, 1.6)
    p = cord + hole
    holes = [box(xa, xa + hole, y - 1, y + 1, za, za + hole)
             for xa in np.arange(x0 + cord, x1 - hole - cord + 1e-6, p)
             for za in np.arange(z0 + cord + 2.0, z1 - hole - cord + 1e-6, p)]
    return D(box(x0, x1, y - t / 2, y + t / 2, z0, z1), holes)


def _a_frame(L, hw, rng, pitch=60.0, t=None):
    """A-frame reed shelter, ridge along Y, floor at z = 0, centred on the origin: two thatched slabs at
    `pitch` degrees (grooved in rows), a ridge pole, crossed gable poles at the open front (-Y) and a
    woven back wall (stakes and withies) at +Y. The slab undersides are at `pitch`, so the shelter
    prints without supports."""
    t = fdm_pick(1.6, 2.0) if t is None else t
    p = math.radians(pitch)
    tn = math.tan(p)
    H = hw * tn
    dt = t / math.sin(p)
    hi = hw - dt
    outer = [(-hw, 0.0), (hw, 0.0), (0.0, H)]
    inner = [(-hi - 1 / tn, -1.0), (hi + 1 / tn, -1.0), (0.0, hi * tn)]
    slabs = prism(outer, -L / 2, L / 2) - prism(inner, -L / 2 - 1, L / 2 + 1)
    grooves = []
    sl = hw / math.cos(p)
    for side in (-1, 1):
        d = np.array([-side * math.cos(p), math.sin(p)])
        n = np.array([side * math.sin(p), math.cos(p)])
        e0 = np.array([side * hw, 0.0])
        for s_ in np.arange(2.0, sl - 2.0, 2.4):
            P = e0 + s_ * d
            q = [P - 0.17 * d - 0.3 * n, P + 0.17 * d - 0.3 * n, P + 0.17 * d + n, P - 0.17 * d + n]
            grooves.append(prism([tuple(v) for v in q], -L / 2 - 1, L / 2 + 1))
    slabs = D(slabs, grooves)
    back = prism(inner, L / 2 - 1.4, L / 2)
    rs = config.r_haft(0.5)
    stakes, withies = [], []
    for a in np.arange(-hi + 1.2, hi - 1.1, 1.8):
        h = (hw - abs(a)) * tn - 1.4
        stakes.append(cyl(L / 2 + 0.2, a, -0.1, rs, h + 0.1, config.seg(12)).rotate((0, 0, 0)))
    for zw in np.arange(1.6, hi * tn - 2.0, 2.2):
        wz = hw - zw / tn - 0.9
        withies.append(rod((L / 2 + 0.55, -wz, zw), (L / 2 + 0.55, wz, zw), rs, config.seg(12)))
    ridge = cyl_x(0.0, H - 0.5, 1.0, -L / 2 - 1.5, L / 2 + 1.5, config.seg(16))
    cross = []
    for side in (-1, 1):
        nrm = np.array([side * math.sin(p), math.cos(p)]) * 0.6
        lo = np.array([side * (hw - 6.0 / tn), 6.0]) + nrm
        top = np.array([-side * 2.5 / tn, H + 2.5]) + nrm
        cross.append(rod((-L / 2 - 0.4, lo[0], lo[1]), (-L / 2 - 0.4, top[0], top[1]), config.r_haft(0.75), config.seg(12)))
    return U([slabs, back, ridge] + stakes + withies + cross).rotate((0, 0, 90))


def _coil(x, y, z, r_out, turns=3):
    """Coiled rope on the deck: stacked rings, each a little smaller."""
    rr = fdm_pick(0.55, 0.6)
    parts = []
    for k in range(turns):
        ro = r_out - k * 0.5
        zz = z + k * (2 * rr - 0.25)
        parts.append(cyl(x, y, zz, ro, 2 * rr, config.seg(32)) - cyl(x, y, zz - 1, ro - 2 * rr - 0.2, 2 * rr + 2, config.seg(32)))
    return U(parts)


def _basket(x, y, z, r0, r1, h, fish=0, rng=None):
    """Open wicker basket on the deck, optionally heaped with `fish` small fish."""
    bt = fdm_pick(0.9, 1.3)
    b = cyl(x, y, z, r0, h, config.seg(24), r2=r1) - cyl(x, y, z + 1.0, r0 - bt, h, config.seg(24), r2=r1 - bt)
    parts = [b]
    for k in range(fish):
        a = float(rng.uniform(0, 360))
        fx, fy = x + rng.uniform(-0.6, 0.6), y + rng.uniform(-0.6, 0.6)
        parts.append(Manifold.sphere(1.0, config.seg(16)).scale((r1 * 0.75, fdm_pick(0.75, 0.9), fdm_pick(0.6, 0.9))).rotate((0, 0, a))
                     .translate((fx, fy, z + h - 1.0 + 0.4 * k)))
    return U(parts)


def fishing_platform(seed=299):
    """Fishing Platform (2x2): a plank platform on six braced log piles over open water. The platform
    (separate print) carries a small A-frame reed shelter with a woven back wall and a coil of rope, a
    basket and a jar inside; a drying rack with a hanging net piled on the deck; three upright wicker fish
    traps; a basket of fish; a fishing pole; and a pole handrail on the side and back. In the water (base
    print) a stake-and-wattle weir funnels fish into a wicker trap lying half-submerged; a pole ladder
    climbs from the water to the open front; a punt is moored alongside and a mud bank with reeds fills
    the back corner. Pieces: base, platform."""
    rng = np.random.default_rng(seed)
    pw, pd, pcx, pcy = 34.0, 30.0, -5.0, 3.0
    z_p = 10.0
    pr = 1.9
    xs_p, ys_p = (-19.0, -5.0, 9.0), (-9.0, 15.0)
    pile_xy = [(x, y) for y in ys_p for x in xs_p]
    y_front = pcy - pd / 2

    # ---- base: water, piles, braces, ladder, weir and trap, punt, bank
    plate = water_plate(2, 2, rng, piles=[(x, y, pr) for x, y in pile_xy], bank=(19.0, 19.5, 6.0, 5.0))
    piles = [round_pile(x, y, 0.6, z_p, pr, rng) for x, y in pile_xy]
    feet = [footing(x, y, WATER, pr, rng) for x, y in pile_xy]
    braces = []
    for y in ys_p:
        for xa, xb in zip(xs_p[:-1], xs_p[1:]):
            braces.append(cross_brace((xa, y), (xb, y), 4.4, z_p - 3.0, pr))
    for x in (xs_p[0], xs_p[-1]):
        braces.append(cross_brace((x, ys_p[0]), (x, ys_p[1]), 4.4, z_p - 3.0, pr, lash=False))
    lad_x = -17.0
    lad = ladder((lad_x, y_front - 5.0, WATER - 0.5), (lad_x, y_front - 1.5, z_p + 4.6), 7.0, rungs=5)
    mouth = (-2.0, -19.2)
    trap = _trap(mouth[0], mouth[1], WATER, 9.0, 2.4, 1.0, heading=0.0)
    weir = []
    rk = config.r_haft(0.55)
    rw = config.r_haft(0.45)
    for (ax, ay), (bx, by) in (((-18.0, -23.0), (mouth[0] - 0.6, mouth[1] - 2.2)), ((-11.0, -14.0), (mouth[0] - 0.6, mouth[1] + 2.2))):
        a, b = np.array([ax, ay]), np.array([bx, by])
        n = max(2, int(math.ceil(np.linalg.norm(b - a) / 2.5)))
        for k in range(n + 1):
            q = a + (b - a) * k / n
            weir.append(cyl(q[0], q[1], WATER - 0.5, rk, rng.uniform(5.0, 6.2), config.seg(12)))
        for zw in (1.2, 2.6, 4.0):
            weir.append(rod((ax, ay, WATER + zw), (bx, by, WATER + zw), rw, config.seg(12)))
    # the punt is resin-only: at the FDM 1.2 mm hull wall its raked ends sample thin
    boat = punt(18.5, 2.0, WATER - 0.9, L=18.0, W=7.0, rot=90.0)
    deco = [reeds(19.5, 19.5, 8, rng, z=WATER + 1.5, spread=1.8), reeds(-19.5, 19.5, 5, rng, spread=1.5, h=(6.0, 9.0)),
            reeds(19.5, -19.5, 5, rng, spread=1.5, h=(6.0, 9.0)),
            lily_pad(12.0, -21.0, 2.0, rng), lily_pad(-22.5, -5.0, 1.8, rng), lily_pad(-8.0, 21.0, 2.2, rng),
            lily_pad(4.0, -10.0, 1.8, rng)]
    hx, hy = G - 0.05, G - 0.05
    base = U([plate] + piles + feet + braces + [lad, trap] + ([] if config.FDM else [boat]) + weir + deco) ^ box(-hx, hx, -hy, hy, 0, 100)

    # ---- platform: deck, shelter, rack and net, traps, props, rail
    plat, z_top = plank_platform(pw, pd, z_p, rng, joist_ys=tuple(y - pcy for y in ys_p), sockets=pile_xy, cx=pcx, cy=pcy)
    zt = z_top - 0.1
    sx, sy = -12.5, 9.0
    shelter = _a_frame(15.0, 9.0, rng).translate((sx, sy, zt))
    inside = [_coil(sx + 0.5, sy - 2.5, zt, 2.6), _basket(sx - 2.0, sy + 4.0, zt, 2.0, 2.5, 3.6),
              _jar(sx + 2.0, sy + 4.5, zt, 1.5, 4.2)]
    # drying rack with a net hanging from the pole and piled on the deck
    rx0, rx1, ry = -2.0, 8.0, -7.5
    pr_r = config.r_haft(0.8)
    rack = [cyl(x, ry, zt, pr_r, 17.0, config.seg(16)) for x in (rx0, rx1)]
    rack.append(rod((rx0 - 0.8, ry, zt + 16.0), (rx1 + 0.8, ry, zt + 16.0), config.r_haft(0.7), config.seg(16)))
    net = _net(rx0 + 1.2, rx1 - 1.2, ry, zt, zt + 15.6)
    heap = [Manifold.sphere(1.0, config.seg(24)).scale((rng.uniform(2.0, 3.0), 1.8, 1.0)).translate((x, ry - 0.4, zt))
            for x in np.arange(rx0 + 2.0, rx1 - 1.0, 2.6)]
    floats = [Manifold.sphere(0.9, config.seg(16)).scale((1, 1, 0.8)).translate((x, ry, zt + 14.6))
              for x in np.arange(rx0 + 2.4, rx1 - 1.5, 2.4)]
    traps = [_trap(7.5, 14.3, zt, 8.5, 2.2, 0.9), _trap(3.2, 14.6, zt, 7.5, 2.0, 0.85), _trap(8.4, 9.6, zt, 7.0, 1.9, 0.8)]
    props = [_basket(-6.5, -8.0, zt, 2.2, 2.8, 3.4, fish=3, rng=rng), _jar(-9.5, -9.0, zt, 1.6, 4.4),
             rod((-2.0, 1.6, zt), (-5.8, 0.6, zt + 14.0), config.r_haft(0.5), config.seg(12))]
    rail = handrail([(pcx + pw / 2 - 0.8, y_front + 0.8), (pcx + pw / 2 - 0.8, pcy + pd / 2 - 0.8), (-1.0, pcy + pd / 2 - 0.8)],
                    z_top, h=8.0)
    platform = U([plat, shelter, rail] + inside + rack + [net] + heap + floats + traps + props)
    return {"base": base, "platform": platform}


WALKS = {
    "swamp_boardwalk": ("Boardwalk (straight)", (1, 3), boardwalk_straight),
    "swamp_boardwalk_corner": ("Boardwalk (corner)", (1, 1), boardwalk_corner),
    "swamp_boardwalk_t": ("Boardwalk (T junction)", (1, 1), boardwalk_t),
    "swamp_boardwalk_ramp": ("Boardwalk (ramp)", (1, 2), boardwalk_ramp),
    "swamp_rope_bridge": ("Rope Bridge", (3, 1), rope_bridge),
    "swamp_fishing_platform": ("Fishing Platform", (2, 2), fishing_platform),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/swamp_walks.py",
#  "items": [
#   {"id": "village:swamp_boardwalk", "name": "Boardwalk (straight)", "kind": "building", "grid_w": 1, "grid_h": 3, "preview": "dnd-minis/previews/village/swamp_boardwalk.jpg", "function": "boardwalk_straight",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}},
#   {"id": "village:swamp_boardwalk_corner", "name": "Boardwalk (corner)", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/swamp_boardwalk_corner.jpg", "function": "boardwalk_corner",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}},
#   {"id": "village:swamp_boardwalk_ramp", "name": "Boardwalk (ramp)", "kind": "building", "grid_w": 1, "grid_h": 2, "preview": "dnd-minis/previews/village/swamp_boardwalk_ramp.jpg", "function": "boardwalk_ramp",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}},
#   {"id": "village:swamp_boardwalk_t", "name": "Boardwalk (T junction)", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/swamp_boardwalk_t.jpg", "function": "boardwalk_t",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}},
#   {"id": "village:swamp_fishing_platform", "name": "Fishing Platform", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/swamp_fishing_platform.jpg", "function": "fishing_platform",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}},
#   {"id": "village:swamp_rope_bridge", "name": "Rope Bridge", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/swamp_rope_bridge.jpg", "function": "rope_bridge",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}}
#  ]}
# ///
