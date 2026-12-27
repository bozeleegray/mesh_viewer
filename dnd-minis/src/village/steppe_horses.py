"""Steppe Nomad Camp (#162), batch 3: the horse lines, the round corral and the saddler's open-sided
tent, built on the set kit (village/steppe_kit.py).

  steppe_horse_lines  Horse Lines (#168, 3x1): a high rope line on four posts (forked middle posts,
                      knobbed end posts with guy ropes to pegs); three standings marked by trampled
                      earth with hoof prints, a lead rope with a halter ring and a hanging board with
                      a horse relief each, divided by bail poles on stakes; behind the line a hay
                      heap at each standing, two big hay heaps, a log water trough with a bucket and
                      a saddle rack with three saddles. One piece.
  steppe_corral       Horse Corral (#175, 3x3): a round pole fence (13 posts, three lashed rails) with
                      a full-height gate swung open on rope hinges between two taller gate posts
                      that carry horsehair tassels; inside, trampled earth sunk into the grass with a
                      deeper worn track, hoof prints and clods, and a snubbing post with a rope wound
                      round it; outside, a tack rail with a saddle, a bridle and a blanket, and two
                      lasso poles leaning on it. One piece.
  steppe_saddler      Saddler's Tent (#176, 2x2): an open-sided round tent (six painted posts, a felt
                      valance with a rope band, the felt walls rolled up and tied under it); inside,
                      a saddle on a forming stand, a stitching bench with a clamp holding leather and
                      tools on the seat, a strap rack with straps, a bridle, a rope coil and a flask,
                      a chest with a bare saddle tree, a pallet of hides, a bucket and a rug; outside,
                      two hide stretching frames, a hide pegged out on the ground and a soaking tub.
                      Pieces: base, roof (removable, on the kit's ring lip).

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.desert_kit import ring_lip
from village.steppe_kit import (GP, chest, cloud_scroll, felt_roof, felt_rug, frame, grass_plate, hoof_print, horse_relief,
                                roof_profile, rope_coil, saddle, saddle_blanket, standard, stone)
from village.tannery import _drying_frame, _hide_outline
from village.vkit import G, T, U, box, cyl, cyl_x, rod


def _clip(m, hx, hy):
    return m ^ box(-hx, hx, -hy, hy, -1, 300)


# ------------------------------------------------------------------ shared parts
def _rope(pts, rr, closed=False):
    """Rope through the points: rods joined by spheres."""
    pts = [tuple(float(c) for c in p) for p in pts]
    if closed:
        pts = pts + [pts[0]]
    parts = [rod(p, q, rr, 8) for p, q in zip(pts[:-1], pts[1:]) if math.dist(p, q) > 0.05]
    joints = pts[1:] if closed else pts[1:-1]
    return U(parts + [Manifold.sphere(rr, 8).translate(p) for p in joints])


def _sag(p0, p1, sag, n=10):
    """Points of a rope hung from p0 to p1, sagging sag mm at mid-span."""
    p0, p1 = np.asarray(p0, float), np.asarray(p1, float)
    return [p0 + (p1 - p0) * t - np.array([0, 0, 4 * sag * t * (1 - t)]) for t in np.linspace(0, 1, n + 1)]


def _lashing(x, y, z, r, turns=2):
    """Rope lashing: `turns` wraps round a vertical post of radius r, centred at height z."""
    lr = fdm_pick(0.35, 0.55)
    turns = 1 if config.FDM else turns          # FDM: one thick turn instead of two thin ones with a slit between
    ring = Manifold.revolve(CrossSection.circle(lr, 8).translate((r + lr * 0.4, 0)), 20)
    return U([ring.translate((x, y, z + (k - (turns - 1) / 2) * lr * 1.8)) for k in range(turns)])


def _ring(R, cr, axis="y"):
    """Torus of radius R and tube radius cr centred on the origin, its axis along X, Y or Z."""
    m = Manifold.revolve(CrossSection.circle(cr, 8).translate((R, 0)), 20)
    return {"x": m.rotate((0, 90, 0)), "y": m.rotate((90, 0, 0)), "z": m}[axis]


def _loop(c, a, b, plane, cr, n=14):
    """Closed rope loop: an ellipse of semi-axes a (horizontal) and b (vertical) round the point c, in the
    XZ or YZ plane (a ring flattened this way keeps its rope thickness, unlike a scaled torus)."""
    c = np.asarray(c, float)
    h = np.array([1.0, 0, 0]) if plane == "xz" else np.array([0, 1.0, 0])
    pts = [c + h * a * math.cos(t) + np.array([0, 0, b * math.sin(t)]) for t in np.linspace(0, 2 * math.pi, n, endpoint=False)]
    return _rope(pts, cr, closed=True)


def _post(x, y, z0, h, r, rng=None, knob=True, collar=True):
    """Pole post dug in below z0 (earth collar at its foot) with a rounded top or a turned knob."""
    parts = [cyl(x, y, z0 - 1.0, r, h + 1.0, config.seg(20), r2=r * 0.94)]
    zt = z0 + h
    if knob:
        parts += [cyl(x, y, zt - 0.2, r * 0.7, 0.8, config.seg(20)),
                  Manifold.sphere(r * 1.05, config.seg(20)).scale((1, 1, 0.8)).translate((x, y, zt + 1.2))]
    else:
        parts.append(Manifold.sphere(r * 0.94, config.seg(20)).scale((1, 1, 0.45)).translate((x, y, zt)))
    if collar:
        parts.append(Manifold.sphere(1.0, config.seg(24)).scale((r + 1.3, r + 1.3, 0.7)).translate((x, y, z0 - 0.15)))
    return U(parts)


def _hay(x, y, z, r, rng, h=0.6):
    """Heap of hay: a flattened dome with loose tufts on top and straws lying over it and round its foot."""
    s = Manifold.sphere(1.0, config.seg(32))
    ry = r * 0.85
    parts = [s.scale((r, ry, r * h)).translate((x, y, z))]
    for _ in range(5):
        a, f = rng.uniform(0, 2 * math.pi), rng.uniform(0.2, 0.55)
        parts.append(s.scale((r * 0.42, r * 0.36, r * h * 0.55)).translate(
            (x + math.cos(a) * r * f, y + math.sin(a) * ry * f, z + r * h * 0.66)))
    sr = fdm_pick(0.3, 0.55)

    def surf(f, a):
        return (x + math.cos(a) * r * f, y + math.sin(a) * ry * f, z + r * h * math.sqrt(max(0.0, 1 - f * f)) - sr * 0.45)
    for _ in range(int(r * 5)):
        a, f = rng.uniform(0, 2 * math.pi), rng.uniform(0.25, 0.85)
        p, q = surf(f, a), surf(min(0.9, max(0.15, f + rng.uniform(-0.2, 0.2))), a + rng.uniform(-0.45, 0.45))
        if math.dist(p, q) > 0.6:
            parts.append(rod(p, q, sr, 6))
    for _ in range(int(r * 2)):                                   # straws dropped round the heap
        a, b = rng.uniform(0, 2 * math.pi), rng.uniform(0, 2 * math.pi)
        f = rng.uniform(0.95, 1.2)
        p = (x + math.cos(a) * r * f, y + math.sin(a) * ry * f, z + sr * 0.4)
        L = rng.uniform(1.2, 2.0)
        parts.append(rod(p, (p[0] + math.cos(b) * L, p[1] + math.sin(b) * L, z + sr * 0.4), sr, 6))
    return U(parts) ^ box(x - 2 * r, x + 2 * r, y - 2 * r, y + 2 * r, z - 0.6, z + 3 * r)


def _rack_saddle(x, y, z, ang=90.0, drop=4.0):
    """Kit saddle (seat, pommel and cantle) with its long axis at ang degrees, for a saddle on a rail or a
    stand: its side flaps hang down as felt slabs and the stirrups hang drop mm below the seat."""
    s = saddle(0, 0, 0) ^ box(-1.25, 1.25, -9, 9, -3, 9)       # the kit's flaps and stirrups lie flat; replaced below
    sr = fdm_pick(0.36, 0.6)
    ft = fdm_pick(0.7, 1.1)
    parts = [s]
    for sx in (-1, 1):
        def slab(xi, y0, y1, z0, z1):
            xa, xb = sorted((sx * xi, sx * (xi + ft)))
            return box(xa, xb, y0, y1, z0, z1)
        parts.append(Manifold.batch_hull([slab(1.0, -2.7, 2.7, 0.4, 1.4), slab(1.6, -2.1, 2.1, -2.6, -2.2)]))
        xs = sx * (1.6 + ft)
        parts.append(rod((xs, 0.6, -1.4), (sx * 2.4, 0.6, -drop), sr, 8))
        ring = _ring(0.95, sr, "x").scale((1, 1.2, 1)).translate((sx * 2.4, 0.6, -drop - 0.8))
        parts += [ring, box(sx * 2.4 - 0.45, sx * 2.4 + 0.45, 0.6 - 1.0, 0.6 + 1.0, -drop - 1.95, -drop - 1.95 + fdm_pick(0.6, 1.0))]
    return U(parts).rotate((0, 0, ang - 90)).translate((x, y, z))


def _bucket(x, y, z, r=1.6, h=3.0, water=True):
    """Leather bucket: tapered body with a stitched seam, a rolled rim, water inside and a rope handle."""
    w = fdm_pick(0.6, 1.0)
    body = cyl(x, y, z - 0.2, r * 0.85, h + 0.2, config.seg(28), r2=r)
    body = body - cyl(x, y, z + h - (0.7 if water else h - 0.6), r - w, 3, config.seg(28))
    rim = Manifold.revolve(CrossSection.circle(fdm_pick(0.35, 0.5), 8).translate((r, 0)), config.seg(28)).translate((x, y, z + h - 0.1))
    seam = rod((x + r * 0.86, y, z + 0.2), (x + r * 0.99, y, z + h - 0.3), fdm_pick(0.3, 0.5), 8)
    hr = config.r_haft(0.4)
    pts = [(x - r, y, z + h - 0.2)] + [(x - r * math.cos(t), y, z + h + 1.6 * math.sin(t)) for t in np.linspace(0.3, math.pi - 0.3, 6)] + [(x + r, y, z + h - 0.2)]
    return U([body, rim, seam, _rope(pts, hr)])


# ================================================================== #168 Horse Lines
def _lead(x, y, zl):
    """Lead rope knotted on the line and hanging, a halter ring on its end and a short tail."""
    rr = fdm_pick(0.42, 0.55)
    parts = [Manifold.sphere(rr * 2.0, 12).scale((1.0, 1.0, 1.3)).translate((x, y, zl - 0.5))]
    pts = [(x, y, zl - 0.5), (x + 0.4, y - 0.3, zl - 4.0), (x + 0.3, y - 0.5, zl - 7.4)]
    parts.append(_rope(pts, rr))
    parts.append(_ring(1.15, rr, "y").translate((x + 0.3, y - 0.5, zl - 7.4 - 1.0)))
    parts.append(_rope([(x, y, zl - 0.5), (x - 0.5, y - 0.2, zl - 3.2)], rr))
    return U(parts)


def _tag(x, y, zl):
    """Standing marker: a painted board with a horse relief hung under the line on two cords."""
    bt = fdm_pick(0.9, 1.2)
    w, h = 5.6, 4.4
    zt = zl - 1.6
    cr = fdm_pick(0.32, 0.5)
    parts = [box(x - w / 2, x + w / 2, y - bt / 2, y + bt / 2, zt - h, zt)]
    for sx in (-1, 1):
        parts.append(rod((x + sx * 1.8, y, zt - 0.3), (x + sx * 0.5, y, zl), cr, 8))
    fb = 0.35                             # painted border (resin) and a horse on both faces
    win = box(x - w / 2 + 0.3 + fb * 1.6, x + w / 2 - 0.3 - fb * 1.6, y - 2, y + 2, zt - h + 0.3 + fb * 1.6, zt - 0.3 - fb * 1.6)
    for s in (-1, 1):
        yf = y + s * bt / 2
        if not config.FDM:
            parts.append(box(x - w / 2 + 0.3, x + w / 2 - 0.3, min(yf, yf + s * fb) - 0.05, max(yf, yf + s * fb) + 0.05,
                             zt - h + 0.3, zt - 0.3) - win)
        fr = frame((x, yf, zt - h / 2), (-s, 0, 0), (0, 0, 1))
        parts.append(cloud_scroll(fr, 4.6) if config.FDM else horse_relief(fr, 3.9))     # FDM: the horse's legs would print as blobs
    return U(parts)


def _log_trough(x0, x1, y, z, rng, r=3.0):
    """Hollowed log trough resting on two chocks, water standing in it, end grain rings on its ends."""
    sg = config.seg(40)
    zc = z + r + 0.9
    top = zc                            # cut at the axis: square rim, no overhanging lip
    w = fdm_pick(0.9, 1.4)
    log = cyl_x(y, zc, r, x0, x1, sg) ^ box(x0 - 1, x1 + 1, y - r - 1, y + r + 1, z - 0.4, top)
    zw = top - 0.6
    we = fdm_pick(1.2, 1.6)
    hollow = cyl_x(y, zc, r - w, x0 + we, x1 - we, sg) ^ box(x0, x1, y - r, y + r, zw, top + 1)
    log = log - hollow
    parts = [log]
    if not config.FDM:                  # adze marks along the outside and end grain rings
        cuts = []
        for k in range(int((x1 - x0) / 2.4)):
            xx = x0 + 1.4 + k * 2.4 + rng.uniform(-0.3, 0.3)
            for s in (-1, 1):
                cuts.append(box(-0.15, 0.15, -0.5, 0.5, -1.2, 1.2).rotate((0, 0, 20 * s)).translate((xx, y + s * r * 0.92, zc - 0.6)))
        for xe in (x0, x1):
            for rr in (0.9, 1.7, 2.4):
                cuts.append(_ring(rr, 0.15, "x").translate((xe, y, zc)))
        parts[0] = log - U(cuts)
    for xx in (x0 + 2.0, x1 - 2.0):     # chock blocks with wedges at their sides
        parts.append(box(xx - 1.0, xx + 1.0, y - r + 0.4, y + r - 0.4, z - 0.3, z + 1.9))
        for s in (-1, 1):
            parts.append(box(xx - 0.8, xx + 0.8, y + s * (r - 0.6) - 0.8, y + s * (r - 0.6) + 0.8, z - 0.3, z + 2.6))
    if not config.FDM:                  # ripple rings on the water
        xm = (x0 + x1) / 2 + rng.uniform(-2, 2)
        hw = math.sqrt(max(0.0, (r - w) ** 2 - (zw - zc) ** 2))
        for rr in (0.8, 1.5):
            ring = Manifold.revolve(CrossSection.circle(0.18, 6).translate((rr, 0)), 24).translate((xm, y, zw))
            parts.append(ring ^ box(x0 + 1.3, x1 - 1.3, y - hw + 0.1, y + hw - 0.1, zw - 0.1, zw + 0.3))
    return U(parts)


def horse_lines(seed=168):
    rng = np.random.default_rng(seed)
    hx, hy = 1.5 * G, G / 2
    yl, zl = -1.0, GP + 30.0                     # rope line
    px = (-33.0, -12.7, 12.7, 33.0)              # posts
    xs = (-22.85, 0.0, 22.85)                    # standing centres
    rr = fdm_pick(0.7, 0.8)
    # ground: three standings of trampled earth with hoof prints in front of the line
    trampled = [(x, -6.0, 9.0 if x == 0 else 8.0, 5.2) for x in xs]
    prints = []
    for x in xs:
        prints += [(x - 3.2, -10.6, x - 3.0, -4.2), (x + 3.0, -10.2, x + 3.4, -3.8)]
    keep = U([box(-35.0, 35.0, -2.8, 0.8, -1, 60),                       # under the line and posts
              box(-12.8, 12.8, 2.0, 12.5, -1, 60),                         # saddle rack
              box(16.4, 32.6, 3.5, 11.5, -1, 60), box(12.6, 17.2, 6.0, 11.0, -1, 60),   # trough, bucket
              box(-34.0, -16.5, 2.0, 12.0, -1, 60)]                        # hay
             + [cyl(x, 2.2, -1, 2.4, 60, 16) for x in xs]
             + [cyl(sx * 35.6, sy * 10.0 + yl, -1, 2.2, 60, 16) for sx in (-1, 1) for sy in (-1, 1)]
             + [cyl(sx * 12.7, -11.0, -1, 2.2, 60, 16) for sx in (-1, 1)])
    plate = grass_plate(hx, hy, rng, keep, tufts=16, stones=2, trampled=trampled, prints=prints)
    parts = [plate]
    # posts: knobbed end posts with lashed rope and guy ropes, forked middle posts carrying the line
    for x in px:
        if abs(x) > 20:
            parts.append(_post(x, yl, GP, zl + 2.6 - GP, 1.5, rng))
            parts.append(_lashing(x, yl, zl, 1.5 * 0.95))
            sx = 1 if x > 0 else -1
            parts.append(_rope([(x - sx * 1.2, yl - 0.6, zl - 0.6), (x - sx * 1.4, yl - 1.2, zl - 3.4), (x - sx * 1.0, yl - 1.4, zl - 5.8)], rr * 0.8))
            for sy in (-1, 1):                    # guy rope to a peg
                pg = (sx * 35.6, yl + sy * 10.0)
                pr = config.r_haft(0.6)
                parts += [rod((pg[0], pg[1], GP - 0.6), (pg[0] + sx * 0.7, pg[1] + sy * 0.7, GP + 2.4), pr, 10),
                          Manifold.sphere(pr * 1.5, 10).scale((1, 1, 0.7)).translate((pg[0] + sx * 0.75, pg[1] + sy * 0.75, GP + 2.5))]
                parts.append(_rope([(x + sx * 0.4, yl + sy * 0.8, zl + 1.6), (pg[0] + sx * 0.55, pg[1] + sy * 0.55, GP + 1.9)], fdm_pick(0.42, 0.55)))
        else:
            parts.append(_post(x, yl, GP, zl - 1.4 - GP, 1.3, rng, knob=False))
            tr = config.r_haft(0.6)
            for sy in (-1, 1):
                parts.append(rod((x, yl, zl - 1.8), (x, yl + sy * 1.75, zl + 1.6), tr, 10))
                parts.append(Manifold.sphere(tr, 10).translate((x, yl + sy * 1.75, zl + 1.6)))
            parts.append(_lashing(x, yl, zl - 3.2, 1.3 * 0.95))
    # the line: sagging between posts
    for xa, xb in zip(px[:-1], px[1:]):
        parts.append(_rope(_sag((xa, yl, zl), (xb, yl, zl), 0.9, 12), rr))
    # standings: lead rope with a halter ring and a marker board each; bail poles on stakes between
    def zline(x):
        for xa, xb in zip(px[:-1], px[1:]):
            if xa <= x <= xb:
                t = (x - xa) / (xb - xa)
                return zl - 4 * 0.9 * t * (1 - t)
        return zl
    for x in xs:
        parts.append(_lead(x - 2.6, yl, zline(x - 2.6)))
        parts.append(_tag(x + 3.0, yl, zline(x + 3.0)))
    bp = config.r_haft(0.7)
    for sx in (-1, 1):
        x = sx * 12.7
        parts.append(_post(x, -11.0, GP, 11.6, 0.9, rng, knob=False, collar=True))
        parts.append(rod((x, yl - 0.4, GP + 15.0), (x, -11.0, GP + 11.0), bp, 12))
        parts.append(_lashing(x, yl, GP + 15.0, 1.3 * 0.95))
        parts.append(_lashing(x, -11.0, GP + 10.6, 0.9 * 0.95, turns=1))
    # feed and water behind the line, a saddle rack between them
    for x in xs:
        parts.append(_hay(x, 2.2, GP, 1.9, rng, h=0.55))
    parts += [_hay(-27.6, 6.8, GP, 4.4, rng), _hay(-19.8, 8.6, GP, 2.6, rng)]
    parts.append(_log_trough(18.0, 31.0, 7.4, GP, rng))
    parts.append(_bucket(14.9, 8.6, GP))
    zr = GP + 9.5
    rrr = config.r_haft(0.8)
    rack = [cyl_x(7.2, zr, rrr, -12.4, 12.4, 16)]
    lr = config.r_haft(0.6)
    for x in (-11.2, 11.2):
        for sy in (-1, 1):
            rack.append(rod((x, 7.2, zr + 0.4), (x, 7.2 + sy * 3.0, GP - 0.4), lr, 10))
        rack.append(rod((x, 7.2 - 1.9, GP + 3.2), (x, 7.2 + 1.9, GP + 3.2), lr, 10))
        rack.append(_ring(rrr + 0.25, fdm_pick(0.35, 0.5), "x").translate((x, 7.2, zr)))
    for x in (-6.8, 0.0, 6.8):
        rack.append(_rack_saddle(x, 7.2, zr + rrr - 0.5, ang=0.0, drop=3.6))
    parts += rack
    return {"base": _clip(U(parts), hx, hy)}


# ================================================================== #175 Horse Corral
def _gate_leaf(L, z, rng):
    """Gate of poles in the local XZ plane, hinge stile at x = 1.6 and free stile at x = L; its foot
    rests on the ground at z. Stiles, four rails, a brace from the low hinge side to the high latch side."""
    sr, rr = config.r_haft(0.9), config.r_haft(0.7)
    parts = [rod((1.6, 0, z + 0.6), (1.6, 0, z + 24.0), sr, 12), rod((L, 0, z - 0.8), (L, 0, z + 23.6), sr, 12)]
    for zz in (z + 3.6, z + 10.4, z + 17.2, z + 23.0):
        parts.append(rod((0.9, 0, zz), (L + 0.7, 0, zz - 0.25), rr, 10))
    parts.append(rod((2.2, 0, z + 3.6), (L - 0.6, 0, z + 22.6), rr, 10))
    lr = fdm_pick(0.35, 0.5)
    for zz in (z + 6.0, z + 20.0):                 # rope hinges round the stile and the gate post
        pts = [(0.8 + 2.1 * math.cos(t), 1.6 * math.sin(t), zz) for t in np.linspace(0, 2 * math.pi, 12, endpoint=False)]
        parts.append(_rope(pts, lr, closed=True))
    return U(parts)


def _snub_post(x, y, z, rng):
    """Snubbing post: a stout post with a rope wound round its waist, the end trailing to a coil on the
    ground, chocked with stones in an earth collar."""
    r, h = 2.3, 24.0
    parts = [cyl(x, y, z - 1.2, r, h + 1.2, config.seg(40), r2=r * 0.88),
             Manifold.sphere(r * 0.88, config.seg(40)).scale((1, 1, 0.45)).translate((x, y, z + h)),
             Manifold.sphere(1.0, config.seg(32)).scale((r + 2.0, r + 2.0, 1.0)).translate((x, y, z - 0.3))]
    for k in range(5):
        a = 2 * math.pi * k / 5 + 0.4
        parts.append(stone(x + (r + 1.6) * math.cos(a), y + (r + 1.6) * math.sin(a), 0.9, rng, z=z - 0.1))   # equator below ground: no undercut
    rr = fdm_pick(0.5, 0.6)
    zh = z + 12.0

    def r_at(zz):                                    # post radius at height zz (it tapers to 0.88 r)
        return r * (1 - 0.12 * (zz - z + 1.2) / (h + 1.2))
    pts = []
    for i in range(55):
        t = i / 24.0
        a = 2 * math.pi * t
        rad = r_at(zh + 1.4 * t) + rr * 0.35         # rope sunk 0.65 of its radius into the worn post
        pts.append((x + rad * math.cos(a), y + rad * math.sin(a), zh + 1.4 * t))
    ae = 2 * math.pi * 54 / 24.0
    c, s = math.cos(ae), math.sin(ae)
    tail = [(x + (rad + d) * c + 0.6 * dd * s, y + (rad + d) * s - 0.6 * dd * c, zz)
            for d, dd, zz in ((1.2, 0.3, zh + 2.6), (2.6, 1.0, zh - 1.0), (3.6, 1.6, zh - 6.0), (4.4, 2.2, z + 3.0), (5.0, 2.6, z + rr - 0.2), (6.6, 3.0, z + rr - 0.2))]
    parts.append(_rope(pts + tail, rr))
    end = tail[-1]
    parts.append(rope_coil(end[0] + 1.4 * c, end[1] + 1.4 * s, z - 0.15, r=1.8, n=2))
    return U(parts)


def _rail_blanket(x0, x1, zr, rr, drop=5.0):
    """Felt blanket folded over a rail along X (y = 0, z = zr), hanging down both sides, with a hem band."""
    t = fdm_pick(0.8, 1.1)
    parts = []
    for s in (-1, 1):
        parts.append(Manifold.batch_hull([box(x0, x1, s * (rr + t / 2) - t / 2, s * (rr + t / 2) + t / 2, zr, zr + 0.01),
                                          box(x0 + 0.3, x1 - 0.3, s * (rr + 0.9) - t / 2, s * (rr + 0.9) + t / 2, zr - drop, zr - drop + 0.01)]))
        hb = fdm_pick(0.35, 0.5)
        yo = s * (rr + 0.9 + t / 2)                     # outer face of the hanging flap
        parts.append(box(x0 + 0.35, x1 - 0.35, min(yo - s * 0.5, yo + s * hb), max(yo - s * 0.5, yo + s * hb),
                         zr - drop + 0.6, zr - drop + fdm_pick(1.3, 1.8)))
    parts.append(cyl_x(0, zr, rr + t, x0, x1, 24) ^ box(x0 - 1, x1 + 1, -5, 5, zr, zr + 5))
    return U(parts)


def _bridle(x, zr, rr):
    """Bridle hung over a rail along X: headstall loop, browband, a bit with rings and a rein loop."""
    cr = fdm_pick(0.35, 0.55)
    R = 2.3
    zc = zr + rr + cr - R - 0.15
    parts = [_loop((x, 0, zc), R * 0.75, R, "yz", cr)]
    parts.append(rod((x, -R * 0.75 + 0.1, zc + 0.9), (x, R * 0.75 - 0.1, zc + 0.9), cr, 8))           # browband
    zb = zc - R + 0.2
    parts.append(rod((x, -1.8, zb), (x, 1.8, zb), cr, 8))                                              # bit
    for s in (-1, 1):
        parts.append(_ring(0.75, cr, "y").translate((x, s * 1.8, zb)))
    parts.append(_loop((x + 0.6, 0, zb - 2.4), 1.15, 2.85, "yz", cr))                                   # reins
    return U(parts)


def _lasso_pole(foot, over, L, loop_r=2.2):
    """Lasso pole: a long pole from foot leaning over the point `over`, a rope noose hanging at its tip."""
    pr = config.r_haft(0.7)
    f, o = np.asarray(foot, float), np.asarray(over, float)
    d = (o - f) / np.linalg.norm(o - f)
    tip = f + d * L
    parts = [rod(tuple(f), tuple(tip), pr, 12), Manifold.sphere(pr, 12).translate(tuple(tip))]
    cr = fdm_pick(0.38, 0.55)
    c = tip + np.array([0, 0, -loop_r - 0.1])
    pts = [c + np.array([loop_r * 0.8 * math.cos(t), 0, loop_r * math.sin(t)]) for t in np.linspace(0, 2 * math.pi, 14, endpoint=False)]
    parts.append(_rope(pts, cr, closed=True))
    parts.append(_rope([tip, tip + np.array([0.4, 0, -1.0]) - d * 2.5, tip - d * 6.0], cr))          # rope bound along the pole
    return U(parts)


def _tack_rail(L, z, rng):
    """Tack rail in a local frame: rail along X (-L/2..L/2) at y = 0; +Y faces the corral. A saddle
    astride it, a bridle and a folded blanket over it, two lasso poles leaning on it."""
    zr = z + 14.0
    pr, rr = 1.15, config.r_haft(0.8)
    parts = []
    for x in (-L / 2, L / 2):
        parts += [_post(x, 0, z, 15.4, pr, rng), _lashing(x, 0, zr, pr * 0.95)]
    parts.append(cyl_x(0, zr, rr, -L / 2 - 1.2, L / 2 + 1.2, 16))
    parts.append(_rack_saddle(-0.8, 0, zr + rr - 0.5, ang=0.0, drop=4.2))
    parts.append(_bridle(-L / 2 + 3.8, zr, rr))
    parts.append(_rail_blanket(3.3, 6.5, zr, rr))
    zp = zr + rr + config.r_haft(0.7) - 0.3
    parts.append(_lasso_pole((-6.8, -4.2, z - 0.6), (-7.4, 0.0, zp), 43.0))
    parts.append(_lasso_pole((6.6, -4.0, z - 0.6), (7.4, 0.0, zp), 40.0))
    return U(parts)


def _print(x, y, ang, z_top):
    """Hoof print cut 0.35 mm into a surface at z_top; in FDM a plain oval (the heel notch would leave a
    thin tongue of plate in the print)."""
    if config.FDM:
        c = Manifold.cylinder(0.85, 1.0, 1.0, 20).scale((1.05, 1.25, 1.0))
        return c.rotate((0, 0, ang)).translate((x, y, z_top - 0.35))
    return hoof_print(x, y, ang).translate((0, 0, z_top - GP))


def corral(seed=175):
    rng = np.random.default_rng(seed)
    hp = 1.5 * G
    Rf = 30.5                                         # fence post circle
    ga = 20.0                                         # gate half-angle (deg), gate at the front
    angs = [270 + ga + (360 - 2 * ga) * k / 12 for k in range(13)]
    Ri, r0, r1 = 28.8, 16.5, 24.5                     # trampled disc, worn track
    zi, zt = GP - 0.3, GP - 0.6
    # tack rail across the back-left corner
    Rt, at = 40.5, 135.0
    pa = [(Rt * math.cos(math.radians(at + s * 13.0)), Rt * math.sin(math.radians(at + s * 13.0))) for s in (-1, 1)]
    Lt = math.dist(*pa)
    mid = ((pa[0][0] + pa[1][0]) / 2, (pa[0][1] + pa[1][1]) / 2)
    rot = math.degrees(math.atan2(pa[1][1] - pa[0][1], pa[1][0] - pa[0][0]))
    tack_keep = box(-Lt / 2 - 3, Lt / 2 + 3, -6.5, 8.0, -1, 80).rotate((0, 0, rot)).translate((mid[0], mid[1], 0))
    keep = cyl(0, 0, -1, Rf + 3.0, 80, config.seg(96)) + tack_keep + box(-9.0, 9.0, -38.1, -27.0, -1, 80)
    plate = grass_plate(hp, hp, rng, keep, tufts=26, stones=5, trampled=[(0.0, -32.5, 7.5, 4.2)])
    sg = config.seg(128)
    cuts = [cyl(0, 0, zi, Ri, 3, sg), cyl(0, 0, zt, r1, 3, sg) - cyl(0, 0, zt - 1, r0, 5, sg)]
    rm = (r0 + r1) / 2                                 # hoof prints round the track, both directions
    pc = []                                            # print centres, kept 3 mm apart
    a, i = 0.0, 0
    while a < 2 * math.pi - 0.05:
        rr_ = rm + (1.0 if i % 2 else -1.0) * (1.6 + 0.6 * (i % 4 > 1)) + rng.uniform(-0.3, 0.3)
        if rng.random() > 0.15:
            pc.append((rr_ * math.cos(a), rr_ * math.sin(a)))
            cuts.append(_print(rr_ * math.cos(a), rr_ * math.sin(a), math.degrees(a) + (180 if i % 7 == 3 else 0)
                               + rng.uniform(-12, 12), zt))
        a += 2.6 / rm + rng.uniform(-0.01, 0.01)
        i += 1
    placed = 0
    for _t in range(600):                              # scattered prints on the rest of the trampled earth
        if placed >= 26:
            break
        rr_, a = rng.uniform(5.0, Ri - 1.6), rng.uniform(0, 2 * math.pi)
        q = (rr_ * math.cos(a), rr_ * math.sin(a))
        if r0 - 1.4 < rr_ < r1 + 1.4 or any(math.dist(q, c) < 3.0 for c in pc):
            continue
        pc.append(q)
        placed += 1
        cuts.append(_print(q[0], q[1], rng.uniform(0, 360), zi))
    plate = plate - U(cuts)
    parts = [plate]
    s = Manifold.sphere(1.0, 10)
    placed = 0
    for _t in range(800):                              # clods and pebbles on the trampled earth, off the prints and track edges
        if placed >= 80:
            break
        rr_, a = math.sqrt(rng.uniform(4.6 ** 2, (Ri - 1.2) ** 2)), rng.uniform(0, 2 * math.pi)
        q = (rr_ * math.cos(a), rr_ * math.sin(a))
        if any(abs(rr_ - e) < 1.2 for e in (r0, r1)) or any(math.dist(q, c) < 2.4 for c in pc):
            continue
        placed += 1
        zs = zt if r0 <= rr_ <= r1 else zi
        cr = fdm_pick(0.45, 0.6) * rng.uniform(1.0, 1.6)
        parts.append(s.scale((cr * rng.uniform(1.0, 1.4), cr, cr * 0.65)).rotate((0, 0, rng.uniform(0, 180)))
                     .translate((rr_ * math.cos(a), rr_ * math.sin(a), zs)))
    # fence: posts, three lashed rails per bay, taller gate posts with horsehair tassels
    pr = 1.25
    rail_r = fdm_pick(0.7, 0.75)
    zrs = (GP + 7.5, GP + 14.5, GP + 21.5)
    lr = fdm_pick(0.33, 0.6)
    for k, a in enumerate(angs):
        ar = math.radians(a)
        x, y = Rf * math.cos(ar), Rf * math.sin(ar)
        if k in (0, 12):
            parts += [_post(x, y, GP, 28.0, 1.5, rng), standard(x, y, GP, 30.6, rng)]
        else:
            parts.append(_post(x, y, GP, 24.5 + rng.uniform(-0.8, 0.8), pr * rng.uniform(0.94, 1.06), rng, knob=False))
        for zr in zrs:                                 # lashing round post and rails (FDM: one thicker turn)
            for dz in ((0.0,) if config.FDM else (-0.55, 0.55)):
                c, s_ = math.cos(ar), math.sin(ar)
                ra, rb = (pr + 1.4 + rail_r) / 2, pr + 0.1         # rope centre on the post and rail surfaces
                cx, cy = x + c * (1.4 + rail_r - pr) / 2, y + s_ * (1.4 + rail_r - pr) / 2
                pts = [(cx + ra * math.cos(t) * c - rb * math.sin(t) * s_, cy + ra * math.cos(t) * s_ + rb * math.sin(t) * c, zr + dz)
                       for t in np.linspace(0, 2 * math.pi, 10, endpoint=False)]
                parts.append(_rope(pts, lr, closed=True))
    Ro = Rf + 1.4
    da = math.degrees(0.9 / Ro)
    for k in range(12):
        a0, a1 = math.radians(angs[k] - da), math.radians(angs[k + 1] + da)
        for zr in zrs:
            z0, z1 = zr + rng.uniform(-0.3, 0.3), zr + rng.uniform(-0.3, 0.3)
            rr_ = rail_r * rng.uniform(0.95, 1.08)
            parts.append(rod((Ro * math.cos(a0), Ro * math.sin(a0), z0), (Ro * math.cos(a1), Ro * math.sin(a1), z1), rr_, 12))
    # the gate, swung open inward on the left gate post; a latch loop on the right post
    hinge = angs[12]
    hx_, hy_ = Rf * math.cos(math.radians(hinge)), Rf * math.sin(math.radians(hinge))
    Lg = 2 * Rf * math.sin(math.radians(ga)) - 2.4
    parts.append(_gate_leaf(Lg, zi, rng).rotate((0, 0, 68.0)).translate((hx_, hy_, 0)))
    lx, ly = Rf * math.cos(math.radians(angs[0])), Rf * math.sin(math.radians(angs[0]))
    parts.append(_ring(1.3, lr, "y").rotate((0, 0, angs[0])).translate((lx - 1.6, ly - 0.4, GP + 17.0)))
    parts.append(_lashing(lx, ly, GP + 18.4, 1.5 * 0.95))
    parts.append(_snub_post(0.0, 0.0, zi, rng))
    parts.append(_tack_rail(Lt, GP, rng).rotate((0, 0, rot)).translate((mid[0], mid[1], 0)))
    parts.append(_bucket(-17.0, -34.2, GP))
    return {"base": _clip(U(parts), hp, hp)}


# ================================================================== #176 Saddler's Tent
def _forming_stand(x, y, z):
    """Saddle-forming stand along Y: a rounded wooden back (the form) on four splayed legs with stretchers."""
    H = 8.0
    lr = config.r_haft(0.6)
    parts = [Manifold.batch_hull([Manifold.sphere(1.0, 20).scale((1.9, 1.2, 1.5)).translate((x, y + sy * 3.6, z + H - 1.5)) for sy in (-1, 1)]),
             box(x - 1.2, x + 1.2, y - 4.0, y + 4.0, z + H - 3.2, z + H - 1.6)]
    for sx in (-1, 1):
        for sy in (-1, 1):
            parts.append(rod((x + sx * 0.9, y + sy * 3.2, z + H - 2.8), (x + sx * 2.5, y + sy * 4.2, z - 0.2), lr, 10))
        parts.append(rod((x + sx * 2.0, y - 3.9, z + 2.2), (x + sx * 2.0, y + 3.9, z + 2.2), lr, 10))
    return U(parts), z + H


def _saddle_tree(x, y, z, ang=0.0):
    """Bare wooden saddle tree (long axis Y): two side bars tilted out, a high front and a lower rear arch."""
    bt = fdm_pick(0.7, 1.1)
    parts = []
    for sx in (-1, 1):
        bar = box(-bt / 2, bt / 2, -3.6, 3.6, 0.0, 1.5).rotate((0, sx * 28.0, 0)).translate((sx * 1.4, 0, 0.1))
        parts.append(bar)
    ar = fdm_pick(0.45, 0.55)
    for yy, sz in ((-3.0, 1.6), (3.0, 1.15)):
        arch = (_ring(1.5, ar, "y").scale((1, 1, sz)) ^ box(-3, 3, -2, 2, 0, 5)).translate((0, yy, 1.0))
        parts.append(arch)
    return U(parts).rotate((0, 0, ang)).translate((x, y, z))


def _stitch_bench(x, y, z, rng):
    """Saddler's stitching bench along Y, sat astride: a plank seat on splayed legs, a clamp of two jaws
    near the +Y end gripping a stitched strap, and tools on the seat (mallet, awl, round knife, thread)."""
    L, W, H = 12.0, 3.6, 6.0
    bt = fdm_pick(1.0, 1.2)
    zs = z + H
    parts = [box(x - W / 2, x + W / 2, y - L / 2, y + L / 2, zs - bt, zs)]
    lr = config.r_haft(0.55)
    for sx in (-1, 1):
        for sy in (-1, 1):
            parts.append(rod((x + sx * 1.1, y + sy * (L / 2 - 1.2), zs - bt * 0.3), (x + sx * 2.1, y + sy * (L / 2 - 0.4), z - 0.2), lr, 10))
    # clamp
    yj = y + L / 2 - 2.2
    jt = fdm_pick(0.9, 1.2)
    gap = fdm_pick(0.7, 1.0)
    parts.append(box(x - 1.5, x + 1.5, yj - gap / 2 - jt, yj - gap / 2, zs - 0.5, zs + 8.6))
    parts.append(box(x - 1.5, x + 1.5, yj + gap / 2, yj + gap / 2 + jt, zs - 0.5, zs + 9.0))
    parts.append(box(x - 1.5, x + 1.5, yj - gap / 2 - 0.1, yj + gap / 2 + 0.1, zs - 0.5, zs + 1.6))      # jaws joined at the foot
    parts.append(rod((x, yj - gap / 2 - jt - 0.8, zs + 3.0), (x, yj + gap / 2 + jt + 0.8, zs + 3.0), config.r_haft(fdm_pick(0.5, 0.6)), 10))   # wedge peg
    st = gap + 0.1                                     # strap gripped in the jaws, stitch row along it
    parts.append(box(x - 1.2, x + 1.2, yj - st / 2, yj + st / 2, zs + 4.0, zs + 11.4))
    if not config.FDM:
        for zz in np.arange(zs + 6.0, zs + 11.0, 0.9):
            parts.append(Manifold.sphere(0.32, 8).translate((x + 0.7, yj - st / 2, zz)))
    # tools on the seat (toward -Y)
    hr = config.r_haft(0.45)
    parts += [rod((x - 1.3, y - 5.4, zs + hr * 0.8), (x + 0.7, y - 4.2, zs + hr * 0.8), hr, 8),           # mallet
              rod((x + 0.9, y - 5.3, zs + 0.85), (x + 0.4, y - 3.3, zs + 0.85), 0.9, 14)]
    parts += [rod((x - 1.4, y - 2.0, zs + 0.5), (x - 0.1, y - 1.6, zs + 0.5), 0.55, 10),                   # awl
              Manifold.sphere(0.6, 10).translate((x - 1.4, y - 2.0, zs + 0.5)),
              rod((x - 0.1, y - 1.6, zs + 0.45), (x + 1.2, y - 1.25, zs + fdm_pick(0.3, 0.55)), fdm_pick(0.3, 0.55), 8)]
    kt = fdm_pick(0.5, 1.1)
    knife = cyl(x - 0.2, y + 0.7, zs - 0.1, 1.5, kt + 0.1, 20) ^ box(x - 2, x + 2, y + 0.7, y + 3, zs - 1, zs + 2)
    parts += [knife, rod((x - 0.2, y + 0.8, zs + kt * 0.5), (x - 0.2, y - 0.6, zs + 0.7), fdm_pick(0.45, 0.55), 8)]
    fl = fdm_pick(0.35, 0.9)
    sh = fdm_pick(1.5, 2.2)
    parts += [cyl(x + 1.0, y + 0.9, zs - 0.1, 0.6, sh, 14), cyl(x + 1.0, y + 0.9, zs - 0.1, 0.85, fl, 14),
              cyl(x + 1.0, y + 0.9, zs + sh - 0.1 - fl, 0.85, fl, 14)]                                    # thread spool
    return U(parts)


def _strap_rack(x0, x1, y, z, rng):
    """Pole between two tent posts with straps folded over it, a bridle, a rope coil and a leather flask."""
    rr = config.r_haft(0.7)
    parts = [cyl_x(y, z, rr, x0, x1, 16)]
    st = fdm_min(0.6, 1.1)
    for xx, L in ((-5.6, 8.0), (-4.0, 6.4), (5.0, 7.2)):
        sw = fdm_pick(0.6, 0.8)                                         # half-width
        for s in (-1, 1):
            yy = y + s * (rr + st / 2)
            parts.append(box(xx - sw, xx + sw, yy - st / 2, yy + st / 2, z - L * (1.0 if s < 0 else 0.7), z))
        parts.append(cyl_x(y, z, rr + st, xx - sw, xx + sw, 16) ^ box(xx - 1, xx + 1, y - 3, y + 3, z, z + 3))
        if not config.FDM:                                             # buckle
            parts.append(box(xx - 0.8, xx + 0.8, y - rr - st - 0.3, y - rr - st + 0.05, z - L + 1.0, z - L + 2.0)
                         - box(xx - 0.4, xx + 0.4, y - 3, y, z - L + 1.3, z - L + 1.7))
    cr = fdm_pick(0.35, 0.5)
    Rb = 2.2
    parts.append(_loop((-0.4, y - 0.2, z + rr + cr - Rb - 0.15), Rb * 0.8, Rb, "xz", cr))               # bridle
    parts.append(_loop((0.2, y - 0.5, z - Rb * 2 - 0.6), 1.2, 2.4, "xz", cr))
    for k, (dx, R) in enumerate(((1.6, 2.6), (2.0, 2.4), (2.4, 2.5))):                            # rope coil
        parts.append(_ring(R, cr * 1.15, "y").translate((dx, y + 0.3 * (k - 1), z + rr + cr - R - 0.2)))
    fx = -1.8                                                                                       # flask on a cord
    zf = z - 6.0
    parts += [Manifold.sphere(1.0, 20).scale((1.5, 0.9, 2.0)).translate((fx, y - rr - 0.6, zf)),
              cyl(fx, y - rr - 0.6, zf + 1.6, 0.5, 1.4, 12),
              rod((fx, y - rr - 0.6, zf + 2.9), (fx + 0.3, y - rr * 0.5, z), config.r_haft(0.35), 8)]
    return U(parts)


def _hide_stack(x, y, z, rng):
    """Pallet of tanned hides: slatted pallet and four folded hides, each a little smaller than the one
    under it (no overhanging edges), with a rolled fold along one side."""
    parts = [box(x - 3.6, x + 3.6, y - 2.6, y + 2.6, z - 0.2, z + 1.0)]
    if not config.FDM:
        parts[0] = parts[0] - U([box(x - 4, x + 4, yy - 0.2, yy + 0.2, z + 0.6, z + 1.2) for yy in (y - 1.3, y, y + 1.3)])
    t = fdm_pick(0.8, 1.1)
    zz = z + 0.95
    for k in range(4):
        hx, hy = 3.3 - 0.25 * k, 2.3 - 0.2 * k
        hide = Manifold.batch_hull([box(-hx, hx, -hy, hy, 0, 0.01), box(-hx + 0.2, hx - 0.2, -hy + 0.2, hy - 0.2, t, t + 0.01)])
        fold = cyl_x(0, t * 0.5, t * 0.5 + 0.15, -hx + 0.25, hx - 0.25, 16).translate((0, -hy + 0.4, 0))
        parts.append(U([hide, fold]).rotate((0, 0, rng.uniform(-3, 3))).translate((x + rng.uniform(-0.1, 0.1), y, zz)))
        zz += t - 0.05
    return U(parts)


def _pegged_hide(x, y, z, ang, rng):
    """Hide pegged out flat on the ground to dry: ragged outline, a backbone line, eight pegs and ties."""
    pts = _hide_outline(0.0, 0.0, 4.4, 5.6, rng)
    cs = CrossSection([pts])
    if cs.area() < 0:
        cs = CrossSection([pts[::-1]])
    th = fdm_min(0.7, 1.1)
    parts = [Manifold.extrude(cs, th + 0.2).translate((0, 0, z - 0.2))]
    if not config.FDM:
        parts[0] = parts[0] - box(-0.15, 0.15, -4.4, 4.4, z + th - 0.2, z + th + 1)
    pr = config.r_haft(fdm_pick(0.5, 0.6))
    for i in range(4, len(pts), len(pts) // 8):
        px, py = pts[i]
        d = math.hypot(px, py)
        ox, oy = px / d, py / d
        q = (px + ox * 1.4, py + oy * 1.4)
        parts += [rod((q[0], q[1], z - 0.6), (q[0] + ox * 0.4, q[1] + oy * 0.4, z + 2.0), pr, 8),
                  Manifold.sphere(pr * 1.4, 8).scale((1, 1, 0.7)).translate((q[0] + ox * 0.45, q[1] + oy * 0.45, z + 2.1))]
        if not config.FDM:                                   # tie from the hide edge to the peg
            parts.append(rod((px - ox * 0.3, py - oy * 0.3, z + th * 0.6), (q[0] + ox * 0.2, q[1] + oy * 0.2, z + 1.4), 0.35, 6))
    return U(parts).rotate((0, 0, ang)).translate((x, y, 0))


def _tub(x, y, z, rng, r=3.0, h=4.2):
    """Stave tub of soaking water with two hoops and a strap of leather hanging over its rim."""
    sg = config.seg(40)
    w = fdm_pick(0.8, 1.1)
    body = cyl(x, y, z - 0.2, r * 0.92, h + 0.2, sg, r2=r)
    body = body - cyl(x, y, z + h - 0.7, r - w, 2, sg)
    if not config.FDM:                                       # stave joints
        body = body - U([box(r * 0.9, r * 1.1, -0.12, 0.12, z + 0.6, z + h - 0.2).rotate((0, 0, 360 * k / 14)).translate((x, y, 0))
                         for k in range(14)])
    hb = fdm_pick(0.3, 0.5)
    parts = [body] + [cyl(x, y, zz, r * (0.92 + 0.08 * (zz - z) / h) + hb, fdm_pick(0.7, 1.2), sg) for zz in (z + 0.7, z + h - 1.6)]
    st = fdm_min(0.6, 1.1)                                   # leather strap over the rim
    sw = fdm_pick(0.7, 1.0)
    parts.append(box(x + r - 0.8, x + r + st, y - sw, y + sw, z + h - 0.01, z + h + st))
    parts.append(box(x + r, x + r + st, y - sw, y + sw, z + h - 3.2, z + h + st))
    parts.append(box(x + r - 2.4, x + r - 0.8, y - sw, y + sw, z + h - 0.9, z + h - 0.9 + st))
    return U(parts)


def saddler(seed=176):
    rng = np.random.default_rng(seed)
    hp = G
    R, hw = 20.0, 38.0
    ri, zt = R - T, GP + hw
    sg = config.seg(128)
    rp = R - T / 2
    # ground: grass round the tent, kept off the tent floor and the work pieces outside
    frames = [(26.8, 45.0), (26.8, 135.0)]
    keep = (cyl(0, 0, -1, R + 1.5, 80, config.seg(64))
            + U([box(-8.2, 8.2, -4.0, 4.0, -1, 40).rotate((0, 0, a - 90)).translate((d * math.cos(math.radians(a)), d * math.sin(math.radians(a)), 0)) for d, a in frames])
            + cyl(-18.5, -18.5, -1, 7.6, 40, 24) + cyl(18.6, -18.6, -1, 4.6, 40, 24))
    plate = grass_plate(hp, hp, rng, keep, tufts=14, stones=3,
                        trampled=[(0.0, -23.0, 6.0, 2.2)], prints=[(-21.6, 3.0, -21.2, 13.0)])
    parts = [plate]
    # frame: six painted posts, a felt valance band with a rope band, felt walls rolled up under it
    pr = 1.3
    for k in range(6):
        a = math.radians(60.0 * k)
        x, y = rp * math.cos(a), rp * math.sin(a)
        parts += [cyl(x, y, GP - 0.4, pr, zt - 1.0 - GP + 0.4, 20),
                  box(x - 1.8, x + 1.8, y - 1.8, y + 1.8, GP - 0.2, GP + 0.9)]
        sb = fdm_pick(0.3, 0.45)
        for zz in (GP + 3.0, GP + 4.6, zt - 9.6):                               # painted bands
            parts.append(cyl(x, y, zz, pr + sb, fdm_pick(0.7, 1.2), 20))
    sk = 0.55
    prof = [(ri, zt - 2.4), (R, zt - 4.8), (R + sk, zt - 4.25), (R + sk, zt), (ri, zt)]
    parts.append(Manifold.revolve(CrossSection([prof]), sg))
    rr = fdm_pick(0.55, 0.7)
    rb = R + sk + rr * 0.5
    parts.append(Manifold.revolve(CrossSection.circle(rr, 12).translate((rb, zt - 2.2)), sg))
    for k in range(6):
        a = math.radians(30.0 + 60.0 * k)
        parts.append(Manifold.sphere(rr * 1.6, 12).scale((1, 1, 0.8)).translate((rb * math.cos(a), rb * math.sin(a), zt - 2.2)))
        tl = [(rb * math.cos(a), rb * math.sin(a), zt - 2.2), ((rb + 0.2) * math.cos(a), (rb + 0.2) * math.sin(a), zt - 4.6)]
        parts.append(_rope(tl, rr * 0.75))
    rl, zr_ = R - 0.3, zt - 4.8 - 1.15
    parts.append(Manifold.revolve(CrossSection.circle(1.4, 16).translate((rl, zr_)), sg))
    tr = fdm_pick(0.35, 0.55)
    for k in range(12):
        a = 30.0 * k + 15.0
        tie = _ring(1.65, tr, "y").rotate((0, 0, a)).translate((rl * math.cos(math.radians(a)), rl * math.sin(math.radians(a)), zr_))
        parts.append(tie)
    parts.append(ring_lip(ri, zt))
    # inside
    z = GP
    stand, zf = _forming_stand(-8.0, -0.5, z)
    parts += [stand, _rack_saddle(-8.0, -0.5, zf - 0.5, ang=90.0, drop=3.8)]
    parts.append(_stitch_bench(8.5, 1.5, z, rng))
    parts.append(_strap_rack(-10.6, 10.6, 14.5, GP + 22.0, rng))
    for sx in (-1, 1):
        parts.append(_lashing(sx * rp * 0.5, rp * math.sqrt(3) / 2, GP + 22.0, pr * 0.95))
    parts.append(chest(-7.0, 10.6, z, 7.0, 3.6, 4.6, motif="horse"))
    parts.append(_saddle_tree(-7.0, 10.6, z + 4.7, ang=90.0))
    parts.append(_hide_stack(8.6, 11.8, z, rng))
    parts.append(_bucket(12.6, -7.6, z))
    parts.append(felt_rug(-5.0, 5.0, -15.5, -6.5, z))
    th = fdm_pick(0.6, 0.9)
    parts.append(saddle_blanket(2.2, -12.4, z + th, ang=15.0))
    ot = fdm_min(0.6, 1.1)
    for (cx, cy, a, L) in ((-2.6, -9.0, 30.0, 4.2), (-1.0, -13.6, -20.0, 3.0), (3.2, -8.4, 75.0, 3.6)):   # leather offcuts
        ow = fdm_pick(0.6, 0.8)
        parts.append(box(-L / 2, L / 2, -ow, ow, 0, ot).rotate((0, 0, a)).translate((cx, cy, z + th + 0.2)))
    # outside: two hide stretching frames, a pegged-out hide and a soaking tub
    for d, a in frames:
        cx, cy = d * math.cos(math.radians(a)), d * math.sin(math.radians(a))
        parts.append(_drying_frame(cx - 5.2, cx + 5.2, cy, GP, 18.0, rng, yaw=a - 90.0, pivot=(cx, cy)))
    parts.append(_pegged_hide(-18.5, -18.5, GP, 45.0, rng))
    parts.append(_tub(18.6, -18.6, GP, rng))
    base = _clip(U(parts), hp, hp)
    rprof = roof_profile(ri, zt, 5.0, (52.0, 45.0))
    roof, _, _ = felt_roof(ri, R, zt, rprof, t=2.0, eave=1.6, ropes=6, poles=18, scrolls=6)
    return {"base": base, "roof": _clip(roof, hp, hp)}


STEPPE_HORSES = {
    "steppe_horse_lines": ("Horse Lines", (3, 1), horse_lines),
    "steppe_corral": ("Horse Corral", (3, 3), corral),
    "steppe_saddler": ("Saddler's Tent", (2, 2), saddler),
}

horse_lines.open_view = ((),)
corral.open_view = ((),)
saddler.open_view = (("roof",),)
horse_lines.open_el = corral.open_el = saddler.open_el = 62.0


# /// mesh_viewer
# {"path": "dnd-minis/src/village/steppe_horses.py",
#  "items": [
#   {"id": "village:steppe_corral", "name": "Horse Corral", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/steppe_corral.jpg", "function": "corral",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_horse_lines", "name": "Horse Lines", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/steppe_horse_lines.jpg", "function": "horse_lines",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}},
#   {"id": "village:steppe_saddler", "name": "Saddler's Tent", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/steppe_saddler.jpg", "function": "saddler",
#    "tags": {
#     "environment": ["grassland"],
#     "set": ["steppe"]}}
#  ]}
# ///
