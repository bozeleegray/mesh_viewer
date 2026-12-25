"""Rustic Town Carpenter's Workshop (#154, set #146). Open-sided workshop under a removable shingle
lean-to roof on posts: a saw pit with a log on trestles and a two-man pit saw, a workbench with tools,
and stacked planks and squared timber. Builder returns {piece_name: Manifold} in assembled position
and is registered in buildings.BUILDINGS."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import (CLEAR, G, T, D, U, _planks, _slope_xf, box, clapboard_texture, cyl_x, cyl_y, prism,
                          rod, roof_rows, stone_texture)

BASE = 5.5          # packed-earth base slab; deep enough to sink the saw pit into it


def _ell(x, y, z, rx, ry, rz, seg=24):
    return Manifold.sphere(1.0, config.seg(seg)).scale((rx, ry, rz)).translate((x, y, z))


def _earth(x0, x1, y0, y1, z, rng, holes=()):
    """Packed-earth top: shallow scuffs and a scatter of pebbles (resin only)."""
    if config.FDM:
        return [], []
    cuts, adds = [], []
    for _ in range(60):
        x, y = rng.uniform(x0 + 1, x1 - 1), rng.uniform(y0 + 1, y1 - 1)
        if any(a0 - 1 < x < a1 + 1 and b0 - 1 < y < b1 + 1 for a0, a1, b0, b1 in holes):
            continue
        if rng.uniform() < 0.6:
            cuts.append(_ell(x, y, z, rng.uniform(0.8, 1.8), rng.uniform(0.6, 1.4), 0.22, 16))
        else:
            adds.append(_ell(x, y, z - 0.1, rng.uniform(0.4, 0.75), rng.uniform(0.35, 0.6), 0.35, 12))
    return cuts, adds


def _log(x0, x1, y, zc, r, rng, kerf=None):
    """Bark-covered log along X with sawn ends (growth rings) and, if kerf = (xk, depth), a saw kerf
    cut down from the top from xk to the x1 end."""
    lg = cyl_x(y, zc, r, x0, x1, config.seg(48))
    cuts = []
    if not config.FDM:
        for a in np.linspace(0, 360, 12, endpoint=False):
            a2 = a + rng.uniform(-6, 6)
            g = box(x0 + 0.8 + rng.uniform(0, 2), x1 - 0.8 - rng.uniform(0, 2), -0.17, 0.17, r - 0.3, r + 0.5)
            cuts.append(g.rotate((a2, 0, 0)).translate((0, y, zc)))
        for xe in (x0, x1):
            for rr in (r * 0.35, r * 0.7):
                ring = cyl_x(y, zc, rr + 0.14, xe - 0.3, xe + 0.3, 40) - cyl_x(y, zc, rr - 0.14, xe - 1, xe + 1, 40)
                cuts.append(ring)
    if kerf:
        xk, dep = kerf
        kw = fdm_pick(0.6, 1.0)
        cuts.append(box(xk, x1 + 1, y - kw / 2, y + kw / 2, zc + r - dep, zc + r + 1))
    return D(lg, cuts)


def _trestle(x, yc, half, z0, ztop, rng):
    """Sawyer's trestle (cross along Y): a squared top beam with a V notch and splayed legs at each end,
    each pair joined by a stretcher."""
    tb = fdm_min(1.6, 1.8)
    beam = box(x - 1.4, x + 1.4, yc - half, yc + half, ztop - tb * 1.4, ztop)
    rl = config.r_haft(0.6)
    legs = []
    for s in (-1, 1):
        ye = yc + s * (half - 1.0)
        for dx in (-1, 1):
            legs.append(rod((x + dx * 0.6, ye, ztop - tb), (x + dx * 3.2, ye + s * 0.8, z0 - 0.2), rl))
        legs.append(box(x - 2.2, x + 2.2, ye - 0.5, ye + 0.5, z0 + 2.6, z0 + 3.6))
    # chocks nailed on top to stop the log rolling
    chocks = [prism([(yc + s * 2.7, ztop - 0.05), (yc + s * 4.5, ztop - 0.05), (yc + s * 4.5, ztop + 1.4)], x - 1.2, x + 1.2)
              for s in (-1, 1)]
    return U([beam] + legs + chocks)


def _pit_saw(x, y, z_bot, z_top):
    """Two-man pit saw standing upright in the kerf: a long tapered blade with a cross tiller handle
    for the top sawyer and a box handle (the 'box') clamped on the bottom for the pit man."""
    bt = fdm_min(0.6, 1.0)
    blade = Manifold.batch_hull([box(x - 2.0, x + 0.4, y - bt / 2, y + bt / 2, z_top - 2.0, z_top - 1.9),
                                 box(x - 0.7, x + 0.3, y - bt / 2, y + bt / 2, z_bot + 1.6, z_bot + 1.7)])
    if not config.FDM:  # notches along the leading (-x) edge, which tapers from 2.0 mm wide at the top to 0.7 at the bottom
        for z in np.arange(z_bot + 2.2, z_top - 3.0, 1.5):
            f = (z - z_bot - 1.6) / (z_top - 2.0 - z_bot - 1.6)
            xe = x - 0.7 - 1.3 * f
            blade = blade - box(xe - 0.1, xe + 0.35, y - 1, y + 1, z, z + 0.7)
    rh = config.r_haft(0.55)
    tiller = [box(x - 0.6, x + 0.6, y - 0.6, y + 0.6, z_top - 2.4, z_top + 0.4),
              rod((x - 0.1, y - 3.8, z_top + 0.1), (x - 0.1, y + 3.8, z_top + 0.1), rh)]
    box_h = [box(x - 0.8, x + 0.8, y - 0.8, y + 0.8, z_bot + 0.4, z_bot + 2.4),
             rod((x, y - 3.0, z_bot + 1.0), (x, y + 3.0, z_bot + 1.0), rh)]
    return U([blade] + tiller + box_h)


def _bench(x0, x1, y0, y1, z0, ztop, rng):
    """Joiner's workbench: thick plank top, four legs with low stretchers and a shelf, a leg vise with
    its screw and tommy bar at the left end, and a planing stop."""
    tt = fdm_min(1.8, 2.0)
    top = box(x0, x1, y0, y1, ztop - tt, ztop)
    if not config.FDM:
        top = D(top, [box(x0 - 1, x1 + 1, y, y + 0.3, ztop - 0.25, ztop + 1) for y in np.arange(y0 + 2.4, y1 - 1, 2.4)])
    lw = 1.6
    legs = [box(x - lw / 2, x + lw / 2, y - lw / 2, y + lw / 2, z0 - 0.3, ztop - tt + 0.05)
            for x in (x0 + 1.5, x1 - 1.5) for y in (y0 + 1.3, y1 - 1.3)]
    shelf = box(x0 + 0.7, x1 - 0.7, y0 + 0.7, y1 - 0.7, z0 + 2.2, z0 + 2.2 + fdm_min(1.0, 1.2))
    # leg vise: a chop board in front of the left front leg, with a screw boss and tommy bar
    vx = x0 + 1.5
    chop = box(vx - 1.2, vx + 1.2, y0 - 1.2, y0 + 0.5, z0 + 3.4, ztop + 0.3)
    screw = cyl_y(vx, ztop - 3.2, 0.8, y0 - 2.4, y0 - 1.2, 20)
    bar = rod((vx - 2.2, y0 - 2.0, ztop - 3.2), (vx + 2.2, y0 - 2.0, ztop - 3.2), config.r_haft(0.4))
    stop = box(x1 - 4.0, x1 - 2.6, (y0 + y1) / 2 - 1.5, (y0 + y1) / 2 + 1.5, ztop - 0.1, ztop + 0.8)
    return U([top, shelf, chop, screw, bar, stop] + legs)


def _bench_tools(x0, y0, y1, ztop):
    """Tools laid on the bench: a jack plane, a mallet, two chisels and a set square."""
    rh = config.r_haft(0.4)
    ym = (y0 + y1) / 2
    plane = Manifold.batch_hull([box(x0, x0 + 6.0, ym - 1.0, ym + 1.0, ztop - 0.05, ztop + 1.2),
                                 box(x0 + 0.6, x0 + 5.4, ym - 0.9, ym + 0.9, ztop - 0.05, ztop + 1.7)])
    tote = box(x0 + 3.6, x0 + 4.6, ym - 0.4, ym + 0.4, ztop + 1.6, ztop + 3.0)
    knob = _ell(x0 + 1.4, ym, ztop + 2.0, 0.6, 0.6, 0.6, 12)
    mx = x0 + 9.0
    mallet = [box(mx - 1.2, mx + 1.2, y0 + 1.0, y0 + 3.4, ztop - 0.05, ztop + 2.2),
              rod((mx, y0 + 3.4, ztop + 1.0), (mx + 1.0, y1 - 0.6, ztop + 0.6), rh)]
    chisels = []
    for k, cy in enumerate((y1 - 1.6, y1 - 3.2)):
        cx = x0 + 10.5 + k * 0.8
        chisels.append(box(cx, cx + 2.4, cy - 0.35, cy + 0.35, ztop - 0.05, ztop + fdm_min(0.5, 0.9)))
        chisels.append(rod((cx + 2.4, cy, ztop + 0.5), (cx + 5.0, cy, ztop + 0.5), rh))
    sq = box(x0 + 16.5, x0 + 20.5, y0 + 0.8, y0 + 1.6, ztop - 0.05, ztop + fdm_min(0.5, 0.9)) + \
        box(x0 + 16.5, x0 + 17.3, y0 + 0.8, y0 + 4.5, ztop - 0.05, ztop + fdm_min(0.5, 0.9))
    return U([plane, tote, knob, sq] + mallet + chisels)


def _wall_rack(x0, x1, y_wall, z):
    """Tool rail on the back wall (inside face at y_wall, room at -y) with a bow saw, an auger and an adze
    hanging from pegs."""
    rh = config.r_haft(0.45)
    rail = box(x0, x1, y_wall - 1.0, y_wall + 0.1, z - 1.0, z + 0.6)
    pegs = [rod((x, y_wall - 0.9, z - 0.2), (x, y_wall - 2.0, z + 0.3), rh) for x in (x0 + 2.5, x0 + 10.0, x1 - 3.0)]
    # bow saw: an H frame of two arms and a stretcher, the blade across the bottom, hanging on the first peg
    bx = x0 + 2.5
    yb = y_wall - 1.5
    saw = [rod((bx - 3.0, yb, z - 0.6), (bx - 3.0, yb, z - 9.0), rh), rod((bx + 3.0, yb, z - 0.6), (bx + 3.0, yb, z - 9.0), rh),
           rod((bx - 3.0, yb, z - 4.6), (bx + 3.0, yb, z - 4.6), rh),
           box(bx - 3.2, bx + 3.2, yb - fdm_min(0.3, 0.5), yb + fdm_min(0.3, 0.5), z - 9.0, z - 7.9),
           rod((bx - 3.0, yb, z - 0.6), (bx + 3.0, yb, z - 0.6), rh)]
    # auger: T handle and a long shank ending in a twisted bit
    ax = x0 + 10.0
    aug = [rod((ax - 2.4, yb, z - 0.4), (ax + 2.4, yb, z - 0.4), rh), rod((ax, yb, z - 0.4), (ax, yb, z - 10.0), rh)]
    aug += [_ell(ax, yb, z - 10.0 - 0.6 * k, 0.55, 0.55, 0.4, 12) for k in range(4)]
    # adze: haft down, head across at the bottom
    dx = x1 - 3.0
    adz = [rod((dx, yb, z - 0.2), (dx, yb, z - 9.0), rh), box(dx - 0.7, dx + 2.6, yb - 0.5, yb + 0.5, z - 10.2, z - 8.6)]
    return U([rail] + pegs + saw + aug + adz)


def _plank_stack(x0, x1, y0, y1, z0, layers, rng):
    """Stickered stack of sawn planks running along Y: each layer of boards sits on thin cross sticks so
    the air can get through."""
    parts = []
    z = z0
    th = fdm_min(1.2, 1.4)
    for k in range(layers):
        for yy in (y0 + 1.5, (y0 + y1) / 2, y1 - 1.5):  # sticks (bearers on the bottom)
            parts.append(box(x0 - 0.3, x1 + 0.3, yy - 0.6, yy + 0.6, z - 0.05, z + 1.0))
        z += 1.0
        x = x0
        while x < x1 - 1.5:
            bw = min(rng.uniform(3.0, 4.6), x1 - x)
            dy = 0.0 if config.FDM else rng.uniform(-0.8, 0.8)  # ragged ends would leave sub-1 mm steps in FDM
            parts.append(box(x + 0.15, x + bw - 0.15, y0 + dy, y1 + dy, z - 0.05, z + th))
            x += bw
        z += th
    return U(parts), z


def _beams_pile(x0, x1, y0, z0):
    """Three adze-squared beams lying along X, two below and one on top."""
    s = 2.8
    b = [box(x0, x1, y0, y0 + s, z0 - 0.05, z0 + s), box(x0 + 1.0, x1 - 0.5, y0 + s + 0.2, y0 + 2 * s + 0.2, z0 - 0.05, z0 + s),
         box(x0 + 2.0, x1 - 1.5, y0 + s / 2 + 0.1, y0 + 1.5 * s + 0.1, z0 + s - 0.05, z0 + 2 * s)]
    return U(b)


# ------------------------------------------------------------------ detail pass
def _grindstone(x, y, z0):
    """Treadle grindstone: a stone wheel on an axle (axis along X) in a two-post frame over a small water
    trough, with a crank linked down to a floor treadle."""
    R, tw = 3.0, 1.6
    zc = z0 + 5.2
    rl = config.r_haft(0.5)
    parts = [cyl_x(y, zc, R, x - tw / 2, x + tw / 2, config.seg(40))]
    if not config.FDM:                                               # worn face and side rings
        parts[0] = D(parts[0], [cyl_x(y, zc, R + 1, xs - 0.12, xs + 0.12) - cyl_x(y, zc, R - 0.25, xs - 1, xs + 1)
                                for xs in (x - 0.35, x + 0.35)])
    parts.append(cyl_x(y, zc, config.r_haft(0.55), x - 3.2, x + 3.2, 16))           # axle
    for xp in (x - 2.4, x + 2.4):
        parts.append(box(xp - 0.6, xp + 0.6, y - 0.6, y + 0.6, z0 - 0.1, zc + 0.6))
        parts.append(box(xp - 0.6, xp + 0.6, y - 2.2, y + 2.2, z0 - 0.1, z0 + 1.0))  # foot
    w = fdm_min(0.7, 1.1)
    tr = box(x - 1.6, x + 1.6, y - 1.7, y + 1.7, z0 - 0.1, z0 + 2.4) - box(x - 1.6 + w, x + 1.6 - w, y - 1.7 + w, y + 1.7 - w, z0 + 1.0, z0 + 3)
    parts += [tr, box(x - 1.6 + w - 0.05, x + 1.6 - w + 0.05, y - 1.7 + w - 0.05, y + 1.7 - w + 0.05, z0 + 0.9, z0 + 1.7)]
    cx = x + 3.2
    parts.append(rod((cx, y, zc), (cx, y + 1.4, zc - 0.8), rl))                     # crank arm
    parts.append(rod((cx, y + 1.4, zc - 0.8), (cx, y + 1.4, z0 + 0.9), rl))         # link to the treadle
    tt = fdm_min(0.8, 1.1)
    parts.append(Manifold.batch_hull([box(cx - 0.6, cx + 0.6, y - 2.0, y - 1.4, z0 - 0.1, z0 - 0.1 + tt),
                                      box(cx - 0.6, cx + 0.6, y + 1.0, y + 1.8, z0 + 0.6, z0 + 0.6 + tt)]))
    return U(parts)


def _hanging_lantern(x, y, z_beam):
    """Lantern hung from the underside of the front beam on a hook and short cord."""
    zt = z_beam - 1.4
    rr = config.r_haft(0.4)
    parts = [rod((x, y, z_beam + 0.3), (x, y, zt), rr)]
    body = box(x - 0.9, x + 0.9, y - 0.9, y + 0.9, zt - 3.2, zt - 0.6)
    if not config.FDM:
        body = D(body, [box(x - 0.4, x + 0.4, y - 1.2, y - 0.65, zt - 2.8, zt - 1.0),     # shallow pane recesses
                        box(x - 0.4, x + 0.4, y + 0.65, y + 1.2, zt - 2.8, zt - 1.0),
                        box(x - 1.2, x - 0.65, y - 0.4, y + 0.4, zt - 2.8, zt - 1.0),
                        box(x + 0.65, x + 1.2, y - 0.4, y + 0.4, zt - 2.8, zt - 1.0)])
    ct = fdm_min(0.7, 1.1)
    parts += [body, Manifold.batch_hull([box(x - 1.15, x + 1.15, y - 1.15, y + 1.15, zt - 0.65, zt - 0.65 + ct),
                                         box(x - 0.3, x + 0.3, y - 0.3, y + 0.3, zt + 0.4, zt + 0.45)]),
              Manifold.batch_hull([box(x - 1.1, x + 1.1, y - 1.1, y + 1.1, zt - 3.3, zt - 3.15),
                                   box(x - 0.5, x + 0.5, y - 0.5, y + 0.5, zt - 3.9, zt - 3.85)])]
    return U(parts)


def _cartwheel(x, y, z0, R=4.4):
    """Half-built cartwheel standing on edge (plane YZ) against a corner post: a felloe rim with six of
    its eight spokes fitted, a turned hub with an axle hole, and two loose spokes on the floor."""
    zc = z0 + R - 0.4
    tw = fdm_min(1.1, 1.3)
    rim = cyl_x(y, zc, R, x - tw / 2, x + tw / 2, config.seg(48)) - cyl_x(y, zc, R - fdm_min(0.8, 1.1), x - 2, x + 2, config.seg(48))
    hub = cyl_x(y, zc, 1.1, x - 1.0, x + 1.0, 24) - cyl_x(y, zc, 0.4, x - 2, x + 2, 12)
    sp = config.r_haft(0.45)
    parts = [rim, hub]
    for k in range(8):
        if k in (3, 4):
            continue                                                 # two spokes still to fit
        a = math.radians(22.5 + 45 * k)
        parts.append(rod((x, y + 0.9 * math.cos(a), zc + 0.9 * math.sin(a)),
                         (x, y + (R - 0.5) * math.cos(a), zc + (R - 0.5) * math.sin(a)), sp, 10))
    for k, dy in enumerate((-2.0, -3.4)):
        parts.append(rod((x + 1.6 + 0.3 * k, y + dy - 1.6, z0 + sp - 0.1), (x + 2.2 + 0.3 * k, y + dy + 1.6, z0 + sp - 0.1), sp, 10))
    return U(parts)


def carpenter(seed=154):
    """Open-sided carpenter's workshop. A board wall on a fieldstone plinth closes the back; the front
    and both ends stand open between corner posts with 45-degree knee braces, under a removable 45-degree
    shingle lean-to roof. The packed-earth floor holds a plank-lined saw pit with a ladder and a heap of
    sawdust, bridged by two trestles carrying a bark-covered log; a two-man pit saw stands upright in the
    kerf at the log's end. A joiner's bench with a leg vise and tools stands against the back wall under a
    tool rail, and a stickered stack of planks with squared beams beside it fills the east end.
    Two pieces: workshop and roof."""
    rng = np.random.default_rng(seed)
    w = d = 2 * G - 8.0                 # the set's standard 4 mm inset each side (buildings.W)
    x0, x1, y0, y1 = -w / 2, w / 2, -d / 2, d / 2
    z0 = BASE
    zf = z0 + 34.0                       # front beam top; its underside clears a Medium mini by ~31 mm
    slope = lambda y: zf + (y - y0)      # 45-degree roof underside
    big = 300

    # ---- base with the saw pit
    px0, px1, py0, py1 = -17.5, 2.0, -14.0, -5.0
    pit_floor = 1.2
    base = box(x0, x1, y0, y1, 0, z0)
    pit = box(px0, px1, py0, py1, pit_floor, z0 + 1)
    cuts, adds = _earth(x0 + T, x1 - 1, y0 + 1, y1 - T, z0, rng, holes=[(px0, px1, py0, py1)])
    base = D(base, [pit] + cuts)
    parts = [base] + adds
    # plank revetment on the pit walls (vertical boards, the outer one at each corner overlapping)
    rv = fdm_min(0.6, 1.0)
    lin = [_planks(px0, px1, pit_floor - 0.05, z0 + 0.4, py0, py0 + rv, pitch=2.4).mirror((0, 1, 0)).translate((0, 2 * py0 + rv, 0)),
           _planks(px0, px1, pit_floor - 0.05, z0 + 0.4, py1 - rv, py1, pitch=2.4)]
    lin += [box(px0, px0 + rv, py0, py1, pit_floor - 0.05, z0 + 0.4), box(px1 - rv, px1, py0, py1, pit_floor - 0.05, z0 + 0.4)]
    # sill timbers along the long edges, the trestle feet stand on them
    lin += [box(px0 - 1.0, px1 + 1.0, py0 - 2.4, py0 + rv, z0 - 0.05, z0 + 0.7),
            box(px0 - 1.0, px1 + 1.0, py1 - rv, py1 + 2.4, z0 - 0.05, z0 + 0.7)]
    # ladder into the west end of the pit
    lx = px0 + rv + 0.9
    rr = config.r_haft(0.5)
    lad = [rod((lx, ly, pit_floor), (lx + 2.0, ly, z0 + 2.4), rr) for ly in (py0 + 2.4, py0 + 6.6)]
    for f in np.linspace(0.2, 0.8, 3):
        lad.append(rod((lx + 2.0 * f, py0 + 2.4, pit_floor + f * (z0 + 2.4 - pit_floor)),
                       (lx + 2.0 * f, py0 + 6.6, pit_floor + f * (z0 + 2.4 - pit_floor)), rr))
    # sawdust heap under the cut
    dust = [Manifold.sphere(1.0, config.seg(24)).scale((4.0, 2.8, 1.0)).translate((-0.5, (py0 + py1) / 2, pit_floor)),
            Manifold.sphere(1.0, config.seg(24)).scale((2.4, 2.0, 0.8)).translate((-4.0, (py0 + py1) / 2 + 1.0, pit_floor))]
    parts += lin + lad + [U(dust) ^ box(px0, px1, py0, py1, pit_floor - 0.1, z0)]

    # ---- log on trestles over the pit, with the pit saw in its kerf
    yc = (py0 + py1) / 2
    tz = z0 + 0.7 + 8.0
    trestles = [_trestle(x, yc, 7.4, z0 + 0.7, tz, rng) for x in (-13.5, -3.5)]
    lr = 3.4
    log = _log(-18.8, 5.0, yc, tz + lr - 0.3, lr, rng, kerf=(-0.5, lr * 1.6))
    saw = _pit_saw(-0.5, yc, pit_floor + 0.2, tz + 2 * lr + 10.0)
    parts += trestles + [log, saw]

    # ---- frame: back wall (boards on a stone plinth), corner posts, front beam, side rails, knee braces
    zb = slope(y1 - T)
    plinth = z0 + 6.0
    bw = box(x0, x1, y1 - T, y1, 0, zb)
    tex = U([stone_texture(w, 0, plinth, rng, quoins=False), clapboard_texture(w, plinth, zb, rng)])
    bw = bw + (tex.rotate((0, 0, 180)).translate((0, y1, 0)) ^ box(x0, x1, y1 - T, y1 + 2, -1, zb + 1))
    p = 3.0
    posts = [box(x - p / 2, x + p / 2, y0, y0 + p, z0 - 0.1, zf) for x in (x0 + p / 2, x1 - p / 2)]
    posts += [box(x - p / 2, x + p / 2, y1 - T - p, y1 - T, z0 - 0.1, zb) for x in (x0 + p / 2, x1 - p / 2)]
    beam = box(x0, x1, y0, y0 + p, zf - 3.2, zf)
    # end tie beams from the front posts back to the wall, at the front beam's height
    ties = [box(x - p / 2, x + p / 2, y0, y1 - T, zf - 3.2, zf - 0.4) for x in (x0 + p / 2, x1 - p / 2)]
    braces = []
    bl = 7.0 * math.sqrt(2)
    for s in (-1, 1):  # front knee braces, post to beam
        br = box(0, bl, y0, y0 + p, -0.8, 0.8).rotate((0, -45, 0))
        if s > 0:
            br = br.mirror((1, 0, 0))
        braces.append(br.translate((s * (w / 2 - p), 0, zf - 10.0)))
        for ya, sy in ((y0 + p, 1), (y1 - T - p, -1)):  # end knee braces, post to tie beam
            bb = box(0, bl, -0.8, 0.8, -0.8, 0.8).rotate((0, -45, 0)).rotate((0, 0, 90 if sy > 0 else -90))
            braces.append(bb.translate((s * (w / 2 - p / 2), ya, zf - 10.0)))
    grain = [] if config.FDM else [box(x0, x1, y0 - 0.1, y0 + 0.15, z, z + 0.25) for z in (zf - 2.2, zf - 1.0)]
    frame = D(U([bw] + posts + [beam] + ties + braces), grain)
    under = prism([(y0 - 10, -10), (y1 + 10, -10), (y1 + 10, slope(y1 + 10)), (y0 - 10, slope(y0 - 10))], -big, big)
    parts.append(frame ^ under)

    # ---- workbench and tools along the back wall, tool rail above
    iy1 = y1 - T
    bz = z0 + 10.5
    bx0, bx1, by0, by1 = -17.5, 4.5, iy1 - 7.0, iy1 - 0.2
    parts += [_bench(bx0, bx1, by0, by1, z0, bz, rng), _bench_tools(bx0 + 1.5, by0, by1, bz)]
    parts.append(_wall_rack(-17.0, 2.0, iy1, z0 + 27.0))
    # shavings on the floor under the bench
    if not config.FDM:
        parts += [_ell(rng.uniform(-12, 0), rng.uniform(by0 - 3, by0 + 2), z0, 0.9, 0.6, 0.4, 12) for _ in range(8)]

    # ---- timber yard end: stickered plank stack, squared beams, boards leaning on the back wall
    stack, sz = _plank_stack(7.0, 18.0, -17.0, 2.0, z0, 3, rng)
    parts.append(stack)
    parts.append(_beams_pile(6.5, 18.5, 4.5, z0))
    for k, x in enumerate((8.5, 12.0, 15.5)):
        lean = 14.0
        ztop = z0 + 24.0 - k * 1.5
        bd = box(x - 1.6, x + 1.6, -0.8, 0.8, 0, ztop - z0).rotate((-lean, 0, 0))
        parts.append(bd.translate((0, iy1 - 0.9 - (ztop - z0) * math.sin(math.radians(lean)), z0 - 0.3)) ^
                     box(-big, big, -big, iy1, z0 - 0.3, big))
    # ---- detail pass: treadle grindstone, a lantern under the front beam, a half-built cartwheel
    parts += [_grindstone(12.0, -19.0, z0), _hanging_lantern(-8.0, y0 + p / 2, zf - 3.2),
              _cartwheel(x0 + p / 2, y1 - T - p - 4.0, z0)]
    building = U(parts)

    # ---- roof: lean-to slab on the 45-degree plane, eaves overhang, shingle rows, locating rail
    tv = T / math.cos(math.radians(45))
    ye0, ye1 = y0 - 2.6, y1 + 1.0
    xe = w / 2 + 2.0
    sf = 0.9
    k = T * math.sqrt(0.5)
    slab = prism([(ye0, slope(ye0) + sf), (ye0 + sf, slope(ye0) + sf), (ye1, slope(ye1)), (ye1 - k, slope(ye1) + k),
                  (ye0, slope(ye0) + tv)], -xe, xe)
    Dir = np.array([0, math.cos(math.radians(45)), math.sin(math.radians(45))])
    N = np.array([0, -math.sin(math.radians(45)), math.cos(math.radians(45))])
    X = np.cross(Dir, N)
    rows = roof_rows(2 * xe, (ye1 - ye0) / math.cos(math.radians(45)) - T, "shingle", np.random.default_rng(seed + 1))
    rows = _slope_xf(rows, np.array([0, ye0, slope(ye0) + tv]), X, Dir, N)
    rail = box(x0 + p + 0.5, x1 - p - 0.5, y0 + p + CLEAR, y0 + p + CLEAR + 1.6, zf - 3, slope(y0 + p + 2.5) + 1)
    rail = rail ^ prism([(y0 - 10, -10), (y1 + 10, -10), (y1 + 10, slope(y1 + 10) + tv), (y0 - 10, slope(y0 - 10) + tv)],
                        -big, big)
    # keep the rail clear of the end tie beams
    rail = rail - U([box(x - p / 2 - CLEAR, x + p / 2 + CLEAR, -big, big, -big, big) for x in (x0 + p / 2, x1 - p / 2)])
    roof = U([slab, rows, rail])
    return {"workshop": building, "roof": roof}


CARPENTER = {
    "rustic_carpenter": ("Carpenter's Workshop", (2, 2), carpenter),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/carpenter.py",
#  "items": [
#   {"id": "village:rustic_carpenter", "name": "Carpenter's Workshop", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/rustic_carpenter.jpg", "function": "carpenter",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
