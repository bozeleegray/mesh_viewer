"""Fallen City and Sewers (#2619), batch 1: Ruined Townhouse (#2620), Burned-Out Shop (#2621) and
Shattered Tower (#2622), each 2x2 squares (50.8 x 50.8 mm) on a plate of cracked street paving. Shared
helpers: ruin_kit.py.

`ruin_broken_house` - two prints:
    base   - the ground storey: back and left walls standing (an L), the front and right walls broken
             down in block steps to a few courses, with the doorway gap in front. A flagged floor, a hearth in
             the left wall, a stone stair along the back wall (solid lower flight, a stump, a missing
             tread, corbelled upper treads), a prop under the upper floor, fallen beams, rubble, two
             column stumps with a fallen drum, and a squatter's camp in the front right corner (lean-to
             on two poles, bedroll, crate, campfire with a pot).
    upper  - what is left of the upper floor: ragged boards on joists (a Medium mini fits on them),
             two broken walls (one whole window, two broken open down to their sills) and the chimney breast.

`ruin_burned_shop` - three prints:
    base   - fire-gutted ground storey with a cracked shop front (doorway, wide shop window with nailed-up
             boards, hanging sign with a bottle), one stepped gable, burned shelves with jars, a counter with a
             bite burned out of it, the fallen door, and a cellar hatch with a ring in the floor.
    ash    - the ash heap that covers the hatch; it lifts off.
    roof   - the charred roof frame: wall plates, ties, king posts, broken rafters, purlins and a ridge
             beam with a few surviving slates. It stands on the front and back walls.

`ruin_ruined_tower` - three prints:
    base   - round tower split open toward the front right corner: a rubble slope with a level resting place
             climbs to the raised ground floor; a corbelled spiral stair, chipped but with every tread
             usable, climbs the inner wall. A blocked doorway at the back left.
    upper  - the broken upper floor on joists and the upper wall with arrow loops.
    fallen - the battlemented wall section that fell from the top, lying on the plate.

Frame: front = -Y, z up; everything inside 50.8 x 50.8 mm."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.desert_ruin import halfspace_cut, pits_spalls
from village.ruin_kit import (PH, STOREY, beam, block, column_stump, course, crack, creeper, drum, flags, hfield, mound,
                              op_cut, paving_plate, round_wall, rubble, sector, tuft, wall)
from village.vkit import CLEAR, G, T, D, U, box, cyl, prism, rod
from village.vkit_masonry import ashlar_texture

H = G                               # plate half size
ZT = PH + STOREY                    # ground-storey wall top
SLAB = 2.4                          # upper floor thickness
LIP = 3.0                           # joist and lip depth under the floor
FIT = CLEAR + 0.2                   # lip clearance to the wall core: the inner stones stand 0.15-0.2 mm proud


def place(m, face, cx, cy):
    """Face-local wall -> world: outer face on the line y = cy (front, back) or x = cx (left, right), centred on
    the other coordinate."""
    return m.rotate((0, 0, {"front": 0, "right": 90, "back": 180, "left": -90}[face])).translate((cx, cy, 0))


def _pebbles(pts, rng, s=(1.3, 2.4), z=PH):
    return [block(x, y, z + 0.1, rng.uniform(*s), rng, tilt=15.0) for x, y in pts]


# ------------------------------------------------------------------ props
def _pot(x, y, z):
    s = config.seg(24)
    body = Manifold.sphere(1.7, s).scale((1, 1, 0.9)).translate((x, y, z + 1.6))
    rim = cyl(x, y, z + 2.6, 1.5, 0.8, s)
    return D(U([body, rim, cyl(x, y, z, 1.1, 1.0, s)]), [cyl(x, y, z + 2.3, fdm_pick(0.8, 0.5), 3, s)])


def _campfire(x, y, z, rng):
    out = [Manifold.sphere(1.0, 16).scale((2.6, 2.6, 0.8)).translate((x, y, z))]
    for k in range(8):
        a = 2 * math.pi * k / 8
        out.append(block(x + 2.9 * math.cos(a), y + 2.9 * math.sin(a), z + 0.4, 1.7, rng))
    for k in range(3):
        a = 2 * math.pi * k / 3 + 0.4
        out.append(rod((x + 2.6 * math.cos(a), y + 2.6 * math.sin(a), z + 0.8), (x - 0.6 * math.cos(a), y - 0.6 * math.sin(a), z + 1.6), 0.75, 10))
    return U(out + [_pot(x, y, z + 1.6)])


def _crate(x, y, z, a, s=4.0):
    e = fdm_pick(0.7, 1.0)
    m = box(-s / 2, s / 2, -s / 2, s / 2, 0, s)
    p = 0.35
    pan = [box(-s / 2 + e, s / 2 - e, -s, -s / 2 + p, e, s - e).rotate((0, 0, 90 * k)) for k in range(4)]
    pan.append(box(-s / 2 + e, s / 2 - e, -s / 2 + e, s / 2 - e, s - p, s + 1))
    br = [box(-s * 0.62, s * 0.62, -s / 2 + 0.05, -s / 2 + p + 0.3, -e / 2, e / 2).rotate((0, 45, 0)).translate((0, 0, s / 2)).rotate((0, 0, 90 * k))
          for k in range(4)]
    return U([D(m, pan), U(br) ^ box(-s / 2, s / 2, -s / 2, s / 2, 0, s)]).rotate((0, 0, a)).translate((x, y, z - 0.05))


def _barrel(x, y, z, r=2.3, h=5.6, broken=False, rng=None):
    s = config.seg(32)
    b = U([cyl(0, 0, 0, r * 0.82, h / 2, s, r2=r), cyl(0, 0, h / 2 - 0.01, r, h / 2, s, r2=r * 0.82)])
    hoop = [cyl(0, 0, zz, r * f + 0.3, 0.8, s) for zz, f in ((h * 0.16, 0.9), (h * 0.7, 0.93))]
    b = D(U([b] + hoop), [cyl(0, 0, h - 0.6, r * 0.82 - fdm_pick(0.65, 1.0), 2, s)])
    if broken:
        b = D(b, [halfspace_cut((0.6, 0, h * 0.62), (0.8, 0.3, 1.0), 20.0)])
    return b.translate((x, y, z - 0.05))


def _arch_poly(w, h, n=14):
    return [(-w / 2, 0.0), (w / 2, 0.0)] + [(w / 2 * math.cos(t), h - w / 2 + w / 2 * math.sin(t)) for t in np.linspace(0, math.pi, n)]


# ------------------------------------------------------------------ Ruined Townhouse
W = 22.0                            # half width of the house (outer face)
ZF = PH + 1.0                       # flagged floor
BX, BY0, BY1, BD = -W + T, -3.0, 9.0, 3.4           # chimney breast: inner wall face, y range, depth


def _hearth(z, h):
    """Hearth opening cutter in the chimney breast (opens toward +X), arch-headed."""
    ym = (BY0 + BY1) / 2
    return prism([(ym + a, z + b) for a, b in _arch_poly(7.4, h)], BX + 0.9, BX + BD + 1)


def _breast(z0, z1, zh, rng):
    ym = (BY0 + BY1) / 2
    m = box(BX - 0.3, BX + BD, BY0, BY1, z0, z1)
    c = course()
    g = fdm_pick(0.35, 0.55)
    js = [box(BX - 0.2, BX + BD + 1, BY0 - 1, BY1 + 1, z - g / 2, z + g / 2) for z in np.arange(z0 + c, z1 - 1, c)]
    js += [box(BX - 0.2, BX + BD + 1, y - g / 2, y + g / 2, z0 + i * c, z0 + (i + 1) * c)
           for i in range(0 if config.FDM else int((z1 - z0) / c) + 1) for y in ((ym - 2.6, ym + 3.0) if i % 2 else (ym + 0.3,))]
    core = box(BX - 0.3, BX + BD - 0.35, BY0 + 0.35, BY1 - 0.35, z0, z1)
    m = U([D(m, js), core])
    mantel = box(BX, BX + BD + 0.9, BY0 - 0.7, BY1 + 0.7, zh + 11.2, zh + 12.8)
    logs = [rod((BX + 2.0, ym - 2.4, zh + 0.7), (BX + 3.0, ym + 2.2, zh + 0.9), 0.8, 10),
            rod((BX + 3.6, ym - 1.6, zh + 0.8), (BX + 1.6, ym + 1.4, zh + 1.7), 0.8, 10)]
    return U([D(U([m, mantel]), [_hearth(zh, 9.0)])] + logs)


def _flue(z0, n, rng):
    """Exterior flue on the left face behind the hearth: n courses of ashlar on a shallow pilaster."""
    c, L = course(), BY1 - BY0 - 2.0
    tex = ashlar_texture(L, z0, z0 + n * c, rng, quoins=False, course=(c, c), length=(4.2, 5.8))
    return U([box(-W - 1.0, -W + 0.3, BY0 + 1, BY1 - 1, z0, z0 + n * c), place(tex, "left", -W - 1.0, (BY0 + BY1) / 2)])


def _house_base(rng):
    c = course()
    n = int(round(STOREY / c))
    parts = [paving_plate(H, H, rng), flags(-W + 1, W - 1, -W + 1, W - 1, PH - 0.5, ZF, rng, 5.6)]
    # standing L (back, left), stubs (front, right); profiles in face-local u
    back = wall(2 * W, PH, n, rng, prof=[(-22, 13), (-16, 20), (-10.5, 34), (-9.4, ZT), (22, ZT)], parity=1,
                ops=[dict(u=13.5, z0=16.0, w=6.4, h=12.5, arch=True)], cracks=[[(-3, 38), (-1.4, 32), (-2.6, 27), (0.2, 21), (-0.8, 15)]])
    left = wall(2 * W, PH, n, rng, prof=[(-22, ZT), (15.2, ZT), (16.5, 32), (19.5, 26), (22, 20)], parity=2,
                ops=[dict(u=10.5, z0=15.0, w=6.4, h=13.0, arch=True)], cracks=[[(-15, 38), (-13.8, 31), (-15.6, 25), (-13.2, 18)]])
    front = wall(2 * W, PH, n, rng, prof=[(-22, 20), (-18, 14), (-13, 10), (-9.6, 7), (-9.3, 2), (5.6, 2), (5.9, 7), (12, 5.6), (17, 9), (22, 6)])
    right = wall(2 * W, PH, n, rng, prof=[(-22, 7), (-12, 5.6), (0, 5.6), (8, 9), (14, 6), (18, 10), (22, 14)], parity=1)
    parts += [place(back, "back", 0, W), place(left, "left", -W, 0), place(front, "front", 0, -W), place(right, "right", W, 0)]
    parts.append(_breast(ZF - 0.8, ZT, ZF, rng))
    # exterior flue: a shallow pilaster on the left face behind the hearth
    parts.append(U([_flue(PH, n, rng), box(-W - 2.0, -W + 0.3, BY0 + 0.4, BY1 - 0.4, PH - 0.3, PH + 3.0)]))
    # stair along the back wall, rising from the right (x = 20) to the upper floor at x = -6
    rise, run, yb = (ZT + SLAB - ZF) / 11, 2.6, W - T + 0.2
    for k in range(1, 11):
        x1 = 20.0 - run * (k - 1)
        x0, zt = x1 - run - 0.02, ZF + rise * k
        dp = {5: 5.0, 6: 3.4, 7: 0.0, 9: 5.6}.get(k, 7.6)
        if dp == 0:
            continue
        if k <= 5:
            st = box(x0, x1, yb - dp, yb, ZF - 0.8, zt)
            st = U([st, box(x0, x1 + 0.4, yb - dp - 0.4, yb, zt - 1.1, zt)])
        else:                                                   # corbelled treads, 45-degree soffit
            st = prism([(yb, zt), (yb - dp, zt), (yb - dp, zt - 1.5), (yb, zt - 1.5 - dp)], x0, x1)
        if k in (5, 6, 9):
            st = D(st, [halfspace_cut((x0 + 0.8, yb - dp + 0.4, zt), (-0.8, -1.0, 0.5), 20.0)])
        parts.append(st)
    parts += [block(x, y, z, s, rng) for x, y, z, s in ((5.5, 15.5, ZF + 0.8, 3.4), (2.2, 17.4, ZF + 1.0, 3.8), (3.2, 13.6, ZF + 0.5, 2.6),
                                                       (-0.6, 15.4, ZF + 0.5, 2.4))]
    # prop under the free corner of the upper floor
    parts += [box(2.4, 5.4, -12.5, -9.5, ZF - 0.8, ZT - LIP), box(1.6, 6.2, -13.3, -8.7, ZF - 0.8, ZF + 1.6),
              Manifold.batch_hull([box(2.4, 5.4, -12.5, -9.5, ZT - LIP - 3.2, ZT - LIP - 3.1), box(0.9, 6.9, -12.5, -9.5, ZT - LIP - 1.2, ZT - LIP)])]
    # fallen beams
    bw = 2.2
    parts += [beam((23.2, -4.5, PH + 0.9), (15.2, 21.4, 21.0), bw, rng), beam((-15.5, -23.6, PH + 1.0), (-1.0, -20.6, 6.4), bw, rng),
              beam((22.6, 5.0, 9.2), (9.5, 3.0, ZF + 0.8), bw, rng, broken=(True, True))]
    # camp in the front right corner: lean-to on two poles, bedroll, crate, fire
    pr = fdm_pick(0.8, 0.9)
    for x in (9.2, 18.6):
        parts.append(rod((x, -9.6, ZF - 0.8), (x, -9.6, ZF + 17.0), pr, 12))
        parts.append(Manifold.sphere(pr + 0.4, 12).translate((x, -9.6, ZF + 17.0)))
    ct = fdm_pick(1.0, 1.3)
    xs, ss = np.linspace(8.0, 19.7, 28), np.linspace(0, 18.3, 34)
    X, S = np.meshgrid(xs, ss, indexing="ij")
    sag = 0.9 * np.sin(math.pi * S / 18.3) * np.sin(math.pi * (X - 8.0) / 11.7) + 0.22 * np.sin(X * 1.7) * np.minimum(1, S / 5)
    top = hfield(xs, ss, ct - sag, -4.0) - hfield(xs, ss, -sag, -5.0)
    parts.append(top.rotate((52, 0, 0)).translate((0, -20.6, ZF + 2.6)))
    parts.append(box(9.0, 19.0, -21.6, -19.7, ZF, ZF + 3.4))                                      # stones weighing the cloth's foot
    mat = U([box(10.6, 17.4, -18.4, -13.2, ZF - 0.2, ZF + 0.9), cyl(0, 0, 0, 1.3, 5.2, config.seg(24)).rotate((-90, 0, 0)).translate((17.0, -18.4, ZF + 1.2))])
    parts.append(mat)
    parts += [_crate(18.0, -5.6, ZF, 12, 3.6), _campfire(12.6, -3.4, ZF, rng)]
    # rubble: a heap over the back right corner, a spill beside the front left stub
    parts.append(rubble(mound(23.0, 15.0, 5.5, 9.0, 4.2), (17.0, 25.2, 5.0, 25.0), rng, n=16))
    parts.append(rubble(mound(-21.0, -23.4, 8.0, 5.0, 2.6), (-25.0, -12.5, -25.0, -18.6), rng, n=9, size=(1.6, 2.8)))
    parts += _pebbles([(-14, -8), (-12, -14.5), (-6.5, 13), (14, 6), (17.6, 1.0), (-24.0, 12), (-3, 23.8), (24, -14), (10, 23.7), (24, -20)], rng)
    # once-grand porch: two column stumps and a fallen drum
    parts += [column_stump(-9.6, -22.9 + 0.2, PH, 11.0, 1.6, rng), column_stump(6.0, -22.7, PH, 5.0, 1.6, rng), drum(12.0, -23.2, PH, 1.6, 5.0, -4, rng)]
    # growth
    parts += [place(creeper([(5.0, 2.0), (4.2, 8), (6.2, 14), (4.6, 21), (6.5, 27)], rng), "back", 0, W),
              place(creeper([(4.2, 14), (1.6, 18), (1.2, 23)], rng), "back", 0, W),
              place(creeper([(17.6, 2.0), (16.6, 8), (18.6, 14)], rng), "left", -W, 0),
              place(creeper([(-18.0, 2.0), (-19, 9), (-17.4, 16), (-18.6, 23)], rng), "left", -W, 0)]
    parts += [tuft(x, y, PH, rng) for x, y in ((-23.6, -10), (-24, 18.5), (3.0, 24.0), (-14, 24), (24, 2), (2.4, -23.6), (21, -23.8))]
    parts += [tuft(x, y, ZF, rng, 2.2) for x, y in ((-6, -17), (-17.6, -17.6))]
    m = U(parts) ^ box(-H, H, -H, H, 0, 90)
    lift = [box(-W + T - 0.01, 9.5, -14.5, W - T + 0.01, ZT - LIP - 0.01, ZT + 5) - box(-W, BX + BD + 0.01, BY0 - 0.01, BY1 + 0.01, 0, 90)
            - box(-6.02, 30, W - T - 8.6, W, 0, 90)]
    return D(m, [box(-60, 60, -60, 60, ZT, 90) ^ box(-60, 10.2, -15.5, 60, 0, 90)] + lift)


def _house_upper(rng):
    zu = ZT + SLAB
    c = course()
    n = int(round(22.0 / c))
    parts = []
    # boards along x, ragged at the free edge and round the stair well; a string course under the walls
    ys = np.linspace(-14.0, W - T + 0.1, fdm_pick(12, 8))
    for ya, yb in zip(ys[:-1], ys[1:]):
        x1 = -6.3 if (ya + yb) / 2 > W - T - 8.4 else 8.0 + rng.uniform(-2.6, 0.6)
        parts.append(box(-W + 1, x1, ya, yb + 0.01, ZT, zu))
    g = fdm_pick(0.35, 0.55)
    cuts = [box(-W + T, 12, y - g / 2, y + g / 2, zu - 0.4, zu + 0.3) for y in ys[1:-1]]
    cuts += [box(x - g / 2, x + g / 2, ys[k], ys[k + 1], zu - 0.4, zu + 0.3) for k, x in zip(range(len(ys) - 1), rng.uniform(-13, 2, 11)) if not config.FDM or k % 2]
    parts = [D(U(parts), cuts)]
    parts += [box(-W - 0.5, -W + T, -14.0, W + 0.5, ZT, zu), box(-W - 0.5, 8.0, W - T, W + 0.5, ZT, zu)]
    # joists, the beam on the prop and the locating lips, all ending on one plane
    zj = ZT - LIP
    ix = iy = W - T - FIT
    for x, y1 in ((-13.6, iy), (-8.0, iy), (-2.4, 10.4), (6.0, 10.4)):
        parts.append(box(x - 1.0, x + 1.0, -14.0 - rng.uniform(0.2, 1.6), y1, zj, ZT + 0.1))
    parts += [box(-ix, 7.4, -12.2, -9.8, zj, ZT + 0.1), box(-ix, -ix + 1.6, -13.4, BY0 - 1.1, zj, ZT + 0.1),
              box(-ix, -ix + 1.6, BY1 + 1.1, iy, zj, ZT + 0.1), box(-ix, -6.4, iy - 1.6, iy, zj, ZT + 0.1)]
    # walls
    top = zu + n * c
    lb = 8.0 + W
    back = wall(lb, zu, n, rng, prof=[(-lb / 2, zu + 3), (-9, zu + 7), (-5, zu + 9), (-1, zu + 17), (3, zu + 19), (9, top), (15, top)], parity=1,
                ops=[dict(u=6.2, z0=zu + 4.6, w=6.2, h=12.0, arch=True), dict(u=-6.0, z0=zu + 4.6, w=6.2, h=12.0, arch=True)])
    ll = 14.0 + W
    left = wall(ll, zu, n, rng, prof=[(-18, top), (-12, top), (-9, zu + 18), (2, zu + 18), (6, zu + 13), (10, zu + 9), (15, zu + 5), (18, zu + 1)], parity=2,
                ops=[dict(u=9.6, z0=zu + 4.6, w=6.0, h=12.0, arch=True)])
    # beyond the broken windows the wall is gone down to the sill, so no jamb is left standing as a sliver
    back = D(back, [box(-60, -4.4, -9, 9, zu + 3.1, 200)])
    left = D(left, [box(8.6, 60, -9, 9, zu + 3.1, 200)])
    parts += [place(back, "back", 8.0 - lb / 2, W), place(left, "left", -W, W - ll / 2)]
    br = _breast(zu - 0.8, top + 3.0, zu, rng)
    stack = U([br, _flue(zu, n + 1, rng), box(-W - 1.0, BX + 0.2, BY0 + 1, BY1 - 1, ZT, top + 3.0)])
    flue = box(BX - 0.6, BX + BD - 1.2, BY0 + 3.0, BY1 - 3.0, top - 8.0, top + 9)
    stack = D(stack, [flue, halfspace_cut((BX, BY0 + 1.0, top + 1.6), (0.15, -0.45, 1.0), 40.0), halfspace_cut((BX + BD, BY1, top + 2.0), (0.7, 0.35, 1.0), 40.0)])
    parts.append(stack)
    # what the squatters left: a broken chest, a crate; rubble in the corner
    chest = U([box(-3.0, 3.0, -1.9, 1.9, 0, 3.0), (cyl(0, 0, 0, 1.9, 6.0, config.seg(24)).rotate((0, 90, 0)).translate((-3.0, 0, 0)) ^ box(-4, 4, -3, 3, 0, 3)).translate((0, 0, 2.99))])
    st = fdm_pick(0.35, 0.45)
    chest = U([chest] + [box(x - 0.6, x + 0.6, -1.9 - st, 0, -0.0, 3.4) for x in (-1.9, 1.9)] + [box(-0.7, 0.7, -1.9 - 2 * st, 0, 2.0, 3.6)])
    parts.append(chest.rotate((0, 0, -90)).rotate((0, 0, 180)).rotate((0, 0, 82)).translate((-14.2, 15.8, zu - 0.05)))
    parts += [block(x, y, zu + 0.5, s, rng) for x, y, s in ((-17.4, -6.0, 2.4), (-15.4, -9.8, 1.8), (-18.0, -11.2, 2.8), (-9.0, 17.4, 2.4), (6.4, W - 1.2, 2.0))]
    parts += [place(creeper([(-13.6, zu - 1.0), (-12.4, zu + 2.0)], rng) ^ box(-60, 60, -9, 9, ZT + 0.1, 200), "back", 8.0 - lb / 2, W),
              place(creeper([(-14.0, zu - 1.0), (-13.2, zu + 6), (-15.0, zu + 12), (-13.0, zu + 18)], rng) ^ box(-60, 60, -9, 9, ZT + 0.1, 200), "left", -W, W - ll / 2),
              tuft(-W + 1.2, W - 1.2, top, rng, 2.0)]
    m = U(parts) ^ box(-H, H, -H, H, 0, 120)
    pp = [(-W, rng.uniform(-10, 20), rng.uniform(zu + 1, zu + 12)) for _ in range(10)]
    return D(m, pits_spalls(pp, [], rng))


def broken_house(seed=2620):
    rng = np.random.default_rng(seed)
    return {"base": _house_base(rng), "upper": _house_upper(rng)}


broken_house.open_view = (("upper",),)

# ------------------------------------------------------------------ Burned-Out Shop
SW, SD, SY = 22.0, 20.0, 2.4        # half width, half depth, centre in y (outer faces)
SYF, SYB = SY - SD, SY + SD         # front and back outer faces
HX, HY = -12.4, 13.0                # cellar hatch centre


def _jar(x, y, z, r, h, broken, rng):
    s = config.seg(24)
    m = U([cyl(x, y, z - 0.1, r * 0.8, h * 0.6, s, r2=r), cyl(x, y, z + h * 0.6 - 0.11, r, h * 0.3, s, r2=r * 0.6), cyl(x, y, z + h * 0.85, r * 0.75, h * 0.2, s)])
    if broken and not config.FDM:
        a = rng.uniform(0, 2 * math.pi)
        m = D(m, [halfspace_cut((x, y, z + h * 0.45), (math.cos(a) * 0.7, math.sin(a) * 0.7, 1.0), 20.0)])
    return m


def _sign():
    """Hanging sign over the street: iron bracket out of the front wall, board in the YZ plane on two
    hangers, a bottle in relief on both sides, one corner burned away."""
    x, z, y0 = -2.0, 34.2, SYF + 0.3
    r = fdm_pick(0.6, 0.8)
    yc = SYF - 3.9
    p = fdm_pick(0.4, 0.5)
    parts = [rod((x, y0, z), (x, SYF - 7.0, z), r, 12), Manifold.sphere(r + 0.3, 12).translate((x, SYF - 7.0, z)),
             rod((x, y0, z - 4.4), (x, SYF - 3.6, z), r, 12), box(x - 1.2, x + 1.2, SYF - 0.7, SYF + 0.3, z - 6.0, z + 1.6)]
    parts += [rod((x, yc + d, z), (x, yc + d, z - 3.6), r, 12) for d in (-1.9, 1.9)]
    bt = fdm_pick(0.6, 0.7)
    board = box(x - bt, x + bt, yc - 2.9, yc + 2.9, z - 10.2, z - 2.8)
    bottle = [(-1.5, 0), (1.5, 0), (1.5, 2.6), (0.6, 3.6), (0.6, 5.2), (-0.6, 5.2), (-0.6, 3.6), (-1.5, 2.6)]
    board = U([board, prism([(yc + a, z - 9.4 + b) for a, b in bottle], x - bt - p, x + bt + p)])
    board = D(board, [halfspace_cut((x, yc - 1.8, z - 9.6), (0, -1.0, -0.9), 20.0)])
    return U(parts + [board])


def _shop_base(rng):
    c = course()
    n = int(round(STOREY / c))
    zf = ZF
    parts = [paving_plate(H, H, rng), flags(-SW + 1, SW - 1, SYF + 1, SYB - 1, PH - 0.5, zf, rng, 5.8, cracks=0.35)]
    door = dict(u=-12.0, z0=zf, w=15.0, h=30.0, door=True)
    show = dict(u=9.0, z0=13.0, w=15.0, h=14.6)
    front = wall(2 * SW, PH, n, rng, prof=[(-22, ZT), (13.5, ZT), (14.5, 34), (18, 31), (22, 24)], ops=[door, show],
                 cracks=[[(1.2, 28), (-0.4, 31), (0.6, 34.5), (-1.0, 38)], [(2.6, 12), (0.2, 8.6), (1.2, 5.4), (-1.0, 2)],
                         [(16.0, 12), (18.4, 9), (17.2, 5), (19.4, 2)]])
    back = wall(2 * SW, PH, n, rng, prof=[(-22, ZT), (22, ZT)], parity=1, ops=[dict(u=3.0, z0=14.0, w=6.6, h=13.0, arch=True)],
                cracks=[[(3.4, 38), (4.6, 34), (2.8, 29)], [(-12, 38), (-10.6, 30), (-13, 24), (-11.4, 16)]])
    left = wall(2 * SD, PH, n, rng, prof=[(-20, ZT), (-15, ZT), (-10, 33), (-3, 27), (5, 26), (10, 30), (15, ZT), (20, ZT)], parity=2,
                ops=[dict(u=8.6, z0=13.0, w=6.0, h=11.0, arch=True)], cracks=[[(-4, 27), (-5.4, 21), (-3, 15), (-4.4, 8)]])
    ng = n + int(round(14.4 / c))
    right = wall(2 * SD, PH, ng, rng, prof=[(-20, 24), (-15, 28), (-11, 33), (-7, 41), (-3, 50), (1, 53), (6, 50), (12, 44), (17, 39.5), (20, ZT)], parity=1,
                 ops=[dict(u=2.0, z0=36.5, w=5.0, h=8.0, arch=True), dict(u=-8.0, z0=13.0, w=6.0, h=12.0, arch=True)],
                 cracks=[[(9.4, 45), (10.8, 40), (8.8, 33), (10.6, 27), (9.2, 20)]])
    parts += [place(front, "front", 0, SYF), place(back, "back", 0, SYB), place(left, "left", -SW, SY), place(right, "right", SW, SY)]
    # shop window: stall sill, and boards nailed across, charred through on one side
    parts.append(box(0.0, 18.0, SYF - 1.8, SYF + 0.3, 11.2, 13.0))
    bw = fdm_pick(0.9, 1.1)
    for z, xa, xb, a in ((16.2, 0.6, 17.4, 4), (21.6, 0.6, 9.6, -7), (24.6, 6.4, 17.6, 9)):
        L = xb - xa
        bd = box(-L / 2, L / 2, -bw, 0.3, -1.25, 1.25)
        bd = D(bd, [halfspace_cut((s * L / 2 - s * 0.7, 0, 0), (s, 0, q), 20.0) for s, q in ((-1, 0.4), (1, -0.6))])
        parts.append(bd.rotate((0, -a, 0)).translate(((xa + xb) / 2, SYF - 0.55, z)))
    parts.append(_sign())
    # door jamb hinge stubs and the burned door lying inside the entrance
    dl = D(box(-5.6, 5.6, -9.4, 9.4, -0.5, 1.2), [box(x - fdm_pick(0.18, 0.28), x + fdm_pick(0.18, 0.28), -10, 10, 0.75, 2) for x in np.arange(-3.4, 4.0, 2.25)]
           + [halfspace_cut((3.0, 8.0, 0), (1.0, 0.8, 0.2), 30.0), Manifold.sphere(2.4, 20).translate((-5.4, 1.5, 0.6))])
    dl = U([dl] + [box(-5.0, 4.4, y - 0.8, y + 0.8, 0.5, 1.6) for y in (-6.4, 5.4)])
    parts.append(dl.rotate((0, 0, 7)).translate((-12.0, -4.2, zf - 0.1)))
    # shelves on the back wall, right half: uprights, two boards, one hanging broken, jars
    yb = SYB - T + 0.1
    yf = yb - 4.4
    ut, bt = fdm_pick(1.2, 1.6), fdm_pick(1.0, 1.6)
    for x, h in ((3.0, 24.0), (11.0, 19.0), (18.4, 26.0)):
        up = box(x - ut / 2, x + ut / 2, yf, yb, zf - 0.8, zf + h)
        parts.append(D(up, [halfspace_cut((x, yf + 1.0, zf + h - 1.0), (0.3, -1.0, 1.0), 20.0)]))
    parts += [box(3.0, 18.4, yf, yb, zf + 6.0, zf + 6.0 + bt), box(11.0, 18.4, yf, yb, zf + 13.4, zf + 13.4 + bt), box(3.0, 7.4, yf, yb, zf + 13.4, zf + 13.4 + bt)]
    parts.append(beam((6.0, yf + 1.9, zf + 14.0), (10.6, yf + 1.9, zf + 7.0), 3.6, rng, broken=(True, True), h=bt))
    for x, z, r, h, br in ((5.2, 7.0, 1.4, 4.0, 0), (8.6, 7.0, 1.2, 3.0, 1), (13.0, 7.0, 1.5, 4.4, 0), (16.2, 7.0, 1.2, 3.4, 0), (13.2, 14.4, 1.2, 3.6, 1), (16.0, 14.4, 1.4, 4.2, 0),
                           (4.9, 14.4, 1.2, 3.4, 0)):
        parts.append(_jar(x, yf + 2.2, zf + z + bt - 1.0, r, h, br, rng))
    # counter with a burned bite
    ct = U([box(4.6, 8.8, -11.0, 8.0, zf - 0.8, zf + 9.0), box(4.0, 9.4, -11.6, 8.6, zf + 9.0, zf + 10.4), box(4.2, 9.2, -11.4, 8.4, zf - 0.8, zf + 1.3)])
    g = fdm_pick(0.18, 0.28)
    ct = D(ct, [box(4.4 if s < 0 else 8.8 - 0.35, 4.6 + 0.35 if s < 0 else 9.0, y - g, y + g, zf + 1.3, zf + 9.0) for s in (-1, 1) for y in np.arange(-8.6, 8.0, fdm_pick(2.4, 4.0))]
           + [Manifold.sphere(1.0, 24).scale((4.2, 3.6, 4.6)).translate((4.0, 1.4, zf + 10.6)),
              Manifold.sphere(2.0, 20).translate((9.6, 8.6, zf + 10.0))])
    parts += [ct, _jar(6.6, -8.4, zf + 10.4, 1.3, 3.4, 0, rng), _jar(7.4, 5.6, zf + 10.4, 1.2, 3.0, 1, rng)]
    # behind the counter: barrel stubs, crate, fallen rafter; ash drifts and debris
    parts += [_barrel(16.6, -11.6, zf, 2.4, 6.0, True, rng), _barrel(13.0, -13.6, zf, 2.0, 5.0), _crate(16.8, 2.0, zf, 20, 4.2),
              beam((17.8, 10.4, zf + 0.9), (10.6, -9.4, zf + 11.2), 2.0, rng, broken=(True, True), char=True),
              beam((-18.0, -13.4, zf + 0.8), (-19.0, 4.0, 15.0), 2.0, rng, broken=(True, True), char=True)]
    parts.append(rubble(mound(13.8, -5.5, 3.6, 5.0, 1.5), (9.6, 18.0, -11.0, 0.0), rng, n=6, size=(1.3, 2.0), z=zf, rough=0.15))
    parts.append(rubble(mound(-1.0, 17.0, 5.0, 4.0, 1.8), (-4.6, 3.6, 12.0, 20.0), rng, n=7, size=(1.3, 2.2), z=zf, rough=0.15))
    # cellar hatch: kerb, plank leaf with straps and a ring, under the ash heap
    hs = 5.0
    kerb = box(HX - hs, HX + hs, HY - hs, HY + hs, zf - 0.7, zf + 0.7)
    kerb = D(kerb, [box(HX - hs + 1.2, HX + hs - 1.2, HY - hs + 1.2, HY + hs - 1.2, zf + 0.1, zf + 2)]
             + [box(x - g, x + g, HY - hs + 1.2, HY + hs - 1.2, zf - 0.3, zf + 1) for x in np.arange(HX - 2.0, HX + 2.5, 2.0) if not config.FDM])
    ring = D(cyl(0, 0, 0, fdm_pick(1.5, 1.8), 0.9, config.seg(32)), [cyl(0, 0, -1, fdm_pick(0.7, 0.6), 3, config.seg(24))]).translate((HX + 1.0, HY - 1.4, zf))
    parts += [kerb, ring] + [box(HX - 3.8, HX + 3.8, y - 0.6, y + 0.6, zf - 0.1, zf + 0.6) for y in (HY + 2.4,)]
    # street side: rubble under the broken corner, weeds, a creeper on the back
    parts.append(rubble(mound(21.4, -20.4, 7.0, 5.5, 3.6), (13.0, 25.2, -25.2, -17.4), rng, n=fdm_pick(11, 8), size=(2.0, 3.2)))
    parts.append(rubble(mound(-24.4, 2.0, 3.2, 8.0, 2.4), (-25.2, -21.8, -7.0, 10.0), rng, n=fdm_pick(6, 3), size=(1.6, 2.4)))
    parts += _pebbles([(-20, -23), (4.0, -21.6), (9.0, -23.4), (24.0, 6), (24, 15), (-6, 24.2), (12, 24.2), (-16.0, -20.4)], rng, (1.2, 2.0))
    parts += [place(creeper([(-16.0, 2.0), (-17, 8), (-15, 14), (-17, 20), (-15.6, 26)], rng), "back", 0, SYB),
              place(creeper([(12.6, 2.0), (13.6, 8), (12.0, 14)], rng), "right", SW, SY)]
    parts += [tuft(x, y, PH, rng) for x, y in ((-23.8, -14), (2.0, 24.0), (24, -3), (-8, -23.6), (24, 21))]
    m = U(parts) ^ box(-H, H, -H, H, 0, 90)
    pp = [(rng.uniform(-3, 18), SYF - 0.1, rng.uniform(29, 36)) for _ in range(8)]
    return D(m, pits_spalls(pp, [(-19.4, SYF, 34.4), (-4.6, SYF, 12.0), (1.4, SYF, 27.4)], rng))


def _shop_ash(rng):
    """Lift-off ash heap: a flat-bottomed drift with charred timber ends and nails, hollowed to clear the
    hatch kerb and ring."""
    zf = ZF
    x0, x1, y0, y1 = HX - 6.9, HX + 7.2, HY - 7.4, HY + 6.7
    st = 1.2 if config.QUALITY == "draft" else 0.45
    xs, ys = np.linspace(x0, x1, int((x1 - x0) / st) + 1), np.linspace(y0, y1, int((y1 - y0) / st) + 1)
    X, Y = np.meshgrid(xs, ys, indexing="ij")
    q = ((X - HX) / 7.6) ** 4 + ((Y - HY) / 7.6) ** 4
    Z = 1.4 + 4.0 * np.clip(1 - q, 0, 1) ** 0.7 * (0.75 + 0.25 * np.sin(X * 0.55 + 1.0) * np.cos(Y * 0.6)) + 0.22 * np.sin(X * 2.1 + np.sin(Y)) * np.sin(Y * 1.9)
    m = hfield(xs, ys, zf + np.maximum(Z, 1.0), zf)
    outline = cyl(0, 0, zf, 1.0, 20, config.seg(64)).scale((8.6, 8.6, 1.0)).translate((HX, HY, 0))
    m = m ^ outline
    parts = [m, beam((HX - 4.5, HY - 3.0, zf + 2.6), (HX + 3.6, HY + 2.4, zf + 7.6), 1.8, rng, broken=(True, True)),
             beam((HX + 4.0, HY - 3.4, zf + 2.4), (HX - 2.0, HY + 4.0, zf + 6.6), 1.7, rng, broken=(True, True))]
    parts += [block(HX + a, HY + b, zf + 3.6, s, rng) for a, b, s in ((-3.0, 3.4, 1.8), (3.8, 1.6, 1.6), (0.6, -4.2, 2.0), (-4.6, -0.6, 1.5))]
    return D(U(parts) ^ box(x0, x1, y0, y1, zf, 60), [box(HX - 5.4, HX + 5.4, HY - 5.4, HY + 5.4, zf - 1, zf + 1.3)])


def _shop_roof(rng):
    """Charred roof frame, 45 degrees, standing on its ties and lips (one plane)."""
    w = fdm_pick(2.2, 2.6)
    zl = ZT - LIP + 0.4
    yi0, yi1 = SYF + T + FIT + 0.5, SYB - T - FIT - 0.5                       # inner lip faces (clear of the opening frames)
    xa, xb = -SW + T + FIT + 0.5, SW - T - FIT - 0.9
    run = SD - 1.2                                                    # plate centre to the ridge, horizontally
    ze = ZT + 1.2
    zr = ze + run
    front, back = SY - run, SY + run
    parts = []
    # wall plates with their lips
    parts += [box(-SW + 0.6, 12.4, SYF + 0.3, yi0 + 1.8, ZT, ZT + w), box(xa, 12.4, yi0, yi0 + 1.8, zl, ZT + w),
              box(-SW + 0.6, xb, yi1 - 1.8, SYB - 0.3, ZT, ZT + w), box(xa, xb, yi1 - 1.8, yi1, zl, ZT + w)]
    xs = (xa + w / 2, -6.6, 5.6, xb - w / 2)
    for i, x in enumerate(xs):
        y0 = yi0 if i < 3 else -3.0
        tie = box(x - w / 2, x + w / 2, y0, yi1, zl, ZT + 0.6)
        if i == 3 and not config.FDM:
            tie = D(tie, [halfspace_cut((x, -2.0, ZT - 1), (0.3, -1.0, 0.2), 20.0)])
        parts.append(tie)
        # rafters
        parts.append(beam((x, back + 1.4, ze - 1.4), (x, SY, zr), w, rng, broken=(False, False), char=True))
        if i in (0, 2):
            parts.append(beam((x, front - 1.4, ze - 1.4), (x, SY, zr), w, rng, broken=(False, False), char=True))
        elif i == 1:
            parts.append(beam((x, front - 1.4, ze - 1.4), (x, front + 8.6, ze + 8.6), w, rng, broken=(False, True), char=True))
        if i in (0, 2):
            parts.append(box(x - w / 2, x + w / 2, SY - w / 2, SY + w / 2, zl, zr))            # king post
        elif i == 3:
            parts.append(box(x - w / 2, x + w / 2, SY + 4.0, SY + 4.0 + w, zl, zr - 5.0))        # queen post
        else:
            parts.append(box(x - w / 2, x + w / 2, SY + 3.0, SY + 3.0 + w, zl, zr - 4.0))
    # treenail heads at the joints of ties, posts and rafters
    for i, x in enumerate(xs):
        for y in ((yi0 + 2.6, SY, yi1 - 2.6) if i in (0, 2) else (yi1 - 2.6,)):
            parts.append(cyl(0, 0, 0, 0.7, w + 0.9, config.seg(28)).rotate((0, 90, 0)).translate((x - w / 2 - 0.45, y, ZT - 0.9)))
    parts.append(beam((xa, SY, zr - 0.2), (xb, SY, zr - 0.2), w, rng, broken=(False, False), char=True))    # ridge
    pf = run * 0.48
    parts += [beam((xa, back - pf, ze + pf), (xb, back - pf, ze + pf), 1.8, rng, broken=(False, False), char=True),
              beam((xa, front + pf, ze + pf), (-1.2, front + pf - 0.6, ze + pf - 0.6), 1.8, rng, broken=(False, True), char=True)]

    def slope(rows, back_side):
        """Boards / slates lying on the rafters: rows of (s0, x0, x1), overlapping up the slope."""
        out = []
        t = fdm_pick(1.0, 2.0)
        for s0, a, b in rows:
            m = box(a, b, s0, s0 + 4.0, w / 2 - 0.35, w / 2 + t)
            m = U([m, box(a, b, s0, s0 + 1.4, w / 2, w / 2 + t + 0.5)])
            js = [box(x - fdm_pick(0.18, 0.28), x + fdm_pick(0.18, 0.28), s0 - 1, s0 + 5, w / 2 + t - 0.35, 9) for x in np.arange(a + rng.uniform(2.2, 3.0), b - 2.2, fdm_pick(2.7, 4.0)) if min(abs(x - xa), abs(x - xb)) > 1.3]
            out.append(D(m, js + [halfspace_cut((e, s0 + 2.0, 0), (sg, rng.uniform(-0.6, 0.6) * fdm_pick(1.0, 0.4), 0), 60.0) for e, sg in ((a + 0.7, -1), (b - 0.7, 1))]))
        g = (U(out) ^ box(xa, xb, -9, 60, -9, 9)).rotate((45, 0, 0)).translate((0, front, ze))
        return g.mirror((0, 1, 0)).translate((0, 2 * SY, 0)) if back_side else g
    parts.append(slope([(0.4, xa - 2.0, -4.0), (4.0, xa - 2.0, -5.6), (7.6, xa - 2.0, -8.8)], False))
    parts.append(slope([(0.4, -3.6, xb + 2.0), (4.0, 0.0, xb + 2.0), (7.6, 3.0, 16.6), (11.2, 4.0, 13.0), (14.8, xa - 2.0, -13.0), (18.4, xa - 2.0, -14.5)], True))
    m = U(parts)
    # trim the tails square to the wall tops, clear the walls
    trim = [box(-60, 60, SYF - 9, yi0, 0, ZT), box(-60, 60, yi1, SYB + 9, 0, ZT), box(-60, xa, -60, 60, 0, ZT), box(-60, 60, -60, 60, 0, zl)]
    return D(m, trim) ^ box(-H, xb, SYF - 3.6, 25.0, 0, 90)


def burned_shop(seed=2621):
    rng = np.random.default_rng(seed)
    return {"base": _shop_base(rng), "ash": _shop_ash(rng), "roof": _shop_roof(rng)}


burned_shop.open_view = (("roof",), ("roof", "ash"))


# ------------------------------------------------------------------ Shattered Tower
RT = 17.4                           # outer radius
RI = RT - T
TX, TY = -7.4, 7.4                  # tower axis
BA = -45.0                          # direction of the breach (front right)


def _tower_heights():
    """(ground-floor top, wall top of the base) on whole courses for the print target."""
    c = course()
    return PH + 2 * c, PH + c * fdm_pick(12, 10)


def _t_prof(pts):
    """Profile over |angle from the breach| -> list of (angle, z) over BA .. BA + 360."""
    a = [(BA + p, z) for p, z in pts]
    return a + [(BA + 360 - p, z) for p, z in pts]


def _slit(ang, z, h=9.0):
    """Arrow loop at angle ang: cutter (splayed inward) and dressed surround."""
    sw = fdm_pick(1.4, 1.6)
    cross = Manifold() if config.FDM else box(RI - 2, RT + 3, -2.0, 2.0, z + h * 0.45, z + h * 0.45 + sw)    # FDM: plain slit
    cut = U([box(RI - 2, RT + 3, -sw / 2, sw / 2, z, z + h), cross,
             Manifold.batch_hull([box(RI - 2, RI - 1.9, -2.6, 2.6, z - 0.6, z + h + 0.6), box(RT - 1.2, RT - 1.1, -sw / 2, sw / 2, z, z + h)])])
    sur = sector(RT - 0.5, RT + 0.55, -9.5, 9.5, z - 1.8, z + h + 1.8)
    clr = sector(RI - 1, RT + 2, -12.6, 12.6, z - 2.4, z + h + 2.4)
    return [m.rotate((0, 0, ang)) for m in (cut, sur, clr)]


def _tower_base(rng):
    c = course()
    zg, zt = _tower_heights()
    n = fdm_pick(12, 10)
    at = lambda m: m.translate((TX, TY, 0))
    # wall, with an arrow loop and a blocked doorway at the back left
    ad = 135.0
    slits = [_slit(74.0, zg + 14.0), _slit(200.0, zg + 13.0)]
    dw, dh = 11.0, 24.0
    niche = prism([(a, zg - 2.0 + b) for a, b in _arch_poly(dw, dh)], RT - 1.1, RT + 4)
    frame = D(prism([(a, zg - 2.0 + b) for a, b in _arch_poly(dw + 3.6, dh + 1.8)], RI + 0.6, RT + 0.6), [niche])
    dclr = prism([(a, zg - 3.0 + b) for a, b in _arch_poly(dw + 4.6, dh + 3.4)], RT - 1.2, RT + 4)
    w = round_wall(RT, PH, n, rng, prof=_t_prof([(0, zg), (50, zg), (56, zg + 5), (62, zg + 12), (68, zg + 21), (74, zt - 4), (79, zt), (180, zt)]), a0=BA, a1=BA + 360,
                   clear=[s[2] for s in slits] + [dclr.rotate((0, 0, ad))], cuts=[s[0] for s in slits])
    tw = [w, D(U([s[1] for s in slits]), [s[0] for s in slits])]
    infill = ashlar_texture(dw + 2, zg - 2.0, zg - 2.0 + dh, rng, quoins=False, drafted=False, course=(2.6, 3.4), length=(3.0, 5.0))
    infill = infill.rotate((0, 0, 90)).translate((RT - 1.1, 0, 0)) ^ prism([(a, zg - 2.0 + b) for a, b in _arch_poly(dw, dh)], 0, RT + 1)
    tw = [D(U(tw), [niche.rotate((0, 0, ad))]), U([frame, infill]).rotate((0, 0, ad))]
    # doorstep and threshold
    tw.append(U([box(RT - 1, RT + 3.4, -5.4, 5.4, PH - 0.3, PH + 2.6), box(RT - 1, RT + 1.6, -6.0, 6.0, PH - 0.3, zg - 2.0)]).rotate((0, 0, ad)))
    # raised ground floor
    tw.append(flags(-RT, RT, -RT, RT, PH - 0.5, zg, rng, 5.8, cracks=0.35) ^ cyl(0, 0, 0, RT - 0.4, 60, config.seg(96)))
    # spiral stair, counter-clockwise from the right jamb
    n_st, rise, da, a0 = 12, (zt + SLAB - zg) / 12, 17.6, 24.0
    for k in range(1, n_st):
        aa, ab, z1 = a0 + da * (k - 1), a0 + da * k + 1.2, zg + rise * k
        ri = {5: 11.0, 8: 11.6}.get(k, 9.4)
        if k <= 3:
            s = sector(ri, RI + 0.2, aa, ab, zg - 0.8, z1)
        else:
            dp = RI - ri
            s = Manifold.batch_hull([sector(ri, RI + 0.2, aa, ab, z1 - 1.5, z1), sector(RI - 0.4, RI + 0.2, aa, ab, z1 - 1.5 - dp, z1)])
        if k in (5, 8, 10):
            am = math.radians(ab - 2.0)
            s = D(s, [halfspace_cut(((ri + 0.9) * math.cos(am), (ri + 0.9) * math.sin(am), z1), (-math.cos(am), -math.sin(am), 0.5), 20.0)])
        tw.append(s)
    # inside: a barrel and arrows' chest against the left wall, stones at the jambs
    tw += [_barrel(11.6 * math.cos(math.radians(236)), 11.6 * math.sin(math.radians(236)), zg, 2.2, 5.6),
           _crate(11.6 * math.cos(math.radians(212)), 11.6 * math.sin(math.radians(212)), zg, 32, 3.8)]
    for a, r, s in ((8, 16.4, 3.4), (2, 13.6, 2.4), (-97, 16.4, 3.6), (-101, 13.4, 2.6), (12, 13.6, 2.0), (-94, 14.6, 2.0)):
        tw.append(block(r * math.cos(math.radians(a)), r * math.sin(math.radians(a)), zg + 0.8, s, rng))
    tw.append(D(creeper([(0.0, PH), (1.2, PH + 7), (-0.8, PH + 14), (1.6, PH + 21), (0.4, PH + 28)], rng, R=RT), []).rotate((0, 0, 90 + 100)))
    tw.append(creeper([(0.0, PH), (-1.4, PH + 6), (0.6, PH + 12), (-0.6, PH + 18)], rng, R=RT).rotate((0, 0, 90 + 168)))
    parts = [paving_plate(H, H, rng), at(U(tw))]

    # rubble slope from the front right corner up to the breach, with a level resting place on it
    hz = zg - PH

    def slope(x, y):
        dx, dy = x - TX, y - TY
        r = math.hypot(dx, dy)
        f = abs((math.degrees(math.atan2(dy, dx)) - BA + 180) % 360 - 180)
        if r < RT - 1.5:
            return -1.0
        t = np.clip((r - RT) / 25.0, 0, 1)
        side = np.clip((58.0 - f * (0.72 + 0.28 * RT / r) - 3.0) / 14.0, 0, 1)
        fade = np.clip(max((x - 1.6) / 6.0, (y + 11.5) / 3.0), 0, 1)              # runs out beside the fallen section
        return hz * (1 - t) ** 0.85 * side ** 0.8 * fade - 0.05
    ux, uy = math.cos(math.radians(BA)), math.sin(math.radians(BA))
    pads = [(TX + ux * 24.6, TY + uy * 24.6, 4.4, hz * 0.62)]
    st = rubble(slope, (-14.0, 25.2, -25.2, 14.0), rng, n=46, spots=pads, size=(1.8, 3.8),
                keep=[cyl(TX, TY, 0, RT - 1.2, 60, config.seg(64)), cyl(TX + ux * 12, TY + uy * 12, zg, 9.4, 40, config.seg(48))])
    parts.append(D(st, [box(-26, 1.6, -26, -10.6, 0, 60)]))
    parts += [beam((23.4, 1.0, PH + 0.7), (8.7, 14.6, 17.0), 2.2, rng)]
    parts += _pebbles([(-23.6, 23.6), (12.6, 22), (18.6, 17), (23, 22.4), (15.6, 12.5), (-23.6, -8.0), (-6, 25.0)], rng)
    parts += [drum(17.4, 20.4, PH, 1.7, 5.0, 62, rng), column_stump(21.8, 14.6, PH, 7.0, 1.6, rng)]
    parts += [tuft(x, y, PH, rng) for x, y in ((-24, 17), (13, 24), (23.8, 6.4), (-23.8, -5.0), (-15.0, 24.2))]
    m = U(parts) ^ box(-H, H, -H, H, 0, 120)
    return D(m, [sector(0.01, RT + 1.2, BA + 78, BA + 282, zt, 120).translate((TX, TY, 0))])


def _tower_upper(rng):
    c = course()
    zg, zt = _tower_heights()
    zu = zt + SLAB
    n = int(round(21.6 / c))
    top = zu + n * c
    a0, a1 = BA + 79.0, BA + 281.0
    slits = [_slit(100.0, zu + 5.0), _slit(172.0, zu + 4.0)]
    pr = [(79, zu + 1), (88, zu + 6), (96, zu + 10), (106, zu + 13), (118, zu + 18), (130, top), (180, top)]
    w = round_wall(RT, zu, n, rng, prof=[(BA + p, z) for p, z in pr] + [(BA + 215, zu + 19), (BA + 236, zu + 18), (BA + 248, zu + 13), (BA + 264, zu + 7), (BA + 281, zu + 2)],
                   a0=a0, a1=a1, block=fdm_pick(7.4, 14.0), clear=[s[2] for s in slits], cuts=[s[0] for s in slits])
    parts = [w, D(U([s[1] for s in slits]), [s[0] for s in slits]), sector(RI - 0.4, RT + 0.6, a0, a1, zt, zu)]
    # floor: boards parallel to the break, ragged toward the breach, open over the stair
    ux, uy = math.cos(math.radians(BA)), math.sin(math.radians(BA))
    rot = lambda m: m.rotate((0, 0, BA))                    # local x = toward the breach
    disc = cyl(0, 0, zt, RI + 0.2, SLAB, config.seg(96))
    bs = np.linspace(-RI, RI, fdm_pick(12, 7))
    g = fdm_pick(0.35, 0.55)
    ends = 4.6 + rng.uniform(-2.2, 1.0, 11)
    boards = U([box(-20, e, ya, yb + 0.01, zt, zu) for e, ya, yb in zip(ends, bs[:-1], bs[1:])])
    boards = D(boards, [box(-20, 20, y - g / 2, y + g / 2, zu - 0.4, zu + 1) for y in bs[1:-1]]
               + [box(x - g / 2, x + g / 2, bs[k], bs[k + 1], zu - 0.4, zu + 1) for k, x in zip(range(len(bs) - 1), rng.uniform(-11, 0, 11)) if not config.FDM])
    well = sector(8.8, RI + 0.5, 140.0, 219.0, zt - 9, zu + 9)
    zj = zt - LIP
    joists = [box(y0, 20, -1.0, 1.0, zj, zt + 0.1).rotate((0, 0, 90)).translate((x, 0, 0)) for x, y0 in ((-6.8, -3.0), (-2.4, -20), (2.0, -20))]
    tail = box(-7.0, 0.0, -1.0, 1.0, zj, zt + 0.1)
    inner = cyl(0, 0, zj - 1, RI - FIT, 20, config.seg(96))
    fl = U([rot(boards) ^ disc, U([rot(U(joists + [tail])) ^ inner, sector(RI - FIT - 1.6, RI - FIT, a0 + 2, 114.0, zj, zt + 0.1)])])
    stairs = sector(8.8, RI + 0.5, 116.0, 225.0, zj - 1, zt)
    parts.append(D(fl, [well, stairs]))
    # on the floor: a fallen beam, stones, a rack stub; growth outside
    parts += [_crate(9.6 * math.cos(math.radians(112)), 9.6 * math.sin(math.radians(112)), zu, 20, 3.6),
              block(-3.0, 7.0, zu + 0.6, 2.2, rng), block(6.4, 9.4, zu + 0.6, 2.6, rng), block(-6.5, -9.2, zu + 0.6, 2.2, rng)]
    parts.append(creeper([(0.0, zt + 0.5), (1.4, zu + 5), (-0.4, zu + 10), (1.0, zu + 15)], rng, R=RT).rotate((0, 0, 90 + 140)) ^ box(-60, 60, -60, 60, zt + 0.1, 200))
    m = U(parts).translate((TX, TY, 0))
    return m ^ box(-H, H, -H, H, 0, 140)


def _tower_fallen(rng):
    """Battlemented section of the tower top lying on its broken edges, packed with rubble inside, the
    merlons toward the front."""
    c = course()
    n = 2
    ha = 44.0
    L = fdm_pick(n * c + 6.2, 13.7)
    w = round_wall(RT, 0, n, rng, a0=90 - ha, a1=90 + ha)
    band = sector(RI - 0.2, RT + 0.8, 90 - ha, 90 + ha, n * c - 0.01, n * c + 1.4)
    pz = n * c + 1.39
    mer = [sector(RI + 0.4, RT, 90 - ha, 90 + ha, pz, pz + 1.6)]
    for a in (-17, 6, 29):
        mer.append(sector(RI + 0.4, RT, 90 + a - 7.2, 90 + a + 7.2, pz + 1.5, L))
    brk = [halfspace_cut((RT * math.cos(math.radians(90 - 41)), RT * math.sin(math.radians(90 - 41)), L - 4.6), (1.0, 0.0, 0.45), 30.0)]
    shell = D(U([w, band] + mer), brk)
    fill = [sector(3.0, RI + 0.3, 90 - ha + 3, 90 + ha - 3, 1.4, L - 5.0)]
    if config.FDM:                                               # plain packing, radial joints instead of tumbled stones
        fill = [D(fill[0], [box(0, 40, -0.3, 0.3, z0, z0 + 1.0).rotate((0, 0, 90 + a)) for a in (-27, -9, 9, 27) for z0 in (0.9, L - 5.5)])]
    for z in () if config.FDM else (1.4, L - 5.0):
        for a in np.linspace(-32, 32, 8):
            r = 13.4 + rng.uniform(-0.5, 0.3)
            fill.append(block(r * math.cos(math.radians(90 + a)), r * math.sin(math.radians(90 + a)), z, rng.uniform(2.4, 3.2), rng))
    m = U([shell] + fill)
    m = m.rotate((90, 0, 0))                                     # radius up, tower axis along -Y
    lev = RI * math.cos(math.radians(ha)) + 0.3
    m = m.translate((-11.8, -11.4, PH - lev))
    return m ^ box(-25.2, 1.4, -25.2, -10.9, PH, 60)


def ruined_tower(seed=2622):
    rng = np.random.default_rng(seed)
    return {"base": _tower_base(rng), "upper": _tower_upper(rng), "fallen": _tower_fallen(rng)}


ruined_tower.open_view = (("upper",), ("upper", "fallen"))


RUIN_HOUSES = {
    "ruin_broken_house": ("Ruined Townhouse", (2, 2), broken_house),
    "ruin_burned_shop": ("Burned-Out Shop", (2, 2), burned_shop),
    "ruin_ruined_tower": ("Shattered Tower", (2, 2), ruined_tower),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/ruin_houses.py",
#  "items": [
#   {"id": "village:ruin_broken_house", "name": "Ruined Townhouse", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/ruin_broken_house.jpg", "function": "broken_house",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_burned_shop", "name": "Burned-Out Shop", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/ruin_burned_shop.jpg", "function": "burned_shop",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_ruined_tower", "name": "Shattered Tower", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/ruin_ruined_tower.jpg", "function": "ruined_tower",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}}
#  ]}
# ///
