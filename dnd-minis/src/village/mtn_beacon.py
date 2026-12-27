"""Mountain Stone Town Beacon Tower (#181, set #167): a squat dry-stone signal-fire tower.
Builder returns {piece_name: Manifold} in assembled position and is registered in buildings.BUILDINGS."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.mountain import _stone, drystone_texture
from village.vkit import D, U, box, cyl, cyl_x, cyl_y, prism, rod
from village.vkit_fit import make_room

HALF = 12.5          # base plate and top platform half-size: the platform takes a 25 mm base


def fire_basket(cx, cy, z0, rng):
    """Iron fire basket (cresset): a dished pan, six bars flaring up to a top ring, filled with
    split logs laid crosswise, unlit and ready to fire."""
    rb = fdm_pick(config.r_haft(0.45), 0.65)
    r0, r1, h = 2.4, 3.6, 5.0
    pan = cyl(cx, cy, z0, r0 - 0.6, 1.2, config.seg(40), r2=r0)
    bars = []
    for k in range(6):
        a = math.radians(30 + 60 * k)
        bars.append(rod((cx + r0 * math.cos(a), cy + r0 * math.sin(a), z0 + 0.6),
                        (cx + r1 * math.cos(a), cy + r1 * math.sin(a), z0 + h), rb, 12))
        # curled finial
        bars.append(rod((cx + r1 * math.cos(a), cy + r1 * math.sin(a), z0 + h),
                        (cx + (r1 + 0.9) * math.cos(a), cy + (r1 + 0.9) * math.sin(a), z0 + h + 1.4), rb, 12))
    ring_w = fdm_min(0.7, 1.0)
    rw = fdm_pick(0.4, 0.7)
    ring = cyl(cx, cy, z0 + h - 0.8, r1 + rw, ring_w, config.seg(48)) - cyl(cx, cy, z0 + h - 2, r1 - rw, 4, config.seg(48))
    mid = cyl(cx, cy, z0 + h * 0.45 - 0.35, r0 + (r1 - r0) * 0.45 + rw, ring_w, config.seg(48)) - \
        cyl(cx, cy, z0, r0 + (r1 - r0) * 0.45 - rw, h, config.seg(48))
    logs = []
    lr = 0.75
    for layer in range(4):
        zc = z0 + 1.2 + lr + layer * (2 * lr - 0.25)
        span = r0 + (r1 - r0) * (zc - z0) / h - 0.4
        ang = 90 * (layer % 2) + rng.uniform(-12, 12)
        for off in (-1.0, 1.0):
            d = np.array([math.cos(math.radians(ang)), math.sin(math.radians(ang)), 0])
            n = np.array([-d[1], d[0], 0])
            c = np.array([cx, cy, zc]) + n * off * 1.0
            logs.append(rod(c - d * span, c + d * span, lr * rng.uniform(0.9, 1.0), 16))
    kindling = [rod((cx + rng.uniform(-1, 1), cy + rng.uniform(-1, 1), z0 + h - 0.3),
                    (cx + rng.uniform(-1.5, 1.5), cy + rng.uniform(-1.5, 1.5), z0 + h + 1.8), rb, 10)
                for _ in range(4)]
    return U([pan, ring, mid] + bars + logs + kindling)


def flame(cx, cy, z0, rng):
    """Flame sculpt for the lit variant: an ember disc with five twisting tongues round a tall
    central one. Printed separately and glued onto the kindling in the fire basket."""
    sph = lambda x, y, z, r: Manifold.sphere(r, config.seg(32)).translate((x, y, z))
    rt = fdm_pick(0.6, 0.7)
    parts = [cyl(cx, cy, z0, 2.4, 1.6, config.seg(40)),
             Manifold.batch_hull([sph(cx, cy, z0 + 1.6, 1.6), sph(cx + 0.3, cy - 0.2, z0 + 7.6, rt + 0.1)])]
    for k in range(5):
        a = math.radians(72 * k + rng.uniform(-15, 15))
        at = a + math.radians(40)                                  # tips twist round the axis
        h = rng.uniform(3.8, 5.4)
        parts.append(Manifold.batch_hull([sph(cx + 1.1 * math.cos(a), cy + 1.1 * math.sin(a), z0 + 1.3, 1.1),
                                          sph(cx + 1.7 * math.cos(at), cy + 1.7 * math.sin(at), z0 + h, rt)]))
    return U(parts)


def _plate_boulder(x, y, r, zg, rng):
    """Low lumpy boulder bedded in the gravel plate: a hull of jittered flattened spheres."""
    pts = [Manifold.sphere(r * rng.uniform(0.55, 0.8), config.seg(20)).scale((1, 1, 0.6)).translate(
        (x + o[0], y + o[1], zg + 0.2 + o[2] * 0.5)) for o in rng.normal(0, r * 0.3, (5, 3))]
    return Manifold.batch_hull(pts) ^ box(x - 3 * r, x + 3 * r, y - 3 * r, y + 3 * r, zg - 0.5, 100)


@make_room(("tower", "flame"))
def beacon(seed=181):
    """Square dry-stone signal tower, 1x1. A 19 mm shaft with big corner quoins rises from a rocky
    plate (gravel and low boulders) to a 25 mm square flagstone platform (a 25 mm base stands on it)
    on a corbel table of individual stepped corbel stones. A stout iron pole set in a dry-stone
    corner pier carries a fire basket of crossed logs on a bracket arm, high enough to clear a
    figure. A wooden ladder runs up the front face through a notch in the corbel table; a plank
    store door in the back face; split logs stacked at the foot. Two pieces: the tower, and an
    optional flame (lit variant) that is glued onto the kindling in the basket."""
    rng = np.random.default_rng(seed)
    s = 9.5                                   # shaft half-size
    zg = 2.0                                  # ground plate top
    zc0 = 40.0                                # corbel start
    zp = 45.5                                 # platform top
    plate = Manifold.batch_hull([box(-HALF, HALF, -HALF, HALF, 0, zg - 0.6),
                                 box(-HALF + 0.6, HALF - 0.6, -HALF + 0.6, HALF - 0.6, zg - 0.01, zg)])
    # gravel and small rocks on the plate
    pebbles = []
    for _ in range(60):
        x, y = rng.uniform(-HALF + 1.2, HALF - 1.2), rng.uniform(-HALF + 1.2, HALF - 1.2)
        if max(abs(x), abs(y)) < s + 0.6:
            continue
        r = rng.uniform(0.5, 0.9)
        pebbles.append(Manifold.sphere(r, 12).scale((1.2, 1.0, 0.6)).translate((x, y, zg - 0.1)))
    rng_b = np.random.default_rng(seed + 7)
    pebbles += [_plate_boulder(x, y, r, zg, rng_b) for x, y, r in ((10.6, -10.6, 1.6), (-10.8, -10.5, 1.3),
                                                                   (10.5, 10.6, 1.5), (-10.6, 10.7, 1.2))]
    shaft = box(-s, s, -s, s, 0, zc0 + 0.01)
    tex = []
    for i, rot in enumerate((0, 90, 180, -90)):
        t = drystone_texture(2 * s, zg, zc0, rng, parity=i % 2, qseed=seed + 3, q_long=6.5, q_short=4.0,
                             proud=(0.25, 0.65), length=(3.0, 6.5), course=(2.2, 3.6))
        # face-local front at y = -s; rotate to each face
        tex.append(t.translate((0, -s, 0)).rotate((0, 0, rot)))
    # corbel table: a shallow continuous core course carrying individual stepped corbel stones
    # (three 1 mm steps over 1.3 mm each) with open gaps between them, and stepped corner stones
    zz = zc0 + 3.9
    core = Manifold.batch_hull([box(-s, s, -s, s, zc0, zc0 + 0.01), box(-s - 1.2, s + 1.2, -s - 1.2, s + 1.2, zz - 0.01, zz)])
    stones = []
    for rot in (0, 90, 180, -90):
        for x in np.arange(-s + 3.0, s - 2.0, 2.9):     # clear of the ladder notch edges (no slivers)
            st = U([box(x - 0.85, x + 0.85, -(s + k + 1.0), -s + 0.3, zc0 + k * 1.3, zz) for k in range(3)])
            stones.append(st.rotate((0, 0, rot)))
        corner = U([box(-(s + k + 1.0), -s + 1.6, -(s + k + 1.0), -s + 1.6, zc0 + k * 1.3, zz) for k in range(3)])
        stones.append(corner.rotate((0, 0, rot)))
    cors = [core] + stones
    slab = Manifold.batch_hull([box(-HALF + 0.2, HALF - 0.2, -HALF + 0.2, HALF - 0.2, zz - 0.01, zz),
                                box(-HALF, HALF, -HALF, HALF, zz + 0.2, zp - 0.3),
                                box(-HALF + 0.3, HALF - 0.3, -HALF + 0.3, HALF - 0.3, zp - 0.01, zp)])
    # flagstone joints on the platform
    gw = fdm_pick(0.35, 0.55)
    flags = [box(-HALF - 1, HALF + 1, y - gw / 2, y + gw / 2, zp - 0.35, zp + 1) for y in (-4.6, 3.8)]
    flags += [box(x - gw / 2, x + gw / 2, -HALF - 1, -4.6, zp - 0.35, zp + 1) for x in (-2.5, 6.0)]
    flags += [box(x - gw / 2, x + gw / 2, -4.6, 3.8, zp - 0.35, zp + 1) for x in (-6.5, 3.0)]
    flags += [box(x - gw / 2, x + gw / 2, 3.8, HALF + 1, zp - 0.35, zp + 1) for x in (-1.0, 7.5)]
    platform = D(U(cors + [slab]), flags)

    # ---- ladder up the front face through a notch in the corbel and platform edge
    lx = 3.0                                   # ladder half-width (rail centres)
    rr = config.r_haft(0.6)
    rg = config.r_haft(0.45)
    yb, yt = -s - 2.6, -s - 1.2               # rail y at the foot and at the top
    notch = box(-lx - 1.6, lx + 1.6, -HALF - 1, -s + 0.01, zc0 - 0.5, zp + 1)
    platform = D(platform, [notch])
    rails = [rod((x, yb, zg - 0.3), (x, yt, zp), rr, 16) for x in (-lx, lx)]
    rungs = []
    for z in np.arange(zg + 3.0, zp - 0.5, 3.2):
        y = yb + (yt - yb) * (z - zg) / (zp - zg)
        rungs.append(cyl_x(y, z, rg, -lx, lx, 16))
    # top step filling the notch at platform level, and iron staples pinning the rails to the wall
    top_step = box(-lx - 1.6, lx + 1.6, -s - 0.6, -s + 0.2, zp - 1.6, zp)
    staples = [box(x - 0.5, x + 0.5, yt - 0.3, -s + 0.3, z - 0.5, z + 0.5) for x in (-lx, lx) for z in (zp - 6.0, zp - 22.0)]
    ladder = U(rails + rungs + [top_step] + staples)

    # ---- store door in the back face
    dw, dh = 7.0, 13.0
    door_cut = box(-dw / 2, dw / 2, s - 0.8, s + 2, zg, zg + dh - dw / 2) + \
        cyl_y(0, zg + dh - dw / 2, dw / 2, s - 0.8, s + 2, config.seg(40))
    planks = []
    for x in np.arange(-dw / 2 + 1.75, dw / 2 - 0.5, 1.75):
        planks.append(box(x - 0.17, x + 0.17, s - 0.9, s - 0.6, zg, zg + dh))
    strap = [box(-dw / 2, dw / 2, s - 1.1, s - 0.6, z, z + fdm_min(0.8, 1.1)) for z in (zg + 2.5, zg + 7.5)]
    arch = cyl_y(0, zg + dh - dw / 2, dw / 2 + 1.6, s - 0.2, s + 0.9, config.seg(40)) - \
        cyl_y(0, zg + dh - dw / 2, dw / 2, s - 1, s + 2, config.seg(40)) - box(-10, 10, s - 2, s + 2, 0, zg + dh - dw / 2)
    jambs = [box(sx * dw / 2 + (0 if sx > 0 else -1.6), sx * dw / 2 + (1.6 if sx > 0 else 0), s - 0.2, s + 0.9, zg,
                 zg + dh - dw / 2) for sx in (-1, 1)]
    ring = cyl_y(1.8, zg + 6.0, 0.6, s - 1.4, s - 0.6, 16)

    # ---- fire pole on a dry-stone pedestal in the back-left corner, bracket arm and basket
    # The pedestal is a right-triangular pier (6.5 mm legs) that stays outside a 25 mm base's
    # circle; it carries the pole 12 mm up, so the pole's free span is 16 mm at r 1.5 mm.
    e = HALF - 0.3
    Lp = 6.5
    zt = zp + 12.0
    col = lambda x, y, z0_, z1_: box(x - 0.005, x + 0.005, y - 0.005, y + 0.005, z0_, z1_)

    def tri(L, z0_, z1_, i=0.0):
        """Right-triangular pier section (legs L along the two outer faces) with its two acute
        corners cut back by 1 mm flats; i insets it (for the bed-joint cutters)."""
        x0_, y0_, Li = -e + i, e - i, L - 2.41 * i
        return Manifold.batch_hull([col(x0_, y0_, z0_, z1_), col(x0_ + Li - 1, y0_, z0_, z1_),
                                    col(x0_ + Li - 1, y0_ - 1, z0_, z1_), col(x0_ + 1, y0_ - Li + 1, z0_, z1_),
                                    col(x0_, y0_ - Li + 1, z0_, z1_)])
    pier = U([tri(Lp, zp - 0.5, zt), Manifold.batch_hull([tri(Lp, zt - 0.01, zt), tri(Lp + 0.8, zt + 0.8, zt + 1.6)])])
    gwp = fdm_pick(0.35, 0.55)
    pier = D(pier, [tri(Lp + 1, z - gwp / 2, z + gwp / 2) - tri(Lp, z - 1, z + 1, i=0.4)
                    for z in np.arange(zp + 2.4, zt - 0.8, 2.4)])
    px, py = -e + 1.9, e - 1.9                # incentre of the pier
    rp = 1.5
    bx, by = -5.8, 5.8
    zb = zp + 28.0
    pole = rod((px, py, zt - 3.0), (px, py, zb + 2.0), rp, 20)
    socket = [pier]
    arm = rod((px, py, zb + 1.0), (bx, by, zb + 1.0), 1.3, 16)
    strut = rod((px, py, zb - 7.0), (bx - 0.8 * (bx - px) / abs(bx - px), by - 0.8 * (by - py) / abs(by - py), zb - 0.2),
                config.r_haft(0.8), 16)
    stem = rod((bx, by, zb + 1.0), (bx, by, zb - 0.3), 1.3, 16)
    basket = fire_basket(bx, by, zb - 0.3, rng)
    lit = flame(bx, by, zb + 6.5, np.random.default_rng(seed + 9))

    # ---- split logs stacked at the foot of the right face
    logs = []
    rl = 1.2
    for side, row, n in ((1, 0, 1), (1, 1, 1), (1, 2, 1), (-1, 0, 1), (-1, 1, 1)):
        zc = zg + rl - 0.2 + row * (2 * rl - 0.3)
        for k in range(n):
            xc = side * (s + 0.2 + rl)
            ya, yb2 = -7.5 + rng.uniform(0, 0.8), 6.5 - rng.uniform(0, 0.8)
            lg = cyl_y(xc, zc, rl, ya, yb2, config.seg(24))
            if not config.FDM:
                for ye in (ya, yb2):
                    lg = lg - (cyl_y(xc, zc, rl * 0.55, ye - 0.25, ye + 0.25, 16) -
                               cyl_y(xc, zc, rl * 0.55 - 0.3, ye - 1, ye + 1, 16))
            logs.append(lg)

    tower = U([plate, D(U([shaft] + tex), [door_cut]), platform, ladder] + pebbles + planks + strap + jambs +
              [arch, ring, pole, arm, strut, stem, basket] + socket + logs)
    return {"tower": tower ^ box(-HALF, HALF, -HALF, HALF, 0, 200), "flame": lit}


MTN_BEACON = {
    "mtn_beacon": ("Beacon Tower", (1, 1), beacon),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_beacon.py",
#  "items": [
#   {"id": "village:mtn_beacon", "name": "Beacon Tower", "kind": "building", "grid_w": 1, "grid_h": 1, "preview": "dnd-minis/previews/village/mtn_beacon.jpg", "function": "beacon",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
