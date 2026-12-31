"""Swamp Stilt Village set (#293). Builders return {piece_name: Manifold} in assembled position and
are registered in buildings.BUILDINGS. Shared parts: water base plate with ripples, mud bank,
reeds and lily pads; wattle (woven reed) walls in a log frame; a flat-bottomed punt.
Stilts, platforms, ladders and handrails come from the #140 kit (village/stilts.py)."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import rustmodel
from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import T, D, U, box, cyl, cyl_x, on_face, prism, rod
from village.vkit_terrain import WATER, water_plate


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


def stilt_hut():
    """Stilt Hut: a wattle-walled hut on a plank platform carried by six log piles standing in a
    water base. Piles are cross-braced and lashed; the platform (with the hut walls) is a separate
    print that seats on locating pins on the pile tops; the reed-thatch roof lifts off. A pole ladder
    climbs from the water to the porch, a punt is moored by the piles, and a mud bank with reeds,
    cattails and lily pads fills the back corner. Pieces: base, hut, roof.

    Detail pass (#2784): a goblin goes frogging disguised as a heron, on stilts and with a wooden beak tied over its nose. A
    real heron has fallen for it and brings a fish, and has already built a nest on the roof. One frog sits on the goblin's
    head, another laughs on a lily pad."""
    return rustmodel.pieces("swamp_stilt_hut")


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


def stilt_longhouse():
    """Stilt Longhouse (3x2): a large communal wattle house on twelve braced log piles. The plank
    platform (separate print) carries the house at the back and a wide open veranda at the front with
    a handrail, baskets and jars; inside, a communal fire pit (stone ring, firewood, a cooking pot
    hung from a pole tripod) with sitting mats round it and sleeping mats along the end walls. The
    long reed-thatch roof lifts off. A pole ladder climbs from the water to the veranda; a punt is
    moored at the front and a mud bank with reeds fills the back corner. Five frogs give a concert on the
    veranda, led by a toad with a baton; inside, a sleeper presses a pillow over its head.
    Pieces: base, house, roof."""
    return rustmodel.pieces("swamp_longhouse")


def stilt_storehouse():
    """Stilt Storehouse (1x1): a small wattle store raised on four tall log piles, each with an
    inverted-cone rat guard under the platform. The platform (separate print) carries the store and a
    narrow porch; a small hatch doorway gives onto stacked grain sacks and clay jars. Onions,
    a gourd and a flail hang on the left wall, a winnowing tray and a coil of rope on the back wall. The
    reed-thatch roof lifts off. A pole ladder climbs from the water to the porch, and somebody left it
    standing: one rat hangs baffled under a guard, one swims to the ladder, two climb it, one eats from a
    torn sack on the porch and one is stuck head first in a jar inside. The cat sleeps on the ridge.
    Pieces: base, store, roof."""
    return rustmodel.pieces("swamp_storehouse")


def swamp_smokehouse():
    """Swamp Smokehouse (1x1): a log-walled smoking hut on four braced log piles. The platform
    (separate print) carries the hut and a porch whose rail is hung with drying fish and eels; inside,
    a smouldering hearth under two smoking poles hung with fish and eels. The reed-thatch roof lifts
    off and carries a raised plank smoke vent on the ridge. A pole ladder climbs from the water to the
    porch. Pieces: base, hut, roof.

    Detail pass (#2806): a raccoon on the eave, its back against the warm smoke vent, has angled a smoked fish from the porch
    rail and lowers it to its kit, which waits on the porch with a pot. A live catfish waves goodbye from the water."""
    return rustmodel.pieces("swamp_smokehouse")


SWAMP = {
    "swamp_stilt_hut": ("Stilt Hut", (2, 2), stilt_hut),
    "swamp_longhouse": ("Stilt Longhouse", (3, 2), stilt_longhouse),
    "swamp_storehouse": ("Stilt Storehouse", (1, 1), stilt_storehouse),
    "swamp_smokehouse": ("Swamp Smokehouse", (1, 1), swamp_smokehouse),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/swamp.py",
#  "items": [
#   {"id": "village:swamp_longhouse", "name": "Stilt Longhouse", "kind": "building", "grid_w": 3, "grid_h": 2, "function": "stilt_longhouse",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}},
#   {"id": "village:swamp_smokehouse", "name": "Swamp Smokehouse", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "swamp_smokehouse",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}},
#   {"id": "village:swamp_stilt_hut", "name": "Stilt Hut", "kind": "building", "grid_w": 2, "grid_h": 2, "function": "stilt_hut",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}},
#   {"id": "village:swamp_storehouse", "name": "Stilt Storehouse", "kind": "building", "grid_w": 1, "grid_h": 1, "function": "stilt_storehouse",
#    "tags": {
#     "environment": ["swamp"],
#     "set": ["swamp"]}}
#  ]}
# ///
