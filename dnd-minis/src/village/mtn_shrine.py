"""Mountain Stone Town (#167): Mountain Shrine (#176), key `mtn_shrine`.

A carved stone shrine on a 2x2 footprint. The cella stands at the back of the square with its
gable to the front; a paved forecourt in front holds two braziers on carved plinths either side of
the door. Two prints: `walls` (forecourt, cella walls, interior) and `roof` (45-degree stone-slab
roof with dry-stone gables, ridge stones and a carved sun disc in the front gable).

Builders return {piece_name: Manifold} in assembled position (vkit conventions: mm, Z up, front -Y).
"""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.mountain import _stone, drystone_texture, ridge_stones, rune_band
from village.vkit import (FLOOR, G, T, D, U, box, cyl, cyl_x, cyl_y, floor_flags, gable_roof, on_face,
                          opening_cut, prism, shell)

W, DP, HW = 36.0, 30.0, 39.0       # cella outer width (X), depth (Y), wall height
YC = 6.0                           # cella centre: back of the square, forecourt in front
DOOR = {"kind": "door", "u": 0.0, "z0": FLOOR, "w": 13.0, "h": 30.5}


# ------------------------------------------------------------------ helpers
def clip_texture(tex, keepouts, min_w=1.6):
    """Cut keep-out zones from a stone texture and drop the slivers left behind: a stone survives
    only if its two larger dimensions are still at least min_w, so no thin edge is left beside an
    opening, a carved band or a roof line."""
    rest = D(tex, keepouts) if keepouts else tex
    keep = []
    for c in rest.decompose():
        b = c.bounding_box()
        dims = sorted((b[3] - b[0], b[4] - b[1], b[5] - b[2]))
        if dims[1] >= min_w and c.volume() > 0.3:
            keep.append(c)
    return U(keep)


def band_cut(x0, x1, z0, z1, y_face, pitch):
    """rune_band whose border grooves sit on the band's edges (as notched arrises) instead of
    0.5 mm inside them, which would leave a thin strip along each edge. In FDM the chevrons'
    sharp V tips would print as slivers, so the band is a row of sunk lozenges instead."""
    if not config.FDM:
        return rune_band(x0, x1, z0 - 0.5, z1 + 0.5, y_face, pitch=pitch)
    h = z1 - z0
    a = min(h * 0.62, 2.6) / math.sqrt(2)          # lozenge half-diagonal ~ a / sqrt(2) * sqrt(2)
    step = a * math.sqrt(2) + 1.4
    n = max(1, int((x1 - x0 - 1.4) // step))
    x = (x0 + x1) / 2 - (n - 1) * step / 2
    cuts = []
    for k in range(n):
        sq = box(-a / 2, a / 2, y_face - 1, y_face + 0.45, -a / 2, a / 2).rotate((0, 45, 0))
        cuts.append(sq.translate((x + k * step, 0, (z0 + z1) / 2)))
    return U(cuts)


# ------------------------------------------------------------------ carved door frame
def _post_carving(x0, x1, z0, z1, y_face):
    """Cutters for a door post: a sunk panel framing a vertical column of stacked lozenges and
    tick marks (an original rune-like pattern), cut into the post face at y_face."""
    gw = fdm_pick(0.35, 0.55)
    dep = fdm_pick(0.35, 0.45)
    xm = (x0 + x1) / 2
    cuts = []
    if config.FDM:  # FDM: a single column of drilled dots (border grooves would leave thin fields)
        z = z0 + 2.0
        while z < z1 - 1.5:
            cuts.append(cyl_y(xm, z, 0.6, y_face - 1, y_face + dep, 16))
            z += 3.4
        return cuts
    ins = 0.5
    # border grooves
    for xx in (x0 + ins, x1 - ins - gw):
        cuts.append(box(xx, xx + gw, y_face - 1, y_face + dep, z0 + ins, z1 - ins))
    for zz in (z0 + ins, z1 - ins - gw):
        cuts.append(box(x0 + ins, x1 - ins, y_face - 1, y_face + dep, zz, zz + gw))
    if config.FDM:  # FDM: a column of drilled dots inside the border instead of the lozenge chain
        z = z0 + 3.0
        while z < z1 - 2.5:
            cuts.append(cyl_y(xm, z, 0.6, y_face - 1, y_face + dep, 16))
            z += 3.4
        return cuts
    # lozenges: two crossing grooves per cell, ticks between cells
    half = (x1 - x0) / 2 - 1.3
    pitch = 5.4
    z = z0 + 1.6
    k = 0
    while z + pitch < z1 - 1.2:
        zm = z + pitch / 2
        ln = math.hypot(half, pitch / 2)
        ang = math.degrees(math.atan2(pitch / 2, half))
        for sx in (-1, 1):
            for sz in (-1, 1):
                g = box(-ln / 2, ln / 2, y_face - 1, y_face + dep, -gw / 2, gw / 2).rotate((0, sx * sz * ang, 0))
                cuts.append(g.translate((xm + sx * half / 2, 0, zm + sz * pitch / 4)))
        if k % 2 == 0:  # dot in alternate lozenges
            cuts.append(cyl_y(xm, zm, fdm_pick(0.5, 0.6), y_face - 1, y_face + dep, 16))
        z += pitch
        k += 1
    return cuts


def carved_door_frame(o, y_out=0.0):
    """Face-local door posts and lintel (proud of the face). Returns (parts, cutters_into_wall=[])."""
    u, w, z0, h = o["u"], o["w"], o["z0"], o["h"]
    pw, pp = 3.6, 1.0                                  # post width, proud
    zt = z0 + h
    parts = []
    for s in (-1, 1):
        xa, xb = sorted((u + s * w / 2, u + s * (w / 2 + pw)))
        post = box(xa, xb, y_out - pp, 0.3, 0.0, zt)
        base = box(xa - 0.5, xb + 0.5, y_out - pp - 0.5, 0.3, 0.0, FLOOR + 2.0)          # plinth block
        cap = Manifold.batch_hull([box(xa, xb, y_out - pp, 0.3, zt - 1.6, zt - 1.59),     # 45-degree capital
                                   box(xa - 0.5, xb + 0.5, y_out - pp - 0.5, 0.3, zt - 0.6, zt)])
        post = D(post, _post_carving(xa, xb, FLOOR + 2.0, zt - 1.6, y_out - pp))
        parts += [post, base, cap]
    # lintel: one big proud stone with a chevron band and a central carved roundel
    lx0, lx1 = u - w / 2 - pw - 1.6, u + w / 2 + pw + 1.6
    lp = 1.5
    lint = _stone(lx0, lx1, zt, zt + 4.0, lp, y_back=0.3)
    lint = D(lint, [band_cut(lx0 + 0.6, u - 2.8, zt + 0.4, zt + 3.6, -lp, fdm_pick(3.0, 4.0)),
                    band_cut(u + 2.8, lx1 - 0.6, zt + 0.4, zt + 3.6, -lp, fdm_pick(3.0, 4.0))])
    ring = cyl_y(u, zt + 2.0, 1.85, -lp - 0.45, -lp + 0.2, config.seg(40)) - cyl_y(u, zt + 2.0, 1.85 - fdm_min(0.6, 1.0), -lp - 1, 0, config.seg(40))
    boss = cyl_y(u, zt + 2.0, fdm_pick(0.6, 0.7), -lp - 0.45, -lp + 0.2, 20)
    # stepped threshold
    step = _stone(u - w / 2 - pw, u + w / 2 + pw, 0.0, FLOOR, 2.4, y_back=T)
    parts += [lint, ring, boss, step]
    return U(parts)


def cella_walls(rng, qseed):
    """Dry-stone cella: thick rubble walls with quoins, the carved door, two side slit windows and a
    carved chevron course across the front."""
    s = shell(W, DP, HW, T, FLOOR)
    faces = {"front": [DOOR],
             "left": [{"kind": "slit", "u": 3.0, "z0": 17.0, "w": 1.8, "h": 11.0}],
             "right": [{"kind": "slit", "u": -3.0, "z0": 17.0, "w": 1.8, "h": 11.0}]}
    cuts, adds = [], []
    for i, face in enumerate(("front", "right", "back", "left")):
        ops = faces.get(face, [])
        L = W if face in ("front", "back") else DP
        tex = drystone_texture(L, 0, HW, rng, parity=i % 2, qseed=qseed)
        grow = []
        for o in ops:
            if face == "front":
                grow.append(box(o["u"] - o["w"] / 2 - 5.4, o["u"] + o["w"] / 2 + 5.4, -3, 1, 0, o["z0"] + o["h"] + 4.6))
            else:
                grow.append(box(o["u"] - 3.4, o["u"] + 3.4, -3, 1, o["z0"] - 2.0, o["z0"] + o["h"] + 2.0))
                adds.append(on_face(_stone(o["u"] - 3.2, o["u"] + 3.2, o["z0"] - 1.9, o["z0"] - 0.1, 0.9), face, W, DP))
                adds.append(on_face(_stone(o["u"] - 3.2, o["u"] + 3.2, o["z0"] + o["h"] + 0.1, o["z0"] + o["h"] + 1.9, 0.9), face, W, DP))
                for sx in (-1, 1):
                    xa, xb = sorted((o["u"] + sx * o["w"] / 2, o["u"] + sx * 3.2))
                    adds.append(on_face(_stone(xa, xb, o["z0"], o["z0"] + o["h"], 0.7), face, W, DP))
        # keep the top course clear of the roof's eave soffit (side walls, and the quoins that wrap
        # round onto the sides at the gable-end corners), so the roof seats flat
        if face in ("left", "right"):
            grow.append(box(-L, L, -3, 1, HW - 1.6, HW + 1))
        else:
            grow += [box(sx * L / 2 - 10.5, sx * L / 2 + 10.5, -3, 1, HW - 1.6, HW + 1) for sx in (-1, 1)]
        if face == "front":
            # dressed band course near the wall head, carved with chevrons, either side of the lintel
            zb0, zb1 = HW - 5.6, HW - 1.4
            for xa, xb in ((-W / 2 + 0.2, -DOOR["w"] / 2 - 5.6), (DOOR["w"] / 2 + 5.6, W / 2 - 0.2)):
                band = box(xa, xb, -0.9, 0.3, zb0, zb1)
                band = D(band, [band_cut(xa, xb, zb0, zb1, -0.9, fdm_pick(3.2, 4.2))])
                adds.append(on_face(band, face, W, DP))
            grow.append(box(-W / 2 - 3, W / 2 + 3, -3, 1, zb0 - 0.3, zb1 + 0.3))
            adds.append(on_face(carved_door_frame(DOOR), face, W, DP))
        adds.append(on_face(clip_texture(tex, grow), face, W, DP))
        cuts += [on_face(opening_cut(o, T), face, W, DP) for o in ops]
    return D(U([s] + adds), cuts)


# ------------------------------------------------------------------ interior: niche, statue, altar
def statue(x, y_back, z0):
    """Hooded stone guardian standing in the niche, hands folded over a sword set point-down,
    its back fused to the niche wall. Faces -Y."""
    yb = y_back
    yc = yb - 2.4
    seg = config.seg(40)
    plinth = box(x - 3.2, x + 3.2, yc - 2.6, yb + 0.2, z0, z0 + 1.6)
    robe = cyl(x, yc, z0 + 1.6, 2.9, 9.4, seg, r2=2.0)
    hem = cyl(x, yc, z0 + 1.6, 3.1, 0.8, seg)
    chest = Manifold.sphere(2.2, seg).scale((1.15, 0.9, 1.0)).translate((x, yc, z0 + 10.8))
    hood = Manifold.sphere(1.75, seg).scale((1.0, 1.05, 1.15)).translate((x, yc + 0.2, z0 + 13.3))
    face = Manifold.sphere(1.25, seg).translate((x, yc - 0.55, z0 + 13.0))
    brow = Manifold.sphere(1.3, seg).scale((1.15, 0.7, 0.5)).translate((x, yc - 0.9, z0 + 14.1))  # cowl edge over the face
    head = U([hood, face, brow])
    # cowl opening rim and shoulder cape
    cape = cyl(x, yc, z0 + 9.6, 2.7, 1.6, seg, r2=2.1)
    arms = [rod((x + s * 2.0, yc - 0.2, z0 + 11.3), (x + s * 0.5, yc - 2.2, z0 + 8.4), max(0.85, config.min_feature() / 2 + 0.2))
            for s in (-1, 1)]
    hands = Manifold.sphere(1.0, seg).scale((1.3, 0.9, 0.9)).translate((x, yc - 2.4, z0 + 8.3))
    # sword: pommel over the hands, cross-guard, blade down the robe front to the plinth
    bw = fdm_min(0.9, 1.1)
    bt = fdm_min(0.8, 1.2)
    blade = Manifold.batch_hull([box(x - bw / 2 - 0.25, x + bw / 2 + 0.25, yc - 2.4 - bt, yc - 1.8, z0 + 6.6, z0 + 6.7),
                                 box(x - bw / 2, x + bw / 2, yc - 2.4 - bt, yc - 1.8, z0 + 1.6, z0 + 1.7)])
    guard = box(x - 1.8, x + 1.8, yc - 2.4 - bt - 0.3, yc - 1.8, z0 + 6.6, z0 + 6.6 + fdm_min(0.8, 1.2))
    pommel = Manifold.sphere(0.6, 20).translate((x, yc - 2.8, z0 + 9.6))
    back = box(x - 2.0, x + 2.0, yc, yb + 0.2, z0 + 1.6, z0 + 13.0)              # fuse to niche wall
    return U([plinth, robe, hem, chest, head, cape, hands, blade, guard, pommel, back] + arms)


def rod(a, b, r):
    a, b = np.asarray(a, float), np.asarray(b, float)
    return Manifold.batch_hull([Manifold.sphere(r, 20).translate(tuple(a)), Manifold.sphere(r, 20).translate(tuple(b))])


def interior(rng):
    """Niche block on the inside of the back wall with an arched statue niche, a carved altar in
    front with an offering bowl and two candles, and a stone bench along each side wall."""
    yi = YC + DP / 2 - T                       # inner face of the back wall
    nb = 5.4                                   # niche block depth
    ztop = HW - 3.6                            # clear of the roof's locating lip
    blk = box(-9.5, 9.5, yi - nb, yi + 0.1, FLOOR - 0.3, ztop)
    nw, nz0, nh = 9.4, FLOOR + 7.0, 20.0
    niche = box(-nw / 2, nw / 2, yi - nb - 1, yi - 1.6, nz0, nz0 + nh - nw / 2) + \
        cyl_y(0, nz0 + nh - nw / 2, nw / 2, yi - nb - 1, yi - 1.6, config.seg(64))
    blk = D(blk, [niche])
    # niche surround: an arch of dressed voussoirs proud of the block face
    yf = yi - nb
    zs = nz0 + nh - nw / 2
    arch = (cyl_y(0, zs, nw / 2 + 1.8, yf - 0.7, yf + 0.2) - cyl_y(0, zs, nw / 2, yf - 1, yf + 1)
            - box(-20, 20, yf - 1, yf + 1, zs - 20, zs))
    joints = [box(-0.2, 0.2, yf - 1, yf + 0.25, -nw / 2 - 2, nw / 2 + 2).rotate((0, a, 0)).translate((0, 0, zs))
              for a in (-60, -30, 0, 30, 60)]
    joints = [j - cyl_y(0, zs, nw / 2 + 0.01, yf - 2, yf + 2) for j in joints]
    arch = D(arch, joints)
    jambs = [box(min(s * nw / 2, s * (nw / 2 + 1.8)), max(s * nw / 2, s * (nw / 2 + 1.8)), yf - 0.7, yf + 0.2, nz0, zs)
             for s in (-1, 1)]
    sill = Manifold.batch_hull([box(-nw / 2 - 1.8, nw / 2 + 1.8, yf - 0.2, yf + 0.2, nz0 - 1.4, nz0 - 1.39),
                                box(-nw / 2 - 1.8, nw / 2 + 1.8, yf - 1.4, yf + 0.2, nz0 - 0.01, nz0)])
    band = D(box(-9.5, 9.5, yf - 0.8, yf + 0.2, ztop - 4.4, ztop - 0.4), [band_cut(-9.5, 9.5, ztop - 4.4, ztop - 0.4, yf - 0.8, fdm_pick(3.2, 4.2))])
    fig = statue(0.0, yi - 1.6, nz0)
    # altar: a block with a projecting top slab and a carved front
    ay0, ay1 = yf - 7.0, yf - 0.6
    altar = box(-6.0, 6.0, ay0, ay1, FLOOR - 0.3, FLOOR + 7.0)
    if config.FDM:  # sunk panel instead of the chevron band
        altar = D(altar, [box(-4.6, 4.6, ay0 - 1, ay0 + 0.5, FLOOR + 1.6, FLOOR + 5.4)])
    else:
        altar = D(altar, [band_cut(-6.0, 6.0, FLOOR + 1.6, FLOOR + 5.6, ay0, 3.0)])
    atop = Manifold.batch_hull([box(-6.0, 6.0, ay0, ay1, FLOOR + 6.2, FLOOR + 6.21),
                                box(-7.0, 7.0, ay0 - 1.0, ay1, FLOOR + 7.2, FLOOR + 8.4)])
    zt = FLOOR + 8.4
    bowl = cyl(0, (ay0 + ay1) / 2 - 0.5, zt - 0.05, 1.7, 1.8, 32, r2=2.6)
    bowl = D(bowl, [cyl(0, (ay0 + ay1) / 2 - 0.5, zt + fdm_pick(0.7, 1.1), 2.6 - fdm_min(0.8, 1.3), 2, 32)])
    rc = config.r_feature(0.65)
    candles = []
    for s in (-1, 1):
        cx, cy = s * 4.4, (ay0 + ay1) / 2
        candles += [cyl(cx, cy, zt - 0.05, 1.2, 0.6, 24), cyl(cx, cy, zt, rc + 0.2, 3.0, 24),
                    Manifold.batch_hull([Manifold.sphere(rc, 16).translate((cx, cy, zt + 3.3)),
                                         Manifold.sphere(max(0.3, config.min_feature() / 2), 12).translate((cx, cy, zt + 4.6))])]
    # benches along the side walls
    benches = []
    for s in (-1, 1):
        xw = s * (W / 2 - T)
        xa, xb = sorted((xw, xw - s * 3.6))
        bz = FLOOR + 5.0
        benches.append(box(xa, xb, YC - 8.0, YC + 6.0, bz - 1.2, bz))
        benches += [box(xa, xb, y - 0.9, y + 0.9, FLOOR - 0.3, bz - 1.1) for y in (YC - 6.5, YC + 4.5)]
    return U([blk, arch, sill, band, fig, altar, atop, bowl] + jambs + candles + benches)


# ------------------------------------------------------------------ forecourt and braziers
def brazier(x, y, rng):
    """Brazier on a carved plinth: stepped base, shaft carved with a chevron band on its front and a
    lozenge on each side, a cap on 45-degree undersides; a footed iron bowl with a rolled rim,
    heaped coals and four flame tongues."""
    seg = config.seg(48)
    pw = 6.0
    base = Manifold.batch_hull([box(x - 4.2, x + 4.2, y - 4.2, y + 4.2, FLOOR - 0.3, FLOOR + 1.0),
                                box(x - 3.6, x + 3.6, y - 3.6, y + 3.6, FLOOR + 1.6, FLOOR + 1.61)])
    shaft = box(x - pw / 2, x + pw / 2, y - pw / 2, y + pw / 2, FLOOR + 1.0, FLOOR + 10.0)
    band = band_cut(x - pw / 2 + 0.6, x + pw / 2 - 0.6, FLOOR + 3.0, FLOOR + 8.0, y - pw / 2, fdm_pick(2.6, 3.6))
    sides = []
    for s in (-1, 1):  # lozenge sunk into each side face
        xf = x + s * pw / 2
        loz = Manifold.cube((1.6, 1.6, 1.6), True).rotate((0, 45, 0)).scale((1.0, 1.0, 1.6))
        sides.append(loz.translate((xf, y, FLOOR + 5.5)))
    shaft = D(shaft, [band] + sides)
    cap = Manifold.batch_hull([box(x - pw / 2, x + pw / 2, y - pw / 2, y + pw / 2, FLOOR + 9.0, FLOOR + 9.01),
                               box(x - 4.0, x + 4.0, y - 4.0, y + 4.0, FLOOR + 10.0, FLOOR + 11.2)])
    z = FLOOR + 11.2
    foot = cyl(x, y, z - 0.05, 2.2, 0.8, seg, r2=1.4) + cyl(x, y, z + 0.7, 1.0, 1.4, seg)
    zb = z + 2.0
    rim_t = fdm_min(0.9, 1.2)
    bowl = cyl(x, y, zb, 1.4, 3.0, seg, r2=3.5)
    bowl = D(bowl, [cyl(x, y, zb + 1.0, 1.0, 3.0, seg, r2=3.5 - rim_t)])
    rh = fdm_min(0.8, 1.2)
    rim = cyl(x, y, zb + 3.4 - rh, 3.6, rh, seg) - cyl(x, y, zb + 2.0, 3.5 - rim_t, 2, seg)
    coals = [Manifold.sphere(rng.uniform(0.8, 1.1), 20).translate((x + rng.uniform(-1.4, 1.4), y + rng.uniform(-1.4, 1.4),
                                                                 zb + 2.4 + rng.uniform(0, 0.4))) for _ in range(7)]
    fill = cyl(x, y, zb + 0.9, 1.5, 1.8, seg, r2=3.5 - rim_t + 0.05)          # coal bed fills the bowl
    rt = max(0.35, config.min_feature() / 2 + 0.05)
    flames = []
    for k in range(4):
        a = k * math.pi / 2 + rng.uniform(-0.4, 0.4)
        r0 = 1.2
        bx, by = x + r0 * math.cos(a), y + r0 * math.sin(a)
        h = rng.uniform(3.2, 4.6)
        lean = rng.uniform(0.3, 0.8)
        tip = (bx + lean * math.cos(a + 1.2), by + lean * math.sin(a + 1.2), zb + 3.0 + h)
        mid = (bx + 0.4 * lean * math.cos(a - 0.6), by + 0.4 * lean * math.sin(a - 0.6), zb + 3.0 + h * 0.5)
        flames.append(Manifold.batch_hull([Manifold.sphere(1.05, 20).translate((bx, by, zb + 3.0)),
                                           Manifold.sphere(0.7, 16).translate(mid)]))
        flames.append(Manifold.batch_hull([Manifold.sphere(0.7, 16).translate(mid), Manifold.sphere(rt, 12).translate(tip)]))
    core = Manifold.batch_hull([Manifold.sphere(1.3, 24).translate((x, y, zb + 3.0)),
                                Manifold.sphere(rt + 0.1, 12).translate((x, y, zb + 9.0))])
    return U([base, shaft, cap, foot, bowl, rim, fill, core] + coals + flames)


def forecourt(rng):
    """Paved forecourt in front of the cella: a flagstone slab level with the cella floor, edged
    with kerb stones, with a worn step down at the front edge."""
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
    slab = D(slab, g)
    # front step: chamfered top edge
    step = Manifold.batch_hull([box(-10.0, 10.0, y0 - 0.0, y0 + 0.01, 0.0, FLOOR - 0.6),
                                box(-10.0, 10.0, y0 + 0.6, y0 + 0.61, 0.0, FLOOR)])
    return slab + step


# ------------------------------------------------------------------ roof
def roof(rng, seed):
    """45-degree stone-slab roof with the gable to the front. Built with the ridge along X (vkit
    convention) for a d x w shell, then turned so the ridge runs front to back."""
    wl, dl = DP, W                                       # local: length along the ridge, span
    r, info = gable_roof(wl, dl, HW, rng, pitch=45, kind="slab", gable="none", oe=2.4, og=2.2)
    r_und, r_top = info["ridge_under"], info["ridge_top"]
    tri = [(-dl / 2, HW), (dl / 2, HW), (0, r_und + 0.2)]
    zd = HW + 8.0                                        # sun disc centre on the front gable
    disc_keep = box(-wl / 2 - 3, -wl / 2 + 1, -6.2, 6.2, zd - 6.2, zd + 6.2)
    gst = []
    for s in (-1, 1):
        xo = s * wl / 2
        st = drystone_texture(dl, HW, r_und, np.random.default_rng(seed + 20 + s), quoins=False, proud=(0.3, 0.7))
        st = st.rotate((0, 0, -90 if s < 0 else 90)).translate((xo, 0, 0))
        outside = box(xo - 3, xo + 3, -dl, dl, HW - 5, r_und + 10) - prism(tri, xo - 3, xo + 3)
        gst.append(clip_texture(st, [outside] + ([disc_keep] if s < 0 else [])))
    # carved sun disc on the front (-X local) gable: raised roundel, ring groove, boss and twelve rays
    xf = -wl / 2
    seg = config.seg(64)
    rd = 5.6
    disc = cyl_x(0, zd, rd, xf - 1.2, xf + 0.3, seg)
    cut = [cyl_x(0, zd, rd - 1.2, xf - 2, xf - 0.8, seg) - cyl_x(0, zd, rd - 1.2 - fdm_pick(0.4, 0.55), xf - 3, xf, seg)]
    nr = fdm_pick(10, 8)
    for k in range(nr):
        ray = box(xf - 2, xf - 0.8, -fdm_pick(0.2, 0.28), fdm_pick(0.2, 0.28), 2.4, rd - 2.6).rotate((360 / nr * k, 0, 0))
        cut.append(ray.translate((0, 0, zd)))
    disc = D(disc, cut)
    boss = Manifold.batch_hull([cyl_x(0, zd, 1.4, xf - 1.2, xf - 1.19, 32), cyl_x(0, zd, 0.8, xf - 1.9, xf - 1.89, 32)])
    # a small finial stone over the front gable apex
    ridge = ridge_stones(-wl / 2 - 2.2, wl / 2 + 2.2, r_top + 0.6, block=5.6)
    fin_x = -wl / 2 - 0.6
    finial = Manifold.batch_hull([box(fin_x - 1.6, fin_x + 1.6, -1.6, 1.6, r_top + 2.0, r_top + 2.6),
                                  box(fin_x - 0.9, fin_x + 0.9, -0.9, 0.9, r_top + 5.2, r_top + 5.3)])
    finial = finial + Manifold.batch_hull([box(fin_x - 0.9, fin_x + 0.9, -0.9, 0.9, r_top + 5.2, r_top + 5.3),
                                           Manifold.sphere(max(0.5, config.min_feature() / 2 + 0.1), 16).translate((fin_x, 0, r_top + 7.2))])
    out = U([r, ridge, disc, boss, finial] + gst)
    return out.rotate((0, 0, 90)).translate((0, YC, 0))


# ------------------------------------------------------------------ builder
def shrine(seed=176):
    """Mountain Shrine (#176), 2x2: dry-stone cella with a carved door (rune-carved posts with
    capitals, chevron lintel with a roundel), carved band course, slit windows; inside an arched
    statue niche with a hooded guardian, an altar with an offering bowl and candles, side benches;
    a paved forecourt with two braziers on carved plinths. Removable 45-degree stone-slab roof."""
    rng = np.random.default_rng(seed)
    body = cella_walls(rng, qseed=seed + 11).translate((0, YC, 0))
    body = body - floor_flags(W, DP, FLOOR, rng, size=5.0).translate((0, YC, 0))
    inner = interior(np.random.default_rng(seed + 3))
    court = forecourt(np.random.default_rng(seed + 4))
    yb = -G + 0.4 + 7.0
    braz = [brazier(s * 16.2, yb + 1.0, np.random.default_rng(seed + 40 + s)) for s in (-1, 1)]
    walls = U([body, inner, court] + braz)
    return {"walls": walls, "roof": roof(np.random.default_rng(seed + 1), seed)}


shrine.open_view = (("roof",),)

SHRINE = {
    "mtn_shrine": ("Mountain Shrine", (2, 2), shrine),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_shrine.py",
#  "items": [
#   {"id": "village:mtn_shrine", "name": "Mountain Shrine", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/mtn_shrine.jpg", "function": "shrine",
#    "tags": {
#     "environment": ["mountain", "temple"],
#     "set": ["mountain"]}}
#  ]}
# ///
