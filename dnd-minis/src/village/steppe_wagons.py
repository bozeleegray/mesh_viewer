"""Steppe Nomad Camp (#162), batch 2: wagons, built on the set kit (village/steppe_kit.py).

  steppe_tent_wagon  Rolling Tent Wagon (#166, 3x2): a felt tent riding on a plank wagon deck with
                     carved side boards, on four large spoked wheels with iron tyres; a drawbar with
                     hounds runs forward to two ox yokes resting on their bows; rear steps climb to a
                     railed porch at the tent door; wheel ruts trail behind. Pieces: base, roof.
  steppe_cart_train  Supply Cart Circle (#167, 3x2): three parked carts in a defensive arc, each with
                     a different load (sacks and a water cask; rolled felts, folded lattice walls and
                     roof poles; a felt-covered load lashed with ropes), shield screens on the outer
                     side, wheels chained and roped together, and two clear firing positions for
                     Medium figures inside the arc. One piece.

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.steppe_kit import (GP, bedroll, chest, cloud_scroll, eagle_relief, felt_roof, felt_rug, frame, grass_plate,
                                horse_relief, quiver, roof_profile, rope_coil, saddle_blanket, standard, tent_wall)
from village.vkit import G, T, U, box, cyl, cyl_x, cyl_y, rod


def _clip(m, hx, hy):
    return m ^ box(-hx, hx, -hy, hy, 0, 300)


def _xf(p, ang, c):
    """Point p (local) rotated by ang degrees about Z and moved to c = (x, y)."""
    a = math.radians(ang)
    x, y, z = p
    return (c[0] + x * math.cos(a) - y * math.sin(a), c[1] + x * math.sin(a) + y * math.cos(a), z)


def _polyrod(pts, r, seg=8):
    parts = [rod(p, q, r, seg) for p, q in zip(pts[:-1], pts[1:]) if np.linalg.norm(np.subtract(p, q)) > 0.02]
    return U(parts + [Manifold.sphere(r, seg).translate(tuple(p)) for p in pts[1:-1]])


# ------------------------------------------------------------------ wheels
def big_wheel(x, y, z, r, w=None, spokes=10):
    """Heavy spoked wheel, axle along Y, bottom at z, centred at (x, y): an iron tyre (narrower than
    the rim, so it shows as a step) on a felloe rim with joints between spoke pairs (resin), tapered
    spokes, and a turned nave with two iron bands and a linchpin."""
    w = w or fdm_pick(1.6, 1.8)
    sg = config.seg(56)
    ty = fdm_pick(0.35, 0.5)
    fe = fdm_pick(1.1, 1.4)
    rf = r - ty
    parts = [cyl(0, 0, -w / 2, rf, w, sg) - cyl(0, 0, -w, rf - fe, 2 * w, sg),
             cyl(0, 0, -w * 0.4, r, w * 0.8, sg) - cyl(0, 0, -w, rf - 0.2, 2 * w, sg)]
    rh = max(1.3, r * 0.19)
    h = w * 1.15
    parts += [cyl(0, 0, -h, rh * 0.78, 2 * h, 24), cyl(0, 0, -w / 2 - 0.1, rh, w + 0.2, 24)]
    bw = fdm_pick(0.6, 1.0)
    for sz in (-1, 1):
        zc = sz * (w / 2 + 0.1 + bw / 2 + 0.05)
        parts.append(cyl(0, 0, zc - bw / 2, rh * 0.78 + fdm_pick(0.25, 0.4), bw, 24))
    lp = fdm_pick(0.6, 1.0)
    parts.append(box(-lp / 2, lp / 2, -rh * 1.05, rh * 1.05, h - 0.2 - lp, h - 0.2))       # linchpin through the nave end
    s1, s2 = fdm_pick(0.5, 0.65), fdm_pick(0.38, 0.58)
    for k in range(spokes):
        a = 2 * math.pi * (k + 0.5) / spokes
        c, s = math.cos(a), math.sin(a)
        parts.append(Manifold.batch_hull([Manifold.sphere(s1, 10).translate((c * rh * 0.8, s * rh * 0.8, 0)),
                                          Manifold.sphere(s2, 10).translate((c * (rf - fe + 0.3), s * (rf - fe + 0.3), 0))]))
    m = U(parts)
    if not config.FDM:
        cuts = []
        for k in range(spokes // 2):
            a = 360.0 * (k + 0.5) / (spokes // 2)
            for sz in (-1, 1):
                z0 = w / 2 - 0.25 if sz > 0 else -w / 2 - 1.0
                cuts.append(box(rf - fe - 0.5, rf + 0.1, -0.15, 0.15, z0, z0 + 1.25).rotate((0, 0, a)))
        m = m - U(cuts)
    return m.rotate((90, 0, 0)).translate((x, y, z + r))


# ------------------------------------------------------------------ yokes, chains, ropes
def ox_yoke(x, zdb, span=13.0, neck=7.0):
    """Ox yoke across Y over a drawbar whose axis is at height zdb: a shaped beam (upturned tips, a
    hump at the middle, wide over the necks), two U-shaped bows at y = +-neck reaching down to the
    grass, keys through the bow ends and an iron ring round the drawbar under the hump."""
    rd = config.r_haft(fdm_pick(0.85, 1.0))
    wr = fdm_pick(0.38, 0.5)
    Rr = rd + 0.35 + wr
    zr = zdb + Rr + wr + 0.75
    ys = [-span, -neck - 3.0, -neck, -neck + 3.0, 0.0, neck - 3.0, neck, neck + 3.0, span]
    dz = [0.9, 0.15, 0.0, 0.2, 0.45, 0.2, 0.0, 0.15, 0.9]
    rr = [0.65, 0.95, 1.1, 1.0, 1.15, 1.0, 1.1, 0.95, 0.65]
    s = Manifold.sphere(1.0, 16)
    el = [s.scale((r_ * 1.0, r_ * 1.1, r_ * 0.9)).translate((x, y_, zr + d_)) for y_, d_, r_ in zip(ys, dz, rr)]
    parts = [Manifold.batch_hull([a, b]) for a, b in zip(el[:-1], el[1:])]
    parts += [Manifold.sphere(0.75, 12).translate((x, sy * (span + 0.3), zr + 1.2)) for sy in (-1, 1)]     # knob tips
    br = config.r_haft(fdm_pick(0.5, 0.6))
    bw = 2.4
    zc = GP - 0.15 + br + bw
    kr = fdm_pick(0.3, 0.58)
    for c in (-neck, neck):
        pts = [(x, c - bw, zr + 1.6), (x, c - bw, zc)]
        for i in range(1, 12):
            t = math.pi + math.pi * i / 12
            pts.append((x, c + bw * math.cos(t), zc + bw * math.sin(t)))
        pts += [(x, c + bw, zc), (x, c + bw, zr + 1.6)]
        parts.append(_polyrod(pts, br, 10))
        for sy in (-1, 1):                        # bow keys above the beam
            parts.append(rod((x - 1.0, c + sy * bw, zr + 1.25), (x + 1.0, c + sy * bw, zr + 1.25), kr, 8))
    ring = Manifold.revolve(CrossSection.circle(wr, 10).translate((Rr, 0)), 24).rotate((0, 90, 0))
    parts.append(ring.translate((x, 0, zdb)))
    parts.append(box(x - 0.45, x + 0.45, -0.5, 0.5, zdb + Rr - 0.2, zr))         # staple from the ring to the beam
    return U(parts)


def chain(p0, p1, sag=1.5, s=1.0):
    """Iron chain from p0 to p1 sagging `sag` at the middle: oval links alternately turned 90 degrees
    about the chain, each crossing its neighbours (FDM: links fused round a core rod). s: link size."""
    p0, p1 = np.asarray(p0, float), np.asarray(p1, float)
    wr, lr = s * fdm_pick(0.3, 0.58), s * fdm_pick(0.6, 0.85)
    a = lr * 1.5
    pitch = 2 * a - 0.9 * wr
    L = np.linalg.norm(p1 - p0)
    n = max(2, int(L / pitch))
    path = [p0 + (p1 - p0) * t - np.array([0, 0, sag * 4 * t * (1 - t)]) for t in np.linspace(0, 1, 4 * n + 1)]
    link = Manifold.revolve(CrossSection.circle(wr, 8).translate((lr, 0)), 14).scale((1.5, 1.0, 1.0))
    parts = []
    for i in range(n):
        t = (i + 0.5) / n
        c = p0 + (p1 - p0) * t - np.array([0, 0, sag * 4 * t * (1 - t)])
        d = (p1 - p0) - np.array([0, 0, sag * 4 * (1 - 2 * t)])
        d = d / np.linalg.norm(d)
        side = np.cross(d, (0, 0, 1.0))
        side = side / np.linalg.norm(side)
        up = np.cross(side, d)
        nrm = up if i % 2 else side
        b = np.cross(nrm, d)
        mat = np.column_stack([d, b, nrm, c])
        parts.append(link.transform(mat))
    if config.FDM:
        parts.append(_polyrod([tuple(p) for p in path], wr * 0.9, 8))
    else:
        parts.append(_polyrod([tuple(p) for p in path], wr * (0.6 if s <= 1 else 0.85), 8))
    return U(parts)


def rope(p0, p1, sag=1.2, knots=True):
    """Rope from p0 to p1 sagging at the middle, with a knot at each end."""
    p0, p1 = np.asarray(p0, float), np.asarray(p1, float)
    rr = fdm_pick(0.4, 0.6)
    pts = [tuple(p0 + (p1 - p0) * t - np.array([0, 0, sag * 4 * t * (1 - t)])) for t in np.linspace(0, 1, 13)]
    parts = [_polyrod(pts, rr, 10)]
    if knots:
        parts += [Manifold.sphere(rr * 1.9, 12).scale((1, 1, 0.8)).translate(tuple(p)) for p in (p0, p1)]
    return U(parts)


def arrow(tail, head, embed=0.8):
    """Arrow shot into a surface: shaft from the fletched tail to `head`, running embed past it."""
    t, h = np.asarray(tail, float), np.asarray(head, float)
    d = (h - t) / np.linalg.norm(h - t)
    sr = fdm_pick(0.32, 0.58)
    parts = [rod(tuple(t), tuple(h + d * embed), sr, 10), Manifold.sphere(sr * 1.3, 8).translate(tuple(t))]
    side = np.cross(d, (0, 0, 1.0))
    if np.linalg.norm(side) < 0.1:
        side = np.array([1.0, 0, 0])
    side = side / np.linalg.norm(side)
    up = np.cross(side, d)
    if config.FDM:                                # one solid fletching spindle
        s = Manifold.sphere(1.0, 12)
        parts.append(Manifold.batch_hull([s.scale(0.62).translate(tuple(t + d * 0.4)), s.scale(0.95).translate(tuple(t + d * 1.3)),
                                          s.scale(0.6).translate(tuple(t + d * 2.4))]))
        return U(parts)
    vt, vw = 0.62, 0.65
    for k in range(3):                            # three vanes
        a = 2 * math.pi * k / 3 + 0.4
        nv = side * math.cos(a) + up * math.sin(a)
        b = np.cross(nv, d)
        vane = box(0.3, 2.4, -vt / 2, vt / 2, 0, sr + vw * 0.7)
        mat = np.column_stack([d, b, nv, t])
        parts.append(vane.transform(mat))
    return U(parts)


# ------------------------------------------------------------------ shields
def round_shield(r, kind):
    """Round shield, back face on y = 0 and front facing -Y, centred on the origin: 'wicker' (coiled
    rings round a boss, a bound rim), 'scroll' (hide with a rim and a painted cloud scroll) or 'boss'
    (hide with a rim, an iron boss and four straps riveted across the face)."""
    t = fdm_pick(0.8, 1.1)
    sg = config.seg(40)
    parts = [cyl(0, 0, 0, r, t, sg)]
    if kind == "wicker":
        cr = fdm_pick(0.32, 0.5)
        rr = r - cr * 1.2
        while rr > 1.3:
            parts.append(Manifold.revolve(CrossSection.circle(cr, 10).translate((rr, 0)), sg).translate((0, 0, t - cr * 0.3)))
            rr -= cr * 2.0
        parts.append(Manifold.revolve(CrossSection.circle(t * 0.5, 10).translate((r - t * 0.3, 0)), sg).translate((0, 0, t * 0.5)))
        parts.append(Manifold.sphere(1.05, 16).scale((1, 1, 0.65)).translate((0, 0, t)))
    else:
        rw = fdm_pick(0.7, 1.1)
        parts.append(cyl(0, 0, t - 0.1, r, fdm_pick(0.4, 0.5), sg) - cyl(0, 0, 0, r - rw, 5, sg))
        if kind == "scroll":
            fr = frame((0, 0, t), (1, 0, 0), (0, 1, 0))
            parts.append(cloud_scroll(fr, (r - rw) * 1.5, turns=fdm_pick(1.0, 0.7)))
        else:
            sw_ = fdm_pick(0.7, 1.1)
            for a in (45.0, 135.0):
                parts.append(box(-(r - rw * 0.5), r - rw * 0.5, -sw_ / 2, sw_ / 2, t - 0.1, t + 0.35).rotate((0, 0, a)))
            for k in range(4):
                a = math.radians(45.0 + 90.0 * k)
                parts.append(Manifold.sphere(fdm_pick(0.45, 0.6), 10).scale((1, 1, 0.7)).translate(
                    ((r - rw - 0.5) * math.cos(a), (r - rw - 0.5) * math.sin(a), t + 0.3)))
            parts.append(Manifold.sphere(1.25, 20).scale((1, 1, 0.75)).translate((0, 0, t + 0.2)))
            parts.append(cyl(0, 0, t - 0.1, 1.6, 0.4, 24))
    return U(parts).rotate((90, 0, 0))


# ================================================================== #166 Rolling Tent Wagon
def tent_wagon(seed=166):
    rng = np.random.default_rng(seed)
    hx, hy = 1.5 * G, G
    R, hw, dw, dh = 19.0, 33.8, 12.0, 30.2
    ri = R - T
    xc = 1.5                          # tent centre on X
    wr = 8.5                          # wheel radius
    zw = GP - 0.4                     # wheel bottom (sits in a 0.3 mm rut)
    zax = zw + wr
    zd = 14.0                         # deck top
    dz = zd - GP
    xa0, xa1 = xc - 12.5, xc + 12.5   # front and rear axles
    yw = 22.3
    x0d, x1d, yd = -21.0, 26.5, 20.0  # deck
    ww = fdm_pick(1.6, 1.8)

    def place(m):                     # tent frame (door at -Y, floor at GP) -> wagon (door at +X, floor at zd)
        return m.translate((0, 0, dz)).rotate((0, 0, 90)).translate((xc, 0, 0))

    # tent wall and its contents (tent frame)
    wall, _ = tent_wall(R, hw, dw, dh, rng, seams=6, bands=(0.22, 0.52, 0.82))
    z = GP
    inside = [chest(0, 12.4, z, 8.0, 3.6, 4.6, motif="horse"),
              bedroll(-12.0, 5.0, z - 0.25, 7.0, r=1.3, ang=62.0), bedroll(12.0, 5.0, z - 0.25, 7.0, r=1.3, ang=-62.0),
              felt_rug(-6.5, 6.5, -9.0, 8.0, z), saddle_blanket(-11.2, -6.5, z, w=4.6, d=3.6, ang=-35.0),
              rope_coil(11.4, -6.8, z - 0.15, r=1.4)]
    tent = place(U([wall] + inside))

    # deck: planks with joints, carved side boards, a dashboard at the front, a railed porch at the rear
    bt = 1.6
    deck = box(x0d, x1d, -yd, yd, zd - bt, zd)
    cuts = [box(x0d - 1, x1d + 1, y - 0.15, y + 0.15, zd - 0.25, zd + 1) for y in np.arange(-yd + 3.3, yd - 1.0, 3.3)]
    for i, y in enumerate(np.arange(-yd, yd, 3.3)):          # staggered butt joints
        xj = x0d + 9.0 + (i % 3) * 5.5
        cuts.append(box(xj - 0.15, xj + 0.15, y + 0.15, y + 3.15, zd - 0.25, zd + 1))
    deck = deck - (U(cuts) - cyl(xc, 0, zd - 2.0, R + 0.8, 4.0, config.seg(96)))     # no joints under the tent
    parts = [deck]
    fb = fdm_pick(0.9, 1.1)
    for sy in (-1, 1):                                       # side boards with a cloud scroll between the wheels
        parts.append(box(x0d, x1d, min(sy * yd, sy * (yd + fb)), max(sy * yd, sy * (yd + fb)), zd - 3.4, zd + 0.2))
        yo = sy * (yd + fb)
        parts.append(cloud_scroll(frame((xc, yo, zd - 1.4), (-sy, 0, 0) if sy > 0 else (1, 0, 0), (0, 0, 1)), 6.2,
                                  turns=fdm_pick(1.0, 0.7)))
        for xr in (x0d + 1.6, x1d - 1.6):                    # iron corner straps
            parts.append(box(xr - 0.6, xr + 0.6, min(yo, yo + sy * 0.3), max(yo, yo + sy * 0.3), zd - 3.0, zd + 0.2))
    # front dashboard with an eagle, rear fascia with scrolls
    parts.append(box(x0d - fb, x0d + 0.4, -yd - fb, yd + fb, zd - 3.0, zd + 4.4))
    parts.append(eagle_relief(frame((x0d - fb, 0, zd + 0.8), (0, -1, 0), (0, 0, 1)), 11.0))
    for sy in (-1, 1):
        parts.append(cloud_scroll(frame((x0d - fb, sy * 13.0, zd + 0.8), (0, -1, 0), (0, 0, 1)), 6.0, turns=fdm_pick(1.0, 0.7)))
    parts.append(box(x1d - 0.4, x1d + fb, -yd - fb, yd + fb, zd - 3.0, zd + 0.2))
    for sy in (-1, 1):
        parts.append(cloud_scroll(frame((x1d + fb, sy * 13.5, zd - 1.4), (0, 1, 0), (0, 0, 1)), 6.0, turns=fdm_pick(1.0, 0.7)))
    # porch rails: two turned posts each side with a top rail running into the tent wall
    pr = config.r_haft(fdm_pick(0.6, 0.7))
    for sy in (-1, 1):
        yy = sy * (yd - 1.0)
        for xp in (x1d - 0.9, x1d - 4.6):
            parts += [cyl(xp, yy, zd - 0.1, pr, 7.0, 12), Manifold.sphere(pr * 1.5, 12).translate((xp, yy, zd + 7.2))]
        rt = fdm_pick(1.0, 1.2)
        parts.append(box(xc + 14.0, x1d - 0.4, yy - 0.5, yy + 0.5, zd + 6.6 - rt, zd + 6.6))
        parts.append(box(x1d - 5.2, x1d - 0.4, yy - 0.5, yy + 0.5, zd + 2.6, zd + 2.6 + rt))
    # undercarriage: sills, bolsters, axles, wheels
    for sy in (-1, 1):
        parts.append(box(x0d + 1.0, x1d - 1.0, sy * 12.0 - 1.0, sy * 12.0 + 1.0, zd - bt - 1.6, zd - bt + 0.1))
    ar = fdm_pick(0.9, 1.0)
    for xa in (xa0, xa1):
        parts.append(box(xa - 1.2, xa + 1.2, -yd + 1.0, yd - 1.0, zax - 0.3, zd - bt + 0.1))
        parts.append(cyl_y(xa, zax, ar, -yw - ww * 1.1, yw + ww * 1.1, 16))
        for sy in (-1, 1):
            parts.append(big_wheel(xa, sy * yw, zw, wr, ww, spokes=10))
    # tar bucket hanging from the rear axle
    parts += [cyl(xa1 + 2.2, 6.0, zax - 5.4, 1.1, 2.4, 20, r2=1.3), rod((xa1 + 2.2, 6.0, zax - 3.0), (xa1 + 0.4, 6.0, zax), fdm_pick(0.3, 0.45), 8)]
    # drawbar with hounds, resting on two ox yokes
    rd = config.r_haft(fdm_pick(0.85, 1.0))
    xt, zt = -35.6, GP + 4.6
    p_root = (xa0 + 1.0, 0.0, zax)
    parts.append(rod(p_root, (xt, 0, zt), rd, 14))
    rw_ = fdm_pick(0.35, 0.5)
    parts.append(Manifold.revolve(CrossSection.circle(rw_, 8).translate((rd + rw_ * 0.4, 0)), 20).rotate((0, 90, 0)).translate((xt + 0.6, 0, zt)))

    def zdb(x):
        return zt + (zax - zt) * (x - xt) / (p_root[0] - xt)
    for sy in (-1, 1):
        parts.append(rod((xa0 + 0.5, sy * 9.0, zax), (xa0 - 9.0, 0.0, zdb(xa0 - 9.0)), config.r_haft(fdm_pick(0.6, 0.7)), 12))
    for xy in (-33.8, -25.0):
        parts.append(ox_yoke(xy, zdb(xy)))
    # rear steps: two stringers and four treads down to the grass, with a hand rope
    sw = 5.6
    tt = fdm_pick(0.9, 1.1)
    run = 1.9
    for sy in (-1, 1):
        y = sy * sw
        parts.append(Manifold.batch_hull([box(x1d - 0.4, x1d + 0.6, y - 0.55, y + 0.55, zd - 3.0, zd + 0.3),
                                          box(x1d + 4 * run - 0.2, x1d + 4 * run + 0.9, y - 0.55, y + 0.55, GP - 0.1, GP + 1.6)]))
    for k in range(1, 5):
        zk = zd - 2.4 * k
        parts.append(box(x1d + (k - 1) * run - 0.3, x1d + k * run + 0.3, -sw + 0.3, sw - 0.3, zk - tt, zk))
    parts.append(rope((x1d - 0.9, -(yd - 1.0), zd + 7.0), (x1d + 4 * run + 0.4, -sw - 0.9, GP + 2.6), sag=1.6))
    parts += [cyl(x1d + 4 * run + 0.4, -sw - 0.9, GP - 0.2, config.r_haft(0.55), 3.0, 10)]
    # standard at the front corner of the deck
    parts.append(standard(x0d + 1.2, -(yd - 1.4), zd, 30.0, rng))
    wagon = U(parts)

    # grass plate with wheel ruts behind the wagon and ox tracks ahead
    ruts = U([box(xa0, hx + 1, sy * yw - 1.0, sy * yw + 1.0, GP - 0.3, GP + 1) for sy in (-1, 1)])
    keep = (box(x0d - 2.0, x1d + 9.0, -yw - 2.5, yw + 2.5, -1, 80) + box(-38, x0d, -15.5, 15.5, -1, 40) + ruts
            + cyl(x1d + 4 * run + 0.4, -sw - 0.9, -1, 2.0, 10, 16))
    plate = grass_plate(hx, hy, rng, keep, tufts=16, stones=3,
                        trampled=[(-30.0, 19.5, 4.5, 3.0), (33.0, 0.0, 3.0, 6.0)],
                        prints=[(-37.0, -20.5, -26.0, -18.0), (-36.5, 20.8, -27.0, 18.5)])
    plate = plate - ruts
    base = _clip(U([plate, wagon, tent]), hx, hy)

    zt_l = GP + hw
    prof = roof_profile(ri, zt_l, 4.6, (55.0, 45.0))
    roof, _, _ = felt_roof(ri, R, zt_l, prof, t=2.0, eave=1.4, ropes=8, poles=20, scrolls=6)
    return {"base": base, "roof": _clip(place(roof), hx, hy)}


# ================================================================== #167 Supply Cart Circle
def _cart(L, W, r, axles, shields, pole=0.0, prop=False):
    """Cart along X (local), outer side -Y, centred on the origin: plank bed L x W on axles at the X
    offsets `axles`, wheels of radius r outside the bed, slatted side rails and tailboards, and on
    the outer side a raised screen (posts, a mid rail and a top rail) with round shields of the given
    kinds hung on it, overlapping. pole > 0 adds a drawbar (two axles) or a pair of shafts (one axle)
    reaching that far past the +X end, down to the grass or (prop) onto a forked prop.
    Returns (solid, info): info has the bed floor height 'zf', the axle height 'zax', the wheel plane
    offset 'yw' and the screen top 'zs'."""
    w = fdm_pick(1.4, 1.6)
    zw = GP - 0.4
    zax = zw + r
    ar = fdm_pick(0.6, 0.7)
    zb = zax + 1.7               # clear of the wheel naves
    bt = fdm_pick(1.0, 1.2)
    zf = zb + bt
    hb = 3.0
    yw = W / 2 + 1.3 + w / 2
    pw = fdm_pick(0.8, 1.2)
    zs = 20.4
    parts = [box(-L / 2, L / 2, -W / 2, W / 2, zb, zf)]
    cuts = [box(-L / 2 - 1, L / 2 + 1, y - 0.15, y + 0.15, zf - 0.25, zf + 1) for y in np.arange(-W / 2 + 1.8, W / 2 - 1.0, 1.8)]
    parts[0] = parts[0] - U(cuts)
    for xa in axles:
        parts.append(box(xa - 0.9, xa + 0.9, -W / 2 + 0.3, W / 2 - 0.3, zax - 0.2, zb + 0.1))
        parts.append(cyl_y(xa, zax, ar, -yw - w * 1.05, yw + w * 1.05, 12))
        for sy in (-1, 1):
            parts.append(big_wheel(xa, sy * yw, zw, r, w, spokes=8))
    for sy in (-1, 1):
        y = sy * (W / 2 - pw / 2)
        parts.append(box(-L / 2, L / 2, y - pw / 2, y + pw / 2, zf + hb - pw, zf + hb))
        for xk in np.linspace(-L / 2 + pw / 2, L / 2 - pw / 2, max(3, int(L / 3.2))):
            parts.append(box(xk - pw / 2, xk + pw / 2, y - pw / 2, y + pw / 2, zf - 0.1, zf + hb))
    for sx in (-1, 1):
        x = sx * (L / 2 - pw / 2)
        parts.append(box(x - pw / 2, x + pw / 2, -W / 2, W / 2, zf - 0.1, zf + hb * 0.6))
    # shield screen on the outer side
    ys = -W / 2 - pw / 2
    xs = np.linspace(-L / 2 + pw / 2, L / 2 - pw / 2, len(shields) + 1)
    for xk in xs:
        parts.append(box(xk - pw / 2, xk + pw / 2, ys - pw / 2, ys + pw / 2, zb - 0.1, zs))
    parts.append(box(-L / 2, L / 2, ys - pw / 2, ys + pw / 2, zs - pw - 0.2, zs))
    parts.append(box(-L / 2, L / 2, ys - pw / 2, ys + pw / 2, 14.6, 14.6 + pw))
    rs = min(3.7, (L / len(shields)) * 0.72)
    for i, kind in enumerate(shields):
        xc = (xs[i] + xs[i + 1]) / 2
        yo = ys - pw / 2 - (0.0 if i % 2 else 1.0)
        sh = round_shield(rs, kind).rotate((7.0, 0, 0)).translate((xc, yo, zs - 1.0 - rs))
        sw_ = fdm_pick(0.9, 1.2)
        strap = box(xc - sw_ / 2, xc + sw_ / 2, yo - 0.4, ys + pw / 2, zs - pw - 0.6, zs + fdm_pick(0.5, 0.7))
        parts += [sh, strap]
    if pole > 0:
        if len(axles) > 1:
            rp = config.r_haft(fdm_pick(0.7, 0.8))
            parts.append(rod((axles[-1], 0, zax), (L / 2 + pole, 0, GP + rp - 0.25), rp, 12))
        else:
            sr = config.r_haft(fdm_pick(0.55, 0.65))
            ze = GP + 3.4 if prop else GP + sr - 0.25
            for sy in (-1, 1):
                parts.append(rod((L / 2 - 1.0, sy * (W / 2 - 0.6), zb + 0.2), (L / 2 + pole, sy * (W / 2 - 1.4), ze), sr, 10))
            if prop:
                xe = L / 2 + pole - 0.6
                parts.append(cyl_y(xe, ze, sr, -(W / 2 - 1.0), W / 2 - 1.0, 10))
                for sy in (-1, 1):
                    parts.append(rod((xe, sy * 0.8, ze), (xe + 1.6, sy * 2.2, GP - 0.1), config.r_haft(0.5), 8))
    return U(parts), {"zf": zf, "zax": zax, "yw": yw, "zs": zs, "w": w}


def _sack(x, y, z, ang, s_=1.0):
    """Tied grain sack lying on z: a lumpy body, a gathered neck and a cord."""
    s = Manifold.sphere(1.0, 16)
    body = Manifold.batch_hull([s.scale((1.6, 1.3, 1.1)).translate((-0.6, 0, 1.1)), s.scale((1.3, 1.2, 1.0)).translate((0.9, 0, 1.0))])
    neck = Manifold.batch_hull([s.scale((0.55, 0.55, 0.5)).translate((2.0, 0, 1.0)), s.scale((0.6, 0.75, 0.6)).translate((2.9, 0, 1.0))])
    cord = cyl_x(0, 1.0, 0.65, 2.0, 2.0 + fdm_pick(0.5, 0.7), 12)
    return U([body, neck, cord]).scale((s_, s_, s_)).rotate((0, 0, ang)).translate((x, y, z - 0.1))


def _cask(x, y, z, L, r):
    """Water cask lying along X on two chocks: bulged staves with stave grooves (resin) and hoops."""
    sg = config.seg(32)
    prof = [(0, -L / 2), (r * 0.86, -L / 2), (r, -L / 4), (r, L / 4), (r * 0.86, L / 2), (0, L / 2)]
    m = Manifold.revolve(CrossSection([prof]), sg)
    for zh in (-L / 2 + 0.7, -L / 4, L / 4, L / 2 - 0.7):
        rh = r if abs(zh) <= L / 4 else r * 0.92
        hw_ = fdm_pick(0.65, 1.05)
        m = m + cyl(0, 0, zh - hw_ / 2, rh + 0.25, hw_, sg)
    if not config.FDM:
        m = m - U([box(r - 0.25, r + 1, -0.15, 0.15, -L / 2 + 1.2, L / 2 - 1.2).rotate((0, 0, 360.0 * k / 12)) for k in range(12)])
    m = m.rotate((0, 90, 0)).translate((x, y, z + r - 0.4))
    chocks = [box(x + sx * L / 4 - 0.6, x + sx * L / 4 + 0.6, y - r * 0.8, y + r * 0.8, z - 0.1, z + 0.9) for sx in (-1, 1)]
    bung = cyl(x, y, z + 2 * r - 0.7, 0.55, 0.8, 12)
    return U([m, bung] + chocks)


def _felt_bale(x, y, z, L, r, ang=90.0):
    """Rolled felt bale bound with three cords, settled 0.4 mm into what it lies on (below the plank joints)."""
    return bedroll(x, y, z - 0.4, L, r=r, ang=ang)


def _lattice_bundle(x, y, z, L, H, n=4, ang=0.0):
    """Folded tent lattice wall: a bundle of crossing laths lying flat, L long by H wide, two layers
    clipped to a frame of edge laths, tied with two cords."""
    lr = fdm_pick(0.38, 0.6)
    parts = []
    pitch = L / n
    for k in range(-n - 1, n + 2):
        x0 = -L / 2 + k * pitch
        for sgn, zz in ((1, lr * 0.7), (-1, lr * 2.3)):
            a, d = np.array([x0, -H / 2]), np.array([sgn * H, H])
            ts = [0.0, 1.0]
            for i, (lo, hi) in enumerate(((-L / 2, L / 2), (-H / 2, H / 2))):
                if abs(d[i]) < 1e-9:
                    continue
                t0, t1 = sorted(((lo - a[i]) / d[i], (hi - a[i]) / d[i]))
                ts = [max(ts[0], t0), min(ts[1], t1)]
            if ts[1] - ts[0] < 0.05:
                continue
            p, q = a + d * ts[0], a + d * ts[1]
            parts.append(rod((p[0], p[1], z + zz), (q[0], q[1], z + zz), lr, 10))
    ew = lr * 1.7
    zt = z + lr * 3.6
    parts += [box(-L / 2, L / 2, -H / 2 - 0.1, -H / 2 + ew, z - 0.1, zt), box(-L / 2, L / 2, H / 2 - ew, H / 2 + 0.1, z - 0.1, zt),
              box(-L / 2 - 0.1, -L / 2 + ew, -H / 2, H / 2, z - 0.1, zt), box(L / 2 - ew, L / 2 + 0.1, -H / 2, H / 2, z - 0.1, zt)]
    cr = fdm_pick(0.42, 0.55)
    for xb in (-L / 4, L / 4):
        ov = fdm_pick(0.35, 0.8)
        parts.append(box(xb - cr, xb + cr, -H / 2 - ov, H / 2 + ov, z - 0.1, zt + 0.3))
    return U(parts).rotate((0, 0, ang)).translate((x, y, 0))


def _pole_bundle(x0, x1, y, z, n=7):
    """Bundle of tent roof poles along X, tied with two cords."""
    pr = fdm_pick(0.45, 0.6)
    parts = []
    offs = [(0, 0)] + [(math.cos(2 * math.pi * k / 6) * pr * 2, math.sin(2 * math.pi * k / 6) * pr * 2) for k in range(n - 1)]
    for i, (oy, oz) in enumerate(offs):
        d = 0.6 * ((i * 37) % 5) / 5
        parts.append(cyl_x(y + oy, z + pr * 3 + oz, pr, x0 + d, x1 - d * 0.5, 10))
    cr = pr * 3 + fdm_pick(0.35, 0.5)
    for xb in (x0 + (x1 - x0) * 0.25, x0 + (x1 - x0) * 0.7):
        cw = fdm_pick(0.4, 0.55)
        parts.append(cyl_x(y, z + pr * 3, cr, xb - cw, xb + cw, 16))
    return U(parts)


def _covered_load(L, W, z, rng):
    """Load under a felt cover: a rounded hump with draped edges and seams, lashed with crossing ropes."""
    s = Manifold.sphere(1.0, 24)
    h = 4.6
    hump = Manifold.batch_hull([s.scale((1.8, W / 2 - 0.4, h)).translate((sx * (L / 2 - 2.2), 0, z)) for sx in (-1, 1)])
    hump = hump ^ box(-L / 2, L / 2, -W / 2, W / 2, z - 0.6, z + 20)
    parts = [hump]
    rr = fdm_pick(0.4, 0.6)
    for x0, x1 in ((-L / 2 + 1.2, L / 2 - 1.2), (L / 2 - 1.2, -L / 2 + 1.2)):     # crossing lashings over the top
        pts = []
        for t in np.linspace(0, 1, 11):
            xx = x0 + (x1 - x0) * t
            yy = -W / 2 + 0.6 + (W - 1.2) * t
            zz = z + h * math.sqrt(max(0.0, 1 - (yy / (W / 2 - 0.4)) ** 2)) * 0.98 if abs(yy) < W / 2 - 0.4 else z + 0.5
            pts.append((xx, yy, zz + rr * 0.3))
        parts.append(_polyrod(pts, rr, 10))
    for xb in (-L / 4, L / 4):                     # cords round the load
        pts = []
        for t in np.linspace(-1, 1, 11):
            yy = t * (W / 2 - 0.45)
            pts.append((xb, yy, z + h * math.sqrt(max(0.0, 1 - (yy / (W / 2 - 0.4)) ** 2)) * 0.98 + rr * 0.3))
        parts.append(_polyrod(pts, rr, 10))
    if not config.FDM:                             # felt panel seams
        for xs_ in (-L / 6, L / 6 + 1.0):
            parts[0] = parts[0] - box(xs_ - 0.15, xs_ + 0.15, -W, W, z + 1.0, z + 20)
    return U(parts)


def _arrow_basket(x, y, z, rng):
    """Round wicker basket of arrows: woven rings on the basket and a sheaf of fletched shafts."""
    sg = config.seg(32)
    parts = [cyl(x, y, z - 0.1, 1.9, 3.6, sg, r2=2.2)]
    cr = fdm_pick(0.3, 0.5)
    for zz in np.arange(z + 0.5, z + 3.2, cr * 2.2):
        rr = 1.9 + 0.3 * (zz - z) / 3.6
        parts.append(Manifold.revolve(CrossSection.circle(cr, 8).translate((rr, 0)), sg).translate((x, y, zz)))
    for k in range(9):
        a = 2 * math.pi * k / 9 + rng.uniform(-0.2, 0.2)
        rr = 1.1 if k else 0.0
        b = (x + rr * math.cos(a), y + rr * math.sin(a), z + 3.0)
        t = (b[0] + rr * 0.35 * math.cos(a), b[1] + rr * 0.35 * math.sin(a), z + 3.0 + rng.uniform(4.6, 5.4))
        parts.append(arrow(t, b, embed=0.4))
    return U(parts)


def cart_train(seed=167):
    rng = np.random.default_rng(seed)
    hx, hy = 1.5 * G, G
    fire = [(-14.6, 11.2), (14.6, 11.2)]            # firing positions (25.4 mm bases)
    rf = 12.95

    # left: two-wheeled cart with sacks and a water cask, shafts run under the middle cart
    cL, aL = (-25.6, -9.2), -18.0
    m1, i1 = _cart(15.0, 8.4, 5.0, (0.0,), ("wicker", "boss", "wicker"), pole=6.4)
    z1 = i1["zf"]
    load1 = [_sack(-5.4, 1.6, z1, 20.0), _sack(-5.0, -1.8, z1, -15.0), _sack(-4.6, 0.6, z1 + 1.3, 80.0, 0.9),
             _cask(3.2, 0.0, z1, 6.6, 2.2)]
    cart1 = U([m1] + load1).rotate((0, 0, aL)).translate((cL[0], cL[1], 0))

    # middle: four-wheeled cart with rolled felts, folded lattice walls and roof poles
    cM, aM = (0.0, -13.6), 0.0
    m2, i2 = _cart(20.0, 9.0, 5.0, (-6.4, 6.4), ("boss", "wicker", "scroll", "wicker"), pole=11.0)
    z2 = i2["zf"]
    load2 = [_felt_bale(-6.0, 0.0, z2, 8.0, 1.9), _felt_bale(-2.4, 0.0, z2, 8.0, 1.9), _felt_bale(-4.1, 0.0, z2 + 3.2, 7.6, 1.8),
             _lattice_bundle(4.6, 0.0, z2, 8.4, 7.6, n=4),
             _lattice_bundle(4.6, 0.0, z2 + 1.9, 8.4, 7.2, n=4, ang=4.0),
             _pole_bundle(-3.0, 13.4, 1.8, z2 + 3.4)]
    cart2_ = U([m2] + load2).translate((cM[0], cM[1], 0))

    # right: two-wheeled cart with a felt-covered load, shafts on a forked prop
    cR, aR = (24.4, -9.4), 18.0
    m3, i3 = _cart(14.0, 8.4, 5.0, (0.0,), ("scroll", "wicker", "boss"), pole=4.6, prop=True)
    z3 = i3["zf"]
    load3 = [_covered_load(12.4, 7.2, z3, rng)]
    cart3 = U([m3] + load3).rotate((0, 0, aR)).translate((cR[0], cR[1], 0))

    parts = [cart1, cart2_, cart3]
    # wheels chained (left to middle) and roped (middle to right) on the outer side
    zax = i2["zax"]
    pa = _xf((2.6, -i1["yw"], zax + 1.0), aL, cL)
    pb = _xf((-6.4 - 2.6, -i2["yw"], zax + 1.0), aM, cM)
    parts.append(chain(pa, pb, sag=1.6))
    pc = _xf((6.4 + 2.6, -i2["yw"], zax + 1.0), aM, cM)
    pd = _xf((-2.6, -i3["yw"], zax + 1.0), aR, cR)
    parts.append(rope(pc, pd, sag=1.4))
    # arrows stuck in the shields and in the grass in front
    for c_, a_, xl in ((cL, aL, -2.5), (cM, aM, -2.0), (cM, aM, 7.2), (cR, aR, 2.4)):
        yl = -(9.0 / 2 + 0.6 + 1.1)
        hd = _xf((xl, yl - 0.6, 15.6), a_, c_)
        tl = _xf((xl + 1.2, yl - 4.4, 19.0), a_, c_)
        parts.append(arrow(tl, hd, embed=0.8))
    for (x, y, dx) in ((-31.0, -20.6, 1.0), (-8.0, -21.6, -1.0), (9.5, -21.6, 1.0), (31.5, -19.0, -1.0)):
        parts.append(arrow((x + dx * 3.6, y - 1.6, GP + 6.4), (x, y, GP + 0.6), embed=0.8))
    # inside the arc: an arrow basket, a standard with an eagle banner, a quiver against the middle cart
    parts.append(_arrow_basket(0.0, -2.6, GP, rng))
    parts.append(standard(0.0, 21.4, GP, 38.0, rng, banner=(5.6, 10.0)))
    parts.append(quiver(-6.0, -5.2, GP - 0.3, L=6.4, lean=(-16.0, 0.0, 0.0), az=0.0))
    carts = U(parts)

    keep = (U([cyl(x, y, -1, rf, 40, 64) for x, y in fire]) + box(-hx, hx, -hy, -2.0, -1, 40)
            + cyl(0.0, 21.4, -1, 3.0, 50, 16) + cyl(0.0, -2.6, -1, 3.0, 50, 16))
    keep = keep + U([box(c[0] - 13.0, c[0] + 13.0, c[1] - 11.0, c[1] + 11.0, -1, 40) for c in (cL, cR)])
    plate = grass_plate(hx, hy, rng, keep, tufts=10, stones=2,
                        trampled=[(0.0, 9.0, 2.6, 6.0)],
                        prints=[(-37.0, -16.5, -37.0, 6.0), (37.0, -2.0, 37.0, 20.0)])
    # firing positions: two flat 25.9 mm discs sunk 0.3 mm, ringed by a raised edge of trodden earth
    rim = fdm_pick(0.8, 1.2)
    pos = []
    for x, y in fire:
        plate = plate - cyl(x, y, GP - 0.3, rf, 1.0, config.seg(96))
        pos.append(cyl(x, y, GP - 0.35, rf + rim, 0.6, config.seg(96)) - cyl(x, y, GP - 1, rf, 3, config.seg(96)))
    base = _clip(U([plate, carts] + pos), hx, hy)
    return {"base": base}


STEPPE_WAGONS = {
    "steppe_tent_wagon": ("Rolling Tent Wagon", (3, 2), tent_wagon),
    "steppe_cart_train": ("Supply Cart Circle", (3, 2), cart_train),
}

tent_wagon.open_view = (("roof",),)
tent_wagon.open_el = 72.0
cart_train.open_view = ((),)
cart_train.open_el = 60.0


# /// mesh_viewer
# {"path": "dnd-minis/src/village/steppe_wagons.py",
#  "items": [
#   {"id": "village:steppe_cart_train", "name": "Supply Cart Circle", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/steppe_cart_train.jpg", "function": "cart_train",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_tent_wagon", "name": "Rolling Tent Wagon", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/steppe_tent_wagon.jpg", "function": "tent_wagon",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}}
#  ]}
# ///
