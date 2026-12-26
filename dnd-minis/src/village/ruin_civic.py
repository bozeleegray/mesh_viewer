"""Fallen City and Sewers (#211), batch 2: Broken Keep (#212, 3x3), Sunken Library (#213, 3x2) and Drained
Bathhouse (#214, 3x2). Shared helpers: ruin_kit.py; small props from ruin_houses.py.

`ruin_broken_keep` - two prints:
    base   - what is left of the citadel: a round corner tower stump at the back left with a guardroom under
             its broken fighting floor; the back curtain, 26 mm deep, with a wall walk on top (a 25 mm base fits)
             over a vaulted gallery that the collapse has cut open at the right; the left curtain, broken down
             toward the front; a stone stair up to the walk; the hall floor with a cracked throne dais, column
             stumps, tattered banners and a camp; the well of the dungeon stair in the floor.
    debris - the heap of stones and beams that hides the dungeon stair; it lifts off.

`ruin_sunken_library` - one print: the whole building stands 6 degrees out of level in the ground that
             swallowed it, with level slabs for two Medium figures. Bookcases fallen against each other,
             book heaps, a vaulted reading alcove with a chained chest, one whole vault rib, two broken ones
             and a fallen piece on the floor; earth banked against the walls.

`ruin_bathhouse` - one print: an empty pool with steps and a mosaic (two fish round a star, in a ring of
             waves), scummy water left in one corner, a colonnade broken to stumps but for one whole arch,
             floor-heating pillars where the floor has fallen in, a cracked basin, benches and clothes niches.

Frame: front = -Y, z up. Units mm."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.desert_ruin import halfspace_cut
from village.ruin_houses import _barrel, _campfire, _crate, _pebbles, place
from village.ruin_kit import (PH, STOREY, beam, block, column_stump, course, creeper, drum, flags, gap, hfield, mound,
                              paving_plate, round_wall, rubble, sector, tuft, wall)
from village.vkit import G, T, D, U, box, cyl, cyl_y, prism, rod
from village.vkit_arch import arch_shape, column, voussoirs
from village.vkit_masonry import ashlar_texture

ZT = PH + STOREY                    # storey top: wall walk of the keep


# ------------------------------------------------------------------ helpers
def _plan(poly, z0, z1):
    """Plan polygon extruded from z0 to z1."""
    a = sum(poly[i][0] * poly[(i + 1) % len(poly)][1] - poly[(i + 1) % len(poly)][0] * poly[i][1] for i in range(len(poly)))
    return Manifold.extrude(CrossSection([poly if a > 0 else poly[::-1]]), z1 - z0).translate((0, 0, z0))


def _plan_crack(pts, w, z0, z1):
    """Zig-zag gap in a floor along plan points."""
    out = []
    for (xa, ya), (xb, yb) in zip(pts[:-1], pts[1:]):
        L = math.hypot(xb - xa, yb - ya)
        out.append(box(-w / 2, L + w / 2, -w / 2, w / 2, z0, z1).rotate((0, 0, math.degrees(math.atan2(yb - ya, xb - xa)))).translate((xa, ya, 0)))
    return U(out)


def _along_x(m, yc):
    """Arch kit solid (profile in x, extruded over y) -> profile in y about yc, extruded over x."""
    return m.rotate((0, 0, -90)).translate((0, yc, 0))


def _heap(cx, cy, rx, ry, h, z, rng, edge=1.2):
    """Flat-bottomed loose heap with a squarish outline, for a piece that lifts off."""
    st = 1.2 if config.QUALITY == "draft" else 0.5
    xs, ys = np.linspace(cx - rx, cx + rx, int(2 * rx / st) + 1), np.linspace(cy - ry, cy + ry, int(2 * ry / st) + 1)
    X, Y = np.meshgrid(xs, ys, indexing="ij")
    q = ((X - cx) / rx) ** 4 + ((Y - cy) / ry) ** 4
    Z = edge + (h - edge) * np.clip(1 - q, 0, 1) ** 0.8 * (0.78 + 0.22 * np.sin(X * 0.5 + 1.0) * np.cos(Y * 0.6)) + 0.25 * np.sin(X * 2.0 + np.sin(Y)) * np.sin(Y * 1.8)
    an = np.linspace(0, 2 * math.pi, 48, endpoint=False)
    sq = [(cx + 0.99 * rx * np.sign(math.cos(a)) * abs(math.cos(a)) ** 0.6, cy + 0.99 * ry * np.sign(math.sin(a)) * abs(math.sin(a)) ** 0.6) for a in an]
    return hfield(xs, ys, z + np.maximum(Z, edge), z) ^ _plan(sq, z - 1, z + 60)


def _loop(R, ang, z, h=9.0, deep=2.0):
    """Arrow loop in a round wall of outer radius R at angle ang: cutter, surround, block-free zone. deep: how
    far the cutter reaches inward from the wall's inner face."""
    sw, r = fdm_pick(1.4, 1.6), R - T
    cross = Manifold() if config.FDM else box(r - 2, R + 3, -2.0, 2.0, z + h * 0.45, z + h * 0.45 + sw)
    cut = U([box(r - 2, R + 3, -sw / 2, sw / 2, z, z + h), cross, box(r - deep, r - 1.95, -2.6, 2.6, z - 0.6, z + h + 0.6),
             Manifold.batch_hull([box(r - 2, r - 1.9, -2.6, 2.6, z - 0.6, z + h + 0.6), box(R - 1.2, R - 1.1, -sw / 2, sw / 2, z, z + h)])])
    da = math.degrees(3.0 / R)
    return [m.rotate((0, 0, ang)) for m in (cut, sector(R - 0.5, R + 0.55, -da, da, z - 1.8, z + h + 1.8),
                                            sector(r - 1, R + 2, -da * 1.3, da * 1.3, z - 2.4, z + h + 2.4))]


def _toothing(x, y0, y1, z0, n, rng, out=3.0):
    """Broken end of a thick wall facing +X at x: each course sticks out in blocks, less toward the top."""
    c, parts = course(), []
    for k in range(n):
        y = y0
        while y < y1 - 0.01:
            yb = min(y + rng.uniform(*fdm_pick((3.4, 6.0), (4.4, 7.0))), y1)
            if y1 - yb < 2.6:
                yb = y1
            parts.append(box(x - 1.0, x + 0.4 + out * (1 - k / n) + rng.uniform(0, 1.0), y, yb, z0 + k * c, z0 + (k + 1) * c + 0.01))
            y = yb
    return U(parts)


# ------------------------------------------------------------------ Broken Keep
JD = 0.35                           # depth of the masonry joints inside the vaulted rooms
KH = 1.5 * G                        # plate half size
KW = 36.6                           # outer faces of the curtains
KF = PH + 4.0                       # hall floor
TR = 15.6                           # corner tower radius
TCX, TCY = -20.6, 20.6              # corner tower axis
YI = 8.0                            # inner face of the back curtain
YFR = -34.0                         # outer face of the hall's front wall
WX0, WX1, WY0, WY1 = 17.0, 29.0, -16.0, -6.0          # well of the dungeon stair


def _throne():
    """Stone throne facing +X, one shoulder of the back knocked off."""
    p = fdm_pick(0.4, 0.55)
    back = prism([(-3.8, 0), (3.8, 0), (3.8, 14.0), (2.4, 15.6), (1.4, 15.0), (0, 17.6), (-1.4, 15.0), (-2.4, 15.6), (-3.8, 14.0)], -3.4, -1.4)
    sun = U([cyl(0, 0, 0, 1.5, 1.4 + p, config.seg(28))] + [box(0, 2.6, -0.45, 0.45, 0, 1.4 + p * 0.8).rotate((0, 0, 45 * k)) for k in range(8)])
    sun = sun.rotate((0, 90, 0)).translate((-2.8, 0, 11.2))
    aw = fdm_pick(1.5, 1.8)
    arms = [box(-3.0, 3.2, s * 3.8 - (aw if s > 0 else 0), s * 3.8 + (0 if s > 0 else aw), 0, 7.4) for s in (-1, 1)]
    knobs = [Manifold.sphere(1.15, 20).translate((2.5, s * (3.8 - aw / 2), 7.6)) for s in (-1, 1)]
    seat = U([box(-3.0, 2.7, -3.8, 3.8, 0, 4.4), box(-3.0, 3.5, -4.2, 4.2, 0, 1.0)])
    return D(U([back, sun, seat] + arms + knobs), [halfspace_cut((-2.4, 2.2, 14.2), (0.2, 1.0, 0.8), 20.0)])


def _banner(y, z0, z1, w=5.4):
    """Tattered banner on the inner face of the left curtain."""
    x = -KW + 4.0
    t = fdm_pick(0.9, 1.25)
    cloth = box(x - 0.3, x + t, y - w / 2, y + w / 2, z0, z1)
    tail = [prism([(y + a, z0 - 0.1), (y + b, z0 - 0.1), ((y + (a + b) / 2), z0 + h)], x - 1, x + 3) for a, b, h in fdm_pick(((-2.9, -0.6, 3.6), (-0.6, 1.0, 1.8), (1.0, 2.9, 4.4)), ((-1.6, 2.2, 2.6),))]
    folds = [cyl(x + t + 0.25, y + d, z0 - 1, 0.45, z1 - z0 - 1.0, 12) for d in (-1.3, 1.3)]
    em = cyl(0, 0, 0, 1.3, 0.35, config.seg(24)).rotate((0, 90, 0)).translate((x + t - 0.05, y, z0 + (z1 - z0) * 0.62))
    rail = rod((x + 0.5, y - w / 2 - 0.9, z1), (x + 0.5, y + w / 2 + 0.9, z1), fdm_pick(0.75, 0.9), 14)
    return U([D(cloth, tail + folds), em, rail])


def _keep_tower(rng):
    c = course()
    n0 = int(round(STOREY / c))
    n = n0 + fdm_pick(5, 4)
    ri = TR - T
    prof = [(0, ZT), (48, ZT), (54, ZT + 5), (64, ZT + 9), (85, ZT + 14), (105, 99), (190, 99), (212, ZT + 13), (238, ZT + 9),
            (262, ZT + 7), (285, ZT + 5), (299, ZT + 3), (304, ZT), (360, ZT)]
    loops = [_loop(TR, 112.0, ZT + 4.0), _loop(TR, 168.0, ZT + 4.0), _loop(TR, 196.0, 13.0, 9.0, 5.0), _loop(TR, 100.0, 13.0, 9.0, 5.0)]
    dw, dh = 14.0, 30.0
    door = lambda grow, y0, y1, z=KF: arch_shape("pointed", 0, z, dw, dh, y0, y1, grow=grow)
    zone = box(-9.6, 9.6, -TR - 3, -6, PH - 1, KF + dh + 3.0)
    w = round_wall(TR, PH, n, rng, prof=prof, clear=[q[2] for q in loops] + [zone], cuts=[q[0] for q in loops])
    # guardroom: a round chamber under a conical ceiling
    s = config.seg(96)
    core = D(cyl(0, 0, PH - 0.3, ri + 0.3, ZT - PH, s), [cyl(0, 0, KF, 11.0, 17.02, s), cyl(0, 0, KF + 17.0, 11.0, 12.4, s, r2=0.8)] + [q[0] for q in loops[2:]]
             + [cyl(0, 0, z, 11.0 + JD, gap(), s) for z in np.arange(KF + c, KF + 17.0, c)])
    floor = flags(-TR, TR, -TR, TR, ZT - 1.0, ZT, rng, 5.8, cracks=0.35) ^ cyl(0, 0, 0, ri + 0.3, 90, s)
    band = D(sector(ri + 0.4, TR + 0.7, 58, 302, ZT - 1.5, ZT), [zone])
    frame = door(2.2, -TR - 0.8, -11.4)
    frame = D(frame, [door(1.1, -TR - 2, -TR - 0.3, KF - 1)])            # stepped in two orders
    foot = [box(u - 1.7, u + 1.7, -TR - 1.3, -11.4, PH, KF + 2.0) for u in (-8.3, 8.3)]
    m = U([w, D(U([q[1] for q in loops]), [q[0] for q in loops]), core, floor, band, frame] + foot)
    m = D(m, [door(0, -TR - 6, 0)])
    # corbels of the lost upper floor
    corb = []
    for a in (98, 128, 152, 182, 210):
        z = ZT + fdm_pick(14.0, 13.0) if a in (128, 152, 182) else ZT + 10.0
        corb.append(Manifold.batch_hull([box(ri - 2.6, ri + 0.4, -1.2, 1.2, z, z + 1.4), box(ri, ri + 0.4, -1.2, 1.2, z - 2.6, z)]).rotate((0, 0, a)))
    m = U([m] + corb + [creeper([(0.0, PH), (1.4, PH + 8), (-0.8, PH + 15), (1.2, PH + 23), (0.2, PH + 31)], rng, R=TR).rotate((0, 0, 90 + 128)),
                        creeper([(0.0, PH), (-1.2, PH + 6), (0.9, PH + 13)], rng, R=TR).rotate((0, 0, 90 + 184)),
                        _barrel(-7.4, 5.0, KF, 2.4, 6.0), _crate(7.2, 5.4, KF, 30, 4.0)])
    return m.translate((TCX, TCY, 0))


def _keep_curtain(rng):
    """Back curtain: outer wall with its broken parapet, inner wall, vaulted gallery between, walk on top."""
    c = course()
    n0 = int(round(STOREY / c))
    n = n0 + fdm_pick(3, 2)
    x0, x1 = -17.0, KW                                              # its left end stands inside the tower
    L, xm = x1 - x0, (x0 + x1) / 2
    par = ZT + c
    top = PH + n * c
    pts = [(36.6, 8), (32.5, 13), (30, 22), (28, 31), (26.4, ZT), (25.6, par), (25.0, par), (24.6, top), (18.4, top), (18.0, par), (13.4, par), (13.0, top), (5.4, top),
           (5.0, par), (0.4, par), (0.0, top), (-17.0, top)]
    outer = wall(L, PH, n, rng, prof=[(xm - x, z) for x, z in pts], parity=1, ops=[dict(u=xm - 17.0, z0=17.0, w=1.8, h=12.0), dict(u=xm - 3.0, z0=17.0, w=1.8, h=12.0)],
                 cracks=[[(-1.0, 38), (0.6, 32), (-1.6, 26), (0.8, 19), (-0.6, 12), (1.0, 5)], [(xm - 25, 36), (xm - 23.4, 29), (xm - 25.4, 22)]])
    yg = 21.4
    grown = _along_x(arch_shape("pointed", 0, KF, 17.0, 29.6, -5.0, 60, grow=JD), yg)
    js = [box(-20, 60, 0, 60, z, z + gap()) for z in np.arange(KF + c, KF + 25.0, c)]
    for k, z in enumerate(np.arange(KF, KF + 21.0, c) if not config.FDM else ()):
        js += [box(x, x + gap(), 0, 60, z, z + c) for x in np.arange(-3.0 + (3.4 if k % 2 else 0.6), 30, 6.8)]
    joints = grown ^ U(js)
    core = [box(-12.0, 26.0, YI + 1, KW - 1.4, PH - 0.3, ZT - 1.0), _toothing(26.0, YI + 0.1, KW - T, PH, n0, rng),
            flags(-12.0, 26.0, YI, KW - 1.4, ZT - 1.1, ZT, rng, 6.0, cracks=0.3)]
    inner = wall(40.0, PH, n0, rng, parity=0, cracks=[[(17, 37), (15.6, 31), (17.4, 26)]])
    core.append(place(inner, "front", 6.0, YI) ^ box(-13.9, 60, 0, 60, 0, 90))
    slits = [box(x - 0.9, x + 0.9, 25, KW + 2, 17.0, 29.0) for x in (17.0, 3.0)]
    gal = _along_x(arch_shape("pointed", 0, KF, 17.0, 29.6, -5.2, 60), yg)
    pas = arch_shape("pointed", -1.0, KF, 11.0, 30.0, YI - 6, yg)
    # transverse ribs in the gallery
    ribs = [D(_along_x(arch_shape("pointed", 0, KF - 0.2, 17.0, 29.8, x, x + 2.2, grow=0.6), yg), [_along_x(arch_shape("pointed", 0, KF - 1, 14.4, 28.0, x - 1, x + 4), yg)]) for x in (9.0, 20.6)]
    vs = voussoirs("pointed", -1.0, KF, 11.0, 30.0, ring=2.0, y0=-0.75).translate((0, YI, 0))
    m = U([D(U(core), [gal, pas, joints] + slits), D(U(ribs), slits), D(vs, [pas])])
    return U([place(outer, "back", xm, KW) ^ box(x0 + 0.1, 60, 0, 60, 0, 90), m])          # no quoin past the hidden end


def _keep_stair(rng):
    """Stone stair up to the wall walk along the inner face of the back curtain, rising to the left."""
    rise, run, y0 = (ZT - KF) / 12, 2.6, -0.4
    st, nose, chip = [], [], []
    for k in range(1, 12):
        x1 = 35.5 - run * (k - 1)
        zt = KF + rise * k
        st.append(box(x1 - run - 0.02, x1, y0, YI + 0.5, KF - 0.6, zt))
        nose.append(box(x1 - run - 0.02, x1 + 0.4, y0 - 0.4, YI + 0.5, zt - 1.1, zt))
        if k in (3, 6, 7, 10):
            chip.append(halfspace_cut((x1 - 0.6, y0 + rng.uniform(0.2, 1.4), zt), (0.7, -1.0, 0.8), 20.0) ^ box(x1 - run + 0.02, x1 + 2, y0 - 2, y0 + 4, zt - rise + 0.02, zt + 1))
    st = U(st)
    L = run * 11
    tex = ashlar_texture(L, KF, KF + 9 * course(), rng, quoins=False, drafted=False, course=(course(),) * 2, length=fdm_pick((5.0, 8.0), (8.5, 12.0)))
    tex = place(tex, "front", 35.5 - L / 2, y0) ^ st.translate((0, -1.0, -0.4))
    xe = 35.5 - L
    js = [box(xe - 1, xe + JD, y0 - 1, YI + 1, z, z + gap()) for z in np.arange(KF + course(), ZT - 4, course())]
    js += [box(xe - 1, xe + JD, y, y + gap(), KF + k * course(), KF + (k + 1) * course()) for k in range(0 if config.FDM else 8) for y in ((2.2, 6.0) if k % 2 else (4.0,))]
    return D(U([st, tex] + nose), chip + js)


def _keep_base(rng):
    c = course()
    parts = [paving_plate(KH, KH, rng, 7.0)]
    hall = U([flags(-KW + 1, KW - 1, YFR + 1, YI + 1, PH - 0.5, KF, rng, 7.0, cracks=0.35), box(7.0, 25.0, YFR + 0.2, YFR + 3, PH - 0.3, KF)])
    # dungeon stair: four steps down into the dark, inside a kerb line
    g = gap()
    well = []
    for k in range(4):
        x1 = WX1 - 3.0 * k
        well.append(box(WX0, x1, WY0, WY1, KF - 1.1 * (k + 1), KF + 5))
    kerb = box(WX0 - 1.6, WX1 + 1.6, WY0 - 1.6, WY1 + 1.6, KF - 0.4, KF + 1) - box(WX0 - 1.6 + g, WX1 + 1.6 - g, WY0 - 1.6 + g, WY1 + 1.6 - g, KF - 2, KF + 2)
    hall = U([D(hall, [box(WX0 - 1.6, WX1 + 1.6, WY0 - 1.6, WY1 + 1.6, KF - 0.6, KF + 2)]), box(WX0 - 1.6, WX1 + 1.6, WY0 - 1.6, WY1 + 1.6, KF - 1.0, KF)])
    parts.append(D(hall, well + [kerb]))
    # threshold steps
    parts.append(box(7.6, 24.4, YFR - 3.4, YFR + 1, PH - 0.3, PH + 2.0))
    # curtains, front wall and right wall stubs
    left = wall(50.0, PH, fdm_pick(12, 10), rng, t=4.0, parity=2, inset=0.5,
                prof=[(-25, 99), (-12, ZT + 5), (-9, ZT), (-1, ZT), (4, 33), (9, 29), (14, 25), (18, 18), (22, 12), (25, 10)],
                ops=[dict(u=-7.0, z0=20.0, w=1.8, h=11.0)], cracks=[[(6.0, 31), (4.4, 26), (6.4, 20), (4.8, 14), (6.0, 7)]])
    front = wall(2 * KW, PH, fdm_pick(6, 5), rng, prof=[(-36.6, 10), (-28, 14), (-20, 10), (-10, 12), (-4, 17), (5.4, 20), (6.9, 17), (7.0, 2), (25.0, 2), (25.1, 17), (29, 21), (33, 14), (36.6, 10)])
    right = wall(42.0, PH, fdm_pick(6, 5), rng, prof=[(-21, 10), (-14, 9), (-6, 13), (2, 16), (8, 11), (14, 9), (21, 9)], parity=1)
    parts += [place(left, "left", -KW, -9.0) ^ box(-60, 0, -60, 15.9, 0, 90), D(place(front, "front", 0, YFR), [box(7.0, 25.0, YFR - 3, YFR + 6, PH, 60)]), place(right, "right", KW, -13.0)]
    parts += [_keep_curtain(rng), _keep_stair(rng)]
    # throne dais, split by a crack, its front half sunk
    z1, z2 = KF + 1.6, KF + 3.2
    dais = U([flags(-33.4, -13.5, -29.0, -3.0, KF - 0.9, z1, rng, 5.6, cracks=0.4), flags(-33.4, -17.0, -26.0, -6.0, z1 - 0.3, z2, rng, 5.6, cracks=0.4)])
    ck = [(-34.0, -23.0), (-29.0, -21.4), (-25.6, -23.0), (-21.6, -19.6), (-17.6, -20.4), (-12.5, -16.6)]
    low = _plan(ck + [(-12.5, -30.0), (-34.0, -30.0)], KF - 2, KF + 9)
    parts.append(U([D(dais, [low]), (dais ^ low).translate((0, 0, -0.7)) ^ box(-40, 0, -40, 0, KF - 0.8, 40)]))
    parts[-1] = D(parts[-1], [_plan_crack(ck, fdm_pick(0.8, 1.0), KF + 0.2, KF + 9)])
    parts += [_throne().translate((-27.6, -15.0, z2 - 0.05)), _banner(-8.6, 13.0, 31.0), _banner(-20.6, 12.0, 24.0)]
    # fallen shield and spear by the throne
    sh = U([cyl(0, 0, 0, 2.9, fdm_pick(0.9, 1.2), config.seg(40)), Manifold.sphere(1.0, 18).scale((1.0, 1.0, 0.8)).translate((0, 0, fdm_pick(0.9, 1.2)))]
           + [D(cyl(0, 0, 0, 2.9, fdm_pick(1.3, 1.7), config.seg(40)), [cyl(0, 0, -1, fdm_pick(2.2, 1.8), 5, config.seg(40))])])
    parts.append(sh.rotate((0, 12, 0)).translate((-16.6, -9.6, z1 + 0.5)))
    # hall columns, a fallen drum, a roof beam against the left curtain
    parts += [column_stump(3.6, -27.0, KF, 13.0, 2.3, rng), column_stump(3.6, -7.0, KF, 7.0, 2.3, rng), drum(-10.6, -29.4, KF, 2.3, 7.0, 6, rng), drum(8.4, -6.4, KF, 2.3, 4.4, -72, rng),
              beam((-18.0, -31.0, KF + 1.0), (-33.0, -28.4, 17.0), 2.2, rng)]
    # camp beside the gate
    parts += [_campfire(30.0, -26.0, KF, rng), _crate(31.4, -19.8, KF, 15, 3.8)]
    # tower, collapse of the curtain's right end, spill outside the left front corner
    parts.append(_keep_tower(rng))
    parts.append(rubble(lambda x, y: 12.5 * (1 - max(0.0, (x - 29.0) / 9.4) ** 1.6) * (1 - ((y - 23.0) / 16.5) ** 4) + (1.2 if x < 29 else 0), (26.6, 37.6, 9.0, 37.6), rng, n=fdm_pick(34, 16), size=(2.0, 4.0)))
    parts.append(rubble(mound(-33.6, -36.4, 9.0, 5.0, 3.4), (-37.6, -23.0, -37.6, -32.2), rng, n=8, size=(1.6, 2.8)))
    parts += _pebbles([(-14, -36.4), (3, -36.6), (30, -36.2), (-6, 37.2)], rng, (1.4, 2.2))
    parts += _pebbles([(-9.0, -5.0), (-7.6, 2.0), (-12, 4.4), (12.0, -28.6), (32.4, -4.0), (-5.6, -21.6), (-2.6, -2.8)], rng, (1.4, 2.6), KF)
    parts += _pebbles([(22.4, 11.6), (23.0, 30.6), (16.4, 32.4), (-1.0, 31.8), (-31.0, 21.6), (-24.0, 31.4)], rng, (1.4, 2.4), ZT)
    # growth
    parts += [place(creeper([(-12.5, 2.0), (-13.7, 9), (-11.9, 16), (-13.1, 24), (-11.5, 32)], rng), "back", (KW - 17.0) / 2, KW),
              place(creeper([(1.5, 2.0), (2.5, 9), (0.9, 15)], rng), "back", (KW - 17.0) / 2, KW),
              place(creeper([(11.0, 2.0), (10.0, 8), (12.0, 15), (10.6, 21)], rng), "left", -KW, -9.0),
              place(creeper([(-6.0, 2.0), (-5.0, 7), (-6.4, 11)], rng), "right", KW, -13.0)]
    parts += [tuft(x, y, PH, rng) for x, y in ((-37.0 + 0.6, 2.0), (-8, -36.4), (28, -36.4), (6, 37.2), (-34.0, 34.0))]
    parts += [tuft(x, y, KF, rng, 2.4) for x, y in ((-5.0, -31.0), (12.0, -18.6), (32.6, -8.0), (0.4, -13.4))]
    parts += [tuft(x, y, ZT, rng, 2.2) for x, y in ((20.6, 33.0), (6.0, 9.6))]
    m = U(parts) ^ box(-KH, KH, -KH, KH, 0, 120)
    return m


def _keep_debris(rng):
    cx, cy = (WX0 + WX1) / 2, (WY0 + WY1) / 2
    parts = [_heap(cx, cy, 8.3, 7.4, 5.4, KF, rng)]
    parts += [beam((cx - 5.4, cy - 3.4, KF + 2.4), (cx + 5.0, cy + 2.6, KF + 9.4), 2.2, rng, broken=(True, True)),
              beam((cx + 5.0, cy - 3.6, KF + 2.6), (cx - 3.0, cy + 4.0, KF + 7.6), 2.0, rng, broken=(True, True))]
    for a, b, s in ((-4.6, 3.6, 3.6), (0.4, 4.8, 3.0), (4.8, 3.6, 3.2), (6.0, -1.0, 2.8), (1.2, -4.4, 3.8), (-3.6, -5.0, 2.8), (-6.2, -1.0, 3.2), (-1.6, 0.6, 3.4), (2.6, 0.4, 2.6)):
        parts.append(block(cx + a, cy + b, KF + 5.2 - 0.36 * math.hypot(a, b), s, rng))
    return U(parts) ^ box(cx - 9.4, cx + 9.4, cy - 8.6, cy + 6.0 + 2.6, KF, 60)


def broken_keep(seed=212):
    rng = np.random.default_rng(seed)
    return {"base": _keep_base(rng), "debris": _keep_debris(rng)}


broken_keep.open_view = ((), ("debris",))

# ------------------------------------------------------------------ Sunken Library
LX, LY = 31.5, 20.5                 # half width and half depth of the building (outer faces)
TILT = 6.0                          # degrees out of level, right side down
LZ = 8.0                            # height of the floor's middle
Z0L = -7.2                          # foot of the walls below the tilted floor
RIB_R, RIB_Z = 30.0, 22.0           # vault rib radius and springing (above the tilted floor)


def _tilt(m):
    return m.rotate((0, TILT, 0)).translate((0, 0, LZ))


def _floor_z(x):
    return LZ - x * math.tan(math.radians(TILT))


def _books(w, h, d, rng, fill=0.85):
    """Row of books, spines toward -Y, standing on z = 0 with their backs at y = 0."""
    out, x = [], -w / 2
    while x < w / 2 - 0.1:
        b = min(rng.uniform(*fdm_pick((1.0, 1.8), (1.7, 2.6))), w / 2 - x)
        if w / 2 - x - b < fdm_pick(0.9, 1.6):
            b = w / 2 - x
        if rng.uniform() < fill:
            bh, bd = h * rng.uniform(0.62, 0.9), d * rng.uniform(0.6, 0.95)
            out.append(box(x - 0.01, x + b + 0.01, -bd, 0.3, -0.2, bh))
            if not config.FDM and b > 1.2:                               # raised bands on the spine
                out += [box(x + 0.1, x + b - 0.1, -bd - 0.22, 0, bh * f, bh * f + 0.45) for f in (0.25, 0.68)]
        x += b
    return U(out)


def _bookcase(w, h, rng, d=4.8, rows=4, fill=0.85):
    """Bookcase centred on x = 0, back at y = 0, front at -d, standing on z = 0."""
    e = fdm_pick(1.0, 1.4)
    zs = np.linspace(e, h - e, rows + 1)
    m = box(-w / 2, w / 2, -d, 0, 0, h)
    cuts, bk = [], []
    for za, zb in zip(zs[:-1], zs[1:]):
        lo, hi = za + (e / 2 if za > e else 0), zb - (e / 2 if zb < h - e else 0)
        cuts.append(box(-w / 2 + e, w / 2 - e, -d - 1, -1.2, lo, hi))
        bk.append(_books(w - 2 * e, hi - lo, d - 1.5, rng, fill).translate((0, -1.2, lo)))
    cap = box(-w / 2 - 0.5, w / 2 + 0.5, -d - 0.5, 0, h - 1.2, h)
    return U([D(U([m, cap]), cuts)] + bk)


def _book(x, y, z, a, rng, s=1.0, tilt=0.0):
    """Closed book lying flat: boards, and pages set back on three sides."""
    w, l, t = 3.0 * s * rng.uniform(0.9, 1.15), 4.2 * s * rng.uniform(0.9, 1.1), fdm_pick(1.7, 1.8) * rng.uniform(1.0, 1.2)
    m = box(-w / 2, w / 2, -l / 2, l / 2, 0, t)
    if not config.FDM:
        m = D(m, [box(-w / 2 + 0.6, w, -l, l, t * 0.34, t * 0.66) - box(-w, w / 2 - 0.3, -l / 2 + 0.3, l / 2 - 0.3, 0, t)])
    return m.rotate((tilt, tilt * 0.6, a)).translate((x, y, z))


def _open_book(x, y, z, a):
    """Open book: two swelling pages on a cover."""
    s = config.seg(24)
    pages = [(cyl_y(0, 0, 1.0, -1.9, 1.9, s).scale((1.6, 1, 0.75)).translate((k * 1.35, 0, 0.35))) ^ box(-3, 3, -3, 3, 0, 3) for k in (-1, 1)]
    return D(U([box(-3.1, 3.1, -2.2, 2.2, -0.4, fdm_pick(0.5, 0.8))] + pages), [box(-0.12, 0.12, -3, 3, 0.7, 3)] if not config.FDM else []).rotate((0, 0, a)).translate((x, y, z))


def _book_heap(cx, cy, z, n, r, rng):
    """Loose heap of books on a low core."""
    out = [Manifold.sphere(1.0, 20).scale((r * 0.8, r * 0.7, r * 0.42)).translate((cx, cy, z))]
    for k in range(n):
        a, q = rng.uniform(0, 2 * math.pi), r * math.sqrt(rng.uniform(0, 1))
        out.append(_book(cx + q * math.cos(a), cy + q * math.sin(a), z + 0.36 * r * max(0.0, 1 - (q / r) ** 2) - 0.25, rng.uniform(0, 360), rng, tilt=rng.uniform(-18, 18)))
    return U(out)


def _rib(x, side, a1, w=2.4, cut=True):
    """Vault rib springing at RIB_Z from the back (side 1) or front (-1) wall face, up to a1 degrees of its arc."""
    ys = LY - T
    yc = ys - RIB_R
    an = np.radians(np.linspace(-2, a1, max(4, int(a1 / 3))))
    d = 2.6
    poly = [(yc + RIB_R * math.cos(a), RIB_Z + RIB_R * math.sin(a)) for a in an]
    poly += [(yc + (RIB_R + d) * math.cos(a), RIB_Z + (RIB_R + d) * math.sin(a)) for a in an[::-1]]
    inner = [(yc + (RIB_R - 0.8) * math.cos(a), RIB_Z + (RIB_R - 0.8) * math.sin(a)) for a in an]
    inner += [(yc + (RIB_R + 1) * math.cos(a), RIB_Z + (RIB_R + 1) * math.sin(a)) for a in an[::-1]]
    k = fdm_pick(0.7, 0.8)
    m = U([prism(poly, x - w / 2, x + w / 2), prism(inner, x - k, x + k)])              # rib with a roll below
    if cut:
        a = math.radians(a1 - 2)
        p = (x, yc + (RIB_R + 1) * math.cos(a), RIB_Z + (RIB_R + 1) * math.sin(a))
        m = D(m, [halfspace_cut(p, (s * 0.7, -math.sin(a), math.cos(a)), 30.0) for s in (-1, 1)])
    # corbelled springer with a capital, and a shaft stub under it
    cor = Manifold.batch_hull([box(x - 2.0, x + 2.0, ys - 2.4, ys + 0.3, RIB_Z - 1.6, RIB_Z), box(x - 0.8, x + 0.8, ys - 0.2, ys + 0.3, RIB_Z - 6.4, RIB_Z - 6.2)])
    m = U([m, cor, box(x - 2.4, x + 2.4, ys - 2.8, ys + 0.3, RIB_Z - 1.4, RIB_Z)])
    return m if side > 0 else m.mirror((0, 1, 0))


def _chest(rng):
    """Sealed chest facing -Y: banded, padlocked, a chain crossed over it."""
    s = config.seg(28)
    m = U([box(-4.2, 4.2, -2.5, 2.5, 0, 3.6), cyl(0, 0, 0, 2.5, 8.4, s).rotate((0, 90, 0)).translate((-4.2, 0, 0)).scale((1, 1, 0.8)).translate((0, 0, 3.6)) ^ box(-5, 5, -3, 3, 3.5, 9)])
    p = fdm_pick(0.35, 0.5)
    b = [U([box(x - 0.6, x + 0.6, -2.5 - p, 2.5, 0, 3.6), cyl(0, 0, 0, 2.5 + p, 1.2, s).rotate((0, 90, 0)).translate((x - 0.6, 0, 0)).scale((1, 1, 0.8)).translate((0, 0, 3.6)) ^ box(-9, 9, -4, 4, 3.5, 9)])
         for x in (-3.4, 3.4)]
    b.append(box(-4.2, 4.2, -2.5 - p, 0, 3.2, 3.2 + fdm_pick(0.6, 1.0)))
    lock = U([box(-0.95, 0.95, -2.5 - fdm_pick(1.0, 1.2), 0, 1.2, 3.2), D(cyl_y(0, 3.3, 0.95, -2.5 - fdm_pick(0.8, 1.1), 0, s), [] if config.FDM else [cyl_y(0, 3.4, 0.4, -5, -2.6, s)])])
    links = []
    if not config.FDM:
        for sg in (-1, 1):
            for f in np.linspace(0.12, 0.88, 7):
                links.append(Manifold.sphere(1.0, 14).scale((0.62, 0.42, 0.42)).rotate((0, -sg * 24, 0)).translate((-2.9 + 5.8 * f, -2.6, 1.7 + sg * 1.3 * (f - 0.5) * 2)))
    return U([m, lock] + b + links)


def _alcove(rng):
    """Vaulted reading alcove in the back left corner (front face at y = 7): pointed barrel vault under a
    broken stone roof, lectern shelf with an open book, bench, sealed chest."""
    xa, xb, yf, yb = -LX + T - 0.2, -13.6, 7.0, LY - T + 0.2
    w = xb - T - (-LX + T)
    u = (-LX + T + xb - T) / 2
    h, top = 28.0, 32.4
    c = course()
    nc, yi = int(top / c + 0.01), yb - 1.7
    m = box(xa, xb, yf, yb, -0.6, top)
    tex = ashlar_texture(yb - yf, 0, nc * c, rng, quoins=False, drafted=False, course=(c, c), length=fdm_pick((4.0, 6.5), (6.0, 9.0)))
    tex2 = ashlar_texture(xb - xa - 0.4, 0, nc * c, rng, quoins=False, drafted=False, course=(c, c), length=fdm_pick((4.0, 6.5), (6.0, 9.0)))
    m = U([m, place(tex, "right", xb, (yf + yb) / 2), place(tex2, "front", (xa + xb) / 2, yf)])
    brk = [box(xb - 4.6, xb + 3, yf - 3, yf + 4.4, top - c, 60), box(xb - 8.4, xb + 3, yf - 3, yf + 2.2, top - c * 0.55, 60)]
    cor = flags(xa, xb + 0.7, yf - 0.7, yb, top - 1.8, top, rng, 5.0, cracks=0.5)
    m = D(U([m, cor]), [arch_shape("pointed", u, 0, w, h, yf - 3, yi)] + brk)
    vs = voussoirs("pointed", u, 0, w, h, ring=2.0, y0=-0.7).translate((0, yf, 0)) ^ box(xa, xb + 1, 0, 30, 0, 60)
    # inside: bench with an open book under a shelf of books
    ins = [box(u - w / 2 - 0.1, u + w / 2 + 0.1, yi - 3.4, yi + 0.2, -0.5, 7.4), box(u - w / 2 - 0.1, u + w / 2 + 0.1, yi - 4.2, yi + 0.2, 7.4, 8.6),
           _open_book(u - 1.6, yi - 1.9, 8.7, 6), _book(u + 3.8, yi - 1.8, 8.5, 70, rng),
           box(u - w / 2 - 0.1, u + w / 2 + 0.1, yi - 3.0, yi + 0.2, 13.0, 13.0 + fdm_pick(1.0, 1.4)), _books(w - 0.4, 6.0, 2.6, rng, 0.8).translate((u, yi, 13.0 + fdm_pick(1.0, 1.4)))]
    return U([m, vs] + ins + [_chest(rng).rotate((0, 0, -6)).translate((u + 0.2, yf + 2.2, -0.05))])


def _library(rng):
    c = course()
    hx, hy = 1.5 * G, G
    n = fdm_pick(12, 10)
    t = Z0L + n * c
    hs = LY - T
    # everything that sank with the building, in its own level frame
    sunk = [flags(-LX + 1, LX - 1, -LY + 0.6, LY - 1, -1.2, 0, rng, 6.2, cracks=0.45), box(-LX + 0.4, LX - 0.4, -LY + 0.4, LY - 0.4, -14, -0.9)]
    back = wall(2 * LX, Z0L, n, rng, prof=[(-31.5, 21), (-27, 27), (-23, 31), (-19, t), (-6, t), (-2, 33), (4, 32), (8, t), (31.5, t)], parity=1,
                ops=[dict(u=-10.6, z0=23.0, w=7.0, h=10.0, arch=True), dict(u=21.4, z0=13.0, w=1.8, h=10.0)],
                cracks=[[(-1, 32), (0.8, 27), (-1.4, 21), (0.6, 15), (-0.8, 9)], [(14.0, 36), (12.6, 30), (14.8, 24), (13.4, 17)]])
    left = wall(2 * LY, Z0L, n, rng, prof=[(-20.5, t), (-9, t), (-5, 31), (0, 25), (5, 21), (10, 15), (15, 9), (20.5, 5)], parity=2, ops=[dict(u=-0.6, z0=7.0, w=6.4, h=12.0, arch=True)],
                cracks=[[(-8, 34), (-6.6, 28), (-8.6, 22), (-7.0, 15)]])
    right = wall(2 * LY, Z0L, n, rng, prof=[(-20.5, 8), (-14, 6), (-8, 11), (-2, 17), (5, 21), (11, 26), (16, 24), (20.5, 21)],
                 ops=[dict(u=9.6, z0=9.0, w=6.4, h=11.0, arch=True)], cracks=[[(1.0, 19), (2.6, 14), (0.8, 9), (2.2, 5)]])
    front = wall(2 * LX, Z0L, n, rng, prof=[(-31.5, 6), (-27.4, 2), (-26, 0), (-5.4, 0), (-3.4, 4), (-3.2, RIB_Z), (3.2, RIB_Z), (3.4, 6), (8, 3), (17, 3), (18.6, 13), (24.6, 13), (26, 7), (31.5, 9)])
    sunk += [place(back, "back", 0, LY), place(left, "left", -LX, 0), place(right, "right", LX, 0), place(front, "front", 0, -LY)]
    # the pier under the whole rib, with a buttress outside
    sunk.append(box(-3.2, 3.2, -LY + 0.1, -LY + T, Z0L, RIB_Z))
    butt = lambda e: Manifold.batch_hull([box(-1.9 + e, 1.9 - e, -LY - 2.6 + e, -LY + 0.3, -8, 7), box(-1.9 + e, 1.9 - e, -LY - 0.2 + e, -LY + 0.3, 12, 13)])
    sunk.append(D(butt(0), [box(-5, 5, -LY - 5, -LY + 0.1, z, z + gap()) - butt(0.3) for z in np.arange(Z0L + 2 * c, 11, c)]))
    # ribs: one whole, one broken off high, one low; the springer of its other half on the front stub
    apex = math.degrees(math.acos((RIB_R - hs) / RIB_R))
    whole = U([_rib(0.0, s, apex + 6, cut=False) ^ (box(-9, 9, -0.01 if s > 0 else -60, 60 if s > 0 else 0.01, 0, 99)) for s in (1, -1)])
    boss = U([Manifold.sphere(2.3, config.seg(32)).scale((1, 1, 0.75)), Manifold.sphere(1.0, 16).translate((0, 0, -1.7))]).translate((0, 0, RIB_Z + RIB_R * math.sin(math.radians(apex)) + 0.6))
    sunk += [whole, boss, _rib(21.6, 1, 44.0), _rib(-13.0 + 1.6, 1, 27.0)]
    # wall rib between the two back springers, in relief
    wr = D(arch_shape("pointed", 10.8, RIB_Z - 1, 17.0, 15.7, 0, 0.9, grow=1.3), [arch_shape("pointed", 10.8, RIB_Z - 2, 17.0, 16.7, -1, 3)]) ^ box(0, 22, -1, 3, RIB_Z - 1, t - fdm_pick(0.5, 1.5))
    sunk.append(wr.translate((0, hs - 0.6, 0)))
    # bookcases along the back wall, fallen against each other to the right
    yb = hs + 0.25

    def lean(m, w, x, a):                                 # tipped to the right about the lower right corner at x
        return m.translate((-w / 2, 0, 0)).rotate((0, a, 0)).translate((x, yb, -0.1))
    sunk += [_bookcase(9.0, 21.0, rng).translate((24.4, yb, -0.1)), lean(_bookcase(8.6, 20.0, rng, fill=0.7), 8.6, 10.6, 27.0),
             lean(_bookcase(7.6, 16.0, rng, rows=3, fill=0.55), 7.6, -8.2, 61.0)]
    sunk += [_book_heap(4.4, 15.4, 0.0, 12, 4.6, rng), _book_heap(-9.4, 14.6, 0.0, 9, 3.6, rng)]
    sunk.append(_alcove(rng))
    sunk += [_book_heap(26.0, 9.8, 0.0, 15, 4.2, rng), _book_heap(0.2, -12.6, 0.0, 15, 4.2, rng), _book_heap(-0.8, 6.6, 0.0, 9, 3.2, rng)]
    sunk += [_book(x, y, -0.1, a, rng) for x, y, a in ((27.0, -12.4, 20), (26.6, 1.8, 75), (-27.2, 3.4, 100), (12.6, 9.6, 40), (-1.0, 0.0, 15), (17.6, 10.2, 110))]
    # pieces of the third rib on the floor
    seg = _rib(0, 1, 30.0) ^ box(-9, 9, -60, 60, RIB_Z + 3, 99)
    x0, y0, z0, x1, y1, z1 = seg.bounding_box()
    sunk.append(seg.translate((-(x0 + x1) / 2, -(y0 + y1) / 2, -(z0 + z1) / 2)).rotate((0, 90, 24)).translate((25.4, -8.8 - 6.4, 1.0)))
    sunk += [block(x, y, 0.5, s, rng) for x, y, s in ((4.8, -16.8, 3.2), (22.6, -16.4, 2.4), (-5.0, -15.6, 2.4), (28.0, -4.4, 2.8), (-27.4, -15.0, 3.2), (-28.0, -11.4, 2.2))]
    body = _tilt(U(sunk)) ^ box(-hx, hx, -hy, hy, PH - 0.8, 120)
    # level slabs for figures: broken pieces of paving that settled flat
    pads = []
    for px, py, sd in ((-15.2, -6.4, 0), (13.8, -4.6, 1)):
        zp = _floor_z(px) + 0.5
        r = 13.0
        an = np.radians(np.array([4, 40, 71, 104, 139, 178, 214, 251, 283, 322]) + 17 * sd)
        poly = [(px + r / math.cos(math.radians(19)) * math.cos(a), py + r / math.cos(math.radians(19)) * math.sin(a)) for a in an]
        slab = _plan(poly, PH, zp) ^ box(-LX + T + 0.6, LX - T, -LY + 0.6, 30, 0, 60)
        body = D(body, [cyl(px, py, zp, r, 5.0, config.seg(64)) ^ box(-60, 60, -LY + 0.6, 60, 0, 60)])
        q = flags(px - 15, px + 15, py - 15, py + 15, zp - 1.5, zp + 0.001, rng, 7.4, cracks=0.5, sunk=0.0) ^ _plan(poly, 0, 60) ^ box(-LX + T + 0.6, LX - T, -LY + 0.6, 30, 0, 60)
        pads.append(U([slab ^ box(-60, 60, -60, 60, 0, zp - 1.4), q]))
    # earth banked against the walls, highest at the back
    mx, my = hx - LX, hy - LY

    def soil(x, y):
        qx, qy = abs(x) - LX, abs(y) - LY
        q = max(qx / mx, qy / my)
        if max(qx, qy) < -1.4:
            return -1.0
        fl = _floor_z(np.clip(x, -LX, LX)) - PH
        s = np.clip((y + LY) / (2 * LY), 0, 1)
        top = (fl - 0.6) * (1 - s) + (15.0 + 1.6 * math.sin(x * 0.19)) * s
        return top * (1 - np.clip(q, 0, 1) ** 1.25) + 0.5 * math.sin(x * 0.9) * math.sin(y * 1.1 + 1.0) * (1 - np.clip(q, 0, 1)) + 0.1
    bank = rubble(soil, (-hx + 0.6, hx - 0.6, -hy + 0.6, hy - 0.6), rng, n=0, rough=0.3)
    stones = []
    while len(stones) < fdm_pick(52, 24):
        x, y = rng.uniform(-hx + 2.2, hx - 2.2), rng.uniform(-hy + 2.2, hy - 2.2)
        if max(abs(x) - LX, abs(y) - LY) > 0.8:
            stones.append(block(x, y, PH + max(0.3, soil(x, y)), rng.uniform(1.8, 3.4), rng))
    parts = [paving_plate(hx, hy, rng, 6.4), body] + pads + [D(U([bank] + stones), [box(-LX + T, LX - T, -LY + T, LY - T, 0, 60)])]
    # growth
    ivy = [place(creeper([(-22.0, 6), (-20.4, 12), (-22.4, 18), (-21.0, 23)], rng), "back", 0, LY), place(creeper([(6.0, 5), (4.6, 12), (6.6, 19), (5.0, 26)], rng), "back", 0, LY),
           place(creeper([(28.0, 6), (26.8, 13), (28.6, 20), (27.2, 28), (28.4, 33)], rng), "back", 0, LY), place(creeper([(-15.0, 3), (-16, 10), (-14, 17), (-15.6, 25)], rng), "left", -LX, 0),
           place(creeper([(3.0, 1), (4.4, 7), (2.6, 13)], rng), "right", LX, 0), creeper([(1.0, 0), (-0.8, 5), (1.2, 10), (0.0, 16)], rng).translate((0, -LY - 0.05, 0)) ^ box(-2.6, 2.6, -40, 0, 8.5, 60)]
    parts += [_tilt(m) for m in ivy]
    for x, y in ((-20, -23.0), (-8.0, -23.0), (10, -22.8), (27, -22.8), (34.6, -9), (34.8, 12), (18, 23.4), (10, 22.0), (-6, 23.2), (-15, 22.2), (-24, 23.4), (28, 22.4), (-35, 6), (-34.8, -12)):
        parts.append(tuft(x, y, PH + max(0.0, soil(x, y)) - 0.1, rng, 2.8))
    return U(parts) ^ box(-hx, hx, -hy, hy, 0, 120)


def sunken_library(seed=213):
    return {"base": _library(np.random.default_rng(seed))}


sunken_library.open_view = ((),)

# ------------------------------------------------------------------ Drained Bathhouse
BX, BY = 34.0, 22.0                 # half width and half depth (outer faces)
BF = PH + 7.0                       # bath floor
PB = PH + 1.0                       # pool bottom
PX0, PX1, PY0, PY1 = -27.4, 7.4, -18.2, 7.6           # pool
FX0 = -20.2                         # flat bottom starts here, right of the steps
CY = 11.4                           # colonnade line
HX0, HY1 = 13.0, 1.6                # fallen-in floor: x from HX0, y up to HY1


def _fish(p):
    """Mosaic fish in relief p high, swimming +X, about 7.6 long."""
    up = [(3.6, 0.2), (2.6, 1.2), (1.0, 1.75), (-0.6, 1.5), (-2.0, 0.75)]
    body = up + [(-3.9, 2.0), (-3.3, 0.0), (-3.9, -2.0)] + [(x, -y) for x, y in up[::-1]]
    fin = [(0.6, 1.4), (-0.6, 2.7), (-1.4, 1.2)]
    m = U([_plan(body, -0.4, p), _plan(fin, -0.4, p * 0.99)])
    cuts = [cyl(2.2, 0.35, p - 0.3, fdm_pick(0.35, 0.45), 2, 16)]
    if not config.FDM:
        cuts += [sector(1.3, 1.62, 110, 250, p - 0.28, 3).translate((x, 0, 0)) for x in (2.2, 0.8, -0.6)]
    return D(m, cuts)


def _mosaic(cx, cy, z):
    """Star, two fish chasing each other and a ring of waves."""
    p = 0.4
    r = [2.9 if k % 2 == 0 else 1.45 for k in range(16)]
    star = _plan([(r[k] * math.cos(math.pi * k / 8), r[k] * math.sin(math.pi * k / 8)) for k in range(16)], -0.4, p)
    parts = [star]
    for a in (0, 180):
        parts.append(_fish(p).translate((0, -6.2, 0)).rotate((0, 0, a + 28)))
    ring = cyl(0, 0, -0.4, 11.6, 0.4 + p, config.seg(96)) - cyl(0, 0, -1, 10.5, 3, config.seg(96))
    nw = fdm_pick(16, 12)
    waves = [_plan([(10.7, -1.3), (10.7, 1.6), (9.7, 1.3), (9.0, 0.5), (9.3, -0.2), (9.9, 0.1)], -0.4, p * 0.99).rotate((0, 0, 360.0 * k / nw)) for k in range(nw)]
    return U(parts + [ring] + waves).translate((cx, cy, z))


def _pool(rng):
    """Pool lining: bottom with the mosaic, steps at the left, scummy water in the front right corner."""
    fx, fy = (FX0 + PX1) / 2, (PY0 + PY1) / 2
    g = 0.3
    bed = box(PX0 - 0.5, PX1 + 0.5, PY0 - 0.5, PY1 + 0.5, PH - 0.5, PB)
    lines = [] if config.FDM else [box(x - g / 2, x + g / 2, PY0, PY1, PB - 0.22, PB + 1) for x in np.arange(FX0 + 1.9, PX1 - 0.6, 1.9)] + \
        [box(FX0, PX1, y - g / 2, y + g / 2, PB - 0.22, PB + 1) for y in np.arange(PY0 + 1.9, PY1 - 0.6, 1.9)]
    mos = _mosaic(fx, fy, PB)
    ck = [(FX0, 3.0), (-15.0, 1.0), (-11.6, 3.4), (-7.4, 0.6), (-4.0, 2.4), (-2.0, 1.2)]
    lost = [_plan([(-17.6, 7.7), (-17.0, 4.6), (-13.4, 3.6), (-10.6, 5.0), (-9.0, 7.7)], PB - 0.25, PB + 2)]            # tesserae gone in the back left
    m = D(U([D(bed, lines), mos]), [_plan_crack(ck, fdm_pick(0.5, 0.7), PB - 0.5, PB + 2)] + lost)
    parts = [m]
    # steps down from the left, two of them chipped
    rs = (BF - PB) / 4
    for k in range(3):
        x0 = PX0 + 2.4 * k
        s = U([box(PX0 - 0.5, x0 + 2.4, PY0 - 0.5, PY1 + 0.5, PB - 0.5, BF - rs * (k + 1)), box(PX0, x0 + 2.7, PY0 - 0.2, PY1 + 0.2, BF - rs * (k + 1) - fdm_pick(0.7, 1.2), BF - rs * (k + 1))])
        y = (-9.0, 2.6, -3.0)[k]
        parts.append(D(s, [halfspace_cut((x0 + 2.0, y, BF - rs * (k + 1)), (1.0, 0.0, 0.9), 20.0) ^ box(x0, x0 + 9, y - 2.2, y + 1.6, 0, 40)]))
    # water
    st = 1.2 if config.QUALITY == "draft" else 0.45
    xs = np.linspace(-3.0, PX1 + 0.3, int(10.7 / st))
    ys = np.linspace(-3.2, PY1 + 0.3, int(11.1 / st))
    X, Y = np.meshgrid(xs, ys, indexing="ij")
    zw = PB + 1.3
    rr = np.hypot(X - 5.6, Y - 4.8)
    W = hfield(xs, ys, zw + fdm_pick(0.12, 0.2) * np.sin(rr * 2.6), PB - 0.3)
    shore = [(8.0, -2.4), (4.6, -3.0), (2.8, -1.2), (0.2, -0.4), (-0.8, 2.0), (-2.6, 3.8), (-2.2, 6.0), (-2.9, 8.4), (8.0, 8.4)]
    parts.append(W ^ _plan(shore, 0, 30))
    pads = [(4.4, 0.8, 1.7, 30), (1.0, 4.0, 1.5, 200), (4.4, 5.2, 1.3, 100)]
    for x, y, r, a in pads:                                                                   # lily pads
        pd = D(cyl(0, 0, -0.6, r, 0.6 + fdm_pick(0.5, 0.6), config.seg(28)), [_plan([(0.2, 0), (3, -0.9), (3, 0.9)], 0, 3)])
        parts.append(pd.rotate((0, 0, a)).translate((x, y, zw)))
    parts += [tuft(2.6, 6.4, zw - 0.1, rng, 4.6), tuft(6.4, 3.0, zw - 0.1, rng, 3.8), tuft(-0.8, 6.4, zw - 0.1, rng, 3.4)]
    fr = U([Manifold.sphere(1.0, 18).scale((1.15, 0.9, 0.75)).translate((0, 0, 0.5)), Manifold.sphere(0.65, 16).translate((0.95, 0, 0.8))]
           + [Manifold.sphere(0.34, 10).translate((1.05, s * 0.4, 1.35)) for s in (-1, 1)] + [Manifold.sphere(1.0, 12).scale((0.75, 0.4, 0.45)).translate((-0.6, s * 0.95, 0.25)) for s in (-1, 1)])
    parts.append(fr.scale((1.15,) * 3).rotate((0, 0, -120)).translate((4.6, 0.6, zw + fdm_pick(0.4, 0.5))))
    return U(parts)


def _hypocaust(rng):
    """Brick pillars that carried the heated floor, and what is left of the floor on them."""
    parts = [box(HX0 - 0.5, BX - T + 0.3, -BY + T - 0.3, HY1 + 0.5, PH - 0.5, PB)]
    a, cap = fdm_pick(1.15, 1.4), fdm_pick(1.65, 1.9)
    zc = BF - 2.0
    edge = [(HX0 - 0.4, HY1 + 0.5), (BX - T + 0.3, HY1 + 0.5), (BX - T + 0.3, -12.4), (28.2, -11.4), (26.8, -7.4), (22.6, -6.2), (19.4, -7.6), (16.8, -5.0), (HX0 - 0.4, -5.8)]
    parts.append(flags(HX0 - 1, BX, -14, HY1 + 1, zc, BF, rng, 5.4, cracks=0.4) ^ _plan(edge, 0, 60))
    for i, x in enumerate((15.6, 20.2, 24.8, 29.4)):
        for j, y in enumerate((-17.0, -12.6, -8.2, -3.8)):
            under = j == 3 or (i == 3 and j == 2)
            z1 = zc + 0.1 if under or (j == 2 and i != 1) else PB + rng.choice(fdm_pick((1.7, 2.6, 3.4, 5.0), (2.2, 3.2, 5.0)))
            pl = box(-a, a, -a, a, PB - 0.3, z1)
            if not config.FDM:
                pl = D(pl, [box(-3, 3, -3, 3, z, z + 0.25) - box(-a + 0.25, a - 0.25, -a + 0.25, a - 0.25, z - 1, z + 1) for z in np.arange(PB + 1.1, z1 - 0.7, 1.35)])
            pl = U([pl, box(-cap, cap, -cap, cap, PB - 0.3, PB + fdm_pick(0.6, 0.9))] + ([box(-cap, cap, -cap, cap, zc - 0.8, zc + 0.1)] if z1 > zc else []))
            parts.append(pl.rotate((0, 0, 0 if under else rng.uniform(-9, 9))).translate((x, y, 0)))
    # slabs of the floor that fell in between them
    for x, y, s, r in ((22.6, -14.8, 5.0, (16, 10, 20)), (17.8, -10.4, 4.0, (-14, 16, 60)), (27.2, -15.4, 4.2, (12, -18, 5))):
        parts.append(box(-s / 2, s / 2, -s * 0.4, s * 0.4, -0.9, 0.9).rotate(r).translate((x, y, PB + 1.7)))
    parts += [block(x, y, PB + 0.5, s, rng) for x, y, s in ((18.0, -18.0, 2.2), (30.4, -18.6, 2.6), (25.0, -10.4, 2.0), (14.4, -14.8, 1.9))]
    return U(parts)


def _bath_arch(rng):
    """The one whole arch of the colonnade, on two columns, with some of the wall it carried."""
    xa, xb, r = -24.0, -8.6, 1.8
    u, zs = (xa + xb) / 2, BF + 20.0
    c = course()
    w = xb - xa - 2 * r - 0.4
    t = 3.0
    n = fdm_pick(4, 3)
    L = xb - xa + 4.6
    top = zs + n * c
    sp = wall(L, zs, n, rng, t=t, inset=0.0, quoins=False, prof=[(-L / 2, zs + c), (-L / 2 + 3, top - c), (-L / 2 + 6, top), (3, top), (6, top - c), (L / 2, zs + 1.01 * c)])
    hole = arch_shape("round", 0, zs - 2, w, w / 2 + 2, -4, t + 4)
    v = voussoirs("round", 0, zs - 0.8, w, w / 2 + 0.8, ring=2.4, y0=-0.7, y1=0.4, imposts=False)
    m = U([D(sp, [hole]), v, v.mirror((0, 1, 0)).translate((0, t, 0))])
    m = m.translate((u, CY - t / 2, 0))
    cols = [column(x, CY, BF - 0.05, zs + 0.05, r) for x in (xa, xb)]
    return U([m] + cols)


def _basin(x, y, z):
    """Cracked round basin on a pedestal."""
    s = config.seg(56)
    m = U([cyl(0, 0, 0, 2.6, 1.0, s), cyl(0, 0, 0.9, 1.6, 3.0, s), cyl(0, 0, 3.2, 1.6, 3.0, s, r2=4.7), cyl(0, 0, 6.19, 4.7, 1.2, s)])
    bowl = Manifold.sphere(1.0, s).scale((3.4, 3.4, 2.9)).translate((0, 0, 7.6))
    m = D(m, [bowl, _plan_crack([(-5, -0.6), (-3.2, 0.4), (-1.2, -0.5), (0.4, 0.3)], fdm_pick(0.45, 0.6), 5.8, 9), halfspace_cut((3.4, -2.4, 6.6), (1.0, -0.7, 0.7), 20.0)])
    return m.translate((x, y, z - 0.05))


def _bathhouse(rng):
    c = course()
    hx, hy = 1.5 * G, G
    n = fdm_pick(11, 9)
    t = PH + n * c
    parts = [paving_plate(hx, hy, rng)]
    # floor, cut out for the pool and the fallen-in corner; coping round the pool
    fl = flags(-BX + 1, BX - 1, -BY + 1, BY - 1, PH - 0.5, BF, rng, 5.8, cracks=0.3)
    cop = box(PX0 - 1.6, PX1 + 1.6, PY0 - 1.3, PY1 + 1.6, BF - 1.0, BF + 0.5)
    g = gap()
    cop = D(cop, [box(x - g / 2, x + g / 2, -40, 40, BF + 0.1, BF + 2) for x in np.arange(PX0 + 2.0, PX1, fdm_pick(4.6, 6.4))] + [box(-40, 40, y - g / 2, y + g / 2, BF + 0.1, BF + 2) for y in np.arange(PY0 + 3.0, PY1, fdm_pick(4.6, 6.4))]
            + [halfspace_cut((-3.0, PY0, BF + 0.2), (0.3, 1.0, 1.0), 20.0) ^ box(-5.4, 0.2, -30, 0, 0, 40), halfspace_cut((PX1 - 0.4, -2.0, BF), (-1.0, 0.2, 1.0), 20.0) ^ box(0, 20, -4.6, 0.4, 0, 40)])
    hole = box(PX0, PX1, PY0, PY1, PB - 0.2, 60)
    side = [] if config.FDM else [box(PX0 - 0.25, PX1 + 0.25, PY0 - 0.25, PY1 + 0.25, z, z + 0.3) for z in (PB + 2.2, PB + 4.0)]
    if not config.FDM:
        side += [box(x, x + 0.3, PY0 - 0.25, PY1 + 0.25, PB + 0.2, PB + 4.0) for x in np.arange(FX0 + 2.0, PX1 - 1, 3.4)] + [box(FX0, PX1 + 0.25, y, y + 0.3, PB + 0.2, PB + 4.0) for y in np.arange(PY0 + 2.6, PY1 - 1, 3.4)]
    parts.append(D(U([fl, cop]), [hole, box(HX0, BX - T, -BY + T, HY1, PB - 0.1, 60)] + side))
    parts += [_pool(rng), _hypocaust(rng)]
    # walls: back and left stand, the right one is broken down toward the front, the front to a stub
    win = [dict(u=-x, z0=24.9, w=7.0, h=11.4, arch=True) for x in (-20.0, -4.0, 12.0)]
    back = wall(2 * BX, PH, n, rng, prof=[(-34, 27), (-30, 31), (-24, 35), (-19, t), (-3, t), (0, t - c), (9, t - c), (12, t), (34, t)], parity=1, ops=win,
                cracks=[[(-4.4, 40), (-3.0, 33), (-5.0, 26), (-3.4, 19), (-4.8, 11), (-3.6, 4)], [(13.0, 41), (11.6, 36), (13.4, 30), (11.8, 22)]])
    door = dict(u=5.0, z0=BF, w=13.0, h=30.0, arch=True, door=True)
    left = wall(2 * BY, PH, n, rng, prof=[(-22, t), (13.4, t), (15.6, t - c), (18, 31), (22, 24)], parity=2, ops=[door], cracks=[[(-8.6, 40), (-7.0, 34), (-9.0, 27), (-7.4, 19)]])
    right = wall(2 * BY, PH, n, rng, prof=[(-22, 13), (-17, 10), (-11, 13), (-5, 17), (2, 21), (8, 27), (14, 33), (18, 31), (22, 27)],
                 ops=[dict(u=-9.0, z0=PB, w=6.4, h=6.4, arch=True, door=True), dict(u=8.4, z0=13.5, w=6.0, h=10.4, arch=True)], cracks=fdm_pick([[(-1.0, 20), (0.8, 15), (-0.8, 10), (0.6, 4)]], []))
    front = wall(2 * BX, PH, n, rng, prof=[(-34, 22), (-30, 17), (-26, 13), (-19, 11), (-8, 10), (0, 11), (6, 14), (12, 18), (16, 14), (21, 10), (28, 10), (31, 14), (34, 12)])
    # clothes niches in the inner face of the back wall
    nic = U([U([box(x - 2.0, x + 2.0, -1, 1.0, 14.6, 18.6), cyl_y(x, 18.6, 2.0, -1, 1.0, config.seg(28))]) for x in (-28.6, -22.8, -17.0, -11.2, -5.4, 0.4, 6.2)])
    back = place(back, "back", 0, BY)
    back = D(back, [nic.translate((0, BY - T, 0))])
    parts += [back, place(left, "left", -BX, 0), place(right, "right", BX, 0), place(front, "front", 0, -BY)]
    # bench under the niches, on three brackets' worth of blocks
    bn = U([box(-BX + 1, 9.6, BY - T - 3.2, BY - T + 0.3, BF - 0.5, BF + 3.0), box(-BX + 1, 10.0, BY - T - 3.7, BY - T + 0.3, BF + 3.0, BF + 4.2)])
    bn = D(bn, [box(x - g / 2, x + g / 2, 0, BY - T - 2.8, BF, BF + 3.0) for x in np.arange(-26, 8, 5.8)] + [halfspace_cut((7.6, BY - T - 3.0, BF + 3.8), (1.0, -0.8, 0.9), 20.0)])
    parts.append(bn)
    # doorsteps
    parts += [box(-hx + 0.2, -BX + 1, -5.0 - 7.6, -5.0 + 7.6, PH - 0.3, PH + 2.3), box(-BX - 2.0, -BX + 1, -5.0 - 7.0, -5.0 + 7.0, PH - 0.3, PH + 4.6),
              box(-BX - 0.3, -BX + T + 0.5, -5.0 - 6.4, -5.0 + 6.4, PH, BF)]
    # stoke-hole apron on the right
    parts.append(box(BX - 0.5, hx - 0.6, -13.6, -4.4, PH - 0.3, PB))
    # colonnade: a whole arch, then stumps
    parts += [_bath_arch(rng), column_stump(7.4, CY + 0.4, BF, 13.0, 1.9, rng), column_stump(22.6, CY, BF, 6.4, 1.9, rng), column_stump(10.6, -17.0, BF, 9.0, 1.8, rng), drum(11.0, 5.4, BF, 1.9, 6.0, 12, rng),
              drum(25.4, 7.6, BF, 1.9, 4.4, 70, rng)]
    parts.append(_basin(15.4, 15.2, BF))
    # collapse in the back right corner, spill in front, camp ash
    parts.append(rubble(mound(31.0, 19.0, 7.4, 7.6, 7.0), (22.6, 32.2, 11.6, 20.2), rng, n=fdm_pick(15, 8), size=(1.8, 3.2), z=BF, rough=0.2))
    parts.append(rubble(mound(31.0, -24.4, 8.0, 3.6, 3.4), (20.0, 37.6, -25.0, -20.4), rng, n=9, size=(1.6, 2.6)))
    parts.append(rubble(mound(37.0, 17.0, 4.0, 9.0, 4.4), (32.4, 37.6, 7.0, 24.6), rng, n=10, size=(1.6, 2.8)))
    parts += _pebbles([(-30, -23.8), (-16, -23.8), (-4, -23.8), (9, -23.8), (-24, 23.8), (-2, 23.8), (16, 23.8), (36.2, -18), (-36.2, 14)], rng, (1.4, 2.2))
    parts += _pebbles([(-29.4, 10.4), (-3.0, 11.0), (1.8, 13.4), (18.6, 4.4), (10.6, -9.0), (-29.6, 16.0 - 2.4)], rng, (1.4, 2.4), BF)
    parts += _pebbles([(-16.8, -16.0), (-12.6, 5.8), (-15.0, 5.0), (4.6, -16.0)], rng, (1.6, 2.6), PB)
    # growth
    parts += [place(creeper([(-21.0, 2.0), (-19.8, 8), (-21.6, 15), (-20.2, 21), (-21.4, 26)], rng), "back", 0, BY), place(creeper([(27.0, 2.0), (28.4, 9), (26.6, 17), (28.2, 25), (27.0, 33)], rng), "back", 0, BY),
              place(creeper([(3.0, 2.0), (4.2, 8), (2.6, 13)], rng), "back", 0, BY), place(creeper([(-15.0, 2.0), (-16.2, 10), (-14.6, 18), (-16.0, 27)], rng), "left", -BX, 0),
              place(creeper([(4.0, 2.0), (3.0, 8), (4.6, 14)], rng), "right", BX, 0), place(creeper([(-22.0, 2.0), (-23.0, 6), (-21.8, 9)], rng), "front", 0, -BY)]
    parts += [tuft(x, y, PH, rng) for x, y in ((-34.6, -23.4), (-10, -23.8), (14, -23.8), (-14, 23.8), (8, 23.8), (36.2, 1.6), (-36.2, 19.4))]
    parts += [tuft(x, y, BF, rng, 2.4) for x, y in ((-29.8, 5.0), (3.4, 10.0), (28.8, 4.4), (19.6, 18.0))]
    return U(parts) ^ box(-hx, hx, -hy, hy, 0, 120)


def bathhouse(seed=214):
    return {"base": _bathhouse(np.random.default_rng(seed))}


bathhouse.open_view = ((),)


RUIN_CIVIC = {
    "ruin_broken_keep": ("Broken Keep", (3, 3), broken_keep),
    "ruin_sunken_library": ("Sunken Library", (3, 2), sunken_library),
    "ruin_bathhouse": ("Drained Bathhouse", (3, 2), bathhouse),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/ruin_civic.py",
#  "items": [
#   {"id": "village:ruin_bathhouse", "name": "Drained Bathhouse", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/ruin_bathhouse.jpg", "function": "bathhouse",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_broken_keep", "name": "Broken Keep", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/ruin_broken_keep.jpg", "function": "broken_keep",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_sunken_library", "name": "Sunken Library", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/ruin_sunken_library.jpg", "function": "sunken_library",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}}
#  ]}
# ///
