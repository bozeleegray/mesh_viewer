"""Japan-Inspired Village (#230): Bathhouse (#240, `jp_bathhouse`, 3x2).

A timber-and-plaster bathing hall with an outdoor hot-spring pool. The hall stands on the left of a
packed-earth plate under a removable round-tile hip-and-gable roof with lifted corners (curved roof
kit, vkit_hip.hip_roof, #136). Its front entrance is hung with a two-panel split curtain
(`jp_shop._curtain`); a plank door slid open on the right face leads out over a duckboard walk to
the pool. Inside: a plank floor with a drain channel, a large hooped wooden tub of steaming water
(plank grooves, two iron hoops, a rim board and a step), low stools, buckets, a water trough with a
bamboo spout, and a changing corner with a shelf of baskets and a bench. Outside: an irregular
hot-spring pool sunk into the plate, edged with weathered rocks, a water spout of stacked stones and
ripples, enclosed by a bamboo fence (close-set canes on posts with two binding rails) on the three
outer sides, with an opening at the front.
Detail pass (#568): node rings on the canes, a roofed lintel over the yard opening and a bamboo privacy
screen inside it; varied edging rocks with a few boulders and moss patches; steam wisps and more ripple
rings on the water; a bamboo pipe on a post at the spout; a pent roof on brackets over the side
door; a stone pedestal lantern in the yard. Two pieces: walls (plate, pool, fence, hall and interior)
and roof. Original design; not a copy of a specific building."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.jp_farmhouse import _pits, _sliding_door
from village.jp_lantern_garden import _lantern_pedestal, rock
from village.jp_shop import _curtain
from village.vkit import FLOOR, T, D, U, box, cyl, cyl_x, cyl_y, floorboards, on_face, prism, rod, shell
from village.vkit_hip import gable_outline, hip_roof
from village.vkit_masonry import lattice_screen, plaster_timber_texture

HX, HY = 38.1 - 0.3, 25.4 - 0.3        # plate half sizes
PH = 3.2                               # plate top
ZW = 1.4                               # pool water surface
W_, D_, HW = 32.0, 30.0, 36.0          # hall shell
CX, CY = -18.5, 3.0                    # hall centre
OE = 3.0
PCX, PCY, PA, PB = 19.0, 1.0, 12.0, 14.5   # pool centre and half axes
FX0 = 0.5                              # fence line on the hall side (x); the fence runs round the pool yard


def _pool_pts(n=72, grow=0.0):
    pts = []
    for i in range(n):
        t = 2 * math.pi * i / n
        r = 1.0 + 0.09 * math.sin(2 * t + 0.4) + 0.07 * math.sin(3 * t + 1.9)
        pts.append((PCX + (PA * r + grow) * math.cos(t), PCY + (PB * r + grow) * math.sin(t)))
    return pts


def _pool_solid(z0, z1, grow=0.0):
    return Manifold.extrude(CrossSection([_pool_pts(grow=grow)]), z1 - z0).translate((0, 0, z0))


def _plate(rng):
    plate = box(-HX, HX, -HY, HY, 0, PH)
    plate = plate - _pool_solid(ZW, PH + 1)
    plate = plate - _pits(-HX + 0.5, HX - 0.5, -HY + 0.5, HY - 0.5, PH, rng, density=0.1)
    # ripples round the falling stream, the entry stones and the middle of the pool
    rw, rh = fdm_pick((0.75, 0.2), (1.1, 0.3))
    deco = []
    for sx, sy, nk in ((PCX + 5.5, PCY + 6.1, 3), (PCX - 5.5, PCY - 9.5, 2), (PCX - 2.0, PCY + 1.5, 2)):
        for k in range(nk):
            r = 1.8 + k * fdm_pick(1.5, 2.2)
            deco.append(cyl(sx, sy, ZW - 0.1, r + rw / 2, rh + 0.1, 48) - cyl(sx, sy, ZW - 0.2, r - rw / 2, rh + 0.4, 48))
    pool = _pool_solid(ZW - 0.2, ZW + 1.0, grow=0.01)
    return U([plate] + [d ^ pool for d in deco])


def _steam(x, y, rng):
    """Rising steam wisp over the pool: a chain of hulled spheres drifting sideways and thinning upward."""
    n = 5
    r0, r1 = fdm_pick((0.75, 0.5), (1.05, 0.85))
    ph = rng.uniform(0, 2 * math.pi)
    pts = [(x + 0.6 * math.sin(ph + 1.1 * i), y + 0.4 * math.cos(ph + 0.9 * i), ZW - 0.1 + 2.3 * i) for i in range(n + 1)]
    segs = []
    for i in range(n):
        ra = r0 + (r1 - r0) * i / n
        rb = r0 + (r1 - r0) * (i + 1) / n
        segs.append(Manifold.batch_hull([Manifold.sphere(ra, 12).translate(pts[i]), Manifold.sphere(rb, 12).translate(pts[i + 1])]))
    return U(segs)


def _moss(x, y, rng):
    """Moss patch on the plate: a low cluster of flattened domes."""
    r = fdm_pick(0.7, 0.9)
    return U([Manifold.sphere(1.0, 12).scale((r * rng.uniform(1.0, 1.6), r * rng.uniform(1.0, 1.6), r * 0.6))
              .translate((x + rng.uniform(-1.4, 1.4), y + rng.uniform(-1.4, 1.4), PH - 0.1)) for _ in range(6)])


def _edging(rng):
    out = []
    for i, (x, y) in enumerate(_pool_pts(n=30, grow=0.2)):
        if y < PCY - 10.0 and abs(x - (PCX - 6.0)) < 4.0:
            continue                                           # entry steps stay clear
        if i % 7 == 3:
            s, h = 3.6, 6.0                                    # a few large boulders
        else:
            s, h = rng.uniform(1.2, 3.0), rng.uniform(2.6, 4.8)
        out.append(rock(x, y, ZW + 0.3, s, s * rng.uniform(0.7, 1.0), h, rng, yaw=float(rng.uniform(0, 180))))
        if i % 3 == 0:
            ox, oy = x - PCX, y - PCY
            on = math.hypot(ox, oy)
            out.append(_moss(x + 2.2 * ox / on, y + 2.2 * oy / on, rng))
    # stacked-stone spout at the back; a bamboo pipe on a post runs out over the pool
    sx, sy = PCX + 5.5, PCY + 13.0
    out.append(rock(sx - 0.5, sy + 1.5, PH, 3.2, 2.6, 4.5, rng, yaw=20.0))
    out.append(rock(sx + 0.3, sy + 1.2, PH + 3.6, 2.2, 1.9, 3.2, rng, yaw=70.0))
    rp = config.r_haft(0.8)

    def z_at(yy):
        return PH + 6.4 - 0.8 * (sy + 0.4 - yy) / 6.4

    pipe = rod((sx, sy + 0.4, PH + 6.4), (sx, sy - 6.0, PH + 5.6), rp, 16)
    hw = fdm_pick(0.25, 0.5)
    nodes = [cyl_y(sx, z_at(yy), rp + fdm_pick(0.2, 0.3), yy - hw, yy + hw) for yy in (sy - 1.6, sy - 4.2)]
    legs = [cyl(sx, sy - 4.0, ZW - 0.1, fdm_pick(0.6, 0.75), z_at(sy - 4.0) - ZW, 12)]       # a single post holds the pipe
    stream = Manifold.batch_hull([cyl(sx, sy - 6.2, PH + 5.0, fdm_pick(0.5, 0.6), 0.6, 16),
                                  cyl(sx, sy - 6.9, ZW - 0.1, fdm_pick(0.8, 0.9), 0.5, 16)])
    # steam rising from the water
    steam = [_steam(PCX - 4.0, PCY - 2.0, rng), _steam(PCX + 1.0, PCY - 6.0, rng)]
    # entry steps of flat stones into the pool
    ex, ey = PCX - 6.0, PCY - PB + 1.0
    steps = [rock(ex, ey - 1.5, PH - 0.6, 3.0, 2.0, 1.2, rng, yaw=5.0), rock(ex + 0.5, ey + 1.5, ZW + 0.2, 2.6, 1.9, 1.4, rng, yaw=-10.0)]
    return U(out + [pipe, stream] + nodes + legs + steam + steps)


def _fence_run(xa, ya, xb, yb, hgt, rc, pitch):
    """One straight run of bamboo fence: close-set canes with node rings, two binding rails each side,
    posts with capped tops."""
    parts = []
    L = math.hypot(xb - xa, yb - ya)
    ux, uy = (xb - xa) / L, (yb - ya) / L
    nx, ny = -uy, ux
    n = int(L // pitch)
    for k in range(n + 1):
        x, y = xa + ux * k * pitch, ya + uy * k * pitch
        h = hgt - 0.6 * (k % 3 == 1)
        parts.append(cyl(x, y, PH - 0.2, rc, h, 12))
        for zn in (PH + 2.2, PH + 7.6, PH + 12.6):
            zn += 0.9 * (k % 2)
            if zn < PH + h - 0.8:
                parts.append(cyl(x, y, zn, rc + fdm_pick(0.2, 0.25), fdm_min(0.6, 1.0), 12))
    for s in (-1, 1):
        for z in (PH + 0.27 * hgt, PH + 0.73 * hgt):
            off = s * (rc + fdm_pick(0.45, 0.55))
            parts.append(rod((xa + nx * off, ya + ny * off, z), (xb + nx * off, yb + ny * off, z), fdm_pick(0.5, 0.6), 10))
    npst = max(1, int(round(L / 9.0)))
    for k in range(npst + 1):
        x, y = xa + ux * L * k / npst, ya + uy * L * k / npst
        parts.append(cyl(x, y, PH - 0.2, 1.1, hgt + 0.8, 16) + cyl(x, y, PH + hgt + 0.5, 1.3, 0.8, 16, r2=fdm_pick(0.6, 1.1)))
    return parts


def _fence():
    """Bamboo fence round the pool yard, a roofed lintel over the front opening and a free-standing
    bamboo screen inside it."""
    rc = fdm_pick(0.6, 0.7)
    hgt = 15.0
    pitch = 2 * rc + fdm_pick(0.25, 0.45)
    runs = [((FX0, HY - 1.5), (HX - 1.5, HY - 1.5)),            # back
            ((HX - 1.5, HY - 1.5), (HX - 1.5, -HY + 1.5)),      # right
            ((HX - 1.5, -HY + 1.5), (24.0, -HY + 1.5)),         # front right of the opening
            ((10.0, -HY + 1.5), (FX0, -HY + 1.5))]              # front left of the opening
    parts = []
    for (xa, ya), (xb, yb) in runs:
        parts += _fence_run(xa, ya, xb, yb, hgt, rc, pitch)
    # gateway: a lintel on the two end posts of the opening with a small ridged cap
    parts.append(box(9.0, 25.0, -HY + 0.6, -HY + 2.4, PH + hgt + 1.3, PH + hgt + 2.5))
    parts.append(Manifold.batch_hull([box(8.4, 25.6, -HY + 0.1, -HY + 2.9, PH + hgt + 2.5, PH + hgt + 2.5 + fdm_pick(0.4, 1.0)),
                                      box(8.8, 25.2, -HY + 1.4, -HY + 1.6, PH + hgt + 4.0, PH + hgt + 4.1)]))
    # free-standing privacy screen inside the opening
    parts += _fence_run(17.0, -19.5, 25.0, -19.5, 11.0, rc, pitch)
    return U(parts)


def _tub(x0, x1, y0, y1, z0, h):
    """Large hooped wooden tub: plank walls, rim board, two iron hoops, hot water and a step."""
    tw = fdm_min(1.2, 1.4)
    outer = box(x0, x1, y0, y1, z0 - 0.1, z0 + h)
    inner = box(x0 + tw, x1 - tw, y0 + tw, y1 - tw, z0 + 1.4, z0 + h + 1)
    tub = outer - inner
    g = fdm_pick(0.3, 0.6)
    grooves = []
    for x in np.arange(x0 + 2.2, x1 - 1.0, 2.2):
        for yy in (y0, y1):
            grooves.append(box(x - g / 2, x + g / 2, yy - 0.3, yy + 0.3, z0 + 0.3, z0 + h - 0.3))
    for y in np.arange(y0 + 2.2, y1 - 1.0, 2.2):
        for xx in (x0, x1):
            grooves.append(box(xx - 0.3, xx + 0.3, y - g / 2, y + g / 2, z0 + 0.3, z0 + h - 0.3))
    tub = D(tub, grooves)
    hp = fdm_pick(0.3, 0.4)
    hoops = [box(x0 - hp, x1 + hp, y0 - hp, y1 + hp, z, z + fdm_min(0.7, 1.0)) - box(x0 + fdm_pick(0.1, 0.7), x1 - fdm_pick(0.1, 0.7), y0 + fdm_pick(0.1, 0.7), y1 - fdm_pick(0.1, 0.7), z - 1, z + 2)
             for z in (z0 + 1.2, z0 + h - 2.0)]
    rim = box(x0 - 0.4, x1 + 0.4, y0 - 0.4, y1 + 0.4, z0 + h, z0 + h + fdm_min(0.8, 1.2)) - box(x0 + tw, x1 - tw, y0 + tw, y1 - tw, z0 + h - 1, z0 + h + 2)
    water = box(x0 + tw - 0.05, x1 - tw + 0.05, y0 + tw - 0.05, y1 - tw + 0.05, z0 + 1.3, z0 + h - 1.0)
    step = box((x0 + x1) / 2 - 3.0, (x0 + x1) / 2 + 3.0, y0 - 2.6, y0 + 0.1, z0 - 0.1, z0 + h / 2)
    return U([tub, rim, water, step] + hoops)


def _bucket(x, y, z0):
    r = fdm_pick(1.3, 1.6)                                       # FDM: 1.0 mm of wall round the hollow
    b = cyl(x, y, z0 - 0.1, r, 2.4, config.seg(32), r2=r + 0.2) - cyl(x, y, z0 + 0.8, fdm_pick(0.9, 0.6), 3, config.seg(24))
    hoop = cyl(x, y, z0 + 1.6 - fdm_pick(0, 0.3), r + 0.35, fdm_min(0.5, 1.0), config.seg(32))
    return b + hoop


def _stool(x, y, z0):
    seat = box(x - 1.8, x + 1.8, y - 1.3, y + 1.3, z0 + 2.2, z0 + 2.2 + fdm_min(0.8, 1.2))
    legs = [box(x + s * 1.4 - 0.4, x + s * 1.4 + 0.4, y - 1.3, y + 1.3, z0 - 0.1, z0 + 2.3) for s in (-1, 1)]
    return U([seat] + legs)


def _interior(rng):
    w, d = W_, D_
    ix0, ix1, iy0, iy1 = -w / 2 + T, w / 2 - T, -d / 2 + T, d / 2 - T
    zf = FLOOR
    parts = [_tub(ix0 + 9.0, ix1 - 0.01, iy1 - 12.0, iy1 - 0.01, zf, 7.0)]
    parts += [_stool(ix0 + 12.0, iy0 + 9.0, zf), _stool(ix0 + 18.0, iy0 + 9.5, zf)]
    parts += [_bucket(ix0 + 12.0, iy0 + 12.5, zf), _bucket(ix0 + 15.0, iy0 + 9.0, zf), _bucket(ix1 - 2.0, iy0 + 9.0, zf)]
    # trough along the right wall with a bamboo spout from the wall
    tx = ix1 - 2.0
    trough = box(tx - 1.8, ix1 + 0.01, iy0 + 11.0, iy0 + 15.0, zf - 0.1, zf + 3.0) - box(tx - 1.0, ix1 - fdm_min(0.6, 1.1), iy0 + 11.8, iy0 + 14.2, zf + 1.6, zf + 4)
    spout = rod((ix1 + 0.1, iy0 + 13.0, zf + 7.0), (tx - 0.2, iy0 + 13.0, zf + 5.2), config.r_haft(0.6), 12)
    parts += [trough, spout]
    # changing corner: shelf of baskets on the back-left wall and a bench
    sx0, sx1 = ix0, ix0 + 8.0
    shelf = [box(sx0 - 0.01, sx1, iy1 - 3.2, iy1 + 0.01, z, z + fdm_min(0.8, 1.2)) for z in (zf + 8.0, zf + 15.0)]
    sides = [box(x - 0.5, x + 0.5, iy1 - 3.2, iy1 + 0.01, zf - 0.1, zf + 22.0) for x in (sx0 + 0.5, sx1 - 0.5)]
    baskets = [cyl(sx0 + 2.2 + 3.4 * k, iy1 - 1.6, z + fdm_min(0.8, 1.2) - 0.05, 1.4, 2.6, config.seg(32), r2=1.6)
               - cyl(sx0 + 2.2 + 3.4 * k, iy1 - 1.6, z + 1.6, fdm_pick(1.0, 0.6), 3, config.seg(24))
               for k in range(2) for z in (zf + 8.0, zf + 15.0)]
    bench = box(ix0 - 0.01, ix0 + 3.0, iy0 + 4.0, iy1 - 5.0, zf + 3.4, zf + 4.6)
    blegs = [box(ix0 - 0.01, ix0 + 2.6, y - 0.5, y + 0.5, zf - 0.1, zf + 3.5) for y in (iy0 + 5.0, iy1 - 6.0)]
    towel = box(ix0 + 0.3, ix0 + 2.6, iy0 + 8.0, iy0 + 11.0, zf + 4.5, zf + 5.3)
    parts += shelf + sides + baskets + blegs + [bench, towel]
    return U(parts)


def _walls(rng):
    w, d = W_, D_
    body = shell(w, d, HW, floor=FLOOR)
    du, dw = -4.0, 11.0
    door = box(du - dw / 2, du + dw / 2, -0.1, T + 0.1, FLOOR, FLOOR + 30.5)
    su, sw = -5.0, 10.0                                          # side door to the pool (right face, local u)
    sdoor = box(su - sw / 2, su + sw / 2, -0.1, T + 0.1, FLOOR, FLOOR + 30.5)
    wins = {"front": [(9.0, 7.0)], "back": [(-7.0, 8.0), (7.0, 8.0)], "left": [(0.0, 9.0)], "right": [(8.0, 6.0)]}
    adds = []
    for face in ("front", "right", "back", "left"):
        L = w if face in ("front", "back") else d
        cuts = [box(u - ww / 2, u + ww / 2, -0.1, T + 0.1, 22.0, 29.0) for u, ww in wins[face]]
        if face == "front":
            cuts.append(door)
        if face == "right":
            cuts.append(sdoor)
        for c in cuts:
            body = body - on_face(c, face, w, d)
        adds.append(on_face(plaster_timber_texture(L, FLOOR, HW, cuts=cuts, post_pitch=8.0, tie=0.62), face, w, d))
        for u, ww in wins[face]:
            fr = box(u - ww / 2 - 1.0, u + ww / 2 + 1.0, -fdm_min(0.8, 1.2), 0.05, 21.0, 30.0) - box(u - ww / 2, u + ww / 2, -2, 1, 22.0, 29.0)
            adds += [on_face(lattice_screen(u, 22.0, ww, 7.0), face, w, d), on_face(fr, face, w, d)]
    bw = fdm_pick(1.6, 1.8)
    front = [box(du - dw / 2 - 1.2, du + dw / 2 + 1.2, -0.9, T, FLOOR + 30.5, FLOOR + 33.0)]
    front += [box(du + s * (dw / 2 + bw / 2) - bw / 2 - 0.2, du + s * (dw / 2 + bw / 2) + bw / 2 + 0.2, -0.9, T, FLOOR, FLOOR + 30.6) for s in (-1, 1)]
    front.append(_curtain(du - dw / 2 + 0.2, du + dw / 2 - 0.2, FLOOR + 29.0, drop=13.0, panels=2))
    adds.append(on_face(U(front), "front", w, d))
    right = [box(su - sw / 2 - 1.2, su + sw / 2 + 1.2, -0.9, T, FLOOR + 30.5, FLOOR + 32.6),
             _sliding_door(su + sw / 2 + 1.5, su + sw / 2 + 1.5 + sw, FLOOR + 0.2, FLOOR + 30.4)]
    # pent roof over the side door on two 45-degree brackets, with tile grooves down the slope
    tk = fdm_pick(1.3, 1.5)
    pu0, pu1 = su - sw / 2 - 3.0, su + sw / 2 + 3.0
    pent = prism([(0.05, 34.6), (-6.0, 32.4), (-6.0, 32.4 - tk), (0.05, 34.6 - tk)], pu0, pu1)
    g = fdm_pick(0.4, 0.7)
    pent = D(pent, [prism([(0.3, 34.99), (-6.3, 32.59), (-6.3, 31.99), (0.3, 34.39)], u - g / 2, u + g / 2)
                    for u in np.arange(pu0 + 1.0, pu1 - 0.5, 1.6)])
    right += [pent] + [rod((u, -0.2, 27.0), (u, -5.2, 32.2), fdm_pick(0.55, 0.7), 10) for u in (pu0 + 0.6, pu1 - 0.6)]
    adds.append(on_face(U(right), "right", w, d))
    body = U([body] + adds)
    body = D(body, [floorboards(w, d, FLOOR, pitch=2.4)])
    ix0, iy0 = -w / 2 + T, -d / 2 + T
    drain = box(ix0 + 8.0, w / 2 - T + 0.1, iy0 + 5.6, iy0 + 6.6, FLOOR - 0.6, FLOOR + 1)
    if not config.FDM:
        body = D(body, [drain])
    body = U([body, _interior(rng)])
    return body.translate((CX, CY, PH))


def _duckboard():
    """Slatted walk from the side door over the yard to the pool's entry steps."""
    x0, x1 = CX + W_ / 2 - 0.1, PCX - PA - 2.0
    yc = CY - 5.0
    sw = fdm_min(1.0, 1.2)
    slats = [box(x, x + sw, yc - 4.0, yc + 4.0, PH - 0.1, PH + 1.6) for x in np.arange(x0, x1 - 1.0, sw + fdm_pick(0.7, 0.8))]
    runners = [box(x0, x1 - 1.5, y - 0.6, y + 0.6, PH - 0.1, PH + 0.9) for y in (yc - 3.0, yc + 3.0)]
    return U(slats + runners)


def _roof(seed):
    rng = np.random.default_rng(seed + 1)
    roof, info = hip_roof(W_, D_, PH + HW, rng, kind="tile", gable=7.0, oe=OE, s0=0.5, s1=1.5, p=1.6,
                          lift=1.6, ridge_rise=1.8)
    Xg, B = info["gable_x"], info["B"]
    outline = gable_outline(info)
    zg = outline[0][1]
    tri = [(float(np.sign(y)) * max(0.0, abs(y) - 1.0), z - 1.0) for y, z in outline]
    gw = fdm_pick(0.34, 0.6)
    cuts = []
    for s in (-1, 1):
        xo = s * Xg
        gp = prism(tri, xo - 1.0, xo + 1.0)
        for y in np.arange(-B + 2.4, B - 1.0, 2.4):
            gx0, gx1 = sorted((xo, xo - s * 0.3))
            cuts.append(box(gx0 - 0.01, gx1 + 0.01, y - gw / 2, y + gw / 2, zg - 1, zg + 40) ^ gp)
    return D(roof, cuts).translate((CX, CY, 0))


def jp_bathhouse(seed=240):
    rng = np.random.default_rng(seed)
    walls_ = U([_plate(rng), _edging(rng), _fence(), _walls(rng), _duckboard(), _lantern_pedestal(30.5, -18.5)])
    return {"walls": walls_, "roof": _roof(seed)}


jp_bathhouse.open_view = (("roof",),)

JP_BATHHOUSE = {
    "jp_bathhouse": ("Bathhouse", (3, 2), jp_bathhouse),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jp_bathhouse.py",
#  "items": [
#   {"id": "village:jp_bathhouse", "name": "Bathhouse", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/jp_bathhouse.jpg", "function": "jp_bathhouse",
#    "tags": {
#     "environment": ["urban"],
#     "origin": ["japanese"],
#     "set": ["japanese"]}}
#  ]}
# ///
