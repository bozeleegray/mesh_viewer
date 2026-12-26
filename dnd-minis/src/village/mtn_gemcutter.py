"""Mountain Stone Town (#167): Gem Cutter's Shop (#185), key `mtn_gemcutter`.

A small dry-stone workshop on a 2x2 footprint with its ridge along X and its long face to the front:
barred windows, an iron-bound plank door standing open against the front wall under a runed
lintel, and a flagged apron in front. Inside, an L-shaped stone counter with a treadle-less
lapidary wheel in a water trough, a tray of gems, scales, a strongbox, a stool and a jar shelf. Detail pass:
a hanging gem sign, ore crates, a split geode and a tool rail.
Two prints: `walls` (apron, walls, door, interior) and `roof` (removable stone-slab gable roof).

Builders return {piece_name: Manifold} in assembled position (vkit conventions: mm, Z up, front -Y).
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.mountain import _stone, drystone_walls, slate_roof
from village.mtn_shrine import band_cut
from village.vkit import (FLOOR, G, T, D, U, box, cyl, cyl_x, cyl_y, door_leaf, floor_flags, on_face, rod)
from village.vkit_fit import make_room

W, DP, HW = 42.0, 38.0, 36.0
YC = 4.0
DOOR = {"kind": "door", "u": -10.0, "z0": FLOOR, "w": 12.0, "h": 31.0}
WIN_F = {"kind": "window", "u": 14.0, "z0": 16.0, "w": 6.0, "h": 9.0}
WIN_S = {"kind": "window", "u": 0.0, "z0": 16.0, "w": 7.0, "h": 9.0}
FACES = {"front": [DOOR, WIN_F], "left": [WIN_S], "right": [WIN_S], "back": []}


# ------------------------------------------------------------------ walls, bars, door
def window_bars(o, face):
    """Three vertical iron bars and a flat cross bar, mid-wall, embedded in sill and lintel."""
    u, z0, w, h = o["u"], o["z0"], o["w"], o["h"]
    b = fdm_min(0.8, 1.1)
    ym = T / 2
    parts = []
    for k in (-1, 0, 1):
        x = u + k * w / 3
        parts.append(box(x - b / 2, x + b / 2, ym - b / 2, ym + b / 2, z0 - 0.5, z0 + h + 0.5))
    zm = z0 + h * 0.55                                   # at the kit transom height, so they fuse cleanly
    parts.append(box(u - w / 2 - 0.5, u + w / 2 + 0.5, ym - b / 2, ym + b / 2, zm - b / 2, zm + b / 2))
    return on_face(U(parts), face, W, DP)


def door_assembly():
    """Open plank door leaf with iron bands, rivets and a lock plate, plus the runed lintel."""
    u, w, z0, h = DOOR["u"], DOOR["w"], DOOR["z0"], DOOR["h"]
    x0, x1 = u + w / 2, u + w / 2 + 12.0                 # leaf lies against the wall right of the door
    z1 = z0 + h
    y0 = fdm_pick(-1.0, -1.3)
    leaf = door_leaf(x0, x1, z0, z1)
    bh = fdm_min(1.0, 1.2)
    parts = [leaf]
    for dz in (8.5, 13.0, 17.5, 22.0):
        z = z0 + dz
        parts.append(box(x0 + 0.4, x1 - 0.4, y0 - 0.5, y0 + 0.3, z, z + bh))
        if not config.FDM:
            x = x0 + 1.0
            while x < x1 - 0.9:
                parts.append(Manifold.sphere(0.5, 12).translate((x, y0 - 0.5, z + bh / 2)))
                x += 2.4
    xk, zk = x1 - 2.2, z0 + 15.3
    plate = box(xk - 1.2, xk + 1.2, y0 - 0.4, y0 + 0.1, zk - 1.6, zk + 1.6)
    if not config.FDM:
        plate = D(plate, [cyl_y(xk, zk + 0.35, 0.35, y0 - 1, y0 - 0.1, 16),
                          box(xk - 0.15, xk + 0.15, y0 - 1, y0 - 0.1, zk - 0.7, zk + 0.35)])
    parts.append(plate)
    # runed lintel stone over the door
    lx0, lx1 = u - w / 2 - 3.4, u + w / 2 + 3.4
    zt = z0 + h
    lint = _stone(lx0, lx1, zt, HW - 0.1, 1.3)
    if config.FDM:
        lint = D(lint, [box(lx0 + 1.2, lx1 - 1.2, -3, -1.3 + 0.45, zt + 0.7, HW - 0.8)])
    else:
        lint = D(lint, [band_cut(lx0 + 0.6, lx1 - 0.6, zt + 0.1, HW - 0.3, -1.3, 3.0)])
    parts.append(lint)
    return U(parts)


# ------------------------------------------------------------------ interior
def counter(top):
    """L-shaped stone counter (runs A and B) with a chamfered wooden top slab on run A."""
    zs = top - 1.2
    a = box(-6.0, 18.8, 2.0, 8.0, FLOOR - 0.3, zs)
    b = box(14.6, 18.8, 8.0, 17.0, FLOOR - 0.3, zs)
    jw = fdm_pick(0.25, 0.45)
    joints = [box(x - jw / 2, x + jw / 2, 1.65, 2.35, FLOOR + 0.6, zs + 0.01) for x in (0.0, 6.0, 12.0)]
    joints += [box(14.25, 14.95, y - jw / 2, y + jw / 2, FLOOR + 0.6, zs + 0.01) for y in (11.0, 14.0)]
    stone = D(a + b, joints)
    slab = Manifold.batch_hull([box(-6.0, 18.8, 2.0, 8.0, top - 1.2, top - 1.19),
                                box(-6.0, 18.8, 1.2, 8.0, top - 0.4, top)])
    slab_b = box(14.6, 18.8, 8.0, 17.0, zs - 0.01, top)
    return U([stone, slab, slab_b])


def gem(x, y, z, r, rng):
    g = Manifold.sphere(r, 6).scale((1.0, 1.0, rng.uniform(0.85, 1.15)))
    g = g.rotate(tuple(rng.uniform(0, 360, 3)))
    return g.translate((x, y, z + r * 0.4))


def wheel(top, rng):
    cx, cy = 10.0, 5.0
    zc = top + 4.6
    th = fdm_min(1.0, 1.3)
    ra = fdm_pick(0.6, 0.7)
    rr = fdm_min(0.45, 0.6)
    wh = cyl_y(cx, zc, 4.0, cy - th / 2, cy + th / 2, config.seg(64))
    if not config.FDM:
        ring = cyl_y(cx, zc, 4.2, cy - 0.2, cy + 0.2, config.seg(64)) - cyl_y(cx, zc, 3.7, cy - 1, cy + 1, config.seg(64))
        wh = wh - ring
    parts = [wh, cyl_y(cx, zc, ra, cy - 3.0, cy + 3.0, 20)]
    for yy in (cy - 1.6, cy + 1.6):
        for s in (-1, 1):
            parts.append(rod((cx + s * 2.4, yy, top - 0.2), (cx, yy, zc), rr))
    # crank on the +Y end
    ya = cy + 2.6
    parts.append(rod((cx, ya, zc), (cx, ya, zc + 2.4), rr))
    parts.append(Manifold.sphere(0.8, 16).translate((cx, ya, zc + 2.4)))
    # water trough
    wt = fdm_min(0.8, 1.2)
    tr = box(cx - 3.5, cx + 3.5, cy - 2.0, cy + 2.0, top - 0.2, top + 1.6)
    tr = tr - box(cx - 3.5 + wt, cx + 3.5 - wt, cy - 2.0 + wt, cy + 2.0 - wt, top + 0.8, top + 2.0)
    parts.append(tr)
    return U(parts)


def gems_and_tray(top, rng):
    rim = fdm_pick(0.8, 1.0)
    tray = box(-4.0, 2.0, 3.0, 7.0, top - 0.1, top + 1.2) - box(-4.0 + rim, 2.0 - rim, 3.0 + rim, 7.0 - rim, top + 0.5, top + 2)
    parts = [tray]
    gmin = fdm_pick(0.5, 0.6)
    for (x, y) in ((-2.4, 4.5), (-0.6, 4.5), (-2.0, 5.7), (0.0, 5.6)):
        parts.append(gem(x, y, top + 0.5, max(gmin, rng.uniform(0.5, 0.65)), rng))
    for (x, y) in ((3.0, 3.6), (4.4, 5.5), (3.2, 6.8)):
        parts.append(gem(x, y, top, max(gmin, rng.uniform(0.5, 0.8)), rng))
    return U(parts)


def scales(top):
    x, yc = 16.6, 12.5
    rr = fdm_min(0.4, 0.6)
    zb = top + 5.0
    parts = [box(x - 1.0, x + 1.0, yc - 1.0, yc + 1.0, top - 0.1, top + 1.0),
             rod((x, yc, top + 0.8), (x, yc, zb), rr),
             rod((x, yc - 3.0, zb), (x, yc + 3.0, zb), rr)]
    for s in (-1, 1):
        y = yc + s * 3.0
        parts.append(cyl(x, y, top + 1.6, 1.3, 0.5, 24))
        parts.append(rod((x, y, top + 1.7), (x, y, zb + 0.1), rr))
    return U(parts)


def strongbox(x, y):
    z = FLOOR
    body = box(x - 4.0, x + 4.0, y - 2.5, y + 2.5, z - 0.2, z + 4.0)
    lid = cyl_x(y, z + 4.0, 2.5, x - 4.0, x + 4.0, 32) ^ box(x - 5, x + 5, y - 3, y + 3, z + 3.99, z + 8)
    parts = [body, lid]
    bw = fdm_min(0.9, 1.1)
    for dx in (-2.6, 2.6):
        band = box(x + dx - bw / 2, x + dx + bw / 2, y - 2.8, y + 2.8, z - 0.2, z + 4.0)
        cap = cyl_x(y, z + 4.0, 2.8, x + dx - bw / 2, x + dx + bw / 2, 32) ^ box(x - 5, x + 5, y - 3, y + 3, z + 3.99, z + 8)
        parts += [band, cap]
    parts.append(box(x - 1.0, x + 1.0, y - 2.9, y - 2.3, z + 2.2, z + 4.6))
    return U(parts)


def stool(x, y):
    rr = fdm_min(0.45, 0.6)
    parts = [cyl(x, y, FLOOR + 6.4, 2.4, 1.0, 32)]
    for k in range(3):
        a = math.radians(90 + 120 * k)
        parts.append(rod((x + 1.4 * math.cos(a), y + 1.4 * math.sin(a), FLOOR + 6.8),
                         (x + 2.9 * math.cos(a), y + 2.9 * math.sin(a), FLOOR - 0.2), rr))
    return U(parts)


def shelf():
    yb = 20.6
    zs = FLOOR + 16.0
    th = fdm_min(1.0, 1.2)
    top = box(-14.0, 4.0, yb - 3.0, yb + 0.2, zs - th, zs)
    bw = fdm_min(1.0, 1.2)
    parts = [top]
    for xc in (-13.0, 3.0):
        parts.append(Manifold.batch_hull([box(xc - bw / 2, xc + bw / 2, yb - 3.0, yb - 2.6, zs - th - 0.1, zs - th + 0.1),
                                          box(xc - bw / 2, xc + bw / 2, yb - 0.2, yb + 0.2, zs - th - 2.8, zs - th)]))
    for x in (-9.5, -5.0, -0.5):
        parts.append(cyl(x, yb - 1.7, zs - 0.1, 1.2, 2.5, 24))
    return U(parts)


def apron(rng):
    """Flagstone apron in front of the shop, level with the floor, with grooved joints."""
    y0, y1 = -G + 0.4, YC - DP / 2 + 0.01
    x0, x1 = -G + 0.4, G - 0.4
    slab = box(x0, x1, y0, y1, 0.0, FLOOR)
    g = []
    for y in np.arange(y1 - 4.6, y0 + 2.0, -4.6):
        g.append(box(x0 - 1, x1 + 1, y - 0.2, y + 0.2, FLOOR - 0.3, FLOOR + 0.1))
    ys = list(np.arange(y1, y0, -4.6)) + [y0]
    for ya, yb in zip(ys[1:], ys[:-1]):
        x = x0 + rng.uniform(2.0, 5.0)
        while x < x1 - 2.0:
            g.append(box(x - 0.2, x + 0.2, ya, yb, FLOOR - 0.3, FLOOR + 0.1))
            x += rng.uniform(4.0, 7.0)
    return D(slab, g)


# ------------------------------------------------------------------ detail pass
def _rough(x, y, z, r, rng, n=5):
    """A heap of n rough ore lumps (squashed, randomly turned spheres) around (x, y) resting at z."""
    out = []
    for _ in range(n):
        a = rng.uniform(0, 2 * math.pi)
        d = rng.uniform(0, r)
        s_ = rng.uniform(0.7, 1.1)
        out.append(Manifold.sphere(1.0, 10).scale((s_ * 1.2, s_, s_ * 0.8)).rotate((0, 0, float(rng.uniform(0, 180))))
                   .translate((x + d * math.cos(a), y + d * math.sin(a), z + s_ * 0.5)))
    return out


def shop_sign():
    """Hanging shop sign left of the door: an iron arm out from the front wall with a brace, two short
    chains and a board (in the YZ plane, read from the side) with a raised faceted gem on both faces."""
    yw = YC - DP / 2                                   # outer face of the front wall
    x, z = -19.0, FLOOR + 29.0
    rr = config.r_haft(0.45)
    parts = [box(x - 0.8, x + 0.8, yw - 0.4, yw + 1.2, z - 2.2, z + 0.8),
             rod((x, yw - 0.2, z), (x, yw - 6.2, z), config.r_haft(0.55)),
             rod((x, yw - 0.2, z - 2.0), (x, yw - 4.0, z - 0.1), rr)]
    bt = fdm_pick(0.9, 1.2)
    y0, y1 = yw - 6.0, yw - 1.4
    zb0, zb1 = z - 6.6, z - 2.2
    for y in (y0 + 0.5, y1 - 0.5):
        parts.append(rod((x, y, z - 0.1), (x, y, zb1 - 0.1), rr))
    parts.append(box(x - bt / 2, x + bt / 2, y0, y1, zb0, zb1))
    yc, zc = (y0 + y1) / 2, (zb0 + zb1) / 2
    gem = Manifold.batch_hull([box(x - bt / 2 - 0.35, x + bt / 2 + 0.35, yc - 1.4, yc + 1.4, zc + 0.5, zc + 0.9),
                               box(x - bt / 2 - 0.35, x + bt / 2 + 0.35, yc - 0.05, yc + 0.05, zc - 1.4, zc - 1.3)])
    parts.append(gem)
    return U(parts)


def ore_crate(x, y, rng):
    """Open slatted crate of rough ore on the apron."""
    w = fdm_pick(0.8, 1.1)
    c = box(x - 3.0, x + 3.0, y - 2.2, y + 2.2, FLOOR - 0.1, FLOOR + 3.4) - box(x - 3.0 + w, x + 3.0 - w, y - 2.2 + w, y + 2.2 - w, FLOOR + 0.8, FLOOR + 5)
    if not config.FDM:
        c = D(c, [box(x - 3.1, x + 3.1, y - 2.3, y + 2.3, FLOOR + z - 0.12, FLOOR + z + 0.12) -
                  box(x - 2.9, x + 2.9, y - 2.1, y + 2.1, FLOOR, FLOOR + 5) for z in (1.15, 2.3)])
    fill = box(x - 3.0 + w - 0.05, x + 3.0 - w + 0.05, y - 2.2 + w - 0.05, y + 2.2 - w + 0.05, FLOOR + 0.7, FLOOR + 2.6)
    return U([c, fill] + _rough(x, y, FLOOR + 2.4, 1.6, rng, 6))


def geode(x, y, rng):
    """Split geode on the apron: a rough half-shell lying open side up with crystal points inside."""
    r = 2.2
    w = fdm_pick(0.8, 1.4)
    sh = (Manifold.sphere(r, config.seg(24)) - Manifold.sphere(r - w, config.seg(24))) ^ box(-5, 5, -5, 5, -5, 0.0)
    sh = sh.scale((1.0, fdm_pick(0.85, 1.0), 0.9)).translate((x, y, FLOOR + 1.9))
    cr = []
    for _ in range(7):
        a = rng.uniform(0, 2 * math.pi)
        d = rng.uniform(0.0, 0.9)
        h = rng.uniform(0.9, 1.5)
        b = fdm_pick(0.35, 0.5)
        cr.append(Manifold.batch_hull([box(-b, b, -b, b, 0, 0.01), box(-0.05, 0.05, -0.05, 0.05, h, h + 0.01)])
                  .rotate((float(rng.uniform(-25, 25)), float(rng.uniform(-25, 25)), 0))
                  .translate((x + d * math.cos(a), y + d * 0.85 * math.sin(a), FLOOR + 0.4)))
    return U([sh, cyl(x, y, FLOOR - 0.1, 1.2, 0.7, 16)] + cr)


def tool_rail():
    """Tool rail on the left inner wall (x = -W/2 + T): a batten with pegs carrying four chisels and
    files and a mallet."""
    xw = -W / 2 + T
    z = FLOOR + 17.0
    parts = [box(xw - 0.3, xw + 1.0, -10.0, 2.0, z - 0.6, z + 0.6)]
    rr = config.r_haft(0.4)
    for k, y in enumerate((-8.6, -6.6, -4.6, -2.6)):
        L = 4.0 + 0.6 * (k % 2)
        parts.append(rod((xw + 0.9, y, z - 0.3), (xw + 0.9, y, z - 0.3 - L), rr))
        parts.append(box(xw + 0.5, xw + 0.5 + fdm_pick(0.9, 1.2), y - 0.6, y + 0.6, z - 1.8, z - 0.2))       # handle
    my = -0.2
    parts.append(rod((xw + 0.9, my, z - 0.2), (xw + 0.9, my, z - 4.6), config.r_haft(0.45)))
    parts.append(cyl_y(xw + 1.1, z - 5.4, 0.9, my - 1.4, my + 1.4, 16))
    return U(parts)


# ------------------------------------------------------------------ builder
@make_room(("walls", "roof"))
def gemcutter(seed=185):
    """Gem Cutter's Shop (#185), 2x2: dry-stone shop with barred windows, an iron-bound plank door
    open against the front wall under a runed lintel, an L-shaped stone counter with a lapidary
    wheel in a water trough, gems, scales, strongbox, stool and jar shelf; flagged apron; removable
    stone-slab roof."""
    rng = np.random.default_rng(seed)
    body = drystone_walls(W, DP, HW, FACES, rng, qseed=seed + 11, win_style="drystone")
    bars = [window_bars(o, f) for f, ops in FACES.items() for o in ops if o["kind"] == "window"]
    shell_ = U([body] + bars + [on_face(door_assembly(), "front", W, DP)]).translate((0, YC, 0))
    shell_ = shell_ - floor_flags(W, DP, FLOOR, rng, size=5.0).translate((0, YC, 0))
    top = FLOOR + 11.0
    r2 = np.random.default_rng(seed + 3)
    inner = U([counter(top), wheel(top, r2), gems_and_tray(top, r2), scales(top),
               strongbox(-12.0, 16.0), stool(10.0, 12.0), shelf()])
    r5 = np.random.default_rng(seed + 5)
    extra = U([shop_sign(), ore_crate(14.5, -20.5, r5), geode(7.0, -21.0, r5), tool_rail(),
               ore_crate(-14.0, -6.0, r5)])
    walls = U([shell_, inner, apron(np.random.default_rng(seed + 4)), extra])
    roof = slate_roof(W, DP, HW, seed, kind="slab", row=4.6, oe=2.4, og=2.0, chimney=CHIMNEY)
    return {"walls": walls, "roof": roof.translate((0, YC, 0))}


CHIMNEY = (10.0, 15.0, 4.0, 9.0)
gemcutter.open_view = (("roof",),)

MTN_GEMCUTTER = {
    "mtn_gemcutter": ("Gem Cutter's Shop", (2, 2), gemcutter),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_gemcutter.py",
#  "items": [
#   {"id": "village:mtn_gemcutter", "name": "Gem Cutter's Shop", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/mtn_gemcutter.jpg", "function": "gemcutter",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
