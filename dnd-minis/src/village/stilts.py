"""Stilt and pile kit (#140): round log piles and squared stilts with locating pins, mud footings,
cross bracing with lashings, removable plank platforms with joists and pin sockets, plank
walkways, ladders and handrails. Used by the Swamp Stilt Village (#293) and intended for the
Coastal, Forest and Arctic sets.

Print model: the piles stand in the base plate (same print as the plate). A platform is a separate
print that rests flat on the build plate in its assembled orientation and seats on the pile tops:
each pile top carries a pin (radius `pin_r()`, height PIN_H) that drops into a socket in the
platform underside. Sockets have 45-degree conical tops, so they print without supports.
Units mm, Z up, front = -Y.
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import CLEAR, D, U, box, cyl, rod

PIN_H = 1.6        # pin height above the pile top
SOCKET_EXTRA = 0.3  # socket depth beyond the pin


def pin_r():
    """Locating-pin radius: 1.0 mm resin, 1.2 mm FDM."""
    return fdm_pick(1.0, 1.2)


def _pin(x, y, z1):
    pr = pin_r()
    return cyl(x, y, z1 - 0.1, pr, PIN_H + 0.1, config.seg(24), r2=pr - 0.25)


def round_pile(x, y, z0, z1, r, rng, pin=True):
    """Round log pile from z0 (bury the foot in the base plate) to its sawn top at z1, tapering
    from 1.08 r at the foot to r at the top. Resin builds get bark detail as lengthwise axe flats and
    shallow horizontal ring cracks, plus a sawn check across the top (narrow vertical grooves are
    avoided: their lips measure thin across the log). pin: add a locating pin on the top."""
    s = config.seg(28)
    log = cyl(x, y, z0, r * 1.08, z1 - z0, s, r2=r)
    cuts = []
    if not config.FDM:
        for a in rng.uniform(0, 360, 4):
            za = z0 + rng.uniform(1.0, 4.0)
            zb = min(z1 - 0.8, za + rng.uniform(4.0, 8.0))
            cuts.append(box(r * 1.08 - 0.3, r + 2.0, -r * 2, r * 2, za, zb).rotate((0, 0, float(a))).translate((x, y, 0)))
        for _ in range(3):
            zc = rng.uniform(z0 + 3.0, z1 - 2.0)
            cuts.append(cyl(x, y, zc, r * 1.2, 0.35, s) - cyl(x, y, zc - 1, r * 1.08 - 0.3, 3, s))
        a = float(rng.uniform(0, 180))
        cuts.append(box(-r * 0.7, r * 0.7, -0.17, 0.17, z1 - 0.3, z1 + 1).rotate((0, 0, a)).translate((x, y, 0)))
    out = D(log, cuts)
    return U([out, _pin(x, y, z1)]) if pin else out


def square_stilt(x, y, z0, z1, s, rng, pin=True, rot=0.0):
    """Squared timber stilt of side s from z0 to z1, with chamfered vertical edges and (resin) adze
    marks. rot: rotation about Z in degrees. pin: locating pin on the top."""
    sq = box(-s / 2, s / 2, -s / 2, s / 2, z0, z1)
    h = s / 2 * math.sqrt(2) - 0.45
    sq = sq ^ box(-h, h, -h, h, z0 - 1, z1 + 1).rotate((0, 0, 45))
    marks = []
    if not config.FDM:
        for _ in range(5):
            z = rng.uniform(z0 + 2, z1 - 2)
            side = int(rng.integers(4))
            marks.append(box(s / 2 - 0.2, s / 2 + 1, -s / 2 + 0.5, s / 2 - 0.5, z, z + 1.2).rotate((0, 0, 90 * side)))
    out = D(sq, marks).rotate((0, 0, rot)).translate((x, y, 0))
    return U([out, _pin(x, y, z1)]) if pin else out


def footing(x, y, z, r, rng, kind="mud"):
    """Collar where a pile enters the base plate at height z: a lumpy mud mound ('mud') or a ring of
    packed stones ('stone'), r = pile radius."""
    if kind == "stone":
        st = []
        n = 7
        for k in range(n):
            a = 2 * math.pi * (k + rng.uniform(-0.2, 0.2)) / n
            rr = rng.uniform(0.9, 1.3)
            st.append(Manifold.sphere(1.0, config.seg(16)).scale((rr * 1.3, rr, rr * 0.8))
                      .rotate((0, 0, math.degrees(a))).translate((x + (r + 0.9) * math.cos(a), y + (r + 0.9) * math.sin(a), z)))
        return U(st)
    mound = cyl(x, y, z - 0.4, r + 2.0, 1.5, config.seg(32), r2=r + 0.3)
    lumps = [Manifold.sphere(1.0, config.seg(16)).scale((rng.uniform(0.9, 1.4), rng.uniform(0.8, 1.2), 0.6))
             .translate((x + (r + 1.0) * math.cos(a), y + (r + 1.0) * math.sin(a), z + 0.1))
             for a in rng.uniform(0, 2 * math.pi, 4)]
    return U([mound] + lumps)


def lashing(x, y, z, r, turns=2):
    """Rope lashing round a pile of radius r at height z: `turns` bands 0.45 mm proud."""
    bh = fdm_min(0.8, 1.1)
    return U([cyl(x, y, z + k * (bh + 0.25), r + 0.45, bh, config.seg(32)) for k in range(turns)])


def cross_brace(p, q, z_lo, z_hi, r_pile, rng=None, lash=True):
    """X bracing between two piles at plan points p and q (pile radius r_pile): two pole braces
    crossing between z_lo and z_hi. They run on the pile axes (an off-axis brace leaves a thin grazing
    wedge against the pile), with lashings where they meet the piles."""
    p, q = np.asarray(p, float), np.asarray(q, float)
    t = (q - p) / np.linalg.norm(q - p)
    n = np.zeros(2)
    rb = config.r_haft(0.6)
    a0, a1 = p + n, q + n
    parts = [rod((a0[0], a0[1], z_lo), (a1[0], a1[1], z_hi), rb),
             rod((a0[0], a0[1], z_hi), (a1[0], a1[1], z_lo), rb)]
    if lash:
        for c in (p, q):
            for z in (z_lo, z_hi):
                parts.append(lashing(c[0], c[1], z - 0.8, r_pile * 1.04))
    return U(parts)


def plank_platform(w, d, z, rng, joist_ys, sockets=(), plank=3.0, cx=0.0, cy=0.0, joist_w=2.4, ragged=True):
    """Removable plank platform, w (X) by d (Y), underside at height z, centred on (cx, cy).
    Joists run along X at the given y offsets (relative to the centre); their ends stand 0.8 mm
    proud of the side faces. Deck planks run along Y with seams and staggered butt joints and,
    with ragged=True, uneven plank ends on the front and back edges. sockets: (x, y) pile positions
    (absolute) that receive the locating pins. The underside is flat, so the platform prints in its
    assembled orientation without supports.
    Returns (platform, top_z)."""
    jh = fdm_pick(2.4, 2.8)          # joist band
    dh = 1.8                         # deck
    top = z + jh + dh
    x0, x1, y0, y1 = cx - w / 2, cx + w / 2, cy - d / 2, cy + d / 2
    slab = box(x0, x1, y0, y1, z, top)
    adds, cuts = [], []
    for jy in joist_ys:  # joist ends proud of the sides, and a seam line marking the deck layer
        for s in (-1, 1):
            xe = x1 if s > 0 else x0
            pj = fdm_min(0.8, 1.2)
            adds.append(box(min(xe, xe + s * pj), max(xe, xe + s * pj), cy + jy - joist_w / 2, cy + jy + joist_w / 2, z, z + jh))
    for s in (-1, 1):
        xe = x1 if s > 0 else x0
        cuts.append(box(xe - 0.3, xe + 0.3, y0 - 1, y1 + 1, z + jh - 0.17, z + jh + 0.17))
    gw = 0.34
    xs = np.arange(x0 + plank, x1 - 0.5, plank)
    for x in xs:   # plank seams along Y
        cuts.append(box(x - gw / 2, x + gw / 2, y0 - 1, y1 + 1, top - 0.3, top + 1))
    edges = [x0] + list(xs) + [x1]
    for xa, xb in zip(edges[:-1], edges[1:]):  # one staggered butt joint per plank
        yb = rng.uniform(y0 + 0.3 * d, y1 - 0.3 * d)
        cuts.append(box(xa, xb, yb - gw / 2, yb + gw / 2, top - 0.3, top + 1))
        if ragged and not config.FDM:
            d0, d1 = rng.uniform(0.0, 0.6, 2)   # how far each plank end falls short of the edge
            if d0 > 0.15:
                cuts.append(box(xa, xb, y0 - 1, y0 + d0, z + jh + 0.01, top + 1))
            if d1 > 0.15:
                cuts.append(box(xa, xb, y1 - d1, y1 + 1, z + jh + 0.01, top + 1))
    for sx, sy in sockets:
        rs = pin_r() + CLEAR
        hs = PIN_H + SOCKET_EXTRA
        cuts.append(cyl(sx, sy, z - 0.5, rs, hs + 0.5, config.seg(24)))
        cuts.append(cyl(sx, sy, z + hs - 0.01, rs, rs, config.seg(24), r2=0.05))  # 45-degree conical top
    return D(U([slab] + adds), cuts), top


def plank_walkway(length, width, z, rng, along="x", cx=0.0, cy=0.0):
    """Walkway segment: planks laid across the walk on two stringers (the joists of a narrow
    plank_platform). along: 'x' or 'y' direction of travel. Returns (walkway, top_z)."""
    if along == "x":
        m, top = plank_platform(width, length, z, rng, joist_ys=(-length / 2 + 1.2, length / 2 - 1.2), plank=2.8)
        m = m.rotate((0, 0, 90))
    else:
        m, top = plank_platform(width, length, z, rng, joist_ys=(-length / 2 + 1.2, length / 2 - 1.2), plank=2.8)
    return m.translate((cx, cy, 0)), top


def ladder(p0, p1, width, rungs=5, r_rail=0.65, r_rung=0.5, extend=2.5):
    """Pole ladder from foot centre p0 to top centre p1 (3D points). Rails stand width apart
    (perpendicular to the ladder in plan) and run `extend` mm past p1 as handholds."""
    p0, p1 = np.asarray(p0, float), np.asarray(p1, float)
    ax = p1 - p0
    L = float(np.linalg.norm(ax))
    u = ax / L
    side = np.cross(u, [0.0, 0.0, 1.0])
    if np.linalg.norm(side) < 1e-6:
        side = np.array([1.0, 0, 0])
    side = side / np.linalg.norm(side) * (width / 2)
    rr, rg = config.r_haft(r_rail), config.r_haft(r_rung)
    top = p1 + u * extend
    parts = [rod(p0 - side, top - side, rr), rod(p0 + side, top + side, rr)]
    for k in range(1, rungs + 1):
        c = p0 + ax * (k / (rungs + 1))
        parts.append(rod(c - side * 1.05, c + side * 1.05, rg))
    return U(parts)


def handrail(pts, z0, h=8.0, post_r=0.7, rail_r=0.55, spacing=7.0, mid=True):
    """Pole handrail along a plan polyline pts [(x, y), ...] standing on a deck at height z0: posts at
    every vertex and at most `spacing` apart, a top rail at z0 + h and (mid=True) a mid rail."""
    pts = [np.asarray(p, float) for p in pts]
    pr, rr = config.r_haft(post_r), config.r_haft(rail_r)
    parts, posts = [], []
    for a, b in zip(pts[:-1], pts[1:]):
        n = max(1, int(math.ceil(np.linalg.norm(b - a) / spacing)))
        posts += [a + (b - a) * k / n for k in range(n)]
    posts.append(pts[-1])
    for p in posts:
        parts.append(cyl(p[0], p[1], z0 - 0.3, pr, h + 0.3 + rr, config.seg(16)))
    for a, b in zip(pts[:-1], pts[1:]):
        parts.append(rod((a[0], a[1], z0 + h), (b[0], b[1], z0 + h), rr))
        if mid:
            parts.append(rod((a[0], a[1], z0 + h * 0.5), (b[0], b[1], z0 + h * 0.5), rr))
    return U(parts)
