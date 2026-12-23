"""Swamp Stilt Village set (#293). Builders return {piece_name: Manifold} in assembled position and
are registered in buildings.BUILDINGS. Shared parts: water base plate with ripples, mud bank,
reeds and lily pads; wattle (woven reed) walls in a log frame; a flat-bottomed punt.
Stilts, platforms, ladders and handrails come from the #140 kit (village/stilts.py)."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from village.vkit_masonry import log_texture as _log_wall_texture
from detailkit.config import fdm_min, fdm_pick
from village.vkit import CLEAR, G, T, D, U, bevel_plate, box, cyl, cyl_x, gable_roof, on_face, prism, rod
from village.stilts import cross_brace, footing, handrail, ladder, plank_platform, round_pile

WATER = 2.4   # water surface height of the base plate


# ------------------------------------------------------------------ base plate
def water_plate(nx, ny, rng, piles=(), bank=None):
    """Water base plate of nx x ny grid squares, surface at WATER: bevelled plate, ripple rings
    round each pile (plan points, radius r) and drifting ripple ridges. bank: (x, y, rx, ry) mud bank
    raised above the water. Returns (plate, bank_height_fn)."""
    hx, hy = nx * G / 2 - 0.2, ny * G / 2 - 0.2
    plate = bevel_plate(-hx, hx, -hy, hy, WATER)
    rh = fdm_min(0.25, 0.45)
    rw = fdm_min(0.7, 1.1)
    adds = []
    for (px, py, pr) in piles:
        for k, dr in enumerate((1.6, 3.4)):
            r0 = pr + dr + rng.uniform(-0.2, 0.2)
            adds.append(cyl(px, py, WATER - 0.1, r0 + rw / 2, rh + 0.1, config.seg(48))
                        - cyl(px, py, WATER - 1, r0 - rw / 2, 3, config.seg(48)))
    for _ in range(int(nx * ny * 3)):
        ln = rng.uniform(5, 11)
        x, y = rng.uniform(-hx + 6, hx - 6), rng.uniform(-hy + 6, hy - 6)
        adds.append(Manifold.cylinder(ln, rw / 2, rw / 2, 12).rotate((0, 90, 0)).scale((1, 1, rh / (rw / 2)))
                    .translate((-ln / 2, 0, 0)).rotate((0, 0, float(rng.uniform(-25, 25))))
                    .translate((x, y, WATER - 0.05)))
    ripples = U(adds) ^ box(-hx + 0.8, hx - 0.8, -hy + 0.8, hy - 0.8, 0, 10)
    parts = [plate, ripples]
    if bank is not None:
        bx, by, rx, ry = bank
        lumps = [Manifold.sphere(1.0, config.seg(48)).scale((rx, ry, 2.6)).translate((bx, by, WATER - 0.4))]
        for _ in range(7):
            a = rng.uniform(0, 2 * math.pi)
            lumps.append(Manifold.sphere(1.0, config.seg(32)).scale((rx * 0.45, ry * 0.45, rng.uniform(1.4, 2.2)))
                         .translate((bx + rx * 0.6 * math.cos(a), by + ry * 0.6 * math.sin(a), WATER - 0.3)))
        mud = U(lumps) ^ box(-hx, hx, -hy, hy, 0.5, 20)
        if not config.FDM:  # footprints / pocks in the mud
            pocks = [Manifold.sphere(0.6, 12).scale((1.4, 1, 0.6)).translate((bx + rng.uniform(-rx, rx) * 0.6,
                     by + rng.uniform(-ry, ry) * 0.6, WATER + 1.6)) for _ in range(8)]
            mud = D(mud, pocks)
        parts.append(mud)
    return U(parts)


def reeds(cx, cy, n, rng, z=WATER, spread=3.0, h=(7.0, 12.0)):
    """Clump of n reed stems leaning out from (cx, cy), some with cattail heads."""
    r = config.r_haft(0.45)
    out = []
    for k in range(n):
        a = rng.uniform(0, 2 * math.pi)
        d = rng.uniform(0, spread)
        x0, y0 = cx + d * math.cos(a), cy + d * math.sin(a)
        hh = rng.uniform(*h)
        lean = rng.uniform(0.05, 0.3)
        x1, y1 = x0 + hh * lean * math.cos(a), y0 + hh * lean * math.sin(a)
        out.append(rod((x0, y0, z - 0.8), (x1, y1, z + hh), r))
        if k % 3 == 0:
            f = 0.8
            out.append(rod((x0 + (x1 - x0) * f, y0 + (y1 - y0) * f, z + hh * f - 1.2),
                           (x0 + (x1 - x0) * f, y0 + (y1 - y0) * f, z + hh * f + 1.4), fdm_pick(0.9, 1.0)))
    return U(out)


def lily_pad(x, y, r, rng):
    """Lily pad on the water: a thin disc with a wedge notch."""
    pad = cyl(x, y, WATER - 0.1, r, fdm_min(0.6, 1.1) + 0.1, config.seg(32))
    a = float(rng.uniform(0, 360))
    notch = Manifold.cube((r + 1, 1.0, 3)).translate((0, -0.5, -1)).rotate((0, 0, a)).translate((x, y, WATER))
    notch = notch + Manifold.cube((r + 1, 1.0, 3)).translate((0, -0.5, -1)).rotate((0, 0, a + 18)).translate((x, y, WATER))
    return D(pad, [Manifold.batch_hull([notch])])


# ------------------------------------------------------------------ boat
def punt(x, y, z, L=18.0, W=7.0, rot=0.0):
    """Flat-bottomed punt with raked ends, one thwart and a pole lying inside, floating with its
    bottom at height z, centred on (x, y), long axis along X then rotated rot degrees about Z."""
    wt = fdm_pick(1.0, 1.2)
    h = 2.8
    lo = box(-(L / 2 - 3.0), L / 2 - 3.0, -(W / 2 - 0.8), W / 2 - 0.8, 0, 0.01)
    hi = box(-L / 2, L / 2, -W / 2, W / 2, h - 0.01, h)
    hull = Manifold.batch_hull([lo, hi])
    lo_i = box(-(L / 2 - 3.0 - wt), L / 2 - 3.0 - wt, -(W / 2 - 0.8 - wt), W / 2 - 0.8 - wt, wt, wt + 0.01)
    hi_i = box(-(L / 2 - wt * 1.4), L / 2 - wt * 1.4, -(W / 2 - wt), W / 2 - wt, h + 0.5, h + 0.51)
    inner = Manifold.batch_hull([lo_i, hi_i])
    boat = hull - inner
    thwart = box(-1.2, 1.2, -W / 2 + 0.3, W / 2 - 0.3, h - 1.0, h - 0.2)
    pole = rod((-L / 2 + 2.5, -1.2, wt + 0.5), (L / 2 - 1.5, 1.0, wt + 0.5), config.r_haft(0.55))
    ribs = [box(xx - 0.4, xx + 0.4, -W / 2 + 0.3, W / 2 - 0.3, wt - 0.1, wt + 0.4) for xx in (-4.5, 4.5)]
    return U([boat, thwart, pole] + ribs).rotate((0, 0, rot)).translate((x, y, z))


# ------------------------------------------------------------------ wattle walls
def wattle_texture(L, z0, z1, rng, stake=5.0):
    """Woven-reed (wattle) panel texture in face-local coordinates (x along the face, y < 0
    outward, z up): vertical stakes with horizontal withies passing alternately in front of and
    behind them, rows offset by one stake."""
    r = fdm_pick(0.6, 0.7)
    pitch = 2 * r - 0.08
    rs = 0.55 if not config.FDM else 0.65
    xs = np.arange(-L / 2, L / 2 + 1e-6, stake)
    xs = np.append(xs, L / 2) if xs[-1] < L / 2 - 1.0 else xs
    parts = [cyl(x, -0.2, z0, rs, z1 - z0, config.seg(12)) for x in xs[1:-1]]
    for k, zc in enumerate(np.arange(z0 + r, z1 - r + 1e-6, pitch)):
        jit = rng.uniform(-0.05, 0.05)
        for j, (xa, xb) in enumerate(zip(xs[:-1], xs[1:])):
            yc = -0.35 if (j + k) % 2 == 0 else -0.05
            parts.append(cyl_x(yc + jit, zc, r, xa - 0.3, xb + 0.3, config.seg(12)))
    return U(parts) ^ box(-L / 2, L / 2, -3, 1, z0, z1)


def _log_x(x0, x1, y, z, r):
    return cyl_x(y, z, r, x0, x1, config.seg(20))


# ------------------------------------------------------------------ Stilt Hut (#294)
def stilt_hut(seed=294):
    """Stilt Hut: a wattle-walled hut on a plank platform carried by six log piles standing in a
    water base. Piles are cross-braced and lashed; the platform (with the hut walls) is a separate
    print that seats on locating pins on the pile tops; the reed-thatch roof lifts off. A pole ladder
    climbs from the water to the porch, a punt is moored by the piles, and a mud bank with reeds,
    cattails and lily pads fills the back corner. Pieces: base, hut, roof."""
    rng = np.random.default_rng(seed)
    # ---- layout
    pw, pd, pcy = 40.0, 36.0, 2.0          # platform size and centre y
    z_p = 16.0                             # platform underside (pile tops)
    pr = 2.0                               # pile radius
    pile_xy = [(x, y) for y in (-13.0, 17.0) for x in (-16.0, 0.0, 16.0)]
    joists = (-15.0, 0.0, 15.0)            # relative to pcy: rows -13, 2, 17
    w, d, hcy = 32.0, 25.0, 6.5           # hut walls (outer) and centre y
    hw = 40.0                              # tall enough that the lintel and rolled mat clear the eaves

    # ---- base: water, bank, piles, braces, ladder, punt
    plate = water_plate(2, 2, rng, piles=[(x, y, pr) for x, y in pile_xy], bank=(17.0, 19.0, 10.0, 7.0))
    piles = [round_pile(x, y, 0.6, z_p, pr, rng) for x, y in pile_xy]
    feet = [footing(x, y, WATER, pr, rng) for x, y in pile_xy]
    braces = []
    for y in (-13.0, 17.0):
        braces.append(cross_brace((-16.0, y), (0.0, y), 5.0, 12.5, pr))
        braces.append(cross_brace((0.0, y), (16.0, y), 5.0, 12.5, pr))
    for x in (-16.0, 16.0):
        braces.append(cross_brace((x, -13.0), (x, 17.0), 5.0, 12.5, pr, lash=False))
    y_front = pcy - pd / 2                 # platform front edge
    lad_x = -6.0
    lad = ladder((lad_x, y_front - 6.5, WATER - 0.5), (lad_x, y_front - 2.0, z_p + 4.6), 7.0, rungs=6)
    boat = punt(9.5, -21.0, WATER - 0.9, rot=4.0)
    deco = [reeds(18.0, 17.0, 9, rng, z=WATER + 1.5), reeds(8.0, 20.5, 6, rng, z=WATER + 0.8),
            reeds(-19.5, -18.5, 7, rng), reeds(-20.0, 6.0, 5, rng),
            lily_pad(-12.0, -22.0, 2.4, rng), lily_pad(-17.5, -6.5, 2.0, rng), lily_pad(4.0, 8.0, 2.6, rng),
            lily_pad(-6.0, 21.5, 2.2, rng)]
    hx_, hy_ = G - 0.05, G - 0.05
    base = U([plate] + piles + feet + braces + [lad, boat] + deco) ^ box(-hx_, hx_, -hy_, hy_, -1, 100)

    # ---- hut: platform, wattle walls, porch rail, interior
    plat, z_top = plank_platform(pw, pd, z_p, rng, joist_ys=joists, sockets=pile_xy, cx=0.0, cy=pcy)
    frame = box(-w / 2, w / 2, -d / 2, d / 2, 0, hw) - box(-w / 2 + T, w / 2 - T, -d / 2 + T, d / 2 - T, -1, hw + 1)
    door_u, door_w, door_h = -6.0, 15.0, 31.0
    win = (0.0, 15.0, 8.0, 8.0)            # right face: u, z0, w, h
    tex_top = hw - 2.0                     # keep texture and posts clear of the roof eaves
    cuts, adds = [], []
    door_cut = box(door_u - door_w / 2, door_u + door_w / 2, -3, T + 3, -0.5, door_h)
    win_cut = box(win[0] - win[2] / 2, win[0] + win[2] / 2, -3, T + 3, win[1], win[1] + win[3])
    for face in ("front", "right", "back", "left"):
        L = w if face in ("front", "back") else d
        tex = wattle_texture(L - 0.2, 0.0, tex_top, rng)
        fc = []
        if face == "front":
            fc.append(door_cut)
            # door posts, lintel log and a rolled reed mat over the doorway
            for s in (-1, 1):
                adds.append(on_face(cyl(door_u + s * (door_w / 2 + 1.0), -0.5, 0, 1.1, door_h + 2.5, config.seg(20)), face, w, d))
            adds.append(on_face(_log_x(door_u - door_w / 2 - 2.5, door_u + door_w / 2 + 2.5, -0.6, door_h + 1.2, 1.2), face, w, d))
            mat = cyl_x(-1.7, door_h + 3.0, 1.4, door_u - door_w / 2 - 0.5, door_u + door_w / 2 + 0.5, config.seg(24))
            if not config.FDM:
                mat = D(mat, [cyl_x(-1.7, door_h + 3.0, 1.9, x - 0.17, x + 0.17, config.seg(24)) -
                              cyl_x(-1.7, door_h + 3.0, 1.15, x - 1, x + 1, config.seg(24))
                              for x in np.arange(door_u - door_w / 2 + 1.5, door_u + door_w / 2, 2.2)])
            ties = [box(x - 0.5, x + 0.5, -3.3, -0.1, door_h + 1.0, door_h + 5.2) for x in (door_u - 3.5, door_u + 3.5)]
            adds.append(on_face(U([mat] + ties), face, w, d))
        if face == "right":
            fc.append(win_cut)
            u, z0, ww, wh = win
            adds.append(on_face(_log_x(u - ww / 2 - 2.0, u + ww / 2 + 2.0, -0.6, z0 - 0.9, 0.9), face, w, d))
            adds.append(on_face(_log_x(u - ww / 2 - 2.0, u + ww / 2 + 2.0, -0.6, z0 + wh + 0.9, 0.9), face, w, d))
            bars = [rod((u, T / 2, z0 - 0.5), (u, T / 2, z0 + wh + 0.5), config.r_haft(0.5)),
                    rod((u - ww / 2 - 0.5, T / 2, z0 + wh / 2), (u + ww / 2 + 0.5, T / 2, z0 + wh / 2), config.r_haft(0.5))]
            adds.append(on_face(U(bars), face, w, d))
        adds.append(on_face(D(tex, fc), face, w, d))
        cuts += [on_face(c, face, w, d) for c in fc]
    for sx in (-1, 1):  # corner posts
        for sy in (-1, 1):
            adds.append(cyl(sx * (w / 2 - 0.6), sy * (d / 2 - 0.6), 0, 1.9, tex_top, config.seg(24)))
    walls = D(frame, cuts)
    # interior: clay hearth with a stone ring and a pot, sleeping mat, a fish basket
    hx, hy = -6.0, 3.0
    hearth = [cyl(hx, hy, -0.1, 4.0, 0.7, config.seg(40))]
    for k in range(8):
        a = 2 * math.pi * k / 8
        hearth.append(Manifold.sphere(1.0, config.seg(16)).scale((1.2, 0.9, 0.9)).rotate((0, 0, math.degrees(a)))
                      .translate((hx + 3.6 * math.cos(a), hy + 3.6 * math.sin(a), 0.7)))
    pot = Manifold.sphere(2.2, config.seg(32)).translate((hx, hy, 2.6)) ^ box(-50, 50, -50, 50, 0.5, 4.2)
    pot = U([pot, cyl(hx, hy, 4.0, 1.6, 0.8, config.seg(32))]) - cyl(hx, hy, 3.0, fdm_pick(1.0, 0.6), 3, config.seg(24))
    ix, iy = w / 2 - T, d / 2 - T
    mat = box(ix - 9.0, ix - 0.2, iy - 15.0, iy - 0.2, -0.1, 0.8)
    if not config.FDM:
        mat = D(mat, [box(ix - 9.1, ix - 0.1, y - 0.17, y + 0.17, 0.5, 1) for y in np.arange(iy - 14, iy - 0.5, 1.6)])
    pillow = Manifold.sphere(1.0, config.seg(24)).scale((3.4, 2.0, 1.2)).translate((ix - 4.6, iy - 2.6, 0.9))
    bt = fdm_pick(0.9, 1.3)  # basket wall
    basket = cyl(ix - 3.0, -iy + 3.2, -0.1, 2.0, 5.0, config.seg(24), r2=2.6) - \
        cyl(ix - 3.0, -iy + 3.2, 1.0, 2.0 - bt, 5, config.seg(24), r2=2.6 - bt)
    hut = U([walls] + adds + hearth + [pot, mat, pillow, basket]).translate((0, hcy, z_top))
    # porch handrail on the right side of the porch (the ladder lands on the left)
    yw = hcy - d / 2
    rail = handrail([(w / 2 - 1.0, yw + 0.5), (w / 2 - 1.0, y_front + 0.9), (2.0, y_front + 0.9)], z_top, h=8.0)
    hut = U([plat, hut, rail])

    # ---- roof: reed thatch, plank gables, steep pitch, deep eaves
    rng_r = np.random.default_rng(seed + 1)
    roof, info = gable_roof(w, d, hw, rng_r, pitch=52, kind="thatch", gable="plank", oe=3.4, og=2.4)
    roof = roof.translate((0, hcy, z_top))
    return {"base": base, "hut": hut, "roof": roof}


# ------------------------------------------------------------------ shared helpers (#295, #301, #302)
def _window(face, u, z0, ww, wh, w, d):
    """Barred window on a wall face: (cut, dressing) with log sill and lintel and a cross of bars."""
    cut = on_face(box(u - ww / 2, u + ww / 2, -3, T + 3, z0, z0 + wh), face, w, d)
    dress = [_log_x(u - ww / 2 - 2.0, u + ww / 2 + 2.0, -0.6, z0 - 0.9, 0.9),
             _log_x(u - ww / 2 - 2.0, u + ww / 2 + 2.0, -0.6, z0 + wh + 0.9, 0.9),
             rod((u, T / 2, z0 - 0.5), (u, T / 2, z0 + wh + 0.5), config.r_haft(0.5)),
             rod((u - ww / 2 - 0.5, T / 2, z0 + wh / 2), (u + ww / 2 + 0.5, T / 2, z0 + wh / 2), config.r_haft(0.5))]
    return cut, on_face(U(dress), face, w, d)


def _doorway(u, dw, dh, w, d, mat=True, post_r=1.1):
    """Front doorway: (cut, dressing) with log posts and lintel and (mat=True) a rolled reed mat."""
    cut = on_face(box(u - dw / 2, u + dw / 2, -3, T + 3, -0.5, dh), "front", w, d)
    dress = [cyl(u + s * (dw / 2 + post_r - 0.1), -0.5, 0, post_r, dh + 2.5, config.seg(20)) for s in (-1, 1)]
    dress.append(_log_x(u - dw / 2 - 2.5, u + dw / 2 + 2.5, -0.6, dh + 1.2, 1.2))
    if mat:
        m = cyl_x(-1.7, dh + 3.0, 1.4, u - dw / 2 - 0.5, u + dw / 2 + 0.5, config.seg(24))
        ties = [box(x - 0.5, x + 0.5, -3.3, -0.1, dh + 1.0, dh + 5.2) for x in (u - dw / 4, u + dw / 4)]
        dress += [m] + ties
    return cut, on_face(U(dress), "front", w, d)


def _wattle_house(w, d, hw, rng, door, windows, tex_top=None, post_r=1.9, mat=True):
    """Wattle-walled house in a log frame, floor at z = 0: wall frame of thickness T, woven-reed
    texture on all four faces, corner posts, a front doorway door = (u, width, height) and barred
    windows [(face, u, z0, width, height), ...]."""
    tex_top = hw - 2.0 if tex_top is None else tex_top
    frame = box(-w / 2, w / 2, -d / 2, d / 2, 0, hw) - box(-w / 2 + T, w / 2 - T, -d / 2 + T, d / 2 - T, -1, hw + 1)
    cuts, adds = [], []
    if door is not None:
        c, a = _doorway(*door, w, d, mat=mat)
        cuts.append(c)
        adds.append(a)
    for wnd in windows:
        c, a = _window(*wnd, w, d)
        cuts.append(c)
        adds.append(a)
    for face in ("front", "right", "back", "left"):
        L = w if face in ("front", "back") else d
        adds.append(on_face(wattle_texture(L - 0.2, 0.0, tex_top, rng), face, w, d))
    for sx in (-1, 1):
        for sy in (-1, 1):
            adds.append(cyl(sx * (w / 2 - 0.6), sy * (d / 2 - 0.6), 0, post_r, tex_top, config.seg(24)))
    return D(U([frame] + adds), cuts)


def _hearth(x, y, r, n, pot=True):
    """Clay hearth of radius r with a ring of n stones, crossed firewood and (pot=True) a clay pot."""
    parts = [cyl(x, y, -0.1, r, 0.7, config.seg(40))]
    for k in range(n):
        a = 2 * math.pi * k / n
        parts.append(Manifold.sphere(1.0, config.seg(16)).scale((1.2, 0.9, 0.9)).rotate((0, 0, math.degrees(a)))
                     .translate((x + (r - 0.4) * math.cos(a), y + (r - 0.4) * math.sin(a), 0.7)))
    lr = config.r_haft(0.55)
    for a in (20.0, 80.0, 140.0):
        c, s_ = math.cos(math.radians(a)), math.sin(math.radians(a))
        L = r * 0.55
        parts.append(rod((x - L * c, y - L * s_, 0.6 + lr), (x + L * c, y + L * s_, 0.6 + lr), lr))
    if pot:
        p = Manifold.sphere(2.2, config.seg(32)).translate((x, y, 2.6)) ^ box(-500, 500, -500, 500, 0.5, 4.2)
        p = U([p, cyl(x, y, 4.0, 1.6, 0.8, config.seg(32))]) - cyl(x, y, 3.0, fdm_pick(1.0, 0.6), 3, config.seg(24))
        parts.append(p)
    return U(parts)


def _reed_mat(x0, x1, y0, y1):
    """Woven sleeping mat on the floor, with (resin) weave grooves across it."""
    m = box(x0, x1, y0, y1, -0.1, 0.8)
    if not config.FDM:
        if x1 - x0 > y1 - y0:
            m = D(m, [box(x - 0.17, x + 0.17, y0 - 0.1, y1 + 0.1, 0.5, 1) for x in np.arange(x0 + 1.0, x1 - 0.5, 1.6)])
        else:
            m = D(m, [box(x0 - 0.1, x1 + 0.1, y - 0.17, y + 0.17, 0.5, 1) for y in np.arange(y0 + 1.0, y1 - 0.5, 1.6)])
    return m


def _sack(x, y, z, r, rng):
    """Grain sack sitting on the floor at z: a squashed ellipsoid with a tied neck."""
    body = Manifold.sphere(1.0, config.seg(24)).scale((r, r * 0.85, r * 1.15)).translate((x, y, z + r * 1.0))
    body = body ^ box(x - 5 * r, x + 5 * r, y - 5 * r, y + 5 * r, z, z + 5 * r)
    neck = cyl(x, y, z + r * 1.9, r * 0.35, r * 0.7, config.seg(16), r2=r * 0.5)
    return U([body, neck])


def _jar(x, y, z, r, h):
    """Clay storage jar: swelling body, narrow neck and rim (open)."""
    body = Manifold.sphere(1.0, config.seg(32)).scale((r, r, h * 0.55)).translate((x, y, z + h * 0.45))
    body = body ^ box(x - 2 * r, x + 2 * r, y - 2 * r, y + 2 * r, z, z + h)
    rim = cyl(x, y, z + h * 0.8, r * 0.55, h * 0.25, config.seg(24))
    rh = r * 0.55 - fdm_pick(0.6, 1.0)
    if rh < 0.35:   # too small to hollow at this wall: stoppered jar
        return U([body, rim, cyl(x, y, z + h * 1.05 - 0.1, r * 0.4, 0.6, config.seg(16))])
    return D(U([body, rim]), [cyl(x, y, z + h * 0.6, rh, h, config.seg(24))])


def _fish(x, y, z_top, L=4.2, rot=0.0):
    """Split fish hanging tail-down by a cord from z_top: a flat body of even thickness (no thin
    rim) with a spread tail."""
    th = fdm_pick(0.5, 0.6)      # half-thickness
    cord = rod((x, y, z_top), (x, y, z_top - 1.4), config.r_haft(0.35))
    zb = -1.2 - L
    nw = fdm_pick(0.35, 0.6)     # half-width at the head and the tail joint
    body = Manifold.batch_hull([box(-nw, nw, -th, th, -1.4, -1.2), box(-0.95, 0.95, -th, th, -1.2 - L * 0.45, -1.2 - L * 0.3),
                                box(-nw, nw, -th, th, zb, zb + 0.4)])
    tail = Manifold.batch_hull([box(-nw, nw, -th, th, zb + 0.1, zb + 0.5),
                                box(-1.1, 1.1, -th, th, zb - 0.9, zb - 0.5)])
    fish = U([body, tail]).rotate((0, 0, rot)).translate((x, y, z_top))
    return U([cord, fish])


def _eel(x, y, z_top, L=7.0, rot=0.0, phase=0.0):
    """Smoked eel hanging from z_top: a slim body in a gentle S-curve."""
    r = config.r_haft(0.5)
    n = 6
    pts = []
    for k in range(n + 1):
        t = k / n
        pts.append((x + 0.9 * math.sin(phase + t * 2 * math.pi) * math.cos(math.radians(rot)),
                    y + 0.9 * math.sin(phase + t * 2 * math.pi) * math.sin(math.radians(rot)), z_top - t * L))
    r_min = fdm_pick(0.45, 0.55)
    segs = [rod(a, b, max(r_min, r * (1.0 - 0.3 * k / n))) for k, (a, b) in enumerate(zip(pts[:-1], pts[1:]))]
    return U(segs + [Manifold.sphere(r * 1.1, config.seg(16)).translate(pts[0])])


def _rat_guard(x, y, z, r):
    """Inverted cone collar on a pile (rat guard) with its rim at height z; the underside slopes at
    about 50 degrees, so it prints without supports."""
    flare = 2.2
    return U([cyl(x, y, z - 1.9, r, 1.9, config.seg(32), r2=r + flare),
              cyl(x, y, z - 0.01, r + flare, fdm_min(0.8, 1.1), config.seg(32))])


def _ridge_bands(r_top, xs, r=3.4):
    """Rope bindings round a thatch ridge roll (gable_roof, kind='thatch': radius 3.4 centred
    0.2 mm below the ridge top) at the given x positions."""
    bh = fdm_min(0.9, 1.1)
    return U([cyl_x(0, r_top - 0.2, r + 0.45, x - bh / 2, x + bh / 2, config.seg(32)) for x in xs])


def _ridge_vent(L, r_top, w_cap=11.0, h=3.0, pitch=50.0):
    """Raised smoke vent on a gable ridge (ridge along X, centred, roof slopes at `pitch` degrees):
    returns (cut, add). The cut opens the whole thatch ridge roll (radius 3.4) for length L. A plank
    curb 1.4 mm thick frames the opening and covers the cut ends of the thatch rows (a bare cut leaves
    slivers of the row lips); four posts on the curb corners carry a small plank gable cap."""
    oy = 3.7                     # half-width of the opening
    cw = 1.4                     # curb wall
    cut = box(-L / 2, L / 2, -oy, oy, r_top - 7.0, r_top + 6.0)
    z_in = r_top - (oy + cw) * math.tan(math.radians(pitch)) - 0.6   # curb foot, inside the slab
    curb = box(-L / 2 - cw, L / 2 + cw, -oy - cw, oy + cw, z_in, r_top + 0.6) - \
        box(-L / 2, L / 2, -oy, oy, z_in - 1, r_top + 2)
    zc = r_top + h
    et = fdm_pick(0.9, 1.4)      # cap edge thickness
    pr = config.r_haft(0.6)
    posts = [cyl(sx * (L / 2 + cw / 2), sy * (oy + cw / 2), r_top, pr, zc - r_top + 0.5, config.seg(16))
             for sx in (-1, 1) for sy in (-1, 1)]
    cap = prism([(-w_cap / 2, zc), (w_cap / 2, zc), (w_cap / 2, zc + et), (0, zc + et + w_cap / 2 * 0.9),
                 (-w_cap / 2, zc + et)], -L / 2 - 1.8, L / 2 + 1.8)
    planks = [box(x - 0.15, x + 0.15, -w_cap, w_cap, zc + 1.0, zc + 6) for x in np.arange(-L / 2 - 1.2, L / 2 + 1.3, 2.0)]
    if not config.FDM:
        cap = D(cap, [p ^ prism([(-w_cap / 2 - 1, zc + et + 0.3 - 1.0), (w_cap / 2 + 1, zc + et + 0.3 - 1.0),
                                  (0, zc + et + w_cap / 2 * 0.9 + 1.0)], -L, L)
                      - prism([(-w_cap / 2 - 1, zc + et - 0.3), (w_cap / 2 + 1, zc + et - 0.3),
                               (0, zc + et - 0.3 + (w_cap / 2 + 1) * 0.9)], -L, L) for p in planks])
    return cut, U([curb] + posts + [cap])


# ------------------------------------------------------------------ Stilt Longhouse (#295)
def stilt_longhouse(seed=295):
    """Stilt Longhouse (3x2): a large communal wattle house on twelve braced log piles. The plank
    platform (separate print) carries the house at the back and a wide open veranda at the front with
    a handrail, baskets and jars; inside, a communal fire pit (stone ring, firewood, a cooking pot
    hung from a pole tripod) with sitting mats round it and sleeping mats along the end walls. The
    long reed-thatch roof lifts off. A pole ladder climbs from the water to the veranda; a punt is
    moored at the front and a mud bank with reeds fills the back corner. Pieces: base, house, roof."""
    rng = np.random.default_rng(seed)
    pw, pd, pcy = 66.0, 42.0, 1.0
    z_p = 13.0
    pr = 2.1
    xs_p = (-28.0, -9.3, 9.3, 28.0)
    ys_p = (-16.0, 1.0, 17.5)
    pile_xy = [(x, y) for y in ys_p for x in xs_p]
    joists = tuple(y - pcy for y in ys_p)
    w, d, hcy = 60.0, 28.0, 7.0            # house walls (outer), centre y: walls y -7 .. 21
    hw = 40.0

    # ---- base
    plate = water_plate(3, 2, rng, piles=[(x, y, pr) for x, y in pile_xy], bank=(30.0, 19.0, 9.0, 6.0))
    piles = [round_pile(x, y, 0.6, z_p, pr, rng) for x, y in pile_xy]
    feet = [footing(x, y, WATER, pr, rng) for x, y in pile_xy]
    braces = []
    for y in (ys_p[0], ys_p[-1]):
        for xa, xb in zip(xs_p[:-1], xs_p[1:]):
            braces.append(cross_brace((xa, y), (xb, y), 5.0, z_p - 3.5, pr))
    for x in (xs_p[0], xs_p[-1]):
        for ya, yb in zip(ys_p[:-1], ys_p[1:]):
            braces.append(cross_brace((x, ya), (x, yb), 5.0, z_p - 3.5, pr, lash=False))
    y_front = pcy - pd / 2
    lad_x = -20.0
    lad = ladder((lad_x, y_front - 4.0, WATER - 0.5), (lad_x, y_front - 1.5, z_p + 4.6), 7.0, rungs=5)
    boat = punt(16.0, -21.3, WATER - 0.9, L=20.0, rot=-3.0)
    # clumps and pads stay at least 1 mm inside the plate edge (the crop would leave slivers)
    deco = [reeds(30.0, 17.5, 9, rng, z=WATER + 1.5, spread=2.0), reeds(22.0, 19.5, 6, rng, z=WATER + 0.5, spread=1.5, h=(6.0, 9.0)),
            reeds(-32.0, -19.0, 7, rng, spread=1.5, h=(6.0, 9.0)), reeds(-32.0, 8.0, 6, rng, spread=1.5, h=(6.0, 9.0)),
            reeds(0.0, 20.0, 5, rng, spread=1.5, h=(6.0, 9.0)),
            lily_pad(-30.0, -21.5, 2.0, rng), lily_pad(-2.0, -21.0, 2.0, rng), lily_pad(-18.0, 9.0, 2.6, rng),
            lily_pad(19.0, 9.5, 2.0, rng), lily_pad(-14.0, 21.5, 2.0, rng)]
    hx_, hy_ = 1.5 * G - 0.05, G - 0.05
    base = U([plate] + piles + feet + braces + [lad, boat] + deco) ^ box(-hx_, hx_, -hy_, hy_, -1, 120)

    # ---- house: platform, walls, veranda, interior
    plat, z_top = plank_platform(pw, pd, z_p, rng, joist_ys=joists, sockets=pile_xy, cx=0.0, cy=pcy)
    door = (0.0, 15.0, 31.0)
    windows = [("front", -19.0, 15.0, 8.0, 8.0), ("front", 19.0, 15.0, 8.0, 8.0),
               ("back", -15.0, 15.0, 9.0, 8.0), ("back", 15.0, 15.0, 9.0, 8.0),
               ("left", 0.0, 15.0, 8.0, 8.0), ("right", 0.0, 15.0, 8.0, 8.0)]
    walls = _wattle_house(w, d, hw, rng, door, windows)
    ix, iy = w / 2 - T, d / 2 - T
    # communal fire pit with a pole tripod and hanging pot, sitting mats round it
    fx, fy = 0.0, 1.0
    inner = [_hearth(fx, fy, 5.5, 11, pot=False)]
    apex = (fx, fy, 17.0)
    tr = config.r_haft(0.6)
    for a in (90.0, 210.0, 330.0):
        foot = (fx + 7.5 * math.cos(math.radians(a)), fy + 7.0 * math.sin(math.radians(a)), 0.0)
        inner.append(rod(foot, (apex[0] + (apex[0] - foot[0]) * 0.12, apex[1] + (apex[1] - foot[1]) * 0.12, apex[2] + 1.6), tr))
    inner.append(rod((fx, fy, apex[2]), (fx, fy, 8.6), config.r_haft(0.4)))
    pot = Manifold.sphere(2.6, config.seg(32)).translate((fx, fy, 6.0)) ^ box(-500, 500, -500, 500, 3.6, 7.8)
    pot = D(U([pot, cyl(fx, fy, 7.6, 2.0, 1.0, config.seg(32)), cyl(fx, fy, 8.4, 0.9, 0.5, config.seg(16))]),
            [cyl(fx, fy, 5.6, 1.4, 2.2, config.seg(24))])
    inner.append(pot)
    for (mx, my, mw, md) in ((-12.0, 1.0, 5.0, 9.0), (12.0, 1.0, 5.0, 9.0), (0.0, -8.0, 9.0, 4.0)):
        inner.append(_reed_mat(mx - mw / 2, mx + mw / 2, my - md / 2, my + md / 2))
    # sleeping mats along both end walls, with pillows
    for s in (-1, 1):
        x_in = s * ix
        for k, y0 in enumerate((-iy + 1.0, 1.5)):
            xa, xb = sorted((x_in - s * 0.2, x_in - s * 9.0))
            inner.append(_reed_mat(xa, xb, y0, y0 + 9.0))
            inner.append(Manifold.sphere(1.0, config.seg(24)).scale((1.8, 3.0, 1.1))
                         .translate((x_in - s * 2.4, y0 + 4.5, 0.9)))
    # storage at the back wall: jars and sacks
    inner += [_jar(-5.0, iy - 2.6, -0.1, 2.0, 5.5), _jar(-1.0, iy - 2.4, -0.1, 1.7, 4.8),
              _sack(4.0, iy - 2.8, -0.1, 2.0, rng), _sack(8.0, iy - 2.6, -0.1, 1.8, rng)]
    house = U([walls] + inner).translate((0, hcy, z_top))
    # veranda: handrail on the front (open at the ladder head and the steps to the door) and the right side
    yv = y_front + 0.9
    xr = pw / 2 - 0.9
    rail = [handrail([(xr, hcy - d / 2 + 0.5), (xr, yv), (9.0, yv)], z_top, h=8.0),
            handrail([(-xr, hcy - d / 2 + 0.5), (-xr, yv), (lad_x - 5.0, yv)], z_top, h=8.0),
            handrail([(lad_x + 5.0, yv), (-9.0, yv)], z_top, h=8.0)]
    vprops = [_jar(24.0, -14.5, z_top - 0.1, 1.9, 5.0), _jar(27.5, -12.0, z_top - 0.1, 1.6, 4.4),
              _sack(-28.5, -12.0, z_top - 0.1, 1.9, rng)]
    bt = fdm_pick(0.9, 1.3)
    vprops.append(cyl(-25.0, -9.8, z_top - 0.1, 2.0, 4.0, config.seg(24), r2=2.6) -
                  cyl(-25.0, -9.8, z_top + 1.0, 2.0 - bt, 4, config.seg(24), r2=2.6 - bt))
    house = U([plat, house] + rail + vprops)

    # ---- roof
    rng_r = np.random.default_rng(seed + 1)
    roof, info = gable_roof(w, d, hw, rng_r, pitch=50, kind="thatch", gable="plank", oe=3.4, og=2.6)
    roof = roof.translate((0, hcy, z_top))
    return {"base": base, "house": house, "roof": roof}


# ------------------------------------------------------------------ Stilt Storehouse (#301)
def stilt_storehouse(seed=301):
    """Stilt Storehouse (1x1): a small wattle store raised on four tall log piles, each with an
    inverted-cone rat guard under the platform. The platform (separate print) carries the store and a
    narrow porch; a small hatch doorway gives onto stacked grain sacks and clay jars. The reed-thatch
    roof lifts off. A pole ladder climbs from the water to the porch. Pieces: base, store, roof."""
    rng = np.random.default_rng(seed)
    pw, pd, pcy = 18.0, 18.0, 0.0
    z_p = 22.0
    pr = 1.5
    pile_xy = [(x, y) for y in (-5.5, 5.5) for x in (-5.5, 5.5)]
    w, d, hcy = 14.0, 12.0, 3.0            # store walls y -3 .. 9: porch y -9 .. -3
    hw = 14.0

    plate = water_plate(1, 1, rng, piles=[(x, y, pr) for x, y in pile_xy])
    piles = [round_pile(x, y, 0.6, z_p, pr, rng) for x, y in pile_xy]
    feet = [footing(x, y, WATER, pr, rng) for x, y in pile_xy]
    guards = [_rat_guard(x, y, z_p - 3.0, pr) for x, y in pile_xy]
    braces = [cross_brace((-5.5, 5.5), (5.5, 5.5), 4.5, 14.0, pr),
              cross_brace((-5.5, -5.5), (-5.5, 5.5), 4.5, 14.0, pr, lash=False),
              cross_brace((5.5, -5.5), (5.5, 5.5), 4.5, 14.0, pr, lash=False)]
    y_front = pcy - pd / 2
    lad = ladder((0.0, y_front - 3.0, WATER - 0.5), (0.0, y_front - 1.2, z_p + 4.6), 5.5, rungs=8,
                 r_rail=0.6, r_rung=0.45)
    deco = [reeds(7.0, 8.0, 6, rng, spread=1.5, h=(6.0, 9.0)), reeds(-7.0, -1.0, 5, rng, spread=1.5, h=(6.0, 9.0)),
            lily_pad(7.5, -9.0, 1.8, rng), lily_pad(-8.5, -9.0, 1.6, rng), lily_pad(0.5, 9.0, 1.8, rng)]
    hx_ = G / 2 - 0.05
    base = U([plate] + piles + feet + guards + braces + [lad] + deco) ^ box(-hx_, hx_, -hx_, hx_, -1, 100)

    plat, z_top = plank_platform(pw, pd, z_p, rng, joist_ys=(-5.5, 5.5), sockets=pile_xy, cx=0.0, cy=pcy, plank=2.6)
    walls = _wattle_house(w, d, hw, rng, (-1.5, 6.5, 10.0), [("right", 0.0, 6.0, 4.0, 4.0)],
                          post_r=1.3, mat=False)
    ix, iy = w / 2 - T, d / 2 - T
    inner = [_sack(-ix + 2.0, iy - 2.0, -0.1, 1.8, rng), _sack(-ix + 2.2, iy - 5.6, -0.1, 1.7, rng),
             _sack(-ix + 2.0, iy - 2.2, 3.7, 1.5, rng),
             _jar(ix - 2.0, iy - 2.0, -0.1, 1.6, 4.6), _jar(ix - 2.0, -iy + 2.2, -0.1, 1.5, 4.2),
             _jar(ix - 5.2, iy - 1.9, -0.1, 1.4, 3.8)]
    store = U([walls] + inner).translate((0, hcy, z_top))
    yv = y_front + 0.8
    rail = handrail([(pw / 2 - 0.8, hcy - d / 2 + 0.5), (pw / 2 - 0.8, yv), (3.4, yv)], z_top, h=6.0, spacing=5.0)
    store = U([plat, store, rail])

    rng_r = np.random.default_rng(seed + 1)
    roof, info = gable_roof(w, d, hw, rng_r, pitch=52, kind="thatch", gable="plank", oe=2.6, og=1.8)
    roof = U([roof, _ridge_bands(info["ridge_top"], (-7.6, -3.8, 0.0, 3.8, 7.6))]).translate((0, hcy, z_top))
    return {"base": base, "store": store, "roof": roof}


# ------------------------------------------------------------------ Swamp Smokehouse (#302)
def swamp_smokehouse(seed=302):
    """Swamp Smokehouse (1x1): a log-walled smoking hut on four braced log piles. The platform
    (separate print) carries the hut and a porch whose rail is hung with drying fish and eels; inside,
    a smouldering hearth under two smoking poles hung with fish and eels. The reed-thatch roof lifts
    off and carries a raised plank smoke vent on the ridge. A pole ladder climbs from the water to the
    porch. Pieces: base, hut, roof."""
    rng = np.random.default_rng(seed)
    pw, pd, pcy = 20.0, 20.0, 0.0
    z_p = 12.0
    pr = 1.6
    pile_xy = [(x, y) for y in (-5.5, 5.5) for x in (-5.5, 5.5)]
    w, d, hcy = 14.0, 12.0, 3.5            # hut walls y -2.5 .. 9.5: porch y -10 .. -2.5
    hw = 16.0

    plate = water_plate(1, 1, rng, piles=[(x, y, pr) for x, y in pile_xy], bank=(8.5, 9.0, 5.0, 4.0))
    piles = [round_pile(x, y, 0.6, z_p, pr, rng) for x, y in pile_xy]
    feet = [footing(x, y, WATER, pr, rng) for x, y in pile_xy]
    braces = [cross_brace((-5.5, 5.5), (5.5, 5.5), 4.5, z_p - 3.0, pr),
              cross_brace((-5.5, -5.5), (-5.5, 5.5), 4.5, z_p - 3.0, pr, lash=False)]
    y_front = pcy - pd / 2
    lad = ladder((-4.0, y_front - 2.2, WATER - 0.5), (-4.0, y_front - 1.0, z_p + 4.6), 5.0, rungs=4,
                 r_rail=0.6, r_rung=0.45)
    deco = [reeds(8.0, 8.5, 6, rng, z=WATER + 1.2, spread=1.5, h=(6.0, 9.0)),
            reeds(-7.5, 1.5, 4, rng, spread=1.5, h=(5.0, 8.0)),
            lily_pad(6.0, -9.0, 1.6, rng), lily_pad(-8.5, -8.5, 1.4, rng)]
    hx_ = G / 2 - 0.05
    base = U([plate] + piles + feet + braces + [lad] + deco) ^ box(-hx_, hx_, -hx_, hx_, -1, 100)

    plat, z_top = plank_platform(pw, pd, z_p, rng, joist_ys=(-5.5, 5.5), sockets=pile_xy, cx=0.0, cy=pcy, plank=2.6)
    # log walls: frame plus horizontal log courses with interleaved corner ends
    frame = box(-w / 2, w / 2, -d / 2, d / 2, 0, hw) - box(-w / 2 + T, w / 2 - T, -d / 2 + T, d / 2 - T, -1, hw + 1)
    du, dw, dh = -2.5, 6.0, 11.0
    door_cut = on_face(box(du - dw / 2, du + dw / 2, -3, T + 3, -0.5, dh), "front", w, d)
    vent_cut = on_face(box(-2.0, 2.0, -3, T + 3, 10.0, 12.6), "back", w, d)   # one whole log course
    logs = []
    for face in ("front", "right", "back", "left"):
        L = w if face in ("front", "back") else d
        off = 0.0 if face in ("front", "back") else 1.25
        logs.append(on_face(_log_wall_texture(L, 0.0, hw - 1.0, 1.6, off), face, w, d))
    lintel = on_face(_log_x(du - dw / 2 - 1.5, du + dw / 2 + 1.5, -0.9, dh + 0.9, 1.0), "front", w, d)
    jambs = [on_face(box(du + s * (dw / 2 + 0.5) - 0.6, du + s * (dw / 2 + 0.5) + 0.6, -1.3, 0.5, 0, dh), "front", w, d)
             for s in (-1, 1)]
    walls = D(U([frame] + logs + [lintel] + jambs), [door_cut, vent_cut])
    # inside: smouldering hearth under two smoking poles hung with fish and eels
    ix = w / 2 - T
    inner = [_hearth(0.0, 0.0, 2.6, 7, pot=False)]
    zr = hw - 2.5
    for py in (-1.9, 1.9):
        inner.append(cyl_x(py, zr, config.r_haft(0.5), -w / 2 + 0.8, w / 2 - 0.8, config.seg(16)))
    for k, x in enumerate(np.arange(-ix + 1.3, ix - 0.6, 2.3)):
        for j, py in enumerate((-1.9, 1.9)):
            if (k + j) % 3 == 2:
                inner.append(_eel(x, py, zr, L=6.0, rot=90.0, phase=k))
            else:
                inner.append(_fish(x, py, zr, L=3.6, rot=0.0))
    hut = U([walls] + inner).translate((0, hcy, z_top))
    # porch rail hung with fish and eels
    yv = y_front + 0.8
    rail_h = 9.0
    rail = handrail([(pw / 2 - 0.8, hcy - d / 2 + 0.5), (pw / 2 - 0.8, yv), (2.0, yv)], z_top, h=rail_h,
                    spacing=5.5, mid=False)
    hang = []
    for k, x in enumerate((3.6, 5.8, 8.0)):
        hang.append(_eel(x, yv, z_top + rail_h, L=6.0, rot=0.0, phase=k * 1.3) if k == 1 else
                    _fish(x, yv, z_top + rail_h, L=3.8, rot=0.0))
    hut = U([plat, hut, rail] + hang)

    rng_r = np.random.default_rng(seed + 1)
    roof, info = gable_roof(w, d, hw, rng_r, pitch=50, kind="thatch", gable="plank", oe=2.6, og=1.8)
    cut, cap = _ridge_vent(5.0, info["ridge_top"], pitch=50.0)
    roof = U([D(roof, [cut]), cap, _ridge_bands(info["ridge_top"], (-7.6, -5.0, 5.0, 7.6))]).translate((0, hcy, z_top))
    return {"base": base, "hut": hut, "roof": roof}


SWAMP = {
    "swamp_stilt_hut": ("Stilt Hut", (2, 2), stilt_hut),
    "swamp_longhouse": ("Stilt Longhouse", (3, 2), stilt_longhouse),
    "swamp_storehouse": ("Stilt Storehouse", (1, 1), stilt_storehouse),
    "swamp_smokehouse": ("Swamp Smokehouse", (1, 1), swamp_smokehouse),
}
