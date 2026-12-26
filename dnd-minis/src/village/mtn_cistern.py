"""Mountain Stone Town (#167): Stone Cistern (#187, key `mtn_cistern`, 2x2).

A round, thick-walled water cistern of dressed stone on a rocky gravel plate, capped by a low,
removable stone dome. The drum is coursed ashlar (horizontal joints and staggered vertical joints)
with a carved rune band under a projecting coping. Inside: still water a little below the rim, a
stone stair of five treads down the inner wall and a stone ledge with a ladle. The dome is a low
spherical cap of stepped stone courses on a 45-degree foot flare, with a carved band round its foot
and a round capstone with a lifting ring; it seats on a plug in the drum bore (45-degree cavity
underneath, so it prints on its plug without supports). In front of the cistern, a separate well head
draws from it: a stone curb with water, two posts, a windlass drum with a crank, a rope and a hanging
bucket, and a second bucket on the curb. On the right, an overflow spout lets water fall into a
stone channel that bends on its way to the front edge of the plate, with a raised sluice board on two
posts and moss along its walls. A covered stone duct links the well head curb to the drum; two rings of
flagstones pave the drum foot; a stone trough stands at the back left and a stone bench at the back
right. The dome courses carry V-shaped radial joints (45-degree flanks pass the wall-thickness check).
FDM: the rune band is twelve larger V-cut marks in the drum wall, and the drum joints are V-shaped.
Two prints: `walls` and `dome`.
Original design; not a copy of a specific building."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.jp_farmhouse import _pits
from village.vkit import CLEAR, D, U, box, cyl, cyl_x, cyl_y, rod
from village.vkit_fit import make_room
from village.vkit_dome import _ccw
from village.mountain import rune_band

HP = 25.4 - 0.3
PH = 1.4                                # plate top
CX, CY = 1.0, 5.0                       # cistern axis
R0, RB = 16.5, 13.4                     # drum outer radius, bore radius
ZR = PH + 12.0                          # drum rim (top of the coping)
ZW = PH + 5.0                           # water surface inside
WX, WY = -12.5, -15.0                   # well head


def _ring_cut(r, z, g, dep):
    return cyl(CX, CY, z - g / 2, r + 1, g, config.seg(96)) - cyl(CX, CY, z - g / 2 - 0.1, r - dep, g + 0.2, config.seg(96))


def _drum(rng):
    sg = config.seg(96)
    zc = ZR - 1.6                                               # coping underside
    body = cyl(CX, CY, PH - 0.2, R0, zc - PH + 0.2, sg)
    coping = cyl(CX, CY, zc - 1.0, R0, 1.0, sg, r2=R0 + 1.0) + cyl(CX, CY, zc, R0 + 1.0, ZR - zc, sg)
    body = body + coping
    bore = cyl(CX, CY, ZW - 2.0, RB, 40, sg)
    body = body - bore
    g, dep = fdm_pick(0.4, 0.6), fdm_pick(0.35, 0.45)
    cuts = []
    zs = list(np.arange(PH + 2.2, zc - 3.0, 2.2))
    # FDM: V-shaped joints (45-degree flanks); square-cut 0.6 mm joints leave flanks that measure thin at 1.0 mm
    vd, vu = 0.45, 0.8
    vw = vd + vu
    for z in zs:
        if config.FDM:
            cuts.append(Manifold.revolve(CrossSection([_ccw([(R0 - vd, z), (R0 + vu, z - vw), (R0 + vu, z + vw)])]), sg).translate((CX, CY, 0)))
        else:
            cuts.append(_ring_cut(R0, z, g, dep))
    za = [PH] + zs
    for i in range(len(za) - 1):
        n = 18
        off = (i % 2) * math.pi / n
        for k in range(n):
            a = 2 * math.pi * k / n + off + rng.uniform(-0.04, 0.04)
            c, sn = math.cos(a), math.sin(a)
            x, y = CX + R0 * c, CY + R0 * sn
            if config.FDM:
                pts = []
                for z in (za[i] + 0.2, za[i + 1]):
                    pts += [(x - c * vd, y - sn * vd, z), (x + c * vu - sn * vw, y + sn * vu + c * vw, z), (x + c * vu + sn * vw, y + sn * vu - c * vw, z)]
                cuts.append(Manifold.hull_points(pts))
            else:
                cuts.append(box(-g / 2, g / 2, -dep, dep, za[i] + g / 2, za[i + 1] - g / 2)
                            .rotate((0, 0, math.degrees(a) + 90)).translate((x, y, 0)))
    body = D(body, cuts)
    # carved rune band just under the coping (flat band, then segments of raised marks wrapped round)
    zb0, zb1 = zc - 3.0, zc - 1.0
    band = cyl(CX, CY, zb0, R0 + fdm_pick(0.4, 0.5), zb1 - zb0, sg) - cyl(CX, CY, zb0 - 1, R0 - 0.5, zb1 - zb0 + 2, sg)
    marks = []
    for k in range(24):
        a = 2 * math.pi * (k + 0.5) / 24
        x, y = CX + (R0 + 0.4) * math.cos(a), CY + (R0 + 0.4) * math.sin(a)
        mw = fdm_pick(0.5, 0.7)
        kind = k % 3
        if kind == 0:
            m = box(-mw / 2, mw / 2, -0.3, 0.3, zb0 + 0.3, zb1 - 0.3)
        elif kind == 1:
            m = box(-0.9, 0.9, -0.3, 0.3, (zb0 + zb1) / 2 - mw / 2, (zb0 + zb1) / 2 + mw / 2)
        else:
            m = U([box(-0.9, 0.9, -0.3, 0.3, zb0 + 0.3, zb0 + 0.3 + mw), box(-mw / 2, mw / 2, -0.3, 0.3, zb0 + 0.3, zb1 - 0.3)])
        marks.append(m.rotate((0, 0, math.degrees(a) + 90)).translate((x, y, 0)))
    if config.FDM:
        # FDM variant: no proud band (its 0.5 mm flanks and the strips left beside square-cut strokes
        # measure thin); twelve larger marks cut straight into the drum wall as V-grooves (1.0 mm wide
        # at the surface, 0.5 mm deep, 45-degree flanks)
        marks = []
        dep, up = 0.5, 0.8
        w = dep + up
        zm = (zb0 + zb1) / 2

        def vstroke(a, p, q):
            # p, q: (tangential offset, z) of the stroke ends on the wall at angle a
            nx, ny = math.cos(a), math.sin(a)
            tx, ty = -ny, nx
            dt, dz = q[0] - p[0], q[1] - p[1]
            L = math.hypot(dt, dz)
            dx, dy, dzz = (tx * dt) / L, (ty * dt) / L, dz / L        # stroke direction
            ex, ey, ez = ny * dzz, -nx * dzz, nx * dy - ny * dx         # n x d
            pts = []
            for t, z in (p, q):
                ox, oy = CX + R0 * nx + tx * t, CY + R0 * ny + ty * t
                pts += [(ox - nx * dep, oy - ny * dep, z),
                        (ox + nx * up + ex * w, oy + ny * up + ey * w, z + ez * w),
                        (ox + nx * up - ex * w, oy + ny * up - ey * w, z - ez * w)]
            return Manifold.hull_points(pts)

        for k in range(12):
            a = 2 * math.pi * (k + 0.5) / 12
            kind = k % 3
            if kind == 0:
                strokes = [((0, zb0 + 0.5), (0, zb1 - 0.5)), ((-1.4, zm), (1.4, zm))]
            elif kind == 1:
                strokes = [((-1.1, zb0 + 0.5), (-1.1, zb1 - 0.5)), ((1.1, zb0 + 0.5), (1.1, zb1 - 0.5))]
            else:
                strokes = [((-1.4, zb0 + 0.6), (1.4, zb0 + 0.6)), ((0, zb0 + 0.6), (0, zb1 - 0.5))]
            marks += [vstroke(a, p_, q_) for p_, q_ in strokes]
    if config.FDM:
        body = D(body, marks)
    else:
        body = body + D(band, marks)
    # interior: water, stair down the inner wall, ledge with a ladle
    water = cyl(CX, CY, ZW - 2.1, RB + 0.05, 2.1, sg)
    rip = []
    rw, rh = fdm_pick((0.75, 0.2), (1.1, 0.3))
    for k in range(2):
        r = 2.0 + k * fdm_pick(1.6, 2.2)
        rip.append(cyl(CX + 3.0, CY - 2.0, ZW - 0.1, r + rw / 2, rh + 0.1, 48) - cyl(CX + 3.0, CY - 2.0, ZW - 0.2, r - rw / 2, rh + 0.4, 48))
    steps = []
    for k in range(5):
        a0 = math.radians(100 + 14 * k)
        a1 = a0 + math.radians(15)
        zt = ZW + 1.2 * (k + 1)
        wedge = Manifold.revolve(CrossSection([_ccw([(RB - 3.0, ZW - 2.0), (RB + 0.3, ZW - 2.0), (RB + 0.3, zt), (RB - 3.0, zt)])]),
                                 config.seg(96), math.degrees(a1 - a0)).rotate((0, 0, math.degrees(a0))).translate((CX, CY, 0))
        steps.append(wedge)
    ledge = Manifold.revolve(CrossSection([_ccw([(RB - 2.2, ZW - 2.0), (RB + 0.3, ZW - 2.0), (RB + 0.3, ZW + 1.4), (RB - 2.2, ZW + 1.4)])]),
                             config.seg(96), 50.0).rotate((0, 0, -60)).translate((CX, CY, 0))
    a = math.radians(-35)
    lx, ly = CX + (RB - 1.1) * math.cos(a), CY + (RB - 1.1) * math.sin(a)
    ladle = rod((lx, ly, ZW + 1.75), (lx - 3.0 * math.sin(a), ly + 3.0 * math.cos(a), ZW + 1.75), config.r_haft(0.45), 10) + \
        cyl(lx, ly, ZW + 1.35, 0.9, 1.0, 20)
    return U([body, water, ledge, ladle] + rip + steps)


def _well(rng):
    sg = config.seg(48)
    curb = cyl(WX, WY, PH - 0.2, 4.2, 5.0, sg) - cyl(WX, WY, PH + 2.6, 2.8, 4, sg)
    g = fdm_pick(0.4, 0.6)
    curb = D(curb, [_ring_cut_at(WX, WY, 4.2, PH + 2.6, g, fdm_pick(0.35, 0.45))])
    water = cyl(WX, WY, PH + 2.5, 2.85, 0.5, sg)
    posts = [box(WX + s * 3.6 - 0.7, WX + s * 3.6 + 0.7, WY - 0.7, WY + 0.7, PH + 3.0, PH + 15.0) for s in (-1, 1)]
    caps = [box(WX + s * 3.6 - 1.0, WX + s * 3.6 + 1.0, WY - 1.0, WY + 1.0, PH + 15.0, PH + 15.0 + fdm_min(0.8, 1.2)) for s in (-1, 1)]
    drum = cyl_x(WY, PH + 12.0, 1.3, WX - 2.9, WX + 2.9, 32)
    axle = cyl_x(WY, PH + 12.0, 0.6, WX - 4.4, WX + 5.6, 16)
    crank = box(WX + 5.0, WX + 5.0 + fdm_min(0.8, 1.1), WY - fdm_min(0.4, 0.55), WY + fdm_min(0.4, 0.55), PH + 9.4, PH + 12.4) + cyl_y(WX + 6.1, PH + 9.8, config.r_haft(0.5), WY - 1.8, WY + 0.2, 12)
    coils = [cyl_x(WY, PH + 12.0, 1.3 + 0.25, x - 0.3, x + 0.3, 32) for x in np.arange(WX - 1.8, WX + 2.2, 0.9)] if not config.FDM else []
    rope = cyl(WX, WY - 1.3, PH + 6.4, config.r_haft(0.45), 5.6, 10)
    bucket = cyl(WX, WY - 1.3, PH + 4.2, 1.1, 2.4, 24, r2=1.3)
    if not config.FDM:
        bucket = bucket - cyl(WX, WY - 1.3, PH + 5.0, 0.5, 2, 20)
    bail = rod((WX - 0.8, WY - 1.3, PH + 6.2), (WX, WY - 1.3, PH + 7.2), config.r_haft(0.4), 8) + \
        rod((WX + 0.8, WY - 1.3, PH + 6.2), (WX, WY - 1.3, PH + 7.2), config.r_haft(0.4), 8)
    b2 = cyl(WX + 3.4, WY - 2.6, PH + 4.4, 1.0, 2.35, 24, r2=1.2)   # sunk 0.4 mm into the curb rim
    if not config.FDM:
        b2 = b2 - cyl(WX + 3.4, WY - 2.6, PH + 5.6, 0.45, 2, 20)
    return U([curb, water, drum, axle, crank, rope, bucket, bail, b2] + posts + caps + coils)


def _ring_cut_at(x, y, r, z, g, dep):
    return cyl(x, y, z - g / 2, r + 1, g, 48) - cyl(x, y, z - g / 2 - 0.1, r - dep, g + 0.2, 48)


def _overflow():
    """Spout on the drum's right side and a stone channel with water running to the front edge."""
    a = math.radians(-20)
    sx, sy = CX + R0 * math.cos(a), CY + R0 * math.sin(a)
    zs = ZR - 5.0
    ux, uy = math.cos(a), math.sin(a)
    spout_len = 3.2
    tip = (sx + ux * spout_len, sy + uy * spout_len)
    spout = Manifold.batch_hull([box(-1.4, 1.4, -1.4, 1.4, zs - 1.4, zs).rotate((0, 0, math.degrees(a))).translate((sx - ux * 1.0, sy - uy * 1.0, 0)),
                                 box(-1.2, 1.2, -1.2, 1.2, zs - 1.0, zs - 0.2).rotate((0, 0, math.degrees(a))).translate((tip[0], tip[1], 0))])
    spout = spout if config.FDM else spout - Manifold.batch_hull([cyl(sx, sy, zs - 0.6, 0.6, 1.0, 12), cyl(tip[0], tip[1], zs - 0.35, 0.55, 1.0, 12)])
    brace = Manifold.batch_hull([box(-1.0, 1.0, -1.0, 1.0, zs - 4.6, zs - 1.39).rotate((0, 0, math.degrees(a))).translate((sx - ux * 1.0, sy - uy * 1.0, 0)),
                                 box(-0.9, 0.9, -0.9, 0.9, zs - 2.4, zs - 1.39).rotate((0, 0, math.degrees(a))).translate((tip[0] - ux * 0.4, tip[1] - uy * 0.4, 0))])
    fall = Manifold.batch_hull([cyl(tip[0] + ux * 0.6, tip[1] + uy * 0.6, zs - 0.9, fdm_pick(0.5, 0.6), 0.5, 12),
                                cyl(tip[0] + ux * 1.0, tip[1] + uy * 1.0, PH + 1.0, fdm_pick(0.8, 0.9), 0.4, 12)])
    # channel: a basin under the fall, a straight run forward, a bend and a run to the front edge, with
    # a sluice board across the first run and moss along the walls
    bx, by = tip[0] + ux * 1.0, tip[1] + uy * 1.0
    basin = cyl(bx, by, PH - 0.2, 3.0, 2.4, 40) - cyl(bx, by, PH + 1.0, 1.9, 3, 40)
    bw = cyl(bx, by, PH + 0.9, 1.95, 0.4, 40)
    path = [(bx, by), (bx, -9.0), (bx - 6.0, -18.0), (bx - 6.0, -HP - 1.0)]   # ends square to the plate edge
    clip = box(-HP, HP, -HP, HP, -1, 10)

    def run(r, z0, z1):
        return U([Manifold.batch_hull([cyl(p[0], p[1], z0, r, z1 - z0, 32), cyl(q[0], q[1], z0, r, z1 - z0, 32)])
                  for p, q in zip(path[:-1], path[1:])])

    trough = run(1.1, PH + 1.0, PH + 3.0)
    walls = run(2.2, PH - 0.2, PH + 2.0) ^ clip
    rw = (run(1.15, PH + 0.9, PH + 1.2) ^ clip) - cyl(bx, by, PH - 1, 1.9, 4, 40)
    joints, moss = [], []
    rng = np.random.default_rng(1871)
    for p, q in zip(path[:-1], path[1:]):
        L = math.hypot(q[0] - p[0], q[1] - p[1])
        tx, ty = (q[0] - p[0]) / L, (q[1] - p[1]) / L
        ang = math.degrees(math.atan2(ty, tx))
        for t in np.arange(4.5, L - 2.0, 3.6):
            joints.append(box(-0.2, 0.2, -2.4, 2.4, PH + 1.6, PH + 2.2).rotate((0, 0, ang)).translate((p[0] + tx * t, p[1] + ty * t, 0)))
        for t in np.arange(2.0, L - 1.0, 2.3):
            sd = 1 if rng.uniform() < 0.5 else -1
            off = 2.2 + rng.uniform(0.0, 0.5)
            mx, my = p[0] + tx * t - ty * off * sd, p[1] + ty * t + tx * off * sd
            if abs(mx) < HP - 1.5 and abs(my) < HP - 1.5:
                moss.append(Manifold.sphere(1.0, 12).scale((rng.uniform(1.0, 1.6), rng.uniform(1.0, 1.6), 0.55)).translate((mx, my, PH + 0.1)))
    channel = D(U([basin, walls]), joints if not config.FDM else []) - trough - cyl(bx, by, PH + 1.0, 1.9, 3, 40)
    for k in range(5):
        a2 = 2 * math.pi * k / 5 + 0.4
        moss.append(Manifold.sphere(1.0, 12).scale((1.3, 1.1, 0.55)).translate((bx + 3.1 * math.cos(a2), by + 3.1 * math.sin(a2), PH + 0.1)))
    # sluice: two posts on the channel walls, a crossbar and a raised board on a stem with a knob
    ys = -5.5
    pw, bt = fdm_pick(1.0, 1.2), fdm_pick(0.8, 1.2)
    posts = [box(bx + s * 1.65 - pw / 2, bx + s * 1.65 + pw / 2, ys - 0.6, ys + 0.6, PH + 1.9, PH + 5.2) for s in (-1, 1)]
    bar = box(bx - 2.15, bx + 2.15, ys - 0.6, ys + 0.6, PH + 5.2, PH + 6.0)
    board = box(bx - 1.7, bx + 1.7, ys - bt / 2, ys + bt / 2, PH + 1.6, PH + 3.6)
    stem = box(bx - 0.45, bx + 0.45, ys - 0.45, ys + 0.45, PH + 3.5, PH + 6.6)
    knob = cyl(bx, ys, PH + 6.5, 0.8, 0.8, 16)
    return U([spout, brace, fall, channel, bw, rw, bar, board, stem, knob] + posts + moss)


def _duct():
    """Covered stone duct from the drum to the well head curb: a core with a row of full-height cover blocks."""
    dx, dy = CX - WX, CY - WY
    L = math.hypot(dx, dy)
    ang = math.degrees(math.atan2(dy, dx))
    ux, uy = dx / L, dy / L
    s0, s1 = 3.6, L - R0 + 0.6                   # from inside the curb wall to inside the drum wall
    body = box(s0, s1, -1.4, 1.4, PH - 0.2, PH + 1.9)
    slabs = [box(t + 0.2, t + 1.9 - 0.2, -1.8, 1.8, PH - 0.2, PH + 2.5) for t in np.arange(s0 + 0.2, s1 - 1.5, 1.9)]
    m = U([body] + slabs)
    return m.rotate((0, 0, ang)).translate((WX, WY, 0))


def _apron(rng):
    """Two rings of flagstones round the drum foot with staggered V-shaped joints (45-degree flanks)."""
    sg = config.seg(96)
    r1, r2, r3 = R0 - 0.5, R0 + 1.9, R0 + 3.8
    zt, dep, up = PH + 0.5, fdm_pick(0.35, 0.45), 0.8
    w = dep + up
    ring = cyl(CX, CY, PH - 0.1, r3, zt - PH + 0.1, sg) - cyl(CX, CY, PH - 1, r1, 3, sg)
    cuts = [Manifold.revolve(CrossSection([_ccw([(r2, zt - dep), (r2 + w, zt + up), (r2 - w, zt + up)])]), sg).translate((CX, CY, 0))]
    for ra, rb, n, off in ((r1, r2, 22, 0.0), (r2, r3, 26, 0.5)):
        for k in range(n):
            a = 2 * math.pi * (k + off) / n + rng.uniform(-0.03, 0.03)
            c, sn = math.cos(a), math.sin(a)
            pts = []
            for r in (ra - 0.5, rb + 0.5):
                px, py = CX + r * c, CY + r * sn
                pts += [(px, py, zt - dep), (px - sn * w, py + c * w, zt + up), (px + sn * w, py - c * w, zt + up)]
            cuts.append(Manifold.hull_points(pts))
    return D(ring, cuts) ^ box(-HP, HP, -HP, HP, -1, 10)


def _trough_bench():
    wt = 1.2
    x0, x1, y0, y1 = -22.0, -17.0, 13.0, 22.0
    trough = box(x0, x1, y0, y1, PH - 0.2, PH + 3.2) - box(x0 + wt, x1 - wt, y0 + wt, y1 - wt, PH + 1.2, PH + 4)
    water = box(x0 + wt - 0.05, x1 - wt + 0.05, y0 + wt - 0.05, y1 - wt + 0.05, PH + 1.15, PH + 2.5)
    a = math.radians(45)
    bxc, byc = CX + 21.5 * math.cos(a), CY + 21.5 * math.sin(a)
    legs = [box(t - 0.7, t + 0.7, -1.2, 1.2, PH - 0.2, PH + 2.4) for t in (-2.5, 2.5)]
    seat = box(-3.5, 3.5, -1.3, 1.3, PH + 2.4, PH + 3.4)
    bench = U(legs + [seat]).rotate((0, 0, math.degrees(a) + 90)).translate((bxc, byc, 0))
    return U([trough, water, bench])


def _dome():
    sg = config.seg(96)
    rp = RB - CLEAR
    depth = 3.0
    zt = ZR
    plug = cyl(CX, CY, zt - depth, rp, depth + 0.01, sg)
    R = R0 + 1.4
    flare = Manifold.revolve(CrossSection([_ccw([(0.0, zt - 0.01), (rp, zt - 0.01), (R, zt + (R - rp)), (0.0, zt + (R - rp))])]), sg).translate((CX, CY, 0))
    z0 = zt + (R - rp)
    H = 8.5
    rho = (R * R + H * H) / (2 * H)
    cap = Manifold.sphere(rho, sg).translate((CX, CY, z0 + H - rho)) ^ cyl(CX, CY, z0 - 0.01, R + 0.1, H + 1, sg)
    dome = U([plug, flare, cap])
    # stone courses as terraces: each course inward stands a step proud of the one outside it, so the
    # risers face outward over solid stone (raised bands or cut joints on this low slope leave short
    # side walls that read as thin)
    st = fdm_pick(0.5, 0.6)
    adds = []
    for k, rr in enumerate((R - 3.4, R - 7.2, R - 11.0)):
        adds.append(Manifold.sphere(rho + st * (k + 1), sg).translate((CX, CY, z0 + H - rho)) ^ cyl(CX, CY, z0 - 1, rr, H + 10, sg))
    dome = U([dome] + adds)
    # V-shaped radial joints in each course (45-degree flanks, so no thin side walls)
    zc0 = z0 + H - rho
    dep, up = fdm_pick(0.45, 0.6), 1.2
    w = dep + up
    edges = (R + 0.6, R - 3.4, R - 7.2, R - 11.0)
    vj = []
    for k, n in enumerate((22, 16, 11)):
        ro, ri = edges[k], edges[k + 1] + 0.25
        rs = rho + st * k
        for i in range(n):
            a = 2 * math.pi * (i + 0.5 * (k % 2)) / n
            c, sn = math.cos(a), math.sin(a)
            pts = []
            for r in (ri, ro):
                zs = zc0 + math.sqrt(max(rs * rs - min(r, R) ** 2, 0.0))
                px, py = CX + r * c, CY + r * sn
                pts += [(px, py, zs - dep), (px - sn * w, py + c * w, zs + up), (px + sn * w, py - c * w, zs + up)]
            vj.append(Manifold.hull_points(pts))
    dome = D(dome, vj)
    # carved band round the foot, capstone with a lifting ring
    band = cyl(CX, CY, z0 - 1.4, R + fdm_pick(0.4, 0.5), 1.4, sg) - cyl(CX, CY, z0 - 2, R - 1.0, 4, sg)
    ztop = z0 + H + 3 * st
    capstone = cyl(CX, CY, ztop - 1.0, 3.2, 1.8, 48, r2=2.6)
    ring = Manifold.revolve(CrossSection([_ccw([(1.0, -0.45), (1.9, -0.45), (1.9, 0.45), (1.0, 0.45)])]), 32).rotate((90, 0, 0)).translate((CX, CY, ztop + 2.0))
    ring_post = cyl(CX, CY, ztop + 0.6, 0.7, 0.8, 16)
    # hollow underneath: a 45-degree cone from the plug bottom kept 2.4 mm under the cap
    rc = min(rp - 2.0, depth + (R - rp) + H - 3.0)
    cavity = Manifold.revolve(CrossSection([_ccw([(0.0, -0.01), (rc, -0.01), (0.0, rc)])]), sg).translate((CX, CY, zt - depth))
    return D(U([dome, band, capstone, ring, ring_post]), [cavity])


@make_room(("walls", "dome"))
def mtn_cistern(seed=187):
    rng = np.random.default_rng(seed)
    # no packed-earth pits under or beside the apron, duct, trough and bench (pits cut at their edges leave slivers)
    keep = U([cyl(CX, CY, -1, R0 + 5.0, 10, config.seg(96)), box(-23.0, -16.0, 12.0, 23.0, -1, 10),
              cyl(CX + 21.5 * 0.7071, CY + 21.5 * 0.7071, -1, 5.0, 10, 32),
              Manifold.batch_hull([cyl(WX, WY, -1, 2.5, 10, 16), cyl(CX, CY, -1, 2.5, 10, 16)]),
              Manifold.batch_hull([cyl(20.5, 0.0, -1, 5.0, 10, 16), cyl(20.5, -9.0, -1, 5.0, 10, 16), cyl(14.5, -18.0, -1, 5.0, 10, 16), cyl(14.5, -26.0, -1, 5.0, 10, 16)])])
    plate = box(-HP, HP, -HP, HP, 0, PH) - (_pits(-HP + 0.5, HP - 0.5, -HP + 0.5, HP - 0.5, PH, rng, density=0.25) - keep)
    pebbles = []
    for _ in range(14):
        x, y = rng.uniform(-HP + 2, HP - 2, 2)
        if math.hypot(x - CX, y - CY) < R0 + 4.5 or math.hypot(x - WX, y - WY) < 7 or (abs(x - 17.0) < 6.0 and y > -12.0) or (abs(x - 15.0) < 5.0 and y <= -12.0) \
                or (x < -15.0 and y > 11.0):
            continue
        pebbles.append(Manifold.sphere(1.0, 12).scale((rng.uniform(0.8, 1.6), rng.uniform(0.7, 1.3), 0.6)).translate((x, y, PH - 0.1)))
    walls = U([plate, _apron(rng), _duct(), _drum(rng), _well(rng), _overflow(), _trough_bench()] + pebbles)
    return {"walls": walls, "dome": _dome()}


mtn_cistern.open_view = (("dome",),)

MTN_CISTERN = {
    "mtn_cistern": ("Stone Cistern", (2, 2), mtn_cistern),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/mtn_cistern.py",
#  "items": [
#   {"id": "village:mtn_cistern", "name": "Stone Cistern", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/mtn_cistern.jpg", "function": "mtn_cistern",
#    "tags": {
#     "environment": ["mountain"],
#     "set": ["mountain"]}}
#  ]}
# ///
