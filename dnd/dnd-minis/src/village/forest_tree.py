"""Forest Treetop Village (#314): the modular tree system.

- Great Tree Trunk (#315, `forest_great_trunk`, 2x2): a stack of barked trunk modules. Pieces:
    base    - moss plate with buttress roots, toadstools and stones; a flared trunk foot rising one
              module (SEC = 36 mm) above the plate, so its top joint is at Z_BASE = 38 mm.
    section - one stackable trunk module, SEC tall: a keyed socket underneath, a keyed spigot on top.
              Print as many as wanted; every one is identical.
    crown   - the top cap: a keyed socket underneath, the trunk tapering into five leafy limbs.
  Every trunk module carries one full turn of a spiral stair (ten treads, 36 degrees and 3.6 mm
  apart, each on a 45-degree bracket), so the stair runs on unbroken across the joints, and a raised
  bark collar just under its top joint. The joints sit at set heights (38, 74, 110 ... mm) and are the
  platform sockets: a spigot of radius RJ with one key tab on the +Y side, which fits the trunk
  module above, the crown, or a platform piece in the one orientation that keeps the stair continuous.
- Treetop Platform House (#316, `forest_platform_house`, 3x3): a round plank platform that plugs onto
  any trunk joint, with a round living-wood house on it. Pieces:
    platform - deck (keyed socket under the trunk axis), the trunk rising through the house two
               modules (72 mm) to another spigot, so trunk modules and the crown stack above the roof;
               a hatch in the floor over the top stair tread; curved walls with living-wood ribs.
    roof     - an oblique cone of overlapping leaf shingles from the eave ring to a collar round the
               trunk; lifts off over the trunk (lift any modules above the roof first).
  The trunk stands TP = 15 mm behind the platform centre, so the floor in front of it clears a 25 mm
  circle. Bridge connector sockets: three pin pairs in the deck rim, at the front and on both sides.
- Sky Bridge (#318, `forest_sky_bridge`, 3x1): a sagging rope-and-plank span between two plank
  connector plates. Each plate has two pins underneath that drop into one connector pin pair of a
  platform deck; the span leaves the deck edge, so two platform houses whose connectors face each other
  stand 135 mm apart (centre to centre) when bridged. Vine handrails with leaves, suspender vines and
  four lanterns on the end posts.

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.vkit import CLEAR, G, T, D, U, bevel_plate, box, cyl, cyl_y, rod
from village.stilts import PIN_H, SOCKET_EXTRA, pin_r
from village.swamp_walks import _rope
from village.forest_small import PH, _bark_trunk, _chain, _leaf_spray, _roots, toadstool

SEC = 36.0                 # trunk module height
RT = 9.0                   # trunk radius (bark ridges stand 0.4 mm proud of it)
Z_BASE = PH + SEC          # base trunk top joint
RJ = 5.0                   # joint spigot radius
HJ = 3.0                   # joint spigot height
STEP_A0 = -144.0           # angle of the lowest tread of every module (degrees, about the trunk axis)
STEP_DA = 36.0
STEP_RISE = SEC / 10
TR_IN, TR_OUT = RT - 0.8, RT + 7.0
TREAD_W = 6.4

FT = 3.0                   # platform floor thickness
TP = (0.0, 15.0)           # trunk axis on the platform
HC = (0.0, 4.0)            # house wall centre on the platform
RW = 28.0                  # house wall outer radius
R_DECK = 37.8              # platform deck radius
CONN = 33.0                # connector pin pair distance from the platform centre (side pairs on y = HC[1])
PIN_OFF = 6.0              # connector pin offset either side of the bridge axis
BX_PIN = 34.5              # connector pins on the bridge, from the bridge centre


# ------------------------------------------------------------------ shared helpers
def _plate(h, rng, keep_out=(), n_tuft=40, n_leaf=26):
    """Square moss plate of half-width h with a 45-degree top bevel, moss tufts and (resin) leaf litter.
    keep_out: [(x, y, r)] discs left clear."""
    plate = bevel_plate(-h, h, -h, h, PH, 0.6)

    def free(x, y, r):
        return all(math.hypot(x - a, y - b) > c + r for a, b, c in keep_out) and abs(x) < h - r - 0.8 \
            and abs(y) < h - r - 0.8

    tufts, leaves = [], []
    for _ in range(400):
        x, y = rng.uniform(-h, h, 2)
        r = float(rng.uniform(1.0, 2.2))
        if free(x, y, r):
            tufts.append(Manifold.sphere(r, config.seg(16)).scale((1.0, 1.0, 0.45)).translate((x, y, PH - 0.1)))
        if len(tufts) >= n_tuft:
            break
    if not config.FDM:
        for _ in range(400):
            x, y = rng.uniform(-h, h, 2)
            if free(x, y, 1.6):
                a = float(rng.uniform(0, 180))
                leaves.append(Manifold.sphere(1.0, config.seg(16)).scale((1.6, 0.8, 0.35))
                              .rotate((0, 0, a)).translate((x, y, PH - 0.05)))
            if len(leaves) >= n_leaf:
                break
    return U([plate] + tufts + leaves)


def leaf_plate(R, p, L, W, t):
    """Flat elliptic leaf plate L x W (half-axes) and t thick, with square edges, laid in the frame whose
    columns R are (length, width, normal), centred on point p (half sunk when p is on a surface)."""
    lf = Manifold.cylinder(t, 1.0, 1.0, config.seg(16)).scale((L, W, 1.0)).translate((0, 0, -t / 2))
    return lf.transform(np.hstack([R, np.asarray(p, float).reshape(3, 1)]))


def _frame(a_deg, el_deg):
    """Frame (length, width, normal) for a leaf pointing at azimuth a, tilted up by el degrees."""
    a, e = math.radians(a_deg), math.radians(el_deg)
    d = np.array([math.cos(e) * math.cos(a), math.cos(e) * math.sin(a), math.sin(e)])
    u = np.array([-math.sin(a), math.cos(a), 0.0])
    return np.column_stack([d, u, np.cross(d, u)])


def spigot(x, y, z):
    """Keyed joint spigot standing on a trunk top at height z: a round boss (chamfered top) with one key
    tab on the +Y side."""
    s = config.seg(48)
    boss = U([cyl(x, y, z - 0.1, RJ, HJ - 0.5 + 0.1, s), cyl(x, y, z + HJ - 0.5, RJ, 0.5, s, r2=RJ - 0.5)])
    key = box(x - 1.2, x + 1.2, y + RJ - 1.5, y + RJ + 2.0, z - 0.1, z + HJ - 0.6)
    return U([boss, key])


def socket_cut(x, y, z):
    """Keyed socket opening downward from height z, matching `spigot` with CLEAR per side; the bore and
    the key slot have 45-degree roofs, so the piece prints upright without supports."""
    s = config.seg(48)
    rs, hs = RJ + CLEAR, HJ + 0.3
    w = 1.2 + CLEAR
    y0, y1 = y + RJ - 2.0, y + RJ + 2.0 + CLEAR
    slot = Manifold.batch_hull([box(x - w, x + w, y0, y1, z - 0.5, z + hs),
                                box(x - 0.05, x + 0.05, y0, y1, z + hs, z + hs + w - 0.05)])
    return U([cyl(x, y, z - 0.5, rs, hs + 0.5, s), cyl(x, y, z + hs - 0.01, rs, rs, s, r2=0.05), slot])


def _tread(x, y, zt, ang, rng):
    """Stair tread with its top at zt, at angle ang (degrees) round the trunk axis (x, y): a plank slab
    from inside the bark out to TR_OUT on a bracket whose underside rises at 46 degrees to the trunk."""
    t = fdm_pick(1.4, 1.6)
    hw = TREAD_W / 2
    slab = box(TR_IN, TR_OUT, -hw, hw, zt - t, zt)
    root = box(TR_IN, TR_IN + 0.5, -hw * 0.8, hw * 0.8, zt - t - 7.6, zt - t)
    nose = cyl_y(TR_OUT - 0.4, zt - t / 2, t / 2, -hw, hw, config.seg(16))
    m = U([Manifold.batch_hull([slab, root]), nose])
    return m.rotate((0, 0, ang + float(rng.uniform(-2.0, 2.0)))).translate((x, y, 0))


def stair(x, y, zb, rng, z_clip):
    """One module of spiral stair round the trunk axis (x, y) whose module starts at zb: ten treads,
    tops at zb + 1.8 + 3.6 k, angles STEP_A0 + 36 k. Clipped below z_clip."""
    treads = [_tread(x, y, zb + STEP_RISE * (k + 0.5), STEP_A0 + STEP_DA * k, rng) for k in range(10)]
    return U(treads) ^ box(x - 30, x + 30, y - 30, y + 30, z_clip, zb + SEC + 20)


def _knot(x, y, z, a, rng, r=RT):
    """Bark knot: a swelling with a sunken heart, on the trunk surface at angle a (degrees)."""
    c, s = math.cos(math.radians(a)), math.sin(math.radians(a))
    k = float(rng.uniform(1.1, 1.5))
    sw = Manifold.sphere(1.0, config.seg(20)).scale((1.1 * k, 1.3 * k, 1.7 * k)).rotate((0, 0, a)) \
        .translate((x + (r + 0.2) * c, y + (r + 0.2) * s, z))
    pit = Manifold.sphere(0.55 * k, config.seg(16)).translate((x + (r + 1.25 * k) * c, y + (r + 1.25 * k) * s, z))
    return sw - pit


def collar(x, y, z_top):
    """Raised bark collar band under a trunk joint at z_top (45-degree chamfers both ends)."""
    s = config.seg(64)
    return U([cyl(x, y, z_top - 3.2, RT, 0.8, s, r2=RT + 0.8), cyl(x, y, z_top - 2.4, RT + 0.8, 1.4, s),
              cyl(x, y, z_top - 1.0, RT + 0.8, 0.8, s, r2=RT)])


def trunk_module(x, y, zb, rng, top=True):
    """Constant-radius barked trunk from zb to zb + SEC with knots, the joint collar and (top) the
    spigot."""
    body = _bark_trunk(x, y, zb, zb + SEC, lambda z: RT, rng, n_ridge=14, z_ridge=(zb + 0.6, zb + SEC - 3.4))
    knots = [_knot(x, y, zb + float(rng.uniform(6, SEC - 8)), float(a), rng) for a in (rng.uniform(0, 360, 3))]
    parts = [body, collar(x, y, zb + SEC)] + knots
    if top:
        parts.append(spigot(x, y, zb + SEC))
    return U(parts)


def _lantern(x, y, z_hook, lr=None):
    """Hanging lantern whose hook is at z_hook: hanger rod, conical cap, cylindrical body, 45-degree
    foot cone."""
    lr = lr or fdm_pick(1.2, 1.3)
    s = config.seg(20)
    return U([rod((x, y, z_hook + 0.3), (x, y, z_hook - 1.6), config.r_haft(0.45), config.seg(12)),
              cyl(x, y, z_hook - 2.9, lr + 0.3, 0.6, s),
              cyl(x, y, z_hook - 2.31, lr + 0.3, 0.9, s, r2=0.5),
              cyl(x, y, z_hook - 6.0, lr, 3.45, s),
              cyl(x, y, z_hook - 6.0 - lr + 0.45, 0.45, lr - 0.45 + 0.01, s, r2=lr)])


# ------------------------------------------------------------------ Great Tree Trunk (#315)
def great_trunk(seed=315):
    """Great Tree Trunk (2x2). Pieces: base, section, crown."""
    rng = np.random.default_rng(seed)
    h = G - 0.2

    # ---- base: plate, flared foot, roots, one module of stair from the ground
    def r_foot(z):
        return RT + 5.0 * math.exp(-(z - PH) / 4.0)
    foot = _bark_trunk(0, 0, PH - 0.3, Z_BASE, r_foot, rng, n_ridge=16, z_ridge=(PH + 0.5, Z_BASE - 3.4))
    roots = _roots(0, 0, RT + 2.0, (10.0, 70.0, 130.0, 192.0, 300.0), rng, z_top=9.0, reach=10.5)
    knots = [_knot(0, 0, z, a, rng) for z, a in ((20.0, 40.0), (27.0, 250.0), (15.0, 160.0))]
    steps = stair(0, 0, PH, rng, PH - 0.2)
    # two flat stepping stones lead to the lowest tread
    a0 = math.radians(STEP_A0)
    stones = [cyl(r * math.cos(a0) + dx, r * math.sin(a0) + dy, PH - 0.4, rs, 1.1, config.seg(20), r2=rs - 0.5)
              for r, dx, dy, rs in ((18.5, 0.0, 0.0, 2.2), (22.0, 1.5, -1.0, 1.8))]
    shrooms = [toadstool(18.5, -19.0, PH - 0.2, 3.2, 2.0), toadstool(20.6, -16.4, PH - 0.2, 2.0, 1.3),
               toadstool(-20.0, 19.5, PH - 0.2, 2.8, 1.8), toadstool(19.0, 20.0, PH - 0.2, 2.4, 1.5),
               toadstool(-21.0, -2.0, PH - 0.2, 2.2, 1.4)]
    rocks = [Manifold.sphere(1.0, config.seg(20)).scale((2.6, 2.0, 1.4)).rotate((0, 0, a)).translate((x, y, PH))
             for x, y, a in ((21.0, 4.0, 20.0), (-6.0, 21.5, 70.0), (-21.5, -14.0, 140.0))]
    plate = _plate(h, rng, keep_out=[(0, 0, 21.0), (21.0, 4.0, 3.0), (-6.0, 21.5, 3.0), (-21.5, -14.0, 3.0)])
    base = U([plate, foot, roots, steps, collar(0, 0, Z_BASE), spigot(0, 0, Z_BASE)] + knots + stones + shrooms
             + rocks) ^ box(-h, h, -h, h, -1, 300)

    # ---- section: one stackable module, socket below and spigot above
    zb = Z_BASE
    sec = U([trunk_module(0, 0, zb, rng), stair(0, 0, zb, rng, zb)])
    sec = D(sec, [socket_cut(0, 0, zb)]) ^ box(-h, h, -h, h, zb, 400)

    # ---- crown: socket below, tapering trunk splitting into five leafy limbs
    zc = zb + SEC

    def r_crown(z):
        return RT - 3.4 * min(1.0, max(0.0, (z - zc - 3.0) / 12.0))
    stub = _bark_trunk(0, 0, zc, zc + 16.0, r_crown, rng, n_ridge=12, z_ridge=(zc + 0.6, zc + 12.0))
    limbs, foliage = [], []
    for k in range(5):
        a = math.radians(30.0 + 72.0 * k + rng.uniform(-8, 8))
        L = float(rng.uniform(13.0, 15.0))
        zt = zc + float(rng.uniform(25.0, 29.0))
        p0 = (0.8 * math.cos(a), 0.8 * math.sin(a), zc + 11.0)
        p1 = (0.55 * L * math.cos(a), 0.55 * L * math.sin(a), zc + 18.0)
        p2 = (L * math.cos(a), L * math.sin(a), zt)
        limbs.append(_chain([p0, p1, p2], [3.0, 2.1, 1.5], config.seg(24)))
        foliage.append(_foliage(p2, rng, 6.5))
    leader = _chain([(0, 0, zc + 14.0), (0.6, -0.4, zc + 24.0), (0.0, 0.0, zc + 31.0)], [3.0, 2.0, 1.4], config.seg(24))
    foliage.append(_foliage((0.0, 0.0, zc + 31.5), rng, 7.0))
    crown = D(U([stub, leader] + limbs + foliage), [socket_cut(0, 0, zc)]) ^ box(-h, h, -h, h, zc, 400)
    return {"base": base, "section": sec, "crown": crown}


def _foliage(p, rng, r):
    """Leaf cluster round point p: a core of overlapping flattened lobes (undersides tucked in at 45
    degrees by a cone) studded with leaves."""
    x, y, z = p
    lobes = [Manifold.sphere(r * 0.7, config.seg(28)).scale((1.0, 1.0, 0.8)).translate((x, y, z + 1.0))]
    for k in range(5):
        a = 2 * math.pi * k / 5 + rng.uniform(-0.3, 0.3)
        d = r * 0.42
        lobes.append(Manifold.sphere(r * 0.45, config.seg(24)).scale((1.0, 1.0, 0.75))
                     .translate((x + d * math.cos(a), y + d * math.sin(a), z + float(rng.uniform(-0.6, 1.2)))))
    under = cyl(x, y, z - r * 0.55, 1.0, r * 0.55, config.seg(24), r2=r * 0.6)
    leaves = []
    for k in range(14):
        a = float(rng.uniform(0, 360))
        el = float(rng.uniform(-10, 60))
        ca, sa = math.cos(math.radians(a)), math.sin(math.radians(a))
        ce, se = math.cos(math.radians(el)), math.sin(math.radians(el))
        q = (x + r * 0.78 * ce * ca, y + r * 0.78 * ce * sa, z + 0.6 + r * 0.55 * se)
        leaves.append(leaf_plate(_frame(a, el), q, 1.9, 1.0, fdm_pick(1.0, 1.3)))
    return U(lobes + [under] + leaves)


# ------------------------------------------------------------------ Treetop Platform House (#316)
def _radial_cyl(c, a, z, r, r0, r1, seg=None):
    """Cylinder of radius r on the ray from centre c at angle a (degrees), from radius r0 to r1, axis at
    height z."""
    return Manifold.cylinder(r1 - r0, r, r, seg or config.seg(32)).rotate((0, 90, 0)).translate((r0, 0, z)) \
        .rotate((0, 0, a)).translate((c[0], c[1], 0))


def _ring_arc(c, R, z, r, a0, a1, step=4.0):
    """Rod ring of radius r following the circle (c, R) at height z from angle a0 to a1 (degrees)."""
    n = max(2, int(abs(a1 - a0) / step))
    pts = [(c[0] + R * math.cos(math.radians(a)), c[1] + R * math.sin(math.radians(a)), z)
           for a in np.linspace(a0, a1, n + 1)]
    return _chain(pts, r, config.seg(16))


def connectors():
    """Platform connector pin pairs [(centre (x, y), direction angle)] for the Sky Bridge."""
    return [((0.0, -CONN), -90.0), ((CONN, HC[1]), 0.0), ((-CONN, HC[1]), 180.0)]


def platform_house(seed=316):
    """Treetop Platform House (3x3). Pieces: platform, roof."""
    rng = np.random.default_rng(seed)
    cx, cy = HC
    tx, ty = TP
    z_w = FT + 34.0                  # wall top
    z_t = 2 * SEC                    # trunk top joint

    # ---- deck: disc with plank seams, hatch over the top stair tread, connector pin sockets
    deck = cyl(0, 0, 0, R_DECK, FT, config.seg(160))
    seams = [box(-40, 40, v - 0.17, v + 0.17, FT - 0.3, FT + 1) for v in np.arange(-36.4, 37.0, 2.8)]
    ha0, ha1 = 160.0, 205.0
    arc = [(tx + R * math.cos(math.radians(a)), ty + R * math.sin(math.radians(a)))
           for R, aa in ((16.5, np.linspace(ha0, ha1, 12)), (9.8, np.linspace(ha1, ha0, 12))) for a in aa]
    hatch = Manifold.extrude(CrossSection([arc]), FT + 2.0).translate((0, 0, -1.0))
    pr = pin_r() + CLEAR
    holes = []
    for (px, py), a in connectors():
        tx_, ty_ = -math.sin(math.radians(a)), math.cos(math.radians(a))
        for s in (-1, 1):
            holes.append(cyl(px + s * PIN_OFF * tx_, py + s * PIN_OFF * ty_, FT - PIN_H - SOCKET_EXTRA, pr,
                             PIN_H + SOCKET_EXTRA + 1.0, config.seg(24)))
    deck = D(deck, seams + [hatch] + holes)
    # hatch frame: a rim of poles round the opening, and the lid lying open beside it
    hrim = U([_chain([(tx + R * math.cos(math.radians(a)), ty + R * math.sin(math.radians(a)), FT + 0.1)
                      for a in np.linspace(ha0 - 4, ha1 + 4, 10)], fdm_pick(0.6, 0.6), config.seg(12))
              for R in (17.4,)])
    # living-branch rim round the deck edge, broken where the bridge plates sit
    gaps = sorted([(a % 360.0) for _, a in connectors()])
    rim = []
    for i, g in enumerate(gaps):
        a0 = g + 17.0
        a1 = gaps[(i + 1) % len(gaps)] - 17.0 + (360.0 if i == len(gaps) - 1 else 0.0)
        rim.append(_ring_arc((0, 0), R_DECK - 1.2, FT + 0.2, 1.1, a0, a1))
        for a in (a0, a1):
            rim.append(Manifold.sphere(1.5, config.seg(16)).scale((1, 1, 0.8)).translate(
                ((R_DECK - 1.2) * math.cos(math.radians(a)), (R_DECK - 1.2) * math.sin(math.radians(a)), FT + 0.3)))

    # ---- trunk through the house to the next joint
    trunk = _bark_trunk(tx, ty, 0.0, z_t, lambda z: RT, rng, n_ridge=14, z_ridge=(FT + 0.3, z_t - 3.4))
    tknots = [_knot(tx, ty, z, a, rng) for z, a in ((14.0, 20.0), (22.0, 150.0))]
    trunk = U([trunk, collar(tx, ty, z_t), spigot(tx, ty, z_t)] + tknots)

    # ---- curved living-wood walls
    s = config.seg(160)
    wall = cyl(cx, cy, FT - 0.3, RW, z_w - FT + 0.3, s) - cyl(cx, cy, FT - 1.0, RW - T, 100, s)
    a_door, a_win = -90.0, (-15.0, 195.0)
    z_win = FT + 20.0
    ribs = []
    for i in range(18):
        a = 360.0 * i / 18 + 7.0
        if abs(((a - a_door + 180) % 360) - 180) < 24 or any(abs(((a - w + 180) % 360) - 180) < 12 for w in a_win):
            continue
        pts = []
        for z in np.linspace(FT + 0.6, z_w - 1.5, 9):
            aa = math.radians(a + 2.2 * math.sin(z * 0.16 + i))
            pts.append((cx + (RW + 0.15) * math.cos(aa), cy + (RW + 0.15) * math.sin(aa), z))
        ribs.append(_chain(pts, 1.05, config.seg(16)))
        ar = math.radians(a)
        ribs.append(Manifold.sphere(1.0, config.seg(16)).scale((2.0, 2.0, 1.2)).translate(
            (cx + (RW + 0.6) * math.cos(ar), cy + (RW + 0.6) * math.sin(ar), FT + 0.4)))
    top_band = _ring_arc(HC, RW + 0.2, z_w - 1.3, 1.0, 0.0, 360.0, step=5.0)
    # door: arched 14 x 31 mm at the front, with a living-wood arch frame
    dw, dh = 7.0, 31.0
    zc = FT + dh - dw
    door_cut = U([box(cx - dw, cx + dw, cy - RW - 6, cy - RW + 8, FT - 1.0, zc),
                  cyl_y(cx, zc, dw, cy - RW - 6, cy - RW + 8, config.seg(48))])
    fr = 8.3
    fpts = [(-fr, FT + 0.3), (-fr, zc)] + [(-fr * math.cos(t), zc + fr * math.sin(t)) for t in np.linspace(0.2, math.pi - 0.2, 9)] \
        + [(fr, zc), (fr, FT + 0.3)]
    frame = _chain([(cx + u, cy - math.sqrt(RW ** 2 - u ** 2) - 0.1, z) for u, z in fpts], 1.25, config.seg(16))
    # round windows with raised rings and cross mullions
    win_cuts, win_parts = [], []
    for a in a_win:
        win_cuts.append(_radial_cyl(HC, a, z_win, 3.4, RW - 4.0, RW + 3.0))
        ring = _radial_cyl(HC, a, z_win, 4.6, RW - 1.0, RW + 0.8, config.seg(40)) - \
            _radial_cyl(HC, a, z_win, 3.4, RW - 2.0, RW + 2.0, config.seg(40))
        mw = fdm_pick(0.5, 0.5)
        mull = U([box(RW - 2.2, RW - 0.4, -mw, mw, z_win - 3.6, z_win + 3.6),
                  box(RW - 2.2, RW - 0.4, -3.6, 3.6, z_win - mw, z_win + mw)]).rotate((0, 0, a)).translate((cx, cy, 0))
        win_parts += [ring, mull]
    walls = D(U([wall] + ribs + [top_band]), [door_cut] + win_cuts)
    walls = U([walls, frame] + win_parts)
    # lantern on a bracket beside the door
    lx, ly = cx - 11.5, cy - math.sqrt(RW ** 2 - 11.5 ** 2) - 3.2
    lz = FT + 29.0
    lan = U([rod((lx, cy - math.sqrt(RW ** 2 - 11.5 ** 2) + 0.8, lz), (lx, ly, lz), config.r_haft(0.5)),
             _lantern(lx, ly, lz)])

    # ---- furnishings (kept clear of a 25 mm circle in front of the trunk)
    bed_a = 129.0
    bed = U([Manifold.sphere(1.0, config.seg(28)).scale((5.4, 2.7, 1.3)).rotate((0, 0, bed_a)).translate((16.0, 17.0, FT + 0.7)),
             Manifold.sphere(1.0, config.seg(20)).scale((1.6, 2.2, 0.9)).rotate((0, 0, bed_a))
             .translate((16.0 + 3.6 * math.cos(math.radians(bed_a)), 17.0 + 3.6 * math.sin(math.radians(bed_a)), FT + 1.7))])
    sx_, sy_ = -18.0, -2.0
    table = U([cyl(sx_, sy_, FT - 0.2, 3.0, 7.0, config.seg(32), r2=2.6),
               cyl(sx_, sy_, FT + 6.6, 2.6, 1.9, config.seg(32), r2=4.5),
               cyl(sx_, sy_, FT + 8.5, 4.5, 1.0, config.seg(32)),
               cyl(sx_ + 1.4, sy_ + 0.6, FT + 9.4, 1.0, 1.0, config.seg(20), r2=1.6)])
    chest = U([box(-3.0, 3.0, -2.0, 2.0, FT - 0.1, FT + 3.4),
               Manifold.batch_hull([box(-3.0, 3.0, -2.0, 2.0, FT + 3.39, FT + 3.5),
                                    box(-3.0, 3.0, -0.8, 0.8, FT + 4.6, FT + 4.7)]),
               box(-0.6, 0.6, -2.3, -1.9, FT + 1.8, FT + 3.4)]).rotate((0, 0, 79.0)).translate((20.0, 0.0, 0))
    platform = U([deck, hrim, trunk, walls, lan, bed, table, chest] + rim)
    platform = D(platform, [socket_cut(tx, ty, 0.0)])
    hb = 1.5 * G - 0.15
    platform = platform ^ box(-hb, hb, -hb, hb, -1, 300)

    # ---- roof: oblique cone of leaf shingles, lip inside the wall, collar round the trunk
    z_e = z_w + 2.5                  # eave top edge
    z_a = z_w + 32.0                 # collar top
    re, ra = RW + 2.5, 11.5
    outer = Manifold.batch_hull([cyl(cx, cy, z_w, RW, 0.01, s), cyl(cx, cy, z_e, re, 0.8, s),
                                 cyl(tx, ty, z_a - 0.8, ra, 0.8, config.seg(96))])
    inner = Manifold.batch_hull([cyl(cx, cy, z_w - 0.01, RW - T - CLEAR - 1.6, 0.02, s),
                                 cyl(tx, ty, z_w + 29.0, 10.6, 0.01, config.seg(96))])
    hole_r = RT + 0.4 + CLEAR + 0.2
    hole = cyl(tx, ty, z_w - 5, hole_r, 50, config.seg(64))
    lip = cyl(cx, cy, z_w - 2.5, RW - T - CLEAR, 2.51, s) - cyl(cx, cy, z_w - 3, RW - T - CLEAR - 1.6, 4, s)
    leaves = []
    lt = fdm_pick(1.0, 1.2)
    rows = 10
    for j in range(rows):
        t = 0.08 + j / rows * 0.86
        n = int(2 * math.pi * ((1 - t) * re + t * ra) / 3.3)
        for i in range(n):
            phi = 2 * math.pi * (i + 0.5 * (j % 2)) / n
            e = np.array([cx + re * math.cos(phi), cy + re * math.sin(phi), z_e + 0.8])
            a = np.array([tx + ra * math.cos(phi), ty + ra * math.sin(phi), z_a])
            p = e + (a - e) * t
            sdir = (a - e) / np.linalg.norm(a - e)
            u = np.array([-math.sin(phi), math.cos(phi), 0.0])
            nrm = np.cross(u, sdir)
            nrm = nrm if nrm[2] > 0 else -nrm
            R = np.column_stack([sdir, u, nrm])
            leaves.append(leaf_plate(R, p + nrm * 0.05, 2.3, 1.45, lt))
    band = _ring_arc((tx, ty), hole_r + 0.85, z_a + 0.3, 0.8, 0.0, 360.0, step=6.0)
    roof = D(U([outer, lip] + leaves), [inner, hole])
    roof = U([roof, band])
    return {"platform": platform, "roof": roof}


platform_house.open_view = (("roof",),)
platform_house.open_el = 70.0


# ------------------------------------------------------------------ Sky Bridge (#318)
def sky_bridge(seed=318):
    """Sky Bridge (3x1). One piece: bridge."""
    rng = np.random.default_rng(seed)
    xe = 1.5 * G - 0.15              # plate outer ends
    xi = 29.5                        # plate inner ends = span ends
    tpl = 1.6                        # plate thickness
    hw = 9.5
    plates, pins = [], []
    pr = pin_r()
    for sx in (-1, 1):
        x0, x1 = sorted((sx * xi, sx * xe))
        pl = box(x0, x1, -hw, hw, 0.0, tpl)
        cuts = [box(v - 0.17, v + 0.17, -hw - 1, hw + 1, tpl - 0.3, tpl + 1) for v in np.arange(x0 + 2.8, x1 - 1.0, 2.8)]
        plates.append(D(pl, cuts))
        for sy in (-1, 1):
            pins.append(cyl(sx * BX_PIN, sy * PIN_OFF, -PIN_H, pr - 0.25, PIN_H + 0.1, config.seg(24), r2=pr))
    # span: planks sagging 4 mm on two vine foot ropes
    S = 4.0
    tp = fdm_pick(1.2, 1.3)

    def zt(x):
        return tpl - S * (1 - (x / xi) ** 2)

    planks = []
    for x in np.arange(-xi + 1.35, xi - 1.0, 2.75):
        x = float(x)
        slope = 2 * S * x / xi ** 2
        hl = 6.7 + rng.uniform(-0.2, 0.2)
        dy = rng.uniform(-0.1, 0.1)
        pl = box(-1.15, 1.15, -hl + dy, hl + dy, -tp, 0).rotate((0, -math.degrees(math.atan(slope)), float(rng.uniform(-3, 3))))
        planks.append(pl.translate((x, 0, zt(x))))
    rf = config.r_haft(0.6)
    yf = 6.7

    def zf(x):
        return zt(x) - tp - rf + 0.3

    xs = np.linspace(-xi - 0.5, xi + 0.5, 27)
    foot = []
    for sy in (-1, 1):
        pts = [(float(x), sy * yf, zf(float(np.clip(x, -xi, xi)))) for x in xs]
        foot.append(_chain(pts, rf, config.seg(12)))
    # end posts: living-wood poles with knob tops and vine lashings
    yp = 8.4
    xp = 31.6
    z_h = tpl + 11.0
    posts = []
    for sx in (-1, 1):
        for sy in (-1, 1):
            x, y = sx * xp, sy * yp
            posts.append(cyl(x, y, tpl - 0.3, 1.35, z_h + 1.6 - tpl, config.seg(20), r2=1.0))
            posts.append(Manifold.sphere(1.3, config.seg(16)).scale((1, 1, 0.8)).translate((x, y, z_h + 1.6)))
            posts.append(Manifold.sphere(1.0, config.seg(16)).scale((2.0, 2.0, 0.9)).translate((x, y, tpl)))
    # vine handrails: a sagging main vine, a thinner strand twisting round it, leaf pairs
    sh = 3.0
    rh = config.r_haft(0.6)

    def zh(x):
        return z_h - sh * (1 - (x / xp) ** 2)

    rails = []
    for sy in (-1, 1):
        rails.append(_rope((-xp, sy * yp, z_h), (xp, sy * yp, z_h), sh, rh))
        tw = [(float(x), sy * yp + 0.75 * math.cos(x * 0.9), zh(float(x)) + 0.75 * math.sin(x * 0.9))
              for x in np.linspace(-xp + 1.0, xp - 1.0, 60)]
        rails.append(_chain(tw, config.r_haft(0.55), config.seg(10)))
        for x in np.arange(-xp + 5.0, xp - 4.0, 5.5):
            x = float(x + rng.uniform(-0.8, 0.8))
            rails.append(_leaf_spray((x, sy * yp, zh(x) + 0.4), 90.0 * sy, rng, n=2, size=1.5))
    rs = config.r_haft(0.55)
    susp = [rod((float(x), sy * yp, zh(float(x))), (float(x), sy * (yf + rf + 0.2), zf(float(x))), rs, config.seg(10))
            for x in np.arange(-24.0, 24.1, 6.0) for sy in (-1, 1)]
    # lanterns on brackets off the outer sides of the four end posts
    lan = []
    for sx in (-1, 1):
        for sy in (-1, 1):
            x, y = sx * xp, sy * yp
            yl = sy * 11.0
            lan.append(rod((x, y, z_h + 0.6), (x, yl, z_h + 0.6), config.r_haft(0.5), config.seg(12)))
            lan.append(_lantern(x, yl, z_h + 0.6))
    hx, hy = 1.5 * G - 0.05, G / 2 - 0.05
    bridge = U(plates + pins + planks + foot + posts + rails + susp + lan) ^ box(-hx, hx, -hy, hy, -20, 100)
    return {"bridge": bridge}


FOREST_TREE = {
    "forest_great_trunk": ("Great Tree Trunk", (2, 2), great_trunk),
    "forest_platform_house": ("Treetop Platform House", (3, 3), platform_house),
    "forest_sky_bridge": ("Sky Bridge", (3, 1), sky_bridge),
}
