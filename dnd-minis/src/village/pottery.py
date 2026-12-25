"""Rustic Town Pottery and Kiln (#162, set #146). A potter's open-sided shed beside a brick bottle kiln.
The shed has half-timber west and back walls on a fieldstone plinth; its front and east (kiln) sides stand
open under a front beam and an east wall plate carried on a corner post. Its 50-degree thatched gable
roof lifts off. Inside the shed are a kick wheel with a pot on its head, a plank rack of drying pots
along the back wall and a wedging bench with clay. The bottle kiln stands on a stone plinth ring and has
iron bands round its shoulder, an arched firing door with its iron door swung open on the coals, two
small fire mouths, a log pile and finished storage jars. Builder returns {piece_name: Manifold} in
assembled position and is registered in buildings.BUILDINGS."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min
from village.carpenter import _earth, _ell
from village.vkit import (T, D, U, box, cyl, cyl_y, gable_roof, on_face, opening_cut, opening_dress, rod,
                          stone_texture, timber_texture)

BASE = 3.0          # packed-earth base slab


def _hull(*parts):
    return Manifold.batch_hull(list(parts))


def _revolve(prof, seg=48):
    return Manifold.revolve(CrossSection([prof]), config.seg(seg))


# ------------------------------------------------------------------ pots
POTS = {   # (r, z) control points: foot, belly, shoulder, neck, rim (z as a fraction of the height)
    "jar": ((0.55, 0.0), (1.0, 0.45), (0.8, 0.8), (0.55, 0.9), (0.62, 1.0)),
    "jug": ((0.6, 0.0), (1.0, 0.35), (0.75, 0.7), (0.5, 0.88), (0.58, 1.0)),
    "bowl": ((0.5, 0.0), (0.85, 0.45), (1.0, 0.85), (1.0, 1.0)),
    "crock": ((0.85, 0.0), (1.0, 0.3), (1.0, 0.8), (0.92, 1.0)),
    "vase": ((0.5, 0.0), (0.95, 0.3), (0.6, 0.65), (0.45, 0.85), (0.7, 1.0)),
}


def _pot(kind, x, y, z, r, h, handle=None):
    """Thrown pot standing at (x, y, z): a smooth body of revolution through the kind's control points
    (radius scaled by r, height by h) with a dished mouth, a throwing-ring groove (resin) and, for
    handle = angle in degrees, a strap handle from the shoulder to the belly on that side."""
    pts = POTS[kind]
    zs = np.linspace(0.0, 1.0, 14)
    rs = np.interp(zs, [p[1] for p in pts], [p[0] for p in pts])
    rs = np.convolve(np.pad(rs, 1, mode="edge"), (0.25, 0.5, 0.25), mode="valid")   # soften the corners
    rs[0], rs[-1] = pts[0][0], pts[-1][0]
    prof = [(0.0, 0.0)] + [(float(max(rr * r, 0.5)), float(zz * h)) for rr, zz in zip(rs, zs)] + [(0.0, h)]
    body = _revolve(prof)
    wall = fdm_min(0.7, 1.1)
    rim = pts[-1][0] * r
    cuts = []
    if rim - wall > 0.45:   # dished mouth, tapering down so the floor and lower walls stay thick
        depth = min(h * 0.4, 0.6 + (rim - wall) * 1.0)
        rm = rim - wall
        cuts.append(cyl(0, 0, h - depth, max(rm * 0.55, 0.3), depth + 0.01, config.seg(32), r2=rm) +
                    cyl(0, 0, h, rm, 1.0, config.seg(32)))
    if not config.FDM and r > 1.4:      # one throwing ring round the belly
        zr = h * 0.5
        rr = float(np.interp(0.5, zs, rs)) * r
        cuts.append(cyl(0, 0, zr - 0.12, rr + 1, 0.24, config.seg(48)) - cyl(0, 0, zr - 1, rr - 0.2, 2, config.seg(48)))
    parts = [D(body, cuts)]
    if handle is not None:
        hw = fdm_min(0.9, 1.1)
        rb = float(np.interp(0.4, zs, rs)) * r
        ro = max(h * 0.24, hw + 0.5)
        ring = (cyl(0, 0, -hw / 2, ro, hw, config.seg(24)) - cyl(0, 0, -1, ro - hw, hw + 2, config.seg(24)))
        ring = ring.rotate((90, 0, 0)).translate((rb + 0.1, 0, h * 0.58))
        ring = ring - cyl(0, 0, -1, rb - 0.2, h + 2)
        parts.append(ring.rotate((0, 0, handle)))
    return U(parts).translate((x, y, z))


# ------------------------------------------------------------------ bottle kiln
def _kiln_r(zr):
    """Radius of the bottle kiln at height zr above the plinth foot."""
    if zr <= 12.0:
        return 10.0 - 0.4 * zr / 12.0
    if zr <= 36.0:
        t = (zr - 12.0) / 24.0
        return 3.6 + 6.0 * (0.5 + 0.5 * math.cos(math.pi * t))
    return 3.6 - 0.3 * min((zr - 36.0) / 14.0, 1.0)


def _kiln(kx, ky, z0, rng):
    """Bottle kiln: a brick bottle of revolution (slightly battered hovel, a long eased shoulder, a tall
    neck with a flared lip and an open flue) on a fieldstone plinth ring. Brick courses with staggered
    joints (resin), three iron bands round the shoulder, an arched firing door facing -y with brick
    voussoirs, coals and flames inside and its iron door swung open against the wall, and two small fire
    mouths with coals."""
    H = 50.0
    zs = list(np.arange(0.0, H + 0.01, 1.0))
    prof = [(0.0, 0.0)] + [(_kiln_r(z), z) for z in zs]
    prof += [(4.2, H + 0.9), (4.2, H + 2.0), (0.0, H + 2.0)]       # 45-degree flared lip
    body = _revolve(prof, 96)
    cuts = [cyl(0, 0, H - 4.0, 2.3, 8.0, config.seg(32))]          # open flue
    if not config.FDM:     # brick courses: ring grooves, and staggered head joints in every course
        cz = 2.0
        k = 0
        while cz < H - 0.6:
            r_lo, r_hi = _kiln_r(cz), _kiln_r(min(cz + 2.0, H))
            cuts.append(cyl(0, 0, cz - 0.13, max(r_lo, r_hi) + 1.0, 0.26, config.seg(96)) -
                        cyl(0, 0, cz - 1.0, _kiln_r(cz) - 0.22, 2.0, config.seg(96)))
            n = max(6, int(round(2 * math.pi * r_lo / 3.6))) if cz < 12.0 else 0   # head joints on the upright hovel
            for j in range(n):
                a = 360.0 * (j + 0.5 * (k % 2)) / n
                rr = min(r_lo, r_hi)
                cuts.append(box(rr - 0.22, rr + 2.0, -0.12, 0.12, cz, cz + 2.0).rotate((0, 0, a)))
            cz += 2.0
            k += 1
    parts = []
    # iron bands round the shoulder
    bh = 1.2
    for zb in (15.0, 21.0, 27.0):    # 45-degree chamfered underside, so no flat ledge hangs out
        r_top, r_bot = _kiln_r(zb + bh), _kiln_r(zb)
        parts.append(_revolve([(r_bot - 0.4, zb), (r_bot - 0.1, zb), (_kiln_r(zb + 0.5) + 0.4, zb + 0.5),
                               (r_top + 0.4, zb + bh), (r_top - 0.4, zb + bh)], 96))
    # firing door (facing -y): arched recess with coals and flames, brick voussoirs, iron door swung open
    dw, dh, zd = 6.6, 10.5, 2.5
    rd = 10.0
    dep = 4.0
    rect_top = zd + dh - dw / 2
    door_cut = box(-dw / 2, dw / 2, -rd - 2, -rd + dep, zd, rect_top) + cyl_y(0, rect_top, dw / 2, -rd - 2, -rd + dep)
    cuts.append(door_cut)
    vous = (cyl_y(0, rect_top, dw / 2 + 1.4, -rd - 0.5, -rd + 3.0) - cyl_y(0, rect_top, dw / 2, -rd - 1, -rd + 4)) - \
        box(-10, 10, -rd - 2, -rd + 4, rect_top - 10, rect_top)
    vous = vous + box(-dw / 2 - 1.4, -dw / 2, -rd - 0.5, -rd + 3.0, zd, rect_top) + \
        box(dw / 2, dw / 2 + 1.4, -rd - 0.5, -rd + 3.0, zd, rect_top)
    if not config.FDM:
        for a in np.linspace(12, 168, 9):          # voussoir joints
            vous = vous - box(-0.12, 0.12, -rd - 1, -rd + 2, dw / 2 - 0.2, dw / 2 + 2).rotate((0, a - 90, 0)).translate((0, 0, rect_top))
    parts.append(vous)
    yb = -rd + dep          # back of the recess
    for _ in range(7):
        parts.append(_ell(rng.uniform(-2.3, 2.3), yb - rng.uniform(0.6, 2.4), zd + 0.2, rng.uniform(0.7, 1.1),
                          rng.uniform(0.6, 0.9), rng.uniform(0.5, 0.8), 12))
    for fx, fh in ((-1.3, 4.0), (0.4, 5.5), (1.7, 3.6)):
        parts.append(_hull(_ell(fx, yb - 1.2, zd + 0.9, 1.0, 0.9, 0.6, 16), _ell(fx * 0.7, yb - 0.8, zd + fh, 0.3, 0.3, 0.3, 12)))
    # iron door: hinged on the west jamb and swung open flat against the wall (a plate with straps and rivets)
    dt = fdm_min(0.8, 1.1)
    L = dw + 0.6
    rs = rd - 0.35
    leaf = box(-L / 2, L / 2, -rs - dt, -rs, zd + 0.3, rect_top + 1.6)
    straps = [box(-L / 2 + 0.3, L / 2 - 0.3, -rs - dt - 0.35, -rs - dt + 0.01, z, z + 0.9) for z in (zd + 1.6, rect_top - 0.6)]
    straps += [cyl(L / 2 - 0.2, -rs - dt / 2, z, 0.7, 1.6, config.seg(16)) for z in (zd + 1.2, rect_top - 0.8)]   # hinge knuckles
    if not config.FDM:
        straps += [_ell(x, -rs - dt - 0.35, z + 0.45, 0.35, 0.3, 0.35, 10) for z in (zd + 1.6, rect_top - 0.6) for x in (-2.4, 0.0, 2.4)]
    hinge = math.degrees(math.atan2(dw / 2 + 0.3, rd)) + math.degrees(L / 2 / rd)
    parts.append(U([leaf] + straps).rotate((0, 0, -hinge)))
    # two small fire mouths with coals
    for ang in (-35.0, 215.0):
        mw, mh = 3.8, 4.6
        mt = 2.5 + mh - mw / 2
        mc = box(-mw / 2, mw / 2, -rd - 2, -rd + 2.8, 2.5, mt) + cyl_y(0, mt, mw / 2, -rd - 2, -rd + 2.8, config.seg(24))
        mouth_rot = ang + 90.0
        cuts.append(mc.rotate((0, 0, mouth_rot)))
        coals = U([_ell(rng.uniform(-1.0, 1.0), -rd + 2.2 - rng.uniform(0, 1.0), 2.7, 0.7, 0.6, 0.5, 12) for _ in range(3)])
        parts.append(coals.rotate((0, 0, mouth_rot)))
        arch = (cyl_y(0, mt, mw / 2 + 1.0, -rd - 0.3, -rd + 1.0, config.seg(24)) -
                cyl_y(0, mt, mw / 2, -rd - 1, -rd + 2, config.seg(24))) - box(-6, 6, -rd - 2, -rd + 2, mt - 6, mt)
        parts.append(arch.rotate((0, 0, mouth_rot)))
    kiln = D(body, cuts)
    # plinth: a ring of fieldstones round the foot
    plinth = cyl(0, 0, 0, 10.8, 2.5, config.seg(96)) - box(-dw / 2, dw / 2, -12, -rd + dep, 2.4, 3)
    if not config.FDM:
        st = []
        n = 22
        for j in range(n):
            a = 360.0 * j / n + rng.uniform(-3, 3)
            st.append(box(-0.15, 0.15, 10.0, 11.5, 0.3, 2.8).rotate((0, 0, a)))
        st.append(cyl(0, 0, 1.15, 11.5, 0.26, config.seg(96)) - cyl(0, 0, 0, 10.5, 3, config.seg(96)))
        plinth = D(plinth, st)
    return U([kiln, plinth] + parts).translate((kx, ky, z0))


# ------------------------------------------------------------------ shed fittings
def _kick_wheel(x, y, z0, rng):
    """Kick wheel: a heavy flywheel on a step bearing, an upright shaft, a wheel head with a pot being
    thrown on it, a square splash tray round the head on four legs and the potter's seat plank on the
    -x side."""
    rh = config.r_haft(0.6)
    fly = cyl(x, y, z0 + 1.4, 5.0, fdm_min(1.4, 1.6), config.seg(48))
    if not config.FDM:      # spokes in relief on the flywheel top
        fly = fly + U([box(-4.6, 4.6, -0.4, 0.4, 0, 0.35).rotate((0, 0, a)).translate((x, y, z0 + 2.8)) for a in (0, 60, 120)])
        fly = fly + (cyl(x, y, z0 + 2.8, 5.0, 0.35, config.seg(48)) - cyl(x, y, z0, 4.3, 5, config.seg(48)))
    bearing = cyl(x, y, z0 - 0.1, 1.6, 1.6, config.seg(24))
    shaft = cyl(x, y, z0, fdm_min(0.7, 0.8), 11.2, config.seg(16))
    head = cyl(x, y, z0 + 11.0, 3.0, 1.0, config.seg(48))
    # tray: a plank frame on four legs, with a crossbar that steadies the shaft
    tz = z0 + 8.6
    tt = fdm_min(1.0, 1.2)
    tray = box(x - 5.5, x + 5.5, y - 5.5, y + 5.5, tz, tz + tt) - cyl(x, y, tz - 1, 3.8, 3, config.seg(32))
    ri = 5.5 - fdm_min(0.9, 1.2)
    rim = box(x - 5.5, x + 5.5, y - 5.5, y + 5.5, tz, tz + tt + 1.4) - box(x - ri, x + ri, y - ri, y + ri, tz + tt - 0.01, tz + 5)
    rl = config.r_haft(0.55)
    legs = [rod((x + sx * 4.8, y + sy * 4.8, tz + 0.2), (x + sx * 5.4, y + sy * 5.4, z0 - 0.3), rl) for sx in (-1, 1) for sy in (-1, 1)]
    bar = box(x - 5.0, x + 5.0, y - 0.6, y + 0.6, tz - 0.05, tz + tt) + cyl(x, y, tz - 0.05, 1.2, tt, config.seg(16))
    seat = box(x - 11.5, x - 6.2, y - 2.4, y + 2.4, z0 + 7.0, z0 + 7.0 + fdm_min(1.2, 1.4))
    seat_legs = [rod((x - 10.0, y + s * 1.6, z0 + 7.2), (x - 10.6, y + s * 2.2, z0 - 0.3), rl) for s in (-1, 1)]
    clay = _pot("crock", x, y, z0 + 11.9, 1.7, 4.0)
    return U([fly, bearing, shaft, head, tray, rim, bar, seat, clay] + legs + seat_legs)


def _pot_rack(x0, x1, y_wall, z0, rng):
    """Plank rack on the back wall's inner face (y_wall, room at -y): three shelf boards on four
    uprights, each shelf lined with drying pots of several shapes and sizes."""
    dep = 4.6
    bt = fdm_min(1.0, 1.2)
    ups = [box(x - 0.6, x + 0.6, y_wall - dep, y_wall - dep + 1.2, z0 - 0.05, z0 + 24.0)
           for x in np.linspace(x0 + 0.6, x1 - 0.6, 4)]
    parts = ups[:]
    kinds = ("jar", "bowl", "jug", "vase", "crock")
    for k, zs in enumerate((z0 + 7.0, z0 + 15.0, z0 + 23.0)):
        parts.append(box(x0, x1, y_wall - dep, y_wall + 0.05, zs - bt, zs))
        x = x0 + 1.4
        j = k
        while True:
            kind = kinds[j % len(kinds)]
            r = {"bowl": 1.9, "crock": 1.6}.get(kind, 1.5) * rng.uniform(0.85, 1.05)
            h = {"bowl": 1.9, "crock": 3.4, "jar": 5.2, "jug": 4.8, "vase": 5.6}[kind] * rng.uniform(0.85, 1.05)
            if k == 2:
                h = min(h, 4.0)
            if x + r > x1 - 0.6:
                break
            parts.append(_pot(kind, x + r, y_wall - dep / 2, zs - 0.05, r, h,
                              handle=-90.0 if kind == "jug" else None))
            x += 2 * r + 0.8
            j += 1
    return U(parts)


def _wedging_bench(x_wall, y0, y1, z0, rng):
    """Wedging bench along the west wall (inner face x_wall, room at +x): a thick plank top on legs with
    lumps of wedged clay, a stack of clay balls and a cutting wire with toggles."""
    zt = z0 + 9.0
    tt = fdm_min(1.6, 1.8)
    dep = 5.4
    top = box(x_wall - 0.05, x_wall + dep, y0, y1, zt - tt, zt)
    rl = config.r_haft(0.6)
    legs = [rod((x_wall + dep - 1.0, y, zt - tt + 0.2), (x_wall + dep - 0.6, y, z0 - 0.3), rl) for y in (y0 + 1.0, y1 - 1.0)]
    clay = [_ell(x_wall + 2.8, y0 + 4.0, zt - 0.2, 2.2, 1.7, 1.4, 20),
            _ell(x_wall + 2.6, y0 + 8.6, zt - 0.2, 1.6, 1.5, 1.2, 20)]
    balls = [_ell(x_wall + 2.0 + dx, y1 - 2.4 + dy, zt + dz, 1.0, 1.0, 0.9, 16)
             for dx, dy, dz in ((0.0, 0.0, 0.6), (1.8, 0.2, 0.6), (0.9, -1.4, 0.6), (0.9, -0.4, 2.0))]
    wire = [cyl(x_wall + 4.6, y0 + 6.0 + s * 2.6, zt - 0.05, 0.6, 0.9, 12) for s in (-1, 1)]
    wire.append(box(x_wall + 4.6 - 0.3, x_wall + 4.6 + 0.3, y0 + 3.4, y0 + 8.6, zt - 0.05, zt + 0.45))
    under = [_ell(x_wall + 2.6, y0 + 3.5 + 3.3 * k, z0 + 1.0, 1.6, 1.5, 1.2, 16) for k in range(3)]   # clay bags under the bench
    return U([top] + legs + clay + balls + wire + under)


def _log_pile(x0, y0, y1, z0, rng):
    """Kiln firewood: round logs along Y stacked three, two, one, the upper rows bedded in the hollows
    of the row below."""
    r = 1.3
    parts = []
    for row, n in enumerate((3, 2, 1)):
        for j in range(n):
            x = x0 + r + j * (2 * r - 0.3) + row * (r - 0.15)
            zc = z0 + r - 0.2 + row * (2 * r - 0.9)
            L = (y1 - y0) - rng.uniform(0, 1.2)
            yc = (y0 + y1) / 2 + rng.uniform(-0.4, 0.4)
            rr = r * rng.uniform(0.95, 1.0)
            lg = cyl_y(x, zc, rr, yc - L / 2, yc + L / 2, config.seg(24))
            parts.append(lg)
    return U(parts)


def _wall(L, hw, zp, ops, rng):
    """Half-timber wall on a fieldstone plinth, in face-local coordinates (outer face at y = 0)."""
    lc = [opening_cut(o) for o in ops]
    tex = [stone_texture(L, 0, zp, rng, quoins=False, proud=(0.3, 0.6)), timber_texture(L, zp, hw, lc, rng)]
    wall = D(box(-L / 2, L / 2, 0, T, 0, hw), lc)
    return U([wall, D(U(tex), lc)] + [opening_dress(o, "timber") for o in ops])


def pottery(seed=162):
    """Pottery and kiln, 2x2. The shed (west half) has half-timber west and back walls on a fieldstone
    plinth, an open front and an open east side toward the kiln under a front beam and wall plate on a
    corner post with knee braces, and a removable 50-degree thatched gable roof with its ridge running
    front to back. The bottle kiln stands in the east half. Two pieces: pottery (base, shed and kiln)
    and roof."""
    rng = np.random.default_rng(seed)
    X0, X1, Y0, Y1 = -24.4, 24.4, -22.0, 22.0         # base slab
    z0 = BASE
    hw = z0 + 35.0                  # wall top / beam top; the beams' undersides clear a Medium mini by 31 mm
    zp = z0 + 6.0                   # plinth top
    bd = 3.4                        # beam depth (>= the roof's 3 mm lip)
    sx0, sx1 = -22.6, -0.6          # shed walls
    sw, sd = sx1 - sx0, 40.0
    cx = (sx0 + sx1) / 2
    y0, y1 = -sd / 2, sd / 2

    # ---- base slab with packed earth
    base = box(X0, X1, Y0, Y1, 0, z0)
    cuts, adds = _earth(X0 + 0.8, X1 - 0.8, Y0 + 0.8, Y1 - 0.8, z0, rng,
                        holes=((sx0 - 1, sx0 + T + 1, y0, y1), (sx0, sx1, y1 - T - 6, y1 + 1), (2.0, 23.5, -8.5, 14.5)))
    parts = [D(base, cuts)] + adds

    # ---- shed walls: back (behind the pot rack) and west (window over the wedging bench)
    parts.append(on_face(_wall(sw, hw, zp, [], rng), "back", sw, sd).translate((cx, 0, 0)))
    parts.append(on_face(_wall(sd, hw, zp, [{"kind": "window", "u": -5.5, "z0": z0 + 15.0, "w": 8.0, "h": 9.0}], rng),
                         "left", sw, sd).translate((cx, 0, 0)))

    # ---- open frame: corner post, front beam, east wall plate, sills, knee braces
    post = box(sx1 - T, sx1 + 0.6, y0 - 0.6, y0 + T, 0, hw)
    beam = box(sx0, sx1 + 0.6, y0 - 0.6, y0 + T, hw - bd, hw)
    plate = box(sx1 - T, sx1 + 0.6, y0 - 0.6, y1, hw - bd, hw)
    sill = box(sx1 - T, sx1 + 0.6, y0 - 0.6, y1, 0, z0 + 0.8) + box(sx0, sx1 + 0.6, y0 - 0.6, y0 + T, 0, z0 + 0.8)
    bl, bh = 7.0, 0.8
    zb = hw - bd
    braces = [_hull(box(sx1 - T - bh, sx1 - T, y0 - 0.3, y0 + T - 0.3, zb - bl - bh, zb - bl + bh),
                    box(sx1 - T - bl - bh, sx1 - T - bl + bh, y0 - 0.3, y0 + T - 0.3, zb - bh, zb)),
              _hull(box(sx0 + T, sx0 + T + bh, y0 - 0.3, y0 + T - 0.3, zb - bl - bh, zb - bl + bh),
                    box(sx0 + T + bl - bh, sx0 + T + bl + bh, y0 - 0.3, y0 + T - 0.3, zb - bh, zb)),
              _hull(box(sx1 - T + 0.3, sx1 + 0.3, y0 + T, y0 + T + bh, zb - bl - bh, zb - bl + bh),
                    box(sx1 - T + 0.3, sx1 + 0.3, y0 + T + bl - bh, y0 + T + bl + bh, zb - bh, zb)),
              _hull(box(sx1 - T + 0.3, sx1 + 0.3, y1 - T - bh, y1 - T, zb - bl - bh, zb - bl + bh),
                    box(sx1 - T + 0.3, sx1 + 0.3, y1 - T - bl - bh, y1 - T - bl + bh, zb - bh, zb))]
    frame = U([post, beam, plate, sill] + braces)
    if not config.FDM:   # adze marks along the outer faces of the beams
        frame = D(frame, [box(sx0 + 1, sx1 - 1, y0 - 0.7, y0 - 0.45, z, z + 0.25) for z in (hw - 2.4, hw - 1.1)] +
                  [box(sx1 + 0.45, sx1 + 0.7, y0 + 1, y1 - 3, z, z + 0.25) for z in (hw - 2.4, hw - 1.1)])
    parts.append(frame)

    # ---- shed fittings: pot rack on the back wall, kick wheel, wedging bench on the west wall
    parts.append(_pot_rack(sx0 + T + 0.4, sx1 - T - 0.6, y1 - T, z0, rng))
    parts.append(_kick_wheel(-9.0, -9.0, z0, rng))
    parts.append(_wedging_bench(sx0 + T, -2.0, 11.0, z0, rng))
    # a few pots set down on the floor to dry by the wheel
    parts.append(_pot("bowl", -3.4, -15.5, z0 - 0.05, 1.9, 1.9))
    parts.append(_pot("jar", -3.6, -11.6, z0 - 0.05, 1.5, 5.0))

    # ---- bottle kiln, its log pile and finished storage jars
    kx, ky = 12.4, 3.0
    parts.append(_kiln(kx, ky, z0, rng))
    parts.append(_log_pile(16.0, -20.8, -11.6, z0, rng))
    for jx, jy, jr, jh in ((4.2, 18.6, 2.3, 6.8), (9.6, 19.0, 2.1, 6.0), (20.6, 17.4, 2.2, 6.4)):
        parts.append(_pot("jar", jx, jy, z0 - 0.05, jr, jh))
    pottery_piece = U(parts)

    # ---- roof: 50-degree thatch, timber gables front and back, ridge running front to back
    roof, _ = gable_roof(sd, sw, hw, np.random.default_rng(seed + 1), pitch=50, kind="thatch", gable="timber")
    roof = roof.rotate((0, 0, 90)).translate((cx, 0, 0))
    return {"pottery": pottery_piece, "roof": roof}


pottery.open_view = (("roof",),)


POTTERY = {
    "rustic_pottery": ("Pottery and Kiln", (2, 2), pottery),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/pottery.py",
#  "items": [
#   {"id": "village:rustic_pottery", "name": "Pottery and Kiln", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/rustic_pottery.jpg", "function": "pottery",
#    "tags": {
#     "environment": ["urban"],
#     "set": ["rustic"]}}
#  ]}
# ///
