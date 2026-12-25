"""Desert Oasis Town (#272): Pottery Workshop (#287, `desert_pottery`, 2x2), Dye Pits (#288,
`desert_dye_pits`, 3x2) and Camel Stable (#290, `desert_camel_corral`, 3x2).

Built on the shared desert kit (village/desert_kit.py, #466, #480) and the rounded adobe shell of
desert_civic.py: `_adobe` (rounded-corner mud-brick shell with coursing and a floor slab), `_door`
(pointed arch with a raised frame band), `_roof_lid` (flat walkable roof lid with a parapet, rain
spouts and the groove for the `rring_lip` locating lip on the wall top) and `_vigas` (palm-trunk beam
ends). Each roofed building is a base piece (plate, walls, interior, yard) and a roof lid that prints
flat on its underside; the groove ceiling has a 45-degree peak, so no lid needs supports.

Module-local pieces:
  _board        plank drying board (grooved on resin)
  _kiln         domed mud-brick kiln: coursed drum, ellipsoid dome with spy holes and a flue collar,
                a pointed firing mouth with a raised frame and coals inside
  _cloth        length of dyed cloth hanging from a line to the ground, pooled at its foot, with
                vertical folds and proud resist-dyed bands
  _bundle       tied fodder bundle lying on its side
  _bale         straw bale with twine grooves (resin)

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.desert_civic import FL, _adobe, _door, _roof_lid, _trough, _vigas
from village.desert_kit import (PH, basket, bench, crbox, flagstones, heap, jar, open_sack, pebbles, pointed_lattice,
                                prism_yz, quern, rbox, ripple_plate, rring_lip, rug_stack, sand_plate, shelf)
from village.desert_water import _course_grooves
from village.pottery import _kick_wheel, _pot
from village.vkit import G, T, D, U, box, cyl, cyl_x, cyl_y, pointed_shape, rod

ZF = PH + FL                 # interior floor level


# ------------------------------------------------------------------ shared pieces
def _board(x0, x1, y0, y1, z=PH):
    """Plank drying board lying on the ground, planks along X (grooves on resin only)."""
    th = fdm_pick(0.8, 1.0)
    b = box(x0, x1, y0, y1, z - 0.1, z + th)
    if not config.FDM:
        b = D(b, [box(x0 - 1, x1 + 1, y - 0.15, y + 0.15, z + th - 0.3, z + th + 1)
                  for y in np.arange(y0 + 2.4, y1 - 0.8, 2.4)])
    return b, z + th


def _bundle(x0, x1, y, rng, r=1.6, z=PH):
    """Tied fodder bundle lying on its side along X, two twine ties, slightly flared ends."""
    zc = z + r - 0.3
    body = cyl_x(y, zc, r, x0 + 0.6, x1 - 0.6, config.seg(20))
    e, w = fdm_pick(0.7, 1.1), fdm_pick(0.4, 0.55)
    ends = [cyl_x(y, zc, r + 0.3, x0, x0 + e, config.seg(20)), cyl_x(y, zc, r + 0.3, x1 - e, x1, config.seg(20))]
    ties = [cyl_x(y, zc, r + 0.25, x - w, x + w, config.seg(20)) for x in (x0 + (x1 - x0) * 0.3, x0 + (x1 - x0) * 0.7)]
    return U([body] + ends + ties)


def _bale(x0, x1, y0, y1, z, h):
    """Straw bale with two twine grooves round it (resin) and a slightly eased top edge."""
    b = Manifold.batch_hull([box(x0, x1, y0, y1, z - 0.1, z + h - 0.5), box(x0 + 0.4, x1 - 0.4, y0 + 0.4, y1 - 0.4, z + h - 0.01, z + h)])
    if config.FDM:
        return b
    cuts = []
    for t in (0.3, 0.7):
        x = x0 + (x1 - x0) * t
        cuts.append(box(x - 0.2, x + 0.2, y0 - 1, y1 + 1, z + 0.5, z + h + 1) - box(x - 1, x + 1, y0 + 0.3, y1 - 0.3, z, z + h - 0.3))
    return D(b, cuts)


def _ring_ripple(x, y, z, r, rng):
    """One ripple ring on a round liquid surface of radius > r + 1.6."""
    rw = fdm_pick(0.7, 1.1)
    cx, cy = x + rng.uniform(-0.8, 0.8), y + rng.uniform(-0.8, 0.8)
    return cyl(cx, cy, z - 0.1, r + rw / 2, 0.35, config.seg(48)) - cyl(cx, cy, z - 1, r - rw / 2, 3, config.seg(48))


def _shell(cx, cy, hx, hy, r, zt, faces, rng):
    """_adobe shell and its wall-top lip, moved to (cx, cy)."""
    s = _adobe(hx, hy, r, zt, faces, rng)
    lip = rring_lip(hx - T, hy - T, r - T, zt)
    return U([s, lip]).translate((cx, cy, 0))


def _clip(m, nx, ny):
    fx, fy = nx * G / 2 - 0.05, ny * G / 2 - 0.05
    return m ^ box(-fx, fx, -fy, fy, -1, 200)


# ================================================================== #287 Pottery Workshop
PW_CX, PW_CY = -10.0, 12.8     # workshop centre
PW_HX, PW_HY, PW_R = 13.0, 10.5, 4.0
PW_ZT = 36.0
KX, KY = 14.0, 11.5            # kiln centre
K_R = 8.8                      # kiln drum radius
K_ZS = PH + 8.0                # dome springing
K_K = 0.92                     # dome rise / radius


def _kiln(rng):
    """Domed mud-brick kiln centred on the origin, firing mouth facing -Y."""
    sg = config.seg(128)
    zt = K_ZS + K_R * K_K
    drum = cyl(0, 0, PH - 0.3, K_R, K_ZS - PH + 0.31, sg)
    dome = (Manifold.sphere(K_R, sg).scale((1.0, 1.0, K_K)) ^ box(-K_R - 1, K_R + 1, -K_R - 1, K_R + 1, 0, K_R + 1)).translate((0, 0, K_ZS))
    plinth = U([cyl(0, 0, PH - 0.3, K_R + 1.0, 2.3, sg), cyl(0, 0, PH + 1.99, K_R + 1.0, 1.0, sg, r2=K_R)])
    # plaster band at the springing, with a 45-degree underside
    band = U([cyl(0, 0, K_ZS - 1.4, K_R, 0.7, sg, r2=K_R + 0.7), cyl(0, 0, K_ZS - 0.71, K_R + 0.7, 0.9, sg)])
    # flue collar on the crown
    collar = U([cyl(0, 0, zt - 1.2, 2.9, 2.8, config.seg(32)), cyl(0, 0, zt + 1.59, 2.9, 0.6, config.seg(32), r2=2.3)])
    cuts = _course_grooves(K_R, PH + 2.4, K_ZS - 1.6, rng, pitch=2.2)
    cuts.append(cyl(0, 0, zt - 1.0, 1.5, 4.0, config.seg(24)))                 # open flue
    # three spy holes in the dome, each in a raised clay ring
    rims = []
    for a in (55.0, 150.0, 235.0):
        pol = math.radians(50.0)
        d = np.array([math.sin(pol) * math.sin(math.radians(a)), -math.sin(pol) * math.cos(math.radians(a)), math.cos(pol) * K_K])
        d /= np.linalg.norm(d)
        p = np.array([0.0, 0.0, K_ZS]) + d * K_R * 0.97
        rh = fdm_pick(0.7, 0.8)
        rims.append(rod(tuple(p - d * 1.0), tuple(p + d * 0.9), rh + fdm_pick(0.8, 1.1), config.seg(20)))
        cuts.append(rod(tuple(p - d * 1.6), tuple(p + d * 2.0), rh, config.seg(16)))
    # firing mouth: blind pointed recess through the plinth, raised frame, coals
    mw, mh = 6.0, 9.0
    mouth = pointed_shape(0.0, PH, mw, mh, -K_R - 3.0, -K_R + 4.0)
    frame = pointed_shape(0.0, PH, mw, mh, -K_R - 1.0, -K_R + 1.6, grow=1.3) - pointed_shape(0.0, PH - 1, mw, mh + 1, -K_R - 4, -K_R + 5)
    kiln = D(U([drum, dome, plinth, band, collar, frame] + rims), cuts + [mouth])
    coals = [Manifold.sphere(1.0, config.seg(12)).scale((1.1, 0.8, 0.7)).translate((dx, -K_R + 3.0 + dy, PH + 0.5 + dz))
             for dx, dy, dz in ((-1.6, 0.0, 0.0), (0.0, 0.3, 0.0), (1.6, 0.0, 0.0), (-0.8, -0.6, 0.8), (0.8, -0.4, 0.8), (0.0, -1.6, 0.0))]
    return U([kiln] + coals)


def _pw_interior(rng):
    """Workshop fittings in world coordinates: kick wheel, wedging bench with clay, two shelves of pots
    on the back wall, a clay basket and a water jar."""
    ix0, ix1 = PW_CX - PW_HX + T, PW_CX + PW_HX - T
    iy0, iy1 = PW_CY - PW_HY + T, PW_CY + PW_HY - T
    parts = [_kick_wheel(-5.0, 15.5, ZF, rng)]
    parts.append(bench(ix0 - 0.2, ix0 + 4.6, iy0 - 0.2, iy0 + 5.8, ZF, 6.0))
    parts.append(heap(ix0 + 2.3, iy0 + 2.8, ZF + 5.9, 1.8, 1.5))
    parts.append(heap(ix0 + 2.0, iy0 + 5.0, ZF + 5.9, 1.2, 1.0))
    for z in (ZF + 12.0, ZF + 20.0):
        parts.append(shelf(ix0 + 0.2, ix0 + 8.6, iy1, z, sgn=-1, d=3.0))
        kinds = ("jar", "vase", "jug", "bowl")
        for j, x in enumerate(np.arange(ix0 + 1.5, ix0 + 8.0, 2.6)):
            k = kinds[(j + int(z)) % 4]
            parts.append(_pot(k, float(x), iy1 - 1.5, z + 0.85, 1.05, 1.6 if k == "bowl" else 3.0))
    parts.append(basket(ix0 + 1.8, 15.0, ZF, 1.9, 2.0))
    parts.append(jar(ix1 - 1.8, iy0 + 1.5, ZF - 0.1, 1.8, 5.0))
    return U(parts)


def _pw_yard(rng):
    """Front yard: two drying boards with rows of unfired pots, two big fired storage jars, a stack of
    kiln wood. Returns (parts, keep-out Manifold for the sand ripples)."""
    parts, keep = [], []
    kinds = ("jar", "jug", "vase", "crock")
    b, zt = _board(-23.0, -12.0, -22.5, -7.5)
    parts.append(b)
    keep.append(box(-24.2, -10.8, -23.7, -6.3, 0, 20))
    for i, y in enumerate((-20.0, -15.0, -10.0)):
        for j, x in enumerate((-20.6, -17.5, -14.4)):
            k = kinds[(i + j) % 4]
            parts.append(_pot(k, x, y, zt - 0.05, float(rng.uniform(1.4, 1.7)), float(rng.uniform(4.0, 5.2)),
                              handle=(90.0 if k == "jug" else None)))
    b, zt = _board(0.5, 13.5, -22.5, -13.5)
    parts.append(b)
    keep.append(box(-0.7, 14.7, -23.7, -12.3, 0, 20))
    for i, y in enumerate((-20.0, -16.0)):
        for j, x in enumerate((2.4, 5.4, 8.4, 11.4)):
            k = ("bowl", "jar", "crock", "vase")[(i * 2 + j) % 4]
            parts.append(_pot(k, x, y, zt - 0.05, 1.35, 1.8 if k == "bowl" else float(rng.uniform(3.4, 4.4))))
    for x, y, R, h in ((5.5, -5.0, 2.4, 6.6), (9.6, -7.4, 2.0, 5.6)):
        parts.append(jar(x, y, PH - 0.1, R, h))
        keep.append(cyl(x, y, 0, R + 1.4, 20))
    logs = []
    for row, n in enumerate((4, 3, 2)):
        for j in range(n):
            x = 16.0 + 2.1 * j + 1.05 * row
            logs.append(cyl_y(x, PH + 0.9 + 1.8 * row, 1.1, -7.2, -1.8, config.seg(16)))
    parts += logs
    keep.append(box(14.0, 25.4, -8.4, -0.6, 0, 20))
    return parts, keep


def desert_pottery(seed=287):
    """Pottery Workshop (2x2). Pieces: base (plate, workshop walls and fittings, kiln, yard), roof."""
    rng = np.random.default_rng(seed)
    zb = PW_ZT - 4.0
    faces = {
        "front": [_door(1.0, ZF, 11.0, 30.5, band=1.0), (None, _vigas([-7.5], zb))],
        "left": [pointed_lattice(0.0, ZF + 13.0, 5.0, 11.0), (None, _vigas([-5.0, 0.0, 5.0], zb))],
        "back": [(None, _vigas([-7.5, -2.5, 2.5, 7.5], zb))],
        "right": [(None, _vigas([-4.0, 4.0], zb))],
    }
    shell = _shell(PW_CX, PW_CY, PW_HX, PW_HY, PW_R, PW_ZT, faces, rng)
    kiln = _kiln(rng).translate((KX, KY, 0))
    yard, keep = _pw_yard(rng)
    keep += [crbox(PW_HX + 1.6, PW_HY + 1.6, PW_R + 1.6, 0, 20).translate((PW_CX, PW_CY, 0)),
             cyl(KX, KY, 0, K_R + 2.6, 20)]
    plate = ripple_plate(G - 0.2, rng, U(keep), pebbles=10)
    base = U([plate, shell, kiln, _pw_interior(rng)] + yard)
    # roof: flat lid with a row of bowls and two jars set out to dry
    roof, z1 = _roof_lid(PW_HX, PW_HY, PW_R, PW_ZT, rng)
    ware = [_pot("crock" if config.FDM else "bowl", x, 4.5, z1 - 0.05, 1.5, 1.7) for x in (-7.5, -4.2, -0.9, 2.4)]
    ware += [jar(x, -3.0, z1 - 0.1, 1.6, 4.2) for x in (5.6, 8.6)]
    roof = U([roof] + ware).translate((PW_CX, PW_CY, 0))
    return {"base": _clip(base, 2, 2), "roof": roof}


desert_pottery.open_view = (("roof",),)
desert_pottery.open_el = 80.0


# ================================================================== #288 Dye Pits
DP_CX, DP_CY = 22.0, 13.0      # shed centre
DP_HX, DP_HY, DP_R = 13.5, 10.0, 3.5
DP_ZT = 36.0
PIT_X = (-31.5, -21.5, -11.5, -1.5)
PIT_Y = (-16.0, -6.0, 4.0)
PIT_R = 3.4
PZT = PH + 3.0                 # pit platform top
LINE_Y = (-20.5, -13.0, -5.5)
LINE_X = (9.6, 36.2)
ZL = PH + 25.0                 # drying-line height


def _cloth(x0, x1, y, rng):
    """Length of dyed cloth hanging over a line at (y, ZL) down to the ground: a wavy (folded) strip
    from the ground to the line, a rounded fold over the line, a pooled foot on the ground and two
    proud resist-dyed bands across it."""
    ct = fdm_pick(1.0, 1.4)
    lam, amp, ph = rng.uniform(4.2, 5.0), 0.5, rng.uniform(0, 2 * math.pi)
    xs = np.linspace(x0, x1, max(8, int((x1 - x0) / 0.5)))

    def strip(th, z0, z1):
        mid = y + amp * np.sin(2 * math.pi * (xs - x0) / lam + ph)
        pts = [(float(x), float(m - th / 2)) for x, m in zip(xs, mid)] + \
              [(float(x), float(m + th / 2)) for x, m in zip(xs[::-1], mid[::-1])]
        return Manifold.extrude(CrossSection([pts]), z1 - z0).translate((0, 0, z0))

    parts = [strip(ct, PH - 0.1, ZL + 0.2)]
    parts.append(cyl_x(y, ZL, ct / 2 + amp + 0.6, x0, x1, config.seg(20)))
    for x in (x0, x1):     # rolled selvedges: round hems up both edges (no knife-edged corners)
        ym = y + amp * math.sin(2 * math.pi * (x - x0) / lam + ph)
        parts.append(cyl(x, ym, PH - 0.1, ct / 2 + 0.3, ZL - PH + 0.3, config.seg(16)))
    parts.append(Manifold.batch_hull([box(x0 + 0.3, x1 - 0.3, y - 2.6, y + 1.0, PH - 0.1, PH + 0.4),
                                      box(x0, x1, y - 0.9, y + 0.9, PH - 0.1, PH + 1.6)]))
    for _ in range(2):
        z = float(rng.uniform(PH + 5.0, ZL - 5.0))
        parts.append(strip(ct + 0.6, z, z + 1.2))
    return U(parts)


def _dp_platform(rng):
    """Plastered platform holding the 4 x 3 grid of round dye pits (liquid at varied depths, one pit
    drained), raised rims, two stirring poles, a bucket and a basket of skeins."""
    x0, x1 = PIT_X[0] - 5.2, PIT_X[-1] + 5.2
    y0, y1 = PIT_Y[0] - 5.2, PIT_Y[-1] + 5.2
    plat = rbox(x0, x1, y0, y1, PH - 0.3, PZT, 2.0)
    rw = fdm_pick(1.0, 1.3)
    rims, cuts, adds = [], [], []
    drained = (2, 1)
    for i, py in enumerate(PIT_Y):
        for j, px in enumerate(PIT_X):
            rims.append(cyl(px, py, PZT - 0.1, PIT_R + rw, 0.9, config.seg(48)) - cyl(px, py, PZT - 1, PIT_R, 3, config.seg(48)))
            if (j, i) == drained:
                zl = PZT - 2.6
            else:
                zl = PZT - float(rng.uniform(0.8, 1.7))
                adds.append(_ring_ripple(px, py, zl, 1.4, rng))
            cuts.append(cyl(px, py, zl, PIT_R, 10, config.seg(48)))
    top = D(U([plat] + rims), cuts)
    rp = config.r_haft(0.55)
    for (j, i), (dx, dy) in (((1, 0), (3.6, -3.6)), ((3, 2), (-3.4, -3.8))):
        px, py = PIT_X[j], PIT_Y[i]
        adds.append(rod((px + 0.6 * np.sign(dx), py, PZT - 1.8), (px + dx, py + dy, PZT + 13.0), rp, config.seg(12)))
        adds.append(cyl(px + dx, py + dy, PZT + 12.4, 1.3, 1.6, config.seg(16)))     # paddle grip knob
    # drained pit: residue lumps on its floor
    px, py = PIT_X[drained[0]], PIT_Y[drained[1]]
    for _ in range(4):
        adds.append(Manifold.sphere(1.0, config.seg(12)).scale((1.0, 0.8, 0.45)).translate((px + rng.uniform(-1.6, 1.6), py + rng.uniform(-1.6, 1.6), PZT - 2.65)))
    # bucket at the platform front corner, basket of dyed skeins on the right edge
    sg = config.seg(32)
    bx, by = x1 - 2.6, y0 + 2.4
    adds.append(cyl(bx, by, PZT - 0.1, 1.7, 2.6, sg, r2=2.0) - cyl(bx, by, PZT + 0.6, 2.0 - fdm_pick(0.7, 1.1), 3, sg))
    adds.append(basket(x1 - 2.6, PIT_Y[1] + 5.0, PZT, 2.0, 1.8))
    return U([top] + adds)


def _dp_lines(rng):
    """Three drying lines on palm-trunk posts, with cloth hanging to the ground."""
    rp = fdm_pick(1.0, 1.1)
    rl = config.r_haft(0.45)
    spans = (((11.8, 18.4), (20.6, 26.8), (28.8, 34.2)),
             ((12.2, 20.2), (23.0, 30.4)),
             ((11.6, 17.4), (19.8, 27.4), (29.4, 34.0)))
    parts = []
    for y, sp in zip(LINE_Y, spans):
        for x in LINE_X:
            parts.append(cyl(x, y, PH - 0.3, rp, ZL + 1.6 - PH + 0.3, config.seg(20)))
            parts.append(Manifold.sphere(rp + 0.3, config.seg(16)).translate((x, y, ZL + 1.6)))
        parts.append(rod((LINE_X[0], y, ZL), (LINE_X[1], y, ZL), rl, config.seg(12)))
        for a, b in sp:
            parts.append(_cloth(a, b, y, rng))
    return U(parts)


def _dp_shed_interior(rng):
    """Dye shed: stove with a cauldron of dye and a paddle, a shelf of dye jars, sacks of dyestuff, a
    hand quern for grinding the dyes and a stack of finished cloth."""
    ix0, ix1 = DP_CX - DP_HX + T, DP_CX + DP_HX - T
    iy0, iy1 = DP_CY - DP_HY + T, DP_CY + DP_HY - T
    parts = []
    sx0, sx1, sy0, sy1 = ix1 - 9.0, ix1 + 0.2, iy1 - 9.2, iy1 + 0.2
    zs = ZF + 5.0
    stove = rbox(sx0, sx1, sy0, sy1, ZF - 0.1, zs, 1.5)
    stoke = pointed_shape((sx0 + sx1) / 2, ZF, 3.6, 3.8, sy0 - 1, sy0 + 2.6, seg=config.seg(24))
    parts.append(D(stove, [stoke]))
    parts += [Manifold.sphere(0.8, config.seg(12)).translate(((sx0 + sx1) / 2 + dx, sy0 + 1.6, ZF + 0.4)) for dx in (-0.9, 0.0, 0.9)]
    cx, cy = (sx0 + sx1) / 2, (sy0 + sy1) / 2
    sg = config.seg(48)
    wt = fdm_pick(0.8, 1.1)
    parts.append(U([cyl(cx, cy, zs - 0.1, 3.4, 3.4, sg, r2=3.8)]) - cyl(cx, cy, zs + 1.0, 3.8 - wt, 4, sg, r2=3.8 - wt + 0.2))
    zl = zs + 2.4
    parts.append(cyl(cx, cy, zs + 0.9, 3.8 - wt + 0.05, zl - zs - 0.9, sg, r2=3.8 - wt + 0.15))
    parts.append(_ring_ripple(cx, cy, zl, 1.2, rng))
    parts.append(rod((cx - 0.8, cy, zl - 0.2), (cx - 4.6, cy - 3.0, zl + 9.0), config.r_haft(0.55), config.seg(12)))
    # shelf of dye jars on the back wall, left of the stove
    zsh = ZF + 15.0
    parts.append(shelf(ix0 + 0.2, sx0 - 1.0, iy1, zsh, sgn=-1, d=3.0))
    for x in np.arange(ix0 + 1.6, sx0 - 1.8, 2.7):
        parts.append(jar(float(x), iy1 - 1.5, zsh + 0.85, 1.1, 3.0))
    parts.append(quern(ix0 + 3.0, iy0 + 3.2, ZF))
    parts.append(open_sack(ix1 - 2.2, iy0 + 2.2, ZF, 1.9, 3.6))
    parts.append(open_sack(ix1 - 6.2, iy0 + 1.9, ZF, 1.7, 3.2))
    parts.append(rug_stack(ix0 + 4.2, iy1 - 7.0, ZF, 6.0, 4.2, 4, rng))
    return U(parts)


def desert_dye_pits(seed=288):
    """Dye Pits (3x2). Pieces: base (plate, pit platform, drying lines, shed walls and fittings), roof."""
    rng = np.random.default_rng(seed)
    zb = DP_ZT - 4.0
    faces = {
        "front": [_door(-3.0, ZF, 12.0, 31.0), (None, _vigas([7.5], zb))],
        "left": [pointed_lattice(0.0, ZF + 12.0, 5.0, 11.0), (None, _vigas([-4.5, 4.5], zb))],
        "right": [pointed_lattice(0.0, ZF + 14.0, 5.0, 10.0), (None, _vigas([-4.5, 4.5], zb))],
        "back": [(None, _vigas([-8.0, -3.0, 3.0, 8.0], zb))],
    }
    shell = _shell(DP_CX, DP_CY, DP_HX, DP_HY, DP_R, DP_ZT, faces, rng)
    fx, fy = 1.5 * G - 0.2, G - 0.2
    # back strip behind the platform: storage jars of dye, baskets, sacks and a heap of madder root
    back = [jar(x, 21.0, PH - 0.1, 2.3, 6.4) for x in (-34.4, -29.4, -24.4)]
    back += [basket(-18.6, 21.0, PH, 2.4, 2.4), basket(-13.4, 21.4, PH, 2.0, 2.0),
             open_sack(-8.4, 21.0, PH, 2.0, 3.8), heap(-1.6, 18.6, PH - 0.1, 3.4, 2.2)]
    keep = [(x, 21.0, 2.6) for x in (-34.4, -29.4, -24.4)] + [(-18.6, 21.0, 2.6), (-13.4, 21.4, 2.2), (-8.4, 21.0, 2.2), (-1.6, 18.6, 3.6)]
    plate = sand_plate(-fx, fx, -fy, fy, rng, keep=keep, rip_boxes=[(-fx + 1.0, 3.5, 11.0, fy - 1.0)])
    paving = U([flagstones(4.4, 8.2, -fy + 0.8, fy - 0.8, PH, rng, size=3.6),
                flagstones(8.2, fx - 0.8, -3.6, DP_CY - DP_HY - 0.2, PH, rng, size=3.6)])
    peb = pebbles([(9.0, 36.0, -24.6, -22.6, PH), (-37.0, 3.0, -24.6, -22.6, PH)], rng, 12)
    base = U([plate, paving, peb, shell, _dp_platform(rng), _dp_lines(rng), _dp_shed_interior(rng)] + back)
    roof, z1 = _roof_lid(DP_HX, DP_HY, DP_R, DP_ZT, rng)
    # two cloths spread flat on the roof to dry, one with its corner folded back
    st = fdm_pick(0.8, 1.1)
    sheets = [box(-9.6, -1.4, -5.6, 3.4, z1 - 0.1, z1 + st), box(1.2, 9.4, -2.6, 5.4, z1 - 0.1, z1 + st),
              Manifold.batch_hull([box(1.2, 4.6, -2.6, -2.59, z1 + st - 0.01, z1 + 2 * st),
                                   box(1.2, 1.21, -2.6, 0.8, z1 + st - 0.01, z1 + 2 * st)])]
    # a basket of skeins and two jars of mordant set out on the roof
    sheets += [basket(-6.0, 6.0, z1, 2.0, 1.8), jar(-1.6, 6.2, z1 - 0.1, 1.7, 4.4), jar(5.8, -6.0, z1 - 0.1, 1.5, 3.8),
               jar(9.0, -5.2, z1 - 0.1, 1.4, 3.4)]
    roof = U([roof] + sheets).translate((DP_CX, DP_CY, 0))
    return {"base": _clip(base, 3, 2), "roof": roof}


desert_dye_pits.open_view = (("roof",),)
desert_dye_pits.open_el = 80.0


# ================================================================== #290 Camel Stable
CS_CX, CS_CY = -18.8, 13.8     # stable centre
CS_HX, CS_HY, CS_R = 17.0, 9.5, 3.5
CS_ZT = 42.0
AW_X = (-32.0, -5.6)           # awning extent along the front wall
AW_YA, AW_ZA = CS_CY - CS_HY + 1.0, PH + 38.5   # awning root (1 mm into the front wall)
AW_YB = -6.0                   # awning front edge
POST_Y = -5.0
POSTS = (-31.0, -12.0, -6.4)
F_X0, F_X1, F_Y0, F_Y1 = 1.4, 36.6, -23.4, 23.6   # corral fence line
GATE = (15.0, 23.0)            # gate gap in the front fence


def _awning(rng):
    """Palm-frond awning along the stable front: a 45-degree slab with palm-rib battens on top, a front
    beam on three palm-trunk posts."""
    t = fdm_pick(1.2, 1.4)
    tv = t * math.sqrt(2)
    x0, x1 = AW_X
    ya, za, yb = AW_YA, AW_ZA, AW_YB
    zb = za - (ya - yb)
    body = prism_yz([(ya, za), (yb, zb), (yb, zb - tv), (ya, za - tv)], x0, x1)
    n = np.array([-1.0, 1.0]) / math.sqrt(2)
    ribs = []
    for x in np.arange(x0 + 1.6, x1 - 1.0, 3.3):
        p = 0.35
        ribs.append(prism_yz([(ya, za - 0.1), (yb, zb - 0.1), (yb + n[0] * p, zb + n[1] * p), (ya + n[0] * p, za + n[1] * p)],
                             x - 0.7, x + 0.7))
    z_under = za - tv - (ya - POST_Y)
    zbeam = z_under - 1.0
    beam = cyl_x(POST_Y, zbeam, 1.2, x0 - 0.4, x1 + 0.4, config.seg(20))
    posts = [cyl(x, POST_Y, PH - 0.3, fdm_pick(1.1, 1.2), zbeam - PH + 0.3, config.seg(20)) for x in POSTS]
    # 45-degree knee braces from the two outer posts to the beam
    rb = config.r_haft(0.55)
    braces = [rod((x, POST_Y, zbeam - 4.0), (x + s * 4.0, POST_Y, zbeam), rb, config.seg(12)) for x, s in ((POSTS[0], 1), (POSTS[2], -1))]
    return U([body] + ribs + [beam] + posts + braces)


def _cs_interior(rng):
    """Stable: mud-brick manger full of fodder along the back wall, a low partition walling off the
    tack corner (saddle on a bench), straw bales, fodder sacks and a water jar."""
    ix0, ix1 = CS_CX - CS_HX + T, CS_CX + CS_HX - T
    iy0, iy1 = CS_CY - CS_HY + T, CS_CY + CS_HY - T
    parts = []
    mx0, mx1, my0 = ix0 - 0.2, -12.0, iy1 - 4.4
    mh = 7.5
    manger = rbox(mx0, mx1, my0, iy1 + 0.2, ZF - 0.1, ZF + mh, 1.0)
    wt = fdm_pick(1.4, 1.6)
    manger = manger - box(mx0 + wt, mx1 - wt, my0 + wt, iy1 - 0.2, ZF + 3.0, ZF + mh + 1)
    parts.append(manger)
    parts.append(box(mx0 + wt - 0.05, mx1 - wt + 0.05, my0 + wt - 0.05, iy1 - 0.15, ZF + 2.9, ZF + mh - 1.4))
    for x in np.arange(mx0 + wt + 1.8, mx1 - wt - 1.0, 3.0):
        parts.append(heap(float(x) + rng.uniform(-0.4, 0.4), (my0 + iy1) / 2, ZF + mh - 1.5, 1.7, float(rng.uniform(1.0, 1.8))))
    # partition (rounded top) between the stalls and the tack corner, tied into the front wall
    px = -11.4
    part = Manifold.batch_hull([box(px, px + T, iy0 - 0.3, iy0 + 8.0, ZF - 0.1, ZF + 12.0),
                                box(px + 0.4, px + T - 0.4, iy0 - 0.3, iy0 + 7.6, ZF + 12.79, ZF + 12.8)])
    parts.append(part)
    # tack corner: saddle on a mud-brick bench, a coiled rope and a water jar
    bx0, bx1 = px + T + 0.2, ix1 + 0.2
    parts.append(bench(bx0, bx1, iy1 - 4.4, iy1 + 0.2, ZF, 5.0))
    sx, sy, sz = (bx0 + bx1) / 2, iy1 - 2.2, ZF + 5.0
    saddle = U([Manifold.batch_hull([box(sx - 2.4, sx + 2.4, sy - 1.6, sy + 1.6, sz - 0.1, sz + 1.0),
                                     box(sx - 1.9, sx + 1.9, sy - 1.2, sy + 1.2, sz + 1.6, sz + 1.61)])]
               + [cyl(sx + s * 2.0, sy, sz + 0.5, fdm_pick(0.7, 0.8), 3.2, config.seg(16)) for s in (-1, 1)]
               + [Manifold.sphere(1.1, config.seg(16)).translate((sx + s * 2.0, sy, sz + 3.7)) for s in (-1, 1)])
    parts.append(saddle)
    rc = fdm_pick(0.6, 0.7)
    coil = U([cyl(bx0 + 2.0, iy0 + 2.0, ZF + 0.9 * k - 0.1, 1.8, 0.9, config.seg(24)) - cyl(bx0 + 2.0, iy0 + 2.0, ZF - 1, 1.8 - 2 * rc, 5, config.seg(24))
              for k in range(2)])
    parts.append(coil)
    parts.append(jar(ix1 - 1.6, iy0 + 1.8, ZF - 0.1, 1.7, 4.8))
    # straw bales stacked in the left front corner, fodder sacks by the manger end
    parts.append(_bale(ix0 + 0.2, ix0 + 4.4, iy0 + 0.2, iy0 + 6.4, ZF, 3.6))
    parts.append(_bale(ix0 + 0.4, ix0 + 4.2, iy0 + 0.6, iy0 + 6.0, ZF + 3.6, 3.4))
    parts.append(open_sack(-14.2, my0 - 2.4, ZF, 1.8, 3.4))
    return U(parts)


def _fence(rng):
    """Corral fence of palm-trunk posts with two rails; a gate gap in the front with taller gate posts,
    the left side open between the awning and the stable corner."""
    rp = fdm_pick(1.0, 1.1)
    rr = config.r_haft(0.55)
    zr = (PH + 5.5, PH + 10.5)
    zp = PH + 12.5
    runs = [((F_X0, F_Y0), (GATE[0], F_Y0)), ((GATE[1], F_Y0), (F_X1, F_Y0)),
            ((F_X1, F_Y0), (F_X1, F_Y1)), ((F_X1, F_Y1), (F_X0, F_Y1)),
            ((F_X0, F_Y1), (F_X0, 7.0)), ((F_X0, -8.0), (F_X0, F_Y0))]
    posts, rails = {}, []
    for (ax, ay), (bx, by) in runs:
        L = math.hypot(bx - ax, by - ay)
        n = max(1, int(math.ceil(L / 6.6)))
        pts = [(ax + (bx - ax) * k / n, ay + (by - ay) * k / n) for k in range(n + 1)]
        for p in pts:
            posts[(round(p[0], 2), round(p[1], 2))] = p
        for z in zr:
            rails.append(rod((ax, ay, z), (bx, by, z), rr, config.seg(12)))
    parts = []
    for (x, y) in posts.values():
        tall = any(abs(x - g) < 0.01 for g in GATE) and abs(y - F_Y0) < 0.01
        h = (PH + 15.0 if tall else zp)
        parts.append(cyl(x, y, PH - 0.3, rp, h - PH + 0.3, config.seg(16)))
        parts.append(Manifold.sphere(rp, config.seg(16)).scale((1, 1, 0.8)).translate((x, y, h)))
    # gate leaf swung open inside the corral against the front fence (two rails and three uprights)
    gx = GATE[1]
    lw = GATE[1] - GATE[0] - 0.6
    leaf = [rod((gx - 0.2, F_Y0 + 1.6, z), (gx + lw, F_Y0 + 1.6, z), rr, config.seg(12)) for z in (PH + 3.0, PH + 9.0)]
    leaf += [cyl(gx - 0.2 + d, F_Y0 + 1.6, PH - 0.3, config.r_haft(0.6), 9.9, config.seg(12)) for d in (0.0, lw / 2, lw)]
    leaf.append(rod((gx, F_Y0 + 1.6, PH + 3.0), (gx + lw / 2, F_Y0 + 1.6, PH + 9.0), rr, config.seg(12)))
    return U(parts + rails + leaf)


def desert_camel_corral(seed=290):
    """Camel Stable (3x2). Pieces: base (plate, stable walls and fittings, awning, corral, trough,
    fodder), roof."""
    rng = np.random.default_rng(seed)
    zb = CS_ZT - 4.0
    faces = {
        "front": [_door(-3.0, ZF, 16.0, 32.0), pointed_lattice(10.2, ZF + 14.0, 4.0, 9.0), (None, _vigas([10.2], zb))],
        "left": [(None, _vigas([-4.0, 0.0, 4.0], zb))],
        "right": [pointed_lattice(0.0, ZF + 14.0, 4.5, 10.0), (None, _vigas([-4.0, 4.0], zb))],
        "back": [(None, _vigas([-12.0, -6.0, 0.0, 6.0, 12.0], zb))],
    }
    shell = _shell(CS_CX, CS_CY, CS_HX, CS_HY, CS_R, CS_ZT, faces, rng)
    fx, fy = 1.5 * G - 0.2, G - 0.2
    # corral contents: trough, fodder heap and bundles, a hitching post under the awning
    yard = [_trough(25.0, 34.6, 15.0, 20.0, 4.0, rng),
            heap(9.6, 17.0, PH - 0.1, 4.0, 3.0), heap(12.6, 19.6, PH - 0.1, 2.6, 2.0),
            _bundle(5.0, 12.6, 11.6, rng), _bundle(6.0, 13.6, 8.0, rng), _bundle(28.0, 35.0, -19.6, rng)]
    hx, hy = -26.0, -1.6
    yard += [cyl(hx, hy, PH - 0.3, fdm_pick(0.9, 1.0), 9.3, config.seg(16)),
             rod((hx - 2.6, hy, PH + 7.6), (hx + 2.6, hy, PH + 7.6), config.r_haft(0.55), config.seg(12)),
             Manifold.sphere(1.2, config.seg(16)).translate((hx, hy, PH + 9.0))]
    keep = [(x, POST_Y, 2.2) for x in POSTS] + [(hx, hy, 3.6)]
    plate = sand_plate(-fx, fx, -fy, fy, rng, keep=keep, rip_boxes=[(-fx + 1.0, -1.4, -fy + 1.0, -8.0)])
    peb = pebbles([(F_X0 + 2.0, F_X1 - 2.0, F_Y0 + 3.0, 5.0, PH), (-fx + 1.0, -2.0, -7.0, 3.6, PH)], rng, 22)
    base = U([plate, peb, shell, _awning(rng), _cs_interior(rng), _fence(rng)] + yard)
    roof, z1 = _roof_lid(CS_HX, CS_HY, CS_R, CS_ZT, rng)
    # fodder bundles and a jar on the roof
    lx = [_bundle(-12.0, -4.0, 3.0, rng, z=z1), _bundle(-11.0, -3.0, -0.6, rng, z=z1),
          _bundle(-11.6, -3.6, 1.2, rng, z=z1 + 2.6), jar(8.0, 2.0, z1 - 0.1, 1.8, 4.8)]
    roof = U([roof] + lx).translate((CS_CX, CS_CY, 0))
    return {"base": _clip(base, 3, 2), "roof": roof}


desert_camel_corral.open_view = (("roof",),)
desert_camel_corral.open_el = 80.0


DESERT_WORKS = {
    "desert_pottery": ("Pottery Workshop", (2, 2), desert_pottery),
    "desert_dye_pits": ("Dye Pits", (3, 2), desert_dye_pits),
    "desert_camel_corral": ("Camel Stable", (3, 2), desert_camel_corral),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/desert_works.py",
#  "items": [
#   {"id": "village:desert_camel_corral", "name": "Camel Stable", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/desert_camel_corral.jpg", "function": "desert_camel_corral",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}},
#   {"id": "village:desert_dye_pits", "name": "Dye Pits", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/desert_dye_pits.jpg", "function": "desert_dye_pits",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}},
#   {"id": "village:desert_pottery", "name": "Pottery Workshop", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/desert_pottery.jpg", "function": "desert_pottery",
#    "tags": {
#     "environment": ["desert"],
#     "set": ["desert"]}}
#  ]}
# ///
