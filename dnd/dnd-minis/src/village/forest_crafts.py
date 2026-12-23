"""Forest Treetop Village (#314): Bowyer and Fletcher, Elk Stables and Overgrown Ruins.

- Bowyer and Fletcher (#332, `forest_bowyer`, 2x2): a round living-wood workshop on a moss plate.
  Base: curved wall (2.4 mm) with living-wood ribs, an arched 13 x 31 mm door with a branch frame,
  two round windows with mullions and a plank floor. Inside: a workbench with an unstrung stave, two
  arrows and a glue pot; three strung bows leaning on a wall rail; a barrel of arrows; two feather
  bins heaped with feathers. Outside: a stave drying rack on forked posts with four staves leaning on
  it, and a straw archery target on a tripod with two arrows in it. Roof: separate print; a cone of
  overlapping leaf shingles with a locating lip inside the wall and a curled-twig finial.
- Elk Stables (#333, `forest_elk_stables`, 3x2): an open-fronted living-wood stable. Base: wall shell
  with three arched stall openings framed in branches, barked trunk posts at the corners and between
  the stalls, ribbed side and back walls, a round window in each end wall. Inside: two branch-frame
  stall dividers (posts, two crooked rails, a crossed brace, lashings), a slatted hay rack heaped with
  hay in each stall, straw on the floor and a saddle on the left divider. Outside: a hollow-log water
  trough and a fence rail with a second saddle. Roof: separate print; a gable of leaf shingles with a
  barked ridge pole, branch barge boards, a lip inside the walls and elk antlers on the left gable.
- Overgrown Ruins (#334, `forest_overgrown_ruins`, 2x2, one piece of solid scenery): ashlar ruins with
  ragged broken tops on a moss plate. A corner tower stub carries a tree whose roots pour down its faces
  to the ground; the back wall has an intact round arch, a free-standing arch at the front right is
  broken (one pillar and a half arch stand, a voussoir lies on the ground). A flagstone floor with
  missing flags; a plinth with the broken feet of a statue, the fallen robed torso (hands clasped on a
  carved leaf) and the hooded head rolled away. Vines with leaves climb the walls; moss cushions sit
  on the wall tops; rubble lies at the wall feet.

Units mm, Z up, front = -Y."""
import math

import numpy as np
from manifold3d import CrossSection, Manifold

from detailkit import config
from detailkit.config import fdm_min, fdm_pick
from village.vkit import CLEAR, G, T, D, U, bevel_plate, box, cyl, cyl_x, cyl_y, lip_frame, prism, rod
from village.forest_small import PH, _bark_trunk, _chain, toadstool
from village.forest_moonwell import _leaf, _rock

XZ = np.array([[1, 0, 0], [0, 0, -1], [0, 1, 0]], float)   # prism: (a, b, e) -> (a, -e, b)


# ------------------------------------------------------------------ shared helpers
def _moss_plate(hx, hy, rng, keep_out=(), keep_box=(), n_tuft=30, n_leaf=18):
    """Plate (half-sizes hx, hy) with a 45-degree top bevel, moss tufts and (resin) fallen leaves, kept off
    the discs keep_out [(x, y, r)] and boxes keep_box [(x0, x1, y0, y1)]."""
    plate = bevel_plate(-hx, hx, -hy, hy, PH, 0.6)

    def free(x, y, r):
        return all(math.hypot(x - a, y - b) > c + r for a, b, c in keep_out) and \
            all(not (x0 - r < x < x1 + r and y0 - r < y < y1 + r) for x0, x1, y0, y1 in keep_box) and \
            abs(x) < hx - r - 0.8 and abs(y) < hy - r - 0.8

    tufts, leaves = [], []
    for _ in range(600):
        x, y = rng.uniform(-hx, hx), rng.uniform(-hy, hy)
        r = float(rng.uniform(1.0, 2.2))
        if free(x, y, r):
            tufts.append(Manifold.sphere(r, config.seg(16)).scale((1.0, 1.0, 0.45)).translate((x, y, PH - 0.1)))
        if len(tufts) >= n_tuft:
            break
    if not config.FDM:
        for _ in range(600):
            x, y = rng.uniform(-hx, hx), rng.uniform(-hy, hy)
            if free(x, y, 1.8):
                a = float(rng.uniform(0, 180))
                leaves.append(Manifold.sphere(1.0, config.seg(16)).scale((1.7, 0.85, 0.35)).rotate((0, 0, a))
                              .translate((x, y, PH - 0.05)))
            if len(leaves) >= n_leaf:
                break
    return U([plate] + tufts + leaves)


def _leaf_plate(R, p, L, W, t):
    """Flat elliptic leaf L x W (half-axes), t thick with square edges, in the frame whose columns R are
    (length, width, normal), centred on p."""
    lf = Manifold.cylinder(t, 1.0, 1.0, config.seg(16)).scale((L, W, 1.0)).translate((0, 0, -t / 2))
    return lf.transform(np.hstack([R, np.asarray(p, float).reshape(3, 1)]))


def _shingle_frame(sdir, u, lift_deg=12.0):
    """Leaf frame on a roof slope running up along sdir, across u: pitched lift_deg so the down-slope tip
    of each leaf stands proud of the one below (overlapping shingles)."""
    sdir = np.asarray(sdir, float) / np.linalg.norm(sdir)
    u = np.asarray(u, float)
    n = np.cross(u, sdir)
    n = n if n[2] > 0 else -n
    a = math.radians(lift_deg)
    s2 = math.cos(a) * sdir + math.sin(a) * n
    n2 = math.cos(a) * n - math.sin(a) * sdir
    return np.column_stack([s2, u, n2]), n


def _ring_arc(c, R, z, r, a0, a1, step=5.0):
    """Rod ring of radius r following the circle (c, R) at height z from angle a0 to a1 (degrees)."""
    n = max(2, int(abs(a1 - a0) / step) + 1)
    return _chain([(c[0] + R * math.cos(math.radians(a)), c[1] + R * math.sin(math.radians(a)), z)
                   for a in np.linspace(a0, a1, n)], r, config.seg(16))


def _radial(c, a, z, r, r0, r1, seg=None):
    """Cylinder of radius r on the ray from c at angle a (degrees), from radius r0 to r1, axis at height z."""
    ar = math.radians(a)
    return rod((c[0] + r0 * math.cos(ar), c[1] + r0 * math.sin(ar), z),
               (c[0] + r1 * math.cos(ar), c[1] + r1 * math.sin(ar), z), r, seg or config.seg(32))


def _orient(m, p0, d):
    """Turn a part built along +Z from the origin so +Z points along d, and move its origin to p0."""
    d = np.asarray(d, float) / np.linalg.norm(d)
    th = math.degrees(math.acos(max(-1.0, min(1.0, d[2]))))
    ph = math.degrees(math.atan2(d[1], d[0]))
    return m.rotate((0, th, ph)).translate(tuple(np.asarray(p0, float)))


def _bow(p0, p1, bulge, strung=True):
    """Bow stave from tip p0 to tip p1, bowed by the vector bulge at mid-length, thickest at a wrapped grip;
    strung bows carry a straight string between the tips."""
    p0, p1, b = (np.asarray(v, float) for v in (p0, p1, bulge))
    ts = np.linspace(0.0, 1.0, 9)
    pts = [p0 + (p1 - p0) * t + b * math.sin(math.pi * t) for t in ts]
    rr = [config.r_haft(0.5) + 0.4 * math.sin(math.pi * t) for t in ts]
    stave = _chain([tuple(p) for p in pts], rr, config.seg(12))
    d = pts[5] - pts[3]
    d /= np.linalg.norm(d)
    grip = rod(tuple(pts[4] - d * 1.5), tuple(pts[4] + d * 1.5), 1.2, config.seg(16))
    parts = [stave, grip]
    if strung:
        parts.append(rod(tuple(p0), tuple(p1), config.r_haft(0.3), config.seg(8)))
    return U(parts)


def _arrow(p0, p1):
    """Arrow from nock p0 to point p1: shaft, a conical head and three vanes near the nock."""
    p0, p1 = np.asarray(p0, float), np.asarray(p1, float)
    L = float(np.linalg.norm(p1 - p0))
    sr = config.r_haft(0.35)
    vt = fdm_min(0.7, 1.0)
    parts = [cyl(0, 0, 0, sr, L - 1.6, config.seg(8)),
             cyl(0, 0, L - 1.8, 0.85, 1.8, config.seg(12), r2=fdm_pick(0.3, 0.5))]
    for k in range(3):
        parts.append(box(sr * 0.4, sr + 0.9, -vt / 2, vt / 2, 0.5, 3.3).rotate((0, 0, 120.0 * k)))
    return _orient(U(parts), p0, p1 - p0)


def _feather_bin(x, y, w, d, h, rng, yaw=0.0, n=14):
    """Open plank bin w x d x h standing on the plate at (x, y), heaped with feathers: a mounded core and
    loose feathers (square-edged elliptic vanes with a raised quill) laid over it."""
    wt = fdm_pick(1.0, 1.2)
    z0 = PH - 0.2
    bin_ = box(-w / 2, w / 2, -d / 2, d / 2, 0, h) - box(-w / 2 + wt, w / 2 - wt, -d / 2 + wt, d / 2 - wt, wt, h + 1)
    seams = [box(-w / 2 - 1, w / 2 + 1, -d / 2 - 1, d / 2 + 1, zz - 0.15, zz + 0.15) - box(-w / 2 + 0.3, w / 2 - 0.3,
             -d / 2 + 0.3, d / 2 - 0.3, -1, h + 2) for zz in (h / 3, 2 * h / 3)]
    bin_ = D(bin_, seams)
    posts = [box(sx * w / 2 - 0.7, sx * w / 2 + 0.7, sy * d / 2 - 0.7, sy * d / 2 + 0.7, 0, h + 0.3)
             for sx in (-1, 1) for sy in (-1, 1)]
    a, b, hh = w / 2 - wt, d / 2 - wt, 2.0
    heap = Manifold.sphere(1.0, config.seg(24)).scale((a, b, hh)).translate((0, 0, h - 0.6)) ^ \
        box(-a, a, -b, b, wt, h + hh)
    ft = fdm_pick(0.7, 1.0)
    feathers = []
    for _ in range(80):
        ea, eb = max(0.2, a - 1.2), max(0.2, b - 1.0)
        fx, fy = rng.uniform(-ea, ea), rng.uniform(-eb, eb)
        q = 1 - (fx / a) ** 2 - (fy / b) ** 2
        if q < 0.15:
            continue
        L = float(rng.uniform(1.9, 2.6))
        vane = cyl(0, 0, -ft / 2, 1.0, ft, config.seg(16)).scale((L, L * 0.34, 1.0))
        quill = rod((-L * 1.2, 0, 0), (L * 0.9, 0, 0), config.r_haft(0.3), config.seg(8))
        feathers.append(U([vane, quill]).rotate((0, -float(rng.uniform(8, 25)), float(rng.uniform(0, 180))))
                        .translate((fx, fy, h - 0.6 + hh * math.sqrt(q))))
        if len(feathers) >= n:
            break
    return U([bin_, heap] + posts + feathers).rotate((0, 0, yaw)).translate((x, y, z0))


# ------------------------------------------------------------------ Bowyer and Fletcher (#332)
def forest_bowyer(seed=332):
    """Bowyer and Fletcher (2x2). Pieces: base, roof."""
    rng = np.random.default_rng(seed)
    HP = G - 0.2
    cx, cy = 0.0, 4.0                 # wall centre
    RW = 18.0                         # wall outer radius
    Ri = RW - T
    z_w = PH + 33.0                   # wall top
    s = config.seg(144)
    C = (cx, cy)

    # ---- curved living-wood wall
    wall = cyl(cx, cy, PH - 0.3, RW, z_w - PH + 0.3, s) - cyl(cx, cy, PH, Ri, 100, s)
    a_door, a_win = -90.0, (-35.0, 215.0)
    z_win = PH + 19.0
    ribs = []
    for i in range(16):
        a = 360.0 * i / 16 + 5.0
        if abs(((a - a_door + 180) % 360) - 180) < 24 or any(abs(((a - w + 180) % 360) - 180) < 12 for w in a_win):
            continue
        pts = []
        for z in np.linspace(PH + 0.6, z_w - 1.5, 9):
            aa = math.radians(a + 2.4 * math.sin(z * 0.17 + i))
            pts.append((cx + (RW + 0.15) * math.cos(aa), cy + (RW + 0.15) * math.sin(aa), z))
        ribs.append(_chain(pts, 1.05, config.seg(16)))
        ar = math.radians(a)
        ribs.append(Manifold.sphere(1.0, config.seg(16)).scale((2.0, 2.0, 1.2)).translate(
            (cx + (RW + 0.6) * math.cos(ar), cy + (RW + 0.6) * math.sin(ar), PH + 0.4)))
    band = _ring_arc(C, RW + 0.2, z_w - 1.3, 1.0, 0.0, 360.0)
    dw, dh = 6.5, 31.0
    zc = PH + dh - dw
    door_cut = U([box(cx - dw, cx + dw, cy - RW - 6, cy - RW + 8, PH, zc),
                  cyl_y(cx, zc, dw, cy - RW - 6, cy - RW + 8, config.seg(48))])
    fr = 7.8
    fpts = [(-fr, PH + 0.3), (-fr, zc)] + [(-fr * math.cos(t), zc + fr * math.sin(t))
                                            for t in np.linspace(0.2, math.pi - 0.2, 9)] + [(fr, zc), (fr, PH + 0.3)]
    frame = _chain([(cx + u, cy - math.sqrt(RW ** 2 - u ** 2) - 0.1, z) for u, z in fpts], 1.25, config.seg(16))
    win_cuts, win_parts = [], []
    mw = 0.5
    for a in a_win:
        win_cuts.append(_radial(C, a, z_win, 3.4, Ri - 2.0, RW + 3.0))
        ring = _radial(C, a, z_win, 4.6, RW - 1.0, RW + 0.8, config.seg(40)) - \
            _radial(C, a, z_win, 3.4, RW - 2.0, RW + 2.0, config.seg(40))
        mull = U([box(RW - 2.2, RW - 0.4, -mw, mw, z_win - 3.6, z_win + 3.6),
                  box(RW - 2.2, RW - 0.4, -3.6, 3.6, z_win - mw, z_win + mw)]).rotate((0, 0, a)).translate((cx, cy, 0))
        win_parts += [ring, mull]
    walls = D(U([wall] + ribs + [band]), [door_cut] + win_cuts)
    walls = U([walls, frame] + win_parts)
    # plank floor inside
    floor = D(cyl(cx, cy, PH - 0.3, Ri + 0.2, 0.9, s), [box(-30, 30, v - 0.17, v + 0.17, PH + 0.35, PH + 1)
                                                     for v in np.arange(cy - Ri + 2.8, cy + Ri, 2.8)])
    zf = PH + 0.6

    # ---- workbench along the back wall with a stave, arrows and a glue pot
    zt = zf + 9.4
    bench = [box(-8.0, 8.0, 10.8, 15.2, zt - 1.2, zt)]
    bench += [cyl(sx * 7.0, y, zf - 0.2, 0.9, zt - zf, config.seg(16)) for sx in (-1, 1) for y in (11.6, 14.4)]
    bench += [rod((-7.0, 13.0, zf + 3.0), (7.0, 13.0, zf + 3.0), 0.7)]
    bench += [_bow((-6.5, 12.0, zt + 0.55), (6.5, 12.0, zt + 0.55), (0.0, -1.4, 0.0), strung=False)]
    bench += [_arrow((-5.0, 14.2, zt + 0.5), (3.6, 14.6, zt + 0.5)), _arrow((-4.0, 13.6, zt + 0.5), (4.8, 13.4, zt + 0.5))]
    pot = cyl(6.2, 14.1, zt - 0.1, 1.2, 1.9, config.seg(20)) - cyl(6.2, 14.1, zt + 1.0, 0.6, 2, config.seg(16))
    bench.append(pot)
    # bow rail on the left inner wall and three strung bows leaning on it
    zr = PH + 24.0
    rack = [_ring_arc(C, Ri - 0.4, zr, 0.8, 145.0, 205.0, step=6.0)]
    for a in (157.0, 174.0, 191.0):
        ar = math.radians(a)
        foot = (cx + 11.8 * math.cos(ar), cy + 11.8 * math.sin(ar), zf + 0.4)
        top = (cx + (Ri - 0.6) * math.cos(ar), cy + (Ri - 0.6) * math.sin(ar), zr + 2.5)
        rack.append(_bow(foot, top, (-2.4 * math.sin(ar), 2.4 * math.cos(ar), 0.0)))
    # barrel of arrows, front right inside
    bx, by = cx + 11.3 * math.cos(math.radians(-22)), cy + 11.3 * math.sin(math.radians(-22))
    barrel = U([cyl(bx, by, zf - 0.2, 2.8, 8.6, config.seg(32))] +
               [cyl(bx, by, z, 3.1, 0.8, config.seg(32)) for z in (zf + 1.2, zf + 6.4)])
    barrel = barrel - cyl(bx, by, zf + 6.4, 2.1, 5, config.seg(24))
    arrows = []
    for k in range(5):
        a = 2 * math.pi * k / 5 + 0.3
        ox, oy = 1.1 * math.cos(a), 1.1 * math.sin(a)
        arrows.append(_arrow((bx + ox * 2.4, by + oy * 2.4, zf + 19.0 + 0.6 * k), (bx + ox * 0.5, by + oy * 0.5, zf + 5.0)))
    # feather bins, back right inside
    bins = [_feather_bin(9.6, 8.2, 6.0, 4.6, 4.4, rng, yaw=35.0),
            _feather_bin(-9.2, -2.6, 5.4, 4.8, 3.6, rng, yaw=-70.0, n=10)]

    # ---- outside: stave drying rack (front left) and an archery target (front right)
    A, B = np.array([-21.5, -12.5]), np.array([-12.0, -21.0])
    zr2 = PH + 15.0
    outside = []
    for p in (A, B):
        outside.append(_chain([(p[0], p[1], PH - 0.2), (p[0] + 0.3, p[1], zr2 - 2.0)], [1.2, 1.0], config.seg(16)))
        for sgn in (-1, 1):
            q = (B - A) / np.linalg.norm(B - A) * sgn
            outside.append(_chain([(p[0] + 0.3, p[1], zr2 - 2.0), (p[0] + 0.3 + q[0] * 1.2, p[1] + q[1] * 1.2, zr2 + 1.3)],
                                  [1.0, config.r_haft(0.6)], config.seg(12)))
    outside.append(rod((A[0], A[1], zr2), (B[0], B[1], zr2), 0.8))
    dirAB = (B - A) / np.linalg.norm(B - A)
    nrm = np.array([dirAB[1], -dirAB[0]])
    if np.dot(nrm, (A + B) / 2 - np.array(C)) < 0:
        nrm = -nrm
    for t in (0.2, 0.4, 0.6, 0.8):
        P = A + (B - A) * t
        foot = (P[0] + nrm[0] * 5.0, P[1] + nrm[1] * 5.0, PH + 0.2)
        top = (P[0] - nrm[0] * 0.6, P[1] - nrm[1] * 0.6, zr2 + 4.0)
        outside.append(_bow(foot, top, (dirAB[0] * 1.0, dirAB[1] * 1.0, 0.0), strung=False))
    tx_, ty_, tz = 16.5, -18.0, PH + 9.0
    face = cyl_y(0, 0, 5.2, -1.2, 1.2, config.seg(48))
    rings = [cyl_y(0, 0, r + 0.45, -1.6, -1.0, config.seg(48)) - cyl_y(0, 0, r - 0.45, -2, 0, config.seg(48))
             for r in (1.6, 3.2, 4.8)]
    bull = cyl_y(0, 0, 0.9, -1.6, -1.0, config.seg(16))
    stuck = [_arrow((-1.4, -6.0, 1.6), (-0.6, -0.2, 0.4)), _arrow((2.3, -5.6, -1.0), (1.8, -0.2, -2.6))]
    target = U([face, bull] + rings + stuck).rotate((-14.0, 0, 30.0)).translate((tx_, ty_, tz))
    legs = [rod((tx_ + 4.2 * math.cos(math.radians(a)), ty_ + 4.2 * math.sin(math.radians(a)), PH - 0.2),
                (tx_ + 0.6 * math.cos(math.radians(a)), ty_ + 0.6 * math.sin(math.radians(a)), tz + 1.0), 0.75)
            for a in (60.0, 150.0, 290.0)]
    outside += [target] + legs
    shrooms = [toadstool(-20.5, 20.0, PH - 0.2, 2.4, 1.6), toadstool(-22.4, 17.8, PH - 0.2, 1.6, 1.1),
               toadstool(21.6, 20.6, PH - 0.2, 2.0, 1.4)]
    plate = _moss_plate(HP, HP, rng, keep_out=[(cx, cy, RW + 1.6), (tx_, ty_, 5.5), (-17.0, -17.0, 6.5)], n_tuft=26)
    base = U([plate, walls, floor, barrel] + bench + rack + arrows + bins + outside + shrooms)
    base = base ^ box(-G + 0.05, G - 0.05, -G + 0.05, G - 0.05, -1, 200)

    # ---- roof: cone of leaf shingles, lip inside the wall, curled-twig finial
    z_e = z_w + 2.5
    z_a = z_w + 27.0
    re, ra = RW + 2.5, 2.4
    outer = Manifold.batch_hull([cyl(cx, cy, z_w, RW, 0.01, s), cyl(cx, cy, z_e, re, 0.8, s),
                                 cyl(cx, cy, z_a - 0.8, ra, 0.8, config.seg(32))])
    r_in = Ri - CLEAR - 1.6
    inner = Manifold.batch_hull([cyl(cx, cy, z_w - 0.01, r_in, 0.02, s), cyl(cx, cy, z_w + 21.0, 0.6, 0.01, config.seg(16))])
    lip = cyl(cx, cy, z_w - 2.5, Ri - CLEAR, 2.55, s) - cyl(cx, cy, z_w - 3, r_in, 4, s)
    leaves = []
    lt = fdm_pick(1.0, 1.2)
    for j in range(10):
        t = 0.05 + j / 10 * 0.86
        n = max(6, int(2 * math.pi * ((1 - t) * re + t * ra) / 3.3))
        for i in range(n):
            phi = 2 * math.pi * (i + 0.5 * (j % 2)) / n
            e = np.array([cx + re * math.cos(phi), cy + re * math.sin(phi), z_e + 0.8])
            a = np.array([cx + ra * math.cos(phi), cy + ra * math.sin(phi), z_a])
            R, nn = _shingle_frame(a - e, (-math.sin(phi), math.cos(phi), 0.0))
            leaves.append(_leaf_plate(R, e + (a - e) * t + nn * 0.25, 2.4, 1.5, lt))
    twig = _chain([(cx, cy, z_a - 1.0), (cx + 0.6, cy, z_a + 3.0), (cx + 2.4, cy - 0.4, z_a + 5.0),
                   (cx + 3.6, cy - 1.6, z_a + 4.2)], [1.5, 1.1, 0.8, config.r_haft(0.55)], config.seg(16))
    tl = [_leaf((cx + 2.0, cy - 0.2, z_a + 4.6), a, 30.0, 2.2) for a in (60.0, 150.0, 240.0)]
    roof = D(U([outer, lip.translate((0, 0, 0.05))] + leaves), [inner])
    roof = U([roof, twig] + tl)
    return {"base": base, "roof": roof}


forest_bowyer.open_view = (("roof",),)
forest_bowyer.open_el = 65.0


# ------------------------------------------------------------------ Elk Stables (#333)
def _saddle(x, y, z, yaw):
    """Riding saddle laid over a rail whose top is at (x, y, z) and which runs along yaw (degrees): seat,
    raised pommel and cantle, skirt flaps hanging either side, straps and ring stirrups."""
    sg = config.seg(20)
    ft = fdm_min(0.9, 1.1)
    seat = Manifold.sphere(1.0, sg).scale((4.4, 2.9, 1.3)).translate((0, 0, 0.7))
    pommel = Manifold.sphere(1.0, sg).scale((1.2, 1.6, 1.5)).translate((3.5, 0, 1.6))
    cantle = Manifold.sphere(1.0, sg).scale((1.0, 2.7, 1.5)).translate((-3.7, 0, 1.6))
    parts = [seat, pommel, cantle]
    for s in (-1, 1):
        top = box(-3.4, 3.4, s * 2.4 - ft / 2, s * 2.4 + ft / 2, 0.2, 0.4)
        bot = box(-3.0, 3.0, s * 3.3 - ft / 2, s * 3.3 + ft / 2, -5.6, -5.4)
        parts.append(Manifold.batch_hull([top, bot]))
        hr = config.r_haft(0.35)
        parts.append(rod((0.4, s * 3.0, -2.0), (0.4, s * 3.9, -7.6), hr, config.seg(8)))
        ring = Manifold.revolve(CrossSection.circle(fdm_pick(0.5, 0.55), config.seg(12)).translate((1.5, 0)), config.seg(20))
        parts.append(ring.rotate((0, 90, 0)).rotate((0, 0, 0)).translate((0.4, s * 3.95, -8.9)))
    return U(parts).rotate((0, 0, yaw)).translate((x, y, z))


def _antlers():
    """Elk antlers on a skull plate, built facing -X (mounted on the left gable): two beams sweeping up and
    out with four tines each."""
    r = config.r_haft(0.6)
    skull = Manifold.sphere(1.0, config.seg(20)).scale((1.2, 2.6, 2.0))
    parts = [skull]
    for s in (-1, 1):
        beam = [(-0.6, s * 1.6, 0.8), (-1.6, s * 4.8, 3.0), (-2.0, s * 7.2, 7.0), (-1.8, s * 8.4, 11.6), (-1.4, s * 7.8, 15.0)]
        parts.append(_chain(beam, [0.95, 0.85, 0.75, 0.65, r], config.seg(12)))
        for k, (dy, dz) in zip((1, 2, 3, 3), ((-1.6, 3.4), (-2.4, 3.6), (-2.8, 3.0), (1.4, 3.2))):
            p = np.array(beam[k])
            parts.append(_chain([tuple(p), tuple(p + (-0.4, s * dy * 0.5, dz * 0.5)), tuple(p + (-0.9, s * dy, dz))],
                                [0.6, r, r], config.seg(10)))
    return U(parts)


def forest_elk_stables(seed=333):
    """Elk Stables (3x2). Pieces: base, roof."""
    rng = np.random.default_rng(seed)
    HX, HY = 1.5 * G - 0.2, G - 0.2
    W, Dp, cy = 66.0, 38.0, 3.0
    x0, x1, y0, y1 = -W / 2, W / 2, cy - Dp / 2, cy + Dp / 2
    z_w = PH + 34.0

    # ---- wall shell, stall arches, posts, ribs, windows
    wall = box(x0, x1, y0, y1, PH - 0.3, z_w) - box(x0 + T, x1 - T, y0 + T, y1 - T, PH, z_w + 1)
    arches = []
    frames = []
    hw, z_sp = 8.0, PH + 23.0
    for u in (-21.0, 0.0, 21.0):
        arches.append(U([box(u - hw, u + hw, y0 - 1, y0 + T + 1, PH, z_sp), cyl_y(u, z_sp, hw, y0 - 1, y0 + T + 1, config.seg(48))]))
        fp = [(u - hw - 1.0, PH + 0.2), (u - hw - 1.0, z_sp)] + \
             [(u - (hw + 1.0) * math.cos(t), z_sp + (hw + 1.0) * math.sin(t)) for t in np.linspace(0.15, math.pi - 0.15, 11)] + \
             [(u + hw + 1.0, z_sp), (u + hw + 1.0, PH + 0.2)]
        frames.append(_chain([(a, y0 - 0.3, b) for a, b in fp], 1.1, config.seg(16)))
    z_win = PH + 21.0
    win_cuts, win_parts = [], []
    for sx in (-1, 1):
        xw = sx * W / 2
        win_cuts.append(cyl_x(cy, z_win, 3.2, xw - 4.0, xw + 4.0, config.seg(32)))
        ring = cyl_x(cy, z_win, 4.4, xw - 0.8 if sx > 0 else xw - 0.9, xw + 0.9 if sx > 0 else xw + 0.8, config.seg(40)) - \
            cyl_x(cy, z_win, 3.2, xw - 2, xw + 2, config.seg(32))
        a0, a1 = (xw - T + 0.2, xw + 0.5) if sx > 0 else (xw - 0.5, xw + T - 0.2)
        mull = U([box(a0, a1, cy - 0.5, cy + 0.5, z_win - 3.4, z_win + 3.4), box(a0, a1, cy - 3.4, cy + 3.4, z_win - 0.5, z_win + 0.5)])
        win_parts += [ring, mull]
    ribs = []
    for i, x in enumerate(np.arange(-27.0, 27.1, 6.0)):
        ribs.append(_chain([(x + 1.6 * math.sin(z * 0.18 + i), y1 + 0.15, z) for z in np.linspace(PH + 0.6, z_w - 1.5, 9)],
                           1.0, config.seg(16)))
    for sx in (-1, 1):
        for i, y in enumerate(np.arange(y0 + 5.0, y1 - 3.0, 6.0)):
            if abs(y - cy) < 5.5:
                continue
            ribs.append(_chain([(sx * (W / 2 + 0.15), y + 1.6 * math.sin(z * 0.18 + i), z) for z in np.linspace(PH + 0.6, z_w - 1.5, 9)],
                               1.0, config.seg(16)))
    bands = [rod((x0, yy, z_w - 1.2), (x1, yy, z_w - 1.2), 1.0) for yy in (y0 - 0.15, y1 + 0.15)] + \
        [rod((xx, y0, z_w - 1.2), (xx, y1, z_w - 1.2), 1.0) for xx in (x0 - 0.15, x1 + 0.15)]
    posts = []
    for (px, py) in ((x0, y0), (x1, y0), (x0, y1), (x1, y1), (-10.5, y0), (10.5, y0)):
        rp = 2.6 if abs(px) > 20 else 2.2
        posts.append(_bark_trunk(px, py, PH - 0.3, z_w, lambda z, rp=rp: rp + 0.8 * math.exp(-(z - PH) / 2.5), rng,
                                 n_ridge=7, z_ridge=(PH + 1.0, z_w - 1.0)))
    walls = D(U([wall] + ribs + bands), arches + win_cuts)
    walls = U([walls] + frames + win_parts + posts)

    # ---- interior: branch-frame stall dividers, hay racks, straw, a saddle
    yi0, yi1 = y0 + T, y1 - T
    dividers = []
    for xd in (-10.5, 10.5):
        for yp in (yi0 + 1.0, yi1 - 1.0, cy + 2.0):
            dividers.append(_chain([(xd + 0.3 * math.sin(z * 0.3 + yp), yp, z) for z in np.linspace(PH - 0.2, PH + 19.0, 6)],
                                   1.15, config.seg(16)))
        for zr in (PH + 8.5, PH + 17.5):
            pts = [(xd + rng.uniform(-0.35, 0.35), y, zr + rng.uniform(-0.5, 0.5)) for y in np.linspace(yi0 + 0.6, yi1 - 0.6, 6)]
            dividers.append(_chain(pts, 0.9, config.seg(16)))
            for yp in (yi0 + 1.0, yi1 - 1.0, cy + 2.0):
                dividers.append(Manifold.sphere(1.45, config.seg(16)).scale((1, 1, 0.8)).translate((xd, yp, zr)))
        dividers.append(_chain([(xd, yi0 + 1.4, PH + 8.5), (xd + 0.3, cy - 3.0, PH + 13.0), (xd, cy + 1.6, PH + 17.3)], 0.8, config.seg(12)))
        dividers.append(_chain([(xd, yi0 + 1.4, PH + 17.3), (xd - 0.3, cy - 3.0, PH + 13.0), (xd, cy + 1.6, PH + 8.7)], 0.8, config.seg(12)))
    hay = []
    for u in (-21.0, 0.0, 21.0):
        yb, yf = yi1 + 0.1, yi1 - 4.7
        zb, zt = PH + 12.5, PH + 23.0
        hay.append(prism([(yb, zb), (yb, zt + 0.5), (yf, zt)], u - 6.0, u + 6.0))
        for k in range(22):
            px = u + rng.uniform(-5.6, 5.6)
            py = rng.uniform(yf + 0.6, yb - 0.6)
            a = rng.uniform(0, 2 * math.pi)
            L = rng.uniform(1.8, 3.2)
            p0 = (px, py, zt - 0.4)
            hay.append(rod(p0, (px + L * 0.5 * math.cos(a), py + L * 0.4 * math.sin(a), zt + L * 0.7), config.r_haft(0.4), config.seg(8)))
        rail_f = ((u - 6.6, yf - 0.4, zt + 0.1), (u + 6.6, yf - 0.4, zt + 0.1))
        hay.append(rod(rail_f[0], rail_f[1], 0.8))
        hay.append(rod((u - 6.6, yb - 0.4, zb), (u + 6.6, yb - 0.4, zb), 0.8))
        for xs in np.arange(u - 5.8, u + 5.9, 2.3):
            hay.append(rod((xs, yb - 0.5, zb), (xs, yf - 0.4, zt + 0.1), config.r_haft(0.5), config.seg(10)))
        for xs in (u - 6.6, u + 6.6):
            hay.append(rod((xs, yb, zt + 0.1), (xs, yf - 0.4, zt + 0.1), 0.7))
        for _ in range(10):
            sx_, sy_ = u + rng.uniform(-7.5, 7.5), rng.uniform(yi0 + 2.0, yi1 - 6.0)
            a = rng.uniform(0, math.pi)
            L = rng.uniform(1.4, 2.2)
            hay.append(rod((sx_ - L * math.cos(a), sy_ - L * math.sin(a), PH + 0.2), (sx_ + L * math.cos(a), sy_ + L * math.sin(a), PH + 0.2),
                           config.r_haft(0.45), config.seg(8)))
    saddle_in = _saddle(-10.5, cy - 4.0, PH + 17.5 + 0.7, 90.0)

    # ---- outside: hollow-log water trough (front left), fence rail with a saddle (front right)
    ty_ = -21.2
    log = cyl_x(ty_, PH + 2.8, 3.0, -31.0, -18.0, config.seg(32))
    trough = D(log, [cyl_x(ty_, PH + 2.8, 2.0, -30.0, -19.0, config.seg(32)) ^ box(-40, 0, -30, 0, PH + 2.0, PH + 10)])
    # top cut below the cavity crown (PH + 4.8), so the trough is open, not lidded by a 0.2 mm skin (#508, #511)
    trough = D(trough, [box(-40, 0, -30, 0, PH + 4.4, PH + 10)])
    water = box(-29.9, -19.1, ty_ - 1.9, ty_ + 1.9, PH + 2.0, PH + 3.6) ^ cyl_x(ty_, PH + 2.8, 2.05, -30.0, -19.0, config.seg(32))
    chocks = [box(xc - 1.0, xc + 1.0, ty_ - 2.8, ty_ + 2.8, PH - 0.2, PH + 1.2) for xc in (-29.0, -20.0)]
    fence = [_chain([(xp, ty_, PH - 0.2), (xp + 0.2, ty_, PH + 10.2)], [1.2, 1.0], config.seg(16)) for xp in (19.0, 33.0)]
    fence.append(rod((17.8, ty_, PH + 9.0), (34.2, ty_, PH + 9.0), 0.85))
    saddle_out = _saddle(26.0, ty_, PH + 9.0 + 0.7, 0.0)
    shrooms = [toadstool(-35.4, 22.4, PH - 0.2, 2.2, 1.5), toadstool(35.0, 23.0, PH - 0.2, 1.8, 1.3),
               toadstool(-14.0, -23.0, PH - 0.2, 1.6, 1.1)]
    plate = _moss_plate(HX, HY, rng, keep_box=[(x0 - 2.0, x1 + 2.0, y0 - 2.0, y1 + 2.0), (-32.0, -17.0, -25.0, -17.5),
                                               (17.0, 35.0, -25.0, -17.0)], n_tuft=24, n_leaf=14)
    base = U([plate, walls, trough, water, saddle_in, saddle_out] + dividers + hay + chocks + fence + shrooms)
    base = base ^ box(-1.5 * G + 0.05, 1.5 * G - 0.05, -G + 0.05, G - 0.05, -1, 200)

    # ---- roof: leaf-shingle gable, ridge pole, barge branches, lip, antlers on the left gable
    og = 1.5
    ye0, ye1 = y0 - og, y1 + og
    xe0, xe1 = x0 - 1.0, x1 + 1.0
    hh = (ye1 - ye0) / 2
    z_e = z_w + 1.2
    z_r = z_e + hh
    outer = prism([(ye0, z_w), (ye1, z_w), (ye1, z_e), (cy, z_r), (ye0, z_e)], xe0, xe1)
    lip_in = (Dp / 2 - T - CLEAR - 1.6)
    hi = lip_in - 0.2
    inner = prism([(cy - hi, z_w - 0.01), (cy + hi, z_w - 0.01), (cy, z_w + hi)], -(W / 2 - T - CLEAR - 1.6) + 0.2,
                  (W / 2 - T - CLEAR - 1.6) - 0.2)
    lip = lip_frame(W, Dp, z_w + 0.05, 2.55).translate((0, cy, 0))
    leaves = []
    lt = fdm_pick(1.0, 1.2)
    for sgn in (-1, 1):
        e_y = cy + sgn * hh
        sdir = np.array([0.0, -sgn * hh, z_r - z_e])
        R, nn = _shingle_frame(sdir, (1.0, 0.0, 0.0))
        for j in range(11):
            t = 0.04 + j / 11 * 0.9
            n = int((xe1 - xe0) / 3.2)
            for i in range(n + 1):
                x = xe0 + 0.8 + (i + 0.5 * (j % 2)) * (xe1 - xe0 - 1.6) / n
                if x > xe1 - 0.8:
                    continue
                p = np.array([x, e_y, z_e]) + sdir * t + nn * 0.25
                leaves.append(_leaf_plate(R, p, 2.4, 1.5, lt))
    ridge = _chain([(x, cy + 0.3 * math.sin(x * 0.4), z_r + 0.2) for x in np.linspace(xe0 - 0.6, xe1 + 0.6, 12)], 1.5, config.seg(20))
    barge = []
    for xb in (xe0 - 0.2, xe1 + 0.2):
        for sgn in (-1, 1):
            barge.append(_chain([(xb, cy + sgn * hh, z_e - 0.2), (xb, cy + sgn * hh * 0.5, z_e + hh * 0.5), (xb, cy, z_r)],
                                1.1, config.seg(16)))
    antl = _antlers().translate((xe0 - 0.2, cy, z_w + 7.5))
    roof = D(U([outer, lip] + leaves), [inner])
    roof = U([roof, ridge, antl] + barge)
    return {"base": base, "roof": roof}


forest_elk_stables.open_view = (("roof",),)
forest_elk_stables.open_el = 60.0


# ------------------------------------------------------------------ Overgrown Ruins (#334)
def _block_wall(u0, u1, v0, v1, prof, rng, along="x", course=3.2, gap=0.3, jitter=1.2):
    """Ruined ashlar wall from u0 to u1 along the wall (X if along == 'x', else Y) and v0..v1 through it,
    built course by course with blocks 4-7 mm long (alternate courses offset), joints gap wide and
    gap / 2 deep on both faces. prof(u) is the broken top height above PH at u. Returns (wall, tops):
    tops lists (u_mid, v_mid, z_top) of the blocks that end a column, for moss and debris."""
    def mk(a, b, c, d, z0, z1):
        return box(a, b, c, d, z0, z1) if along == "x" else box(c, d, a, b, z0, z1)
    parts, tops = [], []
    k = 0
    z0 = PH - 0.3
    while z0 < PH + 60:
        z1 = z0 + course
        u = u0 - (rng.uniform(1.0, 3.0) if k % 2 else 0.0)
        any_block = False
        while u < u1:
            L = float(rng.uniform(4.0, 7.0))
            a, b = max(u, u0), min(u + L, u1)
            u += L
            if b - a < 1.2:
                continue
            top = PH + prof((a + b) / 2) + (float(rng.uniform(-jitter, jitter)) if jitter else 0.0)
            if z0 >= top - 1.0:
                continue
            zt = min(z1, top)
            any_block = True
            g = gap / 2
            parts.append(mk(a + g, b - g, v0, v1, z0 + (g if k else 0.0), zt - g))
            parts.append(mk(a, b, v0 + g, v1 - g, z0 - (gap if k else 0.0), zt - g))
            if zt < z1 or z1 + 1.0 >= PH + prof((a + b) / 2) + jitter:
                tops.append(((a + b) / 2, (v0 + v1) / 2, zt - g))
        if not any_block:
            break
        z0 = z1
        k += 1
    return U(parts), tops


def _voussoirs(cx_, zc, r0, r1, a0, a1, n, y0, y1, gap=0.3, proud=0.4):
    """Arch stones between radii r0 and r1 round (cx_, zc) in the XZ plane, from angle a0 to a1 (degrees),
    n stones with gap-wide joints, standing `proud` out of both faces of the wall y0..y1."""
    out = []
    da = (a1 - a0) / n
    gd = math.degrees(gap / ((r0 + r1) / 2)) / 2
    for k in range(n):
        aa = [math.radians(a0 + k * da + gd), math.radians(a0 + (k + 1) * da - gd)]
        poly = [(cx_ + r0 * math.cos(aa[0]), zc + r0 * math.sin(aa[0])), (cx_ + r1 * math.cos(aa[0]), zc + r1 * math.sin(aa[0])),
                (cx_ + r1 * math.cos(aa[1]), zc + r1 * math.sin(aa[1])), (cx_ + r0 * math.cos(aa[1]), zc + r0 * math.sin(aa[1]))]
        out.append(prism(poly, -(y1 + proud), -(y0 - proud), A=XZ))
    return out


def _vine(pts, rng, side_yaw, every=2):
    """Climbing vine through pts with leaves (square-edged plates pitched 30-40 degrees) at every second
    point, alternating side to side round side_yaw (the direction the wall faces)."""
    vr = config.r_haft(0.5)
    parts = [_chain(pts, vr, config.seg(10))]
    for k in range(1, len(pts), every):
        yaw = side_yaw + (40.0 if k % 4 == 1 else -40.0) + float(rng.uniform(-10, 10))
        parts.append(_leaf(pts[k], yaw, float(rng.uniform(30, 40)), float(rng.uniform(1.4, 1.8))))
    return U(parts)


def _statue_torso():
    """Fallen statue torso, built standing (front -Y, broken waist at z = 0): a robed body with folds and a
    belt, sloping shoulders, arms folded with the hands clasped on a carved leaf, a broken neck stub."""
    sg = config.seg(24)
    levels = [(0.0, 3.0, 2.3), (4.0, 3.2, 2.3), (8.0, 3.7, 2.4), (11.4, 4.4, 2.5), (13.2, 4.0, 2.3)]
    sl = [Manifold.sphere(1.0, sg).scale((a, b, 0.7)).translate((0, 0, z)) for z, a, b in levels]
    body = U([Manifold.batch_hull([p, q]) for p, q in zip(sl[:-1], sl[1:])]) ^ box(-10, 10, -10, 10, 0, 20)
    parts = [body]
    parts.append(cyl(0, 0, 0, 1.0, 1.0, config.seg(32)).scale((fdm_pick(3.55, 3.8), fdm_pick(2.6, 2.85), 1.0)).translate((0, 0, 4.0)))
    for k in (-2, -1, 0, 1, 2):
        x = k * 1.15
        yf = -2.3 * math.sqrt(max(0.0, 1 - (x / 3.1) ** 2)) + fdm_pick(0.05, -0.3)
        parts.append(_chain([(x * 0.95, yf, 0.3), (x * 1.0, yf, 2.0), (x * 1.05, yf - 0.05, 3.7)], config.r_haft(0.45), config.seg(10)))
    for s in (-1, 1):
        parts.append(_chain([(s * 3.9, 0.2, 12.2), (s * 4.3, -0.5, 7.6)], [1.3, 1.15], config.seg(16)))
        parts.append(_chain([(s * 4.3, -0.5, 7.6), (s * 1.3, -2.6, 9.0)], [1.15, 1.05], config.seg(16)))
        parts.append(Manifold.sphere(1.1, config.seg(16)).translate((s * 0.9, -2.9, 9.3)))
    leaf = Manifold.cylinder(1.1, 1.0, 1.0, config.seg(24)).rotate((-90, 0, 0)).scale((1.5, 1.0, 2.6)).translate((0, -3.9, 11.6))
    rib = rod((0, -3.95, 9.4), (0, -3.95, 13.8), config.r_haft(0.4), config.seg(10))
    neck = cyl(0, 0.2, 13.0, 1.5, 1.4, config.seg(20))
    hood = Manifold.sphere(1.0, sg).scale((3.4, 1.6, 1.4)).translate((0, 1.2, 12.6))
    return U(parts + [leaf, rib, neck, hood])


def _statue_head():
    """Hooded statue head, built upright facing -Y: face with brow, nose and closed eyes, a cowl with a
    rolled rim round the face opening, and a broken neck stub."""
    sg = config.seg(24)
    face = Manifold.sphere(2.3, sg).scale((1.0, 1.05, 1.15))
    hood = Manifold.sphere(1.0, sg).scale((3.0, 3.1, 3.4)).translate((0, 0.6, 0.5)) - cyl_y(0, -0.2, 2.25, -6.0, -0.6, config.seg(32))
    rim = Manifold.revolve(CrossSection.circle(0.6, config.seg(12)).translate((2.5, 0)), config.seg(32)).rotate((90, 0, 0)) \
        .translate((0, -1.45, -0.2))
    nose = rod((0, -2.3, 0.3), (0, -2.75, -0.7), 0.5, config.seg(12))
    brow = _chain([(-1.2, -1.95, 0.75), (0, -2.3, 0.85), (1.2, -1.95, 0.75)], config.r_haft(0.42), config.seg(10))
    eyes = [Manifold.sphere(0.45, config.seg(12)).scale((1.3, 1, 0.8)).translate((s * 0.8, -2.15, 0.15)) for s in (-1, 1)]
    neck = cyl(0, 0.3, -3.8, 1.5, 1.8, config.seg(20))
    mouth = box(-0.6, 0.6, -3.0, -2.0, -1.35, -1.05)
    return D(U([face, hood, rim, nose, brow, neck] + eyes), [mouth])


def forest_overgrown_ruins(seed=334):
    """Overgrown Ruins (2x2). Pieces: base (one print; solid scenery)."""
    rng = np.random.default_rng(seed)
    HP = G - 0.2

    # ---- walls: corner tower stub, back wall with an arch, left wall falling away to the front
    stub, stub_tops = _block_wall(-22.5, -14.5, 14.5, 22.5, lambda u: 22.0, rng, along="x")
    stub = U([stub, box(-22.0, -15.0, 15.0, 22.0, PH, PH + 20.5)])

    def back_prof(x):
        return 28.0 if x < 4.0 else max(5.0, 28.0 - (x - 4.0) * 1.6)
    back, back_tops = _block_wall(-15.0, 18.0, 19.0, 22.5, back_prof, rng, along="x")
    ax, az, ar0, ar1 = -3.0, PH + 17.0, 5.5, 8.8
    back = D(back, [U([box(ax - ar0, ax + ar0, 18.0, 23.5, PH, az), cyl_y(ax, az, ar0, 18.0, 23.5, config.seg(48))])])
    back = U([back] + _voussoirs(ax, az, ar0, ar1, 0.0, 180.0, 9, 19.0, 22.5))

    def left_prof(y):
        return max(3.0, 3.0 + (y + 10.0) * 0.85)
    left, left_tops = _block_wall(-10.0, 15.0, -22.5, -19.0, left_prof, rng, along="y")
    # free-standing broken arch, front right
    py0, py1 = -16.6, -13.0
    lp, lp_tops = _block_wall(4.4, 8.0, py0, py1, lambda u: 19.6, rng, along="x", jitter=0.0)
    rp, rp_tops = _block_wall(16.0, 19.6, py0, py1, lambda u: 11.0, rng, along="x", jitter=0.0)
    zl = max(z for _, _, z in lp_tops)
    impost = box(4.0, 8.4, py0 - 0.4, py1 + 0.4, zl - 0.2, zl + 0.8)
    half_arch = _voussoirs(12.0, zl + 0.8, 4.0, 7.4, 180.0, 100.0, 4, py0, py1, proud=0.2)
    fallen = _voussoirs(0.0, 0.0, 4.0, 7.4, 0.0, 20.0, 1, -1.8, 1.8, proud=0.0)[0]
    fallen = fallen.translate((-5.6, 0, 0)).rotate((90, 0, 0)).rotate((0, 0, 35.0)).translate((19.0, -21.0, PH + 1.4))
    walls = U([stub, back, left, lp, rp, impost, fallen] + half_arch)
    tops = stub_tops + back_tops + [(v, u, z) for u, v, z in left_tops] + lp_tops + rp_tops

    # ---- flagstone floor with missing flags
    flags, holes = [], []
    for fx in np.arange(-18.4, 16.0, 5.2):
        for fy in np.arange(-11.6, 18.0, 5.2):
            if rng.uniform() < 0.16 and not (-15.0 < fx < -4.0 and -9.0 < fy < 3.0):
                holes.append((fx + 2.3, fy + 2.3))
                continue
            zt = PH + 0.5 + float(rng.uniform(0.0, 0.4))
            flags.append(box(fx + 0.3, fx + 4.9, fy + 0.3, min(fy + 4.9, 18.7), PH - 0.3, zt))
    floor = U(flags)

    # ---- statue: plinth with broken feet, fallen torso, rolled head
    px, py = -10.0, -3.0
    plinth = Manifold.batch_hull([box(-4.0, 4.0, -4.0, 4.0, PH - 0.3, PH + 4.0), box(-3.4, 3.4, -3.4, 3.4, PH + 4.6, PH + 4.61)])
    plinth = D(plinth, [box(-2.6, 2.6, -5.0, -3.6, PH + 1.0, PH + 3.4)])
    stump = cyl(0, 0, 0, 1.0, 6.0, config.seg(32)).scale((3.0, 2.2, 1.0)).translate((0, 0.3, PH + 4.5))
    stump = stump ^ box(-10, 10, -10, 10, -20, 0).rotate((20.0, 0, 10.0)).translate((0, 0, PH + 7.6))
    toes = [Manifold.sphere(1.0, config.seg(16)).scale((0.9, 1.4, 0.7)).translate((s * 1.1, -2.3, PH + 4.8)) for s in (-1, 1)]
    statue_base = U([plinth, stump] + toes).translate((px, py, 0))
    M = np.array([[0, 0, 1, 0], [-1, 0, 0, 0], [0, -1, 0, 0]], float)
    torso = _statue_torso().transform(M).rotate((12.0, 0, 0)).translate((-4.6, -4.0, PH + 0.6 + 2.0))
    head = _statue_head().rotate((0, 70.0, 0)).rotate((0, 0, -25.0)).translate((13.6, 6.0, PH + 2.6))

    # ---- tree on the tower stub, roots pouring down its faces
    tx, ty, tz = -18.5, 18.5, PH + 20.6
    trunk = _bark_trunk(tx, ty, tz - 1.0, tz + 14.0, lambda z: 2.6 + 1.8 * math.exp(-(z - tz) / 3.0), rng, n_ridge=9,
                        z_ridge=(tz + 0.5, tz + 12.0))
    rr = [1.5, 1.3, 1.15, 1.0, 0.9, config.r_haft(0.7)]
    roots = [
        _chain([(tx + 2.4, ty - 1.0, tz + 1.2), (-14.0, 17.6, tz - 1.0), (-13.9, 16.8, tz - 8.0), (-13.8, 17.8, tz - 14.0),
                (-13.8, 16.6, PH + 1.2), (-11.0, 15.2, PH + 0.3)], rr),
        _chain([(tx - 0.4, ty - 2.3, tz + 1.2), (-19.4, 13.9, tz - 1.4), (-20.2, 13.9, tz - 7.0), (-19.0, 13.9, tz - 13.0),
                (-19.8, 13.9, PH + 1.4), (-20.6, 11.0, PH + 0.3)], rr),
        _chain([(tx + 1.6, ty - 1.8, tz + 1.0), (-16.0, 13.9, tz - 2.0), (-15.4, 13.9, tz - 9.5), (-16.6, 13.9, PH + 4.0),
                (-16.4, 13.0, PH + 0.6), (-15.0, 10.6, PH + 0.3)], rr),
        _chain([(tx - 2.2, ty + 0.4, tz + 1.0), (-23.1, 19.6, tz - 2.0), (-23.1, 18.6, tz - 10.0), (-23.1, 20.0, PH + 3.0),
                (-23.6, 21.4, PH + 0.3)], rr[:5]),
        _chain([(tx + 1.0, ty + 2.0, tz + 1.0), (-15.0, 21.2, tz + 0.2), (-10.0, 20.75, PH + 25.6), (-6.0, 20.75, PH + 26.4)],
               [1.3, 1.1, 0.9, config.r_haft(0.7)]),
    ]
    crown = []
    zb = tz + 12.5
    for tip, yaw in (((-10.5, 12.5, tz + 21.0), -40.0), ((-21.0, 10.5, tz + 19.0), 200.0), ((-12.5, 21.0, tz + 22.0), 70.0),
                     ((-19.0, 20.5, tz + 24.0), 150.0), ((-16.0, 16.0, tz + 25.5), 0.0), ((-20.5, 14.5, tz + 21.5), 180.0)):
        mid = ((tx + tip[0]) / 2, (ty + tip[1]) / 2, zb + (tip[2] - zb) * 0.55)
        crown.append(_chain([(tx, ty, zb), mid, tip], [1.8, 1.2, config.r_haft(0.6)], config.seg(16)))
        for k in range(9):
            off = np.array([rng.uniform(-1.2, 1.2), rng.uniform(-1.2, 1.2), rng.uniform(-1.0, 0.8)])
            crown.append(_leaf(tuple(np.array(tip) + off), yaw + k * 40.0 + float(rng.uniform(-15, 15)),
                               float(rng.uniform(22, 42)), float(rng.uniform(2.0, 2.9))))
        for k in range(5):
            crown.append(_leaf(mid, yaw + 72.0 * k + float(rng.uniform(-20, 20)), float(rng.uniform(28, 40)),
                               float(rng.uniform(1.9, 2.4))))

    # ---- vines, moss cushions, rubble
    vines = []
    vp = []
    x, z = 7.0, PH
    while z < PH + back_prof(x) - 2.5:
        vp.append((x, 19.0 - 0.3, z))
        z += 2.2
        x += float(rng.uniform(-0.6, 1.2))
    if len(vp) > 3:
        vines.append(_vine(vp, rng, -90.0))
    vp = [(-9.6 + 0.8 * math.sin(k * 0.9), 19.0 - 0.3, PH + 0.5 + 2.2 * k) for k in range(11)]
    vines.append(_vine(vp, rng, -90.0))
    # vine axis 0.3 mm off the pier end face (x 4.4), not 0.5: a vine just touching the face leaves
    # non-manifold edges (#508, #511)
    vp = [(4.4 - 0.3, -14.8 + 1.0 * math.sin(k * 1.1), PH + 0.5 + 2.1 * k) for k in range(9)]
    vines.append(_vine(vp, rng, 180.0))
    vp = [(-19.0 + 0.3, -6.0 + 3.0 * k + 0.8 * math.sin(k), PH + 0.5 + min(1.8 * k, left_prof(-6.0 + 3.0 * k) - 1.0)) for k in range(6)]
    vines.append(_vine(vp, rng, 0.0))
    moss = []
    for (u, v, z) in tops:
        if rng.uniform() < 0.45 and not (math.hypot(u - tx, v - ty) < 5.0):
            moss.append(Manifold.sphere(1.0, config.seg(16)).scale((float(rng.uniform(1.4, 2.0)), 1.3, 1.0)).translate((u, v, z - 0.3)))
    rubble = []
    for (x_, y_, s_) in ((14.0, 16.0, 1.6), (16.5, 15.0, 1.2), (-17.0, -12.0, 1.5), (-15.6, -14.2, 1.1), (21.6, -10.5, 1.6),
                         (12.0, -19.6, 1.3), (22.0, -18.0, 1.0), (1.0, 16.4, 1.0)):
        rubble.append(_rock(x_, y_, PH - 0.4, s_ * 1.3, s_, s_ * 1.2 + 0.4, rng, yaw=float(rng.uniform(0, 180))))
    hole_moss = [Manifold.sphere(1.0, config.seg(16)).scale((2.0, 2.0, 1.0)).translate((hx, hy, PH - 0.3)) for hx, hy in holes]
    shrooms = [toadstool(-22.4, -16.0, PH - 0.2, 2.2, 1.5), toadstool(-21.0, -18.0, PH - 0.2, 1.5, 1.1),
               toadstool(22.0, 14.0, PH - 0.2, 2.4, 1.6), toadstool(8.6, -20.6, PH - 0.2, 1.6, 1.1)]
    plate = _moss_plate(HP, HP, rng, keep_box=[(-19.0, 16.4, -12.0, 19.0), (-23.0, 18.5, 14.0, 23.0), (-23.0, -18.5, -10.5, 15.0),
                                                (3.8, 20.2, -17.2, -12.4)], n_tuft=30, n_leaf=20)
    base = U([plate, walls, floor, statue_base, torso, head, trunk] + roots + crown + vines + moss + rubble + hole_moss + shrooms)
    hx_ = G - 0.05
    return {"base": base ^ box(-hx_, hx_, -hx_, hx_, -1, 200)}


FOREST_CRAFTS = {
    "forest_bowyer": ("Bowyer and Fletcher", (2, 2), forest_bowyer),
    "forest_elk_stables": ("Elk Stables", (3, 2), forest_elk_stables),
    "forest_overgrown_ruins": ("Overgrown Ruins", (2, 2), forest_overgrown_ruins),
}
