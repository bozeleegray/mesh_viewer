"""Fallen City and Sewers (#211), batch 6: the brick sewer layer. Sewer tiles, straight and corner (#225), junction
tiles, tee, cross and dead end (#226), and the Cistern Hall (#227). Shared helpers: ruin_kit.py.

All tiles are 2x2 squares (50.8 x 50.8 mm) and share one cross-section: flagged walkways at WALK (8 mm) with a stone
kerb on both sides of an open channel CW (12.6 mm) wide, bed at BED (3 mm), water about 1.8 mm deep. The channel is
centred, so the two walkways are 16.7 mm wide each (33.4 mm together); a 25 mm base stands on one with its middle well
inside the kerb, or straddles the channel. Heights and dog-bone sockets are those of ruin_kit.sewer_tile
(SEWER_WALK, SEWER_BED, SEWER_CLIP); two clips lock each joint. Every side without an exit is a brick wall in ONE bond
(course and brick length divide the tile), so the courses run on from tile to tile. The tops are open and broken.

`ruin_sewer_straight` - tile (exits +X, -X): ribs with vault springers, an iron ladder, a breach; and one clip.
`ruin_sewer_corner`   - tile (exits +X, +Y): a drain pipe and a squatter's camp on the wide outer walkway.
`ruin_sewer_tee`      - tile (exits +X, -X, +Y): iron grate over the branch channel, barred culvert in the wall.
`ruin_sewer_cross`    - tile (four exits): plank crossing, corner piers, one of them fallen, rats.
`ruin_sewer_end`      - tile (exit +X): a pipe outfall pours into the head of the channel; washed-up debris.
`ruin_sewer_cistern`  - 3x3 squares, two prints:
    base   - pool with three pillars and the stump of a fourth, vault springers and two whole arches; raised walkways round it at WALK; two
             openings with the tile cross-section, each centred on a grid line 12.7 mm off the middle, so that a 2x2
             tile butts on it in register with the grid: left side toward the back, right side toward the front.
    sluice - gate boards, threaded stem and hand wheel; stands in the grooves of the sluice frame and lifts out.

Frame: front = -Y, z up. Units mm."""
import math

import numpy as np
from manifold3d import Manifold

from detailkit import config
from detailkit.config import fdm_pick
from village.hell_kit import bone, skull
from village.ruin_houses import _barrel, _campfire, _crate
from village.ruin_kit import (SEWER_BED, SEWER_CLIP, SEWER_WALK, column_stump, crack, creeper, drum, flags, gap, hfield,
                              mound, rubble, tuft)
from village.vkit import G, T, D, U, box, cyl, cyl_x, cyl_y, pointed_shape, rod
from village.vkit_arch import column
from village.vkit_join import dogbone_clip, dogbone_socket, grid_ends

L = 2 * G                    # tile side
H = G                        # tile half side
WALK, BED = SEWER_WALK, SEWER_BED
CW = 12.6                    # channel width
HW = CW / 2
KERB = 2.6                   # kerb width
WATER = BED + 1.8            # mean water level
SOCK = 13.5                  # dog-bone socket offset from the channel axis
SEAT = WALK - 0.42           # foot of loose things: a sunken flag lies 0.4 mm below the walkway
ZS = 20.0                    # springing of the vault ribs
RD = 1.6                     # rib depth in front of the wall
PIER = 5.08                  # corner pier side


# ------------------------------------------------------------------ brickwork
def bond():
    """Brick course height and length: both divide the tile (50.8) and the walkway height (8)."""
    return fdm_pick(8.0 / 3, 4.0), fdm_pick(L / 8, L / 5)


def joint():
    """Depth of the brick joints."""
    return 0.28


def brick_wall(W, prof, rng, t=T, z1=None, spall=0.05):
    """Brick wall in stretcher bond, both faces jointed; face-local, centred on x = 0, y 0 .. t, from z = 0. prof:
    [(u, z), ...] broken top (None = whole up to z1; default 14 courses, 9 with --fdm). A brick stands only on bricks, so the broken edge steps by half
    bricks. spall: share of bricks that lost one face."""
    c, bl = bond()
    z1 = z1 or fdm_pick(14, 9) * c
    g, d = gap(), joint()
    us, zs = zip(*sorted(prof)) if prof else ((0.0,), (z1,))
    out, below = [], None
    for k in range(int(round(z1 / c))):
        e = -W / 2 + (bl / 2 if k % 2 else bl)
        edges = [-W / 2]
        while e < W / 2 - 1.8:
            if e > -W / 2 + 1.8:
                edges.append(e)
            e += bl
        edges.append(W / 2)
        za, zb = k * c, (k + 1) * c
        runs = []
        for a, b in zip(edges[:-1], edges[1:]):
            top = float(np.interp((a + b) / 2, us, zs))
            held = below is None or any(p <= a + 0.01 and q >= b - 0.01 for p, q in below)
            if zb > top + 0.3 or not held:
                continue
            if runs and abs(runs[-1][1] - a) < 1e-6:
                runs[-1][1] = b
            else:
                runs.append([a, b])
            ga, gb = (0.0 if a == -W / 2 else g / 2), (0.0 if b == W / 2 else g / 2)
            y0, y1 = rng.uniform(0, 0.12), t - rng.uniform(0, 0.12)
            q = rng.uniform()
            if k > 0 and q < spall:
                y0, y1 = (d + 0.01, y1) if q < spall / 2 else (y0, t - d - 0.01)
            out.append(box(a + ga, b - gb, y0, y1, za + (g / 2 if k else 0.0), zb - g / 2))
        if not runs:
            break
        # the core reaches 0.02 mm into the course below, so that no two courses only touch
        out += [box(a, b, d, t - d, za - (0.02 if k else 0.0), zb - g / 2 - 0.01) for a, b in runs]
        out += [box(max(a, p), min(b, q), d, t - d, za - g / 2 - 0.02, za + 0.02) for a, b in runs for p, q in (below or []) if min(b, q) > max(a, p)]
        below = runs
    return U(out)


def side(m, ang, dist):
    """Face-local solid -> the side that faces outward along ang (0 = +X, 90 = +Y, 180 = -X, 270 = -Y)."""
    return m.translate((0, -dist, 0)).rotate((0, 0, ang + 90.0))


def rib(u, dist, zs=ZS, top=36.0, w=4.4, R=None):
    """Vault rib on the inner face of a wall (face-local): a brick pilaster with an impost, and the springer of the
    vault, an arc of radius R that leans in and is broken off after `top` degrees. dist: outer face to the vault axis."""
    R = dist - T - RD if R is None else R
    y1 = T + RD
    c, _ = bond()
    g = gap()
    th = math.radians(top)
    zt = zs + R * math.sin(th)
    ax = y1 + R
    pil = box(u - w / 2, u + w / 2, T - 0.5, y1, WALK - 0.4, zs)
    dj = joint()
    core = box(u - w / 2 + dj, u + w / 2 - dj, T - 0.5, y1 - dj, WALK - 0.4, zs)
    js = [box(u - w, u + w, 0, 20, z - g / 2, z + g / 2) for z in np.arange(WALK + c, zs - 0.6, c)]
    if not config.FDM:
        js += [box(u + o - g / 2, u + o + g / 2, 0, 20, WALK + i * c, WALK + (i + 1) * c)
               for i in range(int((zs - WALK) / c)) for o in ((0.0,) if i % 2 else (-1.1, 1.1))]
    imp = Manifold.batch_hull([box(u - w / 2, u + w / 2, T - 0.5, y1, zs - 2.0, zs - 1.9), box(u - w / 2 - 0.6, u + w / 2 + 0.6, T - 0.5, y1 + 0.6, zs - 1.2, zs)])
    spr = box(u - w / 2, u + w / 2, T - 0.5, y1 + R * (1 - math.cos(th)), zs - 0.01, zt) - cyl_x(ax, zs, R, u - w, u + w, config.seg(128))
    n = 0 if config.FDM else max(2, int(round(R * th / 3.0)))      # FDM: plain ribs and rings, as in vkit_arch
    cut = []
    for k in range(1, n):
        a = th * k / n
        cut.append(box(u - w, u + w, R - 1.0, R + 0.4, -g / 2, g / 2).rotate((-math.degrees(a), 0, 0)).rotate((0, 0, 180)).translate((2 * u, ax, zs)))
    # the last stone is split: half of the broken end stands one step lower
    if not config.FDM:
        cut.append(box(u + 0.3, u + w, 0, 60, zt - 1.7, zt + 9))
    return U([D(pil, js), core, imp, D(spr, cut)])


# ------------------------------------------------------------------ channel, walkways, water
def _arms(ends, w, z0, h, head):
    """Channel plan grown to half width w: arms from the centre to every end. head: x of the channel head of a dead end."""
    out = [cyl(0, 0, z0, w, 20, config.seg(96))]
    out += [box(0, h + 1, -w, w, z0, z0 + 20).rotate((0, 0, e[2])) for e in ends]
    if head is not None:
        out += [box(head, 0, -w, w, z0, z0 + 20), cyl(head, 0, z0, w, 20, config.seg(96))]
    return U(out)


def _planes(us, za, zb, h, g):
    """Vertical joint planes across both axes at the positions us."""
    return [box(u - g / 2, u + g / 2, -h - 1, h + 1, za, zb) for u in us] + [box(-h - 1, h + 1, u - g / 2, u + g / 2, za, zb) for u in us]


def ground(ends, rng, head=None, h=H):
    """Tile body: flagged walkways with a kerb along the channel, the brick-lined channel and its water."""
    g = gap()
    _, bl = bond()
    ch = _arms(ends, HW, BED, h, head)
    lim = box(-h, h, -h, h, 0, 30)
    base = box(-h, h, -h, h, 0, WALK - 0.4)
    pave = flags(-h, h, -h, h, WALK - 1.4, WALK, rng, 6.4, cracks=fdm_pick(0.25, 0.0)) - _arms(ends, HW + KERB, 0, h, head)
    us = np.arange(-h + bl / 2, h, bl)
    kerb = (_arms(ends, HW + KERB - g, WALK - 1.4, h, head) - box(-99, 99, -99, 99, WALK, 99)) ^ lim
    # kerb joints run across the arms; they start clear of the corners where two kerbs meet
    dirs = [e[2] for e in ends] + ([180.0] if head is not None else [])
    far = h if head is None else max(h, -head)
    kj = [box(u - g / 2, u + g / 2, -HW - KERB, HW + KERB, WALK - 0.4, WALK + 1).rotate((0, 0, a)) for a in dirs
          for u in us if HW + KERB + 0.8 < u < (far if a != 180.0 or head is None else -head)]
    if len(ends) == 2 and ends[1][2] == 180.0:
        kj += [box(u - g / 2, u + g / 2, -HW - KERB, HW + KERB, WALK - 0.4, WALK + 1) for u in us if abs(u) <= HW + KERB + 0.8]
    m = D(U([base, pave, D(kerb, kj)]), [ch])
    grown = _arms(ends, HW + 0.35, BED, h, head) ^ box(-h + 0.0, h, -h, h, 0, WALK - 1.0)
    if config.FDM:
        js = _planes(us, WATER, WALK - 1.0, h, g)
    else:
        js = _planes(us, WATER, 6.0, h, g) + [box(-h - 1, h + 1, -h - 1, h + 1, 6.0 - g / 2, 6.0 + g / 2)]
        js += _planes(us + bl / 2, 6.0, WALK - 1.0, h, g)
    m = D(m, [U(js) ^ grown])
    st = 1.2 if config.QUALITY == "draft" else 0.5
    xs = np.linspace(-h, h, int(2 * h / st) + 1)
    X, Y = np.meshgrid(xs, xs, indexing="ij")
    env = np.clip((h - np.maximum(np.abs(X), np.abs(Y))) / 2.0, 0, 1)            # flat at the exits: tiles meet level
    Z = WATER + env * fdm_pick(0.2, 0.28) * np.sin(X * 1.7 + np.sin(Y * 0.8)) * np.cos(Y * 1.3 + 0.6 * np.sin(X * 0.7))
    if head is not None:                                                         # rings round the foot of the outfall
        r = np.hypot(X - (head + 3.0), Y)
        Z = Z + 0.35 * np.cos(r * 1.9) * np.exp(-r / 5.0)
    m = U([m, hfield(xs, xs, Z, BED - 0.5) ^ _arms(ends, HW + 0.3, BED - 0.6, h, head)])
    closed = [a for a in (0.0, 90.0, 180.0, 270.0) if a not in [e[2] for e in ends]]
    return D(m, [sockets(ends)] + [foot(a, h, 2 * h) for a in closed])


def foot(ang, dist, W, gaps=()):
    """Cutter that sets the slab back behind the outer brick face of the wall on one side (its core closes the strip).
    gaps: face-local (u0, u1) stretches that keep the slab, under an opening."""
    m = box(-W / 2 - 1, W / 2 + 1, -1, joint() + 0.02, -1, WALK + 0.1)
    return side(D(m, [box(a, b, -2, 1, -2, 20) for a, b in gaps]), ang, dist)


def sockets(ends):
    """Two dog-bone sockets per end, in the walkways."""
    out = []
    for x, y, ang in ends:
        t = math.radians(ang)
        for o in (-SOCK, SOCK):
            out.append(dogbone_socket((x - o * math.sin(t), y + o * math.cos(t), ang), WALK, **SEWER_CLIP))
    return U(out)


def clip(x, y, ang=0.0):
    return dogbone_clip(x=x, y=y, z=WALK + 0.01, ang=ang, **SEWER_CLIP)


def pier(sx, sy, prof, rng):
    """Square brick pier in the corner (sx, sy) of a tile between two exits."""
    return brick_wall(PIER, prof, rng, t=PIER).translate((sx * (H - PIER / 2), sy * (H - PIER / 2) - PIER / 2, 0))


def relieving(m, u, w, h, rw=2.2):
    """Brick wall m with a relieving arch of cut stone let into its outer face (flush): clear width w, height h."""
    s, g, dj = config.seg(96), gap(), joint()
    zs = h - w / 2
    arch = lambda k, y0, y1, z0=0.0: U([box(u - w / 2 - k, u + w / 2 + k, y0, y1, z0, zs), cyl_y(u, zs, w / 2 + k, y0, y1, s)])
    ring = arch(rw, 0.0, 0.6) - arch(0.0, -1, 2, -1.0)
    n = max(7, int(round(math.pi * (w + rw) / 2 / 3.4)) | 1)
    js = [box(w / 2 - 1, w / 2 + rw + 1, -1, dj, -g / 2, g / 2).rotate((0, -180.0 * k / n, 0)).translate((u, 0, zs)) for k in range(1, n)]
    js += [box(u - w, u + w, -1, dj, z - g / 2, z + g / 2) for z in np.arange(4.0, zs + 0.1, 4.0)]
    js = [] if config.FDM else js
    return U([m - (arch(rw + g, -1, dj + 0.01) - arch(-g, -2, 2, -1.0)), D(ring, js)])


# ------------------------------------------------------------------ fittings and dressing
def rungs(u, z0, z1, w=6.0):
    """Iron ladder of staples in the inner face of a wall (face-local)."""
    r = fdm_pick(0.5, 0.65)
    out, y = [], T + 1.7
    for z in np.arange(z0, z1, 3.4):
        out += [rod((u - w / 2, y, z), (u + w / 2, y, z), r, 12)]
        out += [rod((u + s * w / 2, y, z), (u + s * w / 2, T - 0.8, z - 0.6), r, 12) for s in (-1, 1)]
        out += [Manifold.sphere(r * 1.02, 12).translate((u + s * w / 2, y, z)) for s in (-1, 1)]
    return U(out)


def pipe(u, z, reach, r=4.0, bars=False):
    """Clay drain pipe through a wall (face-local, along +y) with a socket collar: (solid, bore)."""
    s = config.seg(64)
    y1 = T + reach
    th = 1.2
    m = U([cyl_y(u, z, r, 0.4, y1, s), cyl_y(u, z, r + 0.8, y1 - 2.0, y1 - 0.4, s), cyl_y(u, z, r + 1.0, T - 0.2, T + 0.9, s)])
    bore = cyl_y(u, z, r - th, T + 0.4, y1 + 1, s)
    gr = []
    if bars:
        b = fdm_pick(0.45, 0.6)
        gr = [rod((u + o, y1 - 0.9, z - r + 0.6), (u + o, y1 - 0.9, z + r - 0.6), b, 12) for o in (-1.3, 1.3)]
    return m, bore, gr


def stream(pts, w, th):
    """Water running along the points pts [(x, y, z), ...]: overlapping flattened balls, w wide across y."""
    b = [Manifold.sphere(1.0, 24).scale((th, w / 2 * f, th)).translate(p) for p, f in pts]
    return U([Manifold.batch_hull([a, c]) for a, c in zip(b[:-1], b[1:])])


def rat(x, y, z, ang, s=1.0):
    """Sewer rat, about 6 mm long without the tail, its nose along +x before turning."""
    q = 16
    ball = lambda p, r, k=(1, 1, 1): Manifold.sphere(r, q).scale(k).translate(p)
    body = Manifold.batch_hull([ball((-1.3, 0, 1.15), 1.45, (1, 0.95, 0.95)), ball((0.9, 0, 1.15), 1.05)])
    head = Manifold.batch_hull([ball((1.7, 0, 1.45), 0.95), ball((3.3, 0, 1.05), 0.42)])
    ears = [ball((1.55, e * 0.75, 2.25), 0.6, (fdm_pick(0.6, 0.85), 1, 1)) for e in (-1, 1)]
    feet = [ball((fx, e * 0.95, 0.25), 0.55, (1.4, 0.8, 0.8)) for fx in (-1.5, 1.2) for e in (-1, 1)]
    r = fdm_pick(0.4, 0.6)
    tp = [(-2.4, 0, 0.7), (-3.6, 0.5, 0.3), (-4.8, 0.2, 0.25), (-5.9, -0.7, 0.25)]
    tail = [Manifold.batch_hull([ball(a, r), ball(b, r)]) for a, b in zip(tp[:-1], tp[1:])]
    return U([body, head] + ears + feet + tail).scale((s, s, s)).rotate((0, 0, ang)).translate((x, y, z - 0.25))


def bricks(pts, rng, z=WALK):
    """Loose bricks lying about."""
    out = []
    for x, y in pts:
        a, b, c = fdm_pick((4.2, 2.1, 1.7), (4.8, 2.6, 2.2))
        a *= rng.uniform(0.6, 1.0)
        m = box(-a / 2, a / 2, -b / 2, b / 2, -c / 2, c / 2).rotate((rng.uniform(-9, 9), rng.uniform(-9, 9), rng.uniform(0, 180)))
        out.append(m.translate((x, y, z + c / 2 - 0.5)))
    return U(out)


def spill(cx, cy, rx, ry, h, rng, n=14, lim=H):
    """Heap of rubble on a walkway, clear of the tile edge and of the channel side it is given for."""
    x0, x1, y0, y1 = max(cx - rx, -lim), min(cx + rx, lim), max(cy - ry, -lim), min(cy + ry, lim)
    return rubble(mound(cx, cy, rx, ry, h), (x0, x1, y0, y1), rng, n=n, size=(1.8, 3.2), z=WALK)


def planks(x, y, ang, rng, n=3, w=3.6, ln=19.0, z=WALK):
    """Plank crossing: n boards along y over the channel, on two battens' worth of overlap at each kerb."""
    out, th = [], fdm_pick(1.2, 1.5)
    g = gap()
    for k in range(n):
        u = (k - (n - 1) / 2) * (w - 0.1)
        l2 = ln * rng.uniform(0.46, 0.52)
        b = box(u - w / 2 + g / 2, u + w / 2 - g / 2, -l2, l2, 0, th - rng.uniform(0, 0.15))
        gr = [box(u + o - 0.15, u + o + 0.15, -l2 - 1, l2 + 1, th - 0.4, th + 1) for o in (() if config.FDM else (-0.7, 0.6))]
        out.append(D(b, gr))
    hb = HW + 1.5
    out += [box(-n * w / 2 + 0.3, n * w / 2 - 0.3, s * hb - 0.9, s * hb + 0.9, 0.2, th + 0.8) for s in (-1, 1)]
    return U(out).rotate((0, 0, ang)).translate((x, y, z - 0.05))


def slime(u, z0, ln, w=1.6):
    """Slime hanging down the inner face of a wall (face-local) from z0."""
    b = lambda z, r, y=0.0: Manifold.sphere(1.0, 16).scale((r, 0.62, r)).translate((u, T + y, z))
    return U([Manifold.batch_hull([b(z0, w * 0.5), b(z0 - ln * 0.6, w * 0.38)]), Manifold.batch_hull([b(z0 - ln * 0.6, w * 0.38), b(z0 - ln, w * 0.52)])])


# ------------------------------------------------------------------ tiles
def straight(seed=225):
    rng = np.random.default_rng(seed)
    ends = grid_ends("straight", L)
    back = brick_wall(L, [(-25, 34), (-15, 36), (-8, 33), (2, 36), (12, 32), (19, 35), (25, 28)], rng)
    back = U([D(relieving(back, 0.0, 24.0, 28.0), [crack([(16, 32), (18, 25), (15.5, 19), (18.5, 12)])]),
              rib(-15.24, H), rib(15.24, H), rungs(0.0, WALK + 3.2, 33), slime(8.0, 27, 7), slime(-8.0, 22, 6), slime(6.0, 24, 4)])
    front = U([brick_wall(L, [(-25, 30), (-15, 34), (-10, 24), (-3, 13), (6, 11), (12, 14), (17, 21), (25, 17)], rng), rib(-15.24, H, top=27)])
    m = U([ground(ends, rng), side(back, 90, H), side(front, 270, H),
           spill(5.0, -18.5, 8.0, 5.6, 3.0, rng, 16), bricks([(-4, -14), (12.5, -12), (-9.5, -20)], rng),
           rat(-12.5, 12.0, WALK, 20), tuft(-21, 20.5, WALK, rng), tuft(20.5, 20.8, WALK, rng, 2.4), tuft(17.5, -20.5, WALK, rng),
           side(creeper([(-19.0, WALK), (-20.5, 11), (-17.6, 13.5)], rng).rotate((0, 0, 180)).translate((0, T, 0)), 270, H) ^ box(-H, H, -H, H, 0, 50)])
    return {"tile": m - sockets(ends), "clip": clip(8.0, 14.2)}


def corner(seed=2251):
    rng = np.random.default_rng(seed)
    ends = grid_ends("corner", L)
    left = brick_wall(L, [(-25, 36), (-12, 33), (-4, 36), (6, 34), (14, 27), (20, 20), (25, 17)], rng)          # u = -y
    front = brick_wall(L, [(-25, 17), (-18, 15), (-10, 11), (0, 13), (8, 21), (14, 30), (25, 27)], rng)
    p, bore, gr = pipe(-1.0, 19.0, 4.6, r=3.8, bars=True)
    left = D(relieving(left, -2.0, 22.0, 28.0), [crack([(-17, 33), (-15.5, 26), (-18, 19), (-16, 10)])])
    left = U([D(U([left, p]), [bore])] + gr + [rib(-15.24, H), rungs(9.6, WALK + 3.2, 26, 5.0), slime(-1.0, 15.0, 5.0, 2.2)])
    front = U([front, rib(15.24, H, top=27), slime(20.5, 22, 5)])
    fire = _campfire(-12.0, -10.8, WALK, rng)
    bed = U([box(-3.6, 3.6, -1.9, 1.9, -0.45, 1.1), cyl_y(-3.0, 1.3, 1.25, -1.9, 1.9, 20)])
    bed = D(bed, [box(x, x + 0.35, -3, 3, 0.75, 3) for x in (-0.6, 1.4)]).rotate((0, 0, 28)).translate((-14.5, -18.6, WALK))
    m = U([ground(ends, rng), side(left, 180, H), side(front, 270, H), pier(1, 1, [(-1, 24), (1, 20)], rng),
           fire, bed, _crate(4.6, -19.4, SEAT, 14), bricks([(14, 14), (17.5, 17.2), (17.4, -13.0), (-5, -20.4)], rng),
           spill(-19.4, 20.0, 3.6, 4.4, 2.0, rng, 6), rat(12.0, -16.6, WALK, 160), tuft(21.5, -20.8, WALK, rng), tuft(-20.8, 14, WALK, rng, 2.4)])
    return {"tile": m - sockets(ends)}


def _culvert(u, w=11.0, h=15.0):
    """Barred culvert in a wall (face-local): (cutter, ring and bars)."""
    s = config.seg(64)
    zs = WALK + h - w / 2
    arch = lambda grow, y0, y1, z0=WALK: U([box(u - w / 2 - grow, u + w / 2 + grow, y0, y1, z0, zs), cyl_y(u, zs, w / 2 + grow, y0, y1, s)])
    ring = arch(2.0, 0.0, T + 0.5) - arch(0.0, -1, T + 2, 0)
    g = gap()
    js = [box(w / 2 - 1, w / 2 + 3, -1, 0.4, -g / 2, g / 2).rotate((0, -a, 0)).translate((u, 0, zs)) for a in np.arange(0, 181, 22.5)]
    js += [box(w / 2 - 1, w / 2 + 3, T + 0.1, T + 1, -g / 2, g / 2).rotate((0, -a, 0)).translate((u, 0, zs)) for a in np.arange(0, 181, 22.5)]
    b = fdm_pick(0.55, 0.7)
    bars = [rod((u + o, T / 2, WALK - 0.3), (u + o, T / 2, WALK + h + 0.6 - abs(o) * 0.35), b, 12) for o in (-3.3, 0.0, 3.3)]
    bars += [rod((u - w / 2 - 0.5, T / 2, z), (u + w / 2 + 0.5, T / 2, z), b, 12) for z in (WALK + 4.6,)]
    return arch(2.0, -1, T + 1), U([D(ring, js)] + bars)


def tee(seed=226):
    rng = np.random.default_rng(seed)
    ends = grid_ends("tee", L)
    cut, cul = _culvert(0.0)
    front = brick_wall(L, [(-25, 28), (-17, 34), (-9, 30), (0, 28), (9, 29), (14, 24), (20, 18), (25, 16)], rng)
    front = U([D(front, [cut]), cul, rib(-15.24, H, top=30), slime(9.6, 20, 6), slime(-9.4, 24, 5)])
    # walk-on iron grate over the branch channel: a frame sunk in the kerbs, bars across
    y0, y1, e = 10.4, 21.0, 1.3
    br = fdm_pick(0.9, 1.2)
    fx = HW + 1.3
    fr = box(-fx, fx, y0, y1, WALK - 1.3, WALK + 0.35) - box(-fx + e, fx - e, y0 + e, y1 - e, 0, 20)
    ys = np.linspace(y0 + e, y1 - e, 5)[1:-1]
    grate = U([fr] + [box(-fx + 0.5, fx - 0.5, y - br / 2, y + br / 2, WALK - 1.2, WALK + 0.15) for y in ys]
              + [box(x - br / 2, x + br / 2, y0 + 0.5, y1 - 0.5, WALK - 1.2, WALK + 0.15) for x in (-3.3, 0.0, 3.3)]
              + [Manifold.sphere(0.6, 12).translate((sx * (fx - e / 2), y, WALK + 0.35)) for sx in (-1, 1) for y in (y0 + e / 2, y1 - e / 2)])
    m = U([ground(ends, rng), side(front, 270, H), pier(-1, 1, [(-1, 30), (1, 28)], rng), pier(1, 1, [(-1, 14), (1, 18)], rng), grate,
           _barrel(-20.0, -19.4, SEAT, broken=True, rng=rng), bricks([(15.5, 14.0), (16.4, 17.6), (17.0, 10.6), (-18.6, -10.0), (20.5, -19.0)], rng),
           spill(14.5, -18.6, 6.4, 5.0, 2.6, rng, 12), rat(-14.0, 13.5, WALK, -50), rat(15.0, -10.2, WALK, 175, 0.95),
           bone((-17.5, 11.5, WALK + 0.25), (-13.8, 9.8, WALK + 0.25), 0.6), tuft(-12.0, -21.4, WALK, rng), tuft(18.2, 18.0, WALK, rng, 2.4)])
    return {"tile": m - sockets(ends)}


def cross(seed=2261):
    rng = np.random.default_rng(seed)
    ends = grid_ends("cross", L)
    m = [ground(ends, rng), pier(-1, 1, [(-1, 34), (1, 32)], rng), pier(1, 1, [(-1, 24), (1, 28)], rng),
         pier(-1, -1, [(-1, 18), (1, 14)], rng), pier(1, -1, [(-1, 12), (1, 12)], rng),
         planks(-15.6, 0.0, 4.0, rng),
         # the front right pier has fallen: a lump of its brickwork lies on the walkway
         brick_wall(PIER, None, rng, t=PIER, z1=fdm_pick(8.0, 8.0)).translate((0, -PIER / 2, 0)).rotate((90, 0, 0)).translate((0, 4.0, PIER / 2)).rotate((6, 0, 38)).translate((14.6, -14.2, WALK - 0.5)),
         bricks([(9.8, -18.0), (17.8, -10.6), (-10.4, 10.2), (-10.4, -17.2), (9.6, -9.8)], rng),
         spill(-15.4, 15.2, 4.6, 4.6, 2.0, rng, 7),
         rat(-13.2, -13.4, WALK, 25), rat(-15.4, 1.5, WALK + 1.35, 75, 0.95), rat(14.4, -14.2, WALK + 4.7, 215),
         bone((-18.6, -11.2, WALK + 0.25), (-15.4, -9.9, WALK + 0.25), 0.6),
         tuft(19.4, 23.6, WALK, rng, 2.4), tuft(-18.4, -18.8, WALK, rng, 2.4)]
    # iron mooring rings on the two high piers
    for sx, y in ((-1, H - PIER), (1, H - PIER)):
        x = sx * (H - PIER / 2)
        r = fdm_pick(0.5, 0.65)
        ring = Manifold.revolve(cyl(0, 0, 0, r, 1, 12).slice(0.5).translate((1.7, 0)), 32).rotate((90, 0, 0))
        m += [ring.translate((x, y - 0.35, 18.0)), rod((x, y + 0.6, 19.7), (x, y - 0.7, 19.7), 0.75, 12)]
    return {"tile": U(m) - sockets(ends)}


def dead_end(seed=2262):
    rng = np.random.default_rng(seed)
    ends = grid_ends("end", L)
    head = -11.4
    left = brick_wall(L, [(-25, 32), (-12, 36), (12, 36), (18, 30), (25, 22)], rng)
    p, bore, _ = pipe(0.0, 18.0, 7.4, r=5.2)
    left = relieving(left, 0.0, 24.0, 29.0)
    left = U([D(U([left, p]), [bore]), rib(-15.24, H, top=30), rib(15.24, H, top=22), slime(8.6, 26, 8), slime(-8.8, 22, 5)])
    back = relieving(brick_wall(L, [(-25, 24), (-14, 31), (-4, 33), (8, 30), (16, 34), (25, 33)], rng), 1.0, 22.0, 25.0)
    back = U([D(back, [crack([(17, 33), (15.5, 25), (18, 17), (16.5, 8)])]), rib(-15.24, H, top=30), slime(4.0, 24, 7), slime(1.6, 21, 4)])
    front = brick_wall(L, [(-25, 24), (-18, 17), (-8, 11), (3, 12), (12, 16), (18, 22), (25, 25)], rng)
    x0 = -H + T
    z0 = 18.0 - 4.0 + 0.9
    w = 5.4
    fall = [((x0 + 0.9, 0, z0), 0.9), ((x0 + 5.5, 0, z0), 0.95), ((x0 + 7.8, 0, z0 - 0.4), 1.0), ((x0 + 9.6, 0, z0 - 2.4), 0.98),
            ((x0 + 11.0, 0, z0 - 5.4), 0.95), ((x0 + 12.0, 0, z0 - 8.6), 1.05), ((x0 + 12.4, 0, WATER - 0.6), 1.3)]
    ripple = [Manifold.sphere(1.0, 20).scale((1.5, 1.3, 0.6)).translate((x0 + 12.5 + 2.4 * math.cos(a), 3.0 * math.sin(a), WATER)) for a in np.linspace(-1.9, 1.9, 6)]
    # iron grate leaning on the wall, torn off the pipe
    b = fdm_pick(0.55, 0.7)
    gr = U([cyl(0, 0, 0, 5.0, 1.2, 40) - cyl(0, 0, -1, 3.9, 4, 40)] + [rod((o, -4.4, 0.6), (o, 4.4, 0.6), b, 12) for o in (-1.9, 0.0, 1.9)] + [rod((-4.4, 0, 0.6), (4.4, 0, 0.6), b, 12)])
    gr = gr.rotate((68, 0, 0)).translate((-10.4, 20.6, WALK + 4.6))
    m = U([ground(ends, rng, head=head), side(left, 180, H), side(back, 90, H), side(front, 270, H), stream(fall, w, 1.0)] + ripple
          + [gr, _barrel(-19.0, 14.4, SEAT), _crate(-17.6, -14.0, SEAT, 22), _crate(-12.6, -19.0, SEAT, -12, 3.6),
             skull(19.6, 17.9, SEAT, 1.7, 20, horns=False), bone((10.6, -11.6, WALK + 0.25), (13.6, -9.4, WALK + 0.25), 0.6),
             bone((-4.0, -11.4, WALK + 0.25), (-0.6, -9.6, WALK + 0.25), 0.6), spill(4.0, -18.4, 7.4, 5.4, 2.8, rng, 14),
             bricks([(13.5, -13.2), (-6.4, -13.6), (17.6, -19.6)], rng), rat(-12.4, 11.4, WALK, -8), rat(11.5, -17.8, WALK, 170, 0.95),
             tuft(21.4, 20.8, WALK, rng), tuft(-20.8, -20.6, WALK, rng, 2.6)])
    return {"tile": m - sockets(ends)}


# ------------------------------------------------------------------ Cistern Hall
C = 1.5 * G                  # hall half side
P = 19.0                     # pool half side
PW = 2.8                     # pool water level
OFF = G / 2                  # the openings lie on grid lines, 12.7 mm off the middle
PX = 10.5                    # pillar axes
ZP = 26.0                    # pillar springing
OW, OH = 33.0, 34.0          # opening: clear width and height above the walkway
SX = 27.6                    # sluice plane


def _springer(ang, R, top, w=3.6, rf=2.9):
    """Broken arch springer above a pillar at the origin, leaning out along ang."""
    th = math.radians(top)
    m = box(0, rf + R * (1 - math.cos(th)), -w / 2, w / 2, ZP - 0.01, ZP + R * math.sin(th)) - cyl_y(rf + R, ZP, R, -w, w, config.seg(96))
    g = gap()
    n = 0 if config.FDM else max(2, int(round(R * th / 2.8)))
    js = [box(R - 1, R + 0.4, -w, w, -g / 2, g / 2).rotate((0, top * k / n, 0)).rotate((0, 0, 180)).translate((rf + R, 0, ZP)) for k in range(1, n)]
    if not config.FDM:
        js.append(box(0, 60, 0.2, w, ZP + R * math.sin(th) - 1.7, 99))
    return D(m, js).rotate((0, 0, ang))


def _arch(a, b, w=3.6, rf=2.9, th=3.0):
    """Whole round arch between two pillars at a and b (x, y), with voussoir joints."""
    d = math.hypot(b[0] - a[0], b[1] - a[1])
    R = d / 2 - rf
    s = config.seg(128)
    m = box(0, d, -w / 2, w / 2, ZP - 0.01, ZP + R * 0.62) + (cyl_y(d / 2, ZP, R + th, -w / 2, w / 2, s) ^ box(0, d, -w, w, ZP - 0.01, 99))
    m = m - cyl_y(d / 2, ZP, R, -w, w, s)
    g = gap()
    js = []
    for k in range(1, 1 if config.FDM else 9):
        t = 180.0 * k / 9
        for ya, yb in ((-w, -w / 2 + 0.35), (w / 2 - 0.35, w)):
            js.append(box(R - 1, R + th + 1, ya, yb, -g / 2, g / 2).rotate((0, -t, 0)).translate((d / 2, 0, ZP)))
    key = box(d / 2 - 1.2, d / 2 + 1.2, -w / 2 - 0.4, w / 2 + 0.4, ZP + R - 0.01, ZP + R + th + 0.5)
    m = U([D(m, js), key])
    return m.rotate((0, 0, math.degrees(math.atan2(b[1] - a[1], b[0] - a[0])))).translate((a[0], a[1], 0))


def _ring(u, keep=None):
    """Stone ring of a hall opening (face-local), flush outside, 0.5 mm proud inside. keep: what is left of it."""
    g, rw = gap(), 2.6
    m = pointed_shape(u, 0.0, OW, WALK + OH, 0.0, T + 0.5, grow=rw) - pointed_shape(u, -1.0, OW, WALK + OH + 1.0, -1, T + 2)
    zs = WALK + OH - OW * math.sqrt(3) / 2
    js = []
    for ya, yb in ((-1, 0.35), (T + 0.15, T + 2)):
        for a in np.arange(5, 60, 7.5):
            for s, rot in ((1, -(180 - a)), (-1, -a)):
                js.append(box(OW - 0.5, OW + rw + 1, ya, yb, -g / 2, g / 2).rotate((0, rot, 0)).translate((u + s * OW / 2, 0, zs)))
        js += [box(u - OW, u + OW, ya, yb, z - g / 2, z + g / 2) for z in (4.0, 8.0, zs)]
    m = D(m, [] if config.FDM else js)
    return m ^ keep if keep is not None else m


def _hall_wall(prof, rng, op=None, keep=None, z1=48.0):
    m = brick_wall(2 * C, prof, rng, z1=z1)
    if op is None:
        return m
    grown = pointed_shape(op, WALK - 8.0, OW, OH + 8.0, -1, T + 2, grow=2.55)
    return U([m - grown, _ring(op, keep)])


def _hall_ground(rng):
    g = gap()
    _, bl = bond()
    chans = lambda w, z0, k=0.0: [box(-C - 1, -P + 0.5, OFF - w, OFF + w, z0, z0 + 20), box(P - 0.5, C + 1, -OFF - w, -OFF + w, z0, z0 + 20)]
    pool = lambda w, z0: box(-P - w, P + w, -P - w, P + w, z0, z0 + 20)
    lim = box(-C, C, -C, C, 0, WALK)
    m = box(-C, C, -C, C, 0, WALK - 0.4)
    pave = flags(-C, C, -C, C, WALK - 1.4, WALK, rng, 6.8, cracks=fdm_pick(0.25, 0.0)) - U([pool(KERB, 0)] + chans(HW + KERB, 0))
    kerb = U([pool(KERB - g, WALK - 1.4)] + chans(HW + KERB - g, WALK - 1.4)) ^ lim
    us = [u for u in np.arange(-C + bl / 2, C, bl)]
    kj = []
    for u in us:
        if abs(u) < P - 0.6:
            kj += [box(u - g / 2, u + g / 2, -P - KERB, P + KERB, WALK - 0.4, 20), box(-P - KERB, P + KERB, u - g / 2, u + g / 2, WALK - 0.4, 20)]
        if u > P + KERB + 1:
            kj += [box(u - g / 2, u + g / 2, -OFF - HW - KERB, -OFF + HW + KERB, WALK - 0.4, 20), box(-u - g / 2, -u + g / 2, OFF - HW - KERB, OFF + HW + KERB, WALK - 0.4, 20)]
    m = U([m, pave, D(kerb, kj)])
    m = D(m, [pool(0, PW - 0.6)] + chans(HW, BED))
    # brick joints on the pool and channel sides
    grown = U([pool(0.35, PW + 0.1)] + chans(HW + 0.35, WATER)) ^ box(-C, C, -C, C, 0, WALK - 1.0)
    js = [box(-C, C, -C, C, z - g / 2, z + g / 2) for z in (() if config.FDM else (4.0, 6.0))]
    for i, (za, zb) in enumerate(((PW, WALK - 1.0),) if config.FDM else ((PW, 4.0), (4.0, 6.0), (6.0, WALK - 1.0))):
        for u in us:
            v = u + (bl / 2 if i % 2 else 0.0)
            js += [box(v - g / 2, v + g / 2, -C, C, za, zb), box(-C, C, v - g / 2, v + g / 2, za, zb)]
    m = D(m, [U(js) ^ grown])
    st = 1.2 if config.QUALITY == "draft" else 0.55
    n = int(2 * C / st) + 1
    xs = np.linspace(-C, C, n)
    X, Y = np.meshgrid(xs, xs, indexing="ij")
    env = np.clip((C - np.maximum(np.abs(X), np.abs(Y))) / 2.0, 0, 1)
    wav = fdm_pick(0.2, 0.28) * np.sin(X * 1.5 + np.sin(Y * 0.8)) * np.cos(Y * 1.2 + 0.6 * np.sin(X * 0.7))
    r = np.hypot(X + P - 2.5, Y - OFF)                                           # rings under the inflow
    pz = PW + wav * 0.8 + 0.4 * np.cos(r * 1.7) * np.exp(-r / 7.0)
    m = U([m, hfield(xs, xs, pz, PW - 1.2) ^ pool(0.3, PW - 1.3), hfield(xs, xs, WATER + env * wav, BED - 0.5) ^ U(chans(HW + 0.3, BED - 0.6))])
    # the inflow runs over the lip into the pool; the outflow leaves through a low weir with a notch
    lip = [((-P - 0.6, OFF, WATER - 0.7), 1.0), ((-P + 0.6, OFF, WATER - 0.9), 1.0), ((-P + 1.7, OFF, PW + 0.3), 1.0), ((-P + 2.3, OFF, PW - 0.6), 1.05)]
    weir = box(P - 1.6, P + 0.6, -OFF - HW - 0.3, -OFF + HW + 0.3, PW - 0.7, WATER + 0.1)
    # two steps down into the pool, front left
    steps = [box(-6.0, 2.6, -P - 0.3, -P + 2.0 * (k + 1), PW - 0.7, WALK - 1.7 * (k + 1)) for k in range(2)]
    return U([m, stream(lip, CW - 0.3, 1.0), weir] + steps)


def _sluice_frame():
    """Two grooved stone posts beside the outflow channel, tied into the kerbs: (solid, groove cutter)."""
    f = 0.35
    ti = fdm_pick(1.6, 1.8)
    posts = []
    for s in (-1, 1):
        ya, yb = sorted((-OFF + s * HW, -OFF + s * (HW + 4.6)))
        posts += [box(SX - 2.6, SX + 2.6, ya, yb, WALK - 1, 21.0),
                  Manifold.batch_hull([box(SX - 3.2, SX + 3.2, ya if s > 0 else ya - 0.6, yb + 0.6 if s > 0 else yb, WALK - 0.4, WALK + 1.4),
                                       box(SX - 2.6, SX + 2.6, ya, yb, WALK + 1.4, WALK + 2.0)])]
    groove = box(SX - ti / 2 - f, SX + ti / 2 + f, -OFF - HW - 1.6, -OFF + HW + 1.6, 5.2, 40)
    return U(posts), groove


def _sluice():
    """Gate of boards with iron straps, a yoke that rests on the posts, a threaded stem and a hand wheel."""
    ti = fdm_pick(1.6, 1.8)
    g = gap()
    w = HW + 1.2
    y0 = -OFF
    zb, zt = 5.6, 17.0
    boards = box(SX - ti / 2, SX + ti / 2, y0 - w, y0 + w, zb, zt)
    js = [box(SX + s * ti / 2 - 0.3, SX + s * ti / 2 + 0.3, y0 - w - 1, y0 + w + 1, z - g / 2, z + g / 2) for s in (-1, 1) for z in np.arange(zb + 2.8, zt - 1, 2.8)]
    yb = HW - 0.6                                                                # straps and stem pass between the posts
    st = [box(SX - ti / 2 - 0.5, SX + ti / 2 + 0.5, y0 + o - 0.8, y0 + o + 0.8, zb + 0.4, zt - 0.4) for o in (-yb + 1.4, yb - 1.4)]
    st += [Manifold.sphere(0.55, 12).translate((SX + s * (ti / 2 + 0.45), y0 + o, z)) for s in (-1, 1) for o in (-yb + 1.4, yb - 1.4) for z in (zb + 2.0, 11.2, zt - 2.0)]
    stem = [cyl(SX, y0, zt - 1.0, 1.15, 14.0, 32)]
    stem += [cyl(SX, y0, z, 1.15, 0.35, 32, r2=1.45) + cyl(SX, y0, z + 0.34, 1.45, 0.35, 32, r2=1.15) for z in np.arange(17.4, 20.6, fdm_pick(1.0, 1.5))]
    yoke = [box(SX - 1.7, SX + 1.7, y0 - HW - 4.2, y0 + HW + 4.2, 21.05, 23.6), box(SX - 2.2, SX + 2.2, y0 - 2.4, y0 + 2.4, 21.05, 24.6)]
    zc, R = 30.6, 4.8
    q = config.seg(64)
    rr = fdm_pick(0.7, 0.85)
    rim = Manifold.revolve(Manifold.cylinder(1, rr, rr, 14).slice(0.5).translate((R, 0)), q).rotate((0, 90, 0)).translate((SX, y0, zc))
    spokes = [rod((SX, y0 - (R + 1.7) * math.cos(a), zc - (R + 1.7) * math.sin(a)), (SX, y0 + (R + 1.7) * math.cos(a), zc + (R + 1.7) * math.sin(a)), fdm_pick(0.55, 0.7), 14)
              for a in np.radians((22.5, 67.5, 112.5, 157.5))]
    hub = cyl_x(y0, zc, 1.6, SX - 1.3, SX + 1.3, 32)
    return U([D(boards, js)] + st + stem + yoke + [rim, hub] + spokes)


def _raft(x, y, ang):
    lg = [rod((-5.0 + 0.4 * (k % 2), o, 0), (5.0 - 0.5 * ((k + 1) % 2), o, 0), 0.95, 16) for k, o in enumerate((-2.7, -0.9, 0.9, 2.7))]
    lg += [box(s * 3.2 - 0.6, s * 3.2 + 0.6, -3.6, 3.6, 0.3, 1.5) for s in (-1, 1)]
    return U(lg).rotate((0, 0, ang)).translate((x, y, PW + 0.3))


def cistern(seed=227):
    rng = np.random.default_rng(seed)
    d = C - PX                                      # outer wall face to the pillar axis
    Rw = (d - T - RD - 2.9) / 2                     # bays between pillars and wall ribs
    frame, groove = _sluice_frame()
    left = _hall_wall([(-38, 48), (8, 48), (14, 40), (20, 31), (27, 22), (33, 16), (38, 14)], rng, op=-OFF)                      # u = -y
    left = U([left, rib(PX, d, ZP, 34, R=Rw), slime(6.8, 34, 8)])
    keep = U([box(-60, -OFF - 8.0, -2, 9, 0, 27.0), box(-60, -OFF - 11.5, -2, 9, 0, 31.0), box(-OFF + 7.0, 60, -2, 9, 0, 33.0), box(-OFF + 10.0, 60, -2, 9, 0, 37.0)])
    right = _hall_wall([(-38, 20), (-32, 24), (-25, 26), (-20, 22), (-4, 28), (2, 38), (8, 44), (20, 47), (38, 48)], rng, op=-OFF, keep=keep)     # u = y
    right = relieving(right, 22.5, 22.0, 32.0)
    right = U([right, rib(PX, d, ZP, 40, R=Rw), rungs(23.5, WALK + 3.2, 42), slime(29.5, 36, 9)])
    p, bore, gr = pipe(24.0, 27.0, 4.0, r=3.8, bars=True)                                                                       # u = -x
    back = brick_wall(2 * C, [(-38, 48), (-22, 46), (-12, 48), (-3, 42), (3, 40), (9, 46), (20, 48), (38, 48)], rng, z1=48.0)
    back = relieving(relieving(back, -18.0, 24.0, 36.0), 18.0, 24.0, 36.0)
    back = D(back, [crack([(1, 41), (-1.5, 33), (1.5, 24), (-1, 14)])])
    back = U([D(U([back, p]), [bore])] + gr + [rib(-PX, d, ZP, 40, R=Rw), rib(PX, d, ZP, 34, R=Rw), slime(24.0, 23.0, 7, 2.2), slime(-25, 34, 9), slime(-22.6, 31, 5), slime(1.0, 30, 6)])
    front = brick_wall(2 * C, [(-38, 14), (-30, 13), (-22, 10), (-6, 9), (8, 10), (16, 13), (27, 12), (33, 17), (38, 20)], rng, z1=48.0)
    cr = fdm_pick(2.5, 2.6)
    pil = [column(x, y, PW - 1.0, ZP + 0.02, cr, cap_out=0.9) for x, y in ((-PX, PX), (PX, PX), (-PX, -PX))]
    top = [box(x - 2.95, x + 2.95, y - 1.8, y + 1.8, ZP - 0.01, ZP + 2.0) + box(x - 1.8, x + 1.8, y - 2.95, y + 2.95, ZP - 0.01, ZP + 2.0)
           + box(x - 2.4, x + 2.4, y - 2.4, y + 2.4, ZP - 0.01, ZP + 4.4) for x, y in ((-PX, PX), (PX, PX), (-PX, -PX))]
    arches = [_arch((-PX, PX), (PX, PX)), _arch((-PX, -PX), (-PX, PX))]
    spr = [_springer(90, Rw, 44).translate((-PX, PX, 0)), _springer(180, Rw, 40).translate((-PX, PX, 0)),
           _springer(90, Rw, 38).translate((PX, PX, 0)), _springer(0, Rw, 44).translate((PX, PX, 0)), _springer(270, 7.6, 48).translate((PX, PX, 0)),
           _springer(180, Rw, 34).translate((-PX, -PX, 0)), _springer(270, Rw, 40).translate((-PX, -PX, 0)), _springer(0, 7.6, 42).translate((-PX, -PX, 0))]
    stump = [column_stump(PX, -PX, PW - 0.6, 11.0, cr, rng), drum(3.6, -4.2, PW + 0.2, cr, 7.0, 35, rng), drum(-4.4, -13.4, PW - 0.2, cr, 5.0, 100, rng)]
    dress = [_raft(1.0, 5.4, 24), _barrel(-32.0, -31.6, SEAT), _barrel(-26.6, -33.0, SEAT, broken=True, rng=rng), _crate(-32.6, -25.6, SEAT, 12),
             spill(28.0, 29.0, 6.6, 6.6, 3.4, rng, 14, C), spill(5.0, -31.6, 8.0, 4.2, 2.4, rng, 14, C),
             bricks([(20.6, 27.0), (14.0, -26.0), (-9.0, -31.0), (31.0, 7.0), (-22.6, -29.0), (25.0, 14.0), (32.0, -31.4)], rng),
             rat(-25.4, -23.6, WALK, 60), None if config.FDM else rat(20.4, -31.0, WALK, 200), rat(-17.0, 30.0, WALK, 10), None if config.FDM else rat(-20.0, 24.8, WALK, -20, 0.95),
             skull(24.8, 5.4, SEAT, 1.7, 60, horns=False), bone((27.5, 1.4, WALK + 0.25), (30.4, 3.4, WALK + 0.25), 0.6),
             tuft(33.8, 33.8, WALK, rng, 3.0), tuft(-33.6, 33.6, WALK, rng), tuft(-34.0, -17.6, WALK, rng, 2.6), None if config.FDM else tuft(13.0, -33.6, WALK, rng)]
    ends = [(-C, OFF, 180.0), (C, -OFF, 0.0)]
    span = OW / 2 + 2.7                             # the slab stays flush under the openings
    feet = [foot(180, C, 2 * C, [(-OFF - span, -OFF + span)]), foot(0, C, 2 * C, [(-OFF - span, -OFF + span)]), foot(90, C, 2 * C), foot(270, C, 2 * C)]
    m = U([D(_hall_ground(rng), feet), side(left, 180, C), side(right, 0, C), side(back, 90, C), side(front, 270, C), frame] + pil + top + arches + spr + stump + dress)
    # the walls stand on the slab: reopen the channels under the two openings
    ch = [box(-C - 1, -C + T + 0.6, OFF - HW, OFF + HW, WATER, 12), box(C - T - 0.6, C + 1, -OFF - HW, -OFF + HW, WATER, 12)]
    m = D(m, ch + [groove, sockets(ends)])
    return {"base": m, "sluice": _sluice()}


straight.open_view = ((),)
corner.open_view = ((),)
tee.open_view = ((),)
cross.open_view = ((),)
dead_end.open_view = ((),)
cistern.open_view = ((), ("sluice",))


RUIN_SEWER = {
    "ruin_sewer_straight": ("Sewer Tile: Straight", (2, 2), straight),
    "ruin_sewer_corner": ("Sewer Tile: Corner", (2, 2), corner),
    "ruin_sewer_tee": ("Sewer Tile: T-Junction", (2, 2), tee),
    "ruin_sewer_cross": ("Sewer Tile: Cross", (2, 2), cross),
    "ruin_sewer_end": ("Sewer Tile: Dead End", (2, 2), dead_end),
    "ruin_sewer_cistern": ("Sewer Cistern Hall", (3, 3), cistern),
}


# /// mesh_viewer
# {"path": "dnd-minis/src/village/ruin_sewer.py",
#  "items": [
#   {"id": "village:ruin_sewer_cistern", "name": "Sewer Cistern Hall", "kind": "building", "grid_w": 3, "grid_h": 3, "preview": "dnd-minis/previews/village/ruin_sewer_cistern.jpg", "function": "cistern",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_sewer_corner", "name": "Sewer Tile: Corner", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/ruin_sewer_corner.jpg", "function": "corner",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_sewer_cross", "name": "Sewer Tile: Cross", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/ruin_sewer_cross.jpg", "function": "cross",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_sewer_end", "name": "Sewer Tile: Dead End", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/ruin_sewer_end.jpg", "function": "dead_end",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_sewer_straight", "name": "Sewer Tile: Straight", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/ruin_sewer_straight.jpg", "function": "straight",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}},
#   {"id": "village:ruin_sewer_tee", "name": "Sewer Tile: T-Junction", "kind": "building", "grid_w": 2, "grid_h": 2, "preview": "dnd-minis/previews/village/ruin_sewer_tee.jpg", "function": "tee",
#    "tags": {
#     "environment": ["ruins", "sewer"],
#     "set": ["ruins"]}}
#  ]}
# ///
