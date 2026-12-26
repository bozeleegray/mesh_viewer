"""Mountain Stone Town Goat Byre (#179, set #167): a dry-stone byre built into a hillside.
Builder returns {piece_name: Manifold} in assembled position and is registered in buildings.BUILDINGS."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.mountain import _stone, drystone_walls, rune_band, slate_roof
from village.vkit import FLOOR, G, T, D, U, _planks, box, cyl, cyl_x, cyl_y, on_face, prism, rod
from village.vkit_fit import make_room

SLOPE_Z0, SLOPE_Z1 = 2.0, 13.0          # ground height at the front and back edge of the plate
HALF = G - 0.8                          # plate half-size (49.2 mm plate on a 2x2 footprint)


def ground_z(y):
    """Height of the hillside at world y (rises toward the back, +y)."""
    f = (y + HALF) / (2 * HALF)
    return SLOPE_Z0 + (SLOPE_Z1 - SLOPE_Z0) * min(1.0, max(0.0, f))


def hillside(rng):
    """Sloping ground plate, bevelled along its front and back top edges."""
    h = HALF
    b = 0.8
    prof = [(-h, 0), (h, 0), (h, SLOPE_Z1 - b), (h - b, SLOPE_Z1), (-h + b, SLOPE_Z0), (-h, SLOPE_Z0 - b)]
    plate = prism(prof, -h, h)
    return plate


def _boulder(x, y, r, rng, flat=0.55):
    """Lumpy boulder seated in the slope: a hull of a few jittered spheres, its base sunk into the ground."""
    pts = []
    for _ in range(6):
        o = rng.normal(0, r * 0.35, 3)
        pts.append(Manifold.sphere(r * rng.uniform(0.55, 0.8), config.seg(20)).scale((1, 1, flat)).translate(
            (x + o[0], y + o[1], ground_z(y) + o[2] * flat)))
    b = Manifold.batch_hull(pts)
    return b ^ box(x - 3 * r, x + 3 * r, y - 3 * r, y + 3 * r, ground_z(y) - 2.5, 100)


def _hay(x0, x1, y0, y1, z0, z1, rng):
    """Loose hay mass: overlapping squashed ellipsoids clipped to a box, with a few stalks sticking out."""
    lumps = []
    for _ in range(int((x1 - x0) * 1.2) + 4):
        cx, cy = rng.uniform(x0, x1), rng.uniform(y0, y1)
        cz = rng.uniform(z0 + (z1 - z0) * 0.3, z1 - 0.6)
        r = rng.uniform(1.4, 2.2)
        lumps.append(Manifold.sphere(1.0, config.seg(20)).scale((r * 1.3, r * 0.9, r * 0.7)).rotate(
            (0, 0, rng.uniform(0, 180))).translate((cx, cy, cz)))
    hay = U(lumps) ^ box(x0 - 1.0, x1 + 1.0, y0, y1, z0, z1 + 1.2)
    # strand grooves: thin rods of random direction cut through the upper part of the mass
    gr = fdm_pick(0.22, 0.32)
    grooves = []
    for _ in range(0 if config.FDM else int((x1 - x0) * 1.6) + 4):   # resin only: too fine for FDM
        a = np.array([rng.uniform(x0, x1), rng.uniform(y0, y1), rng.uniform(z0 + (z1 - z0) * 0.45, z1 + 0.3)])
        ang, ln = rng.uniform(0, math.pi), rng.uniform(2.5, 5.0)
        dv = np.array([math.cos(ang) * ln / 2, math.sin(ang) * ln / 2 * 0.6, rng.uniform(-0.6, 0.6)])
        grooves.append(rod(a - dv, a + dv, gr, 8))
    hay = D(hay, grooves)
    rh = config.r_haft(0.4)
    stalks = []
    for _ in range(int((x1 - x0) / 2.5)):
        a = np.array([rng.uniform(x0, x1), rng.uniform(y0, y1), z1 - 0.6])
        bvec = a + np.array([rng.uniform(-2.5, 2.5), rng.uniform(-1.5, 0.5), rng.uniform(0.6, 1.4)])
        stalks.append(rod(a, bvec, rh, 12))
    return U([c for c in U([hay] + stalks).decompose() if c.volume() > 3.0])   # drop crumbs and stalks cut loose


def hay_rack(x0, x1, z0, z1, depth, rng):
    """Wall-mounted hay rack in face-local coords (wall face at y = 0, rack toward -y): a top rail on
    brackets, slats sloping back to the wall at the bottom (a V-shaped crib), filled with hay, and a
    plank manger trough below to catch what falls."""
    rs = fdm_min(0.8, 1.1)
    rail = box(x0, x1, -depth - rs, -depth + rs * 0.2, z1 - rs, z1)
    bottom = box(x0, x1, -1.2, 0.3, z0, z0 + rs)
    ends = [prism([(0.3, z0), (-1.2, z0), (-depth - rs, z1), (0.3, z1)], xe, xe + rs) for xe in (x0, x1 - rs)]
    slats = []
    rsl = config.r_haft(0.45)
    for x in np.arange(x0 + 2.0, x1 - 1.0, 2.1):
        slats.append(rod((x, -0.6, z0 + rs / 2), (x, -depth - rs / 2, z1 - rs / 2), rsl, 12))
    hay = _hay(x0 + rs, x1 - rs, -depth + 0.4, -0.1, z0 + rs + (z1 - z0) * 0.25, z1 - 0.4, rng)
    hay = hay ^ prism([(0.3, z0), (-1.4, z0), (-depth - 0.5, z1), (-depth - 0.5, z1 + 3), (0.3, z1 + 3)], x0, x1)
    # manger: plank trough on a 45-degree wedge under the rack
    mz = z0 - 6.5
    mw = fdm_min(0.8, 1.1)
    trough = D(prism([(0.3, mz - 4.0), (0.3, mz + 3.0), (-4.5, mz + 3.0), (-4.5, mz), (0.3 - 0.01, mz - 4.0)], x0, x1),
               [box(x0 + mw, x1 - mw, -4.5 + mw, -0.0, mz + mw, mz + 4)])
    tr_hay = _hay(x0 + mw + 0.3, x1 - mw - 0.3, -4.5 + mw, -0.3, mz + mw, mz + 2.6, rng)
    return U([rail, bottom, trough, tr_hay, hay] + ends + slats)


def _stepped_footing(x_face, s, y0, y1, step=7.5):
    """Stepped foundation along a side wall (outer face at x_face, outward sign s): plinth blocks
    whose tops step up with the hillside in 2.5 mm risers, each with a bevelled top edge."""
    out = []
    y = y0
    while y < y1 - 0.5:
        yb = min(y + step, y1)
        top = math.ceil((ground_z(yb) + 2.0) / 3.0) * 3.0
        xa, xb = sorted((x_face - s * 0.2, x_face + s * 3.2))
        blk = Manifold.batch_hull([box(xa, xb, y + 0.2, yb - 0.2, 0, top - 0.7),
                                   box(min(xa + (0.7 if s > 0 else 0), xb), max(xb - (0.7 if s < 0 else 0), xa),
                                       y + 0.2, yb - 0.2, top - 0.01, top)])
        # a bed joint half way up each step block and a vertical joint, so it reads as laid stone
        gw = fdm_pick(0.4, 0.6)
        jx = xb - 0.5 if s > 0 else xa - 0.5
        blk = D(blk, [box(jx, jx + 1.0, y - 1, yb + 1, top / 2 - gw / 2, top / 2 + gw / 2),
                      box(jx, jx + 1.0, (y + yb) / 2 - gw / 2, (y + yb) / 2 + gw / 2, top / 2, top + 1),
                      box(jx, jx + 1.0, y + (yb - y) * 0.3 - gw / 2, y + (yb - y) * 0.3 + gw / 2, -1, top / 2)])
        out.append(blk)
        y = yb
    return U(out)


def goat_figure(x, y, heading, foot_z):
    """Standing goat, about 12 mm long and 8 mm to the back: ellipsoid body, neck, lowered head with
    a beard and swept-back horns, a short upright tail and four legs with hooves. heading in
    degrees (0 = facing +x); foot_z(x, y) gives the ground height under each hoof, so the legs
    reach uneven ground and the body sits at the mean hoof height."""
    c, s_ = math.cos(math.radians(heading)), math.sin(math.radians(heading))
    feet_l = [(2.9, 1.0), (2.9, -1.0), (-2.9, 1.0), (-2.9, -1.0)]
    wxy = lambda lx, ly: (x + lx * c - ly * s_, y + lx * s_ + ly * c)
    fz = [foot_z(*wxy(*f)) for f in feet_l]
    zb = sum(fz) / 4.0
    W = lambda lx, ly, lz: (*wxy(lx, ly), zb + lz)
    sph = lambda p, r, seg=20: Manifold.sphere(1.0, config.seg(seg)).scale(r).rotate((0, 0, heading)).translate(W(*p))
    parts = [sph((0, 0, 6.0), (4.2, 1.9, 2.1), 32),
             rod(W(3.0, 0, 6.9), W(4.7, 0, 9.3), 1.05, 16),
             Manifold.sphere(1.0, config.seg(20)).scale((1.6, 0.85, 0.9)).rotate((0, 30, heading)).translate(W(5.6, 0, 9.3)),
             rod(W(6.3, 0, 8.7), W(6.1, 0, 7.5), fdm_pick(config.r_haft(0.45), 0.65), 10),       # beard
             rod(W(-3.3, 0, 6.6), W(-4.4, 0, 8.1), fdm_pick(config.r_haft(0.5), 0.7), 10)]       # tail
    rh = fdm_pick(config.r_haft(0.45), 0.65)
    for sy in (-1, 1):                                                          # swept-back horns
        parts.append(rod(W(5.1, sy * 0.4, 10.0), W(4.3, sy * 0.7, 11.4), rh, 10))
        parts.append(rod(W(4.3, sy * 0.7, 11.4), W(3.5, sy * 0.8, 11.1), rh, 10))
    rl = fdm_pick(config.r_haft(0.65), 0.8)
    for (lx, ly), z in zip(feet_l, fz):
        fx, fy = wxy(lx, ly)
        parts.append(rod(W(lx * 0.95, ly * 0.9, 5.2), (fx, fy, z + 0.6), rl, 12))
        parts.append(cyl(fx, fy, z - 0.4, 0.75, 1.1, 16))
    return U(parts)


def _kid(x, y, heading, z):
    """Goat kid: the goat figure at 0.68 scale (resin only)."""
    k = 0.68
    return goat_figure(0.0, 0.0, heading, lambda gx, gy: 0.0).scale((k, k, k)).translate((x, y, z))


def _chopping_block(x, y, z):
    """Log chopping block with an axe bitten into it and split billets beside it."""
    block = cyl(x, y, z, 1.9, 3.4, config.seg(28))
    rings = cyl(x, y, z + 3.2, 1.5, 0.4, config.seg(28)) - cyl(x, y, z + 3.0, 1.1, 1.0, config.seg(28))
    rh = fdm_pick(config.r_haft(0.45), 0.7)
    axe = [rod((x + 0.2, y, z + 3.5), (x + 3.4, y + 0.4, z + 6.6), rh, 10),
           box(x - 0.9, x + 0.9, y - 0.55, y + 0.55, z + 2.9, z + 4.4)]
    logs = []
    for i, (dx, dy, a) in enumerate(((2.6, -1.4, 12), (2.4, 0.6, -8), (2.8, -0.4, 4))):
        h = 0.0 if i < 2 else 1.1
        logs.append(Manifold.cylinder(3.6, 0.8, 0.8, 6).rotate((0, 90, a))
                    .translate((x + dx - 1.6, y + dy, z + 0.75 + h)))
    return U([block, rings] + axe + logs)


def _bucket(x, y, z):
    """Stave bucket with a sunken water top and a bail handle."""
    b = cyl(x, y, z, 1.4, 3.0, config.seg(24), r2=1.7)
    b = b - cyl(x, y, z + 2.6, 1.15, 1.0, config.seg(24))
    hoops = [cyl(x, y, z + h, 1.45 + 0.1 * h, 0.4, config.seg(24)) for h in (0.5, 2.2)]
    rb = fdm_pick(0.45, 0.6)
    bail = [rod((x - 1.6, y, z + 2.7), (x - 1.0, y, z + 4.4), rb, 8), rod((x - 1.0, y, z + 4.4), (x + 1.0, y, z + 4.4), rb, 8),
            rod((x + 1.0, y, z + 4.4), (x + 1.6, y, z + 2.7), rb, 8)]
    return U([b] + hoops + bail)


def wattle_hurdle(px, ya, yb, z0, z1):
    """Woven hurdle along y at x = px: a thin core panel, upright stakes that poke out at the top and
    withies woven in and out of them in rows (alternating sides stake to stake)."""
    cw = fdm_min(0.7, 1.0)
    parts = [box(px - cw / 2, px + cw / 2, ya, yb, z0, z1 - 0.6)]
    ys = list(np.arange(ya + 0.8, yb - 1.2, 1.8)) + [yb - 0.8]
    rs, rw = config.r_haft(0.55), config.r_haft(0.45)
    parts += [cyl(px, yy, z0, rs, z1 - z0 + 0.6, 12) for yy in ys]
    for row, z in enumerate(np.arange(z0 + 1.2, z1 - 0.8, 1.1)):
        for i in range(len(ys) - 1):
            sg = 1 if (i + row) % 2 == 0 else -1
            parts.append(rod((px + sg * 0.45, ys[i], z), (px - sg * 0.45, ys[i + 1], z), rw, 10))
    return U(parts)


@make_room(("byre", "roof"))
def goat_byre(seed=179):
    """Dry-stone goat byre dug into a hillside. The rocky slope rises 11 mm from front to back; the
    side walls stand on a stepped foundation (3 mm risers, 3.2 mm proud) that climbs with it, and the back wall is half buried.
    The gable front has a man-height plank door (open) and a low arched goat door beside it under a
    carved lintel (a stable-style half door: lower leaf shut, upper leaf open inward), with an outside
    hay rack on the west wall and a stone water trough. The slope is gravelled, with a turf bank along
    the buried back wall and a goat among the rocks. Inside: a cobbled floor, a hay rack with a
    manger along the back wall, a wattle-hurdle pen partition with a plank gate, a goat in the pen,
    a milking stool and pail. The east gable has a plank hay-loft hatch. Two pieces: byre (with the hillside) and a removable
    45-degree slate roof with dry-stone gables and ridge stones."""
    rng = np.random.default_rng(seed)
    w, d = 38.0, 30.0
    yc = -4.0                                # body centre: front at -19, back at +11 (world)
    hw = 34.0
    door = {"kind": "door", "u": 1.0, "z0": FLOOR, "w": 10.0, "h": 30.0, "leaf": "right"}
    goat = {"kind": "arch_door", "u": -10.5, "z0": FLOOR, "w": 8.0, "h": 15.0}
    faces = {"front": [door, goat],
             "left": [{"kind": "window", "u": -4.0, "z0": 18.0, "w": 5.0, "h": 6.5}],
             "right": [{"kind": "slit", "u": 4.0, "z0": 16.0, "w": 1.6, "h": 8.0}]}
    body = drystone_walls(w, d, hw, faces, rng, qseed=seed + 11)
    # cobbled floor: domed setts pressed into the floor slab
    setts = []
    for y in np.arange(-d / 2 + T + 1.3, d / 2 - T - 1.0, 2.4):
        off = rng.uniform(0, 2.4)
        for x in np.arange(-w / 2 + T + 1.0 + off, w / 2 - T - 1.0, 2.5):
            setts.append(Manifold.sphere(1.0, 12).scale((1.05, 1.0, 0.45)).translate((x, y, FLOOR - 0.05)))
    body = body + (U(setts) ^ box(-w / 2 + T, w / 2 - T, -d / 2 + T, d / 2 - T, FLOOR - 0.5, FLOOR + 0.5))

    # carved lintel over the goat door, threshold slabs
    gu = goat["u"]
    lint = _stone(gu - 6.0, gu + 6.0, FLOOR + goat["h"] + 1.4, FLOOR + goat["h"] + 4.6, 1.1)
    lint = D(lint, [rune_band(gu - 5.3, gu + 5.3, FLOOR + goat["h"] + 1.6, FLOOR + goat["h"] + 4.4, -1.1)])
    sills = [_stone(door["u"] - 6.5, door["u"] + 6.5, 0.0, FLOOR, 2.6, y_back=T),
             _stone(gu - 4.8, gu + 4.8, 0.0, FLOOR, 2.6, y_back=T)]
    # stable-style half door in the goat door: lower leaf shut in the opening, upper leaf open inward
    lt = fdm_pick(1.0, 1.3)
    lower = _planks(gu - 4.3, gu + 4.3, FLOOR - 0.2, FLOOR + 7.5, T * 0.35, T * 0.35 + lt, pitch=2.0)
    lstrap = box(gu - 4.0, gu + 4.0, T * 0.35 - 0.3, T * 0.35 + 0.35, FLOOR + 5.0, FLOOR + 5.0 + fdm_min(0.8, 1.1))
    upper = box(gu - 4.0, gu - 4.0 + lt, T - 0.1, T + 7.6, FLOOR + 7.8, FLOOR + 14.0)
    upper = D(upper, [box(gu - 4.1, gu - 3.7, yy - 0.17, yy + 0.17, FLOOR + 7.7, FLOOR + 14.1) for yy in (T + 2.5, T + 5.0)])
    body = body + on_face(U([lint, lower, lstrap, upper] + sills), "front", w, d)
    # outside hay rack on the west wall (face-local: left face runs back to front)
    rng_h = np.random.default_rng(seed + 4)
    body = body + on_face(hay_rack(3.0, 13.0, 16.5, 25.0, 4.0, rng_h), "left", w, d)

    # interior: hay rack and manger along the back wall (face-local from inside: mirror via 'back')
    inner = hay_rack(-12.0, 6.0, 15.0, 24.0, 4.5, rng_h).translate((0, d / 2 - T, 0))
    # pen partition: plank hurdle across the east half with a gate gap
    pt = fdm_min(0.9, 1.2)
    px = 8.0
    hurdle = []
    for ya, yb in ((-d / 2 + T + 9.0, -d / 2 + T + 12.0), (-1.0, d / 2 - T)):
        posts = [box(px - 0.8, px + 0.8, y - 0.8, y + 0.8, FLOOR - 0.3, FLOOR + 12.0) for y in (ya + 0.8, yb - 0.8)]
        hurdle += posts + [wattle_hurdle(px, ya + 0.8, yb - 0.8, FLOOR - 0.3, FLOOR + 11.0)]
    # gate leaf swung open into the pen (along x), hinged on the post at y = -1
    gate = [box(px, px + 9.5, -1.8, -1.8 + pt, z, z + 1.6) for z in (FLOOR + 3.0, FLOOR + 7.0, FLOOR + 10.4)]
    gate += [box(px + 8.0, px + 9.5, -1.8, -1.8 + pt, FLOOR + 1.0, FLOOR + 12.0)]
    brace_len = math.hypot(8.0, 6.4)
    ang = math.degrees(math.atan2(6.4, 8.0))
    gate.append(box(0, brace_len, -1.8, -1.8 + pt, -0.7, 0.7).rotate((0, -ang, 0)).translate((px + 0.4, 0, FLOOR + 4.2)))
    gate.append(box(px + 8.0, px + 9.5, -1.8, -1.8 + pt, FLOOR - 0.3, FLOOR + 1.1))  # foot on the floor
    # milking stool and pail by the partition
    sx, sy = -2.0, -6.0
    stool = [cyl(sx, sy, FLOOR + 4.0, 2.2, fdm_min(1.0, 1.2), 32)]
    for k in range(3):
        a = math.radians(90 + 120 * k)
        stool.append(rod((sx + 2.6 * math.cos(a), sy + 2.6 * math.sin(a), FLOOR - 0.3),
                         (sx + 1.2 * math.cos(a), sy + 1.2 * math.sin(a), FLOOR + 4.3), config.r_haft(0.5), 12))
    pail = D(cyl(sx + 4.0, sy - 1.5, FLOOR - 0.3, 1.8, 4.3, 32, r2=2.1),
             [cyl(sx + 4.0, sy - 1.5, FLOOR + fdm_min(0.8, 1.1), 2.1 - fdm_min(0.7, 1.0), 6, 32)])
    hoop = cyl(sx + 4.0, sy - 1.5, FLOOR + 2.6, 2.1, fdm_min(0.6, 1.0), 32) - cyl(sx + 4.0, sy - 1.5, FLOOR, 1.3, 6, 32)
    nanny = goat_figure(12.4, 6.6, -90, lambda gx, gy: FLOOR - 0.3)              # in the pen, facing the gate
    fittings = U([inner] + hurdle + gate + stool + [pail, hoop, nanny])
    byre = U([body, fittings]).translate((0, yc, 0))

    # ---- hillside, stepped foundation, boulders, trough outside
    plate = hillside(rng)
    yf, yb_ = yc - d / 2, yc + d / 2
    hole = box(-w / 2 + 0.05, w / 2 - 0.05, yf + 0.05, yb_ - 0.05, 0.5, 100)   # the byre sits in a cut in the slope
    plate = plate - hole
    steps = [_stepped_footing(-w / 2, -1, yf, yb_), _stepped_footing(w / 2, 1, yf, yb_)]
    rng_b = np.random.default_rng(seed + 9)
    rocks = [_boulder(-19.0, 19.5, 3.0, rng_b), _boulder(18.5, 20.0, 2.6, rng_b), _boulder(-21.5, 2.0, 1.8, rng_b),
             _boulder(21.0, -8.0, 1.6, rng_b), _boulder(4.0, 21.0, 1.8, rng_b)]
    scree = [_boulder(rng_b.uniform(-22, 22), rng_b.uniform(14, 22), rng_b.uniform(0.8, 1.2), rng_b) for _ in range(8)]
    # stone water trough at the east front corner: hewn block with a hollow
    tx, ty = 17.0, yf - 2.8
    trough = D(box(tx - 4.5, tx + 4.0, ty - 2.2, ty + 2.2, 0.5, 5.2), [box(tx - 3.5, tx + 3.0, ty - 1.2, ty + 1.2, 2.2, 6)])
    water = box(tx - 3.5, tx + 3.0, ty - 1.2, ty + 1.2, 2.0, 4.0)
    # gravel over the slope (not in the byre's cut or on the footings), a turf bank along the
    # buried back wall, and a goat on the slope among the rocks
    rng_g = np.random.default_rng(seed + 12)
    gravel = []
    tries = 0
    n_g = 110 if config.QUALITY == "print" else 45
    while len(gravel) < n_g and tries < 3000:
        tries += 1
        gx, gy = rng_g.uniform(-HALF + 1.2, HALF - 1.2), rng_g.uniform(-HALF + 1.2, HALF - 1.2)
        if abs(gx) < w / 2 + 3.6 and yf - 0.5 < gy < yb_ + 0.3:
            continue
        r = rng_g.uniform(fdm_pick(0.5, 0.8), fdm_pick(1.1, 1.4))
        st = Manifold.sphere(1.0, 10).scale((r * rng_g.uniform(0.8, 1.3), r, r * rng_g.uniform(0.4, 0.6)))
        gravel.append(st.rotate((0, 0, rng_g.uniform(0, 180))).translate((gx, gy, ground_z(gy) - 0.15)))
    yt = yb_ + 1.1
    turf = [cyl_x(yt, ground_z(yt) - 0.2, 1.5, -w / 2 - 3.2, w / 2 + 3.2, config.seg(24))]
    for _ in range(26):
        tx_ = rng_g.uniform(-w / 2 - 2.8, w / 2 + 2.8)
        turf.append(Manifold.sphere(1.0, 10).scale((rng_g.uniform(0.6, 1.0), 0.7, 0.6)).translate(
            (tx_, yt + rng_g.uniform(-0.6, 0.8), ground_z(yt) + rng_g.uniform(0.6, 1.1))))
    billy = goat_figure(-11.0, 18.5, 15, lambda gx, gy: ground_z(gy) - 0.3)
    extras = [_chopping_block(-20.6, yf - 3.2, ground_z(yf - 3.2) - 0.3), _bucket(9.6, ty - 0.6, ground_z(ty - 0.6) - 0.3)]
    if not config.FDM:
        extras.append(_kid(5.0, 17.0, 160, ground_z(17.0) - 0.25))
    ground = U([plate, trough, water, billy] + extras + steps + rocks + scree + gravel + turf) ^ box(-HALF, HALF, -HALF, HALF, 0, 100)
    byre_piece = U([byre, ground])

    roof = slate_roof(w, d, hw, seed)
    # hay-loft hatch in the east gable: closed plank hatch in a dressed stone frame
    clear = box(-3.6, 3.6, -3.0, -0.01, hw + 1.8, hw + 11.0)
    hatch = [_planks(-2.5, 2.5, hw + 3.0, hw + 8.0, -1.1, 0.3, pitch=1.7),
             box(-2.3, 2.3, -1.4, -0.75, hw + 6.0, hw + 6.0 + fdm_min(0.8, 1.1)),
             _stone(-3.0, 3.0, hw + 1.8, hw + 3.0, 1.2), _stone(-3.4, 3.4, hw + 8.0, hw + 10.6, 1.0)]
    hatch += [_stone(min(sx * 2.5, sx * 3.4), max(sx * 2.5, sx * 3.4), hw + 3.0, hw + 8.0, 0.9) for sx in (-1, 1)]
    roof = U([D(roof, [on_face(clear, "right", w, d)]), on_face(U(hatch), "right", w, d)]).translate((0, yc, 0))
    return {"byre": byre_piece, "roof": roof}


goat_byre.open_view = (("roof",),)

MTN_BYRE = {
    "mtn_goat_byre": ("Goat Byre", (2, 2), goat_byre),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_byre.py",
#  "items": [
#   {"id": "village:mtn_goat_byre", "name": "Goat Byre", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/mtn_goat_byre.jpg", "function": "goat_byre",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
