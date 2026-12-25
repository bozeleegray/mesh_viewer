"""Mountain Stone Town (#167): Hot Spring Bathhouse (#184), key `mtn_bathhouse`.

A dry-stone bathhouse on a 2x3 footprint with an arched, voussoir-dressed entrance. Inside, two
stepped stone pools (raised kerb basins, the upper spilling into the lower), steam vents with
grates and rising plumes, side benches and a bucket. Two prints: `walls` and `roof` (removable
45-degree stone-slab roof with a ridge vent lantern).

Builders return {piece_name: Manifold} in assembled position (vkit conventions: mm, Z up, front -Y).
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.mountain import _stone, drystone_walls, slate_roof
from village.vkit import FLOOR, T, D, U, box, cyl, cyl_y, floor_flags, on_face, rod

W, DP, HW = 44.0, 70.0, 36.0
DOOR = {"kind": "arch_door", "u": 0.0, "z0": FLOOR, "w": 14.0, "h": 31.0}
Z_LO, Z_UP = FLOOR + 3.6, FLOOR + 7.6          # water levels
YL, YU = 8.0, 25.0                             # pool centres


def entrance_ring():
    """Proud voussoir ring and keystone round the arched door, face-local (front face at y=0)."""
    w = DOOR["w"]
    zs = FLOOR + DOOR["h"] - w / 2
    ring = (cyl_y(0, zs, w / 2 + 2.2, -1.2, 0.3, config.seg(64)) - cyl_y(0, zs, w / 2, -2, 2, config.seg(64))
            - box(-20, 20, -2, 1, zs - 20, zs))
    angs = (-60, -30, 0, 30, 60) if config.FDM else (-67.5, -45, -22.5, 0, 22.5, 45, 67.5)
    hw = 0.35 if config.FDM else 0.2
    joints = [box(-hw, hw, -2, -0.95, -w / 2 - 3, w / 2 + 3).rotate((0, a, 0)).translate((0, 0, zs)) for a in angs]
    joints = [j - cyl_y(0, zs, w / 2 + 0.01, -3, 3) for j in joints]
    ring = D(ring, joints)
    key = _stone(-1.6, 1.6, zs + w / 2 - 0.4, zs + w / 2 + 2.6, 1.6)
    return ring + key


def wall_shell(rng, seed):
    faces = {"front": [DOOR],
             "left": [{"kind": "window", "u": 0.0, "z0": 18.0, "w": 6.0, "h": 8.0}],
             "right": [{"kind": "window", "u": 0.0, "z0": 18.0, "w": 6.0, "h": 8.0}]}
    s = drystone_walls(W, DP, HW, faces, rng, qseed=seed + 11, win_style="drystone")
    s = s + on_face(entrance_ring(), "front", W, DP)
    return s - floor_flags(W, DP, FLOOR, rng, size=5.0)


def kerb(cx, cy, ow, od, ztop, zwater):
    """Solid stone kerb basin: solid to the water level, open above it, with vertical joints."""
    t = 2.4
    k = box(cx - ow / 2, cx + ow / 2, cy - od / 2, cy + od / 2, FLOOR - 0.3, ztop)
    k = D(k, [box(cx - ow / 2 + t, cx + ow / 2 - t, cy - od / 2 + t, cy + od / 2 - t, zwater, ztop + 1)])
    jw = fdm_pick(0.2, 0.4)
    cuts = []
    for x in np.arange(cx - ow / 2 + 6.0, cx + ow / 2 - 3.0, 6.0):
        cuts += [box(x - jw, x + jw, cy - od / 2 - 1, cy - od / 2 + 0.4, zwater + 0.5, ztop + 1),
                 box(x - jw, x + jw, cy + od / 2 - 0.4, cy + od / 2 + 1, zwater + 0.5, ztop + 1)]
    for y in np.arange(cy - od / 2 + 6.0, cy + od / 2 - 3.0, 6.0):
        cuts += [box(cx - ow / 2 - 1, cx - ow / 2 + 0.4, y - jw, y + jw, zwater + 0.5, ztop + 1),
                 box(cx + ow / 2 - 0.4, cx + ow / 2 + 1, y - jw, y + jw, zwater + 0.5, ztop + 1)]
    return D(k, cuts)


def ripples(cx, cy, ow, od, zw, rng):
    out = []
    for _ in range(2):
        x = cx + rng.uniform(-ow / 2 + 6, ow / 2 - 6)
        y = cy + rng.uniform(-od / 2 + 6, od / 2 - 6)
        for r in (1.6, 2.8, 4.0):
            out.append(cyl(x, y, zw - 0.05, r, 0.35, 40) - cyl(x, y, zw - 1, r - 0.6, 3, 40))
    return out


def pools(rng):
    lo = kerb(0, YL, 32.0, 26.0, FLOOR + 5.0, Z_LO)
    up = kerb(0, YU, 24.0, 12.0, FLOOR + 9.0, Z_UP)
    yf = YU - 6.0
    up = D(up, [box(-2.0, 2.0, yf - 1, yf + 2.4 + 0.1, Z_UP, FLOOR + 10)])      # spill notch to water level
    fall = Manifold.batch_hull([box(-1.8, 1.8, yf - 0.6, yf + 0.2, Z_UP - 0.01, Z_UP),
                                box(-1.8, 1.8, yf - 2.4, yf + 0.2, Z_LO, Z_LO + 0.01)])
    yk = YL - 13.0
    step = box(-5, 5, yk - 3.6, yk + 0.3, FLOOR - 0.3, FLOOR + 2.5)
    parts = [lo, up, fall, step]
    if not config.FDM:
        parts += ripples(0, YL, 32.0, 26.0, Z_LO, rng) + ripples(0, YU, 24.0, 12.0, Z_UP, rng)
    return U(parts)


def vent(x, y):
    zf = FLOOR
    ring = cyl(x, y, zf - 0.05, 3.0, 0.85, 40) - cyl(x, y, zf - 1, 2.0, 3, 40)
    bw = fdm_min(0.6, 1.0)
    bars = [box(x - 2.2, x + 2.2, y + o - bw / 2, y + o + bw / 2, zf - 0.3, zf + 0.8) for o in (-1.2, 0.0, 1.2)]
    base = cyl(x, y, zf - 0.3, 2.1, 0.4, 40)
    grate = U([ring, base] + bars)
    # billowing steam column: lumps that swell, drift and thin out as they rise (all above the grate)
    s = lambda r, dx, dy, dz: Manifold.sphere(r, 24).translate((x + dx, y + dy, zf + dz))
    lumps = [s(1.5, 0, 0, 1.6), s(1.9, 0.5, 0.2, 5.0), s(2.3, -0.4, 0.4, 8.6), s(2.0, 0.6, 0.1, 12.2),
             s(1.4, -0.2, -0.2, 15.2)]
    plume = U([Manifold.batch_hull([a, b]) for a, b in zip(lumps[:-1], lumps[1:])])
    return grate + plume


def interior():
    parts = []
    for s in (-1, 1):
        xw = s * (W / 2 - T)
        xa, xb = sorted((xw + s * 0.1, xw - s * 3.6))
        bz = FLOOR + 5.0
        parts.append(box(xa, xb, -28.0, -12.0, bz - 1.2, bz))
        parts += [box(xa, xb, y - 0.9, y + 0.9, FLOOR - 0.3, bz - 1.1) for y in (-26.5, -13.5)]
    # towels on the left bench
    xl = -(W / 2 - T) + 1.8
    bz = FLOOR + 5.0
    for i in range(3):
        parts.append(box(xl - 2.0 + 0.2 * i, xl + 2.0 + 0.2 * i, -24.0 + 0.4 * i, -21.0 + 0.4 * i, bz - 0.1 + 0.8 * i, bz + 0.8 * (i + 1)))
    # bucket
    bx, by, rb = 8.0, -12.0, 1.9
    wt = fdm_min(0.6, 1.0)
    bucket = cyl(bx, by, FLOOR - 0.2, rb, 3.4, 32) - cyl(bx, by, FLOOR + 0.8, rb - wt, 4, 32)
    hoops = [cyl(bx, by, FLOOR + z, rb + 0.2, 0.5, 32) - cyl(bx, by, FLOOR + z - 1, rb - 0.5, 3, 32) for z in (0.6, 2.2)]
    parts += [bucket] + hoops
    parts += [vent(-12.0, -25.0), vent(12.0, -25.0), vent(0.0, -19.0)]
    parts += [spout(), wash_set(-17.9, 0.0), wash_set(17.9, 4.0), robe_pegs()]
    return U(parts)


# ------------------------------------------------------------------ detail pass
def spout():
    """Carved stone spout on the back wall feeding the upper pool: a back plate, a corbelled channel
    projecting over the pool (open groove on resin) and a falling stream landing in a splash ring."""
    yw = DP / 2 - T                                   # inner face of the back wall
    zc = FLOOR + 16.0
    plate = box(-2.6, 2.6, yw - 1.0, yw + 0.1, zc - 3.6, zc + 3.0)
    cap = box(-3.0, 3.0, yw - 1.4, yw + 0.1, zc + 2.4, zc + 3.4)
    ch = Manifold.batch_hull([box(-1.0, 1.0, yw - 1.0, yw - 0.9, zc - 3.4, zc + 1.4),
                              box(-0.8, 0.8, 28.0, 28.1, zc - 0.2, zc + 0.8)])
    if not config.FDM:
        ch = ch - Manifold.batch_hull([box(-0.4, 0.4, yw - 1.2, yw - 1.1, zc + 0.9, zc + 2),
                                       box(-0.35, 0.35, 27.9, 28.0, zc + 0.4, zc + 2)])
    rs = fdm_pick(0.6, 0.8)
    stream = cyl(0, 28.35, Z_UP - 0.05, rs, zc + 0.1 - Z_UP, 20)
    splash = cyl(0, 28.35, Z_UP - 0.1, rs + 0.9, fdm_pick(0.5, 0.8), 24, r2=rs)
    return U([plate, cap, ch, stream, splash])


def wash_set(x, y):
    """Wooden wash stool and a small tub of water beside it on the side walkway."""
    w = fdm_pick(0.8, 1.1)
    parts = [cyl(x, y, FLOOR + 2.3, 1.4, 0.8, 24)]
    for dy in (-0.9, 0.9):
        parts.append(box(x - 1.0, x + 1.0, y + dy - 0.4, y + dy + 0.4, FLOOR - 0.2, FLOOR + 2.4))
    ty = y + 4.2
    tub = cyl(x, ty, FLOOR - 0.2, 1.4, 1.9, 24, r2=1.6) - cyl(x, ty, FLOOR + 0.6, 1.6 - w, 3, 24)
    parts += [tub, cyl(x, ty, FLOOR + 0.6, 1.6 - w + 0.05, 0.8, 24),
              cyl(x, ty, FLOOR + 1.2, 1.6, fdm_pick(0.4, 0.7), 24) - cyl(x, ty, FLOOR, 1.6 - w, 3, 24)]
    return U(parts)


def robe_pegs():
    """Peg rail on the right inner wall with two bath robes hanging from it."""
    xw = W / 2 - T
    zr = FLOOR + 21.0
    parts = [box(xw - 0.9, xw + 0.1, -11.0, -3.0, zr - 0.6, zr + 0.6)]
    for y in (-9.0, -5.0):
        parts.append(rod((xw - 0.8, y, zr), (xw - 2.0, y, zr + 0.5), config.r_haft(0.45), 10))
        robe = Manifold.sphere(1.0, 20).scale((fdm_pick(0.7, 0.8), 1.5, 4.2)).translate((xw - 0.4, y, zr - 4.0))
        neck = Manifold.sphere(1.0, 16).scale((0.8, 0.9, 0.8)).translate((xw - 1.4, y, zr + 0.1))
        parts += [robe, neck]
    return U(parts)


def roof(seed):
    r = slate_roof(DP, W, HW, seed, kind="slab", row=4.6, oe=2.4, og=2.0).rotate((0, 0, 90))
    zt = r.bounding_box()[5]
    # vent lantern on the ridge centre
    base = box(-2.5, 2.5, -2.5, 2.5, zt - 1.6, zt + 2.4)
    cap = Manifold.batch_hull([box(-2.5, 2.5, -2.5, 2.5, zt + 2.3, zt + 2.31),
                               box(-3.2, 3.2, -3.2, 3.2, zt + 3.5, zt + 4.1)])
    puff = Manifold.sphere(1.4, 24).translate((0, 0, zt + 5.0))
    return U([r, base, cap, puff])


def bathhouse(seed=184):
    rng = np.random.default_rng(seed)
    body = wall_shell(rng, seed)
    inner = pools(np.random.default_rng(seed + 3)) + interior()
    return {"walls": U([body, inner]), "roof": roof(seed)}


bathhouse.open_view = (("roof",),)

MTN_BATHHOUSE = {
    "mtn_bathhouse": ("Hot Spring Bathhouse", (2, 3), bathhouse),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_bathhouse.py",
#  "items": [
#   {"id": "village:mtn_bathhouse", "name": "Hot Spring Bathhouse", "kind": "building", "grid_w": 2, "grid_h": 3, "preview": "dnd-minis/previews/village/mtn_bathhouse.jpg", "function": "bathhouse",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
