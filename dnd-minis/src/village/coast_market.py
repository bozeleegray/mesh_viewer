"""Coastal Fishing Village (#251): Fish Market (#260), Salt Works (#262) and Harbor Tavern (#263).
Builders return {piece_name: Manifold} in assembled position and are registered in buildings.BUILDINGS.
Shingle plate, rubble walls, lobster pots and glass floats come from coast_kit.py; baskets, rope coil
and net from swamp_walks.py; barrel, crate and table from swamp_water.py; bar, tankard and stool
from swamp_tavern.py; the ridge louvre from coastal.py; wall shells, openings, lips and gable roofs
from vkit.py. Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.coast_kit import SH, glass_float, lobster_pot, rubble_walls, shingle_plate
from village.coastal import _ridge_louvre
from village.swamp_tavern import _bar, _mug, _stool
from village.swamp_walks import _basket, _coil
from village.swamp_water import _barrel, _table
from village.vkit import (FLOOR, G, T, D, U, box, cyl, cyl_x, cyl_y, floor_flags, floorboards, gable_roof,
                          lip_frame, on_face, prism, rod, walls)

AXZ = np.array([[1, 0, 0], [0, 0, 1], [0, 1, 0]], float)     # prism (x, z) profile extruded along Y


def _hull(*parts):
    return Manifold.batch_hull(list(parts))


def _sphere():
    return Manifold.sphere(1.0, config.seg(16))


# ------------------------------------------------------------------ shared small props
def _fish(x, y, z, a=0.0, L=5.0):
    """Whole fish lying flat on a surface at z, head toward +X before the yaw a: a rounded body
    1.2 mm deep tapering to a forked tail fin (0.7 mm resin, 1.0 mm FDM)."""
    s = _sphere()
    t = fdm_pick(0.7, 1.0)
    body = _hull(s.scale((L * 0.3, L * 0.13, 0.6)).translate((0.05 * L, 0, 0.6)),
                 s.scale((L * 0.1, L * 0.07, 0.45)).translate((-L * 0.28, 0, 0.5)))
    tail = _hull(s.scale((0.35, 0.3, t / 2)).translate((-L * 0.36, 0, t / 2)),
                 s.scale((0.35, 0.3, t / 2)).translate((-L * 0.5, L * 0.13, t / 2)),
                 s.scale((0.35, 0.3, t / 2)).translate((-L * 0.5, -L * 0.13, t / 2)))
    return U([body, tail]).rotate((0, 0, a)).translate((x, y, z - 0.1))


def _sack(x, y, z, a=0.0, L=5.2, W=3.4, H=2.6):
    """Filled sack lying on a surface at z, tied neck toward +X before the yaw a."""
    s = _sphere()
    body = _hull(s.scale((L / 2 - 0.5, W / 2, H / 2)).translate((0, 0, H / 2)),
                 box(-L / 2 + 0.9, L / 2 - 0.9, -W / 2 + 0.5, W / 2 - 0.5, 0.0, 0.6))
    neck = cyl_x(0, H / 2, fdm_pick(0.7, 0.8), L / 2 - 0.8, L / 2 + 0.5, config.seg(16))
    tuft = s.scale((0.6, 0.9, 0.9)).translate((L / 2 + 0.9, 0, H / 2))
    return U([body, neck, tuft]).rotate((0, 0, a)).translate((x, y, z - 0.1))


def _crate_open(x, y, z, sx, sy, h, rot=0.0):
    """Open plank crate standing at z: a box with its cavity from 1 mm up, board seams and corner
    battens. Returns (crate, cavity box in local coords) so the caller can fill it."""
    wt = fdm_pick(0.8, 1.2)
    c = box(-sx / 2, sx / 2, -sy / 2, sy / 2, 0, h) - box(-sx / 2 + wt, sx / 2 - wt, -sy / 2 + wt, sy / 2 - wt, 1.0, h + 1)
    if not config.FDM:
        c = D(c, [box(-sx, sx, -sy, sy, zz - 0.15, zz + 0.15) - box(-sx / 2 + 0.3, sx / 2 - 0.3, -sy / 2 + 0.3, sy / 2 - 0.3, -1, h + 1)
                  for zz in (h / 3, 2 * h / 3)])
    bat = [box(ex * sx / 2 - 0.6, ex * sx / 2 + 0.6, ey * sy / 2 - 0.6, ey * sy / 2 + 0.6, 0, h)
           for ex in (-1, 1) for ey in (-1, 1)]
    return U([c] + bat), (-sx / 2 + wt, sx / 2 - wt, -sy / 2 + wt, sy / 2 - wt)


def _ice_crate(x, y, z, rng, sx=7.0, sy=5.0, h=3.6, rot=0.0, fish=2):
    """Crate of crushed ice standing at z: the open crate filled to near its rim with tumbled ice
    lumps heaped a little above it, and `fish` fish laid on the ice."""
    crate, (x0, x1, y0, y1) = _crate_open(0, 0, 0, sx, sy, h)
    fill = [box(x0 - 0.05, x1 + 0.05, y0 - 0.05, y1 + 0.05, 0.9, h - 0.5)]
    lumps = []
    for _ in range(int((x1 - x0) * (y1 - y0) / 2.2)):
        r = rng.uniform(0.6, 0.9)
        lumps.append(box(-r, r, -r, r, -r, r).rotate(tuple(rng.uniform(0, 90, 3)))
                     .translate((rng.uniform(x0 + 0.5, x1 - 0.5), rng.uniform(y0 + 0.5, y1 - 0.5), h - 0.6 + rng.uniform(-0.2, 0.3))))
    fill.append(U(lumps) ^ box(x0 - 0.05, x1 + 0.05, y0 - 0.05, y1 + 0.05, 0.0, h + 0.8))
    parts = [crate] + fill
    for k in range(fish):
        parts.append(_fish(x0 + (k + 1) * (x1 - x0) / (fish + 1), 0.3 * (-1) ** k, h + 0.1, a=90 + rng.uniform(-20, 20),
                           L=min(5.0, (y1 - y0) + 0.6)))
    return U(parts).rotate((0, 0, rot)).translate((x, y, z - 0.05))


# ------------------------------------------------------------------ Fish Market (#260)
def _pillar(x, y, z0, z1, s=4.4):
    """Square dressed-stone pillar from z0 to z1: a base block, a jointed shaft and a capital whose
    flare is 45 degrees, so it prints without support."""
    base = box(x - s / 2 - 0.5, x + s / 2 + 0.5, y - s / 2 - 0.5, y + s / 2 + 0.5, z0 - 0.1, z0 + 1.4)
    shaft = box(x - s / 2, x + s / 2, y - s / 2, y + s / 2, z0, z1 - 1.6)
    joints = [box(x - s, x + s, y - s, y + s, zz - 0.17, zz + 0.17) - box(x - s / 2 + 0.3, x + s / 2 - 0.3, y - s / 2 + 0.3, y + s / 2 - 0.3, zz - 1, zz + 1)
              for zz in np.arange(z0 + 1.4 + 3.6, z1 - 3.0, 3.6)] if not config.FDM else []
    cap = _hull(box(x - s / 2, x + s / 2, y - s / 2, y + s / 2, z1 - 1.8, z1 - 1.79),
                box(x - s / 2 - 0.8, x + s / 2 + 0.8, y - s / 2 - 0.8, y + s / 2 + 0.8, z1 - 1.0, z1))
    return U([base, D(shaft, joints), cap])


def _slab_table(x0, x1, y0, y1, z, h, rng, fish=True):
    """Stone fish slab at z: a 1.6 mm slate top on three solid stone piers, laid with fish across it."""
    top = box(x0, x1, y0, y1, z + h - 1.6, z + h)
    piers = [box(x - 1.0, x + 1.0, y0 + 1.0, y1 - 1.0, z - 0.1, z + h - 1.55) for x in (x0 + 2.0, (x0 + x1) / 2, x1 - 2.0)]
    parts = [top] + piers
    if fish:
        yc = (y0 + y1) / 2
        L = min(5.4, y1 - y0 - 1.0)
        for k, xf in enumerate(np.arange(x0 + 2.2, x1 - 1.8, 2.9)):
            parts.append(_fish(xf, yc + 0.5 * (-1) ** k, z + h, a=90 * (-1) ** k + rng.uniform(-12, 12), L=L))
    return U(parts)


def _steelyard(x, y, z_top, z_floor):
    """Hanging steelyard scale on a post standing on z_floor: the post, an arm, a beam with a
    counterweight and a pan on three cords."""
    rr = config.r_haft(0.45)
    post = box(x - 0.9, x + 0.9, y - 0.9, y + 0.9, z_floor - 0.1, z_top)
    arm = box(x - 0.6, x + 4.6, y - 0.6, y + 0.6, z_top - 1.4, z_top)
    hang = rod((x + 4.0, y, z_top - 1.3), (x + 4.0, y, z_top - 4.0), rr, config.seg(12))
    beam = box(x + 1.0, x + 8.5, y - 0.5, y + 0.5, z_top - 4.9, z_top - 3.9)
    weight = cyl(x + 7.6, y, z_top - 7.2, 0.9, 2.4, config.seg(16))
    wcord = rod((x + 7.6, y, z_top - 4.0), (x + 7.6, y, z_top - 5.0), rr, config.seg(12))
    pan_z = z_top - 12.0
    pan = cyl(x + 1.8, y, pan_z, 2.6, 0.8, config.seg(24))
    cords = [rod((x + 1.6, y, z_top - 4.6), (x + 1.8 + 2.0 * math.cos(a), y + 2.0 * math.sin(a), pan_z + 0.6), rr, config.seg(10))
             for a in (0.0, 2.1, 4.2)]
    return U([post, arm, hang, beam, weight, wcord, pan] + cords)


def coast_fish_market(seed=260):
    """Open fish market hall, 3x2. A flagged stone platform with ten square dressed-stone pillars
    carries a timber wall plate with knee braces; all four sides are open between the pillars. In
    the hall two long slate slabs on stone piers are laid with fish, crates of crushed ice with
    fish on top stand by them, and wicker baskets of fish, a gutting barrel and a hanging steelyard
    scale stand between the stalls. Two pieces: hall and a removable 45-degree slate gable roof with
    two louvred vents on the ridge; the roof's lip drops inside the wall plate."""
    rng = np.random.default_rng(seed)
    hx, hy = 1.5 * G - 0.2, G - 0.2
    w, d, hw = 68.0, 42.0, 40.0
    P = SH + 1.4                                # platform top
    zb = hw - 5.0                               # wall-plate underside
    s = 4.4
    platform = box(-w / 2 - 0.6, w / 2 + 0.6, -d / 2 - 0.6, d / 2 + 0.6, 0.0, P)
    flags = []
    for k, y in enumerate(np.arange(-d / 2 + 4.6, d / 2 - 1.0, 4.6)):
        flags.append(box(-w / 2, w / 2, y - 0.17, y + 0.17, P - 0.3, P + 1))
    for k, y in enumerate(np.arange(-d / 2 - 0.6, d / 2, 4.6)):
        for x in np.arange(-w / 2 + 2.0 + (k % 2) * 2.8, w / 2 - 1.0, 5.6):
            flags.append(box(x - 0.17, x + 0.17, y, y + 4.6, P - 0.3, P + 1))
    if not config.FDM:                          # FDM: plain platform, the 0.34 mm joints leave knife edges
        platform = D(platform, flags)
    # pillars, wall plate and knee braces
    px, py = w / 2 - s / 2, d / 2 - s / 2
    xs = (-px, -w / 6, w / 6, px)
    pts = [(x, sy * py) for x in xs for sy in (-1, 1)] + [(sx * px, 0.0) for sx in (-1, 1)]
    pillars = [_pillar(x, y, P, zb + 0.05, s) for x, y in pts]
    plate = box(-w / 2, w / 2, -d / 2, d / 2, zb, hw) - box(-w / 2 + T, w / 2 - T, -d / 2 + T, d / 2 - T, zb - 1, hw + 1)
    plate = D(plate, [box(-w, w, -d, d, (zb + hw) / 2 - 0.17, (zb + hw) / 2 + 0.17)
                      - box(-w / 2 + 0.3, w / 2 - 0.3, -d / 2 + 0.3, d / 2 - 0.3, 0, hw + 2)])
    rb = fdm_pick(0.7, 0.8)
    braces = []
    for x, y in pts:
        if abs(y) > 0.1 and abs(abs(x) - px) > 0.1:      # mid pillars on the long sides: braces both ways
            yy = math.copysign(d / 2 - T / 2, y)
            for sx in (-1, 1):
                braces.append(rod((x + sx * (s / 2 - 0.3), yy, zb - 6.3), (x + sx * (s / 2 + 6.0), yy, zb + 0.3), rb, config.seg(12)))
        elif abs(y) < 0.1:                                  # end mid pillars: braces along Y
            xx = math.copysign(w / 2 - T / 2, x)
            for sy in (-1, 1):
                braces.append(rod((xx, sy * (s / 2 - 0.3), zb - 6.3), (xx, sy * (s / 2 + 6.0), zb + 0.3), rb, config.seg(12)))
        else:                                               # corners: one brace along each side
            sx, sy = (1 if x > 0 else -1), (1 if y > 0 else -1)
            yy = sy * (d / 2 - T / 2)
            xx = sx * (w / 2 - T / 2)
            braces.append(rod((x - sx * (s / 2 - 0.3), yy, zb - 6.3), (x - sx * (s / 2 + 6.0), yy, zb + 0.3), rb, config.seg(12)))
            braces.append(rod((xx, y - sy * (s / 2 - 0.3), zb - 6.3), (xx, y - sy * (s / 2 + 6.0), zb + 0.3), rb, config.seg(12)))
    # stalls: two slate slabs with fish
    stalls = [_slab_table(-27.0, -3.0, -11.5, -4.5, P, 9.0, rng), _slab_table(3.0, 27.0, 4.5, 11.5, P, 9.0, rng)]
    # ice crates: a pair with one on top by each slab, and singles
    stalls += [_ice_crate(6.0, -9.0, P, rng, rot=4.0), _ice_crate(13.5, -9.0, P, rng, rot=-3.0),
               _ice_crate(-7.0, 9.0, P, rng, rot=-5.0), _ice_crate(-14.5, 9.0, P, rng, rot=3.0)]
    stalls.append(_ice_crate(9.7, -9.0, P + 3.6, rng, rot=0.0, fish=3))
    # baskets of fish, a gutting barrel and the steelyard
    stalls += [_basket(22.0, -10.0, P - 0.1, 2.2, 2.8, 4.0, fish=3, rng=rng),
               _basket(27.0, -7.5, P - 0.1, 2.0, 2.6, 3.6, fish=2, rng=rng),
               _basket(-22.0, 9.5, P - 0.1, 2.2, 2.8, 4.0, fish=3, rng=rng),
               _basket(-27.0, 6.0, P - 0.1, 2.0, 2.6, 3.6, fish=2, rng=rng),
               _barrel(-26.5, -15.5, P - 0.05, 2.4, 5.0),
               _steelyard(-1.0, 0.0, P + 22.0, P)]
    keep = box(-w / 2 - 1.2, w / 2 + 1.2, -d / 2 - 1.2, d / 2 + 1.2, -1, 80)
    ground = shingle_plate(hx, hy, rng, keep, n=30)
    hall = U([ground, platform, plate] + pillars + braces + stalls)
    roof, info = gable_roof(w, d, hw, np.random.default_rng(seed + 1), pitch=45, kind="slate", gable="plank", og=1.6)
    vents = [_ridge_louvre(xv, info["ridge_top"]) for xv in (-14.0, 14.0)]
    return {"hall": hall, "roof": U([roof] + vents)}


coast_fish_market.open_view = (("roof",),)
coast_fish_market.open_el = 60.0


# ------------------------------------------------------------------ Salt Works (#262)
SW_CX, SW_CY = -9.0, 11.6       # boiling shed centre


def _salt_pan(x0, x1, y0, y1, rng, state):
    """Shallow clay-walled salt pan on the ground (top at SH): 1.4 mm walls 1.6 mm high. state is
    'brine' (a level brine surface), 'crust' (a crystal crust with crystals standing proud) or
    'heaps' (crust raked into conical salt heaps)."""
    wt, wh = 1.4, 1.6
    outer = box(x0, x1, y0, y1, SH - 0.1, SH + wh)
    inner = box(x0 + wt, x1 - wt, y0 + wt, y1 - wt, SH + 0.2, SH + wh + 1)
    parts = [outer - inner]
    if state == "brine":
        parts.append(box(x0 + wt - 0.05, x1 - wt + 0.05, y0 + wt - 0.05, y1 - wt + 0.05, SH + 0.1, SH + 0.9))
    else:
        parts.append(box(x0 + wt - 0.05, x1 - wt + 0.05, y0 + wt - 0.05, y1 - wt + 0.05, SH + 0.1, SH + 0.5))
        if not config.FDM:
            for _ in range(int((x1 - x0) * (y1 - y0) / 6.0)):
                r = rng.uniform(0.35, 0.5)
                parts.append(box(-r, r, -r, r, -r, r).rotate((0, 0, rng.uniform(0, 90)))
                             .translate((rng.uniform(x0 + wt + 0.6, x1 - wt - 0.6), rng.uniform(y0 + wt + 0.6, y1 - wt - 0.6), SH + 0.55)))
    if state == "heaps":
        for k in range(2):
            cx = x0 + (x1 - x0) * (0.3 + 0.4 * k) + rng.uniform(-0.6, 0.6)
            cy = (y0 + y1) / 2 + rng.uniform(-0.8, 0.8)
            parts.append(cyl(cx, cy, SH + 0.4, 2.3, 2.2, config.seg(24), r2=0.35))
    return U(parts)


def _rake(a, b, head=4.0):
    """Wooden salt rake: a haft from a to b ending in a flat head board across it at b."""
    rh = config.r_haft(0.5)
    ax, ay, az = a
    bx, by_, bz = b
    v = np.array([bx - ax, by_ - ay, 0.0])
    v /= max(np.linalg.norm(v), 1e-6)
    n = np.array([-v[1], v[0], 0.0])
    hb = fdm_pick(0.8, 1.0)
    c = np.array(b)
    p0, p1 = c - n * head / 2, c + n * head / 2
    board = _hull(*[box(p[0] - hb / 2, p[0] + hb / 2, p[1] - hb / 2, p[1] + hb / 2, p[2] - 0.8, p[2] + 0.8) for p in (p0, p1)])
    return U([rod(a, b, rh, config.seg(12)), board])


def coast_salt_works(seed=262):
    """Salt works, 2x2. Six shallow clay-walled salt pans on a shingle plot, two holding brine, two
    a crystal crust and two raked into conical salt heaps, with a salt rake left across one of
    them. A wooden brine cistern on a stone footing feeds a trough to the pans. Behind them stands
    the boiling shed: whitewashed rubble walls, a door to the pans and a side window; inside, a
    stone firebox with its flue up the west wall carries a wide iron boiling pan crusted with salt,
    with filled sacks and a shovel. Sacks of salt are stacked by the shed. Two pieces: works and a
    removable 45-degree slate gable roof whose stone chimney rises over the flue."""
    rng = np.random.default_rng(seed)
    hx = hy = G - 0.2
    w, d, hw = 28.0, 21.0, 36.0
    cx, cy = SW_CX, SW_CY
    faces = {"front": [{"kind": "door", "u": 5.0, "z0": FLOOR, "w": 11.0, "h": 31.0}],
             "right": [{"kind": "window", "u": 0.0, "z0": 15.0, "w": 6.0, "h": 8.0, "shutters": False}]}
    body = rubble_walls(w, d, hw, faces, rng)
    ix, iy = w / 2 - T, d / 2 - T
    F = FLOOR
    inside = []
    # firebox along the west wall with its flue up the wall, and the boiling pan on it
    fx1 = -ix + 11.0
    fire = box(-ix - 0.1, fx1, -5.5, 5.5, F - 0.1, F + 6.0)
    mouth = U([box(fx1 - 4.0, fx1 + 0.1, -2.0, 2.0, F - 0.2, F + 2.6), cyl_x(0.0, F + 2.6, 2.0, fx1 - 4.0, fx1 + 0.1, config.seg(24))])
    joints = [box(-ix - 1, fx1 + 1, -6, 6, z - 0.17, z + 0.17) - box(-ix + 0.3, fx1 - 0.3, -5.2, 5.2, z - 1, z + 1) for z in (F + 2.0, F + 4.0)]
    inside.append(D(fire, [mouth] + joints))
    inside.append(box(-ix - 0.1, -ix + 4.6, -2.8, 2.8, F + 5.9, hw - 4.0))                         # flue stack
    if not config.FDM:
        inside += [Manifold.sphere(1.0, config.seg(12)).scale((0.8, 0.6, 0.5)).translate((fx1 - 1.8 + rng.uniform(-1, 1), rng.uniform(-1.2, 1.2), F + 0.2))
                   for _ in range(4)]
    pan = box(-ix + 4.6, fx1 + 0.4, -5.8, 5.8, F + 6.0, F + 7.6) - box(-ix + 5.4, fx1 - 0.4, -5.0, 5.0, F + 6.6, F + 9)
    crust = [box(-ix + 5.35, fx1 - 0.35, -5.05, 5.05, F + 6.5, F + 7.0)]
    for _ in range(7 if not config.FDM else 3):
        crust.append(cyl(rng.uniform(-ix + 7, fx1 - 2), rng.uniform(-3.5, 3.5), F + 6.9, rng.uniform(0.9, 1.4), 0.8, config.seg(16), r2=0.3))
    inside += [pan] + crust
    # filled sacks and a shovel in the east half
    inside += [_sack(ix - 3.5, -iy + 3.0, F, a=90), _sack(ix - 7.2, -iy + 3.0, F, a=95),
               _sack(ix - 5.3, -iy + 3.1, F + 2.4, a=88), _sack(ix - 3.6, iy - 3.0, F, a=-80)]
    rh = config.r_haft(0.5)
    inside.append(rod((ix - 0.3 - rh, iy - 8.5, F + 20.0), (ix - 2.5, iy - 7.0, F + 3.0), rh, config.seg(12)))
    inside.append(_hull(box(ix - 4.3, ix - 1.5, iy - 8.0, iy - 6.0, F - 0.05, F + 0.75),
                        box(ix - 3.0, ix - 2.2, iy - 7.3, iy - 6.7, F + 3.0, F + 3.4)))
    shed = U([body] + inside).translate((cx, cy, 0))
    # salt pans in front of the shed: 3 x 2
    pans = []
    states = ("brine", "crust", "heaps", "heaps", "brine", "crust")
    k = 0
    for j, (y0, y1) in enumerate(((-24.4, -14.6), (-13.6, -3.8))):
        for i, (x0, x1) in enumerate(((-24.4, -9.1), (-8.1, 7.2), (8.2, 23.4))):
            pans.append(_salt_pan(x0, x1, y0, y1, rng, states[k]))
            k += 1
    pans.append(_rake((-5.9, -22.5, SH + 1.6), (3.0, -18.5, SH + 1.5)))
    pans.append(box(-6.6, -5.2, -23.2, -21.8, SH - 0.1, SH + 1.65))                              # rest block under the haft end
    # brine cistern on a stone footing and its trough down to the pans
    tx, ty = 16.5, 15.0
    cis = [cyl(tx, ty, SH - 0.1, 5.4, 2.4, config.seg(40)),
           cyl(tx, ty, SH + 2.2, 4.6, 7.6, config.seg(40)) - cyl(tx, ty, SH + 3.4, 3.7, 9, config.seg(40)),
           cyl(tx, ty, SH + 3.3, 3.75, 6.0, config.seg(40))]
    for zh in (SH + 3.6, SH + 7.6):
        cis.append(cyl(tx, ty, zh, 4.95, fdm_min(0.8, 1.0), config.seg(40)))
    tro = box(tx - 1.6, tx + 1.6, -2.6, ty - 4.4, SH - 0.1, SH + 2.6) - box(tx - 0.9, tx + 0.9, -3.0, ty - 4.0, SH + 1.6, SH + 4)
    tro = tro + box(tx - 1.6, tx + 1.6, ty - 4.8, ty - 3.4, SH + 2.0, SH + 4.2)                   # spout block at the cistern
    cis.append(tro)
    # sacks of salt stacked between the shed and the cistern
    stack = [_sack(9.5, 21.0, SH, a=0), _sack(9.5, 17.4, SH, a=5), _sack(9.6, 19.2, SH + 2.4, a=-3), _sack(22.5, 5.0, SH, a=70)]
    keep = U([box(cx - w / 2 - 1, cx + w / 2 + 1, cy - d / 2 - 1, cy + d / 2 + 1, -1, 80), box(-25, 25, -25, -3.0, -1, 20),
              box(tx - 6, tx + 6, -3.5, ty + 6, -1, 30), box(6.0, 13.0, 14.5, 24.0, -1, 30), box(19.5, 25.5, 2.0, 8.0, -1, 30)])
    ground = shingle_plate(hx, hy, rng, keep, n=18)
    works = U([ground, shed] + pans + cis + stack)
    roof, _ = gable_roof(w, d, hw, np.random.default_rng(seed + 1), pitch=45, kind="slate", gable="stone", og=1.4,
                         chimney=(-ix + 2.6, 0.0, 4.6))
    return {"works": works, "roof": roof.translate((cx, cy, 0))}


coast_salt_works.open_view = (("roof",),)
coast_salt_works.open_el = 70.0


# ------------------------------------------------------------------ Harbor Tavern (#263)
def _anchor(u, z0, H=22.0):
    """Anchor mounted flat on a wall, face-local (u along the face, y < 0 outward): shank, ring,
    stock with ball ends, curved arms and two flukes, standing 1.3 mm (FDM 1.0 mm) proud. FDM (#1125): the arms
    are widened and the whole relief sunk into the wall, so the arms and flukes are no longer thin fins."""
    y0 = -fdm_pick(1.3, 1.0)
    sh = fdm_pick(1.4, 1.6)
    R = H * 0.33
    zc = z0 + R + 1.0
    parts = [box(u - sh / 2, u + sh / 2, y0, 0.2, z0 + 1.0, z0 + H - 2.6)]                           # shank
    rw = fdm_pick(1.0, 1.1)
    zr = z0 + H - 1.4
    parts.append(cyl_y(u, zr, 1.4 + rw, y0, 0.2, config.seg(24)) - cyl_y(u, zr, 1.4, y0 - 1, 1, config.seg(24)))  # ring
    zs = z0 + H - 5.5
    parts.append(box(u - R * 0.75, u + R * 0.75, y0, 0.2, zs - 0.6, zs + 0.6))                        # stock
    parts += [Manifold.sphere(1.0, config.seg(16)).translate((u + sx * R * 0.75, y0 / 2 + 0.1, zs)) for sx in (-1, 1)]
    aw = fdm_pick(1.4, 2.1)
    arc = (cyl_y(u, zc, R, y0, 0.2, config.seg(48)) - cyl_y(u, zc, R - aw, y0 - 1, 1, config.seg(48))) ^ box(u - R - 1, u + R + 1, y0 - 1, 1, z0, zc - 1.0)
    parts.append(arc)
    for sx in (-1, 1):                                                                               # flukes
        a = (u + sx * (R - aw / 2), zc - 1.2)
        poly = [(a[0] - sx * 1.4, a[1] - 0.2), (a[0] + sx * 1.4, a[1] - 0.6), (a[0] + sx * 0.6, a[1] + 3.8)]
        parts.append(prism(poly, y0, 0.2, A=AXZ))
    parts.append(Manifold.sphere(1.0, config.seg(16)).scale((1.2, -y0 / 2, 1.2)).translate((u, y0 / 2 + 0.1, z0 + 1.0)))  # crown
    return U(parts)


def _ships_wheel(u, zc, R=6.0):
    """Ship's wheel mounted flat on a wall, face-local: rim, hub and eight spokes ending in turned
    handles beyond the rim."""
    y0 = -fdm_pick(1.3, 1.6)
    rw = fdm_pick(1.0, 1.1)
    sw = fdm_pick(0.8, 1.0)
    rim = cyl_y(0, 0, R, y0, 0.2, config.seg(48)) - cyl_y(0, 0, R - rw, y0 - 1, 1, config.seg(48))
    hub = cyl_y(0, 0, 1.6, y0 - 0.3, 0.2, config.seg(24))
    parts = [rim, hub]
    for k in range(8):
        sp = box(0.5, R + 1.4, y0 + 0.2, 0.2, -sw / 2, sw / 2)
        knob = Manifold.sphere(1.0, config.seg(16)).scale((1.0, -y0 / 2, fdm_pick(0.8, 0.9))).translate((R + 1.8, y0 / 2 + 0.1, 0))
        parts.append(U([sp, knob]).rotate((0, k * 45.0 + 22.5, 0)))
    return U(parts).translate((u, 0, zc))


def _tavern_sign(x, z):
    """Wrought bracket off the front wall (y = 0, reaching 7 mm out) with a sign board hung
    perpendicular to the wall, a fish in relief on both faces."""
    rh = config.r_haft(0.5)
    arm = box(x - 0.6, x + 0.6, -7.2, 0.3, z - 0.6, z + 0.6)
    brace = rod((x, -0.2, z - 4.5), (x, -4.5, z - 0.3), rh)
    plate = box(x - 1.6, x + 1.6, -0.6, 0.3, z - 5.5, z + 1.2)
    hooks = [rod((x, y, z - 0.5), (x, y, z - 2.4), rh) for y in (-6.2, -2.4)]
    board = box(x - 0.6, x + 0.6, -6.9, -1.6, z - 8.6, z - 2.2)
    rim = D(box(x - 0.9, x + 0.9, -6.9, -1.6, z - 8.6, z - 2.2), [box(x - 2, x + 2, -6.3, -2.2, z - 8.0, z - 2.8)])
    s = _sphere()
    zf = z - 5.4
    fish = []
    for sx in (-1, 1):
        xf = x + sx * 0.6
        fish.append(_hull(s.scale((0.4, 1.6, 0.9)).translate((xf, -4.6, zf)), s.scale((0.4, 0.4, 0.4)).translate((xf, -3.0, zf))))
        fish.append(_hull(s.scale((0.4, 0.3, 0.3)).translate((xf, -3.0, zf)), s.scale((0.4, 0.3, 0.35)).translate((xf, -2.5, zf + 0.9)),
                          s.scale((0.4, 0.3, 0.35)).translate((xf, -2.5, zf - 0.9))))
    return U([arm, brace, plate, board, rim] + hooks + fish)


def _oar(xc, yw, zc, a, L=16.0):
    """Oar hung flat on a wall face y = yw (proud toward +y), crossed at (xc, zc), tilted a degrees."""
    t = fdm_pick(0.8, 1.2)
    sw = fdm_pick(0.9, 1.2)
    oar = U([box(-sw / 2, sw / 2, yw - 0.01, yw + t, -L / 2, L / 2),
             _hull(box(-0.5, 0.5, yw - 0.01, yw + t, -L / 2 + 4.6, -L / 2 + 4.61), box(-1.1, 1.1, yw - 0.01, yw + t, -L / 2 + 3.2, -L / 2 + 3.21)),
             box(-1.1, 1.1, yw - 0.01, yw + t, -L / 2, -L / 2 + 3.21),
             box(-0.9, 0.9, yw - 0.01, yw + t, L / 2 - 1.6, L / 2)])                          # grip
    return oar.rotate((0, a, 0)).translate((xc, 0, zc))


def _lifebuoy(xw, y, zc, R=2.8):
    """Ring lifebuoy hung on a wall face x = xw (proud toward +x), with four rope grips."""
    rt = fdm_pick(0.75, 0.95)
    ring = Manifold.revolve(CrossSection.circle(rt, 16).translate((R, 0)), config.seg(32))
    grips = [box(R - rt - 0.25, R + rt + 0.25, -0.5, 0.5, -rt - 0.25, rt + 0.25).rotate((0, 0, a)) for a in (45, 135, 225, 315)]
    buoy = U([ring] + grips).rotate((0, 90, 0))
    return buoy.translate((xw + rt + 0.05, y, zc))


def _wall_shelf_x(xw, y0, y1, z, depth=2.6):
    """Shelf on a wall face x = xw (shelf toward -x) on a 45-degree cleat; top at z + board."""
    bt = fdm_pick(0.8, 1.2)
    board = box(xw - depth, xw + 0.01, y0, y1, z, z + bt)
    cleat = _hull(box(xw - 0.01, xw + 0.01, y0 + 0.5, y1 - 0.5, z - 1.6, z + 0.01), box(xw - 1.6, xw + 0.01, y0 + 0.5, y1 - 0.5, z - 0.01, z + 0.01))
    return U([board, cleat])


def _bottle(x, y, z):
    """Bottle standing on z: body, shoulder, neck."""
    r = fdm_pick(0.6, 0.75)
    nr = fdm_pick(0.3, 0.5)
    return U([cyl(x, y, z - 0.05, r, 1.9, config.seg(16)), cyl(x, y, z + 1.84, r, 0.4, config.seg(16), r2=nr),
              cyl(x, y, z + 2.2, nr, 1.0, config.seg(12))])


def _yard_bench(x0, x1, yw, z, h=3.8, d=2.4):
    """Plank bench against a wall face y = yw (bench toward -y) on two slab ends."""
    st = fdm_pick(0.9, 1.2)
    seat = box(x0, x1, yw - d, yw + 0.01, z + h - st, z + h)
    ends = [box(x, x + fdm_pick(1.0, 1.2), yw - d + 0.2, yw + 0.01, z - 0.1, z + h - st + 0.01) for x in (x0 + 0.6, x1 - 1.8)]
    return U([seat] + ends)


def _peg_rail(x0, x1, yw, z):
    """Peg rail on a wall face y = yw (toward +y) with two hanging cloaks and a hat on a peg."""
    rail = box(x0, x1, yw - 0.01, yw + fdm_pick(0.8, 1.2), z, z + 1.2)
    ct = fdm_pick(1.2, 1.5)
    parts = [rail]
    for xc in (x0 + 3.5, x0 + 8.5):
        parts.append(box(xc - 0.4, xc + 0.4, yw, yw + 2.0, z + 0.2, z + 1.0))                     # peg
        parts.append(_hull(box(xc - 1.0, xc + 1.0, yw - 0.01, yw + ct, z - 0.01, z + 0.6),
                           box(xc - 2.0, xc + 2.0, yw - 0.01, yw + ct + 0.4, z - 8.5, z - 8.0)))   # cloak
    xh = x1 - 3.0
    parts.append(box(xh - 0.4, xh + 0.4, yw, yw + 2.6, z + 0.2, z + 1.0))
    parts.append(cyl_y(xh, z + 0.6, 1.8, yw + 0.4, yw + 1.0, config.seg(24)))                   # hat brim
    parts.append(cyl_y(xh, z + 0.6, 1.1, yw + 1.0, yw + 2.4, config.seg(24)))                   # crown
    return U(parts)


def coast_tavern(seed=263):
    """Dockside tavern, 3x2. A whitewashed rubble-stone ground floor under a tarred clapboard upper
    floor. On the front: a ship's anchor mounted between the door and the window, a ship's wheel on
    the upper floor between its windows, and a fish sign hung from a wrought bracket by the door; a
    barrel and a rope coil stand outside. Inside the ground floor: a flagged floor, a plank bar
    counter along the east end with tankards and barrels behind it, two tables with stools and
    tankards, a hearth on the west wall, crossed oars on the front wall, a lifebuoy on the west wall
    and two shelves of bottles behind the bar; outside also a bench under the front window and a
    lobster pot by the back door. Upstairs: two beds, a sea chest, a small table with a candle and a
    tankard, two stools, a washstand with basin and jug, and a peg rail with two cloaks and a hat. Three
    pieces: ground floor, removable upper floor and a removable 45-degree slate gable roof with a
    stone chimney over the hearth."""
    rng = np.random.default_rng(seed)
    hx, hy = 1.5 * G - 0.2, G - 0.2
    w, d = 3 * G - 8.0, 2 * G - 15.0              # extra front inset leaves room for the hanging sign
    h1, h2 = 36.0, 30.0
    F = FLOOR
    faces1 = {"front": [{"kind": "door", "u": -16.0, "z0": F, "w": 13.0, "h": 31.0},
                        {"kind": "window", "u": 20.0, "z0": 14.0, "w": 9.0, "h": 11.0, "shutters": False}],
              "right": [{"kind": "window", "u": 0.0, "z0": 14.0, "w": 7.0, "h": 9.0, "shutters": False}],
              "back": [{"kind": "window", "u": -18.0, "z0": 14.0, "w": 8.0, "h": 10.0, "shutters": False},
                       {"kind": "door", "u": 6.0, "z0": F, "w": 12.0, "h": 31.0},
                       {"kind": "window", "u": 22.0, "z0": 14.0, "w": 8.0, "h": 10.0, "shutters": False}]}
    ground = rubble_walls(w, d, h1, faces1, rng)
    ground = ground - floor_flags(w, d, F, rng)
    ground = ground + on_face(_anchor(3.0, 6.0), "front", w, d)
    ground = ground + on_face(_tavern_sign(-27.5, 31.0), "front", w, d)
    ix, iy = w / 2 - T, d / 2 - T
    inner = []
    # bar along the east end with tankards, and barrels behind it
    bx0, bx1 = ix - 10.0, ix - 7.0
    inner.append(_bar(bx0, bx1, -iy + 7.0, iy - 0.1, F, 10.5, rng))
    inner += [_mug(bx0 + 0.6, y, F + 10.5) for y in (-5.0, 1.5, 8.0)]
    for y in (-11.0, -5.0, 1.0, 7.0):
        inner.append(_barrel(ix - 3.2, y, F - 0.05, 2.4, 5.4))
    inner.append(_barrel(ix - 3.2, -11.0, F + 5.3, 2.2, 4.6))
    # tables with stools and tankards
    for (x0, y0) in ((-12.0, -4.0), (2.0, 2.0)):
        inner.append(_table(x0, x0 + 10.0, y0, y0 + 6.5, F - 0.05, 8.0))
        inner += [_mug(x0 + 2.5, y0 + 2.0, F + 7.95), _mug(x0 + 7.0, y0 + 4.2, F + 7.95)]
        inner += [_stool(x0 + xs, y0 + ys, F) for xs, ys in ((2.5, -2.4), (7.5, -2.4), (2.5, 8.9), (7.5, 8.9))]
    # hearth on the west wall
    hx0 = -ix
    inner.append(box(hx0, hx0 + 4.0, -5.5, 5.5, F - 0.1, F + 1.6))
    inner.append(box(hx0, hx0 + 2.0, -5.5, 5.5, F - 0.1, F + 15.0))
    inner.append(_hull(box(hx0, hx0 + 4.5, -6.0, 6.0, F + 15.0, F + 16.0), box(hx0, hx0 + 0.1, -3.0, 3.0, F + 20.0, F + 20.1)))
    inner.append(cyl(hx0 + 3.0, 0.0, F + 1.5, 1.5, 1.8, config.seg(24)))
    # crossed oars on the front wall, a lifebuoy on the west wall, bottle shelves behind the bar
    inner += [_oar(3.0, -iy, F + 21.0, a) for a in (-35.0, 35.0)]
    inner.append(box(1.9, 4.1, -iy - 0.01, -iy + fdm_pick(1.4, 1.8), F + 19.9, F + 22.1))         # wall hook
    inner.append(_lifebuoy(-ix, 10.0, F + 20.0))
    for ya, yb in ((-13.0, -4.6), (4.6, 13.0)):
        for zs in (F + 16.0, F + 21.0):
            inner.append(_wall_shelf_x(ix, ya, yb, zs))
            inner += [_bottle(ix - 1.4, y, zs + fdm_pick(0.8, 1.2)) for y in np.arange(ya + 1.0, yb - 0.5, 1.9)]
    ground = U([ground] + inner)
    # outside: a barrel and a rope coil by the front wall
    yard = [_barrel(28.0, -d / 2 - 3.4, SH - 0.05, 2.3, 5.0), _coil(-4.5, -d / 2 - 3.6, SH - 0.1, 2.8, turns=3)]
    yard.append(_yard_bench(14.0, 24.0, -d / 2, SH))                                          # under the front window
    yard.append(lobster_pot(8.0, 5.6, 5.0).translate((6.0, d / 2 + 3.4, SH - 0.1)))           # by the back door
    keep = U([box(-w / 2 - 1, w / 2 + 1, -d / 2 - 1, d / 2 + 1, -1, 80), box(-31, -24, -d / 2 - 8, -d / 2, -1, 80),
              box(24.5, 31.5, -d / 2 - 7, -d / 2, -1, 80), box(-8.5, -0.5, -d / 2 - 7.5, -d / 2, -1, 80),
              box(13.0, 25.0, -d / 2 - 3.6, -d / 2, -1, 80), box(1.5, 10.5, d / 2, d / 2 + 6.6, -1, 80)])
    plate = shingle_plate(hx, hy, rng, keep, n=24)
    ground = U([plate, ground] + yard)
    # upper floor
    faces2 = {"front": [{"kind": "window", "u": -21.0, "z0": 9.0, "w": 9.0, "h": 10.0},
                        {"kind": "window", "u": 21.0, "z0": 9.0, "w": 9.0, "h": 10.0}],
              "back": [{"kind": "window", "u": -15.0, "z0": 9.0, "w": 8.0, "h": 10.0},
                       {"kind": "window", "u": 15.0, "z0": 9.0, "w": 8.0, "h": 10.0}],
              "right": [{"kind": "window", "u": 0.0, "z0": 9.0, "w": 7.0, "h": 9.0}],
              "left": [{"kind": "window", "u": 6.0, "z0": 9.0, "w": 6.0, "h": 8.0}]}
    upper = walls(w, d, h2, faces2, "plank", rng) - floorboards(w, d, F)
    upper = upper + on_face(_ships_wheel(0.0, 15.0), "front", w, d)
    up = [upper, lip_frame(w, d, 0.0, 3.0)]
    for bx in (-ix + 1.0, 10.0):                                      # two beds along the back wall
        up.append(box(bx, bx + 9.0, iy - 15.0, iy, F - 0.1, F + 4.0))
        up.append(box(bx, bx + 9.0, iy - 1.4, iy, F - 0.1, F + 8.0))                          # headboard
        up.append(_hull(box(bx + 0.4, bx + 8.6, iy - 14.6, iy - 5.0, F + 3.9, F + 4.9),
                        box(bx + 0.8, bx + 8.2, iy - 14.2, iy - 5.4, F + 5.3, F + 5.4)))     # blanket
        up.append(_hull(box(bx + 1.5, bx + 7.5, iy - 4.6, iy - 1.6, F + 3.9, F + 4.5),
                        box(bx + 2.0, bx + 7.0, iy - 4.1, iy - 2.1, F + 5.6, F + 5.7)))      # bolster
    cx0 = -2.0                                                        # sea chest with a domed lid
    up.append(box(cx0, cx0 + 7.0, iy - 5.0, iy - 0.2, F - 0.1, F + 3.6))
    up.append(cyl_x(iy - 2.6, F + 3.6, 2.4, cx0, cx0 + 7.0, config.seg(24)) ^ box(cx0, cx0 + 7.0, iy - 5.0, iy - 0.2, F + 3.5, F + 7))
    up += [box(cx0 + x, cx0 + x + fdm_min(0.8, 1.0), iy - 5.2, iy - 0.2, F - 0.1, F + 5.9) for x in (1.0, 5.2)]
    up.append(_stool(-14.0, -6.0, F))
    # a small table with a candle and a mug, a second stool, a washstand, a peg rail with cloaks and a hat
    up.append(_table(-19.0, -11.5, 1.5, 6.3, F - 0.05, 7.0))
    up += [cyl(-17.0, 3.9, F + 6.94, 0.8, 0.5, config.seg(16)), cyl(-17.0, 3.9, F + 7.43, fdm_pick(0.4, 0.5), 1.6, config.seg(12)),
           _mug(-13.5, 4.5, F + 6.95), _stool(-15.25, 8.4, F)]
    up += [box(ix - 3.6, ix + 0.01, 6.0, 11.0, F - 0.1, F + 6.0),
           cyl(ix - 1.8, 8.0, F + 5.99, 1.2, 0.8, config.seg(24)) - cyl(ix - 1.8, 8.0, F + 6.4, 0.8, 1, config.seg(24)),
           cyl(ix - 1.7, 10.0, F + 5.99, 0.6, 1.8, config.seg(16)), cyl(ix - 1.7, 10.0, F + 7.0, 0.75, 0.9, config.seg(16))]
    up.append(_peg_rail(-8.0, 8.0, -iy, F + 14.0))
    upper = U(up).translate((0, 0, h1))
    roof, _ = gable_roof(w, d, h1 + h2, np.random.default_rng(seed + 1), pitch=45, kind="slate", gable="plank",
                         chimney=(-w / 2 + T + 4.0, 0.0, 6.0))
    return {"ground": ground, "upper": upper, "roof": roof}


coast_tavern.open_view = (("roof", "upper"), ("roof",))
coast_tavern.open_el = 65.0


COAST_MARKET = {
    "coast_fish_market": ("Fish Market", (3, 2), coast_fish_market),
    "coast_salt_works": ("Salt Works", (2, 2), coast_salt_works),
    "coast_tavern": ("Harbor Tavern", (3, 2), coast_tavern),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/coast_market.py",
#  "items": [
#   {"id": "village:coast_fish_market", "name": "Fish Market", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/coast_fish_market.jpg", "function": "coast_fish_market",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}},
#   {"id": "village:coast_salt_works", "name": "Salt Works", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/coast_salt_works.jpg", "function": "coast_salt_works",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}},
#   {"id": "village:coast_tavern", "name": "Harbor Tavern", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/coast_tavern.jpg", "function": "coast_tavern",
#    "tags": {
#     "environment": ["coast"],
#     "set": ["coastal"]}}
#  ]}
# ///
