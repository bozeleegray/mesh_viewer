"""Desert Oasis Town (#272): Nomad Pavilion Tent (#286, `desert_nomad_tent`, 2x2), built on the shared
desert kit (village/desert_kit.py, #466).

A large woven pavilion on a wind-rippled sand plate. Base piece: ten poles (four corners, four along
the long sides, two tall ridge poles), a hanging woven curtain wall down the back and the left side
(vertical folds, a hung rug and a fringe), the front and right side open. Inside: three overlapping
floor rugs, cushions round a low brass-tray table, a stack of folded rugs, a brazier and water jars.
Guy ropes run from pegs on the corner and side poles out to wooden stakes in the sand. Detail pass: a cooking
fire with a tripod and pot, a saddle stand with a camel saddle, a banded chest and a hung water skin.

Cover piece: a hipped tent roof pitched at 45 degrees, a 1.2 mm (1.4 mm FDM) woven shell with
horizontal weave bands, raised seams down the slopes and along the hips and ridge, a scalloped
valance round the eaves and finial knobs at the ridge ends. Two 45-degree bosses under the ridge
take the ridge-pole tips, and the valance drops round the corner poles, so the cover locates on the
base. It prints in its assembled orientation: every underside is the 45-degree shell or a vertical
valance face, so it needs no supports.

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.desert_kit import PH, cushion, jar, low_table, pebbles, rug, rug_stack, sand_plate, wall_rug
from village.vkit import G, D, U, box, cyl, cyl_x, cyl_y, rod
from village.vkit_fit import make_room

NT_Y = 1.5                    # tent centre (y)
NT_HX, NT_HY = 20.5, 14.5     # eave half-sizes
NT_ZE = PH + 31.0             # eave line
NT_ZR = NT_ZE + NT_HY         # ridge (45-degree pitch)
NT_RX = NT_HX - NT_HY         # ridge half-length
NT_VAL = 3.2                  # valance drop


def _t():
    return fdm_pick(1.2, 1.4)


def _hull(d=0.0):
    """Hipped tent solid with its 45-degree surface lowered by d."""
    return Manifold.batch_hull([box(-NT_HX, NT_HX, -NT_HY, NT_HY, NT_ZE - d - 0.01, NT_ZE - d),
                                box(-NT_RX - 0.01, NT_RX + 0.01, -0.01, 0.01, NT_ZR - d - 0.01, NT_ZR - d)])


def _pole_r():
    return fdm_pick(0.9, 1.0)


def _pin():
    """Pole inset from the eave line: inside the valance with 0.3 mm (0.4 mm FDM) clearance."""
    return fdm_pick(1.0, 1.2) + _pole_r() + fdm_pick(0.3, 0.4)


def _poles():
    """[(x, y, z_top)] in tent-local coordinates."""
    i = _pin()
    ps = [(sx * (NT_HX - i), sy * (NT_HY - i), NT_ZE - 0.05) for sx in (-1, 1) for sy in (-1, 1)]
    ps += [(sx * 7.0, sy * (NT_HY - i), NT_ZE - 0.05) for sx in (-1, 1) for sy in (-1, 1)]
    return ps


def _ridge_poles():
    d = _t() * math.sqrt(2)
    return [(sx * NT_RX, 0.0, NT_ZR - d - 2.6) for sx in (-1, 1)]


def _curtain(x0, x1, y0, y1, z1, axis, rng):
    """Hanging woven curtain wall from the plate to z1, with rounded vertical folds on the outer
    face, a hem band at the foot and a fringe-free top tucked under the eave."""
    t = fdm_pick(1.2, 1.4)
    w = box(x0, x1, y0, y1, PH - 0.3, z1)
    folds = []
    rf = fdm_pick(0.7, 0.9)
    if axis == "x":
        yo = y1 if y1 > 0 else y0
        for u in np.arange(x0 + 2.0, x1 - 1.0, 3.4):
            folds.append(cyl(u + rng.uniform(-0.3, 0.3), yo, PH - 0.3, rf, z1 - PH + 0.3 - 0.4, config.seg(16)))
        hem = box(x0, x1, y0 - 0.4 if yo == y0 else y0, y1 + 0.4 if yo == y1 else y1, PH - 0.3, PH + 1.8)
    else:
        xo = x0 if x0 < 0 else x1
        for v in np.arange(y0 + 2.0, y1 - 1.0, 3.4):
            folds.append(cyl(xo, v + rng.uniform(-0.3, 0.3), PH - 0.3, rf, z1 - PH + 0.3 - 0.4, config.seg(16)))
        hem = box(x0 - 0.4 if xo == x0 else x0, x1 + 0.4 if xo == x1 else x1, y0, y1, PH - 0.3, PH + 1.8)
    return U([w, hem] + folds)


def _stake(x, y, ang):
    """Wooden tent stake driven into the sand, leaning out, with a notched head."""
    r = fdm_pick(0.6, 0.75)
    a = math.radians(ang)
    dx, dy = math.cos(a), math.sin(a)
    top = (x + dx * 0.8, y + dy * 0.8, PH + 3.0)
    s = rod((x, y, PH - 0.4), top, r, config.seg(12))
    head = Manifold.sphere(r * 1.25, config.seg(12)).translate(top)
    return U([s, head]), top


def _guys(poles):
    """Guy ropes from pegs on the outside of the corner and side poles to stakes in the sand."""
    rr = config.r_haft(0.45)
    pr = _pole_r()
    out = []
    zp = NT_ZE - NT_VAL - 1.6
    for (px, py, _) in poles:
        sx = 1 if px > 0 else -1
        sy = 1 if py > 0 else -1
        corner = abs(px) > NT_HX - _pin() - 0.1
        if py > 0 and not corner:
            continue                              # the back side poles have none (curtain wall)
        if corner:
            dx, dy = sx * 0.62, sy * 0.78
        else:
            dx, dy = 0.0, sy * 1.0
        peg = Manifold.sphere(pr * 0.9, config.seg(12)).translate((px + dx * pr, py + dy * pr, zp))
        reach = NT_VAL + 4.0 if not corner else 4.4
        sxp = px + dx * (reach + 2.0)
        syp = py + dy * (reach + 2.0) + (0 if corner else 0)
        sxp = max(-23.6, min(23.6, sxp))
        syp = max(-23.6 - NT_Y, min(23.6 - NT_Y, syp))
        stake, top = _stake(sxp, syp, math.degrees(math.atan2(dy, dx)))
        out += [peg, stake, rod((px + dx * pr, py + dy * pr, zp), (top[0] - dx * 0.4, top[1] - dy * 0.4, top[2] - 0.6), rr, config.seg(10))]
    return out


def _brazier(x, y, z):
    """Three-legged brass brazier with a coal heap."""
    bowl = cyl(x, y, z + 2.2, 1.2, 1.4, config.seg(24), r2=2.2) - cyl(x, y, z + 2.9, 1.0, 1.0, config.seg(24), r2=1.7)
    coals = Manifold.sphere(1.6, config.seg(16)).scale((1, 1, 0.5)).translate((x, y, z + 3.0))
    legs = [rod((x + 1.0 * math.cos(a), y + 1.0 * math.sin(a), z + 2.4), (x + 1.9 * math.cos(a), y + 1.9 * math.sin(a), z - 0.1),
                config.r_haft(0.45), 10) for a in (0.3, 0.3 + 2.094, 0.3 + 4.189)]
    return U([bowl, coals] + legs)


def _fire_pit(x, y, rng):
    """Cooking fire in front of the tent: a ring of stones round a heap of embers and split logs, a
    three-pole tripod lashed at the top and a pot hanging from it on a cord."""
    parts = []
    for k in range(9):
        a = 2 * math.pi * (k + rng.uniform(-0.15, 0.15)) / 9
        r = rng.uniform(0.7, 0.9)
        parts.append(Manifold.sphere(1.0, config.seg(12)).scale((r * 1.2, r, r * 0.7))
                     .rotate((0, 0, math.degrees(a))).translate((x + 2.5 * math.cos(a), y + 2.5 * math.sin(a), PH + 0.1)))
    parts.append(Manifold.sphere(1.0, config.seg(16)).scale((1.9, 1.9, 0.6)).translate((x, y, PH)))
    for a in (20, 140, 260):
        ar = math.radians(a)
        parts.append(rod((x + 1.6 * math.cos(ar), y + 1.6 * math.sin(ar), PH + 0.4), (x - 0.3 * math.cos(ar), y - 0.3 * math.sin(ar), PH + 1.3),
                         fdm_pick(0.45, 0.55), 10))
    top = (x, y, PH + 9.0)
    for a in (90, 210, 330):
        ar = math.radians(a)
        parts.append(rod((x + 3.6 * math.cos(ar), y + 3.6 * math.sin(ar), PH - 0.3), top, config.r_haft(0.5), 10))
    parts.append(Manifold.sphere(0.85, 12).translate(top))
    zp = PH + 3.4
    pot = cyl(x, y, zp, 1.1, 1.8, config.seg(20), r2=1.5) - cyl(x, y, zp + 1.2, 1.5 - fdm_pick(0.6, 0.9), 2, config.seg(20))
    parts += [pot, cyl(x, y, zp + 1.4, 1.65, fdm_pick(0.45, 0.8), config.seg(20)),
              rod((x, y, zp + 0.8), top, config.r_haft(0.4), 8)]
    return U(parts)


def _saddle_rack(x, y):
    """Saddle stand on the open side: two A-frame trestles joined by a top rail, carrying a camel saddle
    (padded seat over a blanket with a fringe edge, two tall carved horns at front and back)."""
    rl = config.r_haft(0.5)
    zt = PH + 6.0
    parts = []
    for dy in (-2.6, 2.6):
        for dx in (-1.4, 1.4):
            parts.append(rod((x + dx, y + dy, PH - 0.3), (x, y + dy, zt), rl, 10))
    parts.append(rod((x, y - 3.2, zt), (x, y + 3.2, zt), config.r_haft(0.6), 10))
    bt = fdm_pick(0.8, 1.1)
    blanket = Manifold.batch_hull([box(x - 0.3, x + 0.3, y - 2.6, y + 2.6, zt + 0.5, zt + 0.5 + bt),
                                   box(x - 2.4, x - 2.4 + bt, y - 2.6, y + 2.6, zt - 2.8, zt - 2.0),
                                   box(x + 2.4 - bt, x + 2.4, y - 2.6, y + 2.6, zt - 2.8, zt - 2.0)])
    seat = Manifold.sphere(1.0, config.seg(20)).scale((1.6, 2.0, 0.8)).translate((x, y, zt + 1.3))
    horns = [cyl(x, y + s_ * 1.9, zt + 0.8, 0.55, 3.0, config.seg(12), r2=0.45) for s_ in (-1, 1)]
    knobs = [Manifold.sphere(0.75, 12).translate((x, y + s_ * 1.9, zt + 3.9)) for s_ in (-1, 1)]
    return U(parts + [blanket, seat] + horns + knobs)


def _chest(x, y, z):
    """Low wooden chest with a rounded lid, two iron bands and a hasp."""
    L, W, H = 4.6, 2.8, 2.2
    body = box(x - L / 2, x + L / 2, y - W / 2, y + W / 2, z - 0.1, z + H)
    lid = cyl_x(y, z + H - 0.4, W / 2, x - L / 2, x + L / 2, config.seg(24)) ^ box(x - L, x + L, y - W, y + W, z + H - 0.1, z + H + 2)
    bw = fdm_pick(0.6, 1.0)
    bands = [U([box(xb - bw / 2, xb + bw / 2, y - W / 2 - 0.25, y + W / 2 + 0.25, z + 0.2, z + H),
                cyl_x(y, z + H - 0.4, W / 2 + 0.25, xb - bw / 2, xb + bw / 2, config.seg(24)) ^
                box(xb - 1, xb + 1, y - W, y + W, z + H - 0.1, z + H + 2)]) for xb in (x - 1.3, x + 1.3)]
    hasp = box(x - 0.5, x + 0.5, y - W / 2 - 0.35, y - W / 2 + 0.05, z + H - 1.0, z + H + 0.5)
    return U([body, lid, hasp] + bands)


def _water_skin(px, py, z):
    """Goatskin water bag hung by a cord from a peg on the outer (-y) face of a pole."""
    pr = _pole_r()
    peg = rod((px, py - pr + 0.2, z), (px, py - pr - 0.9, z + 0.3), config.r_haft(0.4), 8)
    bag = Manifold.sphere(1.0, config.seg(20)).scale((1.5, 1.0, 2.2)).translate((px, py - pr - 1.0, z - 3.6))
    neck = rod((px, py - pr - 1.0, z - 1.6), (px, py - pr - 0.9, z + 0.2), fdm_pick(0.45, 0.55), 10)
    legs = [rod((px + s_ * 1.0, py - pr - 1.0, z - 4.6), (px + s_ * 1.7, py - pr - 1.0, z - 5.6), fdm_pick(0.4, 0.5), 8)
            for s_ in (-1, 1)]
    return U([peg, bag, neck] + legs)


def _nt_base(rng):
    pr = _pole_r()
    parts = []
    poles = _poles()
    for x, y, zt in poles:
        parts.append(cyl(x, y, PH - 0.3, pr, zt - PH + 0.3, config.seg(16)))
        parts.append(cyl(x, y, PH - 0.3, pr + 0.7, 0.9, config.seg(16), r2=pr))        # sand heaped round the foot
    for x, y, zt in _ridge_poles():
        parts.append(cyl(x, y, PH - 0.3, pr + 0.1, zt - PH + 0.3, config.seg(16)))
        parts.append(cyl(x, y, zt - 0.01, fdm_pick(0.6, 0.7), 2.0, config.seg(12)))       # tip into the cover boss
        parts.append(cyl(x, y, PH - 0.3, pr + 0.8, 0.9, config.seg(16), r2=pr + 0.1))
    zc = NT_ZE - 0.4
    ct = fdm_pick(1.2, 1.4)
    yb = NT_HY - _pin()
    xl = -(NT_HX - _pin())
    parts.append(_curtain(xl, -xl, yb - ct / 2, yb + ct / 2, zc, "x", rng))
    parts.append(_curtain(xl - ct / 2, xl + ct / 2, -yb, yb, zc, "y", rng))
    # inside: rugs, cushions, table, rug stack, brazier, jars, a hung rug on the back curtain
    zf = PH
    # middle rug to y 2.2: ending at y 2.0, its border groove face (y 1.0) was tangent to the ridge pole (#511)
    parts += [rug(-15.0, 2.0, -6.0, 9.0, zf), rug(-3.0, 15.0, -11.0, 2.2, zf + 0.05), rug(2.0, 16.0, 3.0, 11.0, zf + 0.1)]
    zr = zf + fdm_pick(0.6, 1.0)
    parts += [cushion(-12.0, 1.5, zr, 4.6, 7.0, 2.2, 0.0), cushion(-6.0, 6.8, zr, 6.0, 3.6, 2.0, 0.0),
              cushion(-6.5, -3.8, zr, 5.2, 3.4, 1.8, 15.0), cushion(-11.0, 7.6, zr, 3.0, 3.0, 1.6, 20.0)]
    parts.append(low_table(-6.0, 1.5, zr, 3.0, 3.2))
    parts.append(jar(-5.2, 1.0, zr + 3.2, 0.8, 1.8, handle=True))
    parts.append(rug_stack(10.0, 7.4, zf + 0.6, 7.0, 4.0, 3, rng))
    parts.append(_brazier(7.0, -4.5, zf + 0.8))
    parts += [jar(-16.0, -10.5, zf, 1.6, 4.2, handle=True), jar(-13.6, -11.5, zf, 1.3, 3.4)]
    parts.append(wall_rug(-4.0, yb - ct / 2, PH + 12.0, 10.0, 12.0, sgn=-1))
    parts += _guys(poles)
    # detail pass: fire pit in front, saddle rack on the open side, a chest inside, a water skin on a pole
    i = _pin()
    parts += [_fire_pit(0.0, -20.2, rng), _saddle_rack(22.6, 0.5), _chest(15.0, -6.5, zf),
              _water_skin(7.0, -(NT_HY - i), PH + 18.0)]
    return U(parts).translate((0, NT_Y, 0))


def _nt_cover(rng):
    t = _t()
    d = t * math.sqrt(2)
    outer = _hull()
    shell = outer - _hull(d)
    # weave bands: round cords laid round the slopes, half sunk (their exposed undersides meet the
    # 45-degree cover at 45 degrees, so they print without supports and leave no thin ledges)
    rc = fdm_pick(0.45, 0.6)
    bands = []
    for z in np.arange(NT_ZE + 2.6, NT_ZR - 2.0, 2.6):
        e = z - NT_ZE
        ax, ay = NT_HX - e - 0.1, NT_HY - e - 0.1
        cs = [(-ax, -ay, z), (ax, -ay, z), (ax, ay, z), (-ax, ay, z)]
        bands += [rod(a, b, rc, config.seg(10)) for a, b in zip(cs, cs[1:] + cs[:1])]
        bands += [Manifold.sphere(rc, config.seg(10)).translate(c) for c in cs]
    shell = U([shell] + bands)
    # seams: raised round ribs down the long slopes, along the hips and the ridge
    rs = fdm_pick(0.55, 0.7)
    sg = config.seg(12)
    seams = [rod((-NT_RX, 0, NT_ZR - 0.15), (NT_RX, 0, NT_ZR - 0.15), rs * 1.2, sg)]
    for sx in (-1, 1):
        for sy in (-1, 1):
            seams.append(rod((sx * NT_RX, 0, NT_ZR - 0.15), (sx * NT_HX, sy * NT_HY, NT_ZE - 0.15), rs, sg))
    for x in np.arange(-NT_RX + 3.0, NT_RX - 1.0, 3.0):
        for sy in (-1, 1):
            seams.append(rod((x, 0, NT_ZR - 0.15), (x, sy * NT_HY, NT_ZE - 0.15), rs * 0.85, sg))
    for sx in (-1, 1):                                       # one seam down the middle of each end slope
        seams.append(rod((sx * NT_RX, 0, NT_ZR - 0.15), (sx * NT_HX, 0, NT_ZE - 0.15), rs * 0.85, sg))
    seams = U(seams) ^ Manifold.batch_hull([box(-NT_HX, NT_HX, -NT_HY, NT_HY, NT_ZE - 0.01, NT_ZE),
                                             box(-NT_RX, NT_RX, -0.01, 0.01, NT_ZR + 2, NT_ZR + 2.01),
                                             box(-NT_HX - 2, NT_HX + 2, -NT_HY - 2, NT_HY + 2, NT_ZE + 0.6, NT_ZE + 0.61)])
    # scalloped valance round the eaves (vertical, so it prints without supports)
    vt = fdm_pick(1.0, 1.2)
    val = box(-NT_HX, NT_HX, -NT_HY, NT_HY, NT_ZE - NT_VAL, NT_ZE + 0.05) - box(-NT_HX + vt, NT_HX - vt, -NT_HY + vt, NT_HY - vt, NT_ZE - NT_VAL - 1, NT_ZE + 1)
    sc = []
    rsc = 1.4
    for u in np.arange(-NT_HX + 2.6, NT_HX - 1.0, 4.0):
        sc.append(cyl_y(u, NT_ZE - NT_VAL, rsc, -NT_HY - 1, NT_HY + 1, config.seg(24)))
    for v in np.arange(-NT_HY + 2.5, NT_HY - 1.0, 4.0):
        sc.append(cyl_x(v, NT_ZE - NT_VAL, rsc, -NT_HX - 1, NT_HX + 1, config.seg(24)))
    val = D(val, sc)
    # tassels at the corners of the valance
    tas = [Manifold.sphere(fdm_pick(0.8, 1.0), config.seg(12)).translate((sx * (NT_HX - 0.5), sy * (NT_HY - 0.5), NT_ZE - NT_VAL - 0.4))
           for sx in (-1, 1) for sy in (-1, 1)]
    # finial knobs on the ridge-pole tips, standing through the ridge
    fin = []
    for sx in (-1, 1):
        fin += [cyl(sx * NT_RX, 0, NT_ZR - 1.0, 0.9, 2.2, config.seg(16)),
                Manifold.sphere(1.3, config.seg(16)).translate((sx * NT_RX, 0, NT_ZR + 2.2)),
                cyl(sx * NT_RX, 0, NT_ZR + 3.2, fdm_pick(0.5, 0.6), 1.6, config.seg(12), r2=0.3)]
    # 45-degree bosses under the ridge with sockets for the ridge-pole tips
    bosses, sockets = [], []
    for x, y, zt in _ridge_poles():
        zu = NT_ZR - d
        rb = 3.2
        bosses.append(cyl(x, y, zu - rb, 0.01, rb + 0.01, config.seg(24), r2=rb) ^ _hull())
        bosses.append(cyl(x, y, zt, 2.1, zu - zt, config.seg(24), r2=2.1 + (zu - zt)) ^ _hull())
        sockets.append(cyl(x, y, zt - 0.5, fdm_pick(0.6, 0.7) + fdm_pick(0.15, 0.25), 2.0 + 0.5 + 0.3, config.seg(16)))
    cover = D(U([shell, seams, val] + tas + fin + bosses), sockets)
    return cover.translate((0, NT_Y, 0))


@make_room(("base", "cover"))
def desert_nomad_tent(seed=286):
    rng = np.random.default_rng(seed)
    base = _nt_base(rng)
    hx, hy = NT_HX + 0.5, NT_HY + 0.5
    plate = sand_plate(-G + 0.2, G - 0.2, -G + 0.2, G - 0.2, rng, keep=[],
                       rip_boxes=[(-24.4, 24.4, -24.4, NT_Y - hy - 3.0), (-24.4, 24.4, NT_Y + hy + 1.0, 24.4)])
    peb = pebbles([(-24.0, 24.0, -24.0, NT_Y - hy - 2.5, PH), (-24.0, 24.0, NT_Y + hy + 1.0, 24.0, PH)], rng, 12)
    base = U([plate, peb, base]) ^ box(-G + 0.05, G - 0.05, -G + 0.05, G - 0.05, -1, 200)
    return {"base": base, "cover": _nt_cover(rng)}


desert_nomad_tent.open_view = (("cover",),)
desert_nomad_tent.open_el = 62.0

DESERT_TENT = {
    "desert_nomad_tent": ("Nomad Pavilion Tent", (2, 2), desert_nomad_tent),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/desert_tent.py",
#  "items": [
#   {"id": "village:desert_nomad_tent", "name": "Nomad Pavilion Tent", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/desert_nomad_tent.jpg", "function": "desert_nomad_tent",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}}
#  ]}
# ///
