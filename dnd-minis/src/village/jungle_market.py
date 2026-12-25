"""Jungle Temple City (#120), batch 4: Plaza Market (#130), Cacao House (#131), Featherworker's Workshop (#132).

  thatch_roof, kerb       palm-thatch hip roof on a rectangle of walls or beams, and the kerb that centers it. The roof
                          is hollow at its own pitch, so it prints upright without supports.
  cane_house              pole-and-cane walls on a jointed stone plinth, with a corbelled door and windows.
  feather, feather_shield, headdress, parrot, comal, pod      goods and furnishings.

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.jungle_kit import (PH, Surface, bowl, brazier, broadleaf, corbel, corbel_frame, course_joints, fern, flags, frustum, hull, inset,
                                jaguar_mask, jar, jungle_plate, leaf, litter, metate, on_side, root, serpent_band, side_len, step_fret, sun_disk, vine)
from village.ud_kit import ball, lathe, polar, stool, turn
from village.vkit import D, U, box, cyl, cyl_x, cyl_y, rod

SIDES = ("front", "right", "back", "left")
WALL = 2.4
KERB = 1.4


# ------------------------------------------------------------------ thatch
def kerb(B, zw, wall=WALL):
    """Locating kerb on the inner edge of a wall ring with outside B and top zw."""
    I = inset(B, wall)
    return U([box(*inset(I, -KERB), zw - 0.3, zw + 0.7), frustum(inset(I, -KERB), zw + 0.69, inset(I, -KERB + 0.3), zw + 1.0)]) - box(*I, zw - 1, zw + 2)


def thatch_roof(B, zw, rng, over=2.6, pitch=50.0, wall=WALL, hc=3.2, gap=0.35):
    """Palm-thatch hip roof resting on the wall ring B at zw: overlapping courses with frond grooves, a bound ridge
    bundle with crossed poles, hollow inside at the roof pitch."""
    tp = math.tan(math.radians(pitch))
    r0 = inset(B, -over)
    hd = min(r0[1] - r0[0], r0[3] - r0[2]) / 2
    H = (hd - 1.6) * tp
    n = max(2, int(round(H / hc)))
    zs = np.linspace(zw, zw + H, n + 1)
    A = lambda z: inset(r0, (z - zw) / tp)
    lip, drip = fdm_pick(0.9, 1.1), 0.5
    sp, dep = fdm_pick(1.9, 3.0), fdm_pick(0.4, 0.45)
    body, cut = [], []
    for k, (a, b) in enumerate(zip(zs[:-1], zs[1:])):
        lo, hi = (inset(A(a), -drip) if k else r0), A(b)
        body += [frustum(lo, a, lo, a + lip), frustum(lo, a + lip - 0.01, hi, b)]
        d = hi[0] - lo[0]
        for s in SIDES:
            L = side_len(s, lo)
            m = max(1, int(L / sp))
            for i in range(m):
                u = -L / 2 + (i + 0.5) * L / m + rng.uniform(-0.25, 0.25) * sp
                v = u + rng.uniform(-0.5, 0.5)
                if abs(u) > L / 2 - 0.9 or abs(v) > L / 2 - d - 0.4:
                    continue
                e = dep + 0.35
                sec = lambda w, y, z: [(w - e, y - 0.35, z), (w + e, y - 0.35, z), (w, y + dep, z)]
                cut.append(on_side(U([hull(sec(u, 0, a - 0.1) + sec(u, 0, a + lip)), hull(sec(u, 0, a + lip) + sec(v, d, b))]), s, lo))
    h0 = inset(B, wall - KERB - gap)
    Dv = min(h0[1] - h0[0], h0[3] - h0[2]) / 2 - 0.5
    hollow = [box(*h0, zw - 1, zw + 1.3), frustum(h0, zw + 1.29, inset(h0, Dv), zw + 1.3 + Dv * tp)]
    # ridge: bound bundle and crossed poles along the long side
    zt = zw + H
    xc, yc = (r0[0] + r0[1]) / 2, (r0[2] + r0[3]) / 2
    along_x = r0[1] - r0[0] >= r0[3] - r0[2]
    hl = abs((r0[1] - r0[0]) - (r0[3] - r0[2])) / 2 + 1.6
    c = [cyl_x(0, zt + 0.2, 1.9, -hl - 0.8, hl + 0.8, 24)] + [cyl_x(0, zt + 0.2, 2.35, u - 0.6, u + 0.6, 24) for u in np.linspace(-hl + 0.4, hl - 0.4, max(2, int(hl / 2.4)))]
    q = fdm_pick(0.65, 0.8)
    for u in np.linspace(-hl + 2.4, hl - 2.4, max(2, int(hl / 3.4))) if hl > 4 else (0.0,):
        c += [rod((u, s * 2.6, zt - 1.6), (u, -s * 2.4, zt + 4.8), q, 12) for s in (-1, 1)]
    c = U(c) if along_x else U(c).rotate((0, 0, 90))
    return U([D(U(body), hollow + cut), c.translate((xc, yc, 0))])


# ------------------------------------------------------------------ cane walls
def cane_cuts(L, z0, z1, skip=()):
    """Cutters: V-grooves between upright canes (face-local). skip: (u, half width) stretches left plain at openings."""
    p, d = fdm_pick(2.1, 4.0), 0.4
    n = max(1, int(round(L / p)))
    return U([hull([(u + a, y, z) for z in (z0, z1) for a, y in ((-d - 0.3, -0.3), (d + 0.3, -0.3), (0, d))]) for u in -L / 2 + L / n * np.arange(1, n) if all(abs(u - c) > w for c, w in skip)])


def lash(L, z, p=0.5, h=1.0):
    """Horizontal binding cord on a face, with 45-degree edges."""
    return hull([(u, y, z + e) for u in (-L / 2, L / 2) for y, e in ((0.2, -h / 2 - p), (-p, -h / 2), (-p, h / 2), (0.2, h / 2 + p))])


def plinth(B, z0, z1, rng, grow=1.2):
    r = inset(B, -grow)
    m = U([frustum(r, z0 - 0.3, r, z1 - 0.5), frustum(r, z1 - 0.51, inset(r, 0.5), z1)])
    return D(m, [on_side(course_joints(side_len(s, r), z0, z1, rng, 99, 6.5), s, r) for s in SIDES])


def cane_house(B, zf, zw, rng, door, wins=(), dado=8.0):
    """Cane walls on a coursed stone foot, outside B, floor zf, top zw. door: (side, u); wins: (side, u, sill height)."""
    I = inset(B, WALL)
    walls = box(*B, zf - 0.3, zw) - box(*I, zf, zw + 1)
    zd = zf + dado
    cu = []
    ops = lambda s: [(door[1], 7.4)] * (s == door[0]) + [(u, 4.0) for q, u, _ in wins if q == s]
    for s in SIDES:
        cu += [on_side(cane_cuts(side_len(s, B), zd + 0.8, zw - 1.6), s, B), on_side(course_joints(side_len(s, B), zf, zd, rng, 4.0, 7.0), s, B),
               on_side(cane_cuts(side_len(s, I) - 1.6, zf + 1.0, zw - 1.6, ops(s)).mirror((0, 1, 0)), s, I)]
    ad = []
    for s in SIDES:
        ad += [on_side(lash(side_len(s, B), z), s, B) for z in (zd + 0.2, (zd + zw) / 2, zw - 1.6)]
        ad += [on_side(lash(side_len(s, I), z, 0.4).mirror((0, 1, 0)), s, I) for z in ((zf + zw) / 2 + 1.0,)]
    ad += [cyl(x, y, zf - 0.3, 1.7, zw - zf + 0.3, 20) for x in (B[0] + 1.3, B[1] - 1.3) for y in (B[2] + 1.3, B[3] - 1.3)]
    ds, du = door
    ad.append(on_side(corbel_frame(du, zf, 11.4, 31.0, 0, 1.0, 1.0, 2.0), ds, B))
    op = [on_side(corbel(du, zf, 11.4, 31.0, -2.5, 4), ds, B)]
    for s, u, h in wins:
        ad.append(on_side(corbel_frame(u, zf + h, 4.6, 11.0, 0, 1.0, fdm_pick(0.9, 1.1), fdm_pick(1.8, 2.2), sill=True), s, B))
        op.append(on_side(corbel(u, zf + h, 4.6, 11.0, -2.5, 4), s, B))
    return U([D(U([D(walls, cu)] + ad), op) ^ box(-200, 200, -200, 200, 0, zw), kerb(B, zw)])


# ------------------------------------------------------------------ goods
def feather(L, W, t):
    """Upright feather in the XZ plane, foot at the origin: quill, broad vane, blunt tip, raised midrib on the larger ones."""
    v = hull([(a, q, b) for q in (-t / 2, t / 2) for a, b in ((-0.25 * W, -0.3), (0.25 * W, -0.3), (-0.5 * W, 0.6 * L), (0.5 * W, 0.6 * L), (-0.28 * W, L), (0.28 * W, L))])
    if config.FDM or W < 1.75:                                        # small feathers and FDM: no rib, its edges would be under the minimum
        return v
    r = 0.35
    return U([v, box(-r, r, -t / 2 - 0.25, t / 2 + 0.25, 0.0, 0.9 * L)])


def feather_shield(u, z, r, kind, y0=-1.5):
    """Round shield hung on a face (face-local): domed disc, rim, device, and a fringe of feathers below."""
    t = fdm_pick(1.0, 1.3)
    yb = 0.7                                                          # rooted under the grooves of a cane wall
    m = [cyl_y(u, z, r, y0 + fdm_pick(0.5, 0.35), yb, 36), cyl_y(u, z, r, y0, yb, 36) - cyl_y(u, z, r - fdm_pick(0.7, 1.1), y0 - 1, yb + 0.1, 36)]
    k = r * 0.56
    if kind == 0:
        m.append(sun_disk(u, z, k * 1.15, y0 - 0.1, 0.2))
    elif kind == 1:
        m.append(step_fret(u, z, k * 0.8, y0 - 0.1, 0.2))
    elif kind == 2:
        m += [cyl_y(u, z, k, y0 - 0.1, 0.2, 24) - cyl_y(u, z, k * 0.45, y0 - 1, y0 + 0.5, 16)]
    else:
        m.append(jaguar_mask(u, z, k * 0.95, y0 - 0.1, 0.2))
    m += [feather(r * 1.25, r * fdm_pick(0.55, 0.75), t).rotate((0, 180 + a, 0)).translate((u - 0.9 * r * math.sin(math.radians(a)), 0.35 - t / 2, z - 0.8 * r * math.cos(math.radians(a)))) for a in fdm_pick((-34, -11, 11, 34), (-32, 0, 32))]
    return U(m)


def headdress(x, y, z, s=1.0, h=11.0):
    """Feather headdress on a carved stand: foot, post, head form with a jaguar brow band, two rows of plumes."""
    t = fdm_pick(1.15, 1.35)
    zc = z + h + 2.6 * s
    m = [lathe([(0, -0.3), (3.4 * s, -0.3), (3.4 * s, 0.9), (2.4 * s, 1.9), (1.2, 2.6), (1.2, h - 1.2), (2.3 * s, h), (2.3 * s, h + 0.8), (0, h + 0.8)], x, y, z, 28)]
    m += [ball(x, y, zc, 2.5 * s, (1, 1, 1.15), 24), cyl(x, y, zc + 0.2 * s, 2.9 * s, 1.7, 28), jaguar_mask(x, zc + 1.0, 2.0 * s, y - 3.7 * s, y - 1.5)]
    for q, L, W, yy in ((9, 9.6 * s, 2.3 * s, 0.9), (8, 6.4 * s, 2.0 * s, -0.5)):
        m += [feather(L, W, t).rotate((0, a, 0)).translate((x + 2.0 * s * math.sin(math.radians(a)), y + yy, zc + 1.2 * s + 1.6 * s * math.cos(math.radians(a)))) for a in np.linspace(-58, 58, q)]
    m += [ball(x + q * 2.9 * s, y - 0.3, zc - 0.2, fdm_pick(0.8, 0.95), (1, 1, 1.2), 14) for q in (-1, 1)]
    return U(m)


def parrot(x, y, z, ang=0.0, s=1.0):
    """Perched parrot facing local -Y, feet at z, about 6.5 s tall with a long tail."""
    P = lambda *p: tuple(s * c for c in p)
    e = lambda c, r, q, n=18: ball(*P(*c), s * r, q, n)
    m = [Manifold.batch_hull([e((0, 0.2, 1.6), 1.25, (1, 1, 1.1)), e((0, -0.5, 3.7), 1.25, (1, 1, 1))]), e((0, -0.8, 5.3), 1.3, (0.95, 1.05, 1)),
         Manifold.batch_hull([e((0, -1.8, 5.5), 0.75, (0.8, 1, 1), 12), e((0, -2.35, 4.7), 0.48, (1, 1, 1), 10)]),
         Manifold.batch_hull([e((0, 0.8, 1.6), 0.95, (1, 0.8, 1), 12), e((0, 1.9, -2.2), 0.62, (1.2, 0.9, 1), 10)])]
    for q in (-1, 1):
        m += [Manifold.batch_hull([e((q * 1.15, -0.1, 3.7), 0.75, (0.7, 1.1, 1), 12), e((q * 0.95, 1.1, 0.9), 0.55, (0.8, 1, 1), 10)]), e((q * 1.05, -1.25, 5.6), 0.42, (0.8, 1, 1), 10), e((q * 0.6, -0.5, 0.3), 0.6, (0.9, 1.2, 1), 10)]
    return U(m).rotate((0, 0, ang)).translate((x, y, z))


def comal(x, y, z, r=4.6, seg=32):
    """Roasting griddle: three hearth stones, a bed of embers and split logs, and a rimmed clay disc with beans."""
    m = [ball(*polar(x, y, r * 0.72, a), z + 1.2, 1.8, (1, 1, 1.15), 14) for a in (0, 120, 240)]
    m += [lathe([(0, -0.2), (r * 0.85, -0.2), (r * 0.6, 1.2), (r * 0.62, 3.2), (0, 3.2)], x, y, z, 20)]
    m += [hull([(*polar(x, y, d, a + e), z + q) for d in (r * 0.3, r * 1.35) for e in (-9 if d > r else -30, 9 if d > r else 30) for q in (-0.2, 1.1)]) for a in (60, 180, 300)]
    m.append(lathe([(0, 2.6), (r * 0.7, 2.6), (r, 3.6), (r, 4.9), (r - 1.1, 4.9), (r - 1.5, 4.3), (0, 4.3)], x, y, z, seg))
    q = fdm_pick(0.55, 0.75)
    m += [ball(*polar(x, y, d, a), z + 4.4, q, (1, 1.3, 0.9), 10) for d, k in ((0, 1), (1.5, 5), (2.7, 9)) for a in np.arange(k) * 360 / k]
    return U(m)


def pod(x, y, z, L=3.4, r=1.1, ang=0.0):
    """Ridged cacao pod lying on z."""
    b = Manifold.batch_hull([ball(0, 0, r, r, (1, 1.25, 1), 14), ball(0, L * 0.42, r * 0.9, r * 0.55, (1, 1, 1), 12), ball(0, -L * 0.36, r, r * 0.7, (1, 1, 1), 12)])
    rib = [] if config.FDM else [hull([(a * 1.02, b_, r + c) for a, b_, c in ((q - 0.2, -0.5, 0), (q + 0.2, -0.5, 0), (q, -0.5, h), (q, 0.9, h * 0.9))]) for q, h in ((-0.6, 0.95 * r), (0.6, 0.95 * r), (0, 1.15 * r))]
    return U([b] + rib).rotate((0, 0, ang)).translate((x, y, z - 0.15))


def pod_relief(u, z, s, ang=0.0):
    """Cacao pod carved on a face (face-local): a ribbed teardrop about 2.4 s tall."""
    m = [Manifold.batch_hull([ball(0, 0.1, 0, s * 0.62, (1, 0.9, 1.1), 16), ball(0, 0.1, -s * 0.95, s * 0.3, (1, 0.9, 1), 12), ball(0, 0.1, s * 0.6, s * 0.4, (1, 0.9, 1), 12)])]
    g = [] if s < 1.6 or config.FDM else [box(q * s - 0.15, q * s + 0.15, -3, -0.3 * s, -1.3 * s, 1.1 * s) for q in (-0.25, 0.25)]
    return (D(U(m), g) ^ box(-9, 9, -9, 0.5, -99, 99)).rotate((0, ang, 0)).translate((u, 0, z))


def cacao_tree(u, z0, h, rng):
    """Carved cacao tree on a face: trunk, forked branches, leaves, pods growing from the trunk."""
    r = 1.1
    bar = lambda a, b, ra, rb: Manifold.batch_hull([cyl_y(*a, ra, -1.0, 0.4, 14), cyl_y(*b, rb, -1.0, 0.4, 14)])
    m = [bar((u, z0), (u, z0 + 0.6 * h), r * 1.5, r)]
    zt = z0 + 0.6 * h
    for s in (-1, 1):
        for a, l in ((22, 0.40), (52, 0.44), (80, 0.40)):
            q = (u + s * l * h * math.sin(math.radians(a)), zt + l * h * math.cos(math.radians(a)))
            m.append(bar((u, zt - 1.0), q, r * 0.8, 0.7))
            m += [Manifold.batch_hull([cyl_y(q[0] + d, q[1] + e, 1.1, -1.3, 0.4, 12), cyl_y(q[0] + d * 2.6, q[1] + e * 2.6, 0.6, -1.0, 0.4, 10)]) for d, e in ((s * 1.0, 0.3), (0.0, 1.1), (s * 0.6, -0.9))]
    m += [pod_relief(u + s * 2.5, z0 + q * h, 1.5, s * -25) for s, q in ((-1, 0.2), (1, 0.32), (-1, 0.46), (1, 0.55))]
    m += [bar((u, z0 + q * h + 0.9), (u + s * 2.3, z0 + q * h + 1.0), 0.65, 0.6) for s, q in ((-1, 0.2), (1, 0.32), (-1, 0.46), (1, 0.55))]
    return U(m)


def basket(x, y, z, r=2.4, h=3.2, fill="pods"):
    """Ribbed basket, heaped solid: pods, beans or feathers."""
    n = 10
    m = [lathe([(0, -0.3), (r * 0.8, -0.3), (r, h - 0.6), (r + 0.3, h - 0.3), (r + 0.3, h + 0.5), (r - 0.5, h + 0.5), (0, h + 0.5)], x, y, z, 28)]
    if not config.FDM:
        m = [D(U(m), [turn(hull([(a, b, c) for c, k in ((0.2, 0.83), (h - 0.8, 1.0)) for a, b in ((-0.5, -r * k - 0.4), (0.5, -r * k - 0.4), (0, -r * k + 0.35))]), 0, 0, 360 / n * i).translate((x, y, z)) for i in range(n)])]
    if fill == "pods":
        m += [pod(*polar(x, y, r * 0.42, a), z + h + 0.1 + e, r * 1.1, r * 0.4, 90 + a) for a, e in ((20, 0), (140, 0.1), (260, 0.2))]
    elif fill == "beans":
        m += [ball(*polar(x, y, d * r, a), z + h + 0.6 + (0.5 if d < 0.3 else 0), fdm_pick(0.6, 0.75), (1, 1.2, 0.9), 10) for d, k in ((0, 1), (0.52, 6)) for a in np.arange(k) * 360 / k]
        m.append(ball(x, y, z + h + 0.2, r * 0.7, (1, 1, 0.45), 16))
    else:
        t = fdm_pick(1.0, 1.3)
        m += [feather(r * 2.4, r * 0.8, t).rotate((q, 0, 0)).rotate((0, 0, a)).translate((*polar(x, y, 0.25 * r, a), z + h * 0.7)) for q, a in ((14, 0), (14, 72), (14, 144), (14, 216), (14, 288))]
    return U(m)


def folded(x, y, z, w, d, n):
    """Stack of folded cloths."""
    h = fdm_pick(1.1, 1.3)
    out = []
    for k in range(n):
        a, b, c = w / 2 - 0.15 * (k % 2), d / 2 - 0.15 * (k % 2), z + k * h
        out.append(hull([(x + s * (a - e), y + q * (b - e), c + g) for s in (-1, 1) for q in (-1, 1) for e, g in ((0.3, -0.1), (0, 0.3), (0, h - 0.3), (0.3, h))]))
    return U(out)


def small(plant, *a):
    """A small plant; left out in FDM mode, where its leaf tips would be under the minimum."""
    return Manifold() if config.FDM else plant(*a)


def _moss(sf, area, n, rng, depth=0.2):
    """Moss cushions along the flag joints: random spots whose surface lies under the flag tops."""
    P = [(rng.uniform(area[0], area[1]), rng.uniform(area[2], area[3])) for _ in range(n)]
    out = []
    for h in sf.down(P):
        if h and PH - 1 < h[0][2] < PH - depth:
            r = rng.uniform(0.7, 1.15)
            out.append(ball(h[0][0], h[0][1], PH - 0.15, r, (1, 1, 0.55), 10))
    return U(out) if out else Manifold()


# ------------------------------------------------------------------ Plaza Market
SW, SD = 22.0, 9.6                                                    # stall width and depth over the posts
ZS = PH + 28.0                                                        # stall beam top


def _stall(rng, cloth, low=False):
    """Stall frame, open to local -Y, centred on x: x +-SW/2, y 0..SD: posts, beams with knee braces, woven back screen,
    counter with a carved front (low: the screen ends under the counter top, so the goods show on both sides).
    Counter top PH + 9."""
    B = (-SW / 2, SW / 2, 0.0, SD)
    r = 1.25
    zb = ZS - 2.4
    ring = box(*B, zb, ZS) - box(*inset(B, WALL), zb - 1, ZS + 1)
    m = [ring, kerb(B, ZS)]
    X, Y = SW / 2 - 1.25, (1.25, SD - 1.25)
    for x in (-X, X):
        s = 1 if x < 0 else -1
        for y in Y:
            m += [cyl(x, y, PH - 0.4, r, zb - PH + 0.5, 18), lathe([(0, -0.3), (2.0, -0.3), (2.0, 0.8), (1.25, 1.6), (0, 1.6)], x, y, PH, 18)]
            m += [cyl(x, y, zb - q, r + 0.35, 1.0, 18) for q in (6.6, 5.2)]
            m.append(hull([(x + s * a, y + b, zb + c) for b in (-0.9, 0.9) for a, c in ((0, -4.6), (0, -2.8), (2.8, 0.1), (4.6, 0.1))]))
    # screen: woven mat, both faces
    zs = PH + 8.4 if low else zb
    scr = box(-X, X, SD - 2.1, SD - 0.4, PH - 0.3, zs + 0.1)
    c = 3.2
    g, d = fdm_pick(0.35, 0.55), 0.3
    cu = []
    nx, nz = int(2 * X / c), int((zs - PH) / c)
    fs = fdm_pick((0.33, 0.67), (0.5,))                               # FDM: one groove a cell, so the strips stay over 1 mm
    cx, cz = 2 * X / nx, (zs - PH) / nz
    for i in range(nx):
        for j in range(nz):
            u0, z0 = -X + i * cx, PH + j * cz
            q = [box(u0 + cx * f - g / 2, u0 + cx * f + g / 2, -1, d, z0 + 0.15, z0 + cz - 0.15) for f in fs] if (i + j) % 2 else [box(u0 + 0.15, u0 + cx - 0.15, -1, d, z0 + cz * f - g / 2, z0 + cz * f + g / 2) for f in fs]
            cu += [U(q).translate((0, SD - 2.1, 0)), U(q).rotate((0, 0, 180)).translate((0, SD - 0.4, 0))]
    m.append(D(scr, cu))
    m += [box(-X, X, SD - 2.5, SD, z, z + 1.2) for z in ((PH + 0.2, zs - 0.6) if low else (PH + 0.2,))]
    # counter
    C = (-X + 0.6, X - 0.6, 2.0, 6.0)
    ct = [box(*C, PH - 0.3, PH + 8.2), frustum(C, PH + 7.4, inset(C, -0.6), PH + 8.0), box(*inset(C, -0.6), PH + 7.99, PH + 9.0)]
    m.append(D(U(ct), [box(C[0] + 1, C[1] - 1, 0, 2.5, PH + 1.4, PH + 6.6)]))
    if cloth == "fret":
        m += [step_fret(u, PH + 4.0, 1.8, 1.7, 3.0, 1 if u > 0 else -1) for u in (-6.4, -2.2, 2.2, 6.4)]
    elif cloth == "serpent":
        m.append(serpent_band(C[0] + 1.6, C[1] - 1.6, PH + 4.0, 3.8, 1.7, 3.0))
    else:
        m += [sun_disk(0, PH + 4.0, 2.4, 1.6, 3.0)] + [step_fret(u, PH + 4.0, 1.7, 1.7, 3.0, 1 if u > 0 else -1) for u in (-5.6, 5.6)]
    return U(m)


def _marker(x, y, rng):
    """Carved market marker: two-step foot and a tapering slab with a sun, a serpent, hooks and a jaguar."""
    m = []
    for a, z0, z1 in ((6.4, PH - 0.3, PH + 2.0), (5.0, PH + 1.99, PH + 4.0)):
        r = (-a, a, -a + 0.8, a - 0.8)
        m.append(D(frustum(r, z0, inset(r, 0.3), z1), [on_side(course_joints(2 * a, max(z0, PH), z1, rng, 99, 5.0), s, r) for s in SIDES]))
    z0 = PH + 3.9
    m += [frustum((-3.8, 3.8, -2.3, 2.3), z0, (-3.3, 3.3, -1.9, 1.9), z0 + 20.0), frustum((-3.3, 3.3, -1.9, 1.9), z0 + 19.5, (-4.1, 4.1, -2.7, 2.7), z0 + 20.6), box(-4.1, 4.1, -2.7, 2.7, z0 + 20.5, z0 + 22.0), frustum((-4.1, 4.1, -2.7, 2.7), z0 + 21.9, (-1.5, 1.5, -0.8, 0.8), z0 + 24.6)]
    f = [jaguar_mask(0, z0 + 15.4, 2.7, -0.9, 1.0), sun_disk(0, z0 + 8.6, 3.2, -0.9, 0.9), step_fret(0, z0 + 2.9, 1.7, -0.7, 0.8)]
    m += [U(f).translate((0, -2.1, 0)), U(f).rotate((0, 0, 180)).translate((0, 2.1, 0))]
    for s, r in (("left", 1), ("right", -1)):
        m += [on_side(step_fret(0, z0 + q, 1.35, -0.6, 0.9, r), s, (-3.55, 3.55, -2, 2)) for q in (3.0, 8.0, 13.0, 17.5)]
    return U(m).translate((x, y, 0))


def market(seed=130):
    """Plaza Market (#130), 3x2. Pieces: plaza (paving, three stalls, marker stone) and three thatch roofs."""
    rng = np.random.default_rng(seed)
    P = (-36.6, 36.6, -23.8, 23.8)
    plate = D(jungle_plate(3, 2, seed, flat=[P]), [flags(*P, PH, rng, fdm_pick(6.6, 8.0), dep=0.45)])
    zc = PH + 9.0
    zb = ZS - 2.4
    ys = SD - 2.1                                                     # inner face of the screen
    t = fdm_pick(1.1, 1.35)
    # 1 fruit
    a = [_stall(rng, "fret")]
    for x, r, q in ((-6.6, 1.15, 1.0), (6.4, 0.95, 1.15)):            # trays of round fruit
        a.append(box(x - 2.6, x + 2.6, 2.0, 6.0, zc - 0.2, zc + 0.9))
        a += [ball(x + i * 1.6, 4.0 + j * 1.3, zc + 1.4, r, (1, 1, q), 12) for i in (-1, 0, 1) for j in (-1, 1)] + [ball(x + i * 1.6, 4.0, zc + 1.4 + 1.1 * r, r, (1, 1, q), 12) for i in (-0.5, 0.5)]
    for x, y in ((-1.8, 4.9), (1.6, 4.5)):                            # pineapples
        a += [ball(x, y, zc + 1.7, 1.55, (1, 1, 1.3), 10)] + [feather(2.8, 1.3, t).rotate((20, 0, 0)).rotate((0, 0, q)).translate((x, y, zc + 3.0)) for q in (0, 90, 180, 270)]
    a += [ball(0.0, 2.6, zc + 0.55, 0.9, (1.4, 1, 0.9), 12)]
    for x in (-5.0, 5.0):                                             # bunches of plantains tied to the screen
        a += [rod((x, ys - 0.4, zc + 14.5), (x, ys - 0.9, zc + 5.0), 0.8, 12)]
        a += [Manifold.batch_hull([ball(x, ys - 0.8, z, 0.7, seg=10), ball(x + 2.0 * math.sin(q), ys - 0.5 - 1.3 * math.cos(q), z + 0.7, 0.8, seg=10), ball(x + 2.2 * math.sin(q), ys - 0.5 - 1.5 * math.cos(q), z + 2.4, 0.6, seg=10)]) for z in (zc + 6.0, zc + 8.6, zc + 11.2) for q in (-1.1, -0.37, 0.37, 1.1)]
    # 2 feathers and cloth
    b = [_stall(rng, "serpent"), folded(-6.8, 4.0, zc, 4.6, 3.6, 4), folded(-1.8, 4.2, zc, 4.0, 3.2, 2)]
    b += [jar(2.4, 4.3, zc, 1.5, 3.2), jar(6.4, 4.3, zc, 1.8, 3.8)]
    b += [feather(q, 1.9, t).rotate((13, 0, 0)).rotate((0, 0, 72 * k)).translate((x, 4.3, zc + h)) for x, q, h in ((2.4, 5.2, 2.8), (6.4, 6.2, 3.4)) for k in range(5)]
    b += [box(-4.4, 0.8, 1.0, 5.4, zc - 0.1, zc + 0.6), box(-4.4, 0.8, 1.0, 2.2, PH + 1.8, zc + 0.6)]           # length of cloth over the counter
    b += [step_fret(-1.8, PH + 6.2, 1.6, 0.6, 1.4)] + [hull([(u + p, y, z) for y in (1.0, 2.2) for p, z in ((-0.6, PH + 1.9), (0.6, PH + 1.9), (0, PH + 0.6))]) for u in (-3.8, -2.4, -1.1, 0.2)]
    b += [feather_shield(q, zc + 10.4, 2.7, k, -1.3).translate((0, ys + 0.2, 0)) for q, k in ((-5.6, 1), (5.6, 2))]
    b += [feather(6.2, 1.7, t).rotate((0, w, 0)).translate((0, ys - 0.2, zc + 7.6)) for w in (-44, -22, 0, 22, 44)] + [ball(0, ys - 0.3, zc + 7.6, 1.3, seg=14)]
    # 3 pottery
    c = [_stall(rng, "sun", True), jar(-7.0, 4.0, zc, 1.8, 4.6), jar(-3.0, 4.4, zc, 1.5, 3.4), jar(6.8, 4.2, zc, 1.9, 5.0), bowl(3.2, 4.2, zc, 1.7, 1.5)]
    c += [lathe([(0, -0.1), (1.0, -0.1), (1.0, 0.5), (1.7, 1.6), (1.7, 2.4), (1.2, 2.4), (1.2, 2.9), (1.8, 3.6), (1.8, 4.4), (0, 4.4)], 0.2, 4.4, zc, 20)]        # nested bowls
    for x, k in ((-4.9, 0), (3.4, 1)):                                # painted plates standing on the screen's top rail
        z = PH + 11.2
        pl = [cyl_y(0, z, 2.7, -fdm_pick(0.7, 0.9), fdm_pick(0.7, 0.9), 28)] + [q for f in (0, 180) for q in [D(cyl_y(0, z, 2.7, -fdm_pick(1.0, 1.2), -0.6, 28), [cyl_y(0, z, fdm_pick(1.9, 1.5), -2, 0, 24)]).rotate((0, 0, f)),
                                                                              [cyl_y(0, z, fdm_pick(1.0, 0.8), -fdm_pick(1.0, 1.2), -0.5, 14), step_fret(0, z, 1.0, -1.0, -0.5) if not config.FDM else cyl_y(0, z, 0.8, -1.2, -0.5, 14)][k].rotate((0, 0, f))]]
        c.append(U(pl).translate((x, SD - 1.25, 0)))
    c += [ball(-0.8, SD - 1.25, PH + 10.2, 1.5, (1, 0.8, 1), 14), ball(-0.8, SD - 1.4, PH + 12.2, 1.0, (1, 0.9, 1), 12)]      # clay figurine
    back = [U([box(-6.0, 6.0, SD - 0.5, SD + 0.3, PH + 11.0, PH + 12.2), jaguar_mask(0, PH + 17.0, 3.0, -1.0, 0.5).rotate((0, 0, 180)).translate((0, SD - 0.4, 0))]),
            U([sun_disk(0, PH + 14.0, 5.0, -0.9, 0.4).rotate((0, 0, 180)).translate((0, SD - 0.4, 0))]),
            U([serpent_band(-7.4, 7.4, PH + 4.8, 4.6, -0.9, 0.4).rotate((0, 0, 180)).translate((0, SD - 0.4, 0))])]
    back[0] = back[0] + U([step_fret(u, PH + 7.0, 1.7, -0.7, 0.4, 1 if u > 0 else -1).rotate((0, 0, 180)).translate((0, SD - 0.4, 0)) for u in (-5.0, 5.0)])
    XC, YS = 24.5, 13.5                                               # post feet leave 25.5 mm clear both ways
    N = lambda m, x: m.translate((x, YS, 0))
    S = lambda m, x: m.rotate((0, 0, 180)).translate((x, -YS, 0))
    m = [plate, N(U(a + [back[0]]), -XC), N(U(b + [back[1]]), XC), S(U(c + [back[2]]), -XC), _marker(XC, -17.0, rng)]
    # goods on the ground outside the aisles
    m += [basket(XC - 7.4, -21.0, PH, 2.0, 3.0, "pods"), jar(XC + 8.6, -21.0, PH, 2.0, 5.2)]
    m = U(m)
    sf = Surface(m)
    gr = [_moss(sf, P, fdm_pick(1500, 900), rng), broadleaf(XC + 9.6, -10.6, PH, 3.4, rng, 5), fern(XC - 8.6, -15.4, PH, 3.0, rng, 7),
          fern(0.0, 22.0, PH, 3.6, rng), broadleaf(5.0, 23.0, PH, 2.6, rng, 5), small(broadleaf, -4.6, 22.6, PH, 3.0, rng, 5), broadleaf(-9.0, -21.6, PH, 3.0, rng, 5), small(fern, -4.0, -22.4, PH, 2.8, rng, 7), 
          vine(sf, [(-33, PH + 1), (-31, PH + 8), (-33.6, PH + 16), (-32, zb)], rng, 180), vine(sf, [(17, PH + 1), (19, PH + 9), (16, PH + 18)], rng, 180), 
          vine(sf, [(XC - 3, PH + 1), (XC - 2.6, PH + 8), (XC - 3.0, PH + 16), (XC - 1.6, PH + 22)], rng, 0),
          litter(sf, [(-36, 36, -23, -20), (-36, 36, 20, 23), (-10, 10, -20, 20)], fdm_pick(24, 14), rng)]
    out = {"plaza": U([m] + gr) ^ box(-38.0, 38.0, -25.3, 25.3, 0, 200)}
    for k, (x, y0) in {"fruit": (-XC, YS), "feathers": (XC, YS), "pottery": (-XC, -YS - SD)}.items():
        B = (x - SW / 2, x + SW / 2, y0, y0 + SD)
        r = thatch_roof(B, ZS, rng, 2.2, 50.0)
        sr = Surface(r)
        r = U([r, vine(sr, [(x - 10, y0 - 1), (x - 6, y0 + 1.6), (x - 3, y0 + 0.4), (x + 1, y0 + 2.0)], rng, None), vine(sr, [(x + 1, y0 + 11), (x + 4, y0 + 8.4), (x + 8, y0 + 9.6)], rng, None)])
        out["roof_" + k] = r ^ box(-38.0, 38.0, -25.3, 25.3, ZS, 200)
    return out


market.open_view = (("roof_fruit", "roof_feathers", "roof_pottery"),)


# ------------------------------------------------------------------ Cacao House
def _rack(x, y, rng, top):
    """Two-tier drying rack, 11 x 13: splayed posts, slatted trays with a rim; beans above, halved pods below."""
    r = fdm_pick(0.85, 0.95)
    m = [cyl(x + a * 4.9, y + b * 5.9, PH - 0.4, r, top + 1.6, 14) for a in (-1, 1) for b in (-1, 1)]
    m += [ball(x + a * 4.9, y + b * 5.9, PH + top + 1.3, r + 0.35, seg=12) for a in (-1, 1) for b in (-1, 1)]
    R = (x - 5.4, x + 5.4, y - 6.4, y + 6.4)
    for z in (PH + 5.0, PH + top):
        tr = box(*R, z - 1.2, z + 1.0) - box(*inset(R, 1.1), z, z + 2)
        g = fdm_pick(0.35, 0.55)
        m.append(D(tr, [box(R[0] - 1, R[1] + 1, q - g / 2, q + g / 2, z - 0.35, z + 0.3) ^ box(*inset(R, 1.1), 0, 99) for q in np.arange(y - 4.2, y + 5, 2.1)]))
    q = fdm_pick(0.65, 0.8)
    m += [ball(x - 3.3 + 1.65 * i + 0.4 * (j % 2) - 0.2, y - 4.4 + 1.75 * j, PH + top + 0.25, q, (1, 1.35, 0.9), 10) for i in range(5) for j in range(6)]
    m += [pod(x + a, y + b, PH + 5.05, 4.0, 1.25, c) for a, b, c in ((-2.4, -3.2, 10), (2.0, -3.4, -20), (-2.2, 0.8, 95), (2.4, 1.4, 60), (-2.0, 3.8, 80), (2.2, 4.2, 100))]
    return U(m)


def cacao_house(seed=131):
    """Cacao House (#131), 2x2. Pieces: base (yard with drying racks, cane house) and the thatch roof."""
    rng = np.random.default_rng(seed)
    B = (-21.6, 8.6, -13.0, 21.4)
    ZF, ZW = PH + 3.0, PH + 39.0
    I = inset(B, WALL)
    xc, yc = (B[0] + B[1]) / 2, (B[2] + B[3]) / 2
    plate = jungle_plate(2, 2, seed, flat=[inset(B, -1.5), (xc - 6, xc + 6, -25.2, -14), (10.0, 24.6, -23.6, 23.0)])
    path = flags(xc - 5.6, xc + 5.6, -24.4, -18.2, PH, rng, 4.6)
    pl = plinth(B, PH, ZF, rng)
    st = [box(xc - 6.4, xc + 6.4, -18.0 + 1.9 * k, -13.0, PH - 0.3, PH + 1.0 * (k + 1)) for k in range(2)]
    wins = (("left", -7.0, 14.0), ("left", 8.6, 14.0), ("right", 8.0, 14.0), ("back", 0.0, 14.0))
    house = cane_house(B, ZF, ZW, rng, ("front", 0.0), wins)
    base = U([D(U([plate, pl] + st), [path, flags(*inset(I, 0.3), ZF, rng, 5.6)]), house])
    # outside: cacao trees on the wall faces, pods over the door, masks
    x = [on_side(jaguar_mask(0, ZF + 33.6, 1.9, -1.9, 0.4), "front", B)]
    x += [on_side(pod_relief(q * 10.6, ZF + z, 2.3, q * a), "front", B) for q in (-1, 1) for z, a in ((13.0, 14), (19.0, -14), (25.0, 14))]
    x += [on_side(rod((q * 10.6, 0.0, ZF + 9.4), (q * 10.6, 0.0, ZF + 29.0), 0.9, 12), "front", B) for q in (-1, 1)]
    x += [on_side(sun_disk(-9.2, ZF + 21.0, 4.2, -1.1, 0.8), "back", B), on_side(sun_disk(9.2, ZF + 21.0, 4.2, -1.1, 0.8), "back", B)]
    x += [on_side(cacao_tree(-6.0, ZF + 9.0, 22.0, rng), "right", B), on_side(jaguar_mask(0.8, ZF + 21.0, 3.0, -1.4, 0.4), "left", B)]
    x += [on_side(serpent_band(a, b, ZF + 29.6, 3.6, -0.9, 0.8, f), s, B) for s, a, b, f in (("left", -14.0, -1.0, 1), ("left", 1.0, 14.0, -1), ("back", -12.0, -1.0, 1), ("back", 1.0, 12.0, -1))]
    # inside: griddle on a stone hearth, grinding stones, frothing jars, stores
    hx, hy = I[0] + 7.0, I[3] - 7.0
    f = [lathe([(0, -0.3), (6.6, -0.3), (6.6, 0.8), (6.2, 1.2), (0, 1.2)], hx, hy, ZF, 32), comal(hx, hy, ZF + 1.2, 4.6)]
    f += [metate(-13.6, -5.6, ZF, 90), metate(-13.6, 1.4, ZF, 90), basket(I[0] + 2.9, -8.0, ZF, 2.2, 3.0, "beans"), bowl(I[0] + 2.4, 5.0, ZF, 1.6, 1.4)]
    T = (I[1] - 6.0, I[1], -2.0, 12.0)                                # bench with the frothing jars
    f += [D(box(*T, ZF - 0.3, ZF + 6.4), [box(T[0] - 1, T[0] + 0.8, T[2] + 1.2 + 4.2 * k, T[2] + 4.2 + 4.2 * k, ZF + 1.2, ZF + 5.2) for k in range(3)]), box(T[0] - 0.6, T[1], T[2] - 0.6, T[3] + 0.6, ZF + 6.3, ZF + 7.4)]
    zt = ZF + 7.4
    f += [jar(T[0] + 2.4, 0.4, zt, 1.9, 5.0), jar(T[0] + 2.4, 5.0, zt, 1.9, 5.0), jar(T[0] + 2.6, 9.6, zt, 1.6, 3.8)]
    rr = fdm_pick(0.6, 0.75)
    f += [cyl(T[0] + 2.4, 5.0, zt + 4.0, rr, 6.4, 12), ball(T[0] + 2.4, 5.0, zt + 10.2, rr + 0.45, seg=12)]    # frothing stick
    f += [lathe([(0, -0.1), (0.9, -0.1), (1.2, 2.0), (0, 2.0)], T[0] + 1.1, y, zt, 14) for y in (2.7, 7.4)]
    f += [ball(T[0] + 2.4, 0.4, zt + 5.0, 1.0, (1, 1, 0.8), 12), ball(T[0] + 2.6, 9.6, zt + 3.8, 0.85, (1, 1, 0.8), 12)]
    f += [basket(I[1] - 3.2, I[3] - 3.2, ZF, 2.6, 4.0, "pods"), basket(I[1] - 3.0, -7.4, ZF, 2.4, 3.4, "pods"), jar(xc, I[3] - 2.6, ZF, 2.0, 5.4), jar(xc + 4.6, I[3] - 2.4, ZF, 1.7, 4.2), stool(-9.0, -2.2, ZF, 3.4, 1.6)]
    f += [on_side(U([sun_disk(-9.6, ZF + 27.0, 3.4, -0.9, 0.4), jaguar_mask(9.4, ZF + 26.0, 2.6, -1.2, 0.4)]).mirror((0, 1, 0)), s, I) for s in ("back",)]
    f += [on_side(U([pod_relief(u, ZF + 24.4, 1.8) for u in (-8.0, -4.6, -1.2)] + [rod((-10.0, 0.0, ZF + 27.2), (1.0, 0.0, ZF + 27.2), 0.8, 12)]).mirror((0, 1, 0)), "right", I),
          on_side(U([step_fret(u, ZF + 26.0, 2.2, -0.8, 0.4, 1 if u > 0 else -1) for u in (-1.8, 3.4)]).mirror((0, 1, 0)), "left", I)]
    yard = [_rack(17.4, -15.6, rng, 11.0), _rack(17.4, 0.6, rng, 11.0), basket(14.0, 11.6, PH, 2.6, 3.8, "pods"), basket(20.4, 11.0, PH, 2.4, 3.4, "beans"), jar(21.4, 17.0, PH, 2.2, 5.8), pod(15.4, 16.6, PH, 4.0, 1.25, 30), pod(17.2, 20.0, PH, 4.0, 1.25, 110)]
    house = U([base] + x + f)
    sb = Surface(house)                                               # climbers follow the house, not the props in the yard
    base = U([house] + yard)
    sy = Surface(base)
    gr = [vine(sb, [(-19.6, ZF + 1), (-20.6, ZF + 10), (-19.4, ZF + 20), (-20.6, ZF + 31)], rng, 0), vine(sb, [(-2, PH + 1), (0, ZF + 8), (-3, ZF + 18), (0, ZF + 32)], rng, 180),
          root(sb, [(16.6, PH + 1), (14.4, ZF + 9), (17.0, ZF + 20), (15.0, ZF + 32)], 180, 1.6, 0.8), vine(sb, [(-9, PH + 1), (-6, ZF + 6), (-8, ZF + 11)], rng, -90), vine(sb, [(-16, PH + 1), (-18, ZF + 10), (-15.4, ZF + 22), (-17, ZF + 31)], rng, -90),
          vine(sb, [(18.6, PH + 1), (19.8, ZF + 12), (18.0, ZF + 24)], rng, 90),
          small(fern, -20.6, -20.4, PH + 0.2, 4.0, rng), broadleaf(-15.6, -20.6, PH + 0.2, 3.8, rng, 5), broadleaf(4.4, -20.8, PH + 0.2, 3.8, rng, 5), small(broadleaf, 11.6, 21.6, PH + 0.1, 3.0, rng, 5), litter(sy, [(-24, -13, -24.4, -16.4), (1, 24.4, -24.4, -22.6), (10.6, 24, 9.6, 24)], fdm_pick(14, 4), rng)]
    base = U([base] + gr) ^ box(-25.3, 25.3, -25.3, 25.3, 0, 200)
    roof = thatch_roof(B, ZW, rng, 2.8, 50.0)
    sr = Surface(roof)
    roof = U([roof, vine(sr, [(-22, -13), (-17, -6), (-18, 2), (-13, 8)], rng, None), vine(sr, [(9, 20), (4, 14), (5, 6)], rng, None), litter_on(sr, B, 9, rng)])
    return {"base": base, "roof": roof ^ box(-25.3, 25.3, -25.3, 25.3, ZW, 200)}


def litter_on(sf, r, n, rng):
    """Fallen leaves on a roof over rectangle r."""
    out = [leaf(h[0], h[1], (rng.normal(), rng.normal(), 0), 3.0, 1.9) for h in sf.down([(rng.uniform(*r[:2]), rng.uniform(*r[2:])) for _ in range(n)]) if h and 0.4 < h[1][2] < 0.95]
    return U(out) if out else Manifold()


cacao_house.open_view = (("roof",),)
cacao_house.open_el = 64.0


# ------------------------------------------------------------------ Featherworker's Workshop
def _aviary(x, y, rng, r=5.4, h=12.0):
    """Domed cage on a stone drum: bars, hoops, a perch with two parrots, seed bowl."""
    n = fdm_pick(12, 10)
    b = fdm_pick(0.5, 0.65)
    z0 = PH + 3.0
    m = [lathe([(0, -0.4), (r + 1.4, -0.4), (r + 1.4, 1.0), (r + 0.8, 1.6), (r + 0.8, 3.0), (0, 3.0)], x, y, PH, 40)]
    P = [polar(x, y, r, 360 * (k + 0.5) / n) for k in range(n)]
    za = z0 + h + r * 1.15
    for p in P:
        q = ((p[0] + x) / 2 + (p[0] - x) * 0.22, (p[1] + y) / 2 + (p[1] - y) * 0.22, z0 + h + r * 0.62)
        m += [cyl(*p, z0 - 0.2, b, h + 0.2, 10), rod((*p, z0 + h), q, b, 10), rod(q, (x, y, za), b, 10), ball(*p, z0 + h, b + 0.05, seg=10), ball(*q, b + 0.03, seg=10)]
    for z in (z0 + 0.4, z0 + h - 0.6):
        m.append(cyl(x, y, z, r + b + 0.15, 1.1, 40) - cyl(x, y, z - 1, r - b - 0.15, 3, 40))
    m += [lathe([(0, -1.2), (1.6, -0.6), (1.6, 0.4), (0.8, 1.2), (0.7, 2.0), (1.1, 2.7), (0, 3.6)], x, y, za, 20)]
    zp = z0 + 2.4
    m += [cyl_x(y, zp, 0.75, x - r, x + r, 12), cyl(x, y, z0 - 0.2, 0.9, zp - z0 + 0.2, 12), parrot(x - 2.3, y, zp + 0.3, -18, 1.0), parrot(x + 2.3, y, zp + 0.3, 22, 0.95), bowl(x, y - 2.9, z0, 1.2, 1.0)]
    m += [cyl(*polar(x, y, r + 0.9, a), PH + 1.6, 0.7, 1.0, 12) for a in range(0, 360, 30)]
    return U(m)


def _trays(R, z, rng):
    """Work table over rectangle R with six compartments of sorted feathers, top at z."""
    m = [box(*inset(R, 1.0), PH, z - 1.2), frustum(inset(R, 1.0), z - 2.2, R, z - 1.2), box(*R, z - 1.21, z)]
    nx = 4
    w = (R[1] - R[0]) / nx
    e = fdm_pick(0.55, 0.65)
    m.append(box(*R, z - 0.1, z + 1.3) - U([box(R[0] + i * w + (e if i else 2 * e), R[0] + (i + 1) * w - (e if i < nx - 1 else 2 * e), a, b, z, z + 3) for i in range(nx) for a, b in ((R[2] + 2 * e, (R[2] + R[3]) / 2 - e), ((R[2] + R[3]) / 2 + e, R[3] - 2 * e))]))
    d = (R[3] - R[2]) / 2 - 3 * e
    t = fdm_pick(1.0, 1.3)
    for i in range(nx):
        for j in range(2):
            cx, cy = R[0] + (i + 0.5) * w, (R[2] * (0.75 - 0.5 * j) + R[3] * (0.25 + 0.5 * j))
            k = 1 if config.FDM else 1 + (i + j) % 3                                       # one broad, two slim or three short feathers a tray (FDM: one)
            ww = (w - 2 * e - 0.3) / k
            m += [feather(d * 0.92, min(ww * 0.95, fdm_pick(2.6, 2.2 + 0.4 * ((i + j) % 2))), t).rotate((-90, 0, 0)).translate((cx + (q - (k - 1) / 2) * ww, cy - d * 0.45, z + 0.45)) for q in range(k)]
    return U(m)


def feather_worker(seed=132):
    """Featherworker's Workshop (#132), 2x2. Pieces: base (yard with aviary and headdress, workshop) and the roof."""
    rng = np.random.default_rng(seed)
    B = (-21.6, 21.6, -5.4, 21.4)
    ZF, ZW = PH + 3.0, PH + 39.0
    I = inset(B, WALL)
    plate = jungle_plate(2, 2, seed, flat=[inset(B, -1.5), (-6, 6, -25.2, -5), (-16.4, -16.6, 7.6), (16.2, -16.6, 5.4)])
    pl = plinth(B, PH, ZF, rng)
    st = [box(-6.4, 6.4, -10.4 + 1.9 * k, -5.4, PH - 0.3, PH + 1.0 * (k + 1)) for k in range(2)]
    wins = (("left", 0.0, 14.0), ("right", 0.0, 14.0), ("back", -11.0, 14.0), ("back", 11.0, 14.0))
    house = cane_house(B, ZF, ZW, rng, ("front", 0.0), wins)
    base = U([D(U([plate, pl] + st), [flags(-5.8, 5.8, -24.6, -10.8, PH, rng, 5.0), flags(*inset(I, 0.3), ZF, rng, 5.6)]), house])
    # shields: a row on the front wall and one on the back wall inside
    x = [on_side(feather_shield(q * u, ZF + 23.0, 3.1, k), "front", B) for q, u, k in ((-1, 17.0, 1), (-1, 10.8, 0), (1, 10.8, 3), (1, 17.0, 2))]
    x += [on_side(lash(11.4, ZF + 27.4, 0.9, 0.8).translate((q * 13.9, 0, 0)), "front", B) for q in (-1, 1)]
    x += [on_side(jaguar_mask(0, ZF + 33.6, 1.9, -1.9, 0.4), "front", B), on_side(sun_disk(0, ZF + 22.0, 5.6, -1.2, 0.8), "back", B)]
    x += [on_side(serpent_band(a, b, ZF + 29.6, 3.6, -0.9, 0.8, f), "back", B) for a, b, f in ((-18.0, -6.4, 1), (6.4, 18.0, -1))]
    t = fdm_pick(1.1, 1.35)
    fan = lambda u, z: U([feather(5.4, 1.8, t).rotate((0, a, 0)).translate((u, -0.2, z)) for a in (-50, -25, 0, 25, 50)] + [ball(u, -0.4, z, 1.4, seg=14)])
    x += [on_side(fan(u, ZF + 22.0), s, B) for s in ("left", "right") for u in (-8.4, 8.4)] + [on_side(step_fret(0, ZF + 29.6, 1.7, -0.8, 0.4), s, B) for s in ("left", "right")]
    f = [on_side(U([feather_shield(u, ZF + 24.6 if abs(u) < 5 else ZF + 30.0, 2.8 if abs(u) < 5 else 2.4, k) for u, k in ((-3.4, 0), (3.4, 1))]).mirror((0, 1, 0)), "back", I)]
    f += [on_side(U([feather_shield(u, ZF + 23.6, 2.8, k)]).mirror((0, 1, 0)), "front", I) for u, k in ((-15.0, 2), (15.0, 3), (-9.0 - 0.3, 1), (9.3, 0))]
    T = (-8.0, 8.0, 6.6, 14.4)
    f += [_trays(T, ZF + 7.6, rng), stool(0, 3.4, ZF, 4.4, 1.9), stool(-6.0, 3.6, ZF, 4.4, 1.7)]
    f += [basket(14.8, 14.6, ZF, 2.8, 4.4, "feathers"), basket(-15.6, 15.4, ZF, 2.5, 3.8, "feathers"), basket(-16.2, 9.4, ZF, 2.1, 3.2, "feathers"), jar(-10.6, 16.6, ZF, 1.8, 4.6),
          folded(-15.8, -0.2, ZF, 4.8, 3.8, 5), brazier(16.2, 1.0, ZF - 0.1, 4.4, 2.0), jar(11.8, -0.4, ZF, 1.5, 3.4), jar(16.2, 6.2, ZF, 1.7, 4.0)]
    f += [on_side(U([fan(u, ZF + 21.6) for u in (-7.2, 7.2)]).mirror((0, 1, 0)), s, I) for s in ("left", "right")]
    yard = [_aviary(-16.4, -16.6, rng), headdress(16.2, -15.6, PH, 0.86, 10.0), jar(8.4, -20.8, PH, 1.8, 4.6), basket(9.0, -13.0, PH, 1.9, 2.8, "feathers")]
    house = U([base] + x + f)
    sb = Surface(house)                                               # climbers follow the house, not the props in the yard
    base = U([house] + yard)
    sy = Surface(base)
    gr = [vine(sb, [(-20.6, ZF + 1), (-19.4, ZF + 8), (-20.8, ZF + 16)], rng, 0), vine(sb, [(8.4, ZF + 1), (11, ZF + 6), (8.6, ZF + 12), (12, ZF + 16)], rng, 0), vine(sb, [(-19, PH + 1), (-17, ZF + 10), (-19.4, ZF + 20), (-18, ZF + 28)], rng, 180),
          root(sb, [(4, PH + 1), (7, ZF + 10), (4.8, ZF + 14), (6.8, ZF + 32)], 180, 1.6, 0.8), vine(sb, [(-5, PH + 1), (-3, ZF + 7), (-6, ZF + 14)], rng, 180), vine(sb, [(17, PH + 1), (19, ZF + 10), (17, ZF + 22)], rng, 180),
          vine(sb, [(4, PH + 1), (7, ZF + 8), (4.6, ZF + 13)], rng, 90), vine(sb, [(-12, PH + 1), (-10, ZF + 9), (-12, ZF + 18)], rng, 90), vine(sb, [(-4, PH + 1), (-7, ZF + 8), (-4.6, ZF + 14)], rng, -90), vine(sb, [(11, PH + 1), (12, ZF + 9), (10.4, ZF + 18)], rng, -90),
          small(fern, -8.4, -20.8, PH + 0.1, 3.0, rng, 7), broadleaf(21.6, -21.6, PH + 0.2, 3.2, rng, 5), small(broadleaf, 10.4, -23.0, PH + 0.2, 2.2, rng, 5), small(fern, 22.0, -9.6, PH + 0.2, 2.8, rng, 7), litter(sy, [(-24, 24, -24.4, -8)], fdm_pick(8, 4), rng)]
    base = U([base] + gr) ^ box(-25.3, 25.3, -25.3, 25.3, 0, 200)
    roof = thatch_roof(B, ZW, rng, 2.8, 50.0)
    sr = Surface(roof)
    roof = U([roof, vine(sr, [(-20, -7), (-15, 0), (-17, 6), (-12, 9)], rng, None), vine(sr, [(20, 22), (15, 16), (16, 10)], rng, None), litter_on(sr, B, 9, rng)])
    return {"base": base, "roof": roof ^ box(-25.3, 25.3, -25.3, 25.3, ZW, 200)}


feather_worker.open_view = (("roof",),)
feather_worker.open_el = 70.0


JUNGLE_MARKET = {
    "jungle_market": ("Plaza Market", (3, 2), market),
    "jungle_cacao_house": ("Cacao House", (2, 2), cacao_house),
    "jungle_feather_worker": ("Featherworker's Workshop", (2, 2), feather_worker),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/jungle_market.py",
#  "items": [
#   {"id": "village:jungle_cacao_house", "name": "Cacao House", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/jungle_cacao_house.jpg", "function": "cacao_house",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_feather_worker", "name": "Featherworker's Workshop", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/jungle_feather_worker.jpg", "function": "feather_worker",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}},
#   {"id": "village:jungle_market", "name": "Plaza Market", "kind": "building", "grid_w": 3, "grid_h": 2, "preview": "dnd-minis/previews/village/jungle_market.jpg", "function": "market",
#    "tags": {
#     "environment": ["jungle", "urban"],
#     "set": ["jungle"]}}
#  ]}
# ///
