"""Jungle Temple City (#120), batch 5: Sacred Sinkhole (#133), Liana Bridge (#134), River Canoe Landing (#135).

A collapsed limestone sinkhole: a layered rim round a pool, a stair down the inner wall, roots hanging over the edge to
the water and a masonry offering platform. The rock is one SDF mesh; every wall stands on the plate. Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from detailkit.sdf import Func, Noise3
from village.jungle_kit import (G, PH, Surface, _tube, ball, bloom, bowl, brazier, broadleaf, course_joints, fern, flags, garland, hull, inset,
                                jaguar_mask, jar, lathe, leaf, liana, on_side, polar, rock, root, sag, serpent_band, side_len, step_fret, stone_head,
                                sun_disk, tier, vine)
from village.vkit import D, U, box, cyl, cyl_x, cyl_y, rod

SIDES = ("front", "right", "back", "left")
ZWAT = PH + 1.4                                                       # water surface
ZRIM = ZWAT + 18.2                                                    # rim


def _wall(a0, a1, r0, r1, z0, z1, n=5):
    """Ring sector between the angles a0 < a1 (0 = front, 90 = right)."""
    A = np.linspace(a0, a1, n + 1)
    return U([hull([(*polar(0, 0, r, a), z) for a in (p, q) for r in (r0, r1) for z in (z0, z1)]) for p, q in zip(A[:-1], A[1:])])


def sacred_pool(seed=133):
    """Sacred Sinkhole (#133), 3x3, one piece."""
    rng = np.random.default_rng(seed)
    hx = 1.5 * G - 0.2
    n1, n2, n3 = Noise3(9.0, seed), Noise3(3.2, seed + 1), Noise3(1.3, seed + 2)
    beds = np.array([0, 2.6, 5.9, 8.2, 11.6, 14.0, 17.3, 99]) + PH   # bed boundaries
    ins = np.array([0.6, -0.5, 0.7, -0.2, 0.9, 0.0, -0.7])           # how far each bed stands into the pool

    def fn(X, Y, Z):
        rho = np.sqrt(X * X + Y * Y)
        w = 1.7 * n1(X, Y, 0 * Z) + 0.5 * n2(X, Y, Z * 0.4) + 0.2 * n3(X, Y, Z)
        k = np.clip(np.searchsorted(beds, Z + 0.35 * n1(X, Y, 0 * Z), side="right") - 1, 0, 6)
        e = np.abs(Z - beds[k])
        e = np.minimum(e, np.abs(beds[np.minimum(k + 1, 7)] - Z))
        joint = 0.5 * np.clip(1 - e / 0.45, 0, 1)                     # weathered bedding joints
        rin = 25.6 + w - ins[k] + joint
        zz = np.clip((beds[k] - PH) / (ZRIM - PH), 0, 1)
        rout = 50.0 - 16.4 * zz ** 0.55 + 1.2 * w - joint
        top = ZRIM + 0.35 * n2(X, Y, 0 * Z) * np.clip((rho - 27) / 2, 0, 1)
        side = hx - 1.4 - 3.4 * zz - 0.7 * (1 + n2(X, Y, Z * 0.4)) - joint      # the beds also step in along the plate edges
        ring = np.maximum(np.maximum(rin - rho, np.maximum(rho - rout, np.maximum(np.abs(X), np.abs(Y)) - side)), Z - top) * 0.8
        ripple = 0.22 * np.cos(np.sqrt((X - 5) ** 2 + (Y + 4) ** 2) * 1.9) * np.clip(1 - np.sqrt((X - 5) ** 2 + (Y + 4) ** 2) / 17, 0.25, 1)
        g = np.where(rho < 32, ZWAT + ripple, PH + 0.5 + 0.7 * n2(X, Y, 0 * Z))
        ed = np.minimum(hx - np.abs(X), hx - np.abs(Y))
        return np.maximum(np.minimum(ring, (Z - g) * 0.8), -ed)

    base = rock([("add", Func(fn, (-hx, -hx, -1.0), (hx, hx, ZRIM + 2.0)), 0.0)], 0.32) ^ box(-hx, hx, -hx, hx, 0, 200)
    # stair down the inner wall, from the rim at the left back to a landing at the front
    n, a0, a1 = 14, -142.0, -22.0
    da = (a1 - a0) / n
    dz = (ZRIM - ZWAT - 1.0) / n
    ri, ro = 19.6, 28.6
    steps = [_wall(a0 + k * da - 0.2, a0 + (k + 1) * da, ri, ro, 1.0, ZRIM - (k + 1) * dz, 2) for k in range(n)]
    steps.append(_wall(a1 - 0.2, a1 + 26, ri - 1.6, ro, 1.0, ZWAT + 1.0, 4))
    clear = [_wall(a0 + k * da, a0 + (k + 1) * da + 0.01, ri - 1, 27.0, ZRIM - (k + 1) * dz, 60, 2) for k in range(n)] + [_wall(a1, a1 + 26, ri - 2, 26.6, ZWAT + 1.0, 60, 4)]
    base = U([base - U(clear), U(steps)])
    g = fdm_pick(0.35, 0.55)
    # treads split into two blocks; blocks in the open side of the stair
    cut = []
    for k in range(n):
        zt, a = ZRIM - (k + 1) * dz, a0 + (k + 0.5) * da
        rm = 23.4 if k % 2 else 22.4
        cut.append(_wall(a - da / 2, a + da / 2, rm - g / 2, rm + g / 2, zt - 0.35, zt + 0.5, 1))
        for z in np.arange(ZWAT + 3.6, zt - 1.6, 3.6):
            cut.append(_wall(a - da / 2 - 0.1, a + da / 2 + 0.1, ri - 2, ri + 0.3, z - g / 2, z + g / 2, 1))
        if k % 2:
            cut.append(_wall(a - 0.6, a + 0.6, ri - 2, ri + 0.3, ZWAT + 0.4, zt - 1.2, 1))
    base = D(base, cut)
    # rim paving: a flagged landing where the stair starts, two carved posts beside it
    lx, ly = polar(0, 0, 29.6, a0 - 9)
    base = U([base, D(cyl(lx, ly, ZRIM - 1.5, 4.4, 2.0, 40), [flags(lx - 5, lx + 5, ly - 5, ly + 5, ZRIM + 0.5, rng, 3.4)])])
    posts = []
    for a, r in ((a0 - 1.0, 31.4), (a1 + 27, 24.4)):
        px, py = polar(0, 0, r, a)
        z = ZRIM - 0.4 if r > 30 else ZWAT
        b = U([box(-1.9, 1.9, -1.9, 1.9, z - 0.6, z + 9.0), hull([(x, y, z + q) for q, e in ((9.0, 1.9), (9.6, 2.5), (10.8, 2.5), (12.6, 0.9)) for x in (-e, e) for y in (-e, e)])])
        b = U([b] + [on_side(step_fret(0, z + q, 1.15, -0.5, 0.4, 1 if s in ("front", "left") else -1), s, (-1.9, 1.9, -1.9, 1.9)) for s in SIDES for q in (2.6, 6.2)])
        posts.append(b.rotate((0, 0, a)).translate((px, py, 0)))
    # offering platform on a masonry pier at the back edge, standing in the water
    R = (-9.0, 9.0, 16.4, 34.4)
    ZP = ZRIM + 4.0
    pier = D(box(*R, 0.5, ZP - 1.4), [on_side(course_joints(side_len(s, R), ZWAT + 0.4, ZP - 1.4, rng, 4.2, 6.4), s, R) for s in SIDES])
    cap = [hull([(x, y, z) for z, e in ((ZP - 2.2, 0.0), (ZP - 1.4, -0.8), (ZP, -0.8)) for r in (inset(R, e),) for x in r[:2] for y in r[2:]])]
    plat = D(U([pier] + cap), [flags(*inset(R, 0.3), ZP, rng, 4.8)])
    det = [on_side(sun_disk(0, ZWAT + 13.4, 5.4, -1.2, 0.4), "front", R), on_side(serpent_band(-7.6, 7.6, ZWAT + 4.6, 4.2, -0.9, 0.4), "front", R)]
    det += [on_side(jaguar_mask(-3.6, ZWAT + 18.0 - 3.8, 3.0, -1.3, 0.4), "right", R), on_side(jaguar_mask(3.6, ZWAT + 18.0 - 3.8, 3.0, -1.3, 0.4), "left", R)]
    det += [on_side(step_fret(u, ZRIM - 2.0, 1.7, -0.7, 0.4, 1 if u > 0 else -1), "back", R) for u in (-5.6, 0.0, 5.6)]
    st = [box(9.0, 9.0 + 1.9 * (3 - k), 25.4, 32.0, ZRIM - 1.5, ZRIM + k + 1.0) for k in range(3)]     # three steps up from the rim
    A = (-3.8, 3.8, 22.6, 27.2)                                       # altar
    alt = [box(*inset(A, 0.7), ZP - 0.3, ZP + 4.0), box(*A, ZP - 0.3, ZP + 1.0), hull([(x, y, z) for z, e in ((ZP + 3.2, 0.7), (ZP + 3.9, 0.0), (ZP + 5.2, 0.0)) for r in (inset(A, e),) for x in r[:2] for y in r[2:]]), on_side(step_fret(0, ZP + 2.1, fdm_pick(1.0, 1.2), -0.4, 0.4), "front", inset(A, 0.7))]
    alt += [bowl(-1.9, 24.9, ZP + 5.2, 1.6, 1.4), jar(1.9, 24.9, ZP + 5.2, 1.5, 3.6), brazier(-6.6, 19.0, ZP - 0.1, 5.4, 2.0), brazier(6.6, 19.0, ZP - 0.1, 5.4, 2.0), jar(-6.4, 31.8, ZP, 2.0, 5.2), bowl(-2.4, 31.6, ZP, 1.7, 1.5)]
    alt.append(garland([p + np.array([0, -0.2, 0]) for p in sag((-3.6, 22.7, ZP + 4.6), (3.6, 22.7, ZP + 4.6), 1.6, 6)], (0, -1, 0)))
    m = U([base, plat] + posts + det + st + alt)
    sf = Surface(m)

    def inner(a, z):
        """Point on the inner wall at angle a and height z."""
        d = np.array([*polar(0, 0, 1.0, a), 0.0])
        return sf.cast([(0.0, 0.0, z)], d)[0]

    ov, lit = [], []
    for a, r0, out in ((24, 1.5, 36), (47, 1.9, 40), (66, 1.3, 35), (88, 1.8, 36), (112, 1.4, 38), (134, 1.6, 40)):
        P = [h[0] for h in sf.down([polar(0, 0, r, a + (r - 27) * 0.7) for r in np.arange(out, 26.2, -1.5)]) if h and h[0][2] > ZRIM - 3]
        ha = [inner(a, z)[0] for z in np.arange(ZRIM - 1.6, ZWAT + 0.6, -1.6)]
        rmin = min(math.hypot(*p[:2]) for p in ha) - 0.3 * r0        # hangs clear of the lower beds, plumb to the water
        lip = [np.array([*polar(0, 0, rmin + 0.8, a), ZRIM + 0.1])]
        hang = [np.array([*polar(0, 0, rmin - 0.5 * math.sin(2.2 * i), a + 1.6 * math.sin(1.1 * i + a)), z]) for i, z in enumerate(np.linspace(ZRIM - 1.6, ZWAT - 0.6, 9))]
        P = P + lip + hang
        ov.append(_tube([tuple(p) for p in P], np.linspace(r0, max(0.55 * r0, fdm_pick(0.65, 0.8)), len(P)), 12))
        for i in (2, 4, 6):                                           # side roots back into the wall
            b = a + (7 if i % 4 else -7)
            q = inner(b, hang[i][2] + 2.4)
            if q and a > 30:
                ov.append(_tube([tuple(hang[i]), tuple((hang[i] + q[0]) / 2 + (0, 0, 0.5)), tuple(q[0])], [r0 * 0.6, fdm_pick(0.65, 0.75), fdm_pick(0.6, 0.75)], 10))
    for a, zs in ((35, (20, 14, 9)), (78, (19, 12, 7)), (101, (20, 15, 10, 6)), (123, (19, 13, 9)), (12, (19, 13, 8))):         # creepers on the inner wall
        H = [h for h in (inner(a + 2.5 * math.sin(z * 0.8), z) for z in np.arange(zs[0], zs[-1], -1.5)) if h]
        c = [q + 0.1 * nn for q, nn in H]
        ov.append(_tube([tuple(p) for p in c], [fdm_pick(0.6, 0.75)] * len(c)))
        for i in range(1, len(H) - 1, 2):
            s = np.cross(H[i][1], (0, 0, 1.0)) * (1 if i % 4 == 1 else -1)
            ov.append(leaf(H[i][0] + s * 1.0, H[i][1], s + np.array([0, 0, -0.5]), 3.0, 2.1))
    # strangler stump on the rim
    tx, ty = polar(0, 0, 30.6, 40)
    ov.append(lathe([(0, -1.5), (3.6, -1.5), (2.7, 1.4), (2.3, 5.0), (2.5, 9.0), (1.5, 9.0), (1.1, 6.6), (0, 6.6)], tx, ty, ZRIM, 9))
    ov += [root(sf, [polar(tx, ty, 1.5, b), polar(tx, ty, 5.0, b + 9), polar(tx, ty, l, b - 5)], None, 1.6, 0.8) for b, l in ((20, 8.6), (80, 9.0), (150, 8.6), (285, 7.6))]
    # rim and slopes
    for a, r, kind, L in ((8, 30.4, 0, 3.8), (62, 31.4, 1, 3.8), (98, 30.6, 0, 3.4), (142, 32.0, 1, 3.6), (-60, 31.2, 0, 3.8), (-84, 32.0, 1, 3.4), (-104, 31.4, 0, 3.2), (-34, 30.8, 1, 3.8), (-10, 31.6, 0, 3.2)):
        h = sf.down([polar(0, 0, r, a)])[0]
        ov.append((fern if kind else broadleaf)(*h[0], L, rng))
    for sx, sy in ((-1, -1), (1, -1), (1, 1), (-1, 1)):
        for ox, oy, kind in ((33.6, 33.6, 0), (33.2, 26.4 if sy < 0 else 27.0, 1)):
            h = sf.down([(sx * ox, sy * oy)])[0]
            if h:
                ov.append((fern if kind else broadleaf)(*h[0], 3.6, rng))
    ov += [vine(sf, p, rng, a) for a, p in ((0, [(-14, 3), (-11, 9), (-15, 15), (-12, 21)]), (0, [(12, 3), (16, 9), (13, 16), (15, 21)]), (90, [(-8, 3), (-4, 10), (-8, 20)]), (90, [(17, 3), (14, 10), (18, 19)]),
                                            (180, [(-22, 3), (-19, 10), (-22, 18)]), (180, [(20, 3), (17, 9), (20, 18)]), (-90, [(-18, 3), (-14, 9), (-18, 19)]), (-90, [(8, 3), (12, 10), (9, 20)]))]
    ov += [root(sf, p, a, 1.8, 0.8) for a, p in ((0, [(1, 21), (-2, 14), (2, 8), (-1, 2.6)]), (90, [(5, 21), (8, 13), (4, 7), (7, 2.6)]), (-90, [(-6, 21), (-3, 13), (-7, 7), (-4, 2.6)]))]
    # pool: lily pads with a flower, offerings on the landing and in the shallows
    for x, y, r, fl in ((7.5, 6.0, 2.6, 1), (12.0, 1.4, 2.1, 0), (2.4, 10.4, 2.2, 0), (9.6, -9.4, 2.4, 1), (-9.0, 8.0, 2.3, 1), (-12.4, 3.2, 1.8, 0)):
        pad = cyl(x, y, ZWAT - 0.8, r, 1.5, 28) - hull([(x, y, z) for z in (0, 9)] + [(*polar(x, y, 5, q), z) for q in (20 * x, 20 * x + 34) for z in (0, 9)])
        ov.append(U([pad, bloom((x, y, ZWAT + 0.6), (0, 0, 1), 1.7)]) if fl else pad)
    bx, by = polar(0, 0, 21.4, a1 + 12)
    ov += [bowl(bx, by, ZWAT + 1.0, 1.6, 1.4), jar(*polar(0, 0, 24.0, a1 + 7), ZWAT + 1.0, 1.5, 3.8)]
    for _ in range(26):
        h = sf.down([polar(0, 0, rng.uniform(27.5, 34), rng.uniform(-125, 145))])[0]
        if h and h[1][2] > 0.8:
            gg = rng.uniform(2.6, 3.8)
            lit.append(leaf(h[0], h[1], (rng.normal(), rng.normal(), 0), gg, gg * 0.6))
    return {"sinkhole": U([m] + ov + lit) ^ box(-1.5 * G + 0.05, 1.5 * G - 0.05, -1.5 * G + 0.05, 1.5 * G - 0.05, 0, 200)}


sacred_pool.open_view = ((),)                                         # high views down to the water
sacred_pool.open_el = 58.0

# ------------------------------------------------------------------ shared: river water
def _ripples(X, Y, n, amp=0.2, wave=3.8):
    """Ripple height on water flowing along Y: crests across the flow, broken up by noise."""
    return amp * np.sin(2 * math.pi * (Y + 1.6 * n(X * 0.6, Y, 0 * X)) / wave) * (0.65 + 0.35 * np.cos(X * 0.37 + Y * 0.11))


def _ledges(z, step=1.8):
    """Bedding ledges: mostly level, with a short riser every `step` mm of height."""
    q = z / step
    f = q - np.floor(q)
    return step * (np.floor(q) + np.clip((f - 0.62) / 0.38, 0, 1))


# ------------------------------------------------------------------ Liana Bridge
def rope_bridge(seed=134):
    """Liana Bridge (#134), 3x1, one piece: a slat deck on twisted liana cables across a ravine between two carved
    abutments, each with a stone guardian head on an anchor post."""
    rng = np.random.default_rng(seed)
    hx, hy = 1.5 * G - 0.2, 0.5 * G - 0.2
    n1, n2, n3 = Noise3(7.0, seed), Noise3(2.6, seed + 1), Noise3(1.2, seed + 2)
    ZW, ZG, ZL, ZD = PH + 0.8, PH + 7.0, PH + 12.0, PH + 24.0          # water, bank, lower abutment top, deck level
    XA = 21.6                                                         # ravine face of the lower abutment
    boulders = ((-3.6, -7.4, 2.6, 1.6), (4.2, 3.0, 2.1, 1.3), (-1.0, 8.6, 1.8, 1.1), (5.6, -9.6, 1.6, 0.9))

    def fn(X, Y, Z):
        z0 = 0 * X
        xc = 1.4 * np.sin(Y * 0.16 + 0.5)                             # the river bends a little
        t = np.clip((np.abs(X - xc) - 7.0) / 14.5, 0, 1)
        sl = ZW - 1.3 + (ZG - ZW + 1.3) * t ** 0.75 + 1.3 * n1(X, Y, z0) * np.sin(math.pi * t) + 0.45 * n2(X, Y, z0) * t
        ld = _ledges(sl + 0.5 * n2(X, Y, z0 + 9))
        k = np.clip(np.sin(math.pi * t) * 1.4, 0, 1)
        land = sl * (1 - 0.6 * k) + ld * 0.6 * k + 0.15 * n3(X, Y, z0)
        for bx, by, br, bh in boulders:                               # boulders in the stream
            q = np.clip(1 - ((X - bx) ** 2 + (Y - by) ** 2) / br ** 2, 0, 1)
            land = np.maximum(land, ZW - 0.6 + (bh + 0.3 * n3(X, Y, z0)) * np.sqrt(q) - 0.6 * (q == 0))
        water = ZW + _ripples(X, Y, n2, 0.2)
        h = np.maximum(land, water)
        ed = np.minimum(hx - np.abs(X), hy - np.abs(Y))
        return np.maximum((Z - h) * 0.75, -ed)

    ground = rock([("add", Func(fn, (-hx, -hy, -1.0), (hx, hy, ZG + 3.5)), 0.0)], 0.3) ^ box(-hx, hx, -hy, hy, 0, 200)
    # abutments: a sloped-and-panelled lower step, then a coursed block carrying the deck
    stone, carve = [], []
    for s in (-1, 1):
        r1 = (XA, hx) if s > 0 else (-hx, -XA)
        lo = tier((*r1, -hy, hy), PH + 1.0, ZL, "mixed", rng)
        a = 0.45 * 0.4 * (ZL - PH - 1.0) - 0.9                         # how far the lower step's top is inset
        R = (XA + a, hx - a, -hy + a, hy - a) if s > 0 else (-hx + a, -XA - a, -hy + a, hy - a)
        blk = box(*R, ZL - 0.4, ZD)
        cut = [on_side(course_joints(side_len(q, R), ZL, ZD - 2.2, rng, 4.0, 6.6), q, R) for q in SIDES]
        cut.append(flags(*inset(R, 0.4), ZD, rng, 4.6))
        cor = hull([(x, y, z) for z, e in ((ZD - 2.4, 0.0), (ZD - 1.6, -0.8), (ZD, -0.8)) for r in (inset(R, e),) for x in r[:2] for y in r[2:]])
        stone += [lo, D(U([blk, cor]), cut)]
        inner = "left" if s > 0 else "right"                          # the face over the ravine
        L = side_len("front", R)
        carve += [on_side(sun_disk(0, ZL + 6.0, 3.4, -1.1, 0.4), inner, R)]
        if not config.FDM:                                            # FDM: plain faces and cornice (the masks and hooks are too fine)
            carve += [on_side(jaguar_mask(-s * L * 0.18 if q == "front" else s * L * 0.18, ZL + 5.2, 2.9, -1.2, 0.4), q, R) for q in ("front", "back")]
            carve += [on_side(step_fret(u, ZD - 1.2, 1.2, -0.4, 0.4, 1 if u > 0 else -1), q, inset(R, -0.8)) for q in ("front", "back") for u in np.linspace(-L / 2 + 2.6, L / 2 - 2.6, 3)]
        carve.append(on_side(serpent_band(-hy + a + 1.6, hy - a - 1.6, ZL + 1.4, 2.0, -0.7, 0.4), inner, R))
    XB = XA + 0.45 * 0.4 * (ZL - PH - 1.0) - 0.9                     # ravine face of the upper block, where the deck leaves the stone
    base = U([ground] + stone + carve)
    # deck: slats on two deck cables, sagging S between the abutments
    S, XP = 3.4, 34.4                                                 # sag, anchor post centres
    zb = lambda x: ZD - S * max(0.0, 1 - (x / XB) ** 2)
    dzb = lambda x: 2 * S * x / XB ** 2 if abs(x) < XB else 0.0
    TS, WS, YS = 1.2, 2.0, 10.4                                        # slat thickness, width, half length
    slats, wraps = [], []
    xs = np.arange(-31.0, 31.01, 2.6)
    for i, x in enumerate(xs):
        k = math.hypot(1, dzb(x))
        t, nv = np.array([1, dzb(x)]) / k, np.array([-dzb(x), 1]) / k
        p = np.array([x, zb(x)])
        ya, yb = -YS - rng.uniform(0, 0.5), YS + rng.uniform(0, 0.5)
        tw = rng.uniform(-0.25, 0.25)                                 # slats lie a little askew
        c = [(*(p + u * t + v * nv),) for u in (-WS / 2, WS / 2) for v in (0.0, TS)]
        slats.append(hull([(cx + (tw if y > 0 else -tw), y, cz) for cx, cz in c for y in (ya, yb)]))
        for y in (-9.0, 9.0):                                         # lashing over the cable
            wraps.append(hull([(q[0], y + w, q[1]) for q in [p + u * t + v * nv for u in (-WS / 2 - 0.45, WS / 2 + 0.45) for v in (-1.6, TS + 0.45)] for w in (-0.5, 0.5)]))
    cab = []
    for y in (-9.0, 9.0):
        xs_c = np.linspace(-31.0, 31.0, 41)
        pts = [(XP * -1, y * 1.03, ZD + 1.2), (-32.0, y, ZD + 0.2)] + [(x, y, zb(x) - 0.55) for x in xs_c] + [(32.0, y, ZD + 0.2), (XP, y * 1.03, ZD + 1.2)]
        cab.append(liana(pts))
    # anchor posts: one plain post and one head post on each abutment (heads on opposite corners, facing the bridge)
    posts, heads = [], []
    for s in (-1, 1):
        for q in (-1, 1):
            yc = q * 9.3
            pr = (s * XP - 2.0, s * XP + 2.0, yc - 1.9, yc + 1.9)
            headed = (q == -s)
            top = ZD + (12.4 if headed else 13.0)
            p = box(*pr, ZD - 0.5, top)
            if not config.FDM:                                        # jointed shaft (plain in FDM)
                p = D(p, [on_side(box(-1.2, 1.2, -1, 0.3, z, z + 0.35), f, pr) for f in SIDES for z in (ZD + 4.6, ZD + 8.4)])
            bands = [box(*inset(pr, -0.45), z - 0.7, z + 0.7) for z in (ZD + 1.2, ZD + 11.0)]
            if headed:
                hd = stone_head(s * XP, q * 8.6, top - 0.3, 3.2, 90 * -s)
                heads += [hd, hull([(x, y, z) for z, e in ((top - 1.6, 0.0), (top - 0.4, 1.0), (top + 0.4, 1.0)) for x in (pr[0] - e, pr[1] + e) for y in (pr[2] - e, pr[3] + e)])]
            else:
                cap = hull([(x, y, z) for z, e in ((top - 0.1, 0.5), (top + 0.9, 0.5), (top + 2.6, -1.0)) for x in (pr[0] - e, pr[1] + e) for y in (pr[2] - e, pr[3] + e)])
                fr = [on_side(step_fret(0, ZD + 6.5, fdm_pick(1.0, 1.4), -0.5, 0.3, f), side, pr) for side, f in (("front", 1), ("back", -1), ("left", 1), ("right", -1))]
                posts += [cap] + fr
            posts += [p] + bands
    # hand cables, and a zigzag net of thin lianas between each hand cable and the slat ends
    Sh, ZH = 4.4, ZD + 11.0
    zh = lambda x: ZH - Sh * max(0.0, 1 - (x / 31.0) ** 2)
    rail, net, lv = [], [], []
    rn = fdm_pick(0.5, 0.6)
    for q in (-1, 1):
        y = q * 11.0
        xs_h = np.linspace(-31.0, 31.0, 41)
        rail.append(liana([(-XP, q * 9.3, ZH), (-32.6, q * 10.6, ZH)] + [(x, y, zh(x)) for x in xs_h] + [(32.6, q * 10.6, ZH), (XP, q * 9.3, ZH)]))
        zx = np.arange(-30.0, 30.01, 3.0)
        pts = [(x, q * 10.55, zb(x) + TS - 0.3) if i % 2 == 0 else (x, q * 10.85, zh(x) - 0.4) for i, x in enumerate(zx)]
        net.append(_tube(pts, [rn] * len(pts), 8))
        for x in (-XB, XB):
            net.append(_tube([(x, q * 10.55, zb(x) + TS - 0.3), (x, q * 10.85, zh(x) - 0.4)], [rn] * 2, 8))
        for j, x in enumerate(np.arange(-27.0, 28.0, fdm_pick(4.5, 9.0))):   # living lianas: leaves sprout along the hand cables
            d = 1 if j % 2 else -1
            pz = zh(x) + 0.5
            lv.append(leaf((x, q * 11.4, pz), (0, q * 0.5, 0.85), (d, q * 0.15, -0.4), 2.8, 1.7))
            if j % 3 == 0 and not config.FDM:
                lv.append(leaf((x + 1.2 * d, q * 11.0, zh(x + 1.2 * d) + 0.9), (0, 0, 1), (d, -q * 0.4, 0.2), 2.4, 1.5))
    m = U([base] + slats + wraps + cab + posts + heads + rail + net + lv)
    # overgrowth: creepers on the abutments, roots over the step, plants on the ravine slopes, leaf litter
    sf = Surface(U([base] + posts))
    ov = []
    for s in (-1, 1):
        for ang in fdm_pick((0, 180), ()):                            # FDM: no creepers on the faces at the tile edge
            f = 1 if ang == 0 else -1                                 # face-local u is +x seen from the front, -x from the back
            for u0, ph in ((s * 24.4, 0.0), (s * 34.4, 1.0)):
                ov.append(vine(sf, [(f * (u0 + 0.8 * math.sin(z * 0.5 + ph)), z) for z in np.arange(ZD - 2.8, ZL + 0.4, -2.2)], rng, ang))
        ov.append(root(sf, [(s * (XA - 0.4), -7.0), (s * (XA - 2.4), -6.0), (s * (XA - 5.0), -4.4), (s * (XA - 8.0), -2.6)], None, 1.5, 0.75))
        ov.append(root(sf, [(s * (XA - 0.4), 7.6), (s * (XA - 3.0), 8.2), (s * (XA - 6.4), 9.4)], None, 1.3, 0.7))
        for x, y, kind, L in fdm_pick(((15.6, -6.6, 1, 4.0), (18.4, 2.4, 0, 3.6), (14.0, 8.8, 1, 3.4), (12.4, -1.6, 0, 3.0), (19.4, -10.2, 0, 3.4), (11.2, 5.4, 1, 3.0)),
                                      ()):                            # FDM: no plants on the ledged slopes
            h = sf.down([(s * x, -s * y)])[0]
            if h:
                ov.append((fern if kind or config.FDM else broadleaf)(*h[0], L, rng))
    for y in fdm_pick((-10.4, -3.8, 4.6, 10.6), (-6.0, 7.0)):         # reeds and broadleaf at the water's edge
        for s in (-1, 1):
            h = sf.down([(s * 8.6 + 1.2 * math.sin(y), y)])[0]
            if h:
                ov.append(broadleaf(*h[0], 3.4, rng, 6, 1.4, 70))
    for _ in range(fdm_pick(8, 0)):                                  # FDM: no litter on the slopes (thin wedges)
        x, y = rng.choice((-1, 1)) * rng.uniform(9.5, 20.5), rng.uniform(-11.5, 11.5)
        h = sf.down([(x, y)])[0]
        if h and h[1][2] > 0.75 and ZW + 0.6 < h[0][2] < ZG + 1.5:
            g = rng.uniform(2.4, 3.4)
            ov.append(leaf(h[0], h[1], (rng.normal(), rng.normal(), 0), g, g * 0.6))
    return {"bridge": U([m] + ov) ^ box(-hx, hx, -hy, hy, 0, 200)}


rope_bridge.open_view = ((),)                                         # high views onto the deck and down into the ravine
rope_bridge.open_el = 50.0

# ------------------------------------------------------------------ River Canoe Landing
def dugout(L=30.0, W=6.6, H=3.6):
    """Dugout canoe along X with its keel at z = 0: a log hollowed to a thin wall, with solid raised ends ending in a
    prow knob, and a low thwart left standing amidships."""
    wt = fdm_pick(1.1, 1.5)
    T = np.array([-1, -0.9, -0.7, -0.35, 0, 0.35, 0.7, 0.9, 1])
    Wf = np.array([0.3, 0.62, 0.88, 0.98, 1, 0.98, 0.88, 0.62, 0.3])
    Zb = np.array([1.3, 0.55, 0.15, 0.0, 0.0, 0.0, 0.15, 0.55, 1.3])
    Zt = np.array([0.7, 0.35, 0.1, 0.0, 0.0, 0.0, 0.1, 0.35, 0.7]) + H

    def sec(x, w, zb, zt, k=10):
        zm = zb + (zt - zb) * 0.5
        pts = [(x, w * math.sin(th), zm - (zm - zb) * math.cos(th)) for th in np.linspace(-math.pi / 2, math.pi / 2, k + 1)]
        return pts + [(x, -w, zt), (x, w, zt)]

    S = [sec(t * L / 2, f * W / 2, b, h) for t, f, b, h in zip(T, Wf, Zb, Zt)]
    out = U([hull(a + b) for a, b in zip(S[:-1], S[1:])])
    cut = []
    for side in (-1, 1):
        ti = np.array([0.08, 0.35, 0.7]) * side
        I = [sec(t * L / 2, np.interp(t, T, Wf) * W / 2 - wt, np.interp(t, T, Zb) + wt, H + 3) for t in ti]
        cut += [hull(a + b) for a, b in zip(I[:-1], I[1:])]
    cut.append(box(-0.1 * L / 2, 0.1 * L / 2, -W, W, H - 1.0, H + 3))                 # the thwart stands 1 mm low
    knob = [ball(q * L / 2 * 0.95, 0, H + 0.75, fdm_pick(0.9, 1.0), (1.3, 1, 1), 14) for q in (-1, 1)]
    return U([D(out, cut)] + knob)


def paddle(a, b, n, Lb=None, Wb=2.4):
    """Paddle from the grip end a to the blade tip b; the leaf-shaped blade lies in the plane with normal n."""
    a, b = np.asarray(a, float), np.asarray(b, float)
    L = float(np.linalg.norm(b - a))
    d = (b - a) / L
    n = np.asarray(n, float) - np.dot(n, d) * d
    n /= np.linalg.norm(n)
    w = np.cross(d, n)
    Lb = Lb or 0.38 * L
    t = fdm_pick(0.7, 1.1)
    r = config.r_haft(0.5)
    out = [rod(a, b - d * Lb * 0.8, r, 12), rod(a - w * 1.1, a + w * 1.1, r, 12)]
    out.append(hull([b - d * Lb * (1 - u) + w * q * v * Wb / 2 + n * e * t / 2 for u, v in ((0.0, 0.3), (0.18, 0.85), (0.55, 1.0), (0.85, 0.7), (1.0, 0.12))
                     for q in (-1, 1) for e in (-1, 1)]))
    return U(out)


def fish_trap(L=8.0, R=2.6):
    """Funnel fish trap, mouth at z = 0 and the closed tip up along +Z: woven ribs and hoops, a funnel into the mouth."""
    w = fdm_pick(0.9, 1.3)
    prof = [(0, 0), (R, 0), (R, 0.6), (R * 0.95, L * 0.3), (R * 0.6, L * 0.75), (0.8, L), (0, L)]
    rz = lambda z: float(np.interp(z, [p[1] for p in prof[1:]], [p[0] for p in prof[1:]]))
    m = [lathe(prof, 0, 0, 0, 28)]
    m += [lathe([(rz(z) - 0.6, z - 0.45), (rz(z) + 0.35, z - 0.3), (rz(z) + 0.35, z + 0.3), (rz(z) - 0.6, z + 0.45)], 0, 0, 0, 28) for z in (0.45, L * 0.42, L * 0.8)]
    rw = fdm_pick(0.6, 1.0)
    for k in range(9):
        a = 2 * math.pi * k / 9
        c, s_ = math.cos(a), math.sin(a)
        zs = (0.6, L * 0.3, L * 0.6, L * 0.88)
        for z0, z1 in zip(zs[:-1], zs[1:]):
            m.append(hull([((rz(z) + e) * c - q * s_, (rz(z) + e) * s_ + q * c, z) for z in (z0, z1) for e in (-0.4, 0.28) for q in (-rw / 2, rw / 2)]))
    m.append(ball(0, 0, L, fdm_pick(0.8, 1.0), seg=12))
    return D(U(m), [lathe([(0, -0.1), (R - w, -0.1), (fdm_pick(0.8, 1.0), L * 0.45), (0, L * 0.45)], 0, 0, 0, 28)])


def _net(x0, x1, y, ztop, zlo, sagz, rng, sp=2.6):
    """Fishing net hung to dry in the plane y between x0 and x1, from ztop down to a bottom cord that dips to zlo in the
    middle: a diamond mesh of strands at 45 degrees (prints without supports), border cords and floats."""
    rn = fdm_pick(0.42, 0.55)
    xc, hw = (x0 + x1) / 2, (x1 - x0) / 2
    zb = lambda x: zlo + sagz * ((x - xc) / hw) ** 2
    X = np.linspace(x0, x1, 13)
    region = hull([(x, y + q, z) for x in X for q in (-1, 1) for z in (zb(x), ztop)])
    H = ztop - zlo + 2.0
    rods = [rod((c, y, zlo - 1), (c + H, y, zlo - 1 + H), rn, 8) for c in np.arange(x0 - H - sp, x1 + sp, sp * math.sqrt(2))]
    rods += [rod((c, y, zlo - 1), (c - H, y, zlo - 1 + H), rn, 8) for c in np.arange(x0 - sp, x1 + H + sp, sp * math.sqrt(2)) + 0.9]
    out = [U(rods) ^ region]
    out.append(_tube([(x, y, zb(x)) for x in X], [rn * 1.25] * len(X), 8))
    out += [_tube([(x, y, zb(x)), (x, y, ztop)], [rn * 1.25] * 2, 8) for x in (x0, x1)]
    out.append(_tube([(x0, y, ztop), (x1, y, ztop)], [rn * 1.25] * 2, 8))
    out += [ball(x, y, zb(x) - 0.2, fdm_pick(0.7, 0.8), (1.4, 1, 0.9), 12) for x in np.arange(x0 + 1.6, x1 - 1.0, 3.2)]       # floats
    return U(out)


def canoe_landing(seed=135):
    """River Canoe Landing (#135), 3x1, one piece: a river along the left end, a muddy bank rising to the forest floor,
    a pole jetty with a dugout moored beside it, a second dugout hauled out on rollers, fish traps and two nets drying."""
    from village.swamp_walks import _coil
    rng = np.random.default_rng(seed)
    hx, hy = 1.5 * G - 0.2, 0.5 * G - 0.2
    n1, n2, n3 = Noise3(6.0, seed), Noise3(2.2, seed + 1), Noise3(0.9, seed + 2)
    ZW, ZB, ZJ = PH + 1.0, PH + 4.6, PH + 5.6                          # water, forest floor, jetty deck
    xsh = lambda Y: -4.0 - 0.28 * Y                                   # shore line
    path = [(1.6, 5.4), (4.2, 3.2), (6.6, 1.4), (9.4, -0.2), (12.0, -1.4)]
    prints = []
    for i, ((ax, ay), (bx, by)) in enumerate(zip(path[:-1], path[1:])):         # bare footprints from the jetty to the canoe
        a = math.atan2(by - ay, bx - ax)
        q = 0.9 * (1 if i % 2 else -1)
        prints.append((ax - q * math.sin(a), ay + q * math.cos(a), a))
    puddles = ((7.2, 5.8, 2.6, 1.6), (3.0, -8.6, 2.0, 1.3))

    def fn(X, Y, Z):
        z0 = 0 * X
        sx = X - xsh(Y) - 1.6 * n1(z0, Y, z0)
        t = np.clip((sx + 3.0) / 17.0, 0, 1)
        land = ZW - 0.9 + (ZB - ZW + 0.9) * t * t * (3 - 2 * t)
        mud = np.clip(1 - (sx - 7.0) / 5.0, 0, 1)
        land = land + (0.12 + 0.5 * (1 - mud)) * (n1(X, Y, z0) + 0.5 * n2(X, Y, z0)) + 0.1 * mud * n3(X, Y, z0)
        land = land - 0.55 * np.exp(-((Y + 5.8) / 1.5) ** 2) * np.clip(sx / 2, 0, 1) * np.clip((9.0 - X) / 2, 0, 1)      # drag rut
        for px, py, a in prints:
            u = (X - px) * math.cos(a) + (Y - py) * math.sin(a)
            v = -(X - px) * math.sin(a) + (Y - py) * math.cos(a)
            land = land - 0.3 * np.sqrt(np.clip(1 - (u / 1.1) ** 2 - (v / 0.55) ** 2, 0, 1))
        for px, py, rx, ry in puddles:
            q = ((X - px) / rx) ** 2 + ((Y - py) / ry) ** 2
            land = land - 0.5 * np.clip((1 - q) / 0.25, 0, 1)
        water = ZW + _ripples(X, Y, n2, 0.18)
        h = np.maximum(land, water)
        ed = np.minimum(hx - np.abs(X), hy - np.abs(Y))
        return np.maximum((Z - h) * 0.75, -ed)

    ground = rock([("add", Func(fn, (-hx, -hy, -1.0), (hx, hy, ZB + 2.5)), 0.0)], 0.3) ^ box(-hx, hx, -hy, hy, 0, 200)
    gs = Surface(ground)
    gz = lambda x, y: gs.down([(x, y)])[0][0][2]
    out = [ground]
    # pole jetty: deck poles across two stringers on piles; the land end rests on the bank, a log step below it
    JY0, JY1 = -2.6, 11.6
    rp = fdm_pick(0.8, 0.85)
    for x in np.arange(-35.8, 0.5, 1.7):
        out.append(cyl_y(x, ZJ - rp, rp, JY0 - rng.uniform(0, 0.4), JY1 + rng.uniform(0, 0.4), 14))
    zs = ZJ - 2.6
    for y in (-1.4, 10.4):
        out.append(cyl_x(y, zs, 1.1, -36.6, 2.4, 20))
        for x in (-35.4, -25.4, -15.4, -5.6):
            top = ZJ + 3.4 if x < -30 else ZJ - 1.0
            out += [cyl(x, y, 0.5, 1.15, top - 0.5, 16), cyl(x, y, zs - 0.7, 1.5, 1.4, 16)]
            if x < -30:
                out += [ball(x, y, top, 1.15, (1, 1, 0.6), 16), cyl(x, y, ZJ + 1.4, 1.5, 1.2, 16)]
    out.append(cyl_y(3.8, gz(3.8, 4.5) + 0.7, 1.4, 0.6, 8.4, 18))
    # dugout moored beside the jetty, paddles inside
    wt = fdm_pick(1.1, 1.5)
    za = ZW - 1.3
    out.append(dugout(31.0, 6.6, 3.6).translate((-20.8, -8.2, za)))
    out += [paddle((-31.0, -8.6, za + wt + 0.5), (-15.0, -7.6, za + wt + 0.5), (0, 0, 1)), paddle((-11.0, -7.4, za + wt + 0.9), (-24.0, -8.8, za + wt + 1.2), (0, 0.3, 1))]
    out.append(_tube(sag((-36.0, -8.2, za + 4.2), (-35.4, -1.4, ZJ + 2.2), 1.6, 6), [fdm_pick(0.5, 0.6)] * 7, 8))
    # second dugout hauled out onto two log rollers
    g1, g2 = gz(13.6, -5.8), gz(30.4, -5.8)
    out += [cyl_y(x, g + 0.6, 1.2, -9.8, -1.8, 18) for x, g in ((13.6, g1), (30.4, g2))]
    tilt = math.degrees(math.atan2(g2 - g1, 16.8))
    out.append(dugout(29.0, 6.4, 3.5).rotate((0, -tilt, 0)).translate((22.0, -5.8, (g1 + g2) / 2 + 1.4)))
    zc = (g1 + g2) / 2 + 1.4 + wt + 0.5
    out.append(paddle((15.0, -6.6, zc + 0.3), (29.0, -5.0, zc + 0.9), (0, 0, 1)))
    # fish traps: two standing on the jetty, one lying on the mud
    out += [fish_trap(8.4, 2.6).translate((-31.0, 7.4, ZJ - 0.25)), fish_trap(6.8, 2.1).translate((-26.8, 9.4, ZJ - 0.25))]
    out.append(fish_trap(8.0, 2.4).rotate((0, 90, 0)).rotate((0, 0, 12)).translate((12.0, 3.2, min(gz(12.0, 3.2), gz(19.0, 4.6)) + 2.4 * 0.62)))
    out += [jar(-33.4, 1.6, ZJ - 0.2, 1.8, 4.6), _coil(-21.4, 8.4, ZJ - 0.2, 2.6, 3)]
    # drying frame: three posts, a cross pole and two nets
    zt = PH + 21.4
    for x in (6.4, 20.8, 35.2):
        out += [cyl(x, 10.2, gz(x, 10.2) - 1.0, 0.95, zt - gz(x, 10.2) + 2.2, 16), ball(x, 10.2, zt + 1.2, 1.0, seg=14), cyl(x, 10.2, zt - 1.2, 1.3, 2.4, 16)]
    out.append(cyl_x(10.2, zt, 0.8, 5.0, 36.6, 16))
    out += [_net(7.8, 19.4, 10.2, zt - 0.5, PH + 9.6, 2.2, rng), _net(22.2, 33.8, 10.2, zt - 0.5, PH + 10.4, 1.8, rng)]
    out.append(paddle((35.2, 9.0, PH + 15.6), (36.0, 4.2, gz(36.0, 4.2) + 0.2), (1, 0, 0)))
    m = U(out)
    # plants: reeds at the shore, ferns and broadleaf on the forest floor, leaf litter
    sf = Surface(m)
    ov = []
    for x, y, L in ((-0.4, -11.2, 3.6), (0.6, -10.2, 3.0), (-2.0, -3.8, 3.2), (-6.2, 12.0, 3.0)):
        h = sf.down([(x, y)])[0]
        if h:
            ov.append(broadleaf(*h[0], L, rng, 7, 0.9, 74))
    for x, y, kind, L in ((4.8, 10.8, 1, 3.6), (36.2, 1.8, 0, 3.6), (28.0, 5.4, 1, 3.4), (13.4, 9.0, 0, 3.0), (36.4, -11.4, 1, 3.0), (24.0, 1.2, 0, 2.8)):
        h = sf.down([(x, y)])[0]
        if h:
            ov.append((fern if kind else broadleaf)(*h[0], L, rng))
    for _ in range(30):
        x, y = rng.uniform(9.0, 37.0), rng.uniform(-12.0, 12.0)
        h = sf.down([(x, y)])[0]
        if h and h[1][2] > 0.8 and ZB - 0.8 < h[0][2] < ZB + 1.2:
            g = rng.uniform(2.4, 3.4)
            ov.append(leaf(h[0], h[1], (rng.normal(), rng.normal(), 0), g, g * 0.6))
    return {"landing": U([m] + ov) ^ box(-hx, hx, -hy, hy, 0, 200)}


canoe_landing.open_view = ((),)
canoe_landing.open_el = 50.0


JUNGLE_WATER = {"jungle_sacred_pool": ("Sacred Sinkhole", (3, 3), sacred_pool),
                "jungle_rope_bridge": ("Liana Bridge", (3, 1), rope_bridge),
                "jungle_canoe_landing": ("River Canoe Landing", (3, 1), canoe_landing)}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jungle_water.py",
#  "items": [
#   {"id": "village:jungle_canoe_landing", "name": "River Canoe Landing", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/jungle_canoe_landing.jpg", "function": "canoe_landing",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_rope_bridge", "name": "Liana Bridge", "kind": "building", "grid_w": 3, "grid_h": 1, "preview": "dnd-minis/previews/village/jungle_rope_bridge.jpg", "function": "rope_bridge",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_sacred_pool", "name": "Sacred Sinkhole", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/jungle_sacred_pool.jpg", "function": "sacred_pool",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}}
#  ]}
# ///
